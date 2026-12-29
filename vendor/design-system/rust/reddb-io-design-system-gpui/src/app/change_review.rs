//! Changes to look over before they are applied, as the web's `ChangeReview`.
use crate::base::parts::{button_base, measured, own_width, refusal, text_base};
use crate::base::spec_sizes::field_step;
use crate::base::{Button, ButtonVariant, FieldSize, StatusIndicator, Tone, feedback, motion, status_base};
use crate::specs::change_review as spec;
use crate::{Appearance, ContainerStep, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::collections::HashSet;
use std::rc::Rc;

/// What became of a change.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReviewState {
    #[default]
    Pending,
    Applying,
    Applied,
    Failed,
}

/// One change, before and after, as text.
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewChange {
    pub id: SharedString,
    pub label: SharedString,
    pub before: SharedString,
    pub after: SharedString,
    state: ReviewState,
    error: Option<SharedString>,
    description: Option<SharedString>,
}

impl ReviewChange {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        before: impl Into<SharedString>,
        after: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            before: before.into(),
            after: after.into(),
            state: ReviewState::Pending,
            error: None,
            description: None,
        }
    }

    pub fn state(mut self, state: ReviewState) -> Self {
        self.state = state;
        self
    }

    /// Why the change failed.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

type Request = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// The changes, each with its state, and the two answers to all of them: apply or discard.
#[derive(IntoElement)]
pub struct ChangeReview {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    items: Vec<ReviewChange>,
    applying: bool,
    blocked_reason: Option<SharedString>,
    before_label: SharedString,
    after_label: SharedString,
    apply_label: SharedString,
    discard_label: SharedString,
    discard_item_label: SharedString,
    empty_label: SharedString,
    pending_label: SharedString,
    applying_label: SharedString,
    applied_label: SharedString,
    failed_label: SharedString,
    heading_level: u8,
    size: FieldSize,
    on_apply_request: Option<Request>,
    on_discard_request: Option<Request>,
}

impl ChangeReview {
    /// Every change needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = ReviewChange>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            items: items.into_iter().collect(),
            applying: false,
            blocked_reason: None,
            before_label: "Before".into(),
            after_label: "After".into(),
            apply_label: "Apply changes".into(),
            discard_label: "Discard all".into(),
            discard_item_label: "Discard".into(),
            empty_label: "No pending changes".into(),
            pending_label: "Pending".into(),
            applying_label: "Applying".into(),
            applied_label: "Applied".into(),
            failed_label: "Failed".into(),
            heading_level: 2,
            size: FieldSize::default(),
            on_apply_request: None,
            on_discard_request: None,
        }
    }

    /// The application is applying the changes: every button waits.
    pub fn applying(mut self, applying: bool) -> Self {
        self.applying = applying;
        self
    }

    /// Why the changes cannot be applied now. It disables the apply button.
    pub fn blocked_reason(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked_reason = Some(reason.into());
        self
    }

    pub fn before_label(mut self, label: impl Into<SharedString>) -> Self {
        self.before_label = label.into();
        self
    }

    pub fn after_label(mut self, label: impl Into<SharedString>) -> Self {
        self.after_label = label.into();
        self
    }

    pub fn apply_label(mut self, label: impl Into<SharedString>) -> Self {
        self.apply_label = label.into();
        self
    }

    pub fn discard_label(mut self, label: impl Into<SharedString>) -> Self {
        self.discard_label = label.into();
        self
    }

    pub fn discard_item_label(mut self, label: impl Into<SharedString>) -> Self {
        self.discard_item_label = label.into();
        self
    }

    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    pub fn pending_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pending_label = label.into();
        self
    }

    pub fn applying_label(mut self, label: impl Into<SharedString>) -> Self {
        self.applying_label = label.into();
        self
    }

    pub fn applied_label(mut self, label: impl Into<SharedString>) -> Self {
        self.applied_label = label.into();
        self
    }

    pub fn failed_label(mut self, label: impl Into<SharedString>) -> Self {
        self.failed_label = label.into();
        self
    }

    /// The title's level in the document around it, 2 to 6.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level.clamp(2, 6);
        self
    }

    /// The size of the text, the space and the controls, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Asks to apply the changes with these ids. Without it there is no such button.
    pub fn on_apply_request(mut self, request: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_apply_request = Some(Rc::new(request));
        self
    }

    /// Asks to discard the changes with these ids: one, or all of them. Without it there are
    /// no such buttons.
    pub fn on_discard_request(mut self, request: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_discard_request = Some(Rc::new(request));
        self
    }

    fn change(
        &self,
        a: &Appearance,
        slots: &spec::Slots,
        item: &ReviewChange,
        (busy, wide): (bool, bool),
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let (state, tone) = match item.state {
            ReviewState::Pending => (&self.pending_label, Tone::Neutral),
            ReviewState::Applying => (&self.applying_label, Tone::Neutral),
            ReviewState::Applied => (&self.applied_label, Tone::Success),
            ReviewState::Failed => (&self.failed_label, Tone::Danger),
        };
        let discard = self.on_discard_request.clone().filter(|_| item.state != ReviewState::Applied).map(|discard| {
            let id = item.id.clone();
            Button::new(a, (self.id.clone(), format!("discard-{id}")), self.discard_item_label.clone())
                .variant(ButtonVariant::Ghost)
                .size(self.size.header())
                .disabled(busy)
                .accessible_label(format!("{} {}", self.discard_item_label, item.label))
                .on_click(move |_, window, cx| discard(std::slice::from_ref(&id), window, cx))
        });
        // The name, its state and the way to discard it stand on one baseline, as the web's do.
        let role = slots.name.resolve_role(a).unwrap_or(TextRole::Body);
        let (letters, mark) = (text_base(a, role, a.text_family(role), window), status_base(a, self.size));
        let button = discard.as_ref().map(|_| button_base(a, self.size.header(), window)).unwrap_or_default();
        let line = letters.max(mark).max(button);
        let status = StatusIndicator::new(a, state.clone()).tone(tone).size(self.size);
        let status = status.id((self.id.clone(), format!("state-{}", item.id)));
        let header = slots
            .header
            .apply(div(), a)
            .items_start()
            .child(slots.name.apply_text(div(), a).mt(line - letters).child(item.label.clone()))
            .child(div().min_w_0().max_w_full().mt(line - mark).child(status))
            .children(discard.map(|discard| div().flex_none().mt(line - button).child(discard)));
        let pair = |term: &SharedString, value: &SharedString| {
            slots
                .pair
                .apply(div(), a)
                .flex_col()
                .when(wide, |pair| pair.flex_1())
                .child(slots.term.apply_text(div(), a).child(term.clone()))
                .child(slots.value.apply_text(div(), a).min_w_0().child(value.clone()))
        };
        // The reason a change gives when it fails comes in as a new row does; one that was there
        // is simply there.
        let reason = ElementId::from((self.id.clone(), format!("reason-{}", item.id)));
        let arrival = motion::text_arrival(reason, item.error.as_deref().unwrap_or_default(), a, window, cx);
        slots
            .item
            .apply(div(), a)
            .flex_col()
            .child(header)
            .children(item.description.clone().map(|text| slots.context.apply_text(div(), a).child(text)))
            .child(
                slots
                    .comparison
                    .apply(div(), a)
                    .when(!wide, |pairs| pairs.flex_col())
                    .child(pair(&self.before_label, &item.before))
                    .child(pair(&self.after_label, &item.after)),
            )
            .children(item.error.clone().map(|text| {
                slots
                    .error
                    .apply_text(div(), a)
                    .text_color(feedback::colors(a, Tone::Danger).foreground.gpui())
                    .when_some(arrival, |error, frame| error.relative().top(frame.offset).opacity(frame.opacity))
                    .id((self.id.clone(), format!("error-{}", item.id)))
                    .test_support()
                    .role(Role::Alert)
                    .child(text)
            }))
    }
}

impl RenderOnce for ChangeReview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let mut seen = HashSet::new();
        if !self.items.iter().all(|item| !item.id.trim().is_empty() && seen.insert(&item.id)) {
            return refusal(a, self.id, self.title, "Every change needs an id of its own.");
        }
        // The Spec's text, insets and space, as on the web at each size.
        let slots = &spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let line = a.palette().border_muted().gpui();
        // Changes that join the review while it is watched come in one stagger step apart.
        let arriving = motion::row_arrivals(self.id.clone(), self.items.iter().map(|item| item.id.clone()), a, window, cx);
        let width = own_width(&self.id, window, cx);
        let wide = width.read(cx).is_none_or(|width| width >= a.container(ContainerStep::Md));
        let busy = self.applying || self.items.iter().any(|item| item.state == ReviewState::Applying);
        let open: Rc<[SharedString]> =
            self.items.iter().filter(|item| item.state != ReviewState::Applied).map(|item| item.id.clone()).collect();
        let title = slots
            .title
            .apply_text(div(), a)
            .id((self.id.clone(), "title"))
            .test_support()
            .role(Role::Heading)
            .aria_level(self.heading_level.into())
            .child(self.title.clone());
        let mut list = slots.list.apply(div(), a).flex_col();
        for (index, item) in self.items.iter().enumerate() {
            let row = self
                .change(a, slots, item, (busy, wide), window, cx)
                .when(index > 0, |row| row.border_t_1().border_color(line))
                .when_some(arriving.get(&item.id).copied(), |row, frame| {
                    row.relative().top(frame.offset).opacity(frame.opacity)
                });
            list = list.child(
                row.id((self.id.clone(), item.id.clone()))
                    .test_support()
                    .role(Role::ListItem)
                    .aria_label(item.label.clone()),
            );
        }
        let note = |text: SharedString| slots.context.apply_text(div(), a).child(text);
        let answer = |name: &'static str, label: &SharedString, request: &Option<Request>| {
            request.clone().map(|request| {
                let open = open.clone();
                Button::new(a, (self.id.clone(), name), label.clone())
                    .size(self.size.controls())
                    .disabled(busy || open.is_empty())
                    .on_click(move |_, window, cx| request(&open, window, cx))
            })
        };
        let discard = answer("discard", &self.discard_label, &self.on_discard_request);
        let apply = answer("apply", &self.apply_label, &self.on_apply_request);
        let actions = (discard.is_some() || apply.is_some()).then(|| {
            slots
                .actions
                .apply(div(), a)
                .children(discard.map(|button| button.variant(ButtonVariant::Ghost)))
                .children(apply.map(|button| {
                    button.disabled(busy || self.blocked_reason.is_some() || open.is_empty()).loading(busy)
                }))
        });
        let root = slots.root.apply(div(), a).id(self.id.clone()).test_support();
        measured(root.role(Role::Region).aria_label(self.title.clone()), width)
            .child(title)
            .child(list)
            .children(self.items.is_empty().then(|| note(self.empty_label.clone())))
            .children(self.blocked_reason.clone().map(note))
            .children(actions)
            .into_any_element()
    }
}
