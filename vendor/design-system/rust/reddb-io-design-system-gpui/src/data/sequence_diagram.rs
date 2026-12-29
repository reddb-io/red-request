//! SequenceDiagram: the web's `SequenceDiagram.svelte`: messages between participants, in order.
use super::chart_paint::Anchor;
use super::scene::{Face, Label, Mark, Scene, Shape, Stroke, Trail};
use super::visualization::{Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, unique};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

/// Who takes part: a lifeline with its name on top.
#[derive(Clone, Debug)]
pub struct SequenceParticipant {
    id: SharedString,
    label: SharedString,
}

impl SequenceParticipant {
    /// Creates a participant; messages name it by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into() }
    }
}

/// How a message travels.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SequenceMessageKind {
    /// The sender waits: a solid line and a filled head.
    #[default]
    Call,
    /// An answer: a dashed line.
    Return,
    /// The sender goes on: an open head.
    Async,
}

impl SequenceMessageKind {
    fn name(self) -> &'static str {
        match self {
            Self::Call => "call",
            Self::Return => "return",
            Self::Async => "async",
        }
    }
}

/// A message from one participant to another, or to itself.
#[derive(Clone, Debug)]
pub struct SequenceMessage {
    id: SharedString,
    label: SharedString,
    source: SharedString,
    target: SharedString,
    kind: SequenceMessageKind,
    role: SeriesRole,
}

impl SequenceMessage {
    /// Creates a message from the participant `source` to the participant `target`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            source: source.into(),
            target: target.into(),
            kind: SequenceMessageKind::Call,
            role: SeriesRole::One,
        }
    }

    /// A call (the default), its return, or an asynchronous message.
    pub fn kind(mut self, kind: SequenceMessageKind) -> Self {
        self.kind = kind;
        self
    }

    /// Paints the message in a series role; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }
}

/// Participants and the messages between them in order, as the web's SequenceDiagram.
#[derive(IntoElement)]
pub struct SequenceDiagram {
    frame: Frame,
    participants: Vec<SequenceParticipant>,
    messages: Vec<SequenceMessage>,
}

impl SequenceDiagram {
    /// Creates a sequence; the messages are drawn from the top down.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        participants: impl IntoIterator<Item = SequenceParticipant>,
        messages: impl IntoIterator<Item = SequenceMessage>,
    ) -> Self {
        Self {
            frame: Frame::new(appearance, id, label),
            participants: participants.into_iter().collect(),
            messages: messages.into_iter().collect(),
        }
    }

    /// The lifelines go on for half a step after the last message.
    fn steps(count: usize) -> f32 {
        count.max(1) as f32 - 0.5
    }

    fn draw(participants: Vec<SequenceParticipant>, messages: Vec<SequenceMessage>, a: &Appearance) -> Result<Drawn, &'static str> {
        unique(participants.iter().map(|participant| &participant.id), "Each participant needs its own id.")?;
        unique(messages.iter().map(|message| &message.id), "Each message needs its own id.")?;
        let place = |id: &SharedString| {
            participants.iter().position(|participant| participant.id == *id).ok_or("A message names a participant that is not there.")
        };
        let ends = messages
            .iter()
            .map(|message| Ok::<_, &'static str>((place(&message.source)?, place(&message.target)?)))
            .collect::<Result<Vec<_>, _>>()?;
        let rows = messages
            .iter()
            .map(|message| Row {
                id: message.id.clone(),
                label: message.label.clone(),
                value: format!("{} to {}", message.source, message.target).into(),
                description: Some(message.kind.name().into()),
            })
            .collect();

        let palette = a.palette();
        let (ink, muted, surface, line) =
            (palette.ink.gpui(), palette.muted.gpui(), palette.raised.gpui(), palette.border_muted().gpui());
        let paints: Vec<_> = messages.iter().map(|message| a.series_color(message.role).gpui()).collect();
        let scene = move |stage: &Stage| {
            let band = stage.width / participants.len().max(1) as f32;
            let step = (stage.height - 90.) / Self::steps(messages.len());
            let lifeline = |index: usize| (index as f32 + 0.5) * band;
            let mut ground = Vec::with_capacity(participants.len() * 3);
            for (index, participant) in participants.iter().enumerate() {
                let x = lifeline(index);
                ground.push(Shape::Rect {
                    at: (x - band * 0.4, 8.),
                    size: (band * 0.8, 34.),
                    radius: 4.,
                    fill: Some(surface),
                    stroke: Some(Stroke::new(line, 1.)),
                });
                let name = short(&participant.label, (band / 8.) as usize);
                ground.push(Shape::Text(Label::new(name, (x, 30.), ink).anchor(Anchor::Middle).face(Face::Strong)));
                ground.push(Shape::line((x, 42.), (x, stage.height - 8.), Stroke::new(line, 1.).dashed(4., 4.)));
            }
            let mut marks = Vec::with_capacity(messages.len());
            for (index, ((message, &(source, target)), &paint)) in messages.iter().zip(&ends).zip(&paints).enumerate() {
                let (from, to, y) = (lifeline(source), lifeline(target), 76. + index as f32 * step);
                let active = stage.selected == message.id;
                let itself = source == target;
                // A message to itself leaves to the right and comes back 16 lower.
                let track = Trail::new(from, y);
                let track = if itself { track.h(from + 32.).v(y + 16.).h(from) } else { track.h(to) };
                let stroke = Stroke::new(paint, if active { 2.5 } else { 1.5 });
                let (back, tip) = if itself { (7., y + 16.) } else { (if to > from { -7. } else { 7. }, y) };
                let head = Trail::new(to + back, tip - 4.).l(to, tip).l(to + back, tip + 4.);
                let (at, anchor) = if itself { ((from + 38., y - 9.), Anchor::Start) } else { (((from + to) / 2., y - 9.), Anchor::Middle) };
                let room = (((to - from).abs() / 7.) as usize).max(12);
                marks.push(Mark::new(
                    message.id.clone(),
                    format!("{}: {} to {}", message.label, message.source, message.target),
                    vec![
                        track.reach(),
                        track.stroke(if message.kind == SequenceMessageKind::Return { stroke.dashed(5., 4.) } else { stroke }),
                        match message.kind {
                            SequenceMessageKind::Async => head.stroke(Stroke::new(paint, 1.)),
                            _ => head.paint(paint, Stroke::new(paint, 1.)),
                        },
                        Shape::Text(Label::new(short(&message.label, room), at, if active { ink } else { muted }).anchor(anchor)),
                    ],
                ));
            }
            Scene { ground, marks, ..Default::default() }
        };
        Ok(Drawn { scene: Rc::new(scene), rows, legend: Vec::new() })
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.frame.width = Some(width);
        self
    }

    /// The drawing's exact height. Omitted, the size's.
    pub fn height(mut self, height: Pixels) -> Self {
        self.frame.height = Some(height);
        self
    }

    /// The drawing's height in md controls, relative to Density; `Lg` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.frame.size = size;
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key, the legend or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.frame.detail_href = Some(href.into());
        self
    }
}

fn measured_height(height: f32, scale: f32) -> f32 {
    let pixels = (height * scale).round();
    let logical = pixels / scale;
    if logical * scale > pixels { logical.next_down() } else { logical }
}

impl RenderOnce for SequenceDiagram {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // As tall as its messages. In a height the caller set they fill it, a line of text apart at least.
        let (steps, scale) = (Self::steps(self.messages.len()), self.frame.size.scale());
        let set = self.frame.height.is_some();
        let device_scale = window.scale_factor();
        self.frame.content_height = Some(Rc::new(move |_, unit| {
            let height = 90. + steps * if set { 20. } else { (unit * 1.6 * scale).max(24.) };
            measured_height(height, device_scale)
        }));
        let drawn = Self::draw(self.participants, self.messages, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[test]
fn measured_height_survives_the_layout_engines_device_pixel_ceiling() {
    for (height, scale, pixels) in [(109.2, 1., 109.), (112.4, 1., 112.), (130., 1.75, 228.), (112.4, 2., 225.)] {
        assert_eq!((measured_height(height, scale) * scale).ceil(), pixels);
    }
}
