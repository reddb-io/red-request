//! The toolbar over a DataTable: search, facets, column filters, the column picker, the
//! table's actions and the application's own controls, as the web sets them.
use super::table::{DataTable, DataTableChange, TableActionItem};
use super::table_edit::listen;
use super::table_menu::{Choose, Close, TablePanel, corner, heading};
use crate::base::{
    Checkbox, CheckboxState, ControlSize, Input, LoadingIndicator, LoadingIndicatorSize, parts::quiet,
};
use crate::table::{GridGesture, GridListener};
use crate::{Appearance, IconName, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Div, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Toggled,
    Window,
    base::{Align, ElementExt as _},
    AppContext as _,
    component::input::{InputEvent, InputState},
    div, px,
};
use std::rc::Rc;

type Matches = Rc<dyn Fn(&[SharedString], &[String]) -> bool>;

/// One value of a [`TableFacet`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableFacetOption {
    pub value: SharedString,
    pub label: SharedString,
    /// How many rows have it, when a server knows. The table counts its own rows otherwise.
    pub count: Option<usize>,
}

/// A column's values to choose from in the `+ Filter` panel. Several values of one facet
/// widen the result, several facets narrow it.
#[derive(Clone)]
pub struct TableFacet {
    pub(super) column: SharedString,
    pub(super) label: SharedString,
    pub(super) options: Vec<TableFacetOption>,
    pub(super) matches: Option<Matches>,
}

impl TableFacet {
    /// `column` is the key of the column it reads.
    pub fn new(column: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { column: column.into(), label: label.into(), options: Vec::new(), matches: None }
    }

    /// Adds a value with the name the reader sees.
    pub fn option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options.push(TableFacetOption { value: value.into(), label: label.into(), count: None });
        self
    }

    /// Adds a value whose rows a server counted.
    pub fn counted_option(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>, count: usize) -> Self {
        self.options.push(TableFacetOption { value: value.into(), label: label.into(), count: Some(count) });
        self
    }

    /// Whether a row has one of the chosen values.
    pub(super) fn passes(&self, row: &[SharedString], column: usize, values: &[String]) -> bool {
        match &self.matches {
            Some(matches) => matches(row, values),
            None => values.iter().any(|value| value == row[column].as_str()),
        }
    }

    /// Decides whether a row passes the chosen values, in place of an equal value in the column.
    pub fn matches(mut self, matches: impl Fn(&[SharedString], &[String]) -> bool + 'static) -> Self {
        self.matches = Some(Rc::new(matches));
        self
    }
}

/// What the toolbar has open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Tool {
    Facets,
    Columns,
    Actions,
}

type Extra = Rc<dyn Fn(&Appearance) -> AnyElement>;

/// What the toolbar offers, as the application asked for it.
pub(super) struct ToolState {
    pub search: Option<Entity<InputState>>,
    /// A field for each source column.
    pub filters: Vec<Entity<InputState>>,
    pub facets: Vec<TableFacet>,
    pub picker: bool,
    pub actions: Vec<TableActionItem>,
    pub actions_label: SharedString,
    pub extra: Option<Extra>,
    pub open: Option<Tool>,
}

impl Default for ToolState {
    fn default() -> Self {
        Self {
            search: None,
            filters: Vec::new(),
            facets: Vec::new(),
            picker: false,
            actions: Vec::new(),
            actions_label: "Actions".into(),
            extra: None,
            open: None,
        }
    }
}

impl DataTable {
    /// Adds a field that searches every column, as the web's `searchable`.
    pub fn with_search(mut self, placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> Self {
        let placeholder = placeholder.into();
        self.tools.search = Some(cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)));
        self
    }

    /// The search field, to write in it what `set_search` asks for.
    pub fn search_state(&self) -> Option<&Entity<InputState>> {
        self.tools.search.as_ref()
    }

    /// Adds a field for each column that can be filtered, as the web does.
    pub fn with_filter_fields(mut self, window: &mut Window, cx: &mut App) -> Self {
        let examples: Vec<SharedString> = self.columns().iter().map(|column| column.filter_example()).collect();
        let fields = examples.into_iter().map(|example| cx.new(|cx| InputState::new(window, cx).placeholder(example)));
        self.tools.filters = fields.collect();
        self
    }

    /// Adds the `+ Filter` panel with these values to choose from. The chosen ones stand under
    /// the toolbar, each with its own way out.
    pub fn with_facets(mut self, facets: Vec<TableFacet>) -> Self {
        self.tools.facets = facets;
        self.rebuild();
        self
    }

    /// The chosen values of each facet, by column key.
    pub fn active_facets(&self) -> Vec<(SharedString, Vec<String>)> {
        self.facets.iter().map(|(column, values)| (self.columns()[*column].key_name(), values.clone())).collect()
    }

    /// Lets the person choose the columns to see, as the web's `columnVisibility`.
    pub fn with_column_picker(mut self) -> Self {
        self.tools.picker = true;
        self
    }

    /// Attaches table-level dropdown menu actions. The choice comes back through
    /// `DataTableEvent::table_action`.
    pub fn with_table_actions(mut self, actions: Vec<TableActionItem>) -> Self {
        self.tools.actions = actions;
        self
    }

    /// Returns table-level dropdown actions.
    pub fn table_actions(&self) -> &[TableActionItem] {
        &self.tools.actions
    }

    /// The text of the button over the table's actions, "Actions" by default.
    pub fn table_actions_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tools.actions_label = label.into();
        self
    }

    /// The application's controls at the end of the toolbar, as the web's `actions`. The
    /// builder may run again on any frame.
    pub fn with_toolbar_actions<E: IntoElement>(mut self, actions: impl Fn(&Appearance) -> E + 'static) -> Self {
        self.tools.extra = Some(Rc::new(move |a| actions(a).into_any_element()));
        self
    }

    pub(super) fn toggle_facet(&mut self, column: usize, value: String) {
        let mut values = self
            .facets
            .iter()
            .find(|(known, _)| *known == column)
            .map_or_else(Vec::new, |(_, values)| values.clone());
        match values.iter().position(|known| *known == value) {
            Some(at) => {
                values.remove(at);
            }
            None => values.push(value),
        }
        self.set_facet_filter(column, values);
        self.last_change = Some(DataTableChange::Facets);
    }

    /// Each facet, and in the open panel how many rows the column filters leave to each value.
    pub(super) fn facet_views(&self) -> Vec<FacetView> {
        let facets = self.tools.facets.iter();
        facets
            .filter_map(|facet| {
                let column = self.columns().iter().position(|column| column.key_name() == facet.column)?;
                let chosen = self.facets.iter().find(|(known, _)| *known == column).map(|(_, values)| values);
                let options = facet.options.iter().map(|option| {
                    let value = option.value.to_string();
                    let on = chosen.is_some_and(|chosen| chosen.contains(&value));
                    let count = option.count.unwrap_or_else(|| {
                        if self.tools.open != Some(Tool::Facets) {
                            return 0;
                        }
                        let values = [value];
                        self.rows.iter().filter(|row| self.passes_filters(row) && facet.passes(row, column, &values)).count()
                    });
                    (option.clone(), count, on)
                });
                Some(FacetView { column, label: facet.label.clone(), options: options.collect() })
            })
            .collect()
    }
}

pub(super) struct FacetView {
    /// The source column its choice filters.
    pub column: usize,
    pub label: SharedString,
    pub options: Vec<(TableFacetOption, usize, bool)>,
}

/// One frame of the toolbar.
#[derive(IntoElement)]
pub(super) struct TableTools {
    pub a: Appearance,
    pub id: ElementId,
    pub caption: SharedString,
    pub search: Option<Entity<InputState>>,
    pub facets: Vec<FacetView>,
    pub filters: Vec<(usize, SharedString, Entity<InputState>)>,
    /// The columns to pick from, and whether each is shown.
    pub columns: Option<Vec<(usize, SharedString, bool)>>,
    pub actions: Vec<TableActionItem>,
    pub actions_label: SharedString,
    pub extra: Option<AnyElement>,
    pub refreshing: Option<SharedString>,
    pub open: Option<Tool>,
    pub on_gesture: GridListener,
    pub on_choose: Choose,
}

impl TableTools {
    pub fn is_empty(&self) -> bool {
        self.search.is_none()
            && self.facets.is_empty()
            && self.filters.is_empty()
            && self.columns.is_none()
            && self.actions.is_empty()
            && self.extra.is_none()
            && self.refreshing.is_none()
    }
}

/// The toolbar's bordered button. It says where it is, for the panel under it.
fn trigger(
    a: &Appearance,
    id: ElementId,
    name: SharedString,
    open: bool,
    tool: Tool,
    on_gesture: &GridListener,
    place: Entity<Option<Bounds<Pixels>>>,
) -> impl ParentElement + IntoElement + gpui_kit::Styled + use<> {
    let on_gesture = on_gesture.clone();
    let mut button = quiet(a, id, name, None, move |window, cx| on_gesture(GridGesture::Open(tool), window, cx))
        .aria_expanded(open)
        .flex()
        .flex_none()
        .items_center()
        .gap(a.spatial().gap_sm())
        .h(a.spatial().control_height_md())
        .rounded(a.radius())
        .border_1()
        .border_color(a.workspace_colors().edge.gpui())
        .px(a.spatial().inset_md())
        .whitespace_nowrap()
        .on_prepaint(move |bounds, _, cx| {
            if *place.read(cx) != Some(bounds) {
                place.update(cx, |place, cx| {
                    *place = Some(bounds);
                    cx.notify();
                });
            }
        });
    if open {
        button = button.bg(a.palette().selected.gpui());
    }
    button
}

impl RenderOnce for TableTools {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.with_control_size(ControlSize::Md);
        let (p, s) = (a.palette(), a.spatial());
        let (ink, muted) = (p.ink.gpui(), p.muted.gpui());
        let label = |text: SharedString| a.text(a.label_role()).whitespace_nowrap().child(text);
        let mut place = |name: &'static str, cx: &mut App| {
            window.use_keyed_state((self.id.clone(), name), cx, |_, _| None::<Bounds<Pixels>>)
        };
        let places = [place("facets-place", cx), place("columns-place", cx), place("actions-place", cx)];
        let close = |tool: Tool| -> Close {
            let on_gesture = self.on_gesture.clone();
            Rc::new(move |window, cx| on_gesture(GridGesture::Close(tool), window, cx))
        };
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let slot = |child: AnyElement| div().relative().flex_none().child(child);
        let mut bar = div()
            .id(part("tools"))
            .test_support()
            .role(Role::Group)
            .aria_label(format!("{} tools", self.caption))
            .w_full()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(s.layout_gap_sm())
            .rounded(a.panel_radius())
            .border_1()
            .border_color(p.border.gpui())
            .bg(p.sunken.gpui().opacity(0.7))
            .px(s.inset_sm())
            .py(s.gap_sm())
            .font_family(a.sans_family())
            .text_color(ink);
        let typed = |gesture: Box<dyn Fn(String) -> GridGesture>| {
            let on_gesture = self.on_gesture.clone();
            move |event: &InputEvent, text: &str, window: &mut Window, cx: &mut App| {
                if matches!(event, InputEvent::Change) {
                    on_gesture(gesture(text.to_owned()), window, cx);
                }
            }
        };
        if let Some(search) = &self.search {
            listen(part("search"), search, typed(Box::new(GridGesture::Search)), window, cx);
            bar = bar.child(
                div().flex_1().min_w(px(176.)).max_w(px(320.)).child(Input::new(
                    a,
                    part("search"),
                    search,
                    format!("Search {}", self.caption),
                )),
            );
        }
        if !self.facets.is_empty() {
            let chosen: usize = self.facets.iter().flat_map(|facet| &facet.options).filter(|option| option.2).count();
            let open = self.open == Some(Tool::Facets);
            let button = trigger(a, part("facets"), "Filter".into(), open, Tool::Facets, &self.on_gesture, places[0].clone())
                .child(label("+ Filter".into()).text_color(if chosen > 0 { ink } else { muted }))
                .when(chosen > 0, |button| button.child(count_badge(a, chosen, ink)));
            let panel = places[0].read(cx).filter(|_| open).map(|place| {
                TablePanel::body(
                    a,
                    part("facets-panel"),
                    format!("Filter {}", self.caption),
                    place,
                    close(Tool::Facets),
                    facet_panel(a, &self.id, &self.facets, chosen, &self.on_gesture),
                )
                .min_width(px(256.))
            });
            bar = bar.child(slot(button.into_any_element()).children(panel));
        }
        for (column, heading, state) in &self.filters {
            let name = SharedString::from(format!("Filter {heading}"));
            let (column, id) = (*column, ElementId::from((self.id.clone(), SharedString::from(format!("filter-{column}")))));
            listen(id.clone(), state, typed(Box::new(move |text| GridGesture::Filter(column, text))), window, cx);
            bar = bar.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(s.gap_sm())
                    .child(label(name.clone()))
                    .child(div().w(px(FILTER_WIDTH)).child(Input::new(
                        a,
                        id,
                        state,
                        name,
                    ))),
            );
        }
        if let Some(columns) = &self.columns {
            let open = self.open == Some(Tool::Columns);
            let button = trigger(a, part("columns"), "Column visibility".into(), open, Tool::Columns, &self.on_gesture, places[1].clone())
                .child(label("Column visibility".into()).text_color(ink));
            let panel = places[1].read(cx).filter(|_| open).map(|place| {
                let shown = columns.iter().filter(|(_, _, shown)| *shown).count();
                let body = div().flex().flex_col().gap(s.gap_sm()).children(columns.iter().map(|(column, name, on)| {
                    let (column, on_gesture) = (*column, self.on_gesture.clone());
                    Checkbox::new(
                        a,
                        (self.id.clone(), SharedString::from(format!("column-{column}"))),
                        name.clone(),
                        if *on { CheckboxState::Checked } else { CheckboxState::Unchecked },
                    )
                    .disabled(*on && shown == 1)
                    .on_change(move |_, window, cx| on_gesture(GridGesture::Column(column), window, cx))
                }));
                TablePanel::body(a, part("columns-panel"), "Visible columns", place, close(Tool::Columns), body)
                    .align(Align::End)
                    .offset(px(0.))
                    .min_width(px(0.))
                    .padding(s.inset_sm())
                    .radius(a.radius())
            });
            bar = bar.child(slot(button.into_any_element()).children(panel));
        }
        if !self.actions.is_empty() {
            let open = self.open == Some(Tool::Actions);
            let glyph = px(a.label_glyph().size);
            let button = trigger(a, part("actions"), self.actions_label.clone(), open, Tool::Actions, &self.on_gesture, places[2].clone())
                .child(label(self.actions_label.clone()).text_color(ink))
                .child(IconName::ChevronDown.render(glyph).text_color(muted));
            let items = std::mem::take(&mut self.actions);
            let panel = places[2].read(cx).filter(|_| open).map(|place| {
                TablePanel::actions(
                    a,
                    part("actions-menu"),
                    format!("{} {}", self.caption, self.actions_label),
                    place,
                    items,
                    close(Tool::Actions),
                    self.on_choose.clone(),
                )
                .align(Align::End)
            });
            bar = bar.child(slot(button.into_any_element()).children(panel));
        }
        let extra = self.extra.is_some();
        bar.children(self.extra.take().map(|extra| {
            div().ml_auto().flex().flex_wrap().items_center().min_w_0().gap(s.gap_sm()).child(extra)
        }))
        .children(self.refreshing.take().map(|name| {
            div()
                .flex_none()
                .when(!extra, |status| status.ml_auto())
                .child(LoadingIndicator::new(a, part("refreshing"), name).size(LoadingIndicatorSize::Small))
        }))
    }
}

/// The web's `w-52` field.
const FILTER_WIDTH: f32 = 208.;

/// A figure on a raised ground, as the web's count beside a name.
pub(crate) fn count_badge(a: &Appearance, count: usize, ink: gpui_kit::Hsla) -> Div {
    a.text(TextRole::Caption)
        .flex_none()
        .font_family(a.mono_family())
        .font_features(crate::tabular_figures())
        .text_color(ink)
        .rounded(corner(a))
        .bg(a.palette().raised.gpui())
        .px(px(6.))
        .py(px(2.))
        .child(count.to_string())
}

fn facet_panel(a: &Appearance, id: &ElementId, facets: &[FacetView], chosen: usize, on_gesture: &GridListener) -> impl IntoElement + use<> {
    let (p, s) = (a.palette(), a.spatial());
    let (ink, muted) = (p.ink.gpui(), p.muted.gpui());
    let caption = |text: SharedString| a.text(TextRole::Caption).whitespace_nowrap().child(text);
    let reset = (chosen > 0).then(|| {
        let on_gesture = on_gesture.clone();
        quiet(a, (id.clone(), "facets-clear"), "Reset", None, move |window, cx| on_gesture(GridGesture::ClearFacets, window, cx))
            .rounded(corner(a))
            .px(px(6.))
            .py(px(2.))
            .child(caption("Reset".into()).font_family(a.mono_family()))
    });
    let groups = facets.iter().map(|facet| {
        let options = facet.options.iter().map(|(option, count, on)| {
            let (column, value, on_gesture) = (facet.column, option.value.clone(), on_gesture.clone());
            let row = SharedString::from(format!("facet-{column}-{value}"));
            let mark = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(14.))
                .rounded(corner(a))
                .border_1()
                .border_color(if *on { p.primary.gpui() } else { a.workspace_colors().edge.gpui() })
                .when(*on, |mark| {
                    mark.bg(p.primary.gpui()).child(IconName::Check.render(px(12.)).text_color(p.on_primary.gpui()))
                });
            quiet(a, (id.clone(), row), option.label.clone(), None, move |window, cx| {
                on_gesture(GridGesture::Facet(column, value.to_string()), window, cx)
            })
            .role(Role::MenuItemCheckBox)
            .aria_toggled(if *on { Toggled::True } else { Toggled::False })
            .flex()
            .w_full()
            .items_center()
            .justify_between()
            .gap(s.gap_md())
            .rounded(corner(a))
            .px(px(8.))
            .py(px(4.))
            .when(*on, |row| row.bg(p.selected.gpui()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(s.gap_md())
                    .child(mark)
                    .child(caption(option.label.clone()).when(*on, |text| text.font_weight(FontWeight::MEDIUM).text_color(ink))),
            )
            .child(caption(count.to_string().into()).font_family(a.mono_family()).text_color(muted))
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(2.))
            .child(heading(a, facet.label.clone()).px(px(6.)).py(px(2.)))
            .children(options)
    });
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(p.border_muted().gpui())
                .px(px(8.))
                .pb(px(6.))
                .mb(px(4.))
                .child(caption("Filters".into()).font_weight(FontWeight::MEDIUM).text_color(muted))
                .children(reset),
        )
        .child(
            div()
                .id((id.clone(), "facets-list"))
                .flex()
                .flex_col()
                .max_h(px(288.))
                .gap(s.gap_md())
                .overflow_y_scroll()
                .p(px(4.))
                .children(groups),
        )
}

/// The chosen values under the toolbar, each with its own way out.
pub(super) fn facet_chips(a: &Appearance, id: &ElementId, facets: &[FacetView], on_gesture: &GridListener) -> Option<Div> {
    let (p, s) = (a.palette(), a.spatial());
    let caption = |text: SharedString| a.text(TextRole::Caption).whitespace_nowrap().child(text);
    let chips: Vec<AnyElement> = facets
        .iter()
        .flat_map(|facet| facet.options.iter().filter(|option| option.2).map(move |option| (facet, &option.0)))
        .map(|(facet, option)| {
            let (column, value, on_gesture) = (facet.column, option.value.clone(), on_gesture.clone());
            let name = format!("Remove {} {} filter", facet.label, option.label);
            let away = quiet(a, (id.clone(), SharedString::from(format!("chip-{column}-{value}"))), name, None, move |window, cx| {
                on_gesture(GridGesture::Facet(column, value.to_string()), window, cx)
            })
            .rounded(corner(a))
            .px(px(4.))
            .child(IconName::X.render(px(a.caption_glyph().size)));
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(s.gap_sm())
                .rounded(a.radius())
                .border_1()
                .border_color(p.border_muted().gpui())
                .bg(p.raised.gpui())
                .px(px(8.))
                .py(px(2.))
                .child(caption(format!("{}:", facet.label).into()).text_color(p.muted.gpui()))
                .child(caption(option.label.clone()).font_weight(FontWeight::MEDIUM).text_color(p.ink.gpui()))
                .child(away)
                .into_any_element()
        })
        .collect();
    if chips.is_empty() {
        return None;
    }
    let on_gesture = on_gesture.clone();
    let reset = quiet(a, (id.clone(), "facets-reset"), "Reset filters", None, move |window, cx| {
        on_gesture(GridGesture::ClearFacets, window, cx)
    })
    .rounded(corner(a))
    .px(px(8.))
    .py(px(2.))
    .child(caption("Reset filters".into()).font_family(a.mono_family()));
    Some(div().flex().flex_none().flex_wrap().items_center().gap(s.gap_sm()).font_family(a.sans_family()).children(chips).child(reset))
}
