//! A live input level, and the button that starts and stops recording it.

use super::{Button, ButtonVariant, FieldSize, Tone, button::glyph_extent, feedback, motion, spec_sizes::field_step};
use crate::{Appearance, ControlSize, IconName, specs::{SpecSlot, audio_meter as spec}};
use gpui_kit::{
    App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, PathBuilder, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

/// What an AudioMeter draws, as the web's `mode`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AudioMeterMode {
    /// The current level, as segments that light one after another.
    #[default]
    Level,
    /// The last samples, as a line around silence.
    Waveform,
}

/// A live input level, as the web's: a sunken card with the label and the level
/// over a track of segments that light in success, then warning, then danger.
/// `compact` keeps only a short track of six thinner segments, for inline use
/// such as `VoiceInput`'s button. The application owns the capture and its timing.
#[derive(IntoElement)]
pub struct AudioMeter {
    appearance: Appearance,
    id: ElementId,
    value: f32,
    label: SharedString,
    mode: AudioMeterMode,
    samples: Vec<f32>,
    compact: bool,
    size: FieldSize,
}

impl AudioMeter {
    /// `value` is the linear level from 0 (silence) to 1 (full scale).
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            value: if value.is_finite() { value.clamp(0., 1.) } else { 0. },
            label: "Input level".into(),
            mode: AudioMeterMode::Level,
            samples: Vec::new(),
            compact: false,
            size: FieldSize::Md,
        }
    }

    /// The accessible name and visible label; "Input level" by default, as the web's.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The current level, or a waveform of `samples`.
    pub fn mode(mut self, mode: AudioMeterMode) -> Self {
        self.mode = mode;
        self
    }

    /// Oldest to newest signed samples from -1 to 1, the last 128 of which a waveform draws.
    pub fn samples(mut self, samples: impl IntoIterator<Item = f32>) -> Self {
        self.samples = samples.into_iter().collect();
        self
    }

    /// The short inline track without the card or the summary.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The size of the text, the inset and the segments together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

/// How many segments the web's track has, and from which segment each tone lights.
fn audio_segments(compact: bool) -> (usize, usize, usize) {
    if compact { (6, 4, 5) } else { (20, 15, 18) }
}

/// The values a waveform draws, as the web's `audioWaveform`: the last 128, within full scale;
/// silence is a flat line.
fn waveform_values(samples: &[f32]) -> Vec<f32> {
    let recent = &samples[samples.len().saturating_sub(128)..];
    let level = |sample: &f32| if sample.is_finite() { sample.clamp(-1., 1.) } else { 0. };
    match recent {
        [] => vec![0., 0.],
        [only] => vec![level(only); 2],
        many => many.iter().map(level).collect(),
    }
}

/// How much light each segment still gives, 0 to 1. One the level reaches is lit at once; one it
/// leaves fades over the pop spring's run, as the web's segment does. Nothing fades on the first
/// render, at calm and under reduced motion.
fn segment_light(id: ElementId, lit: usize, count: usize, a: &Appearance, window: &mut Window, cx: &mut App) -> Vec<f32> {
    let now = cx.background_executor().now();
    let state = window.use_keyed_state((id, "light"), cx, |_, _| (now, RefCell::new((lit, vec![None::<Duration>; count]))));
    let run = a.pop().map(|(_, run)| run).filter(|run| !run.is_zero());
    let (light, fading) = {
        let (epoch, memory) = state.read(cx);
        let time = now.duration_since(*epoch);
        let (before, left) = &mut *memory.borrow_mut();
        left.resize(count, None);
        let mut light = vec![1.; count];
        for (index, left) in left.iter_mut().enumerate() {
            if index < lit {
                *left = None;
                continue;
            }
            if index < *before {
                *left = Some(time);
            }
            let share = left.zip(run).map(|(since, run)| time.saturating_sub(since).as_secs_f32() / run.as_secs_f32());
            light[index] = match share {
                // Tailwind's `ease-out`.
                Some(share) if share < 1. => 1. - motion::eased(share, [0., 0., 0.2, 1.]),
                _ => {
                    *left = None;
                    0.
                }
            };
        }
        *before = lit;
        (light, left.iter().any(Option::is_some))
    };
    if fading {
        window.request_animation_frame();
    }
    light
}

/// The samples as a line around silence, across the whole width.
fn waveform(samples: &[f32], ink: Hsla, height: Pixels) -> impl IntoElement {
    let values = waveform_values(samples);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let at = |share: f32, value: f32| {
                point(bounds.left() + bounds.size.width * share, bounds.top() + bounds.size.height * (0.5 - value * 0.5))
            };
            let mut line = |width: Pixels, color: Hsla, points: &mut dyn Iterator<Item = (f32, f32)>| {
                let mut path = PathBuilder::stroke(width);
                for (index, (share, value)) in points.enumerate() {
                    if index == 0 { path.move_to(at(share, value)) } else { path.line_to(at(share, value)) }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            line(px(1.), ink.opacity(0.25), &mut [(0., 0.), (1., 0.)].into_iter());
            let last = (values.len() - 1) as f32;
            line(px(2.), ink, &mut values.iter().enumerate().map(|(index, value)| (index as f32 / last, *value)));
        },
    )
    .w_full()
    .h(height)
}

impl RenderOnce for AudioMeter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = spec::resolve(spec::Props {
            size: field_step!(spec, self.size),
            compact: if self.compact { spec::Compact::True } else { spec::Compact::False },
        });
        let percent = (self.value * 100.).round() as i64;
        let ink = a.palette().ink.gpui();
        let drawing = match self.mode {
            AudioMeterMode::Waveform => {
                waveform(&self.samples, ink, slots.waveform.resolve_height(a).unwrap_or_default()).into_any_element()
            }
            AudioMeterMode::Level => {
                let (count, warning, danger) = audio_segments(self.compact);
                let lit = (self.value * count as f32).ceil() as usize;
                let light = segment_light(self.id.clone(), lit, count, a, window, cx);
                slots
                    .track
                    .apply(div(), a)
                    // A compact track is as wide as the control one step up, its segments 2px apart.
                    .when(self.compact, |track| track.gap(px(2.)).w(a.control_height(Some(self.size.above()))))
                    .children(light.into_iter().enumerate().map(|(index, light)| {
                        let tone = if index >= danger {
                            Tone::Danger
                        } else if index >= warning {
                            Tone::Warning
                        } else {
                            Tone::Success
                        };
                        let ink = feedback::colors(a, tone).foreground.gpui();
                        let face = SpecSlot { radius: slots.segment.radius, ..SpecSlot::default() };
                        let face = face.apply(div(), a).size_full().bg(ink.opacity(light));
                        slots.segment.apply(div(), a).when(light > 0., |segment| segment.child(face))
                    }))
                    .into_any_element()
            }
        };
        let summary = (!self.compact).then(|| {
            slots
                .summary
                .apply(div(), a)
                .items_baseline()
                .font_family(a.sans_family())
                .child(self.label.clone())
                .child(slots.value.apply_text(div(), a).child(format!("{percent}%")))
        });
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Meter)
            .aria_label(self.label)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value(percent as f64)
            .aria_value(SharedString::from(format!("{percent}%")))
            .children(summary)
            .child(drawing)
    }
}

type Change = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A microphone button, as the web's: pressed while the application records, with the level beside
/// the glyph. It asks for a change and draws what it is given; the application owns the capture.
#[derive(IntoElement)]
pub struct VoiceInput {
    appearance: Appearance,
    id: ElementId,
    recording: bool,
    value: f32,
    label: SharedString,
    disabled: bool,
    size: Option<ControlSize>,
    on_recording_change: Option<Change>,
}

impl VoiceInput {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, recording: bool) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            recording,
            value: 0.,
            label: "Voice input".into(),
            disabled: false,
            size: None,
            on_recording_change: None,
        }
    }

    /// The linear input level from 0 to 1, shown while recording.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// The accessible name, the same whether it records or not. Defaults to "Voice input".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Prevents activation while recording is unavailable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The size of the button, its glyph and its level, relative to Density. Defaults to the
    /// group's it stands in, else `Md`.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Called with whether to record when the button is pressed.
    pub fn on_recording_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_recording_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for VoiceInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let size = self.size.unwrap_or(a.control_size());
        let recording = self.recording;
        // The level comes in when recording starts, never with the first render.
        let state = if recording { "recording" } else { "ready" };
        let arrival = motion::text_arrival((self.id.clone(), "level").into(), state, a, window, cx).filter(|_| recording);
        let glyph = div()
            .flex_none()
            .when(recording, |glyph| glyph.text_color(feedback::colors(a, Tone::Danger).foreground.gpui()))
            .child(IconName::Mic.render(glyph_extent(a, size)));
        let level = recording.then(|| {
            let meter = AudioMeter::new(a, (self.id.clone(), "meter"), self.value).compact(true).size(FieldSize::within(size));
            div()
                .flex_none()
                .when_some(arrival, |level, frame| level.relative().top(frame.offset).opacity(frame.opacity))
                .child(meter)
        });
        Button::new(a, self.id, self.label)
            .variant(ButtonVariant::Secondary)
            .size(size)
            .disabled(self.disabled)
            .pressed(recording)
            .contents([Some(glyph), level].into_iter().flatten())
            .when_some(self.on_recording_change, |button, change| {
                button.on_click(move |_, window, cx| change(!recording, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{audio_segments, waveform_values};

    /// The web's track: twenty segments, warning from the sixteenth and danger from
    /// the nineteenth; compact keeps six, warning from the fifth and danger the sixth.
    #[test]
    fn an_audio_meter_lights_the_web_s_segments() {
        assert_eq!(audio_segments(false), (20, 15, 18));
        assert_eq!(audio_segments(true), (6, 4, 5));
    }

    /// `kits/base/test/audio-feedback.test.ts` holds the web's to the same.
    #[test]
    fn a_waveform_keeps_the_last_samples_within_full_scale() {
        assert_eq!(waveform_values(&[-2., 0., 2., f32::NAN]), [-1., 0., 1., 0.]);
        assert_eq!(waveform_values(&[]), [0., 0.]);
        assert_eq!(waveform_values(&[0.5]), [0.5, 0.5]);
        assert_eq!(waveform_values(&[0.; 200]).len(), 128);
    }
}
