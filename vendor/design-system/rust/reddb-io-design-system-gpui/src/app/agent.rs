//! What an agent did, and the field a person writes to it in, as the web's `ToolActivity` and
//! `PromptComposer`.
use crate::base::parts::{measured, own_width, text_base};
use crate::base::spec_sizes::field_step;
use crate::base::{
    Button, ButtonVariant, Disclosure, FieldSize, InputSize, Select, SelectOption, TextareaSize, Tone, WRAP_MARGIN, feedback,
    field_line, field_text_height, field_type, kept_open, motion,
};
use crate::{
    Appearance, TextRole, specs::prompt_composer as composer_spec, specs::textarea as textarea_spec,
    specs::tool_activity as tool_activity_spec,
};
use gpui_kit::component::input::{Enter, InputEvent, Textarea as KitTextarea, TextareaState};
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    TestSupportExt as _, Window, div, px,
};
use std::rc::Rc;

/// Where one step of an agent's work stands.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolStepStatus {
    #[default]
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

impl ToolStepStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Succeeded => "Done",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }
}

/// One step of an agent's work: a command run, a file edited, a search made.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolStep {
    pub id: SharedString,
    pub label: SharedString,
    pub status: ToolStepStatus,
    kind: Option<SharedString>,
}

impl ToolStep {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, status: ToolStepStatus) -> Self {
        Self { id: id.into(), label: label.into(), status, kind: None }
    }

    /// What the step is, in the application's words, before its label.
    pub fn kind(mut self, kind: impl Into<SharedString>) -> Self {
        self.kind = Some(kind.into());
        self
    }
}

type Detail = Rc<dyn Fn(&ToolStep, &mut Window, &mut App) -> AnyElement>;
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// What an agent did on a turn: a summary that opens on its steps.
#[derive(IntoElement)]
pub struct ToolActivity {
    appearance: Appearance,
    id: ElementId,
    summary: SharedString,
    steps: Vec<ToolStep>,
    open: Option<bool>,
    size: FieldSize,
    status_labels: Vec<(ToolStepStatus, SharedString)>,
    detail: Option<Detail>,
    on_open_change: Option<OpenChange>,
}

impl ToolActivity {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        summary: impl Into<SharedString>,
        steps: impl IntoIterator<Item = ToolStep>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            summary: summary.into(),
            steps: steps.into_iter().collect(),
            open: None,
            size: FieldSize::default(),
            status_labels: Vec::new(),
            detail: None,
            on_open_change: None,
        }
    }

    /// Whether the steps are shown. Without it the summary's own button decides, closed first.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The size of the summary, the steps and the space between them, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Words for the statuses, in place of the English ones.
    pub fn status_labels(mut self, labels: impl IntoIterator<Item = (ToolStepStatus, impl Into<SharedString>)>) -> Self {
        self.status_labels = labels.into_iter().map(|(status, label)| (status, label.into())).collect();
        self
    }

    /// The application's own detail under a step: its output, or what it changed.
    pub fn detail(mut self, detail: impl Fn(&ToolStep, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.detail = Some(Rc::new(detail));
        self
    }

    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for ToolActivity {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's text and space between steps, as on the web at each size.
        let slots = tool_activity_spec::resolve(tool_activity_spec::Props { size: field_step!(tool_activity_spec, self.size) });
        let muted = a.palette().muted.gpui();
        let (text, note) = (
            slots.step.resolve_role(a).unwrap_or(TextRole::Body),
            slots.status.resolve_role(a).unwrap_or(TextRole::Caption),
        );
        let body = text_base(a, text, a.mono_family(), window);
        let small = text_base(a, note, a.text_family(note), window);
        let line = body.max(small);
        // A step that joins the list while it is open comes in as a new row does. A closed list
        // starts over.
        let open = self.open.unwrap_or_else(|| {
            let kept = kept_open(&self.id, window, cx);
            *kept.read(cx)
        });
        let arriving = if open {
            motion::row_arrivals(self.id.clone(), self.steps.iter().map(|step| step.id.clone()), a, window, cx)
        } else {
            Default::default()
        };
        let steps = self.steps.iter().map(|step| {
            let given = self.status_labels.iter().find(|(status, _)| *status == step.status);
            let status = given.map_or_else(|| step.status.label().into(), |(_, label)| label.clone());
            let color = match step.status {
                ToolStepStatus::Running | ToolStepStatus::Cancelled => muted,
                ToolStepStatus::Succeeded => feedback::colors(a, Tone::Success).foreground.gpui(),
                ToolStepStatus::Failed => feedback::colors(a, Tone::Danger).foreground.gpui(),
            };
            // The status word comes in as a new row does each time its step moves on.
            let word = ElementId::from((self.id.clone(), format!("status-{}", step.id)));
            let word = motion::text_arrival(word, step.status.label(), a, window, cx);
            let frame = arriving.get(&step.id).copied();
            let row = slots
                .step
                .apply(div(), a)
                .items_start()
                .children(step.kind.clone().map(|kind| slots.kind.apply_text(div(), a).mt(line - small).child(kind)))
                .child(slots.label.apply_text(div(), a).mt(line - body).child(step.label.clone()))
                .child(
                    slots
                        .status
                        .apply_text(div(), a)
                        .ml_auto()
                        .mt(line - small)
                        .text_color(color)
                        .when_some(word, |word, frame| word.relative().top(frame.offset).opacity(frame.opacity))
                        .child(status.clone()),
                );
            let detail = self.detail.as_ref().map(|detail| {
                let id = (self.id.clone(), format!("detail-{}", step.id));
                div().id(id).min_w_0().overflow_x_scroll().child(detail(step, window, cx))
            });
            div()
                .id((self.id.clone(), step.id.clone()))
                .test_support()
                .role(Role::ListItem)
                .aria_label(format!("{}: {status}", step.label))
                .min_w_0()
                .when_some(frame, |step, frame| step.relative().top(frame.offset).opacity(frame.opacity))
                .child(row)
                .children(detail)
        });
        let steps = slots.steps.apply(div(), a).flex_col().children(steps.collect::<Vec<_>>());
        let disclosure = Disclosure::new(a, self.id.clone(), self.summary)
            .size(self.size)
            .content(steps)
            .when_some(self.open, Disclosure::open)
            .when_some(self.on_open_change, |disclosure, change| {
                disclosure.on_open_change(move |open, window, cx| change(open, window, cx))
            });
        div().w_full().min_w_0().child(disclosure)
    }
}

/// Where the composer's request stands.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PromptComposerStatus {
    #[default]
    Idle,
    /// The prompt is on its way: it cannot be sent again.
    Submitting,
    /// The reply is coming in: Send becomes Stop.
    Streaming,
}

/// A setting chosen beside the prompt, such as a model or a level of effort.
#[derive(Clone)]
pub struct PromptComposerSelector {
    id: SharedString,
    label: SharedString,
    value: SharedString,
    options: Vec<(SharedString, SharedString, bool)>,
}

impl PromptComposerSelector {
    /// `options` are the values and their names.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        options: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>,
    ) -> Self {
        let options = options.into_iter().map(|(value, label)| (value.into(), label.into(), false));
        Self { id: id.into(), label: label.into(), value: value.into(), options: options.collect() }
    }

    /// Shows an option that cannot be chosen.
    pub fn disabled_option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options.push((value.into(), label.into(), true));
        self
    }
}

type Report = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Choice = Rc<dyn Fn(&SharedString, &SharedString, &mut Window, &mut App)>;
type Stop = Rc<dyn Fn(&mut Window, &mut App)>;

/// A selector's menu and the options it was built from.
struct Menu {
    of: PromptComposerSelector,
    select: Select,
    _chosen: Subscription,
}

/// What the composer keeps between frames, and whom it answers to in this one.
struct Draft {
    area: Entity<TextareaState>,
    seen: Option<SharedString>,
    /// A text just written by the application, whose change is no edit.
    written: Option<SharedString>,
    menus: Vec<Menu>,
    on_value_change: Option<Report>,
    on_selector_change: Option<Choice>,
    _typed: Subscription,
}

impl Draft {
    fn new(text: SharedString, placeholder: SharedString, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let area = cx.new(|cx| TextareaState::new(window, cx).placeholder(placeholder).default_value(text));
        let typed = cx.subscribe_in(&area, window, |draft, area, event, window, cx| {
            if !matches!(event, InputEvent::Change) {
                return;
            }
            cx.notify();
            let text = area.read(cx).value();
            if draft.written.take().is_some_and(|written| written == text) {
                return;
            }
            if let Some(change) = draft.on_value_change.clone() {
                change(&text, window, cx);
            }
        });
        Self {
            area,
            seen: None,
            written: None,
            menus: Vec::new(),
            on_value_change: None,
            on_selector_change: None,
            _typed: typed,
        }
    }

    /// Writes the application's text when it changes, never over what is being typed.
    fn follow(&mut self, value: Option<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = value.filter(|value| self.seen.as_ref() != Some(value)) else { return };
        self.seen = Some(value.clone());
        if self.area.read(cx).value() != value {
            self.written = Some(value.clone());
            self.area.update(cx, |area, cx| area.set_value(value, window, cx));
        }
    }

    fn offer(&mut self, a: &Appearance, selectors: Vec<PromptComposerSelector>, window: &mut Window, cx: &mut Context<Self>) {
        let same = |menu: &Menu, given: &PromptComposerSelector| menu.of.id == given.id && menu.of.options == given.options;
        if self.menus.len() != selectors.len() || !self.menus.iter().zip(&selectors).all(|(menu, given)| same(menu, given)) {
            self.menus = selectors
                .iter()
                .map(|given| {
                    let options = given.options.iter();
                    let options = options.map(|(value, label, disabled)| SelectOption::new(value.clone(), label.clone()).disabled(*disabled));
                    let select = Select::new(a, options.collect::<Vec<_>>(), window, cx);
                    let id = given.id.clone();
                    let chosen = select.selection().on_change(window, cx, move |draft: &mut Self, value, window, cx| {
                        if let Some((change, value)) = draft.on_selector_change.clone().zip(value) {
                            change(&id, value, window, cx);
                        }
                    });
                    Menu { of: given.clone(), select, _chosen: chosen }
                })
                .collect();
        }
        for (menu, given) in self.menus.iter_mut().zip(selectors) {
            if menu.select.selection().value(cx) != Some(&given.value) {
                menu.select.selection().set_value(Some(&given.value), window, cx);
            }
            menu.of = given;
        }
    }
}

/// The field a person writes a prompt in, with its settings and one button that sends it, or
/// stops the reply while it comes in. Enter sends, Shift+Enter starts a line.
#[derive(IntoElement)]
pub struct PromptComposer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    value: Option<SharedString>,
    default_value: SharedString,
    placeholder: SharedString,
    status: PromptComposerStatus,
    selectors: Vec<PromptComposerSelector>,
    max_rows: usize,
    size: FieldSize,
    disabled: bool,
    submit_label: SharedString,
    stop_label: SharedString,
    on_value_change: Option<Report>,
    on_send_request: Option<Report>,
    on_stop_request: Option<Stop>,
    on_selector_change: Option<Choice>,
}

impl PromptComposer {
    /// `label` names the field for assistive technology.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            value: None,
            default_value: "".into(),
            placeholder: "".into(),
            status: PromptComposerStatus::Idle,
            selectors: Vec::new(),
            max_rows: 8,
            size: FieldSize::Md,
            disabled: false,
            submit_label: "Send".into(),
            stop_label: "Stop".into(),
            on_value_change: None,
            on_send_request: None,
            on_stop_request: None,
            on_selector_change: None,
        }
    }

    /// The text. Without it the composer keeps its own.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The first text of a composer that keeps its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn status(mut self, status: PromptComposerStatus) -> Self {
        self.status = status;
        self
    }

    pub fn selectors(mut self, selectors: impl IntoIterator<Item = PromptComposerSelector>) -> Self {
        self.selectors = selectors.into_iter().collect();
        self
    }

    /// The rows the field grows to before it scrolls, eight by default.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows.max(1);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The size of the field, the settings and the action, level with each other, relative to
    /// Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit_label = label.into();
        self
    }

    pub fn stop_label(mut self, label: impl Into<SharedString>) -> Self {
        self.stop_label = label.into();
        self
    }

    /// Hears the text after every edit.
    pub fn on_value_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(change));
        self
    }

    /// Receives the prompt when the person sends it. The text stays until the application
    /// clears `value`.
    pub fn on_send_request(mut self, send: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_send_request = Some(Rc::new(send));
        self
    }

    pub fn on_stop_request(mut self, stop: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop_request = Some(Rc::new(stop));
        self
    }

    /// Hears a setting's id and its new value.
    pub fn on_selector_change(mut self, change: impl Fn(&SharedString, &SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selector_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for PromptComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        // The frame, its rows and the field's floor at each size; the field's own insets are its
        // Textarea's, and the settings and the action take the same step, level with each other.
        let slots = composer_spec::resolve(composer_spec::Props { size: field_step!(composer_spec, self.size) });
        let (controls, letters) = (self.size.controls(), InputSize::from(self.size.controls()));
        let own = textarea_spec::resolve(textarea_spec::Props { size: TextareaSize::from(controls) }).root;
        let first = self.value.clone().unwrap_or(self.default_value);
        let hint = self.placeholder.clone();
        let draft = window.use_keyed_state(part("draft"), cx, |window, cx| Draft::new(first, hint, window, cx));
        draft.update(cx, |draft, cx| {
            draft.follow(self.value, window, cx);
            draft.offer(a, self.selectors, window, cx);
            (draft.on_value_change, draft.on_selector_change) = (self.on_value_change, self.on_selector_change);
            if *draft.area.read(cx).presentation().placeholder() != self.placeholder {
                draft.area.update(cx, |area, cx| area.set_placeholder(self.placeholder, window, cx));
            }
        });
        let area = draft.read(cx).area.clone();
        let text = area.read(cx).value();
        let blank = text.trim().is_empty();
        let (idle, disabled) = (self.status == PromptComposerStatus::Idle, self.disabled);
        let send: Option<Stop> = self.on_send_request.filter(|_| idle && !disabled).map(|send| {
            let area = area.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let text = area.read(cx).value();
                if !text.trim().is_empty() {
                    send(&text, window, cx);
                }
            }) as Stop
        });

        // The field is as tall as its text, from the size's floor up to the caller's rows.
        let (line, inset) = (field_line(a, letters), own.resolve_padding_y(a));
        let width = own_width(&part("field"), window, cx);
        let side = own.resolve_padding_x(a);
        // A last empty line has a height too.
        let filled: SharedString = if text.is_empty() || text.ends_with('\n') { format!("{text} ").into() } else { text.clone() };
        let rows = width.read(cx).map_or(line, |width| field_text_height(a, letters, &filled, width - side * 2., window));
        let floor = slots.field.resolve_min_height(a).unwrap_or_default();
        let height = (rows.min(line * self.max_rows as f32) + inset * 2.).max(floor);
        // The kit's own padding, and the margin it keeps at the end of a line, count in the inset.
        let lead = side - Size::XSmall.input_px();
        let ring = area.focus_handle(cx).is_focused(window).then(|| {
            let focus = a.workspace_colors().focus.gpui();
            div().absolute().inset(px(-4.)).rounded(a.radius() + px(4.)).border_2().border_color(focus)
        });
        let field = KitTextarea::new(&area)
            .with_size(Size::XSmall)
            .appearance(false)
            .aria_label(self.label)
            .disabled(disabled)
            .pl(lead)
            .pr((lead - WRAP_MARGIN).max(px(0.)))
            .when_some(*width.read(cx), |field, width| field.w(width + (WRAP_MARGIN - lead).max(px(0.))))
            .py(inset)
            .font_family(a.sans_family());
        let field = field_type(field, a, letters).h(height);
        let enter = send.clone();
        let field = measured(div().id(part("field")).test_support().relative().w_full().min_w_0(), width)
            // The field binds Enter to its own action, which runs before a key listener.
            .capture_action(move |enter_key: &Enter, window, cx| {
                if !enter_key.shift {
                    cx.stop_propagation();
                    if let Some(send) = &enter {
                        send(window, cx);
                    }
                }
            })
            .child(field)
            .children(ring);

        let menus = draft.read(cx).menus.iter().map(|menu| {
            let id = (self.id.clone(), format!("selector-{}", menu.of.id));
            menu.select.render(a, id, menu.of.label.clone()).size(controls).inline(true).disabled(disabled)
        });
        let menus: Vec<_> = menus.collect();
        // Send becomes Stop while the reply streams, and Send again after it: the new word comes in
        // as a new row does, in a button that keeps its place.
        let streaming = self.status == PromptComposerStatus::Streaming;
        let word = motion::text_arrival(part("action-word"), if streaming { "stop" } else { "send" }, a, window, cx);
        let button = if streaming {
            let stop = Button::new(a, part("stop"), self.stop_label).variant(ButtonVariant::Secondary);
            stop.when_some(self.on_stop_request, |button, stop| button.on_click(move |_, window, cx| stop(window, cx)))
        } else {
            Button::new(a, part("send"), self.submit_label)
                .variant(ButtonVariant::Primary)
                .disabled(disabled || !idle || blank)
                .loading(self.status == PromptComposerStatus::Submitting)
                .when_some(send, |button, send| button.on_click(move |_, window, cx| send(window, cx)))
        };
        let button = button.size(controls).word_arrival(word);
        let settings = (!menus.is_empty()).then(|| slots.selectors.apply(div(), a).children(menus));
        slots
            .root
            .apply(div(), a)
            .flex_col()
            .w_full()
            .bg(p.canvas.gpui())
            .text_color(p.ink.gpui())
            .id(self.id.clone())
            .test_support()
            .child(field)
            .child(
                slots
                    .footer
                    .apply(div(), a)
                    .children(settings)
                    .child(slots.send.apply(div(), a).ml_auto().child(button)),
            )
    }
}
