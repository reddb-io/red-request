//! A saved value and the way to change it, as the web's InlineEdit.

use super::content::icon_box;
use super::inline_draft::{Draft, Editor, InlineEditControl, InlineEditInputType, InlineEditVisibility, Rules, blank};
use super::inputs::field_type;
use super::motion::{arrival_frame, arriving, message_frames};
use super::{Button, ButtonVariant, Field, FieldSize, IconButton, IconSize, Input, SelectOption, Textarea, Tone, feedback, spec_sizes::field_step};
use crate::{Appearance, IconName, TextRole, TypeRole as _, specs::inline_edit as spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Task,
    TestSupportExt as _, Window, base::Button as KitButton, component::input::Enter, div, prelude::FluentBuilder as _,
    px, transparent_black,
};
use std::rc::Rc;

/// How a saved value is read: `Text` (default) beside an Edit button, `Input`, as wide as its
/// editor with a status line under it, or `Field`, a closed field whose whole row opens the editor.
pub type InlineEditPresentation = spec::Presentation;

/// Where the name stands: `Stacked` (default) over the value, or `Row`, beside it in a settings panel.
pub type InlineEditLayout = spec::Layout;

type EditHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Confirmation button style while editing (`Text` Save/Cancel, or `Icons`, a check, a cross and a trash can).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineEditActionStyle {
    #[default]
    Text,
    Icons,
}

/// A saved value, and the field that changes it in its place (DESIGN.md "Saved and editable values").
///
/// It keeps the draft: a person opens the field, Enter saves (Ctrl+Enter in a `Textarea`), Escape
/// drops the draft, and [`InlineEdit::on_change`] hears the new value, which the application hands
/// back in the next frame. [`InlineEdit::on_confirm`] saves it first, and a save that fails keeps
/// the draft open. A value that comes back changed enters as an arriving row does, and a `Field`
/// says it was saved.
///
/// An application with a draft of its own, such as a [`super::Form`] that saves several values at
/// once, passes the [`InlineEdit::editor`] and `editing`, and answers `on_edit`, `on_save`,
/// `on_cancel` and `on_clear`. Only the actions it answers are drawn.
#[derive(IntoElement)]
pub struct InlineEdit {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    rules: Rules,
    default_editing: bool,
    rows: usize,
    search_placeholder: Option<SharedString>,
    empty_text: Option<SharedString>,
    activate_on_click: bool,
    edit_visibility: Option<InlineEditVisibility>,
    empty_label: Option<SharedString>,
    suffix: Option<SharedString>,
    icon: Option<IconName>,
    presentation: InlineEditPresentation,
    layout: InlineEditLayout,
    size: FieldSize,
    action_style: InlineEditActionStyle,
    clearable: bool,
    saving: bool,
    error: Option<SharedString>,
    source_label: Option<SharedString>,
    saved_label: SharedString,
    edit_label: SharedString,
    save_label: SharedString,
    cancel_label: SharedString,
    clear_label: SharedString,
    on_edit: Option<EditHandler>,
    on_save: Option<EditHandler>,
    on_cancel: Option<EditHandler>,
    on_clear: Option<EditHandler>,
    editor: Option<AnyElement>,
}

impl InlineEdit {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            description: None,
            rules: Rules::new(value.into()),
            default_editing: false,
            rows: 3,
            search_placeholder: None,
            empty_text: None,
            activate_on_click: false,
            edit_visibility: None,
            empty_label: None,
            suffix: None,
            icon: None,
            presentation: InlineEditPresentation::default(),
            layout: InlineEditLayout::default(),
            size: FieldSize::default(),
            action_style: InlineEditActionStyle::default(),
            clearable: false,
            saving: false,
            error: None,
            source_label: None,
            saved_label: "Saved".into(),
            edit_label: "Edit".into(),
            save_label: "Save".into(),
            cancel_label: "Cancel".into(),
            clear_label: "Clear".into(),
            on_edit: None,
            on_save: None,
            on_cancel: None,
            on_clear: None,
            editor: None,
        }
    }

    /// Sizes the name, the value and the actions together, relative to Density. `Md` by default.
    /// Give an editor of your own [`InlineEdit::editor_size`], so it stands level with its actions.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The step the editor's actions stand on: the size's own, or one step quieter as `Text`.
    pub fn editor_size(&self) -> crate::ControlSize {
        if self.presentation == InlineEditPresentation::Text { self.size.header() } else { self.size.controls() }
    }

    pub fn action_style(mut self, style: InlineEditActionStyle) -> Self {
        self.action_style = style;
        self
    }

    /// Adds an action that leaves the value empty, whatever is `required`.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// What the value is edited in: an `Input` (default), a `Textarea` or a `Select`.
    pub fn control(mut self, control: InlineEditControl) -> Self {
        self.rules.control = control;
        self
    }

    /// What an `Input` holds: `Text` by default. A `Password` is never read out.
    pub fn input_type(mut self, input_type: InlineEditInputType) -> Self {
        self.rules.input_type = input_type;
        self
    }

    /// The options of a `Select`. The saved value reads as its option's label.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.rules.options = options.into_iter().collect();
        self
    }

    /// The hint in a `Select`'s search field. "Search options" by default.
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }

    /// What a `Select` says when no option matches the search. "No matching options" by default.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// How many lines a `Textarea` shows. Three by default.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// The most characters a person can write.
    pub fn maxlength(mut self, characters: usize) -> Self {
        self.rules.maxlength = Some(characters);
        self
    }

    /// Whether the value must hold more than spaces. True by default.
    pub fn required(mut self, required: bool) -> Self {
        self.rules.required = required;
        self
    }

    /// Checks the draft before it is saved: what it returns is said under the field, and nothing is saved.
    pub fn validate(mut self, check: impl Fn(&str) -> Option<SharedString> + 'static) -> Self {
        self.rules.validate = Some(Rc::new(check));
        self
    }

    /// Opens the editor on a press on the saved value too. A `Field` always does.
    pub fn activate_on_click(mut self, activate: bool) -> Self {
        self.activate_on_click = activate;
        self
    }

    /// Saves a changed draft when the focus or a press goes elsewhere, and closes one that did not change.
    pub fn save_on_blur(mut self, save: bool) -> Self {
        self.rules.save_on_blur = save;
        self
    }

    /// When the Edit button or the pencil shows. `Hover` by default in a `Field` with a value, `Always` elsewhere.
    pub fn edit_visibility(mut self, visibility: InlineEditVisibility) -> Self {
        self.edit_visibility = Some(visibility);
        self
    }

    /// What is said of a required value left empty. "Enter a value." by default.
    pub fn required_message(mut self, message: impl Into<SharedString>) -> Self {
        self.rules.required_message = message.into();
        self
    }

    /// Stands for a value whose option is gone or disabled. "Option unavailable." by default.
    pub fn unavailable_message(mut self, message: impl Into<SharedString>) -> Self {
        self.rules.unavailable_message = message.into();
        self
    }

    /// What is said of a failed save that gives no reason. "Could not save. Try again." by default.
    pub fn save_error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.rules.save_error_message = message.into();
        self
    }

    /// Hears a value that was saved.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.rules.on_change = Some(Rc::new(handler));
        self
    }

    /// Hears the editor open and close.
    pub fn on_editing_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.rules.on_editing_change = Some(Rc::new(handler));
        self
    }

    /// Saves the draft before it becomes the value. Save shows its loading state meanwhile, and an
    /// `Err` keeps the draft open and says why.
    pub fn on_confirm(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) -> Task<Result<(), SharedString>> + 'static,
    ) -> Self {
        self.rules.on_confirm = Some(Rc::new(handler));
        self
    }

    pub fn presentation(mut self, presentation: InlineEditPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    pub fn layout(mut self, layout: InlineEditLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// A decorative glyph before the saved value.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// What stands for a value that is empty. "Untitled" by default.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = Some(label.into());
        self
    }

    /// Prevents opening or saving the editor.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.rules.disabled = disabled;
        self
    }

    /// Holds the editor open or closed; [`InlineEdit::on_editing_change`] hears a person ask for
    /// the other. Unset, it opens and closes by itself.
    pub fn editing(mut self, editing: bool) -> Self {
        self.rules.editing = Some(editing);
        self
    }

    /// Whether it starts open.
    pub fn default_editing(mut self, editing: bool) -> Self {
        self.default_editing = editing;
        self
    }

    /// The application is saving its own draft: Save shows its loading state and nothing can be pressed.
    pub fn saving(mut self, saving: bool) -> Self {
        self.saving = saving;
        self
    }

    /// What is wrong with the application's own draft, announced as an alert under the editor.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Where the value came from, such as an API or a file, after the `Input` presentation's status.
    pub fn source_label(mut self, label: impl Into<SharedString>) -> Self {
        self.source_label = Some(label.into());
        self
    }

    /// The word for a saved value, in the `Input` and `Field` presentations. "Saved" by default.
    pub fn saved_label(mut self, label: impl Into<SharedString>) -> Self {
        self.saved_label = label.into();
        self
    }

    /// The word on the action that opens the editor. "Edit" by default.
    pub fn edit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.edit_label = label.into();
        self
    }

    /// The word on the action that saves the draft. "Save" by default.
    pub fn save_label(mut self, label: impl Into<SharedString>) -> Self {
        self.save_label = label.into();
        self
    }

    /// The word on the action that discards the draft. "Cancel" by default.
    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// The word on the action that empties the value. "Clear" by default.
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_label = label.into();
        self
    }

    /// An editor of the application's own, which keeps the draft.
    pub fn editor(mut self, editor: impl IntoElement) -> Self {
        self.editor = Some(editor.into_any_element());
        self
    }

    /// Runs in place of opening the field, for an application with its own editor.
    pub fn on_edit(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_edit = Some(Rc::new(handler));
        self
    }

    pub fn on_save(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_save = Some(Rc::new(handler));
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    pub fn on_clear(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }
}

/// The hover group of one InlineEdit: the Edit button and the pencil wake with the row.
const GROUP: &str = "reddb-inline-edit";

impl RenderOnce for InlineEdit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let palette = a.palette();
        let muted = palette.muted.gpui();
        // The field trigger's edge, empty or hovered, is the web's muted rule.
        let edge = palette.border_muted().gpui();
        let step = self.editor_size();
        // Without an editor of the application's own, the field and its draft are kept here.
        let own = self.editor.is_none() && self.on_edit.is_none() && self.on_save.is_none();
        let extent = a.control_height(Some(step));
        let slots = spec::resolve(spec::Props {
            size: field_step!(spec, self.size),
            presentation: self.presentation,
            layout: self.layout,
        });
        // The web's INLINE_EDIT_GLYPHS.
        let glyph = icon_box(a, match self.size {
            FieldSize::Xs => IconSize::Xs,
            FieldSize::Sm | FieldSize::Md => IconSize::Sm,
            FieldSize::Lg => IconSize::Md,
            FieldSize::Xl => IconSize::Lg,
        });
        let in_field = self.presentation == InlineEditPresentation::Field;
        let mut rules = self.rules;
        if in_field {
            rules.hint = self.empty_label.clone().unwrap_or_else(|| "Untitled".into());
        }
        if !own {
            rules.editing.get_or_insert(false);
        }
        let rules = Rc::new(rules);
        let draft = window.use_keyed_state((self.id.clone(), "draft"), cx, |window, cx| {
            Draft::new(rules.clone(), self.default_editing, window, cx)
        });
        draft.update(cx, |draft, cx| draft.follow(a, rules.clone(), own, window, cx));
        let kept = draft.read(cx);
        let (editing, saving) = (kept.active, self.saving || kept.saving());
        let error = kept.error.clone().or(self.error);
        let (trigger, scope, saved) = (kept.trigger.clone(), kept.scope.clone(), kept.saved);
        let vacant = rules.value.is_empty() && kept.text.is_empty();
        let several = own && rules.control == InlineEditControl::Textarea;
        // The field, level with its actions, in the glyph and the unit the value is read with.
        let field = if own {
            let off = rules.disabled || saving;
            let name: SharedString = match &error {
                Some(error) => format!("{}\n{error}", self.label).into(),
                None => self.label.clone(),
            };
            kept.editor.as_ref().map(|editor| match editor {
                Editor::Input(state) => Input::new(a, (self.id.clone(), "input"), state, name)
                    .size(step)
                    .invalid(error.is_some())
                    .disabled(off)
                    .when_some(self.icon, |input, icon| input.leading(icon.into()))
                    .when_some(self.suffix.clone(), |input, suffix| {
                        input.trailing(slots.suffix.apply_text(div(), a).flex_none().child(suffix))
                    })
                    .when(rules.input_type == InlineEditInputType::Number, Input::stepped)
                    .into_any_element(),
                Editor::Textarea(state) => Textarea::new(a, (self.id.clone(), "input"), state, name)
                    .size(self.size.controls())
                    .rows(self.rows)
                    .invalid(error.is_some())
                    .disabled(off)
                    .into_any_element(),
                Editor::Select(select, _) => {
                    let field = Field::new(a, (self.id.clone(), "input"), self.label.clone());
                    let field = select.selection().in_field(field.error(error.clone().unwrap_or_default()));
                    field
                        .size(step)
                        .inline(true)
                        .disabled(off)
                        .when_some(self.empty_label.clone(), |field, empty| field.placeholder(empty))
                        .when_some(self.search_placeholder, |field, hint| field.search_placeholder(hint))
                        .when_some(self.empty_text, |field, text| field.empty_text(text))
                        .into_any_element()
                }
            })
        } else {
            self.editor
        };
        let ask = |act: fn(&mut Draft, &mut Window, &mut Context<Draft>)| {
            let draft = draft.clone();
            Some(Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                draft.update(cx, |draft, cx| act(draft, window, cx));
            }) as EditHandler)
        };
        let (on_edit, on_save, on_cancel, on_clear) = if own {
            (ask(Draft::begin), ask(|draft, window, cx| draft.save(true, window, cx)), ask(Draft::cancel), ask(Draft::clear))
        } else {
            (self.on_edit, self.on_save, self.on_cancel, self.on_clear)
        };

        let since = saved.map(|saved| cx.background_executor().now().saturating_duration_since(saved.at));
        let arrival = since.and_then(|since| arrival_frame(a, 0, since));
        if arrival.is_some() {
            window.request_animation_frame();
        }
        let entry = arrival.filter(|_| saved.is_some_and(|saved| saved.changed));
        let failed = editing && error.is_some();
        let messages = message_frames(self.id.clone(), false, failed, a, window, cx);

        let row = || div().min_w_0().flex().flex_row().items_center().gap(s.gap_sm());
        let empty = blank(&rules.value);
        let shown = rules.reading(self.empty_label.unwrap_or_else(|| "Untitled".into()));
        // The action that opens the editor, awake while it has the focus and always for touch.
        let hidden = match self.edit_visibility {
            Some(visibility) => visibility == InlineEditVisibility::Hover,
            None => in_field && !empty,
        };
        let awake = trigger.is_focused(window) || window.last_input_was_touch();
        // The glyph, the value and its unit, coming in after a save as an arriving row does.
        let reading = |el: Div| {
            el.when_some(entry, |el, frame| el.relative().top(frame.offset).opacity(frame.opacity))
                .children(self.icon.map(|icon| div().flex_none().text_color(muted).child(icon.render(glyph))))
                .child(
                    div()
                        .min_w_0()
                        .when(empty, |el| el.type_role(a, TextRole::Caption).text_color(muted))
                        .child(shown.clone()),
                )
                .children(
                    self.suffix
                        .clone()
                        .filter(|_| !empty)
                        .map(|suffix| slots.suffix.apply_text(div(), a).flex_none().child(suffix)),
                )
        };
        let control = if editing {
            let action = |part: &'static str, word: &SharedString, icon: IconName, variant, off: bool, handler: Option<EditHandler>| {
                let handler = handler?;
                let id = (self.id.clone(), part);
                let name = format!("{word} {}", self.label);
                let busy = saving && part == "save";
                let press = move |event: &ClickEvent, window: &mut Window, cx: &mut App| handler(event, window, cx);
                Some(match self.action_style {
                    // A square as tall as the editor beside it, as the web's.
                    InlineEditActionStyle::Icons => IconButton::new(a, id, name, icon)
                        .variant(variant)
                        .size(step)
                        .w(extent)
                        .min_w(extent)
                        .h(extent)
                        .disabled(off)
                        .loading(busy)
                        .on_click(press)
                        .into_any_element(),
                    InlineEditActionStyle::Text => Button::new(a, id, word.clone())
                        .accessible_label(name)
                        .variant(variant)
                        .size(step)
                        .disabled(off)
                        .loading(busy)
                        .on_click(press)
                        .into_any_element(),
                })
            };
            let (primary, ghost) = (ButtonVariant::Primary, ButtonVariant::Ghost);
            let nothing = rules.disabled || saving || own && vacant;
            let save = action("save", &self.save_label, IconName::Check, primary, rules.disabled, on_save);
            let cancel = action("cancel", &self.cancel_label, IconName::X, ghost, saving, on_cancel);
            let clear = action("clear", &self.clear_label, IconName::Trash, ghost, nothing, on_clear.filter(|_| self.clearable));
            // Under several lines, words end with the one that saves.
            let actions = if several && self.action_style == InlineEditActionStyle::Text {
                [clear, cancel, save]
            } else {
                [save, cancel, clear]
            };
            let actions = actions.into_iter().flatten();
            let editor = if several {
                let field = field.map(|field| div().w_full().min_w_0().child(field));
                div().w_full().min_w_0().flex().flex_col().gap(s.gap_sm()).children(field).child(row().justify_end().children(actions))
            } else {
                row().w_full().children(field.map(|field| div().flex_1().min_w_0().child(field))).children(actions)
            };
            let editor = if own {
                let (enter, escape, elsewhere) = (draft.clone(), draft.clone(), draft.clone());
                editor
                    .track_focus(&scope)
                    // A field hands on the Enter that starts no line. In a list, Enter chooses.
                    .when(rules.control != InlineEditControl::Select, |editor| {
                        editor.on_action(move |_: &Enter, window, cx| enter.update(cx, |draft, cx| draft.save(true, window, cx)))
                    })
                    .when(!saving, |editor| {
                        editor.on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                                cx.stop_propagation();
                                escape.update(cx, |draft, cx| draft.cancel(window, cx));
                            }
                        })
                    })
                    .when(rules.save_on_blur, |editor| {
                        editor.on_mouse_down_out(move |_, window, cx| {
                            elsewhere.update(cx, |draft, cx| draft.press_elsewhere(window, cx));
                        })
                    })
            } else {
                editor
            };
            editor.into_any_element()
        } else if in_field {
            let accessible = format!("{}\n{shown}", self.label);
            let receipt = since.is_some().then(|| {
                let success = feedback::colors(a, Tone::Success);
                div()
                    .id((self.id.clone(), "saved"))
                    .test_support()
                    .role(Role::Status)
                    .aria_label(self.saved_label.clone())
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(a.caption_glyph().gap))
                    .px(s.inset_sm())
                    .py(px(2.))
                    .rounded(px(2.))
                    .bg(success.surface.gpui())
                    .type_role(a, TextRole::Caption)
                    .font_family(a.mono_family())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(success.foreground.gpui())
                    .when_some(arrival, |el, frame| el.relative().top(frame.offset).opacity(frame.opacity))
                    .child(IconName::check(px(a.caption_glyph().size)))
                    .child(self.saved_label.clone())
            });
            let value = reading(row().flex_1());
            match on_edit {
                Some(edit) => {
                    let (hover, focus) = (palette.hover.gpui(), a.workspace_colors().focus.gpui());
                    let rest = match (awake, empty, hidden) {
                        (true, ..) => 1.,
                        (_, true, _) => 0.5,
                        (.., true) => 0.,
                        _ => 0.45,
                    };
                    let pencil = (!rules.disabled).then(|| {
                        div()
                            .flex_none()
                            .text_color(muted)
                            .opacity(rest)
                            .group_hover(GROUP, |style| style.opacity(1.))
                            .child(IconName::Pencil.render(glyph))
                    });
                    let trigger = slots
                        .readout
                        .apply_styled(KitButton::new((self.id.clone(), "trigger")), a)
                        .accessibility_label(accessible)
                        .disabled(rules.disabled)
                        .track_focus(&trigger)
                        .mx(-s.inset_sm())
                        .px(s.inset_sm())
                        .border_1()
                        .border_color(if empty { edge } else { transparent_black() })
                        .when(empty, |el| el.border_dashed())
                        .when(rules.disabled, |el| el.opacity(0.5))
                        .when(!rules.disabled, |el| {
                            el.cursor_pointer()
                                .hover(move |style| style.bg(hover).border_color(edge))
                                .focus_visible(move |style| style.border_color(focus))
                                .on_click(move |event, window, cx| edit(event, window, cx))
                        })
                        .child(value)
                        .child(row().flex_none().children(receipt).children(pencil));
                    div().min_w_0().flex().flex_col().child(trigger).into_any_element()
                }
                None => slots
                    .readout
                    .apply(div(), a)
                    .border_1()
                    .border_color(transparent_black())
                    .child(value)
                    .children(receipt)
                    .into_any_element(),
            }
        } else {
            let wide = self.presentation == InlineEditPresentation::Input;
            let value = slots.value.apply(div(), a).flex_row().items_center().gap(s.gap_sm());
            // As wide and as tall as its editor, in the text it will be written in.
            let value = if wide { field_type(value, a, step.into()).flex_1().min_h(extent) } else { value };
            let value = reading(value);
            let value = match on_edit.clone().filter(|_| self.activate_on_click && !rules.disabled) {
                Some(edit) => {
                    value.id((self.id.clone(), "value")).on_click(move |event, window, cx| edit(event, window, cx)).into_any_element()
                }
                None => value.into_any_element(),
            };
            let open = Button::new(a, (self.id.clone(), "edit"), self.edit_label.clone())
                .accessible_label(format!("{} {}", self.edit_label, self.label))
                .variant(ButtonVariant::Ghost)
                .size(step)
                .disabled(rules.disabled || on_edit.is_none())
                .managed_focus(&trigger.clone().tab_index(0).tab_stop(!rules.disabled && on_edit.is_some()))
                .when_some(on_edit, |button, edit| button.on_click(move |event, window, cx| edit(event, window, cx)));
            let open = div()
                .flex_none()
                .when(hidden && !awake, |el| el.opacity(0.).group_hover(GROUP, |style| style.opacity(1.)))
                .child(open);
            let line = row().w_full().child(value).child(open);
            let status = wide.then(|| {
                let source = self.source_label.as_ref().map(|source| format!(" · {source}")).unwrap_or_default();
                let status = SharedString::from(format!("{}{source}", self.saved_label));
                slots
                    .status
                    .apply_text(div(), a)
                    .id((self.id.clone(), "status"))
                    .test_support()
                    .role(Role::Status)
                    .aria_label(status.clone())
                    .child(status)
            });
            div().w_full().min_w_0().flex().flex_col().gap(s.gap_sm()).child(line).children(status).into_any_element()
        };
        let error = error.filter(|_| failed).map(|error| {
            let message = slots
                .error
                .apply_text(div(), a)
                .id((self.id.clone(), "error"))
                .test_support()
                .role(Role::Alert)
                .aria_label(error.clone())
                .child(error)
                .into_any_element();
            arriving(message, messages.error)
        });
        let control = div().min_w_0().flex().flex_col().gap(s.gap_sm()).child(control).children(error);

        let beside = self.layout == InlineEditLayout::Row;
        let meta = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .child(slots.label.apply_text(div(), a).child(self.label.clone()))
            .children(self.description.map(|description| slots.description.apply_text(div(), a).child(description)));
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .group(GROUP)
            .w_full()
            .map(|root| {
                if !beside {
                    return root.child(meta).child(control);
                }
                // The web's 16rem name column, which goes over the value where the row is narrow.
                root.child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_start()
                        .gap_x(s.gap_lg())
                        .gap_y(s.gap_sm())
                        .child(meta.flex_none().w(NAME_COLUMN).max_w_full().pt(s.gap_sm()))
                        .child(control.flex_grow(1.).flex_basis(NAME_COLUMN)),
                )
            })
    }
}

/// The web's `minmax(11rem, 16rem)` name column at its full width.
const NAME_COLUMN: gpui_kit::Pixels = px(256.);
