use super::{CollectionQuery, Field, InputSize, input_group::Join, inputs::{field_line, field_step}};
use crate::{Appearance, ControlSize, Density, IconName, SeriesRole, TextRole, TypeRole as _, specs::{SpecSlot, search_select as list_spec, select as select_spec}};
use gpui::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, FocusHandle, Focusable as _,
    FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce, Role,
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
    sync::{Arc, Mutex},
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

/// The chosen value's ink, set by the trigger. Options cross threads in a remote search.
type TriggerInk = Arc<Mutex<Option<Hsla>>>;

/// A choice with a stable value and a visible label.
#[derive(Clone)]
pub struct SelectOption {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    keywords: Vec<SharedString>,
    disabled: bool,
    series: Option<SeriesRole>,
    /// The chosen value's ink in a disabled trigger, where the kit would mute it.
    ink: TriggerInk,
}

impl SelectOption {
    /// Creates one enabled choice. Values must be unique within a control.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            keywords: Vec::new(),
            disabled: false,
            series: None,
            ink: TriggerInk::default(),
        }
    }

    /// Sets the choice in a data series' copy ink, in the list and in the
    /// trigger once chosen, for a value that names a kind, such as an HTTP
    /// method. The label still carries the meaning.
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = Some(series);
        self
    }

    /// A caption under the label in the list, as the web option's `description`:
    /// a country's name under its calling code. Search matches it; the trigger
    /// shows the label alone.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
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

    /// What the option shows: its value, name and description, and whether it is unavailable.
    pub(super) fn offer(&self) -> (SharedString, SharedString, Option<SharedString>, bool) {
        (self.value.clone(), self.label.clone(), self.description.clone(), self.disabled)
    }
}

impl SearchableListItem for SelectOption {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn display_title(&self) -> Option<AnyElement> {
        self.ink.lock().unwrap().map(|ink| div().text_color(ink).child(self.label.clone()).into_any_element())
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }

    fn disabled(&self) -> bool {
        self.disabled
    }
}

/// The Spec's series axis for an option's series.
fn spec_series(series: Option<SeriesRole>) -> select_spec::Series {
    match series {
        None => select_spec::Series::None,
        Some(SeriesRole::One) => select_spec::Series::Series1,
        Some(SeriesRole::Two) => select_spec::Series::Series2,
        Some(SeriesRole::Three) => select_spec::Series::Series3,
        Some(SeriesRole::Four) => select_spec::Series::Series4,
        Some(SeriesRole::Five) => select_spec::Series::Series5,
        Some(SeriesRole::Six) => select_spec::Series::Series6,
        Some(SeriesRole::Highlight) => select_spec::Series::SeriesHighlight,
    }
}

/// The ink the Spec gives an option's series; `None` keeps the row's own.
fn series_ink(appearance: &Appearance, series: Option<SeriesRole>) -> Option<Hsla> {
    let series = spec_series(series);
    select_spec::resolve(select_spec::Props { series, ..Default::default() })
        .root
        .text
        .map(|text| text.color(appearance))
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

    fn series(&self) -> Vec<(SharedString, SeriesRole)> {
        self.items
            .iter()
            .filter_map(|item| Some((item.value.clone(), item.series?)))
            .collect()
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

    /// Lets the trigger set the chosen value's ink.
    fn inked(mut self, ink: &TriggerInk) -> Self {
        self.items.iter_mut().for_each(|item| item.ink = ink.clone());
        self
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
                    .chain(item.description.as_deref())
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
        window: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        let appearance = self.appearance.borrow();
        let (kit_x, kit_y) = kit_row_inset(popup_size(&appearance), window.rem_size());
        let slots = list_slots(&appearance);
        // The kit inks a highlighted and a disabled row, so the Spec's ink stays off.
        let row = SpecSlot { text: None, ..slots.item };
        let floor = row.resolve_min_height(&appearance).unwrap_or_default();
        // One line is centred in the row's height; two stand off its edges.
        let block = if item.description.is_some() { appearance.spatial().gap_sm() } else { px(2.) };
        Some(
            row.apply(div(), &appearance)
                .w_full()
                .min_w_0()
                // The web's row is as tall as the field it opens from, in a popup
                // inset inside a 1px edge. GPUI Kit pads the popup 4px and each row
                // by its size's own inset, so the rest is added here: the label
                // starts and the row stands where the web's do.
                .min_h(floor - kit_y * 2.)
                .px((px(1.) + slots.content.resolve_inset(&appearance) + row.resolve_padding_x(&appearance)
                    - KIT_POPUP_INSET
                    - kit_x)
                    .max(px(0.)))
                .py((block - kit_y).max(px(0.)))
                .when_some(field_step(&appearance, appearance.control_size().into()), |row, text| {
                    row.text_size(text).line_height(Appearance::whole_line(text, 1.25))
                })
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
                        .when(item.description.is_some(), |label| label.flex().flex_col())
                        .when(checked, |label| label.font_weight(FontWeight::MEDIUM))
                        .when_some(series_ink(&appearance, item.series.filter(|_| !item.disabled)), |label, ink| {
                            label.text_color(ink)
                        })
                        .child(item.label.clone())
                        // The web's `description` slot: a caption block in muted ink.
                        .when_some(item.description.clone(), |label, description| {
                            label.child(
                                slots.description.apply_text(div(), &appearance).truncate().child(description),
                            )
                        })
                        .test_support(),
                )
                .when(checked, |row| {
                    // The mark is the glyph of the row's own text.
                    let glyph = match row_role(&slots, &appearance) {
                        TextRole::Caption => appearance.caption_glyph(),
                        _ => appearance.label_glyph(),
                    };
                    row.child(IconName::check(px(glyph.size)).flex_shrink_0())
                })
                .into_any_element(),
        )
    }
}

/// GPUI Kit's inset between a popup's edge and its rows.
const KIT_POPUP_INSET: Pixels = px(4.);

/// GPUI Kit's own inset on a popup row at each size: `list_px` counts pixels, and `list_py`
/// follows the window's root text size.
fn kit_row_inset(size: Size, rem: Pixels) -> (Pixels, Pixels) {
    match size {
        Size::Small => (px(5.), rem * 0.125),
        Size::Large => (px(9.), rem * 0.5),
        _ => (px(7.), rem * 0.25),
    }
}

/// The open list's Spec at the size of the field it opens from, which `appearance` carries.
fn list_slots(appearance: &Appearance) -> list_spec::Slots {
    let size = match appearance.control_size() {
        ControlSize::ThreeXs => list_spec::Size::ThreeXs,
        ControlSize::TwoXs => list_spec::Size::TwoXs,
        ControlSize::Xs => list_spec::Size::Xs,
        ControlSize::Sm => list_spec::Size::Sm,
        ControlSize::Md => list_spec::Size::Md,
        ControlSize::Lg => list_spec::Size::Lg,
        ControlSize::Xl => list_spec::Size::Xl,
        ControlSize::TwoXl => list_spec::Size::TwoXl,
    };
    list_spec::resolve(list_spec::Props { size })
}

/// The text role the list's rows take.
fn row_role(slots: &list_spec::Slots, appearance: &Appearance) -> TextRole {
    slots.item.resolve_role(appearance).unwrap_or(TextRole::Label)
}

/// Whether the list opens from a field below `md`, whose rows are too short for the kit's own inset.
fn small_list(appearance: &Appearance) -> bool {
    matches!(
        appearance.control_size(),
        ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm
    )
}

/// How far an open list grows before it scrolls: eight rows of its field, and never under eight of an `md` one.
pub(super) fn popup_max_height(appearance: &Appearance) -> Pixels {
    let md = appearance.spatial().control_height_md();
    list_slots(appearance).item.resolve_min_height(appearance).unwrap_or(md).max(md) * 8.
}

/// The kit size a popup's rows take at the field's size and Density.
pub(super) fn popup_size(appearance: &Appearance) -> Size {
    if small_list(appearance) {
        return Size::Small;
    }
    match appearance.density() {
        Density::Tiny => Size::Small,
        Density::Spacious => Size::Large,
        Density::Compact | Density::Comfortable => Size::Medium,
    }
}

/// The popup's search field reads as the web's.
pub(super) const SEARCH_PLACEHOLDER: &str = "Search options";

/// The web's words for a search that finds nothing.
pub(super) const EMPTY_TEXT: &str = "No matching options";

/// A caption in place of the rows, as the web's.
pub(super) fn empty_list(appearance: &Appearance, text: SharedString) -> gpui::Div {
    list_slots(appearance).empty.apply_text(div(), appearance).py(appearance.spatial().inset_sm()).child(text)
}

/// The popup's width, as the web's: at least 320px (256px below `md`) or its anchor, whichever
/// is wider, and never wider than the window less `inset-md` on each side.
pub(super) fn popup_width(appearance: &Appearance, anchor: Pixels, window: &Window) -> Pixels {
    let available = (window.viewport_size().width - appearance.spatial().inset_md() * 2.).max(px(1.));
    // The web's 16rem and 20rem on its 16px root. The window's own rem is the body text, 14px.
    let least = if small_list(appearance) { px(256.) } else { px(320.) };
    least.max(anchor).min(available)
}

/// Persistent selection state for a Select or Combobox.
#[derive(Clone)]
pub struct Selection {
    trigger: FocusHandle,
    longest_label: Rc<Cell<usize>>,
    /// Each option's series, for the trigger's ink once that option is chosen.
    series: Rc<RefCell<Vec<(SharedString, SeriesRole)>>>,
    ink: TriggerInk,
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
        let ink = TriggerInk::default();
        let delegate = Options::new(options, Rc::clone(&appearance)).inked(&ink);
        let longest_label = Rc::new(Cell::new(delegate.longest_label()));
        let series = Rc::new(RefCell::new(delegate.series()));
        let native = cx.new(|cx| NativeSelection::new(delegate, None, window, cx).searchable(true));
        Self {
            trigger: native.focus_handle(cx),
            native,
            appearance,
            longest_label,
            series,
            ink,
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
        let delegate = Options::new(options, Rc::clone(&self.appearance)).inked(&self.ink);
        self.longest_label.set(delegate.longest_label());
        *self.series.borrow_mut() = delegate.series();
        self.native
            .update(cx, |state, cx| state.set_items(delegate, window, cx));
    }

    /// Takes the focus to the trigger.
    pub(super) fn focus(&self, window: &mut Window, cx: &mut App) {
        self.trigger.focus(window, cx);
    }

    /// Whether the trigger has the focus: an open list takes it.
    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.trigger.is_focused(window)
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
            search_placeholder: SEARCH_PLACEHOLDER.into(),
            empty_text: EMPTY_TEXT.into(),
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

/// The group step of a Select that names its own size.
impl From<SelectSize> for ControlSize {
    fn from(size: SelectSize) -> Self {
        match size {
            SelectSize::ThreeXs => Self::ThreeXs,
            SelectSize::TwoXs => Self::TwoXs,
            SelectSize::Xs => Self::Xs,
            SelectSize::Sm => Self::Sm,
            SelectSize::Md => Self::Md,
            SelectSize::Lg => Self::Lg,
            SelectSize::Xl => Self::Xl,
            SelectSize::TwoXl => Self::TwoXl,
        }
    }
}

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
    search_placeholder: SharedString,
    empty_text: SharedString,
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

    /// The hint in the open list's search field. "Search options" by default.
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// What the open list says when no option matches the search. "No matching options" by default.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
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
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(size) = self.size {
            self.field = self.field.around(size.into());
        }
        let size = self.size.unwrap_or_else(|| self.field.appearance.control_size().into());
        // The open list takes the field's size, as the web's does.
        let list = self.field.appearance.with_control_size(size.into());
        *self.selection.appearance.borrow_mut() = list.clone();
        let appearance = &self.field.appearance;
        let spacing = appearance.spatial();
        let palette = appearance.palette();
        // The Spec owns the row, the edge, the radius and the size's height
        // floor and inline inset, the same as the web recipe.
        // The chosen option's series sets the value in that series' copy ink.
        let series = self.selection.value(cx).and_then(|value| {
            let series = self.selection.series.borrow();
            series.iter().find(|(v, _)| v == value).map(|(_, role)| *role)
        });
        let slots = select_spec::resolve(select_spec::Props {
            size,
            emphasis: self.emphasis,
            series: spec_series(series),
        });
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
        let letters = field_step(&list, ControlSize::from(size).into())
            .unwrap_or_else(|| list.text_size(row_role(&list_slots(&list), &list)));
        // Allow long paths to use the space beside a narrow toolbar trigger.
        let long_label = letters * (self.selection.longest_label.get() as f32 * 0.6 + 4.).min(64.);
        let menu_width = popup_width(&list, (*anchor_width.read(cx)).max(long_label), window);
        // The Design System draws the trigger's frame and its ring: GPUI Kit's
        // rings on any focus, and the kit hands focus back to the trigger after
        // a pointer pick, so the ring stayed after a mouse choice. The web rings
        // the trigger for `:focus-visible` only.
        let control = NativeSelect::new(&self.selection.native)
            .id(self.field.id.clone())
            .appearance(false)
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
            .with_size(popup_size(&list))
            .search_placeholder(self.search_placeholder)
            .empty({
                let (list, text) = (list.clone(), self.empty_text);
                move |_, _| empty_list(&list, text.clone())
            })
            .menu_width(menu_width)
            .menu_max_h(popup_max_height(&list));
        let bare = self.bare && !self.field.is_invalid();
        // The chosen value is set as a label, as the web trigger's `text-label`, a step
        // larger from `lg` as every field's text; the Spec applies after it, so its
        // emphasis owns the weight.
        let step = InputSize::from(ControlSize::from(size));
        let large = field_step(appearance, step);
        let line = large.map_or_else(|| appearance.text_line_height(TextRole::Label), |_| field_line(appearance, step));
        let control = control
            .font_family(appearance.sans_family())
            .type_role(appearance, TextRole::Label)
            .when_some(large, |control, text| control.text_size(text).line_height(line));
        let control = slots
            .root
            .apply_styled(control, appearance)
            .h(height)
            .py_0()
            .pt(appearance.centred_inset(height, line))
            .border_color(if bare { gpui::transparent_black() } else { self.field.border_color().gpui() })
            .bg(if self.bare { gpui::transparent_black() } else { palette.canvas.gpui() })
            .when(slots.root.text.is_none(), |control| control.text_color(palette.ink.gpui()))
            .when(self.disabled, |control| control.opacity(0.5));
        let ink = slots.root.text.map_or(palette.ink.gpui(), |text| text.color(appearance));
        *self.selection.ink.lock().unwrap() = self.disabled.then_some(ink);
        let control = self.join.apply(control);
        let control = super::focus::ring_when(
            control,
            !self.disabled && super::focus::keyboard_focused(&self.selection.trigger, window),
            appearance.workspace_colors().focus.gpui(),
        );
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

    struct Pickers {
        appearance: Appearance,
        method: Select,
        url: Entity<InputState>,
        alone: Select,
    }

    impl Render for Pickers {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            a.canvas()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(40.))
                .child(
                    div().id("group").test_support().w(px(480.)).child(
                        InputGroup::new(a, "request", "Request")
                            .addon(self.method.render(a, "method", "Method"))
                            .field(Input::new(a, "url", &self.url, "URL")),
                    ),
                )
                .child(div().id("alone-field").test_support().w(px(200.)).child(self.alone.render(a, "alone", "Region")))
        }
    }

    /// The trigger rings for the web's `:focus-visible` only: a pointer pick
    /// hands focus back without a ring, and Escape returns focus, ringed, to
    /// the trigger that opened the list, in an InputGroup and on its own.
    #[test]
    fn a_pointer_pick_leaves_no_ring_and_escape_returns_to_the_trigger() {
        use super::super::focus::keyboard_focused;
        use gpui_kit::Focusable as _;
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, view) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Dark).region(Some(Density::Tiny));
            let mut view = None;
            let handle = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(600.), px(400.)),
                    })),
                    focus: true,
                    show: false,
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    let v = cx.new(|cx| {
                        let options = |values: [&'static str; 2]| values.map(|v| SelectOption::new(v, v));
                        let method = Select::new(&appearance, options(["GET", "POST"]), window, cx);
                        method.selection().set_value(Some("GET"), window, cx);
                        let alone = Select::new(&appearance, options(["eu", "us"]), window, cx);
                        let url = cx.new(|cx| InputState::new(window, cx));
                        Pickers { appearance, method, url, alone }
                    });
                    view = Some(v.clone());
                    v
                },
            )
            .unwrap()
            .0;
            (handle, view.unwrap())
        });
        // Each step in its own update, so the kit's deferred confirm and cancel run.
        let mut step = |f: &dyn Fn(&mut Window, &mut gpui_kit::App)| {
            app.update_window(handle, |_, window, cx| f(window, cx)).unwrap();
            app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
        };
        let trigger = |cx: &gpui_kit::App, alone: bool| {
            let v = view.read(cx);
            if alone { v.alone.selection().trigger.clone() } else { v.method.selection().trigger.clone() }
        };
        step(&|w, cx| w.render_frame(cx));
        step(&|w, cx| w.within("group").click("select-trigger", cx));
        step(&|w, cx| w.hover("POST", cx));
        step(&|w, cx| w.click("POST", cx));
        step(&|w, cx| {
            let t = trigger(cx, false);
            assert_eq!(view.read(cx).method.selection().value(cx).map(|v| v.as_ref()), Some("POST"));
            assert!(t.is_focused(w), "the kit hands focus back to the trigger");
            assert!(!keyboard_focused(&t, w), "a pointer pick shows no ring");
        });
        step(&|w, cx| w.click("url", cx));
        for alone in [false, true] {
            step(&|w, cx| {
                if alone { w.within("alone-field").click("select-trigger", cx) } else { w.within("group").click("select-trigger", cx) }
            });
            step(&|w, cx| assert!(!trigger(cx, alone).is_focused(w), "the open list holds focus"));
            step(&|w, cx| w.press("escape", cx));
            step(&|w, cx| {
                let t = trigger(cx, alone);
                assert!(t.is_focused(w) && keyboard_focused(&t, w), "Escape returns a ringed focus to the trigger ({alone})");
                assert!(!view.read(cx).url.read(cx).focus_handle(cx).is_focused(w));
            });
        }
    }
}
