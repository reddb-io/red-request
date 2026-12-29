//! The web's one-time code entry (`OneTimeCodeInput.tsx`, `core/one-time-code.ts`):
//! one character per cell, letters and digits only. Typing moves on, a pasted code
//! spreads over the cells, the arrows, Home and End move between them, and backspace
//! in an empty cell clears the one before it. A cell pops as it takes its character,
//! and a pasted code pops cell by cell.

use super::{Fieldset, Input, InputSize, InputVariant};
use crate::Appearance;
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, TestSupportExt as _, Window,
    component::input::{Backspace, InputEvent, InputState, MoveEnd, MoveHome, MoveLeft, MoveRight, Paste},
    div,
};
use std::{rc::Rc, time::Instant};

type Report = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The web's `codeCharacters`: the letters and digits of `text`, at most `limit`.
fn code_characters(text: &str, limit: usize) -> Vec<char> {
    text.chars().filter(char::is_ascii_alphanumeric).take(limit).collect()
}

/// What a cell holding `old` reads once its text is `text`: the character just typed,
/// on whichever side of the old one it landed.
fn typed_character(text: &str, old: Option<char>) -> Option<char> {
    let characters = code_characters(text, usize::MAX);
    match (characters.first(), characters.last()) {
        (Some(first), Some(last)) if characters.len() > 1 && old == Some(*last) && old != Some(*first) => Some(*first),
        (_, last) => last.copied(),
    }
}

/// The cells' editors and what they hold, kept across frames.
struct CodeState {
    inputs: Vec<Entity<InputState>>,
    cells: Vec<Option<char>>,
    /// When the user last filled each cell, and how many cells into a paste.
    filled: Vec<Option<(usize, Instant)>>,
    /// The code last reported, or set from the caller.
    published: String,
    /// The code the caller last passed, so a caller that keeps passing it does not undo edits.
    seen: Option<SharedString>,
    change: Option<Report>,
    complete: Option<Report>,
    _subscriptions: Vec<Subscription>,
}

impl CodeState {
    fn new(length: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inputs: Vec<_> = (0..length).map(|_| cx.new(|cx| InputState::new(window, cx))).collect();
        let subscriptions = inputs
            .iter()
            .enumerate()
            .map(|(index, input)| {
                cx.subscribe_in(input, window, move |state, _, event, window, cx| {
                    if matches!(event, InputEvent::Change) {
                        state.typed(index, window, cx);
                    }
                })
            })
            .collect();
        Self {
            inputs,
            cells: vec![None; length],
            filled: vec![None; length],
            published: String::new(),
            seen: None,
            change: None,
            complete: None,
            _subscriptions: subscriptions,
        }
    }

    fn show(&self, index: usize, window: &mut Window, cx: &mut App) {
        let text = self.cells[index].map(String::from).unwrap_or_default();
        self.inputs[index].update(cx, |input, cx| {
            if input.value() != text.as_str() {
                input.set_value(text, window, cx);
            }
        });
    }

    fn typed(&mut self, index: usize, window: &mut Window, cx: &mut App) {
        let text = self.inputs[index].read(cx).value().to_string();
        let next = typed_character(&text, self.cells[index]);
        if next == self.cells[index] && text.chars().count() <= 1 && text.chars().next() == next {
            return;
        }
        self.cells[index] = next;
        self.filled[index] = next.map(|_| (0, cx.background_executor().now()));
        self.show(index, window, cx);
        self.publish(window, cx);
        if next.is_some() {
            self.focus(index + 1, window, cx);
        }
    }

    /// Spreads a pasted code from `index`; false when it holds no letter or digit.
    fn paste(&mut self, index: usize, text: &str, window: &mut Window, cx: &mut App) -> bool {
        let characters = code_characters(text, self.cells.len() - index);
        if characters.is_empty() {
            return false;
        }
        for (offset, character) in characters.iter().enumerate() {
            self.cells[index + offset] = Some(*character);
            self.filled[index + offset] = Some((offset, cx.background_executor().now()));
            self.show(index + offset, window, cx);
        }
        self.publish(window, cx);
        self.focus(index + characters.len() - 1, window, cx);
        true
    }

    /// Backspace in an empty cell clears the one before it, as a browser does once the
    /// web's key handler has moved the focus there.
    fn erase_before(&mut self, index: usize, window: &mut Window, cx: &mut App) -> bool {
        if self.cells[index].is_some() || index == 0 {
            return false;
        }
        self.cells[index - 1] = None;
        self.show(index - 1, window, cx);
        self.publish(window, cx);
        self.focus(index - 1, window, cx);
        true
    }

    fn publish(&mut self, window: &mut Window, cx: &mut App) {
        let code: String = self.cells.iter().flatten().collect();
        let changed = code != self.published;
        self.published = code.clone();
        if changed && let Some(change) = self.change.clone() {
            change(&code, window, cx);
        }
        if self.cells.iter().all(Option::is_some) && let Some(complete) = self.complete.clone() {
            complete(&code, window, cx);
        }
    }

    fn focus(&self, index: usize, window: &mut Window, cx: &mut App) {
        let index = index.min(self.inputs.len() - 1);
        self.inputs[index].update(cx, |input, cx| input.focus(window, cx));
    }

    /// The caller's code, when it changes to one the cells do not already make.
    fn sync(&mut self, value: SharedString, window: &mut Window, cx: &mut App) {
        if self.seen.as_ref() == Some(&value) {
            return;
        }
        let code: String = value.chars().take(self.cells.len()).collect();
        self.seen = Some(value);
        if code == self.published {
            return;
        }
        let mut characters = code.chars();
        for index in 0..self.cells.len() {
            self.cells[index] = characters.next();
            self.show(index, window, cx);
        }
        self.published = code;
    }
}

/// A verification code entered one character per cell, as the web's OneTimeCodeInput.
/// [`OneTimeCodeInput::on_change`] hears every edit and [`OneTimeCodeInput::on_complete`]
/// a code with every cell filled. The value passed in shows when it changes, so a caller
/// can set it or keep passing the same one while the user edits.
#[derive(IntoElement)]
pub struct OneTimeCodeInput {
    appearance: Appearance,
    id: ElementId,
    length: usize,
    value: SharedString,
    label: Option<SharedString>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    on_change: Option<Report>,
    on_complete: Option<Report>,
}

impl OneTimeCodeInput {
    /// A code of `length` cells, from one to twelve.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, length: usize) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            length: length.clamp(1, 12),
            value: SharedString::default(),
            label: None,
            help: None,
            error: None,
            disabled: false,
            on_change: None,
            on_complete: None,
        }
    }

    /// Size of the cells, `ThreeXs` to `TwoXl`, matching Input's; the legend, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
    }

    /// The visible name of the code's cells, a legend over them as the web's `label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The code the cells show, as the web's `value`.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Supporting text under the cells, as the web's `help`. Needs a [`Self::label`].
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The current validation error, marking every cell invalid, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Disables every cell, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hears the code after each edit or paste, as the web's `onValueChange`.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Hears the code once every cell holds a character, as the web's `onComplete`.
    pub fn on_complete(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for OneTimeCodeInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let length = self.length;
        let state = window.use_keyed_state((self.id.clone(), format!("cells-{length}")), cx, |window, cx| {
            CodeState::new(length, window, cx)
        });
        state.update(cx, |state, cx| {
            state.change = self.on_change.clone();
            state.complete = self.on_complete.clone();
            state.sync(self.value.clone(), window, cx);
        });
        let inputs = state.read(cx).inputs.clone();
        let (motion, now) = (a.for_app(cx), cx.background_executor().now());
        let pops: Vec<Option<f32>> = state
            .read(cx)
            .filled
            .iter()
            .map(|filled| {
                let (step, at) = (*filled)?;
                super::motion::filled_scale(&motion, step, now.saturating_duration_since(at))
            })
            .collect();
        if pops.iter().any(Option::is_some) {
            window.request_animation_frame();
        }
        let cell = a.control_height(None);
        let mut row = div()
            .id(self.id.clone())
            .test_support()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(a.spatial().gap_sm());
        if self.label.is_none() {
            row = row.role(Role::Group);
        }
        for (index, input) in inputs.iter().enumerate() {
            // The Input binds these keys to its own caret, which runs before any key
            // listener, so the cell takes the actions on their way down.
            let moves = |target: usize| {
                let state = state.clone();
                move |window: &mut Window, cx: &mut App| {
                    state.update(cx, |state, cx| state.focus(target, window, cx));
                    cx.stop_propagation();
                }
            };
            let (left, right, home, end) = (moves(index.saturating_sub(1)), moves(index + 1), moves(0), moves(length - 1));
            let (paste, erase) = (state.clone(), state.clone());
            row = row.child(
                div()
                    .capture_action(move |_: &MoveLeft, window, cx| left(window, cx))
                    .capture_action(move |_: &MoveRight, window, cx| right(window, cx))
                    .capture_action(move |_: &MoveHome, window, cx| home(window, cx))
                    .capture_action(move |_: &MoveEnd, window, cx| end(window, cx))
                    .capture_action(move |_: &Paste, window, cx| {
                        let text = cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default();
                        if paste.update(cx, |state, cx| state.paste(index, &text, window, cx)) {
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &Backspace, window, cx| {
                        if erase.update(cx, |state, cx| state.erase_before(index, window, cx)) {
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        Input::new(a, (self.id.clone(), index.to_string()), input, format!("Digit {} of {length}", index + 1))
                            .variant(InputVariant::Outline)
                            .invalid(self.error.is_some())
                            .disabled(self.disabled)
                            .segment(cell)
                            .pop(pops[index]),
                    ),
            );
        }
        match self.label {
            Some(label) => {
                let mut group = Fieldset::new(a, (self.id, "fieldset"), label).disabled(self.disabled);
                if let Some(help) = self.help {
                    group = group.help(help);
                }
                if let Some(error) = self.error {
                    group = group.error(error);
                }
                group.controls(move |_| [row]).into_any_element()
            }
            None => row.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_keeps_the_character_just_typed_on_either_side_of_the_old_one() {
        assert_eq!(typed_character("4", None), Some('4'));
        assert_eq!(typed_character("47", Some('4')), Some('7'));
        assert_eq!(typed_character("74", Some('4')), Some('7'));
        assert_eq!(typed_character("44", Some('4')), Some('4'));
        assert_eq!(typed_character("-", Some('4')), None);
        assert_eq!(typed_character("", Some('4')), None);
    }

    #[test]
    fn a_code_is_its_letters_and_digits_up_to_the_cells_left() {
        assert_eq!(code_characters("12-34 5a", 5).into_iter().collect::<String>(), "12345");
        assert!(code_characters(" - ", 6).is_empty());
    }
}
