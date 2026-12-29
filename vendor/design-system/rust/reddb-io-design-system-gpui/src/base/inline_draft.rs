//! The draft of one saved value, which [`super::InlineEdit`] keeps across frames: the field it is
//! typed in, the rules it answers to, and the save that makes it the value. The web's rules are in
//! `kits/base/src/core/inline-edit.ts`.

use super::{Select, SelectOption};
use crate::Appearance;
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, SharedString, Subscription, Task, Window,
    component::input::{InputEvent, InputState, TextareaState},
};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

/// What the value is edited in: a line of text (default), a few lines, or a list of options.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineEditControl {
    #[default]
    Input,
    Textarea,
    Select,
}

/// What a line of text holds. `Password` hides its letters, in the saved value too, and `Number`
/// takes numbers only and steps with Up and Down. The others are typed as `Text`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineEditInputType {
    #[default]
    Text,
    Password,
    Email,
    Url,
    Tel,
    Number,
}

/// When the action that opens the editor shows: `Always`, or on `Hover` and focus. Touch always
/// shows it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InlineEditVisibility {
    Always,
    Hover,
}

pub(super) type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
pub(super) type EditingChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
pub(super) type Check = Rc<dyn Fn(&str) -> Option<SharedString>>;
pub(super) type Confirm = Rc<dyn Fn(&SharedString, &mut Window, &mut App) -> Task<Result<(), SharedString>>>;

/// What a draft must be and whom it answers to, renewed in each frame.
pub(super) struct Rules {
    pub value: SharedString,
    /// Set when the application opens and closes the editor.
    pub editing: Option<bool>,
    pub disabled: bool,
    pub control: InlineEditControl,
    pub input_type: InlineEditInputType,
    pub options: Vec<SelectOption>,
    pub maxlength: Option<usize>,
    pub required: bool,
    pub save_on_blur: bool,
    /// Shown in an empty field.
    pub hint: SharedString,
    pub required_message: SharedString,
    pub unavailable_message: SharedString,
    pub save_error_message: SharedString,
    pub validate: Option<Check>,
    pub on_change: Option<Change>,
    pub on_editing_change: Option<EditingChange>,
    pub on_confirm: Option<Confirm>,
}

/// Spaces alone are no value, read or required.
pub(super) fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

impl Rules {
    pub fn new(value: SharedString) -> Self {
        Self {
            value,
            editing: None,
            disabled: false,
            control: InlineEditControl::default(),
            input_type: InlineEditInputType::default(),
            options: Vec::new(),
            maxlength: None,
            required: true,
            save_on_blur: false,
            hint: SharedString::default(),
            required_message: "Enter a value.".into(),
            unavailable_message: "Option unavailable.".into(),
            save_error_message: "Could not save. Try again.".into(),
            validate: None,
            on_change: None,
            on_editing_change: None,
            on_confirm: None,
        }
    }

    /// The name of an option that can be chosen.
    fn option(&self, value: &str) -> Option<SharedString> {
        let mut offers = self.options.iter().map(SelectOption::offer);
        offers.find(|offer| offer.0.as_ref() == value && !offer.3).map(|offer| offer.1)
    }

    /// The saved value as it is read: an option by its name, and never a password's letters.
    pub fn reading(&self, empty: SharedString) -> SharedString {
        if blank(&self.value) {
            empty
        } else if self.input_type == InlineEditInputType::Password {
            "••••••••".into()
        } else if self.control == InlineEditControl::Select {
            self.option(&self.value).unwrap_or_else(|| self.unavailable_message.clone())
        } else {
            self.value.clone()
        }
    }

    /// Why `text` cannot be saved.
    fn refusal(&self, text: &str) -> Option<SharedString> {
        if self.required && blank(text) {
            return Some(self.required_message.clone());
        }
        if self.control == InlineEditControl::Select && !blank(text) && self.option(text).is_none() {
            return Some(self.unavailable_message.clone());
        }
        self.validate.as_ref().and_then(|check| check(text))
    }
}

/// An option's value, name and description, and whether it is unavailable.
type Offer = (SharedString, SharedString, Option<SharedString>, bool);

/// The field a draft is typed in, made when the editor opens.
pub(super) enum Editor {
    Input(Entity<InputState>),
    Textarea(Entity<TextareaState>),
    /// The list, and what it offers.
    Select(Select, Vec<Offer>),
}

impl Editor {
    fn new(a: &Appearance, rules: &Rules, text: &SharedString, window: &mut Window, cx: &mut Context<Draft>) -> (Self, Subscription) {
        // The kit's two fields share what is called here, but not a type that has a name outside it.
        macro_rules! field {
            ($kind:ident, $state:expr) => {{
                let field = cx.new(|cx| $state(window, cx).placeholder(rules.hint.clone()).default_value(text.clone()));
                let heard = cx.subscribe_in(&field, window, |draft: &mut Draft, field, event: &InputEvent, window, cx| {
                    let written = field.read(cx).value();
                    if !matches!(event, InputEvent::Change) || draft.typed(&written, cx) {
                        return;
                    }
                    // Too long: the text goes back, and the caret to where it was.
                    let text = draft.text.clone();
                    let caret = field.read(cx).selected_range().end.saturating_sub(written.len().saturating_sub(text.len()));
                    field.update(cx, |field, cx| {
                        field.set_value(text, window, cx);
                        field.set_selected_range(caret..caret, cx);
                    });
                });
                (Self::$kind(field), heard)
            }};
        }
        match rules.control {
            InlineEditControl::Input => {
                let hidden = rules.input_type == InlineEditInputType::Password;
                field!(Input, |window: &mut Window, cx: &mut Context<InputState>| InputState::new(window, cx).masked(hidden))
            }
            InlineEditControl::Textarea => field!(Textarea, TextareaState::new),
            InlineEditControl::Select => {
                let select = Select::new(a, rules.options.clone(), window, cx);
                select.selection().set_value(Some(text), window, cx);
                let chosen = select.selection().on_change(window, cx, |draft: &mut Draft, value, _, cx| {
                    draft.typed(&value.cloned().unwrap_or_default(), cx);
                });
                (Self::Select(select, rules.options.iter().map(SelectOption::offer).collect()), chosen)
            }
        }
    }

    fn write(&self, text: &SharedString, window: &mut Window, cx: &mut App) {
        match self {
            Self::Input(field) => field.update(cx, |field, cx| field.set_value(text.clone(), window, cx)),
            Self::Textarea(field) => field.update(cx, |field, cx| field.set_value(text.clone(), window, cx)),
            Self::Select(select, ..) => select.selection().set_value(Some(text), window, cx),
        }
    }

    fn offer(&mut self, options: &[SelectOption], window: &mut Window, cx: &mut App) {
        let Self::Select(select, offered) = self else { return };
        let offers: Vec<Offer> = options.iter().map(SelectOption::offer).collect();
        if *offered != offers {
            select.selection().set_options(options.to_vec(), window, cx);
            *offered = offers;
        }
    }

    /// Takes the focus, with the whole text selected.
    fn focus(&self, window: &mut Window, cx: &mut App) {
        match self {
            Self::Input(field) => field.update(cx, |field, cx| {
                field.focus(window, cx);
                field.select_all(window, cx);
            }),
            Self::Textarea(field) => field.update(cx, |field, cx| {
                field.focus(window, cx);
                field.select_all(window, cx);
            }),
            Self::Select(select, ..) => select.selection().focus(window, cx),
        }
    }
}

/// When an edit last closed on a save, and whether the value is another one.
#[derive(Clone, Copy)]
pub(super) struct Saved {
    pub at: Instant,
    pub changed: bool,
}

/// How long a `Field` says its value was saved, as the web's.
const RECEIPT: Duration = Duration::from_millis(1800);

pub(super) struct Draft {
    rules: Rc<Rules>,
    /// The person's own opening and closing, for an editor the application does not hold.
    open: bool,
    /// Whether the last frame drew the editor.
    pub active: bool,
    pub text: SharedString,
    pub error: Option<SharedString>,
    /// The text an unfinished save is about.
    pending: Option<SharedString>,
    /// Counts the edits: a save that ends after its own edit did changes nothing.
    edit: usize,
    /// A save went through, and no frame has closed the editor yet.
    committed: bool,
    /// The closed value takes the focus back from the editor.
    returns: bool,
    /// The value as it was last read, before this edit.
    read: SharedString,
    pub saved: Option<Saved>,
    _receipt: Option<Task<()>>,
    pub editor: Option<Editor>,
    _heard: Option<Subscription>,
    /// The action that opens the editor.
    pub trigger: FocusHandle,
    /// The editor with its actions.
    pub scope: FocusHandle,
    _left: Subscription,
}

impl Draft {
    pub fn new(rules: Rc<Rules>, open: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scope = cx.focus_handle();
        let left = cx.on_focus_out(&scope, window, |draft, _, window, cx| {
            // A window that goes to the back keeps its focus, and the edit.
            if !draft.scope.contains_focused(window, cx) {
                draft.leave(window, cx);
            }
        });
        Self {
            open,
            active: false,
            text: rules.value.clone(),
            error: None,
            pending: None,
            edit: 0,
            committed: false,
            returns: false,
            read: rules.value.clone(),
            saved: None,
            _receipt: None,
            editor: None,
            _heard: None,
            trigger: cx.focus_handle(),
            scope,
            _left: left,
            rules,
        }
    }

    pub fn saving(&self) -> bool {
        self.pending.is_some()
    }

    /// Takes this frame's value and rules, and opens or closes the field they ask for. `typed` is
    /// off for an application that draws its own editor.
    pub fn follow(&mut self, a: &Appearance, rules: Rc<Rules>, typed: bool, window: &mut Window, cx: &mut Context<Self>) {
        let active = rules.editing.unwrap_or(self.open);
        let old = std::mem::replace(&mut self.rules, rules.clone());
        let (opens, closes) = (active && !self.active, self.active && !active);
        // The value a save is about may arrive before the save says it is done.
        let given = old.value != rules.value && self.pending.as_ref() != Some(&rules.value);
        let renewed = opens || closes || given;
        self.active = active;
        if renewed {
            self.edit += 1;
            self.rest();
        }
        if closes && (self.committed || self.read != rules.value) {
            self.receive(self.read != rules.value, cx);
        }
        self.committed = false;
        if active {
            self.saved = None;
        } else {
            self.read = rules.value.clone();
        }
        if !active || !typed {
            self.editor = None;
            if closes && std::mem::take(&mut self.returns) {
                self.focus_next(window, cx);
            }
            return;
        }
        let same = old.control == rules.control && old.input_type == rules.input_type;
        match &mut self.editor {
            Some(editor) if same => {
                editor.offer(&rules.options, window, cx);
                if renewed {
                    editor.write(&self.text, window, cx);
                }
            }
            none => {
                let (editor, heard) = Editor::new(a, &rules, &self.text, window, cx);
                (*none, self._heard) = (Some(editor), Some(heard));
            }
        }
        if renewed {
            self.focus_next(window, cx);
        }
    }

    /// Back to the saved value.
    fn rest(&mut self) {
        (self.text, self.error, self.pending) = (self.rules.value.clone(), None, None);
    }

    fn receive(&mut self, changed: bool, cx: &mut Context<Self>) {
        self.saved = Some(Saved { at: cx.background_executor().now(), changed });
        self._receipt = Some(cx.spawn(async move |draft, cx| {
            cx.background_executor().timer(RECEIPT).await;
            let _ = draft.update(cx, |draft, cx| {
                draft.saved = None;
                cx.notify();
            });
        }));
    }

    /// Takes the focus to the editor, or to the action that opens it, once this frame is drawn.
    fn focus_next(&self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = cx.entity();
        window.defer(cx, move |window, cx| {
            draft.update(cx, |draft, cx| match &draft.editor {
                Some(editor) => editor.focus(window, cx),
                None => draft.trigger.focus(window, cx),
            });
        });
    }

    /// Takes what was typed, unless it goes past the longest text the value may have.
    fn typed(&mut self, text: &SharedString, cx: &mut Context<Self>) -> bool {
        let length = |text: &str| text.chars().count();
        if self.rules.maxlength.is_some_and(|most| length(text) > most.max(length(&self.text))) {
            return false;
        }
        (self.text, self.error) = (text.clone(), None);
        cx.notify();
        true
    }

    fn turn(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        if let Some(change) = self.rules.on_editing_change.clone() {
            change(open, window, cx);
        }
        cx.notify();
    }

    pub fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.rules.disabled {
            self.turn(true, window, cx);
        }
    }

    pub fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.rest();
        if let Some(editor) = &self.editor {
            editor.write(&self.text, window, cx);
        }
        self.returns = true;
        self.turn(false, window, cx);
    }

    fn busy(&self) -> bool {
        self.committed || self.saving()
    }

    /// Saves the draft. `back` returns the focus to the closed value, or to the field that was refused.
    pub fn save(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.rules.disabled || self.busy() {
            return;
        }
        match self.rules.refusal(&self.text) {
            Some(reason) => self.fail(reason, back, window, cx),
            None => self.send(self.text.clone(), back, window, cx),
        }
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.rules.disabled && !self.busy() {
            self.send(SharedString::default(), true, window, cx);
        }
    }

    /// The focus or a press went elsewhere: an edit that changed nothing closes, another is saved.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.active || self.editor.is_none() || !self.rules.save_on_blur || self.rules.disabled || self.busy() {
            return;
        }
        if self.text == self.rules.value {
            self.returns = false;
            self.turn(false, window, cx);
        } else {
            self.save(false, window, cx);
        }
    }

    /// A press outside the editor. While a list is open the press belongs to it.
    pub fn press_elsewhere(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Editor::Select(select, ..)) = &self.editor
            && !select.selection().is_focused(window)
        {
            return;
        }
        self.leave(window, cx);
    }

    fn fail(&mut self, reason: SharedString, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        (self.error, self.pending) = (Some(reason), None);
        if back {
            self.focus_next(window, cx);
        }
        cx.notify();
    }

    fn send(&mut self, text: SharedString, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(confirm) = self.rules.on_confirm.clone() else { return self.commit(text, back, window, cx) };
        self.edit += 1;
        (self.pending, self.error) = (Some(text.clone()), None);
        cx.notify();
        let (edit, answer) = (self.edit, confirm(&text, window, cx));
        cx.spawn_in(window, async move |draft, cx| {
            let answer = answer.await;
            let _ = draft.update_in(cx, |draft, window, cx| {
                if draft.edit != edit {
                    return;
                }
                match answer {
                    Ok(()) => draft.commit(text, back, window, cx),
                    Err(reason) if blank(&reason) => draft.fail(draft.rules.save_error_message.clone(), back, window, cx),
                    Err(reason) => draft.fail(reason, back, window, cx),
                }
            });
        })
        .detach();
    }

    fn commit(&mut self, text: SharedString, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        (self.text, self.error, self.pending) = (text.clone(), None, None);
        (self.committed, self.returns) = (true, back);
        if let Some(change) = self.rules.on_change.clone() {
            change(&text, window, cx);
        }
        self.turn(false, window, cx);
    }
}
