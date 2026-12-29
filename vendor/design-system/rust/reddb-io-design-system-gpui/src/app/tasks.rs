//! A task with its state and progress, alone on a card or in a list, as the web's `TaskCard`
//! and `TaskList`.
use crate::base::parts::{Request, named_state, refusal};
use crate::base::spec_sizes::field_step;
use crate::base::{CollectionState, ContentStateKind, EmptyState, FieldSize, Link, Progress, StatusIndicator, Tone, motion};
use crate::specs::{task_card as task_card_spec, task_list as task_list_spec};
use crate::{Appearance, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::collections::HashSet;
use std::rc::Rc;

/// Where a task stands. The components never start or schedule work.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TaskState {
    #[default]
    Queued,
    Running,
    Paused,
    Blocked,
    Succeeded,
    Failed,
    Cancelled,
}

impl TaskState {
    fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Blocked => "Blocked",
            Self::Succeeded => "Completed",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }

    fn tone(self) -> Tone {
        match self {
            Self::Queued | Self::Paused | Self::Cancelled => Tone::Neutral,
            Self::Running => Tone::Info,
            Self::Blocked => Tone::Warning,
            Self::Succeeded => Tone::Success,
            Self::Failed => Tone::Danger,
        }
    }
}

/// How far a task has come.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reach {
    Percent(f32),
    Unknown,
}

/// One task and what the application knows about it, already in words.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskListItem {
    pub id: SharedString,
    pub title: SharedString,
    pub state: TaskState,
    state_label: Option<SharedString>,
    tone: Option<Tone>,
    description: Option<SharedString>,
    progress: Option<Reach>,
    progress_label: Option<SharedString>,
    worker: Option<SharedString>,
    estimate: Option<SharedString>,
    reason: Option<SharedString>,
    href: Option<SharedString>,
}

impl TaskListItem {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, state: TaskState) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            state,
            state_label: None,
            tone: None,
            description: None,
            progress: None,
            progress_label: None,
            worker: None,
            estimate: None,
            reason: None,
            href: None,
        }
    }

    /// The state's name in place of the English one.
    pub fn state_label(mut self, label: impl Into<SharedString>) -> Self {
        self.state_label = Some(label.into());
        self
    }

    /// The state's emphasis in place of its own.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Progress from 0 to 100. Without it, or [`Self::indeterminate`], there is no track.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(Reach::Percent(progress));
        self
    }

    /// Work without a known total.
    pub fn indeterminate(mut self) -> Self {
        self.progress = Some(Reach::Unknown);
        self
    }

    /// The reading beside the track, when it is not a percentage.
    pub fn progress_label(mut self, label: impl Into<SharedString>) -> Self {
        self.progress_label = Some(label.into());
        self
    }

    pub fn worker(mut self, worker: impl Into<SharedString>) -> Self {
        self.worker = Some(worker.into());
        self
    }

    pub fn estimate(mut self, estimate: impl Into<SharedString>) -> Self {
        self.estimate = Some(estimate.into());
        self
    }

    /// Why the task is blocked, paused or failed.
    pub fn reason(mut self, reason: impl Into<SharedString>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Where the task's name leads.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }
}

type Open = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type Actions = Rc<dyn Fn(&TaskListItem, &mut Window, &mut App) -> AnyElement>;

/// One task: its name and state, and what is known of its progress, worker and reason.
#[derive(IntoElement)]
pub struct TaskCard {
    appearance: Appearance,
    id: ElementId,
    item: TaskListItem,
    surface: bool,
    size: FieldSize,
    actions: Option<AnyElement>,
    on_open: Option<Open>,
}

impl TaskCard {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, item: TaskListItem) -> Self {
        Self { appearance: appearance.clone(), id: id.into(), item, surface: true, size: FieldSize::default(), actions: None, on_open: None }
    }

    /// Draws the card's own surface. `false` sets the same content in a list.
    pub fn surface(mut self, surface: bool) -> Self {
        self.surface = surface;
        self
    }

    /// The size of the text, the space between lines, the state, the progress and the card's
    /// inset, relative to Density. Defaults to `Md`. Set it before [`Self::actions_with`], which
    /// builds at once.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The application's controls under the task.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Builds the application's controls one step below the card's size, as the web's stand.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let controls = self.appearance.with_control_size(self.size.header());
        self.actions(build(&controls))
    }

    /// Opens the task's `href`. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for TaskCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's surface, text and space between lines, as on the web at each size.
        let slots = task_card_spec::resolve(task_card_spec::Props {
            size: field_step!(task_card_spec, self.size),
            surface: if self.surface { task_card_spec::Surface::True } else { task_card_spec::Surface::False },
        });
        let role = slots.title.resolve_role(a).unwrap_or(TextRole::Body);
        let TaskListItem { title, state, href, .. } = &self.item;
        let name = match href.clone() {
            Some(href) => {
                let open = self.on_open.clone();
                let link = Link::new(a, (self.id.clone(), "open"), title.clone(), href, move |href, _, window, cx| match &open {
                    Some(open) => open(href, window, cx),
                    None => cx.open_url(href),
                });
                slots.title.apply(div(), a).child(link.role(role).weight(FontWeight::MEDIUM))
            }
            None => slots.title.apply_text(div(), a).child(title.clone()),
        };
        let status = StatusIndicator::new(a, self.item.state_label.clone().unwrap_or_else(|| state.label().into()));
        let status = status.id((self.id.clone(), "state")).tone(self.item.tone.unwrap_or(state.tone()));
        let header = named_state(a, name, role, status, self.size, slots.header.resolve_gap(a).unwrap_or_default(), window);
        // A reason the task gives while it is watched comes in as a new row does; another task's
        // is simply there.
        let reason = ElementId::from((self.id.clone(), format!("reason-{}", self.item.id)));
        let arrival = motion::text_arrival(reason, self.item.reason.as_deref().unwrap_or_default(), a, window, cx);
        let progress = self.item.progress.map(|reach| {
            let value = match reach {
                Reach::Percent(value) => Some(value.clamp(0., 100.)),
                Reach::Unknown => None,
            };
            let reading = value.map(|value| {
                self.item.progress_label.clone().unwrap_or_else(|| format!("{}%", value.round()).into())
            });
            let track = Progress::new(a, (self.id.clone(), "progress"), format!("{title} progress"), value.map(f64::from));
            let track = track.when_some(reading.clone(), |track, said| track.format_value(move |_| said.clone()));
            slots
                .progress
                .apply(div(), a)
                .child(div().flex_1().min_w_0().child(track.size(self.size)))
                .children(reading.map(|reading| slots.reading.apply_text(div(), a).child(reading)))
        });
        let context = [&self.item.worker, &self.item.estimate];
        let context = context.iter().any(|text| text.is_some()).then(|| {
            slots
                .context
                .apply(div(), a)
                .gap_x(a.spatial().gap_md())
                .gap_y(a.spatial().gap_sm())
                .children(context.into_iter().flatten().map(|text| div().min_w_0().max_w_full().child(text.clone())))
        });
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(title.clone())
            .w_full()
            .flex_col()
            .child(header)
            .children(self.item.description.clone().map(|text| slots.description.apply_text(div(), a).min_w_0().child(text)))
            .children(progress)
            .children(context)
            .children(self.item.reason.clone().map(|text| {
                let reason = slots.reason.apply_text(div(), a).min_w_0().child(text);
                reason.when_some(arrival, |reason, frame| reason.relative().top(frame.offset).opacity(frame.opacity))
            }))
            .children(self.actions.map(|actions| slots.actions.apply(div(), a).child(actions)))
    }
}

/// Tasks one under the other, with the state of the request that loads them.
#[derive(IntoElement)]
pub struct TaskList {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<TaskListItem>,
    request: Request,
    empty_label: SharedString,
    empty_description: Option<SharedString>,
    empty: Option<AnyElement>,
    actions: Option<Actions>,
    on_open: Option<Open>,
}

impl TaskList {
    /// `label` names the list for assistive technology. Every task needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = TaskListItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            request: Request::new("Could not load tasks."),
            empty_label: "No tasks".into(),
            empty_description: None,
            empty: None,
            actions: None,
            on_open: None,
        }
    }

    /// The size of every task, the space between them and what the list says of its request,
    /// relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.request.size = size;
        self
    }

    /// Where the request that loads the tasks stands.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// What a failed request says when the state carries no message of its own.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    pub fn refreshing_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.refreshing = label.into();
        self
    }

    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows;
        self
    }

    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }

    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    pub fn empty_description(mut self, description: impl Into<SharedString>) -> Self {
        self.empty_description = Some(description.into());
        self
    }

    /// Stands in place of the empty state.
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// The application's controls for each task.
    pub fn actions(mut self, actions: impl Fn(&TaskListItem, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }

    /// Opens a task's `href`. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for TaskList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let size = self.request.size;
        let slots = task_list_spec::resolve(task_list_spec::Props { size: field_step!(task_list_spec, size) });
        let mut seen = HashSet::new();
        if !self.items.iter().all(|item| !item.id.is_empty() && seen.insert(&item.id)) {
            return refusal(a, self.id, self.label, "Every task needs an id of its own.");
        }
        let (inset, line) = (slots.item.resolve_padding_y(a), a.palette().border_muted().gpui());
        let count = self.items.len();
        let root = slots.root.apply(div(), a).id(self.id.clone()).test_support().flex_col();
        if let Some(placeholder) = self.request.placeholder(a, &self.id, self.empty_label.clone(), count) {
            let vacant = self.request.state.view(count).placeholder == Some(ContentStateKind::Empty);
            let empty = self.empty.or_else(|| {
                // One step quieter than the list, as on the web.
                let quieter = match size {
                    FieldSize::Xs | FieldSize::Sm => FieldSize::Xs,
                    FieldSize::Md => FieldSize::Sm,
                    FieldSize::Lg => FieldSize::Md,
                    FieldSize::Xl => FieldSize::Lg,
                };
                let empty = EmptyState::new(a, (self.id.clone(), "empty"), self.empty_label).size(quieter);
                Some(self.empty_description.into_iter().fold(empty, EmptyState::description).into_any_element())
            });
            let placeholder = placeholder.label(self.label);
            return root.child(if vacant { empty.into_iter().fold(placeholder, |state, empty| state.empty(empty)) } else { placeholder }).into_any_element();
        }
        let over = self.request.over(a, &self.id, count);
        // Tasks that join the list while it is watched come in one stagger step apart.
        let arriving = motion::row_arrivals(self.id.clone(), self.items.iter().map(|item| item.id.clone()), a, window, cx);
        let rows: Vec<Div> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let actions = self.actions.as_ref().map(|actions| actions(&item, window, cx));
                let frame = arriving.get(&item.id).copied();
                let mut card = TaskCard::new(a, (self.id.clone(), item.id.clone()), item).surface(false).size(size);
                (card.actions, card.on_open) = (actions, self.on_open.clone());
                div()
                    .min_w_0()
                    .when(index > 0, |row| row.pt(inset).border_t_1().border_color(line))
                    .when(index + 1 < count, |row| row.pb(inset))
                    .when_some(frame, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity))
                    .child(card)
            })
            .collect();
        let list = div().id((self.id, "list")).test_support().role(Role::List).aria_label(self.label);
        root.children(over).child(list.min_w_0().flex().flex_col().children(rows)).into_any_element()
    }
}
