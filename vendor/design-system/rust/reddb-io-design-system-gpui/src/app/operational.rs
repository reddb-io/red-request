//! The checks a phase has to pass, and the controls of a replay, as the web's `PhaseSummary`
//! and `PlaybackControls`.
use crate::base::parts::{named_state, refusal};
use crate::base::spec_sizes::field_step;
use crate::base::{
    Button, ChoiceSize, FieldSize, Select, SelectOption, Slider, SliderEvent, SliderState, StatusIndicator, Tone, motion,
};
use crate::specs::{phase_summary as phase_summary_spec, playback_controls as playback_spec};
use crate::{Appearance, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, Window,
    div,
};
use std::collections::HashSet;
use std::rc::Rc;

/// What a check has said so far.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GateState {
    #[default]
    Pending,
    Running,
    Passed,
    Failed,
}

impl GateState {
    fn reading(self) -> (&'static str, Tone) {
        match self {
            Self::Pending => ("Pending", Tone::Neutral),
            Self::Running => ("Running", Tone::Info),
            Self::Passed => ("Passed", Tone::Success),
            Self::Failed => ("Failed", Tone::Danger),
        }
    }
}

/// One check of a phase. Its state is what was observed, never a guess from progress.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseGate {
    pub id: SharedString,
    pub label: SharedString,
    pub state: GateState,
    description: Option<SharedString>,
}

impl PhaseGate {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, state: GateState) -> Self {
        Self { id: id.into(), label: label.into(), state, description: None }
    }

    /// What the check needs, or what it found.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A phase and the checks it has to pass, each with its state.
#[derive(IntoElement)]
pub struct PhaseSummary {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    gates: Vec<PhaseGate>,
    description: Option<SharedString>,
    size: FieldSize,
}

impl PhaseSummary {
    /// Every check needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        gates: impl IntoIterator<Item = PhaseGate>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            gates: gates.into_iter().collect(),
            description: None,
            size: FieldSize::default(),
        }
    }

    /// The size of the names, the notes, the states and the space between checks, relative to
    /// Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The application's own reading of the whole phase.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl RenderOnce for PhaseSummary {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let mut seen = HashSet::new();
        if !self.gates.iter().all(|gate| !gate.id.is_empty() && seen.insert(&gate.id)) {
            return refusal(a, self.id, self.label, "Every check needs an id of its own.");
        }
        // The Spec's text and space between checks, as on the web at each size.
        let slots = phase_summary_spec::resolve(phase_summary_spec::Props { size: field_step!(phase_summary_spec, self.size) });
        let role = slots.name.resolve_role(a).unwrap_or(TextRole::Body);
        let gap = slots.row.resolve_gap(a).unwrap_or_default();
        // The phase's own reading, when it changes while the phase is watched, comes in as a new
        // row does.
        let said = ElementId::from((self.id.clone(), "description"));
        let arrival = motion::text_arrival(said, self.description.as_deref().unwrap_or_default(), a, window, cx);
        let note = |text: SharedString| slots.description.apply_text(div(), a).child(text);
        let gates = self.gates.into_iter().map(|gate| {
            let (reading, tone) = gate.state.reading();
            let state = StatusIndicator::new(a, reading).id((self.id.clone(), format!("state-{}", gate.id))).tone(tone);
            let name = slots.name.apply_text(div(), a).child(gate.label.clone());
            let row = named_state(a, name, role, state, self.size, gap, window);
            div()
                .id((self.id.clone(), gate.id))
                .test_support()
                .role(Role::ListItem)
                .aria_label(format!("{}: {reading}", gate.label))
                .flex()
                .flex_col()
                .min_w_0()
                .child(row)
                .children(gate.description.map(note))
        });
        let gates = slots.list.apply(div(), a).flex_col().children(gates.collect::<Vec<_>>());
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .w_full()
            .flex_col()
            .child(slots.title.apply_text(div(), a).child(self.label))
            .children(self.description.map(|text| {
                note(text).when_some(arrival, |said, frame| said.relative().top(frame.offset).opacity(frame.opacity))
            }))
            .child(gates)
            .into_any_element()
    }
}

/// The speeds a replay runs at.
const SPEEDS: [(f32, &str, &str); 4] = [(0.5, "0.5", "0.5×"), (1., "1", "1×"), (2., "2", "2×"), (4., "4", "4×")];

type Report<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
type Step = Rc<dyn Fn(&mut Window, &mut App)>;

/// The speed's menu and the position's track, and whom they answer to in this frame.
struct Transport {
    speed: Select,
    seek: Entity<SliderState>,
    end: f32,
    on_position: Option<Report<f32>>,
    on_speed: Option<Report<f32>>,
    _heard: [Subscription; 2],
}

impl Transport {
    fn new(a: &Appearance, end: f32, position: f32, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let options = SPEEDS.map(|(_, value, label)| SelectOption::new(value, label));
        let speed = Select::new(a, options, window, cx);
        let seek = cx.new(|_| SliderState::new().min(0.).max(end.max(1.)).step(1.).default_value(position));
        let chosen = speed.selection().on_change(window, cx, |transport, value, window, cx| {
            let speed = SPEEDS.iter().find(|(_, name, _)| value.is_some_and(|value| value == name));
            if let Some((report, (speed, ..))) = transport.on_speed.clone().zip(speed) {
                report(*speed, window, cx);
            }
        });
        let moved = cx.subscribe_in(&seek, window, |transport, _, event, window, cx| {
            if let (SliderEvent::Change(value), Some(report)) = (event, transport.on_position.clone()) {
                report(value.end(), window, cx);
            }
        });
        Self { speed, seek, end, on_position: None, on_speed: None, _heard: [chosen, moved] }
    }
}

/// Play, step, speed and position of a replay the application runs. The component starts no
/// clock: it asks, and draws what it is given.
#[derive(IntoElement)]
pub struct PlaybackControls {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    playing: bool,
    position: f32,
    duration: f32,
    speed: f32,
    size: FieldSize,
    on_playing_change: Option<Report<bool>>,
    on_position_change: Option<Report<f32>>,
    on_speed_change: Option<Report<f32>>,
    on_step: Option<Step>,
}

impl PlaybackControls {
    /// `position` and `duration` are in the same unit.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        playing: bool,
        position: f32,
        duration: f32,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            playing,
            position,
            duration,
            speed: 1.,
            size: FieldSize::default(),
            on_playing_change: None,
            on_position_change: None,
            on_speed_change: None,
            on_step: None,
        }
    }

    /// 0.5, 1, 2 or 4 times the pace.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// The size of the commands, the speed's menu, the track and the space between them,
    /// relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Asks to play or to pause. Without it the button is disabled.
    pub fn on_playing_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_playing_change = Some(Rc::new(change));
        self
    }

    /// Asks for a position. Without it the track is disabled.
    pub fn on_position_change(mut self, change: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_position_change = Some(Rc::new(change));
        self
    }

    /// Asks for a speed. Without it the menu is disabled.
    pub fn on_speed_change(mut self, change: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_speed_change = Some(Rc::new(change));
        self
    }

    /// Asks for one step. Without it the button is disabled.
    pub fn on_step(mut self, step: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Rc::new(step));
        self
    }
}

impl RenderOnce for PlaybackControls {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's space between the parts, as on the web at each size.
        let slots = playback_spec::resolve(playback_spec::Props { size: field_step!(playback_spec, self.size) });
        let controls = self.size.controls();
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let end = if self.duration.is_finite() { self.duration.max(0.) } else { 0. };
        let position = if self.position.is_finite() { self.position.clamp(0., end.max(1.)).round() } else { 0. };
        let transport = window.use_keyed_state(part("transport"), cx, |window, cx| Transport::new(a, end, position, window, cx));
        if transport.read(cx).end != end {
            transport.update(cx, |transport, cx| *transport = Transport::new(a, end, position, window, cx));
        }
        transport.update(cx, |transport, cx| {
            (transport.on_position, transport.on_speed) = (self.on_position_change.clone(), self.on_speed_change.clone());
            if transport.seek.read(cx).value().end() != position {
                transport.seek.update(cx, |seek, cx| seek.set_value(position, window, cx));
            }
            let given = SPEEDS.iter().find(|(speed, ..)| *speed == self.speed).map(|(_, value, _)| *value);
            if transport.speed.selection().value(cx).map(|value| value.as_ref()) != given {
                transport.speed.selection().set_value(given, window, cx);
            }
        });
        let playing = self.playing;
        // Play becomes Pause and back: the new word comes in as a new row does, in a button that
        // keeps its place.
        let word = if playing { "Pause" } else { "Play" };
        let arrival = motion::text_arrival(part("word"), word, a, window, cx);
        let play = Button::new(a, part("play"), word)
            .size(controls)
            .word_arrival(arrival)
            .disabled(self.on_playing_change.is_none() || end == 0.)
            .when_some(self.on_playing_change, |play, change| play.on_click(move |_, window, cx| change(!playing, window, cx)));
        let step = Button::new(a, part("step"), "Next step")
            .size(controls)
            .disabled(self.on_step.is_none() || playing || self.position >= end)
            .when_some(self.on_step, |button, step| button.on_click(move |_, window, cx| step(window, cx)));
        let speed = transport.read(cx).speed.render(a, part("speed"), "Playback speed");
        let speed = speed.inline(true).size(controls).disabled(self.on_speed_change.is_none());
        let seek = Slider::new(a, part("seek"), "Replay position", &transport.read(cx).seek)
            .size(ChoiceSize::under(controls))
            .beside()
            .format_value(move |value| format!("{value} / {end}").into())
            .disabled(self.on_position_change.is_none() || end == 0.);
        let menu = slots.speed.apply(div(), a).flex_col().w(a.control_height(Some(controls)) * 3.).child(speed);
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .w_full()
            .flex_col()
            .child(slots.actions.apply(div(), a).child(play).child(step).child(menu))
            .child(seek)
    }
}
