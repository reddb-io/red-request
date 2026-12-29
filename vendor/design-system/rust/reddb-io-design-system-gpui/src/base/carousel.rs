//! Slides shown one at a time, as the web's `Carousel`.
use super::parts::Block;
use super::{Button, ButtonVariant, FieldSize, motion, spec_sizes::field_step};
use crate::{Appearance, specs::carousel as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    base::LayoutDirection,
    AnyElement, App, Context, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Task,
    TestSupportExt as _, Window, div,
};
use std::{rc::Rc, time::Duration};

/// One slide: what it shows, and that in words.
pub struct CarouselSlide {
    pub label: SharedString,
    content: AnyElement,
}

impl CarouselSlide {
    /// `label` tells assistive technology what the slide is, beside its place.
    pub fn new(label: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self { label: label.into(), content: content.into_any_element() }
    }

    /// The slide's words and content, for a drawing of its own.
    pub fn into_parts(self) -> (SharedString, AnyElement) {
        (self.label, self.content)
    }
}

/// What a [`Carousel::viewport`] draws from.
pub struct CarouselViewport {
    pub slides: Vec<CarouselSlide>,
    pub active: usize,
    /// Whether the slides change by themselves right now.
    pub playing: bool,
}

type Change = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Viewport = Box<dyn FnOnce(CarouselViewport, &mut Window, &mut App) -> AnyElement>;

/// Where a carousel stands between frames.
struct Turn {
    active: usize,
    /// Counts on past either end, so Next always turns forward and Previous always back.
    page: i64,
    count: usize,
    rotating: bool,
    change: Option<Change>,
    /// The whole carousel, whose focus stops the rotation, but for the button that rotates.
    parts: FocusHandle,
    rotation: FocusHandle,
    clock: Option<(Duration, Task<()>)>,
}

impl Turn {
    /// Turns to the next slide, or back to the one before it.
    fn go(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.count == 0 {
            return;
        }
        self.page += if forward { 1 } else { -1 };
        self.active = (self.active + if forward { 1 } else { self.count - 1 }) % self.count;
        cx.notify();
        if let Some(change) = self.change.clone() {
            change(self.active, window, cx);
        }
    }

    /// Starts the clock where the slides are to change by themselves, and stops it where not.
    fn wind(&mut self, every: Option<Duration>, window: &mut Window, cx: &mut Context<Self>) {
        if every == self.clock.as_ref().map(|(every, _)| *every) {
            return;
        }
        self.clock = every.map(|every| {
            let task = cx.spawn_in(window, async move |held, cx| {
                loop {
                    cx.background_executor().timer(every).await;
                    if held.update_in(cx, |turn, window, cx| turn.go(true, window, cx)).is_err() {
                        break;
                    }
                }
            });
            (every, task)
        });
    }
}

/// Slides shown one at a time, with the buttons that change them and the place reached. It
/// keeps the slide it shows, and starts on [`Carousel::initial_index`]. The next slide comes in
/// from the side it was turned to.
#[derive(IntoElement)]
pub struct Carousel {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    slides: Vec<CarouselSlide>,
    size: FieldSize,
    initial_index: usize,
    autoplay: bool,
    interval: Duration,
    viewport: Option<Viewport>,
    hugs: bool,
    on_change: Option<Change>,
}

impl Carousel {
    /// `label` names the carousel for assistive technology.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        slides: impl IntoIterator<Item = CarouselSlide>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            slides: slides.into_iter().collect(),
            size: FieldSize::Md,
            initial_index: 0,
            autoplay: false,
            interval: Duration::from_secs(5),
            viewport: None,
            hugs: false,
            on_change: None,
        }
    }

    /// The size of the buttons, the place reached and the space around them, relative to Density.
    /// The slides keep their own. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The slide shown first, from 0.
    pub fn initial_index(mut self, index: usize) -> Self {
        self.initial_index = index;
        self
    }

    /// Changes the slides by themselves, with a button that stops and resumes it. The pointer
    /// or the focus on the carousel stops it, and so does reduced motion.
    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    /// How long a slide stays when they change by themselves; 5 seconds by default.
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval.max(Duration::from_millis(1));
        self
    }

    /// Draws the slides another way. The drawing says which one is current and hides the rest.
    pub fn viewport(
        mut self,
        viewport: impl FnOnce(CarouselViewport, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.viewport = Some(Box::new(viewport));
        self
    }

    /// As wide as what it shows, for a carousel within a line of copy.
    #[allow(dead_code)] // Only the Marketing kit asks for it.
    pub(crate) fn hugs(mut self) -> Self {
        self.hugs = true;
        self
    }

    /// Reports the slide shown after each change, by hand or by itself.
    pub fn on_change(mut self, change: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

/// The words for a slide's place: "2 of 5 — Usage".
pub(crate) fn slide_name(at: usize, count: usize, label: &str) -> SharedString {
    format!("{} of {count}: {label}", at + 1).into()
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let control = self.size.header();
        let count = self.slides.len();
        let (first, autoplay) = (self.initial_index, self.autoplay);
        let turn = window.use_keyed_state((self.id.clone(), "turn"), cx, |_, cx| Turn {
            active: first,
            page: 0,
            count,
            rotating: autoplay,
            change: None,
            parts: cx.focus_handle(),
            rotation: cx.focus_handle(),
            clock: None,
        });
        let still = cx.reduce_motion();
        let (parts, rotation) = (turn.read(cx).parts.clone(), turn.read(cx).rotation.clone());
        let held = parts.contains_focused(window, cx) && !rotation.contains_focused(window, cx);
        let (active, page, playing) = turn.update(cx, |turn, cx| {
            turn.count = count;
            turn.active = turn.active.min(count.saturating_sub(1));
            turn.change = self.on_change;
            turn.rotating = turn.rotating && autoplay && !held;
            let playing = turn.rotating && !still && count > 1;
            turn.wind(playing.then_some(self.interval), window, cx);
            (turn.active, turn.page, playing)
        });

        let single = count < 2;
        let step = |forward: bool| {
            let turn = turn.clone();
            move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                turn.update(cx, |turn, cx| turn.go(forward, window, cx));
            }
        };
        let button = |id: &'static str, words: &'static str, name: &'static str| {
            Button::new(a, (self.id.clone(), id), words)
                .accessible_label(name)
                .variant(ButtonVariant::Secondary)
                .size(control)
        };
        let position: SharedString =
            if count == 0 { "0 of 0".into() } else { format!("{} of {count}", active + 1).into() };
        let shown = match self.viewport {
            Some(draw) => draw(CarouselViewport { slides: self.slides, active, playing }, window, cx),
            None => {
                let rtl = LayoutDirection::global(cx).is_rtl();
                let came = motion::page_turn((self.id.clone(), "slides").into(), page, rtl, a, window, cx);
                div()
                    .min_w_0()
                    .children(self.slides.into_iter().nth(active).map(|slide| {
                        div()
                            .id((self.id.clone(), "slide"))
                            .test_support()
                            .role(Role::Group)
                            .aria_label(slide_name(active, count, &slide.label))
                            .min_w_0()
                            .when_some(came, |slide, turn| slide.relative().left(turn.shift).opacity(turn.opacity))
                            .child(slide.content)
                    }))
                    .into_any_element()
            }
        };
        let pause = turn.clone();
        let controls = slots
            .controls
            .apply(div(), a)
            .child(button("prev", "Previous", "Previous slide").disabled(single).on_click(step(false)))
            .child(
                slots
                    .position
                    .apply_text(div(), a)
                    .id((self.id.clone(), "position"))
                    .test_support()
                    .role(Role::Label)
                    .aria_label(position.clone())
                    .child(position),
            )
            .child(button("next", "Next", "Next slide").disabled(single).on_click(step(true)));
        let root: Block = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label);
        root.track_focus(&parts)
            .min_w_0()
            .map(|root| if self.hugs { root.max_w_full().self_start() } else { root.w_full() })
            .flex()
            .flex_col()
            .gap(slots.controls.resolve_space_before(a).unwrap_or_default())
            .when(autoplay, |root| {
                root.on_hover(move |inside, _, cx| {
                    if *inside && pause.read(cx).rotating {
                        pause.update(cx, |turn, cx| {
                            turn.rotating = false;
                            cx.notify();
                        });
                    }
                })
            })
            .child(slots.viewport.apply_text(div(), a).min_w_0().child(shown))
            .child(controls.when(autoplay, |controls| {
                let (words, name) = if playing {
                    ("Pause", "Pause slide rotation")
                } else {
                    ("Resume", "Resume slide rotation")
                };
                let turn = turn.clone();
                controls.child(
                    div().track_focus(&rotation).ml_auto().child(
                        button("rotation", words, name).disabled(single || still).on_click(move |_, _, cx| {
                            turn.update(cx, |turn, cx| {
                                turn.rotating = !turn.rotating;
                                cx.notify();
                            })
                        }),
                    ),
                )
            }))
    }
}
