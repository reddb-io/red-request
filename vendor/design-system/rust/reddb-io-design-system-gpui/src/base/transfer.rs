//! A thing handed from one place to another, as the web's `Transfer`.
use super::motion::{morph, morph_opacity, morph_position, morph_source};
use crate::Appearance;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div,
};
use std::time::Instant;

/// Shows that something has moved: when `trigger` changes, the destination is drawn out of the
/// [`MorphSource`](super::MorphSource) `from_id` on the settle spring. The application moves the
/// thing itself first. Neither place changes its meaning or loses the focus, and where motion is
/// calm nothing moves.
///
/// The web's is an unseen sibling that finds both places by their element IDs. An element here
/// can only move what it holds, so this one wraps the destination.
///
/// # Known gaps
///
/// - No `duration`: the web's times the motion only where a theme ships no spring, and every
///   native theme has one.
#[derive(IntoElement)]
pub struct Transfer {
    appearance: Appearance,
    id: ElementId,
    from_id: SharedString,
    to: AnyElement,
    trigger: SharedString,
    paused: bool,
}

impl Transfer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        from_id: impl Into<SharedString>,
        to: impl IntoElement,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            from_id: from_id.into(),
            to: to.into_any_element(),
            trigger: SharedString::default(),
            paused: false,
        }
    }

    /// Change it once the thing has moved. The first draw moves nothing.
    pub fn trigger(mut self, trigger: impl Into<SharedString>) -> Self {
        self.trigger = trigger.into();
        self
    }

    /// Moves nothing, and stops what moves.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }
}

struct Seen {
    trigger: SharedString,
    moved_at: Option<Instant>,
}

impl RenderOnce for Transfer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let now = cx.background_executor().now();
        let first = self.trigger.clone();
        let seen = window.use_keyed_state((self.id.clone(), "seen"), cx, |_, _| Seen { trigger: first, moved_at: None });
        let (known, mut moved_at) = (seen.read(cx).trigger.clone(), seen.read(cx).moved_at);
        if known != self.trigger || (self.paused && moved_at.is_some()) {
            moved_at = (!self.paused).then_some(now);
            let trigger = self.trigger;
            seen.update(cx, |seen, _| *seen = Seen { trigger, moved_at });
        }
        let frame = moved_at.zip(a.settle()).and_then(|(at, (spring, run))| {
            let position = morph_position(spring, run, now.saturating_duration_since(at))?;
            Some((morph_source(&self.from_id, window, cx)?, position))
        });
        if frame.is_some() {
            window.request_animation_frame();
        }
        let place = div().flex_none().when_some(frame, |place, (_, position)| place.opacity(morph_opacity(position)));
        let place = place.child(self.to);
        div().id(self.id).flex_none().child(match frame {
            Some((from, position)) => morph(place, from, position),
            None => place.into_any_element(),
        })
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use crate::{MotionLevel, Scheme, base::MorphSource};
    use gpui_kit::{
        AppContext as _, Bounds, Context, Entity, HeadlessAppContext, Pixels, Render, TestSupportExt as _, WindowBounds,
        WindowOptions, open_window, platform, point, px, size,
        test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Page {
        appearance: Appearance,
        moved: usize,
        paused: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let place = |id: &'static str| div().id(id).test_support().w(px(100.)).h(px(20.));
            let to = Transfer::new(a, "transfer", "from", place("to")).trigger(self.moved.to_string()).paused(self.paused);
            a.canvas().size_full().flex().justify_between().child(MorphSource::new("from", place("from"))).child(to)
        }
    }

    /// Where the destination is drawn before the trigger changes, as it changes, and once it lands.
    fn places(motion: MotionLevel, paused: bool) -> [Bounds<Pixels>; 4] {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, page, run) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            let appearance = appearance.for_app(cx).with_motion(motion);
            let run = appearance.settle().map(|(_, run)| run).unwrap_or_default();
            let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(640.), px(480.)) };
            let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
            let mut page: Option<Entity<Page>> = None;
            let (handle, _) = open_window(options, cx, |_, cx| {
                let view = cx.new(|_| Page { appearance, moved: 0, paused });
                page = Some(view.clone());
                view
            })
            .unwrap();
            (handle, page.unwrap(), run)
        });
        let mut drawn = |app: &mut HeadlessAppContext, id: &'static str| {
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.find(id).bounds()
            })
            .unwrap()
        };
        let from = drawn(&mut app, "from");
        let rest = drawn(&mut app, "to");
        app.update(|cx| page.update(cx, |page, cx| (page.moved = 1, cx.notify())));
        let first = drawn(&mut app, "to");
        app.advance_clock(run * 2);
        drawn(&mut app, "to");
        [from, rest, first, drawn(&mut app, "to")]
    }

    #[test]
    fn a_committed_transfer_is_drawn_out_of_its_source_and_lands_in_its_place() {
        let [from, rest, first, landed] = places(MotionLevel::Tactile, false);
        assert_ne!(from.origin, rest.origin);
        assert_eq!(first.origin, from.origin);
        assert_eq!(landed, rest);
        // Calm, or paused, nothing moves.
        for [_, rest, first, landed] in [places(MotionLevel::Calm, false), places(MotionLevel::Tactile, true)] {
            assert_eq!([first, landed], [rest, rest]);
        }
    }
}
