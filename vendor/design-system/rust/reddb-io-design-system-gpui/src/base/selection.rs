use super::{CollectionQuery, Field, input_group::Join};
use crate::{Appearance, ControlSize, Density, IconName, TextRole, TypeRole as _, specs::select as select_spec};
use gpui::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, FocusHandle, Focusable as _,
    FontWeight, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, Subscription, Task, TestSupportExt as _,
    Window,
    base::{ElementExt as _, LogicalStyledExt as _},
    component::{
        IndexPath, Sizable as _, Size,
        searchable_list::{SearchableListDelegate, SearchableListItem},
        select::{Select as NativeSelect, SelectEvent, SelectState as NativeSelection},
        tooltip::Tooltip,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use gpui_kit as gpui;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// An empty glyph for the kit's caret slot: the trigger draws its own.
const NO_CARET: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"/>"#;

/// The gap the kit's trigger row puts between its value and its icon (`gap_1`).
const KIT_TRIGGER_GAP: f32 = 4.;

/// The room the kit's icon slot keeps for the caret drawn over it, as its
/// minimum width and its start margin. The kit forces a custom icon to 12px,
/// so a trigger that sizes to its value (an InputGroup addon) would otherwise
/// end 8px short and the caret would sit on the value. The web lays the
/// trigger out as value, the label's glyph gap, and the caret at the label's
/// glyph size; the slot and the kit's own gap add up to the same.
fn caret_slot(appearance: &Appearance) -> (f32, f32) {
    let glyph = appearance.label_glyph();
    (glyph.size, (glyph.gap - KIT_TRIGGER_GAP).max(0.))
}

/// A choice with a stable value and a visible label.
#[derive(Clone)]
pub struct SelectOption {
    value: SharedString,
    label: SharedString,
    keywords: Vec<SharedString>,
    disabled: bool,
}

impl SelectOption {
    /// Creates one enabled choice. Values must be unique within a control.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            keywords: Vec::new(),
            disabled: false,
        }
    }

    /// Adds searchable aliases, descriptions or codes to this choice.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Shows the choice without allowing it to be selected.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl SearchableListItem for SelectOption {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }

    fn disabled(&self) -> bool {
        self.disabled
    }
}

mod multiple;
pub use multiple::SearchSelect;

type Search = Rc<dyn Fn(&str, &mut Window, &mut App) -> Task<()>>;

struct Options {
    remote: Option<Search>,
    multiple: bool,
    items: Vec<SelectOption>,
    visible: Vec<usize>,
    appearance: Rc<RefCell<Appearance>>,
}

impl Options {
    fn longest_label(&self) -> usize {
        self.items
            .iter()
            .map(|item| item.label.chars().count())
            .max()
            .unwrap_or(0)
    }

    fn new(
        items: impl IntoIterator<Item = SelectOption>,
        appearance: Rc<RefCell<Appearance>>,
    ) -> Self {
        let items: Vec<_> = items.into_iter().collect();
        Self {
            remote: None,
            multiple: false,
            visible: (0..items.len()).collect(),
            items,
            appearance,
        }
    }
}

impl SearchableListDelegate for Options {
    type Item = SelectOption;

    fn items_count(&self, _: usize) -> usize {
        self.visible.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        // Section one is addressable only for restoring values hidden by a search.
        if self.multiple && ix.section == 1 {
            return self.items.get(ix.row);
        }
        self.visible.get(ix.row).map(|index| &self.items[*index])
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.visible
            .iter()
            .position(|index| !self.items[*index].disabled && self.items[*index].value() == value)
            .map(IndexPath::new)
            .or_else(|| {
                if !self.multiple {
                    return None;
                }
                self.items
                    .iter()
                    .position(|item| !item.disabled && item.value() == value)
                    .map(|row| IndexPath::new(row).section(1))
            })
    }

    fn perform_search(&mut self, query: &str, window: &mut Window, cx: &mut App) -> Task<()> {
        if let Some(search) = &self.remote {
            self.visible.clear();
            return search(query, window, cx);
        }
        let query = CollectionQuery::new(query);
        let mut matches: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let fields = std::iter::once(item.label.as_ref())
                    .chain(item.keywords.iter().map(|k| k.as_ref()));
                query.score(fields).map(|score| (score, index))
            })
            .collect();
        matches.sort_unstable();
        self.visible = matches.into_iter().map(|(_, index)| index).collect();
        Task::ready(())
    }

    fn render_item(
        &self,
        _: IndexPath,
        item: &Self::Item,
        checked: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        let appearance = self.appearance.borrow();
        let spacing = appearance.spatial();
        let choice = appearance
            .system
            .tokens
            .choice_spacing(appearance.density());
        Some(
            div()
                .flex()
                .w_full()
                .min_w_0()
                .min_h(spacing.control_height_md())
                .items_center()
                .justify_between()
                .gap(spacing.gap_md())
                .font_family(appearance.sans_family())
                .type_role(&appearance, TextRole::Body)
                .child(
                    div()
                        .truncate()
                        .id(item.value.clone())
                        .role(Role::Label)
                        .aria_value(item.label.clone())
                        .tooltip({
                            let label = item.label.clone();
                            move |window, cx| Tooltip::new(label.clone()).build(window, cx)
                        })
                        .when(checked, |label| label.font_weight(FontWeight::MEDIUM))
                        .child(item.label.clone())
                        .test_support(),
                )
                .when(checked, |row| {
                    row.child(IconName::check(px(choice.glyph)).flex_shrink_0())
                })
                .into_any_element(),
        )
    }
}

/// Persistent selection state for a Select or Combobox.
#[derive(Clone)]
pub struct Selection {
    trigger: FocusHandle,
    longest_label: Rc<Cell<usize>>,
    native: Entity<NativeSelection<Options>>,
    appearance: Rc<RefCell<Appearance>>,
}

impl Selection {
    fn new(
        appearance: &Appearance,
        options: impl IntoIterator<Item = SelectOption>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let appearance = Rc::new(RefCell::new(appearance.clone()));
        let delegate = Options::new(options, Rc::clone(&appearance));
        let longest_label = Rc::new(Cell::new(delegate.longest_label()));
        let native = cx.new(|cx| NativeSelection::new(delegate, None, window, cx).searchable(true));
        Self {
            trigger: native.focus_handle(cx),
            native,
            appearance,
            longest_label,
        }
    }

    /// Returns the committed value. An empty selection returns None.
    pub fn value<'a>(&self, cx: &'a App) -> Option<&'a SharedString> {
        self.native.read(cx).selected_value()
    }

    /// Selects a value programmatically. An unknown or disabled value clears the selection.
    pub fn set_value(&self, value: Option<&str>, window: &mut Window, cx: &mut App) {
        self.native.update(cx, |state, cx| {
            if let Some(value) = value {
                state.set_selected_value(&SharedString::from(value.to_owned()), window, cx);
            } else {
                state.set_selected_index(None, window, cx);
            }
            cx.notify();
        });
    }

    /// Replaces the options and preserves a selected value that is still enabled.
    pub fn set_options(
        &self,
        options: impl IntoIterator<Item = SelectOption>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let delegate = Options::new(options, Rc::clone(&self.appearance));
        self.longest_label.set(delegate.longest_label());
        self.native
            .update(cx, |state, cx| state.set_items(delegate, window, cx));
    }

    /// Subscribes to user-confirmed values. Keep the returned subscription in the view.
    pub fn on_change<T: 'static>(
        &self,
        window: &Window,
        cx: &mut Context<T>,
        mut handler: impl FnMut(&mut T, Option<&SharedString>, &mut Window, &mut Context<T>) + 'static,
    ) -> Subscription {
        cx.subscribe_in(&self.native, window, move |view, _, event, window, cx| {
            let SelectEvent::Confirm(value) = event;
            handler(view, value.as_ref(), window, cx);
        })
    }

    fn field(
        &self,
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> SelectionField {
        self.in_field(Field::new(appearance, id, label))
    }

    /// Renders this selection with the field's label, requirement and validation feedback.
    pub fn in_field(&self, field: Field) -> SelectionField {
        SelectionField {
            selection: self.clone(),
            field,
            placeholder: None,
            clearable: false,
            disabled: false,
            size: None,
            emphasis: SelectEmphasis::Default,
            inline: false,
            bare: false,
            join: Join::default(),
        }
    }
}

/// A single-choice control with a keyboard-navigable menu.
pub struct Select(Selection);

impl Select {
    /// Creates persistent state for one Select.
    pub fn new(
        appearance: &Appearance,
        options: impl IntoIterator<Item = SelectOption>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self(Selection::new(appearance, options, window, cx))
    }

    /// Exposes the value, option updates and selection events.
    pub fn selection(&self) -> &Selection {
        &self.0
    }

    /// Renders a Select with a visible accessible label and the local appearance.
    pub fn render(
        &self,
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> SelectionField {
        self.0.field(appearance, id, label)
    }
}

/// A single-choice control with a typeahead search field in its popup.
pub struct Combobox(Selection);

impl Combobox {
    /// Creates persistent state for one searchable Combobox.
    pub fn new(
        appearance: &Appearance,
        options: impl IntoIterator<Item = SelectOption>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self(Selection::new(appearance, options, window, cx))
    }

    /// Exposes the value, option updates and selection events.
    pub fn selection(&self) -> &Selection {
        &self.0
    }

    /// Renders a Combobox with a visible accessible label and the local appearance.
    pub fn render(
        &self,
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> SelectionField {
        self.0.field(appearance, id, label)
    }
}

/// A Select's size, relative to Density: `Xs` for a dense inline choice (an
/// HTTP method in an address bar), then `Sm`, `Md` and `Lg`, level with a
/// Button of the same size. The shared Spec owns each size's height and inset.
pub type SelectSize = select_spec::Size;

/// How a Select sets its chosen value: `Default`, or `Strong` (bold) for a
/// value that is the row's subject, such as an HTTP method or a status. The
/// shared Spec owns the weight.
pub type SelectEmphasis = select_spec::Emphasis;

impl From<ControlSize> for SelectSize {
    fn from(size: ControlSize) -> Self {
        match size {
            ControlSize::ThreeXs => Self::ThreeXs,
            ControlSize::TwoXs => Self::TwoXs,
            ControlSize::Xs => Self::Xs,
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl => Self::Xl,
            ControlSize::TwoXl => Self::TwoXl,
        }
    }
}

/// A styled Select or Combobox view. Build it from the persistent control in each render.
#[derive(IntoElement)]
pub struct SelectionField {
    selection: Selection,
    field: Field,
    placeholder: Option<SharedString>,
    clearable: bool,
    disabled: bool,
    size: Option<SelectSize>,
    emphasis: SelectEmphasis,
    inline: bool,
    bare: bool,
    join: Join,
}

impl SelectionField {
    /// Supplies the text shown before a choice is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Shows a clear button and accepts Delete on the focused trigger. Both report `None` through `on_change`.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Prevents opening or changing the field.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the size: `Xs`, `Sm`, `Md` or `Lg`. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<SelectSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets the chosen value in bold (`Strong`) for a value that is the row's
    /// subject, such as an HTTP method or a status; `Default` keeps the body weight.
    pub fn emphasis(mut self, emphasis: SelectEmphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    /// Draws the control alone, without the visible label, help or error rows.
    /// The label stays its accessible name, for a choice whose purpose the row
    /// around it already shows, such as the method in an address bar.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Drops the edge and the fill, for a Select inside a frame that draws them, such as an InputGroup.
    pub fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// Takes `size` unless the caller named one.
    pub(crate) fn default_size(mut self, size: SelectSize) -> Self {
        self.size.get_or_insert(size);
        self
    }

    /// Squares the corners that meet a neighbour in an InputGroup.
    pub(crate) fn join(mut self, join: Join) -> Self {
        self.join = join;
        self
    }
}

impl RenderOnce for SelectionField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        *self.selection.appearance.borrow_mut() = self.field.appearance.clone();
        let appearance = &self.field.appearance;
        let spacing = appearance.spatial();
        let palette = appearance.palette();
        let size = self.size.unwrap_or_else(|| appearance.control_size().into());
        // The Spec owns the row, the edge, the radius and the size's height
        // floor and inline inset, the same as the web recipe.
        let slots = select_spec::resolve(select_spec::Props { size, emphasis: self.emphasis });
        let height = match size {
            SelectSize::ThreeXs => spacing.control_height_3xs(),
            SelectSize::TwoXs => spacing.control_height_2xs(),
            SelectSize::Xs => spacing.control_height_xs(),
            SelectSize::Sm => spacing.control_height_sm(),
            SelectSize::Md => spacing.control_height_md(),
            SelectSize::Lg => spacing.control_height_lg(),
            SelectSize::Xl => spacing.control_height_xl(),
            SelectSize::TwoXl => spacing.control_height_2xl(),
        };
        let anchor_width =
            window.use_keyed_state((self.field.id.clone(), "anchor-width"), cx, |_, _| px(0.));
        let body = appearance.text_size(TextRole::Body);
        // Allow long paths to use the space beside a narrow toolbar trigger.
        let preferred =
            body * (self.selection.longest_label.get() as f32 * 0.6 + 4.).clamp(24., 64.);
        let available = (window.viewport_size().width - 2. * spacing.gap_md()).max(px(1.));
        let menu_width = preferred.max(*anchor_width.read(cx)).min(available);
        let popup_size = match appearance.density() {
            Density::Tiny => Size::Small,
            Density::Compact => Size::Medium,
            Density::Comfortable => Size::Medium,
            Density::Spacious => Size::Large,
        };
        let control = NativeSelect::new(&self.selection.native)
            .id(self.field.id.clone())
            // The kit sizes its own chevron by the popup step (14px at Tiny) and
            // in its own glyph; the Design System's caret is drawn over it below.
            .icon({
                let (width, margin) = caret_slot(appearance);
                gpui::component::Icon::default()
                    .data(NO_CARET)
                    .min_w(px(width))
                    .ms(px(margin), cx)
            })
            .accessibility_label(self.field.control_label())
            .when_some(self.placeholder, |control, value| {
                control.placeholder(value)
            })
            .cleanable(self.clearable)
            .disabled(self.disabled)
            .with_size(popup_size)
            .menu_width(menu_width)
            .menu_max_h(spacing.control_height_md() * 8.);
        let bare = self.bare && !self.field.is_invalid();
        // The chosen value is set as a label, as the web trigger's `text-label`;
        // the Spec applies after it, so its emphasis owns the weight.
        let control = control
            .font_family(appearance.sans_family())
            .type_role(appearance, TextRole::Label);
        let control = slots
            .root
            .apply_styled(control, appearance)
            .h(height)
            .py_0()
            .pt(appearance.centred_line_inset(height, TextRole::Label))
            .border_color(if bare { gpui::transparent_black() } else { self.field.border_color().gpui() })
            .bg(if self.bare { gpui::transparent_black() } else { palette.canvas.gpui() })
            .text_color(palette.ink.gpui());
        let control = self.join.apply(control);
        let selection = self.selection.clone();
        let has_value = selection.value(cx).is_some();
        let can_clear = self.clearable && !self.disabled && has_value;
        // The web trigger's caret: the Design System's chevron at the label's
        // glyph size in muted ink, at every size. It sits on the same Spec row
        // as the trigger, so the trigger's edge and inline inset place it; the
        // kit's clear button replaces it, as it replaced the kit's own chevron.
        let caret = (!(self.clearable && has_value)).then(|| {
            let row = div().absolute().top_0().left_0().size_full();
            self.join
                .apply(slots.root.apply_styled(row, appearance))
                .border_color(gpui::transparent_black())
                .flex()
                .items_center()
                .justify_end()
                .when(self.disabled, |row| row.opacity(0.5))
                .child(
                    IconName::ChevronDown
                        .render(px(appearance.label_glyph().size))
                        .text_color(palette.muted.gpui()),
                )
        });
        let focus = (!self.disabled).then(|| self.selection.native.focus_handle(cx));
        let inline = self.inline;
        let frame = div()
                .id("select-trigger")
                .test_support()
                .relative()
                .h(height)
                .when(can_clear, |el| {
                    el.on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "delete" && selection.trigger.is_focused(window) {
                            selection.native.update(cx, |state, cx| {
                                state.set_selected_index(None, window, cx);
                                cx.emit(SelectEvent::Confirm(None));
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    })
                })
                .on_prepaint(move |bounds, _, cx| {
                    if *anchor_width.read(cx) != bounds.size.width {
                        anchor_width.update(cx, |width, cx| {
                            *width = bounds.size.width;
                            cx.notify();
                        });
                    }
                })
                .child(control)
                .children(caret);
        if inline {
            frame.into_any_element()
        } else {
            self.field.control(focus, frame)
        }
    }
}

#[cfg(test)]
mod caret_slot_tests {
    use super::{KIT_TRIGGER_GAP, Select, SelectOption, caret_slot};
    use crate::{
        Appearance, Density, Scheme, TextRole, TypeRole as _,
        base::{Input, InputGroup},
    };
    use gpui_kit::{
        AppContext as _, Bounds, Context, Entity, FontWeight, HeadlessAppContext,
        InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
        TestSupportExt as _, Window, WindowBounds, WindowOptions, component::input::InputState,
        div, open_window, platform, point, px, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    /// The value, the gap and the caret take the web trigger's room at every
    /// stop: the label's glyph gap, then the caret at the label's glyph size.
    #[test]
    fn reserves_the_web_gap_and_caret() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Dark);
            for density in Density::ALL {
                let a = appearance.region(Some(density));
                let glyph = a.label_glyph();
                let (width, margin) = caret_slot(&a);
                assert_eq!(width, glyph.size, "{density:?}");
                assert_eq!(KIT_TRIGGER_GAP + margin, glyph.gap, "{density:?}");
            }
        });
    }

    struct Request {
        appearance: Appearance,
        method: Select,
        url: Entity<InputState>,
    }

    impl Render for Request {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            a.canvas()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    div().id("group").test_support().w(px(480.)).child(
                        InputGroup::new(a, "request", "Request")
                            .addon(self.method.render(a, "method", "Method"))
                            .field(Input::new(a, "url", &self.url, "URL")),
                    ),
                )
                // The value alone, in the trigger's role and weight.
                .child(
                    div().flex().child(
                        div()
                            .id("value")
                            .test_support()
                            .font_family(a.sans_family())
                            .type_role(a, TextRole::Label)
                            .font_weight(FontWeight::MEDIUM)
                            .child("GET"),
                    ),
                )
        }
    }

    /// A trigger that sizes to its value (an InputGroup addon, as Red Request's
    /// method) is as wide as the web's: its edges and inline insets, the value,
    /// the label's glyph gap and the caret. Before the slot it was 8px short and
    /// the caret sat on the value.
    #[test]
    fn an_addon_trigger_keeps_the_web_room_between_value_and_caret() {
        for density in [Density::Tiny, Density::Comfortable] {
            let text = platform::current_platform(true).text_system();
            let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
            let (handle, a) = app.update(|cx| {
                let appearance = Appearance::initialize(cx, Scheme::Dark).region(Some(density));
                let a = appearance.clone();
                let handle = open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: point(px(0.), px(0.)),
                            size: size(px(600.), px(200.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| {
                            let methods = [
                                SelectOption::new("GET", "GET"),
                                SelectOption::new("POST", "POST"),
                            ];
                            let method = Select::new(&appearance, methods, window, cx);
                            method.selection().set_value(Some("GET"), window, cx);
                            let url = cx.new(|cx| InputState::new(window, cx));
                            Request {
                                appearance,
                                method,
                                url,
                            }
                        })
                    },
                )
                .unwrap()
                .0;
                (handle, a)
            });
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                let value = window.find("value").bounds();
                let trigger = window.within("group").find("select-trigger").bounds();
                // The web trigger beside its value (InputGroup example, measured):
                // a 1px edge and the Select's inline inset (12px Tiny, 16px
                // Comfortable) on each side, the label's glyph gap and the caret.
                let inset = if density == Density::Tiny { 12. } else { 16. };
                let glyph = a.label_glyph();
                let expected =
                    f32::from(value.size.width) + 2. * (1. + inset) + glyph.gap + glyph.size;
                let actual = f32::from(trigger.size.width);
                assert!(
                    (actual - expected).abs() < 1.,
                    "{density:?}: trigger {actual} vs web {expected} ({value:?})"
                );
            })
            .unwrap();
        }
    }
}
