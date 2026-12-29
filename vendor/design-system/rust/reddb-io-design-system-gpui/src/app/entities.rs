//! One entity of a list, and the stages something goes through, as the web's
//! `EntityInspector` and `EntityJourney`.
use crate::base::parts::{measured, own_width, quiet, refusal, text_height};
use crate::base::spec_sizes::field_step;
use crate::base::{Button, ButtonVariant, FieldSize, StatusIndicator, Tone, feedback, motion, status_type};
use crate::specs::{SpecSlot, entity_inspector as inspector_spec, entity_journey as journey_spec};
use crate::{Appearance, ContainerStep, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, accesskit::Toggled, div,
    px, transparent_black,
};
use std::collections::HashSet;
use std::rc::Rc;

/// An entity an inspector can show.
#[derive(Clone, Debug, PartialEq)]
pub struct InspectorEntity {
    pub id: SharedString,
    pub label: SharedString,
    description: Option<SharedString>,
}

impl InspectorEntity {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), description: None }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

type Choose = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// The selected entity of a list, with the way to the one before and the one after.
#[derive(IntoElement)]
pub struct EntityInspector {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<InspectorEntity>,
    selected: Option<SharedString>,
    context: Option<SharedString>,
    previous_label: SharedString,
    next_label: SharedString,
    close_label: SharedString,
    empty_label: SharedString,
    heading_level: u8,
    size: FieldSize,
    on_selected_change: Option<Choose>,
    on_dismiss: Option<Act>,
    actions: Option<AnyElement>,
    children: crate::Children,
}

impl EntityInspector {
    /// `selected` names one of `items`, each with an id of its own. Children are the
    /// application's own details of the selected one.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = InspectorEntity>,
        selected: Option<impl Into<SharedString>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            selected: selected.map(Into::into),
            context: None,
            previous_label: "Previous".into(),
            next_label: "Next".into(),
            close_label: "Close".into(),
            empty_label: "Select an item to inspect".into(),
            heading_level: 2,
            size: FieldSize::default(),
            on_selected_change: None,
            on_dismiss: None,
            actions: None,
            children: crate::Children::new(),
        }
    }

    /// Where the entity belongs, over its title.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    pub fn previous_label(mut self, label: impl Into<SharedString>) -> Self {
        self.previous_label = label.into();
        self
    }

    pub fn next_label(mut self, label: impl Into<SharedString>) -> Self {
        self.next_label = label.into();
        self
    }

    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// The title's level in the document around it, 2 to 6.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level.clamp(2, 6);
        self
    }

    /// The size of the text, the space and the panel's own controls, relative to Density.
    /// Defaults to `Md`. Set it before [`Self::actions_with`], which builds at once.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Asks for another selection. Without it the two buttons are disabled.
    pub fn on_selected_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }

    /// Asks to close. Without it there is no such button.
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(dismiss));
        self
    }

    /// The application's controls under the details.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Builds the application's controls at the panel's own size.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let controls = self.appearance.form_controls().with_control_size(self.size.controls());
        self.actions(build(&controls))
    }
}

impl ParentElement for EntityInspector {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EntityInspector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let mut seen = HashSet::new();
        if !self.items.iter().all(|item| !item.id.is_empty() && seen.insert(&item.id)) {
            return refusal(a, self.id, self.label, "Every entity needs an id of its own.");
        }
        // The Spec's panel, insets and text, as on the web at each size.
        let slots = inspector_spec::resolve(inspector_spec::Props { size: field_step!(inspector_spec, self.size) });
        // Another entity's details come in as a new row does; the first ones are simply there.
        let shown = self.selected.as_ref().filter(|id| seen.contains(id)).cloned().unwrap_or_default();
        let arrival = motion::text_arrival(ElementId::from((self.id.clone(), "details")), &shown, a, window, cx);
        let at = self.items.iter().position(|item| Some(&item.id) == self.selected.as_ref());
        let beside = |step: isize| at.and_then(|at| at.checked_add_signed(step)).and_then(|at| self.items.get(at)).map(|item| item.id.clone());
        let button = |name: &'static str, label: SharedString| {
            Button::new(a, (self.id.clone(), name), label).variant(ButtonVariant::Ghost).size(self.size.header())
        };
        let go = |name, label: &SharedString, to: Option<SharedString>| {
            let act = self.on_selected_change.clone().zip(to);
            button(name, label.clone()).disabled(act.is_none()).when_some(act, |button, (change, to)| {
                button.on_click(move |_, window, cx| change(&to, window, cx))
            })
        };
        let position = format!("{} / {}", at.map_or(0, |at| at + 1), self.items.len());
        let toolbar = slots
            .toolbar
            .apply(div(), a)
            .child(
                slots
                    .navigation
                    .apply(div(), a)
                    .child(go("previous", &self.previous_label, beside(-1)))
                    .child(slots.position.apply_text(div(), a).child(position))
                    .child(go("next", &self.next_label, beside(1))),
            )
            .children(self.on_dismiss.clone().map(|dismiss| {
                button("close", self.close_label.clone()).on_click(move |_, window, cx| dismiss(window, cx))
            }));
        let note = |text: SharedString| slots.context.apply_text(div(), a).child(text);
        let body = slots.body.apply(div(), a).flex_col();
        let body = body.when_some(arrival, |body, frame| body.relative().top(frame.offset).opacity(frame.opacity));
        let body = match at.map(|at| &self.items[at]) {
            None => body.child(note(self.empty_label.clone())),
            Some(entity) => {
                let title = slots
                    .title
                    .apply_text(div(), a)
                    .id((self.id.clone(), "title"))
                    .test_support()
                    .role(Role::Heading)
                    .aria_level(self.heading_level.into())
                    .child(entity.label.clone());
                body.children(self.context.clone().map(note))
                    .child(title)
                    .children(entity.description.clone().map(note))
                    .children(self.children)
                    .children(self.actions.map(|actions| slots.actions.apply(div(), a).child(actions)))
            }
        };
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .w_full()
            .child(toolbar)
            .child(body)
            .into_any_element()
    }
}

/// What was observed of a stage. Choosing one never moves the journey on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum JourneyState {
    Complete,
    Current,
    #[default]
    Upcoming,
    Blocked,
    Failed,
    Skipped,
}

impl JourneyState {
    fn reading(self) -> (&'static str, Tone) {
        match self {
            Self::Complete => ("Completed", Tone::Success),
            Self::Current => ("In progress", Tone::Info),
            Self::Upcoming => ("Upcoming", Tone::Neutral),
            Self::Blocked => ("Blocked", Tone::Warning),
            Self::Failed => ("Failed", Tone::Danger),
            Self::Skipped => ("Skipped", Tone::Neutral),
        }
    }
}

/// One stage of a journey, in the application's words.
#[derive(Clone, Debug, PartialEq)]
pub struct JourneyStage {
    pub id: SharedString,
    pub label: SharedString,
    pub state: JourneyState,
    state_label: Option<SharedString>,
    description: SharedString,
    elapsed: SharedString,
}

impl JourneyStage {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, state: JourneyState) -> Self {
        Self { id: id.into(), label: label.into(), state, state_label: None, description: "".into(), elapsed: "".into() }
    }

    /// The state's name in place of the English one.
    pub fn state_label(mut self, label: impl Into<SharedString>) -> Self {
        self.state_label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// How long the stage took, or when it happened.
    pub fn elapsed(mut self, elapsed: impl Into<SharedString>) -> Self {
        self.elapsed = elapsed.into();
        self
    }

    fn reading(&self) -> SharedString {
        self.state_label.clone().unwrap_or_else(|| self.state.reading().0.into())
    }
}

/// The stages something goes through, side by side where they fit and one under the other
/// where they do not.
#[derive(IntoElement)]
pub struct EntityJourney {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<JourneyStage>,
    selected: Option<SharedString>,
    empty_label: SharedString,
    size: FieldSize,
    on_selected_change: Option<Choose>,
}

impl EntityJourney {
    /// Every stage needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = JourneyStage>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            selected: None,
            empty_label: "No stages observed".into(),
            size: FieldSize::default(),
            on_selected_change: None,
        }
    }

    /// The stage being looked at, whichever one is under way.
    pub fn selected(mut self, selected: Option<impl Into<SharedString>>) -> Self {
        self.selected = selected.map(Into::into);
        self
    }

    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// The size of the text, the marks and the space, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Asks to look at a stage. Without it the stages only read.
    pub fn on_selected_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }
}

/// The heights the label, the state, the description and the time take in one line of stages,
/// so that each starts level with its neighbours', as the web's subgrid sets them.
type Rows = [Pixels; 4];

fn rows(a: &Appearance, slots: &journey_spec::Slots, size: FieldSize, stages: &[JourneyStage], room: Pixels, window: &Window) -> Rows {
    let (state, mark) = status_type(a, size);
    let role = |slot: &SpecSlot| slot.resolve_role(a).unwrap_or(TextRole::Caption);
    let regular = Some(FontWeight::NORMAL);
    stages.iter().fold([px(0.); 4], |tall, stage| {
        let own = [
            text_height(a, role(&slots.label), Some(FontWeight::MEDIUM), &stage.label, room, window),
            text_height(a, state, regular, &stage.reading(), room - mark, window),
            text_height(a, role(&slots.note), regular, &stage.description, room, window),
            text_height(a, role(&slots.elapsed), regular, &stage.elapsed, room, window),
        ];
        std::array::from_fn(|row| tall[row].max(own[row]))
    })
}

/// The least a stage keeps beside others, in `md` control heights, as the web's columns.
fn least(size: FieldSize) -> f32 {
    match size {
        FieldSize::Xs => 3.,
        FieldSize::Sm => 3.5,
        FieldSize::Md => 4.,
        FieldSize::Lg => 5.,
        FieldSize::Xl => 6.,
    }
}

/// How many stages stand side by side in `width`, the web's `auto-fit` over `least`.
fn abreast(width: Pixels, least: Pixels, gap: Pixels, count: usize) -> usize {
    let fit = ((width + gap) / (least.min(width) + gap)).floor() as usize;
    fit.clamp(1, count.max(1))
}

/// How a stage is drawn in this frame: level with its neighbours, its mark's pop and where it
/// is on its way in.
struct Drawn {
    level: Option<Rows>,
    pop: f32,
    arrival: Option<motion::ArrivalFrame>,
}

impl EntityJourney {
    /// The stage's number in its round mark, drawn at `pop` of its size in a space that stays.
    fn marker(a: &Appearance, slots: &journey_spec::Slots, state: JourneyState, number: usize, pop: f32) -> impl IntoElement + use<> {
        let p = a.palette();
        let (ink, muted) = (p.ink.gpui(), p.muted.gpui());
        let toned = |tone| feedback::colors(a, tone).foreground.gpui();
        let square = slots.marker.resolve_box(a).unwrap_or_default();
        let marker = slots.marker.apply(div(), a).size(square * pop).child(number.to_string());
        let marker = match state {
            JourneyState::Complete => marker.bg(ink).text_color(p.canvas.gpui()).border_color(ink),
            JourneyState::Current => marker.border_2().border_color(ink).font_weight(FontWeight::BOLD),
            JourneyState::Upcoming => marker.text_color(muted),
            JourneyState::Blocked => marker.text_color(toned(Tone::Warning)).border_color(toned(Tone::Warning)),
            JourneyState::Failed => marker.text_color(toned(Tone::Danger)).border_color(toned(Tone::Danger)),
            JourneyState::Skipped => marker.text_color(muted).border_dashed(),
        };
        div().flex().flex_none().items_center().justify_center().size(square).child(marker)
    }

    fn stage(&self, a: &Appearance, slots: &journey_spec::Slots, index: usize, drawn: Drawn) -> AnyElement {
        let p = a.palette();
        let stage = &self.items[index];
        let Drawn { level, pop, arrival } = drawn;
        let status = StatusIndicator::new(a, stage.reading()).tone(stage.state.reading().1).size(self.size);
        let status = status.id((self.id.clone(), format!("state-{}", stage.id)));
        let parts = [
            slots.label.apply_text(div(), a).min_w_0().child(stage.label.clone()),
            div().min_w_0().child(status),
            slots.note.apply_text(div(), a).min_w_0().child(stage.description.clone()),
            slots.elapsed.apply_text(div(), a).min_w_0().child(stage.elapsed.clone()),
        ];
        let empty = [false, false, stage.description.is_empty(), stage.elapsed.is_empty()];
        let body = slots.body.apply(div(), a).flex_col();
        let body = body.children(parts.into_iter().enumerate().filter_map(|(row, part)| match level {
            Some(level) => Some(if empty[row] { div().h(level[row]) } else { part.min_h(level[row]) }),
            None => (!empty[row]).then_some(part),
        }));
        let chosen = self.selected.as_ref() == Some(&stage.id);
        let id = ElementId::from((self.id.clone(), stage.id.clone()));
        let name = format!("{}, {}", stage.label, stage.reading());
        let item = match &self.on_selected_change {
            None => div().id(id).test_support().role(Role::ListItem).aria_label(name),
            Some(change) => {
                let (change, stage) = (change.clone(), stage.id.clone());
                quiet(a, id, name, None, move |window, cx| change(&stage, window, cx))
                    .aria_toggled(if chosen { Toggled::True } else { Toggled::False })
            }
        };
        let edge = if chosen { p.ink.gpui() } else { transparent_black() };
        slots
            .item
            .apply_styled(item, a)
            .text_color(p.ink.gpui())
            .when(level.is_some(), |item| item.flex_col())
            .border_1()
            .border_color(edge)
            .when(chosen, |item| item.bg(p.selected.gpui()))
            .when_some(arrival, |item, frame| item.relative().top(frame.offset).opacity(frame.opacity))
            .child(Self::marker(a, slots, stage.state, index + 1, pop))
            .child(body.when(level.is_some(), |body| body.w_full().flex_none()))
            .into_any_element()
    }
}

impl RenderOnce for EntityJourney {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let mut seen = HashSet::new();
        if !self.items.iter().all(|item| !item.id.trim().is_empty() && seen.insert(&item.id)) {
            return refusal(a, self.id, self.label, "Every stage needs an id of its own.");
        }
        // The Spec's text, marks and insets, as on the web at each size.
        let slots = &journey_spec::resolve(journey_spec::Props { size: field_step!(journey_spec, self.size) });
        // Stages observed while the trail is watched come in one stagger step apart, and one
        // whose state changes pops its mark.
        let arriving = motion::row_arrivals(self.id.clone(), self.items.iter().map(|stage| stage.id.clone()), a, window, cx);
        let mut pops = Vec::with_capacity(self.items.len());
        for stage in &self.items {
            let id = ElementId::from((self.id.clone(), format!("mark-{}", stage.id)));
            pops.push(motion::changed_scale(a, id, stage.state as u64, window, cx));
        }
        let stage = |index: usize, level| {
            let arrival = arriving.get(&self.items[index].id).copied();
            self.stage(a, slots, index, Drawn { level, pop: pops[index], arrival })
        };
        let gap = slots.list.resolve_gap(a).unwrap_or_default();
        let width = own_width(&self.id, window, cx);
        let known = *width.read(cx);
        let list = slots.list.apply(div(), a).flex_col();
        let list = match known.filter(|width| *width >= a.container(ContainerStep::Lg)) {
            None => list.children((0..self.items.len()).map(|index| stage(index, None))),
            Some(width) => {
                let columns = abreast(width, a.spatial().control_height_md() * least(self.size), gap, self.items.len());
                let cell = (width - gap * (columns - 1) as f32) / columns as f32;
                let room = cell - slots.item.resolve_inset(a) * 2. - px(2.);
                let lines = self.items.chunks(columns).enumerate().map(|(line, stages)| {
                    let level = rows(a, slots, self.size, stages, room, window);
                    let stages = (0..stages.len()).map(|at| div().w(cell).flex_none().child(stage(line * columns + at, Some(level))));
                    div().flex().gap(gap).children(stages.collect::<Vec<_>>())
                });
                list.children(lines.collect::<Vec<_>>())
            }
        };
        let empty = self.items.is_empty().then(|| slots.note.apply_text(div(), a).child(self.empty_label.clone()));
        let root = div().id(self.id.clone()).test_support().role(Role::List).aria_label(self.label.clone());
        measured(root.w_full().min_w_0().text_color(a.palette().ink.gpui()), width).child(list).children(empty).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_stand_abreast_as_the_webs_grid_fits_them() {
        let fit = |width: f32, count| abreast(px(width), px(128.), px(8.), count);
        assert_eq!([fit(600., 9), fit(536., 9), fit(535., 9), fit(100., 9), fit(600., 2), fit(600., 0)], [4, 4, 3, 1, 2, 1]);
    }
}
