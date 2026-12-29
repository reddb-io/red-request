use crate::{Appearance, LoopMotion, TextRole, tokens::GlyphSpacing, TypeRole as _};
use gpui::{
    Animation, AnimationExt as _, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Transformation, Window,
    component::{Icon, Sizable},
    div, percentage, px, relative,
};
use gpui_kit as gpui;

/// Sizes for the loading indicator's text and spinner.
#[derive(Clone, Copy, Default)]
pub enum LoadingIndicatorSize {
    /// `Small` beside its text, the smallest there is; alone, a smaller mark.
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    /// The text of `Large` beside a larger mark.
    ExtraLarge,
}

/// How the wait is drawn, matching the web `variant`.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum LoadingIndicatorVariant {
    /// The quarter arc on its track.
    #[default]
    Spinner,
    /// Three dots that ripple.
    Dots,
    /// Four bars that pulse like an equaliser.
    Bars,
    /// A dot circling the track.
    Orbit,
    /// The RedDB field, the symbol's silhouette without the R, filling with
    /// the brand red. The R is the mark, which is never animated.
    Field,
}

/// An indeterminate loading status with a reduced-motion-aware native spinner.
#[derive(IntoElement)]
pub struct LoadingIndicator {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    label_hidden: bool,
    size: LoadingIndicatorSize,
    variant: LoadingIndicatorVariant,
    value: Option<f32>,
    value_text: Option<SharedString>,
}

impl LoadingIndicator {
    /// Creates a medium spinner with a visible and accessible loading message.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            label_hidden: false,
            size: LoadingIndicatorSize::default(),
            variant: LoadingIndicatorVariant::default(),
            value: None,
            value_text: None,
        }
    }

    /// With the `Field` variant, how much is done, 0 to 1, clamped: the field
    /// fills with the brand red up to it and the indicator becomes a progress
    /// bar. Each new value counts in on the motion level's settle time; calm
    /// and reduced motion step to it. Without it the field loops as an
    /// indeterminate wait. Other variants ignore it.
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    /// With a `value`, the announced progress text, such as "42%" or "3 of 7
    /// tables". Defaults to the rounded percentage.
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// Sets how the wait is drawn. Every shape keeps moving: calm runs it at a
    /// steady linear pace with no hop or stretch, and reduced motion pulses it.
    pub fn variant(mut self, variant: LoadingIndicatorVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Keeps the accessible message while showing only the spinner.
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// Sets the indicator size.
    pub fn size(mut self, size: LoadingIndicatorSize) -> Self {
        self.size = size;
        self
    }
}

impl Appearance {
    // The source token order is caption, label, body. Keep the fallback for
    // consumers pinned to a token document predating the glyph roles.
    fn paired_glyphs(&self) -> [GlyphSpacing; 3] {
        self.system.tokens.typography().loading_glyphs.unwrap_or([
            GlyphSpacing { size: 12., gap: 4. },
            GlyphSpacing { size: 16., gap: 8. },
            GlyphSpacing { size: 16., gap: 8. },
        ])
    }

    pub(crate) fn caption_glyph(&self) -> GlyphSpacing {
        self.paired_glyphs()[0]
    }

    pub(crate) fn body_glyph(&self) -> GlyphSpacing {
        self.paired_glyphs()[2]
    }

    /// The glyph beside words in the heading role, stepped on their size as the Theme's
    /// `glyphFor` steps it: 16px up to 16px words, 20px up to 20px ones, then 24px.
    pub(crate) fn heading_glyph(&self) -> gpui_kit::Pixels {
        let words = self.text_size(crate::TextRole::Heading).as_f32();
        gpui_kit::px(if words <= 12. { 12. } else if words <= 16. { 16. } else if words <= 20. { 20. } else { 24. })
    }

    /// The glyph beside words in a type role, as the Theme pairs them.
    pub(crate) fn glyph_beside(&self, role: crate::TextRole) -> gpui_kit::Pixels {
        match role {
            crate::TextRole::Caption => gpui_kit::px(self.caption_glyph().size),
            crate::TextRole::Heading => self.heading_glyph(),
            _ => gpui_kit::px(self.body_glyph().size),
        }
    }

    pub(crate) fn label_glyph(&self) -> GlyphSpacing {
        if self.filter_controls { self.caption_glyph() } else { self.paired_glyphs()[1] }
    }
}

/// Reduced motion: the resting shape in one slow opacity pulse, as the web's
/// `motion-reduce:animate-pulse`.
pub(super) fn pulse(id: &'static str, el: impl IntoElement) -> gpui::AnyElement {
    div()
        .flex_shrink_0()
        .child(el)
        .with_animation(id, Animation::new(std::time::Duration::from_secs(2)).repeat(), |el, phase| {
            el.opacity(LoopMotion::pulse_opacity(phase))
        })
        .into_any_element()
}

pub(super) fn spinner(a: &Appearance, size: gpui::Pixels, color: gpui::Hsla) -> gpui::AnyElement {
    // The same quarter arc and track as the web Button. Bundle it here so a
    // loading control never needs an HTTP fetch for the platform's icons.
    let icon = Icon::default()
        .path("reddb/icons/loader.svg")
        .with_size(size)
        .text_color(color);
    if a.loop_motion() == LoopMotion::Pulse {
        pulse("loader-pulse", icon)
    } else {
        // A turn at one linear speed is already steady, so calm keeps it.
        icon.with_animation(
            "loader-spin",
            Animation::new(std::time::Duration::from_secs(1)).repeat(),
            |icon, delta| icon.transform(Transformation::rotate(percentage(delta))),
        )
        .into_any_element()
    }
}

/// The web's `--reddb-duration-slow` (400ms) beats, scaled by the Density tempo.
fn beat_cycle(a: &Appearance, beats: f32) -> std::time::Duration {
    std::time::Duration::from_secs_f32(0.4 * beats * a.motion_tempo())
}

/// `dots` and `bars`: the same keyframes as `reddb-loader-dot` and
/// `reddb-loader-bar`, each beat offset by its index so the row ripples.
fn beats(
    a: &Appearance,
    variant: LoadingIndicatorVariant,
    size: gpui::Pixels,
    color: gpui::Hsla,
) -> gpui::AnyElement {
    let dots = variant == LoadingIndicatorVariant::Dots;
    let (count, cycle, offset) = if dots { (3, 3., 0.4 / 3.) } else { (4, 2.5, 0.3 / 2.5) };
    let motion = a.loop_motion();
    let row = div().size(size).flex_shrink_0().flex().items_center().justify_between();
    let row = if dots { row } else { row.py(size * 0.08) };
    let row = row.children((0..count).map(|index| {
        let beat = if dots {
            div().size(size * 0.26).rounded_full().bg(color)
        } else {
            div().w(size * 0.16).rounded_full().bg(color)
        };
        let shift = index as f32 * offset;
        let pose = move |el: gpui::Div, phase: f32| -> gpui::Div {
            if motion == LoopMotion::Steady {
                // Calm: a linear opacity step from rest to peak and back, with
                // no hop or stretch (`--reddb-motion-loop-travel: 0`), on the
                // web keyframes: a dot peaks at 40% and rests from 80%, a bar
                // peaks at 50%.
                let step = if dots {
                    (1. - ((phase - 0.4) / 0.4).abs()).max(0.)
                } else {
                    1. - (2. * phase - 1.).abs()
                };
                let el = if dots { el } else { el.h_full() };
                return el.opacity(0.45 + 0.55 * step);
            }
            // A cosine beat from 0 (rest) to 1 (peak) and back.
            let lift = (1. - (std::f32::consts::TAU * phase).cos()) / 2.;
            if dots {
                el.relative().top(size * (-0.12 * lift)).opacity(0.45 + 0.55 * lift)
            } else {
                el.h(relative(0.3 + 0.7 * lift))
            }
        };
        if motion == LoopMotion::Pulse {
            return if dots { beat } else { beat.h_full() }.into_any_element();
        }
        beat.with_animation(
            ("loader-beat", index as usize),
            Animation::new(beat_cycle(a, cycle)).repeat(),
            move |el, delta| pose(el, (delta + 1. - shift).fract()),
        )
        .into_any_element()
    }))
    .into_any_element();
    if motion == LoopMotion::Pulse { pulse("loader-beats-pulse", row) } else { row }
}

/// `orbit`: a dot circling the track once every 1.2s.
fn orbit(a: &Appearance, size: gpui::Pixels, color: gpui::Hsla) -> gpui::AnyElement {
    let radius = size * (9. / 24.);
    let dot = size * 0.25;
    let place = move |el: gpui::Div, turn: f32| -> gpui::Div {
        let angle = std::f32::consts::TAU * turn - std::f32::consts::FRAC_PI_2;
        el.absolute()
            .left(size / 2. + radius * angle.cos() - dot / 2.)
            .top(size / 2. + radius * angle.sin() - dot / 2.)
    };
    let head = div().size(dot).rounded_full().bg(color);
    let pulsing = a.loop_motion() == LoopMotion::Pulse;
    // The orbit already circles at one linear speed, so calm keeps it.
    let head = if pulsing {
        place(head, 0.).into_any_element()
    } else {
        head.with_animation(
            "loader-orbit",
            Animation::new(beat_cycle(a, 3.)).repeat(),
            move |el, delta| place(el, delta),
        )
        .into_any_element()
    };
    let frame = div()
        .relative()
        .size(size)
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .left(size * (1.5 / 24.))
                .top(size * (1.5 / 24.))
                .size(radius * 2. + size * (3. / 24.))
                .rounded_full()
                .border_2()
                .border_color(color.opacity(0.25)),
        )
        .child(head);
    if pulsing { pulse("loader-orbit-pulse", frame) } else { frame.into_any_element() }
}

/// Where the `field` loop is at `phase` (0..1), as the web `reddb-field-*`
/// keyframes: the outline's opacity, how far up the red has filled, and the
/// fill's opacity. Both ends are empty, so the loop has no seam.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FieldPose {
    /// How much of the outline is drawn, 0 to 1.
    drawn: f32,
    outline: f32,
    fill: f32,
    fill_opacity: f32,
}

/// Where the web field loop starts: its `-3.6 × slow` delay on a `6 × slow`
/// cycle, so a fresh loader shows the red field, not an empty frame.
const FIELD_START: f32 = 0.6;

fn field_pose(phase: f32, steady: bool) -> FieldPose {
    let ramp = |from: f32, to: f32| ((phase - from) / (to - from)).clamp(0., 1.);
    // The outline draws in full ink over the first 40%, as the web stroke
    // draws, holds, then gives way to the red. Calm draws it at one speed.
    let draw = ramp(0., 0.4);
    let drawn = if steady { draw } else { draw * draw * (3. - 2. * draw) };
    let outline = 1. - ramp(0.52, 0.6);
    // The red pours in from the bottom on an ease-out, holds, then lets go.
    // Calm pours it at one linear speed.
    let rise = ramp(0.36, 0.58);
    let pour = if steady { rise } else { 1. - (1. - rise).powi(3) };
    FieldPose { drawn, outline, fill: pour, fill_opacity: 1. - ramp(0.85, 1.) }
}

/// `field`: the RedDB field, the symbol's silhouette without the R. Outlined
/// in the muted ink it is a file that could be RedDB but is not yet; it fills
/// with the brand red from the bottom, which means RedDB, holds, and lets go,
/// on the web's cycle. The R is the mark and is never drawn or animated here
/// (brand TRADEMARK.md and ADR 0008). Calm runs the loop at a linear pace;
/// reduced motion pulses the filled field.
fn field(a: &Appearance, size: gpui::Pixels, fill: gpui::Hsla, ink: gpui::Hsla) -> gpui::AnyElement {
    let shape = |path: &'static str, color: gpui::Hsla| {
        div().size(size).flex_shrink_0().child(Icon::default().path(path).with_size(size).text_color(color))
    };
    let frame = div().relative().size(size).flex_shrink_0();
    let motion = a.loop_motion();
    if motion == LoopMotion::Pulse {
        return pulse("loader-field-pulse", frame.child(shape("reddb/icons/reddb-field.svg", fill)));
    }
    let steady = motion == LoopMotion::Steady;
    let cycle = beat_cycle(a, 6.);
    // A start-anchored window opens over the outline, so it draws in.
    let outline = div()
        .absolute()
        .left_0()
        .top_0()
        .h(size)
        .overflow_hidden()
        .child(shape("reddb/icons/reddb-field-outline.svg", ink))
        .with_animation("loader-field-outline", Animation::new(cycle).repeat(), move |el, phase| {
            let pose = field_pose((phase + FIELD_START).fract(), steady);
            el.w(size * pose.drawn).opacity(pose.outline)
        });
    // A bottom-anchored window rises over the still field, so the red fills it.
    let pour = div()
        .absolute()
        .left_0()
        .bottom_0()
        .w(size)
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_end()
        .child(shape("reddb/icons/reddb-field.svg", fill))
        .with_animation("loader-field-fill", Animation::new(cycle).repeat(), move |el, phase| {
            let pose = field_pose((phase + FIELD_START).fract(), steady);
            el.h(size * pose.fill).opacity(pose.fill_opacity)
        });
    frame.child(pour).child(outline).into_any_element()
}

/// How much is done, 0 to 1, as the web `fieldProgress`: a value that is not
/// finite reads 0, and anything outside 0..1 is clamped.
fn field_progress(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0., 1.) } else { 0. }
}

/// The default announced text, as the web `fieldValueText`: 0.42 reads "42%".
fn field_value_text(progress: f32) -> String {
    format!("{}%", (field_progress(progress) * 100.).round() as u8)
}

/// The share of the glyph box a bottom-anchored window covers so that
/// `shown` of the field is red. The field spans 0..100 inside the
/// `-4 -4 108 108` view box, as the web clips the path's own box.
fn field_window(shown: f32) -> f32 {
    (100. * field_progress(shown) + 4.) / 108.
}

/// A determinate `field`: the outline holds in the muted ink and the red
/// fills from the bottom to `shown`. Nothing loops or pulses; the R is never
/// drawn.
fn field_progress_shape(size: gpui::Pixels, shown: f32, fill: gpui::Hsla, ink: gpui::Hsla) -> gpui::AnyElement {
    let shape = |path: &'static str, color: gpui::Hsla| {
        div().size(size).flex_shrink_0().child(Icon::default().path(path).with_size(size).text_color(color))
    };
    let pour = div()
        .absolute()
        .left_0()
        .bottom_0()
        .w(size)
        .h(size * field_window(shown))
        .overflow_hidden()
        .flex()
        .flex_col()
        .justify_end()
        .child(shape("reddb/icons/reddb-field.svg", fill));
    let outline = div().absolute().left_0().top_0().child(shape("reddb/icons/reddb-field-outline.svg", ink));
    div().relative().size(size).flex_shrink_0().child(pour).child(outline).into_any_element()
}

impl RenderOnce for LoadingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let tokens = &appearance.system.tokens;
        let (index, role) = match self.size {
            LoadingIndicatorSize::ExtraSmall | LoadingIndicatorSize::Small => (0, TextRole::Caption),
            LoadingIndicatorSize::Medium => (1, appearance.label_role()),
            LoadingIndicatorSize::Large | LoadingIndicatorSize::ExtraLarge => (2, TextRole::Body),
        };
        let GlyphSpacing { size, gap } = appearance.paired_glyphs()[index];
        let largest = appearance.spatial().icon_size_xl().as_f32();
        let glyph_size = match (self.size, self.label_hidden) {
            (LoadingIndicatorSize::ExtraLarge, false) => largest,
            (LoadingIndicatorSize::ExtraLarge, true) => largest * 1.25,
            // The caption's own mark, alone or beside its text.
            (LoadingIndicatorSize::ExtraSmall, _) | (_, false) => size,
            (_, true) => tokens.loading_icons(appearance.density())[index],
        };
        let palette = appearance.palette();
        let color = tokens
            .measure_colors(appearance.scheme())
            .primary_text
            .unwrap_or(palette.primary);
        let progress = (self.variant == LoadingIndicatorVariant::Field)
            .then_some(self.value)
            .flatten()
            .map(field_progress);
        // The fill counts toward each new value and never shows more than is done.
        let shown = progress.map(|target| {
            let reading = super::motion::count_toward(self.id.clone(), f64::from(target), appearance, window, cx);
            field_progress(reading as f32).min(target)
        });
        let root = div().id(self.id).test_support().aria_label(self.label.clone());
        let root = match progress {
            Some(progress) => root
                .role(Role::ProgressIndicator)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(100.)
                .aria_numeric_value(f64::from((progress * 100.).round()))
                .aria_value(self.value_text.clone().unwrap_or_else(|| field_value_text(progress).into())),
            None => root.role(Role::Status),
        };
        // The web root is `inline-flex items-center justify-center`: given more
        // room than it needs, such as stretched in a column, it centres the
        // glyph and the label.
        root
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(px(gap))
            .font_family(appearance.sans_family())
            .type_role_tight(appearance, role)
            .font_weight(FontWeight::NORMAL)
            .text_color(palette.muted.gpui())
            .child(div().id("loading-indicator-glyph").test_support().flex_shrink_0().child(match self.variant {
                LoadingIndicatorVariant::Spinner => spinner(appearance, px(glyph_size), color.gpui()),
                LoadingIndicatorVariant::Orbit => orbit(appearance, px(glyph_size), color.gpui()),
                LoadingIndicatorVariant::Field => match shown {
                    Some(shown) => field_progress_shape(px(glyph_size), shown, palette.primary.gpui(), palette.muted.gpui()),
                    None => field(appearance, px(glyph_size), palette.primary.gpui(), palette.muted.gpui()),
                },
                variant => beats(appearance, variant, px(glyph_size), color.gpui()),
            }))
            .children((!self.label_hidden).then_some(self.label))
    }
}

#[cfg(test)]
mod tests {
    use super::{FIELD_START, field_pose, field_progress, field_value_text, field_window};

    #[test]
    fn a_determinate_field_clamps_its_value_and_reads_it_as_a_percentage() {
        assert_eq!(field_progress(-0.2), 0.);
        assert_eq!(field_progress(1.7), 1.);
        assert_eq!(field_progress(f32::NAN), 0.);
        assert_eq!(field_value_text(0.424), "42%");
        assert_eq!(field_value_text(2.), "100%");
    }

    #[test]
    fn the_fill_window_reds_exactly_the_share_of_the_field_the_web_clips() {
        // The field spans 0..100 in a -4..104 box: empty covers only the
        // margin below it, full reaches the field's top edge.
        assert!((field_window(0.) - 4. / 108.).abs() < 1e-6);
        assert!((field_window(1.) - 104. / 108.).abs() < 1e-6);
        // Half done: the window's top edge sits on the field's middle, 50.
        let top = 104. - 108. * field_window(0.5);
        assert!((top - 50.).abs() < 1e-4);
    }

    #[test]
    fn the_field_loop_starts_and_ends_empty_and_rests_filled() {
        for steady in [false, true] {
            let start = field_pose(0., steady);
            assert_eq!((start.drawn, start.fill), (0., 0.));
            assert_eq!(field_pose(1., steady).fill_opacity, 0.);
            // 60% of the cycle: the red has filled and the outline is gone.
            let rest = field_pose(0.6, steady);
            assert_eq!((rest.outline, rest.fill, rest.fill_opacity), (0., 1., 1.));
        }
        // Calm pours at one linear speed: halfway through the pour, half full.
        assert!((field_pose(0.47, true).fill - 0.5).abs() < 1e-5);
        assert!(field_pose(0.47, false).fill > 0.8);
    }

    #[test]
    fn a_fresh_field_starts_where_the_web_one_does_filled() {
        // The web delays the loop by -3.6 of its 6 slow beats.
        assert!((FIELD_START - 3.6 / 6.).abs() < 1e-6);
        for steady in [false, true] {
            let first = field_pose(FIELD_START, steady);
            assert_eq!((first.fill, first.fill_opacity), (1., 1.));
        }
    }

    #[test]
    fn the_outline_draws_in_full_ink_as_the_web_stroke() {
        for steady in [false, true] {
            let early = field_pose(0.1, steady);
            assert_eq!(early.outline, 1.);
            assert!(early.drawn > 0. && early.drawn < 1.);
            assert_eq!(field_pose(0.4, steady).drawn, 1.);
        }
    }
}

#[cfg(test)]
mod layout_tests {
    use super::LoadingIndicator;
    use crate::{
        Appearance, Scheme,
        base::{Card, CollectionFeedback, CollectionState},
    };
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, InteractiveElement as _, IntoElement,
        ParentElement as _, Render, Styled as _, TestSupportExt as _, Window, WindowBounds,
        WindowOptions, div, open_window, platform, point, px, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Frame {
        appearance: Appearance,
    }

    impl Render for Frame {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let frame = |id: &'static str| div().id(id).test_support().w(px(300.));
            a.canvas()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                // Stretched across a column, as a web flex column stretches it.
                .child(
                    frame("stretch")
                        .flex()
                        .flex_col()
                        .child(LoadingIndicator::new(a, "stretched", "Loading").label_hidden(true)),
                )
                // The web Card body is a block, so its inline busy status keeps the start.
                .child(
                    frame("card-frame").child(
                        Card::new(a)
                            .id("card")
                            .busy(true)
                            .busy_label_hidden(true)
                            .child(div().id("card-text").test_support().child("Replicas")),
                    ),
                )
                // Above a list the web status is inline, at the start.
                .child(frame("feed-frame").child(CollectionFeedback::new("feed", CollectionState::Refreshing).body(
                    a,
                    1,
                    "No items",
                    div().child("Item"),
                )))
        }
    }

    fn centre(bounds: Bounds<gpui_kit::Pixels>) -> f32 {
        f32::from(bounds.origin.x) + f32::from(bounds.size.width) / 2.
    }

    #[test]
    fn a_stretched_indicator_centres_its_glyph_as_the_web_one_does_and_a_card_or_list_status_keeps_the_start() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let handle = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(600.), px(600.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Frame { appearance }),
            )
            .unwrap()
            .0
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let stretch = window.find("stretch").bounds();
            let glyph = window.within("stretch").find("loading-indicator-glyph").bounds();
            assert!((centre(glyph) - centre(stretch)).abs() < 0.5, "{glyph:?} in {stretch:?}");
            let text = window.find("card-text").bounds();
            let glyph = window.within("card-frame").find("loading-indicator-glyph").bounds();
            assert!((glyph.origin.x - text.origin.x).abs() < px(0.5), "{glyph:?} beside {text:?}");
            let feed = window.find("feed-frame").bounds();
            let glyph = window.within("feed-frame").find("loading-indicator-glyph").bounds();
            assert!((glyph.origin.x - feed.origin.x).abs() < px(0.5), "{glyph:?} in {feed:?}");
        })
        .unwrap();
    }
}
