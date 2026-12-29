//! The scaffold of a form and the bar that edits the whole of it, as the web's Form.

use super::motion::{arrival_frame, arriving, message_frames};
use super::{Button, ButtonVariant, FieldSize, Tone, feedback, spec_sizes::field_step};
use crate::{Appearance, IconName, TextRole, specs::form as spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Task, TestSupportExt as _, Window,
    component::Icon, div, prelude::FluentBuilder as _, px,
};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

/// Editing scope for `Form` (`Field` per-field inline edit or `Form` batch edit).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormEditMode {
    #[default]
    Field,
    Form,
}

/// Alignment for the built-in `Form` batch-editing action bar.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormActionsAlign {
    Start,
    #[default]
    End,
}

/// Maximum readable width for fields inside a `Form` while keeping the action bar full-width.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormMeasure {
    #[default]
    Full,
    Prose,
    Content,
}

impl FormMeasure {
    fn width(self) -> Option<f32> {
        match self {
            Self::Full => None,
            Self::Prose => Some(624.),
            Self::Content => Some(768.),
        }
    }
}

type Press = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type EditStatus = Rc<dyn Fn(usize) -> SharedString>;

/// Rows of fields on the Density layout tier, and with `edit_mode(FormEditMode::Form)` the bar
/// that opens, saves or cancels an edit of all of them. The application owns the drafts and
/// whether the form is `editing`; the bar says how many changed, that they were saved, and why a
/// save failed.
#[derive(IntoElement)]
pub struct Form {
    appearance: Appearance,
    id: Option<ElementId>,
    label: Option<SharedString>,
    size: FieldSize,
    edit_mode: Option<FormEditMode>,
    editing: bool,
    saving: bool,
    changes: usize,
    format_edit_status: Option<EditStatus>,
    error: Option<SharedString>,
    show_actions: bool,
    actions_align: FormActionsAlign,
    measure: FormMeasure,
    dividers: bool,
    edit_label: SharedString,
    save_label: SharedString,
    cancel_label: SharedString,
    saved_label: SharedString,
    on_edit: Option<Press>,
    on_save: Option<Press>,
    on_cancel: Option<Press>,
    children: crate::Children,
}

impl Form {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.form_controls(),
            id: None,
            label: None,
            size: FieldSize::default(),
            edit_mode: None,
            editing: false,
            saving: false,
            changes: 0,
            format_edit_status: None,
            error: None,
            show_actions: true,
            actions_align: FormActionsAlign::End,
            measure: FormMeasure::Full,
            dividers: false,
            edit_label: "Edit".into(),
            save_label: "Save changes".into(),
            cancel_label: "Cancel".into(),
            saved_label: "Saved".into(),
            on_edit: None,
            on_save: None,
            on_cancel: None,
            children: crate::Children::new(),
        }
    }

    /// Sizes the whole form, relative to Density: the space between its rows, its bar, and the
    /// controls [`Form::fields`] builds. Set it before `fields`. `Md` by default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self.appearance = self.appearance.with_control_size(size.controls());
        self
    }

    /// Build fields under the form context even when the parent is a sidebar.
    pub fn fields<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let fields = build(&self.appearance);
        self.child(fields)
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Names the form for assistive technology. It needs an `id`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn edit_mode(mut self, mode: FormEditMode) -> Self {
        self.edit_mode = Some(mode);
        self
    }

    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// The application is saving the draft: Save shows its loading state, and neither it, Cancel
    /// nor Escape does anything until it ends.
    pub fn saving(mut self, saving: bool) -> Self {
        self.saving = saving;
        self
    }

    /// How many fields differ from what is saved, which the bar says while editing.
    pub fn changes(mut self, changes: usize) -> Self {
        self.changes = changes;
        self
    }

    /// Words the editing status from the number of changes, zero before the first one.
    pub fn format_edit_status(mut self, format: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.format_edit_status = Some(Rc::new(format));
        self
    }

    /// Why the last save failed, in place of the status. Clear it when the person tries again.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn show_actions(mut self, show: bool) -> Self {
        self.show_actions = show;
        self
    }

    pub fn actions_align(mut self, align: FormActionsAlign) -> Self {
        self.actions_align = align;
        self
    }

    pub fn measure(mut self, measure: FormMeasure) -> Self {
        self.measure = measure;
        self
    }

    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
        self
    }

    pub fn edit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.edit_label = label.into();
        self
    }

    pub fn save_label(mut self, label: impl Into<SharedString>) -> Self {
        self.save_label = label.into();
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// The word that stands for two seconds after a save. "Saved" by default.
    pub fn saved_label(mut self, label: impl Into<SharedString>) -> Self {
        self.saved_label = label.into();
        self
    }

    pub fn on_edit(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_edit = Some(Rc::new(handler));
        self
    }

    pub fn on_save(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_save = Some(Rc::new(handler));
        self
    }

    /// Runs on Cancel, and on Escape inside the form while it is being edited.
    pub fn on_cancel(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Form {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// How long the bar says the form was saved, as the web's.
const RECEIPT: Duration = Duration::from_millis(2000);

/// The edit the bar is running, kept across frames, and when a save last closed one.
struct Batch {
    editing: bool,
    failed: bool,
    /// Save was the last thing pressed, so an edit that ends now was saved, not dropped.
    asked: bool,
    saved_at: Option<Instant>,
    receipt: Option<Task<()>>,
}

impl Batch {
    /// Follows the application's `editing`, and tells how long ago a save closed the form while
    /// its receipt stands.
    fn follow(batch: &Entity<Self>, editing: bool, failed: bool, window: &mut Window, cx: &mut App) -> Option<Duration> {
        let now = cx.background_executor().now();
        let last = batch.read(cx);
        let saved = last.editing && !editing && last.asked;
        let receipt = saved.then(|| {
            let batch = batch.clone();
            window.spawn(cx, async move |cx| {
                cx.background_executor().timer(RECEIPT).await;
                cx.update(|_, cx| {
                    batch.update(cx, |batch, cx| {
                        batch.saved_at = None;
                        cx.notify();
                    })
                })
                .ok();
            })
        });
        batch.update(cx, |batch, _| {
            if saved {
                batch.saved_at = Some(now);
                batch.receipt = receipt;
            }
            if editing {
                batch.saved_at = None;
            }
            // A failure answers the press that asked for it; the next press asks again.
            if !editing || failed && !batch.failed {
                batch.asked = false;
            }
            (batch.editing, batch.failed) = (editing, failed);
            batch.saved_at.map(|at| now.saturating_duration_since(at))
        })
    }
}

/// The web's `defaultEditStatus`.
pub(super) fn edit_status(changes: usize) -> SharedString {
    match changes {
        0 => "Editing form · Esc to cancel".into(),
        1 => "1 unsaved change".into(),
        more => format!("{more} unsaved changes").into(),
    }
}

impl RenderOnce for Form {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let between = slots.root.resolve_gap(a).unwrap_or(s.layout_gap_md());
        let dividers = self.dividers;
        // The web divides the rows with the muted rule.
        let border_color = a.palette().border_muted().gpui();
        let row_pad = match self.size {
            FieldSize::Xs | FieldSize::Sm => s.inset_sm(),
            FieldSize::Md => s.inset_md(),
            FieldSize::Lg | FieldSize::Xl => s.inset_lg(),
        };
        let total = self.children.len();
        let rows: crate::Children = if dividers {
            self.children
                .into_iter()
                .enumerate()
                .map(|(idx, child)| {
                    let mut row = div().w_full().min_w_0().child(child);
                    if idx > 0 {
                        row = row.border_t_1().border_color(border_color).pt(row_pad);
                    }
                    if idx + 1 < total {
                        row = row.pb(row_pad);
                    }
                    row.into_any_element()
                })
                .collect()
        } else {
            self.children
        };
        let mut form = div().w_full().min_w_0().flex().flex_col().gap(between).child(
            div()
                .w_full()
                .min_w_0()
                .when_some(self.measure.width(), |fields, width| fields.max_w(px(width)))
                .flex()
                .flex_col()
                .gap(if dividers { px(0.) } else { between })
                .children(rows),
        );

        if self.edit_mode == Some(FormEditMode::Form) {
            let id = self.id.clone().unwrap_or_else(|| ElementId::Name("form".into()));
            let editing = self.editing;
            let failed = editing && self.error.is_some();
            let batch = window.use_keyed_state((id.clone(), "batch"), cx, |_, _| Batch {
                editing,
                failed,
                asked: false,
                saved_at: None,
                receipt: None,
            });
            let since = Batch::follow(&batch, editing, failed, window, cx);
            let messages = message_frames(id.clone(), false, failed, a, window, cx);
            let error = self.error.filter(|_| failed).map(|error| {
                let message = slots
                    .error
                    .apply_text(div(), a)
                    .id((id.clone(), "error"))
                    .test_support()
                    .role(Role::Alert)
                    .aria_label(error.clone())
                    .child(error)
                    .into_any_element();
                arriving(message, messages.error)
            });
            // Pressing Save or Cancel tells the next frame whether an edit that ended was saved.
            let answer = |handler: Option<Press>, saves: bool| {
                handler.map(|handler| {
                    let batch = batch.clone();
                    Rc::new(move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                        batch.update(cx, |batch, _| batch.asked = saves);
                        handler(event, window, cx);
                    }) as Press
                })
            };
            let (save, cancel) = (answer(self.on_save, true), answer(self.on_cancel, false));
            if editing && !self.saving && let Some(cancel) = cancel.clone() {
                form = form.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                        cx.stop_propagation();
                        cancel(&ClickEvent::default(), window, cx);
                    }
                });
            }
            if self.show_actions {
                let button = |part: &'static str, word: SharedString, variant, handler: Option<Press>| {
                    Button::new(a, (id.clone(), part), word)
                        .variant(variant)
                        .size(self.size.controls())
                        .when_some(handler, |button, handler| {
                            button.on_click(move |event, window, cx| handler(event, window, cx))
                        })
                };
                let buttons = if editing {
                    vec![
                        button("cancel", self.cancel_label, ButtonVariant::Ghost, cancel).disabled(self.saving),
                        button("save", self.save_label, ButtonVariant::Primary, save)
                            .disabled(self.saving)
                            .loading(self.saving),
                    ]
                } else {
                    vec![
                        button("edit", self.edit_label, ButtonVariant::Secondary, self.on_edit)
                            .icon(Icon::default().path("reddb/icons/pencil.svg")),
                    ]
                };
                let message = error.or_else(|| {
                    if editing {
                        let words = match &self.format_edit_status {
                            Some(format) => format(self.changes),
                            None => edit_status(self.changes),
                        };
                        return Some(slots.status.apply_text(div(), a).child(words).into_any_element());
                    }
                    let arrival = arrival_frame(a, 0, since?);
                    if arrival.is_some() {
                        window.request_animation_frame();
                    }
                    let success = feedback::colors(a, Tone::Success);
                    let mark = a.glyph_beside(slots.saved.resolve_role(a).unwrap_or(TextRole::Caption));
                    Some(
                        slots
                            .saved
                            .apply(div(), a)
                            .id((id.clone(), "saved"))
                            .test_support()
                            .role(Role::Status)
                            .aria_label(self.saved_label.clone())
                            .flex_none()
                            .py(px(2.))
                            .bg(success.surface.gpui())
                            .text_color(success.foreground.gpui())
                            .when_some(arrival, |el, frame| el.relative().top(frame.offset).opacity(frame.opacity))
                            .child(IconName::check(mark))
                            .child(self.saved_label.clone())
                            .into_any_element(),
                    )
                });
                let message = div().min_w_0().children(message);
                let actions = slots.actions.apply(div(), a).flex_none().children(buttons);
                let bar = slots.bar.apply(div(), a).id((id.clone(), "bar")).test_support().w_full();
                form = form.child(match self.actions_align {
                    FormActionsAlign::Start => bar.justify_start().child(actions).child(message),
                    FormActionsAlign::End => bar.child(message).child(actions.ml_auto()),
                });
            } else {
                form = form.children(error);
            }
        }

        if let Some(id) = self.id {
            form.id(id)
                .test_support()
                .role(Role::Form)
                .when_some(self.label, |form, label| form.aria_label(label))
                .into_any_element()
        } else {
            form.into_any_element()
        }
    }
}
