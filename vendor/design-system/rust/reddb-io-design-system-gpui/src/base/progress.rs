use super::{FieldSize, meter::normalize, parts::Block, segments::Segments, spec_sizes::field_step};
use crate::{Appearance, Color, TextRole, TypeRole as _, specs::progress as spec};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    base::{
        LogicalStyledExt as _, ProgressIndicator, ProgressTrack,
        Transition,
        plot::shape::{Arc, ArcData},
        transition,
    },
    canvas,
    component::ActiveTheme as _,
    div, point,
    prelude::FluentBuilder as _,
    px, relative, size,
};
use gpui_kit as gpui;
use std::{f32::consts::TAU, time::Duration};

/// Semantic meaning shared by Base feedback and measurement components.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

/// What a progress bar or a ring is given: a value over its range, and how it is written.
struct Reading {
    value: Option<f64>,
    min: f64,
    max: f64,
    label: SharedString,
    format: Option<Box<dyn Fn(f64) -> SharedString>>,
    tone: Tone,
}

/// A [`Reading`] inside its range. `known` is `None` for work without a known total.
struct Measured {
    min: f64,
    max: f64,
    value: f64,
    known: Option<f64>,
    said: SharedString,
}

impl Reading {
    fn new(value: Option<f64>, label: SharedString) -> Self {
        Self { value: value.filter(|value| value.is_finite()), min: 0., max: 100., label, format: None, tone: Tone::Neutral }
    }

    fn measured(&self) -> Measured {
        let (min, max, value, percent) = normalize(self.min, self.max, self.value.unwrap_or(self.min));
        let said = match &self.format {
            Some(format) => format(value),
            None => format!("{:.0}%", percent.round()).into(),
        };
        Measured { min, max, value, known: self.value.map(|_| percent), said }
    }

    /// The element assistive technology reads: the value over the range it was given.
    fn root(&self, id: ElementId, measured: &Measured) -> Block {
        div()
            .id(id)
            .test_support()
            .role(Role::ProgressIndicator)
            .aria_label(self.label.clone())
            .aria_min_numeric_value(measured.min)
            .aria_max_numeric_value(measured.max)
            .when(measured.known.is_some(), |root| root.aria_numeric_value(measured.value).aria_value(measured.said.clone()))
    }
}

pub(super) fn measure_colors(appearance: &Appearance, tone: Tone) -> (Hsla, Hsla) {
    let palette = appearance.palette();
    let colors = appearance.system.tokens.measure_colors(appearance.scheme());
    let fill = match tone {
        Tone::Neutral => palette.ink,
        Tone::Info => colors.info,
        Tone::Success => palette.success,
        Tone::Warning => colors.warning,
        Tone::Danger => palette.danger,
    };
    (colors.muted_surface.gpui(), fill.gpui())
}

/// Where the indeterminate sweep starts, as the web's negative delay places it.
const SWEEP_START: f32 = 0.4;

pub(super) fn animated_percent(
    appearance: &Appearance,
    id: &ElementId,
    value: f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    if appearance.motion() == crate::MotionLevel::Calm {
        return value.clamp(0., 100.);
    }
    let motion = cx.theme().motion_tokens();
    let transition_style =
        Transition::new(motion.duration_normal).easing(motion.easing_move.clone());
    transition(
        (id.clone(), "progress-value"),
        value,
        transition_style,
        window,
        cx,
    )
    .clamp(0., 100.)
}

/// Linear progress with a density-sized track and an accessible label.
#[derive(IntoElement)]
pub struct Progress {
    appearance: Appearance,
    id: ElementId,
    reading: Reading,
    summary: bool,
    size: FieldSize,
    segments: Segments,
}

impl Progress {
    /// Creates a progress bar over 0 through 100. Use `None` for work without a known total.
    /// A finite value stays inside the range and a non-finite one renders as indeterminate.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<f64>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            reading: Reading::new(value, label.into()),
            summary: false,
            size: FieldSize::default(),
            segments: Segments::default(),
        }
    }

    /// The lowest and the highest value, such as 0 and the number of files. Defaults to 0 and 100.
    pub fn range(mut self, min: f64, max: f64) -> Self {
        (self.reading.min, self.reading.max) = (min, max);
        self
    }

    /// The size of the bar, its label and its value together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the semantic tone. The default uses neutral ink.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.reading.tone = tone;
        self
    }

    /// Writes a known value, inside its range, in place of its rounded percentage.
    pub fn format_value(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.reading.format = Some(Box::new(format));
        self
    }

    /// Shows the supplied label and, for known progress, its value.
    pub fn summary(mut self, summary: bool) -> Self {
        self.summary = summary;
        self
    }

    /// Draws a known value in this many equal parts, 128 at most. The value itself stays exact.
    pub fn segments(mut self, count: usize) -> Self {
        self.segments.count = Some(count);
        self
    }

    /// How many [`Self::segments`] stand on one line. All of them by default.
    pub fn segment_columns(mut self, columns: usize) -> Self {
        self.segments.columns = Some(columns);
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        // The Spec's track and reading, drawn the same on the web at each size.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let track = slots.track;
        let thickness = track.resolve_thickness(appearance).unwrap_or(px(8.));
        let measured = self.reading.measured();
        let full = measured.known.is_some_and(|percent| percent >= 100.);
        let slide = cx.theme().motion_tokens().duration_normal;
        let swell = super::motion::bar_finished(appearance, self.id.clone(), full, slide, window, cx).unwrap_or(1.);
        // It grows the same outset above and below, and gives it back as a margin.
        let out = thickness * ((swell - 1.) / 2.);
        let radius = thickness / 2.;
        let (ground, fill_color) = measure_colors(appearance, self.reading.tone);
        let shown = measured.known.map(|percent| animated_percent(appearance, &self.id, percent as f32, window, cx));
        let parts = shown.and_then(|percent| self.segments.track(appearance, percent, thickness, out, ground, fill_color, cx));
        let indicator = ProgressIndicator::new()
            .h_full()
            .rounded(radius)
            .bg(fill_color);
        let indicator = if let Some(percent) = shown {
            indicator
                .absolute()
                .inset_s(px(0.), cx)
                .top_0()
                .w(relative(percent / 100.))
                .into_any_element()
        } else {
            // A third of the track sweeps across on an ease-in-out, as the web's
            // `reddb-progress-sweep` does. Calm sweeps it at one constant speed;
            // reduced motion pulses it mid-track. It never rests. Like the web's
            // `-1.6 × slow` delay on a `4 × slow` sweep, it starts 40% in.
            let indicator = indicator.absolute().top_0().w(relative(1. / 3.));
            let cycle = Duration::from_secs_f32(1.6 * appearance.motion_tempo());
            match appearance.loop_motion() {
                crate::LoopMotion::Pulse => indicator
                    .left(relative(1. / 3.))
                    .with_animation(
                        "progress-pulse",
                        Animation::new(Duration::from_secs(2)).repeat(),
                        |indicator, phase| indicator.opacity(crate::LoopMotion::pulse_opacity(phase)),
                    )
                    .into_any_element(),
                crate::LoopMotion::Steady => indicator
                    .with_animation(
                        "progress-sweep-steady",
                        Animation::new(cycle).repeat(),
                        |indicator, phase| {
                            let phase = (phase + SWEEP_START).fract();
                            indicator.left(relative(-1. / 3. + 4. / 3. * phase))
                        },
                    )
                    .into_any_element(),
                crate::LoopMotion::Lively => {
                    indicator
                        .with_animation(
                            "progress-sweep",
                            Animation::new(cycle).repeat(),
                            |indicator, phase| {
                                let phase = (phase + SWEEP_START).fract();
                                let eased = phase * phase * (3. - 2. * phase);
                                let edge = (1. - (phase * TAU).cos()) / 2.;
                                indicator
                                    .left(relative(-1. / 3. + 4. / 3. * eased))
                                    .opacity(0.75 + 0.25 * edge)
                            },
                        )
                        .into_any_element()
                }
            }
        };
        self.reading
            .root(self.id, &measured)
            .w_full()
            .flex()
            .flex_col()
            .gap(slots.root.resolve_gap(appearance).unwrap_or_default())
            .when(self.summary, |root| {
                root.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(appearance.spatial().gap_md())
                        .font_family(appearance.sans_family())
                        .child(slots.label.apply_text(div(), appearance).min_w_0().truncate().child(self.reading.label.clone()))
                        .when(measured.known.is_some(), |summary| {
                            summary.child(slots.value.apply_text(div(), appearance).flex_shrink_0().child(measured.said.clone()))
                        }),
                )
            })
            .child(match parts {
                Some(parts) => parts.w_full().into_any_element(),
                None => track
                    .apply_styled(ProgressTrack::new(), appearance)
                    .h(thickness + out * 2.)
                    .my(-out)
                    .relative()
                    .justify_center()
                    .child(indicator)
                    .into_any_element(),
            })
    }
}

/// The reading a ring gives to what stands in its center, as the web's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadialReading {
    /// The value inside its range.
    pub value: f64,
    /// Where it stands in the range, from 0 to 100.
    pub percent: f64,
    /// `false` for work without a known total.
    pub determinate: bool,
}

type Center = Box<dyn FnOnce(RadialReading, &mut Window, &mut App) -> AnyElement>;

/// The web's stroke of three units on a radius of seventeen.
const RING_THICKNESS: f32 = 3. / 17.;

/// Circular progress with a percentage centered in a density-sized ring.
#[derive(IntoElement)]
pub struct RadialProgress {
    appearance: Appearance,
    id: ElementId,
    reading: Reading,
    size: FieldSize,
    diameter: Option<Pixels>,
    thickness: f32,
    color: Option<Color>,
    center: Option<Center>,
}

impl RadialProgress {
    /// Creates a ring over 0 through 100, as tall as two controls. Use `None` for work without a
    /// known total. A finite value stays inside the range and a non-finite one is indeterminate.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<f64>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            reading: Reading::new(value, label.into()),
            size: FieldSize::default(),
            diameter: None,
            thickness: RING_THICKNESS,
            color: None,
            center: None,
        }
    }

    /// The lowest and the highest value. Defaults to 0 and 100.
    pub fn range(mut self, min: f64, max: f64) -> Self {
        (self.reading.min, self.reading.max) = (min, max);
        self
    }

    /// The ring's diameter in pixels, in place of its size's own.
    pub fn diameter(mut self, diameter: Pixels) -> Self {
        self.diameter = Some(diameter);
        self
    }

    /// The ring's width as a share of its outer radius, between 0 and 1. A share outside keeps
    /// the default, `3 / 17`.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = if thickness > 0. && thickness < 1. { thickness } else { RING_THICKNESS };
        self
    }

    /// The ring's diameter and its reading's size, relative to Density. Defaults to `Md`. `Xs`
    /// is as tall as a line and leaves the reading to assistive technology, as on the web.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the semantic tone. The default uses neutral ink.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.reading.tone = tone;
        self
    }

    /// Draws the ring in this color in place of its tone's, such as `Appearance::series_color`.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Writes a known value, inside its range, in place of its rounded percentage.
    pub fn format_value(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.reading.format = Some(Box::new(format));
        self
    }

    /// Draws this in the center in place of the value, such as a [`super::RadialContent`]. It is
    /// clipped to the ring's inside and takes no action: the ring keeps the accessible reading.
    pub fn center<E: IntoElement>(mut self, center: impl FnOnce(RadialReading, &mut Window, &mut App) -> E + 'static) -> Self {
        self.center = Some(Box::new(move |reading, window, cx| center(reading, window, cx).into_any_element()));
        self
    }
}

impl RenderOnce for RadialProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let (track_color, tone_color) = measure_colors(appearance, self.reading.tone);
        let fill_color = self.color.map_or(tone_color, |color| color.gpui());
        let measured = self.reading.measured();
        let thickness = self.thickness;
        // The web's rings. The inset stroke leaves 28/36 of the diameter, so a
        // 4em minimum fits the default "100%" reading.
        let s = appearance.spatial();
        let (ring_height, role) = match self.size {
            FieldSize::Xs => (s.control_height_xs(), None),
            FieldSize::Sm => (s.control_height_sm() * 2., Some(TextRole::Caption)),
            FieldSize::Md => (s.control_height_md() * 2., Some(appearance.label_role())),
            FieldSize::Lg => (s.control_height_lg() * 2.4, Some(TextRole::Body)),
            FieldSize::Xl => (s.control_height_xl() * 3., Some(TextRole::Title)),
        };
        let diameter = role.map_or(ring_height, |role| ring_height.max(appearance.text_size(role) * 4.));
        let diameter = self.diameter.unwrap_or(diameter);
        let center = self.center.map(|center| {
            let reading = RadialReading {
                value: measured.value,
                percent: measured.known.unwrap_or(0.),
                determinate: measured.known.is_some(),
            };
            div()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .size(diameter * ((1. - thickness) * 0.94))
                .child(center(reading, window, cx))
        });
        // The value of an indeterminate ring, and of one as tall as a line, is not drawn.
        let said = (center.is_none() && role.is_some() && measured.known.is_some())
            .then(|| div().relative().child(measured.said.clone()));
        let root = self
            .reading
            .root(self.id.clone(), &measured)
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(diameter)
            .font_family(appearance.sans_family())
            .when_some(role, |root, role| root.type_role(appearance, role))
            .font_weight(FontWeight::MEDIUM)
            .text_color(appearance.palette().ink.gpui())
            .children(center);
        if let Some(percent) = measured.known {
            let sweep = animated_percent(appearance, &self.id, percent as f32, window, cx) / 100. * TAU;
            root.child(ring(track_color, fill_color, thickness, 0., sweep)).children(said).into_any_element()
        } else if appearance.loop_motion() == crate::LoopMotion::Pulse {
            root.child(ring(track_color, fill_color, thickness, 0., TAU / 4.))
                .with_animation(
                    "radial-progress-pulse",
                    Animation::new(Duration::from_secs(2)).repeat(),
                    |root, phase| root.opacity(crate::LoopMotion::pulse_opacity(phase)),
                )
                .into_any_element()
        } else {
            // One linear turn a second, at calm too: it never rests.
            root.with_animation(
                "radial-progress-rotation",
                Animation::new(Duration::from_secs(1)).repeat(),
                move |root, phase| {
                    let start = phase * TAU;
                    root.child(ring(track_color, fill_color, thickness, start, TAU / 4.))
                },
            )
            .into_any_element()
        }
    }
}

/// The ring's track and, over it, the arc from `start`, its two ends round as the web's.
fn ring(track: Hsla, fill: Hsla, thickness: f32, start: f32, sweep: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let radius = bounds.size.width.min(bounds.size.height).as_f32() * 17. / 36.;
            let arc = Arc::new()
                .outer_radius(radius)
                .inner_radius(radius * (1. - thickness));
            arc.paint(&ArcData::new(&(), 0, 100., 0., TAU), track, &bounds, window);
            if sweep <= 0. {
                return;
            }
            arc.paint(
                &ArcData::new(&(), 1, sweep, start, start + sweep),
                fill,
                &bounds,
                window,
            );
            if sweep < TAU {
                let (middle, across) = (radius * (1. - thickness / 2.), px(radius * thickness));
                for angle in [start, start + sweep] {
                    let at = bounds.center() + point(px(middle * angle.sin()), px(-middle * angle.cos()));
                    let end = Bounds::centered_at(at, size(across, across));
                    window.paint_quad(gpui::fill(end, fill).corner_radii(across / 2.));
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
