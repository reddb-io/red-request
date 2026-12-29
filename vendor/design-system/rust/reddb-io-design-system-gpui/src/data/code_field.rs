//! CodeField: the web's `code-field.ts`: an editable field that colours its text as the
//! person types and completes the names of `{{variables}}`.
use super::explorer::digit;
use crate::base::{Field, Input, InputSize, InputVariant, SyntaxKind, Tone, feedback, field_text, motion::surface_pop};
use crate::specs::code_field as spec;
use crate::{Appearance, Elevation};
use gpui_kit::component::input::{
    Enter, Escape, IndentInline, InputEvent, InputModeKind, InputState, MoveDown, MoveUp, Textarea as KitTextarea,
    TextareaState,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Context, ContentMask, ElementId, Entity, Focusable as _, HighlightStyle, Hsla,
    InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, TestSupportExt as _, TextAlign, TextRun, UnderlineStyle,
    Window, base::input::InputBaseState, canvas, component::{Sizable as _, Size}, deferred, div, font, point, px,
    relative, transparent_black,
};
use std::ops::Range;
use std::rc::Rc;

/// What a piece of the text is. Text without a token is plain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodeFieldToken {
    /// A kind a CodeBlock paints too, so one tokenizer colours both.
    Syntax(SyntaxKind),
    /// A variable the application knows.
    Resolved,
    /// A variable it does not.
    Unresolved,
}

/// The word being completed and the bytes a suggestion takes the place of.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodeFieldCompletion {
    pub query: String,
    pub replace: Range<usize>,
}

/// How a field reads its text. Offsets are bytes of UTF-8.
pub trait CodeFieldGrammar {
    /// The coloured pieces, in order and not overlapping.
    fn tokens(&self, text: &str) -> Vec<(Range<usize>, CodeFieldToken)>;

    /// What a suggestion would complete with the caret at `cursor`.
    fn completion_at(&self, text: &str, cursor: usize) -> Option<CodeFieldCompletion> {
        let _ = (text, cursor);
        None
    }

    /// The text after the person takes `suggestion`, and where the caret goes.
    fn complete(&self, text: &str, completion: &CodeFieldCompletion, suggestion: &str) -> (String, usize) {
        let (before, after) = (&text[..completion.replace.start], &text[completion.replace.end..]);
        (format!("{before}{suggestion}{after}"), before.len() + suggestion.len())
    }
}

type Resolves = Rc<dyn Fn(&str) -> bool>;

/// Marks each `{{variable}}` by whether the application knows its name, and completes them.
#[derive(Clone)]
pub struct VariableGrammar(Resolves);

impl VariableGrammar {
    pub fn new(resolves: impl Fn(&str) -> bool + 'static) -> Self {
        Self(Rc::new(resolves))
    }
}

/// The bytes of the name `text` starts with: `/^[A-Za-z_$][\w.$-]*/`.
fn name_length(text: &str) -> usize {
    let first = text.starts_with(|letter: char| letter.is_ascii_alphabetic() || matches!(letter, '_' | '$'));
    let rest = |letter: char| !letter.is_ascii_alphanumeric() && !matches!(letter, '_' | '.' | '$' | '-');
    if first { text.find(rest).unwrap_or(text.len()) } else { 0 }
}

/// The variable `text` starts with: its bytes and its name.
fn variable(text: &str) -> Option<(usize, &str)> {
    let inside = text.strip_prefix("{{")?.trim_start();
    let name = &inside[..name_length(inside)];
    let after = inside[name.len()..].trim_start().strip_prefix("}}")?;
    (!name.is_empty()).then(|| (text.len() - after.len(), name))
}

impl CodeFieldGrammar for VariableGrammar {
    fn tokens(&self, text: &str) -> Vec<(Range<usize>, CodeFieldToken)> {
        let mut tokens = Vec::new();
        let mut from = 0;
        while let Some(at) = text[from..].find("{{") {
            let start = from + at;
            from = match variable(&text[start..]) {
                Some((length, name)) => {
                    let token = if (self.0)(name) { CodeFieldToken::Resolved } else { CodeFieldToken::Unresolved };
                    tokens.push((start..start + length, token));
                    start + length
                }
                None => start + 1,
            };
        }
        tokens
    }

    fn completion_at(&self, text: &str, cursor: usize) -> Option<CodeFieldCompletion> {
        let (before, after) = (text.get(..cursor)?, &text[cursor..]);
        let inside = &before[before.rfind("{{")? + 2..];
        // A closing pair ends the variable, also with the caret between its two braces.
        if inside.contains("}}") || (inside.ends_with('}') && after.starts_with('}')) {
            return None;
        }
        let query = inside.trim_start();
        let rest = |letter: char| !letter.is_ascii_alphanumeric() && !matches!(letter, '_' | '.' | '$' | '-');
        (name_length(query) == query.len()).then(|| CodeFieldCompletion {
            query: query.to_owned(),
            replace: cursor - query.len()..cursor + after.find(rest).unwrap_or(after.len()),
        })
    }

    fn complete(&self, text: &str, completion: &CodeFieldCompletion, suggestion: &str) -> (String, usize) {
        let after = &text[completion.replace.end..];
        let after = after.trim_start().strip_prefix("}}").unwrap_or(after);
        let before = format!("{}{suggestion}}}}}", &text[..completion.replace.start]);
        (format!("{before}{after}"), before.len())
    }
}

type Tokenize = Rc<dyn Fn(&str) -> Vec<(Range<usize>, SyntaxKind)>>;

/// A language's colours, with the variables marked over them when their names are known.
struct LanguageGrammar {
    tokenize: Tokenize,
    marks: bool,
    variables: VariableGrammar,
}

impl CodeFieldGrammar for LanguageGrammar {
    fn tokens(&self, text: &str) -> Vec<(Range<usize>, CodeFieldToken)> {
        let marks = if self.marks { self.variables.tokens(text) } else { Vec::new() };
        let mut tokens = Vec::new();
        for (range, kind) in (self.tokenize)(text) {
            let mut start = range.start;
            for (mark, _) in marks.iter().filter(|(mark, _)| mark.start < range.end && mark.end > range.start) {
                if mark.start > start {
                    tokens.push((start..mark.start, CodeFieldToken::Syntax(kind)));
                }
                start = start.max(mark.end);
            }
            if start < range.end {
                tokens.push((start..range.end, CodeFieldToken::Syntax(kind)));
            }
        }
        tokens.extend(marks);
        tokens.sort_by_key(|(range, _)| range.start);
        tokens
    }

    fn completion_at(&self, text: &str, cursor: usize) -> Option<CodeFieldCompletion> {
        self.variables.completion_at(text, cursor)
    }

    fn complete(&self, text: &str, completion: &CodeFieldCompletion, suggestion: &str) -> (String, usize) {
        self.variables.complete(text, completion, suggestion)
    }
}

/// A name the person can take from the list under the field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodeFieldSuggestion {
    value: SharedString,
    label: SharedString,
    disabled: bool,
}

impl CodeFieldSuggestion {
    pub fn new(value: impl Into<SharedString>) -> Self {
        let value = value.into();
        Self { label: value.clone(), value, disabled: false }
    }

    /// What the list shows instead of the value.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Shows it and does not let it be taken.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Into<SharedString>> From<T> for CodeFieldSuggestion {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

type Change = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The field's own part of a frame, for events that come after it.
#[derive(Clone)]
struct Latest {
    grammar: Rc<dyn CodeFieldGrammar>,
    suggestions: Rc<[CodeFieldSuggestion]>,
    disabled: bool,
    on_change: Option<Change>,
}

/// The list under the field.
struct Listing {
    latest: Latest,
    /// The caller's value as last seen.
    seen: Option<SharedString>,
    completion: Option<CodeFieldCompletion>,
    active: Option<usize>,
    /// The text just took a suggestion, which its own change does not list again.
    taken: bool,
    _events: Subscription,
}

impl Listing {
    fn new<M: InputModeKind>(
        state: &Entity<InputBaseState<M>>,
        latest: Latest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = cx.subscribe_in(state, window, |listing: &mut Self, state, event, window, cx| match event {
            InputEvent::Change => {
                let text = state.read(cx).value();
                if !std::mem::take(&mut listing.taken) {
                    listing.refresh(state, cx);
                }
                if let Some(change) = listing.latest.on_change.clone() {
                    change(&text, window, cx);
                }
                cx.notify();
            }
            InputEvent::Focus => listing.refresh(state, cx),
            InputEvent::Blur => listing.close(cx),
            _ => {}
        });
        Self { latest, seen: None, completion: None, active: None, taken: false, _events: events }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        (self.completion, self.active) = (None, None);
        cx.notify();
    }

    fn refresh<M: InputModeKind>(&mut self, state: &Entity<InputBaseState<M>>, cx: &mut Context<Self>) {
        self.close(cx);
        if !self.latest.disabled && !self.latest.suggestions.is_empty() {
            let state = state.read(cx);
            self.completion = self.latest.grammar.completion_at(&state.value(), state.cursor());
        }
    }

    fn found(&self) -> Vec<CodeFieldSuggestion> {
        let Some(completion) = &self.completion else { return Vec::new() };
        let query = completion.query.to_lowercase();
        self.latest.suggestions.iter().filter(|each| each.value.to_lowercase().starts_with(&query)).cloned().collect()
    }

    /// Moves to the next suggestion that can be taken, around the ends.
    fn step(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let found = self.found();
        let count = found.len() as isize;
        let from = self.active.map_or(-1, |active| active as isize);
        let next = (1..=count).map(|step| (from + by * step).rem_euclid(count.max(1)) as usize);
        if let Some(next) = { next }.find(|next| !found[*next].disabled) {
            self.active = Some(next);
            cx.notify();
        }
        count > 0
    }

    fn take<M: InputModeKind>(
        &mut self,
        index: usize,
        state: &Entity<InputBaseState<M>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let found = self.found();
        let Some(suggestion) = found.get(index).filter(|each| !each.disabled && !self.latest.disabled) else { return };
        let Some(completion) = self.completion.take() else { return };
        self.close(cx);
        self.taken = true;
        let text = state.read(cx).value();
        let (text, cursor) = self.latest.grammar.complete(&text, &completion, &suggestion.value);
        state.update(cx, |state, cx| {
            state.replace_all(text, window, cx);
            state.set_selected_range(cursor..cursor, cx);
            state.focus(window, cx);
        });
    }
}

/// An editable field for code or a template, on one line or on numbered lines.
#[derive(IntoElement)]
pub struct CodeField {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    label_hidden: bool,
    value: Option<SharedString>,
    grammar: Option<Rc<dyn CodeFieldGrammar>>,
    tokenize: Option<Tokenize>,
    resolves: Option<Resolves>,
    suggestions: Rc<[CodeFieldSuggestion]>,
    gutter: bool,
    rows: usize,
    size: Option<InputSize>,
    placeholder: SharedString,
    help: Option<SharedString>,
    required: bool,
    disabled: bool,
    on_change: Option<Change>,
}

/// The Spec's step of a field's size, whose names every generated module repeats.
fn step(size: InputSize) -> spec::Size {
    match size {
        InputSize::ThreeXs => spec::Size::ThreeXs,
        InputSize::TwoXs => spec::Size::TwoXs,
        InputSize::Xs => spec::Size::Xs,
        InputSize::Sm => spec::Size::Sm,
        InputSize::Md => spec::Size::Md,
        InputSize::Lg => spec::Size::Lg,
        InputSize::Xl => spec::Size::Xl,
        InputSize::TwoXl => spec::Size::TwoXl,
    }
}

/// How large the letters of a field are: an Input's own at the same size.
fn letters(a: &Appearance, size: InputSize) -> Pixels {
    field_text(a, size).unwrap_or_else(|| a.text_size(a.field_role()))
}

/// How tall a numbered line is, as the web's `leading-relaxed`.
fn line(a: &Appearance, size: InputSize) -> Pixels {
    Appearance::whole_line(letters(a, size), 1.65)
}

/// How wide the three digits of a line's number are.
fn digits(a: &Appearance, size: InputSize, window: &Window) -> Pixels {
    digit(a.mono_family(), letters(a, size), window) * 3.
}

impl CodeField {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            label_hidden: false,
            value: None,
            grammar: None,
            tokenize: None,
            resolves: None,
            suggestions: Rc::new([]),
            gutter: false,
            rows: 5,
            size: None,
            placeholder: SharedString::default(),
            help: None,
            required: false,
            disabled: false,
            on_change: None,
        }
    }

    /// Keeps the label for assistive technology only.
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// The text. It is written when it changes, so the caret stays while the caller echoes
    /// each edit back.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Colours the text with a tokenizer: the ranges a CodeBlock takes in `syntax`.
    pub fn syntax(mut self, tokenize: impl Fn(&str) -> Vec<(Range<usize>, SyntaxKind)> + 'static) -> Self {
        self.tokenize = Some(Rc::new(tokenize));
        self
    }

    /// Reads the text with the application's own grammar, before `syntax`.
    pub fn grammar(mut self, grammar: Rc<dyn CodeFieldGrammar>) -> Self {
        self.grammar = Some(grammar);
        self
    }

    /// The names of the variables that exist. Any other is marked.
    pub fn resolved(self, names: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        let names: Vec<SharedString> = names.into_iter().map(Into::into).collect();
        self.resolved_by(move |name| names.iter().any(|known| known.as_ref() == name))
    }

    /// Whether a variable exists, by its name.
    pub fn resolved_by(mut self, resolves: impl Fn(&str) -> bool + 'static) -> Self {
        self.resolves = Some(Rc::new(resolves));
        self
    }

    /// The names offered while the person types one.
    pub fn suggestions(mut self, suggestions: impl IntoIterator<Item = impl Into<CodeFieldSuggestion>>) -> Self {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// Several lines, each with its number.
    pub fn gutter(mut self, gutter: bool) -> Self {
        self.gutter = gutter;
        self
    }

    /// The lines in view with `gutter`. By default 5.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// The size of the field, its text, its label, its help and its suggestions together,
    /// relative to Density: one line is as tall as an [`Input`] of the same size. A
    /// `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    fn resolved_size(&self) -> InputSize {
        self.size.unwrap_or_else(|| self.appearance.control_size().into())
    }

    /// A hint while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Text under the field.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Marks the label.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Takes no edits and no focus.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the whole text after every edit and every suggestion taken.
    pub fn on_change(mut self, change: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }

    fn draw<M: InputModeKind>(
        self,
        state: Entity<InputBaseState<M>>,
        control: impl FnOnce(&Self, &Entity<InputBaseState<M>>) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let p = a.palette();
        let id = &self.id;
        let size = self.resolved_size();
        let slots = spec::resolve(spec::Props { size: step(size) });
        let grammar = self.grammar.clone().unwrap_or_else(|| {
            let resolves = self.resolves.clone().unwrap_or_else(|| Rc::new(|_: &str| false));
            let variables = VariableGrammar(resolves);
            match self.tokenize.clone() {
                Some(tokenize) => Rc::new(LanguageGrammar { tokenize, marks: self.resolves.is_some(), variables }),
                None => Rc::new(variables),
            }
        });
        let latest = Latest {
            grammar: grammar.clone(),
            suggestions: self.suggestions.clone(),
            disabled: self.disabled,
            on_change: self.on_change.clone(),
        };
        let listing = {
            let (state, latest) = (state.clone(), latest.clone());
            window.use_keyed_state((id.clone(), "listing"), cx, move |window, cx| Listing::new(&state, latest, window, cx))
        };
        let value = self.value.clone().filter(|value| listing.read(cx).seen.as_ref() != Some(value));
        listing.update(cx, |listing, _| {
            listing.latest = latest;
            if value.is_some() {
                listing.seen = value.clone();
            }
        });
        // An echo of the person's own edit is not written again: it would move the caret.
        if let Some(value) = value.filter(|value| state.read(cx).value() != *value) {
            state.update(cx, |state, cx| state.set_value(value, window, cx));
        }

        let (found, active) = {
            let listing = listing.read(cx);
            (listing.found(), listing.active)
        };
        let list = (!self.disabled && !found.is_empty()).then(|| {
            let options = found.iter().enumerate().map(|(index, suggestion)| {
                let (listing, state) = (listing.clone(), state.clone());
                let on = active == Some(index);
                slots
                    .option
                    .apply(div(), a)
                    .id((id.clone(), format!("suggestion-{}", suggestion.value)))
                    .test_support()
                    .role(Role::ListBoxOption)
                    .aria_label(suggestion.label.clone())
                    .aria_selected(on)
                    .when(on, |option| option.bg(p.selected.gpui()))
                    .map(|option| if suggestion.disabled { option.opacity(0.5) } else { option.cursor_pointer() })
                    // The caret stays in the field.
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(move |_, window, cx| {
                        listing.update(cx, |listing, cx| listing.take(index, &state, window, cx))
                    })
                    .child(suggestion.label.clone())
            });
            let list = slots
                .list
                .apply_text(div(), a)
                .id((id.clone(), "suggestions"))
                .test_support()
                .role(Role::ListBox)
                .aria_label(format!("{} suggestions", self.label))
                .occlude()
                .max_h(px(256.))
                .overflow_y_scroll()
                .text_color(p.ink.gpui())
                .shadow(a.elevation_shadow(Elevation::Overlay))
                .children(options);
            // It pops once, as it opens: the names it narrows to while the person types stay put.
            let list = surface_pop(div().child(list), (id.clone(), "pop"), a);
            deferred(div().absolute().top(relative(1.)).left_0().w_full().mt(s.gap_sm()).child(list))
                .with_priority(crate::base::layer::above(crate::base::layer::LIST))
        });

        let gutter = self.gutter.then(|| Gutter {
            // The room before the digits, the digits, the gap after them and the rule.
            width: digits(a, size, window) + slots.gutter.resolve_padding_start(a) + s.gap_sm() + px(1.),
            gap: s.gap_sm(),
            ground: p.border_muted().gpui(),
            line: p.border_muted().gpui(),
            ink: p.muted.gpui(),
            radius: a.radius() - px(1.),
        });
        let letters = Letters {
            family: a.mono_family(),
            size: letters(a, size),
            line: line(a, size),
            ink: p.ink.gpui(),
            styles: [CodeFieldToken::Resolved, CodeFieldToken::Unresolved].map(|token| style(a, token)),
        };
        let paint = {
            let (a, state) = (a.clone(), state.clone());
            canvas(
                |_, _, _| {},
                move |bounds, (), window, cx| overlay(&a, &state, &*grammar, &letters, gutter.as_ref(), bounds, window, cx),
            )
        };
        let keys = |by: isize| {
            let (listing, state) = (listing.clone(), state.clone());
            move |cx: &mut App| {
                listing.update(cx, |listing, cx| {
                    if listing.found().is_empty() {
                        listing.refresh(&state, cx);
                    }
                    if listing.step(by, cx) {
                        cx.stop_propagation();
                    }
                })
            }
        };
        let take = {
            let (listing, state) = (listing.clone(), state.clone());
            move |window: &mut Window, cx: &mut App| {
                listing.update(cx, |listing, cx| {
                    if let Some(active) = listing.active {
                        cx.stop_propagation();
                        listing.take(active, &state, window, cx);
                    }
                })
            }
        };
        let (down, up, enter, leave) = (keys(1), keys(-1), take.clone(), listing.clone());
        let clicked = {
            let state = state.clone();
            move |cx: &mut App| listing.update(cx, |listing, cx| listing.refresh(&state, cx))
        };
        let field = div()
            .relative()
            .min_w_0()
            .child(
                div()
                    // The field binds these keys to its own actions, which run before a key listener.
                    .capture_action(move |_: &MoveDown, _, cx| down(cx))
                    .capture_action(move |_: &MoveUp, _, cx| up(cx))
                    .capture_action(move |_: &Enter, window, cx| enter(window, cx))
                    .capture_action(move |_: &IndentInline, window, cx| take(window, cx))
                    .capture_action(move |_: &Escape, _, cx| {
                        leave.update(cx, |listing, cx| {
                            if !listing.found().is_empty() {
                                cx.stop_propagation();
                                listing.close(cx);
                            }
                        })
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| clicked(cx))
                    .child(control(&self, &state)),
            )
            .child(div().absolute().inset_0().when(self.disabled, |over| over.opacity(0.5)).child(paint.size_full()))
            .children(list);
        let around = Field::new(a, id.clone(), self.label.clone())
            .around(size.into())
            .label_hidden(self.label_hidden)
            .help(self.help.clone().unwrap_or_default())
            .required(if self.required { "Required" } else { "" })
            .disabled(self.disabled);
        around.control((!self.disabled).then(|| state.focus_handle(cx)), field)
    }
}

impl RenderOnce for CodeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let placeholder = self.placeholder.clone();
        if !self.gutter {
            let state = window.use_keyed_state((self.id.clone(), "line"), cx, |window, cx| {
                InputState::new(window, cx).placeholder(placeholder.clone())
            });
            if *state.read(cx).presentation().placeholder() != placeholder {
                state.update(cx, |state, cx| state.set_placeholder(placeholder, window, cx));
            }
            let control = |field: &Self, state: &Entity<InputState>| {
                Input::new(&field.appearance, field.id.clone(), state, field.label.clone())
                    .size(field.resolved_size())
                    .variant(InputVariant::Outline)
                    .mono(true)
                    .concealed()
                    .disabled(field.disabled)
                    .into_any_element()
            };
            return self.draw(state, control, window, cx);
        }
        let rows = self.rows;
        let state = window.use_keyed_state((self.id.clone(), "lines"), cx, |window, cx| {
            TextareaState::new(window, cx).rows(rows).soft_wrap(false).placeholder(placeholder.clone())
        });
        if *state.read(cx).presentation().placeholder() != placeholder {
            state.update(cx, |state, cx| state.set_placeholder(placeholder, window, cx));
        }
        let digits = digits(&self.appearance, self.resolved_size(), window);
        let control = move |field: &Self, state: &Entity<TextareaState>| {
            let a = &field.appearance;
            let size = field.resolved_size();
            let slots = spec::resolve(spec::Props { size: step(size) });
            let (side, block) = (slots.code.resolve_padding_x(a), slots.code.resolve_padding_y(a));
            // The kit's own inset, the least it has.
            let own = Size::XSmall.input_px();
            let height = line(a, size) * field.rows as f32 + block * 2.;
            let floor = slots.area.resolve_min_height(a).unwrap_or_default() * 3.;
            let area = KitTextarea::new(state)
                .with_size(Size::XSmall)
                .aria_label(field.label.clone())
                .disabled(field.disabled);
            let area = slots
                .area
                .apply_styled(area, a)
                .py(block)
                .pl(digits + side - own)
                .pr(side - own)
                .font_family(a.mono_family())
                .text_size(letters(a, size))
                .line_height(line(a, size))
                .bg(a.palette().canvas.gpui())
                .text_color(transparent_black())
                .when(field.disabled, |field| field.opacity(0.5))
                // The edge is inside the box here and around it on the web.
                .h(height.max(floor) + px(2.));
            div().id(field.id.clone()).test_support().child(area).into_any_element()
        };
        self.draw(state, control, window, cx)
    }
}

/// The column of line numbers.
struct Gutter {
    width: Pixels,
    gap: Pixels,
    ground: Hsla,
    line: Hsla,
    ink: Hsla,
    radius: Pixels,
}

/// How the letters over the field look.
struct Letters {
    family: SharedString,
    size: Pixels,
    /// How tall a line is until the field has measured its own.
    line: Pixels,
    ink: Hsla,
    styles: [HighlightStyle; 2],
}

fn style(a: &Appearance, token: CodeFieldToken) -> HighlightStyle {
    let marked = |tone: Tone| feedback::colors(a, tone).foreground.gpui();
    match token {
        CodeFieldToken::Syntax(kind) => kind.style(a),
        CodeFieldToken::Resolved => HighlightStyle { color: Some(marked(Tone::Success)), ..Default::default() },
        CodeFieldToken::Unresolved => {
            let color = marked(Tone::Danger);
            let underline = UnderlineStyle { color: Some(color), thickness: px(1.), wavy: true };
            HighlightStyle { color: Some(color), underline: Some(underline), ..Default::default() }
        }
    }
}

/// Paints the letters where the field put its own, which are transparent, and the number of
/// each line in view. It runs after the field, so both move together.
#[allow(clippy::too_many_arguments)]
fn overlay<M: InputModeKind>(
    a: &Appearance,
    state: &Entity<InputBaseState<M>>,
    grammar: &dyn CodeFieldGrammar,
    letters: &Letters,
    gutter: Option<&Gutter>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let text = state.read(cx).value();
    let height = state.read(cx).line_height().unwrap_or(letters.line);
    let inside = Bounds::from_corners(bounds.origin + point(px(1.), px(1.)), bounds.bottom_right() - point(px(1.), px(1.)));
    let plain = |len: usize, color: Hsla| TextRun {
        len,
        color,
        font: font(letters.family.clone()),
        ..Default::default()
    };
    let tokens: Vec<_> = grammar.tokens(&text).into_iter().filter(|(range, _)| text.get(range.clone()).is_some()).collect();
    let mut start = 0;
    let mut lines = Vec::new();
    for (number, line) in text.split('\n').enumerate() {
        let range = start..start + line.len();
        start = range.end + 1;
        // Only a line in view has a place.
        let Some(at) = state.read(cx).range_to_bounds(&(range.start..range.start)) else { continue };
        let mut runs = Vec::new();
        let mut from = range.start;
        for (token, kind) in tokens.iter().filter(|(token, _)| token.start < range.end && token.end > range.start) {
            let (begin, end) = (token.start.max(from), token.end.min(range.end));
            if begin >= end {
                continue;
            }
            if begin > from {
                runs.push(plain(begin - from, letters.ink));
            }
            let look = match kind {
                CodeFieldToken::Resolved => letters.styles[0],
                CodeFieldToken::Unresolved => letters.styles[1],
                kind => style(a, *kind),
            };
            let mut run = plain(end - begin, look.color.unwrap_or(letters.ink));
            run.font.weight = look.font_weight.unwrap_or(run.font.weight);
            run.font.style = look.font_style.unwrap_or(run.font.style);
            run.underline = look.underline;
            runs.push(run);
            from = end;
        }
        if from < range.end {
            runs.push(plain(range.end - from, letters.ink));
        }
        lines.push((number + 1, at.origin, SharedString::from(line.to_owned()), runs));
    }
    let left = gutter.map_or(inside.left(), |gutter| inside.left() + gutter.width);
    let clip = Bounds::from_corners(point(left, inside.top()), inside.bottom_right());
    window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
        for (_, at, line, runs) in lines.iter().filter(|(_, _, line, _)| !line.is_empty()) {
            let shaped = window.text_system().shape_line(line.clone(), letters.size, runs, None);
            let _ = shaped.paint(*at, height, TextAlign::Left, None, window, cx);
        }
    });
    let Some(gutter) = gutter else { return };
    let column = Bounds::from_corners(inside.origin, point(left, inside.bottom()));
    window.with_content_mask(Some(ContentMask { bounds: column }), |window| {
        let corners = gpui_kit::Corners { top_left: gutter.radius, bottom_left: gutter.radius, ..Default::default() };
        window.paint_quad(gpui_kit::fill(column, gutter.ground).corner_radii(corners));
        let edge = Bounds::from_corners(point(left - px(1.), column.top()), column.bottom_right());
        window.paint_quad(gpui_kit::fill(edge, gutter.line));
        for (number, at, _, _) in &lines {
            let number = number.to_string();
            let run = plain(number.len(), gutter.ink);
            let shaped = window.text_system().shape_line(number.into(), letters.size, &[run], None);
            let at = point(left - px(1.) - gutter.gap - shaped.width, at.y);
            let _ = shaped.paint(at, height, TextAlign::Left, None, window, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(names: &'static [&'static str]) -> VariableGrammar {
        VariableGrammar::new(move |name| names.contains(&name))
    }

    #[test]
    fn variables_are_marked_by_whether_they_exist() {
        let grammar = known(&["host", "api.key"]);
        let text = "é {{ host }}/{{api.key}}?{{ 1x }}{{{nope}}}";
        let read: Vec<_> = grammar.tokens(text).into_iter().map(|(range, token)| (&text[range], token)).collect();
        use CodeFieldToken::{Resolved, Unresolved};
        assert_eq!(read, [("{{ host }}", Resolved), ("{{api.key}}", Resolved), ("{{nope}}", Unresolved)]);
    }

    #[test]
    fn a_name_completes_with_its_closing_braces() {
        let grammar = known(&[]);
        let at = |text: &str, cursor: usize| grammar.completion_at(text, cursor).map(|found| (found.query, found.replace));
        assert_eq!(at("{{ ho", 5), Some(("ho".into(), 3..5)));
        assert_eq!(at("{{host}}", 4), Some(("ho".into(), 2..6)));
        assert_eq!(at("{{", 2), Some((String::new(), 2..2)));
        // Before the variable, after it, between its braces, and in something that is not a name.
        assert_eq!([at("{{host}}", 0), at("{{host}}", 8), at("{{host}}", 7), at("{{ a b", 6)], [None, None, None, None]);
        let take = |text: &str, cursor: usize| grammar.complete(text, &grammar.completion_at(text, cursor).unwrap(), "host");
        assert_eq!(take("{{ ho", 5), ("{{ host}}".into(), 9));
        assert_eq!(take("{{ho }}/x", 4), ("{{host}}/x".into(), 8));
    }

    #[test]
    fn variables_are_cut_out_of_the_syntax_they_sit_in() {
        let quoted: Tokenize = Rc::new(|text| vec![(0..text.len(), SyntaxKind::String)]);
        let read = |marks: bool| {
            LanguageGrammar { tokenize: quoted.clone(), marks, variables: known(&["id"]) }.tokens("\"/a/{{id}}/b\"")
        };
        let string = CodeFieldToken::Syntax(SyntaxKind::String);
        assert_eq!(read(true), [(0..4, string), (4..10, CodeFieldToken::Resolved), (10..13, string)]);
        assert_eq!(read(false), [(0..13, string)]);
    }
}
