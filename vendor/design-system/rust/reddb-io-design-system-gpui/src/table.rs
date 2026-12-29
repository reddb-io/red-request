use super::{Appearance, TextRole};
use crate::base::{Checkbox, CheckboxState, ControlSize, parts::{Chevron, Turn, quiet}};
use crate::data::{CellEditor, Tool};
use crate::specs::{self, SpecJustify, SpecNumeric, SpecSlot};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Div, ElementId, Entity, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ListState, MouseButton, ParentElement, Pixels, Role, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, Styled, TestSupportExt, TextRun, UniformListScrollHandle, Window,
    base::ElementExt as _, component::input::InputState, div, font, px, relative, uniform_list,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    error::Error,
    fmt,
    rc::Rc,
};

type CellContent = Box<dyn Fn(&Appearance) -> AnyElement>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GridPosition {
    pub row: Option<usize>,
    pub column: usize,
}

pub(crate) enum GridGesture {
    Click(GridPosition, usize),
    Page(usize),
    Key(SharedString, bool),
    /// One displayed row's checkbox, the page's, and "select all" that match.
    Check(usize),
    CheckPage,
    CheckMatching,
    ClearChecks,
    /// An action of the bulk bar, by its id.
    Bulk(SharedString),
    /// The toolbar: a panel's button, a press that closes the panel, and what its fields say.
    Open(Tool),
    Close(Tool),
    Search(String),
    Filter(usize, String),
    Facet(usize, String),
    ClearFacets,
    Column(usize),
    TableAction(SharedString),
    /// One displayed row's panel, and one group's rows.
    Expand(usize),
    Group(SharedString),
    /// A displayed row's menu, under the control or at the point that asked for it.
    RowMenu(usize, Bounds<Pixels>),
    CloseRowMenu,
    /// An action of a source row, by its id.
    RowAction(usize, SharedString),
    /// The staged editor: the cell it opens in, and how it ends.
    Edit(GridPosition),
    Commit(String),
    Cancel,
}

/// One line of a body whose lines have heights of their own: a group's heading, or a
/// displayed row with the panel under it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GridEntry {
    Group { key: SharedString, count: usize, summary: Option<SharedString>, collapsed: bool },
    Row(usize),
}

/// Draws something of the application's for a displayed row.
pub(crate) type RowContent = Rc<dyn Fn(usize, &Appearance) -> AnyElement>;

pub(crate) struct GridEntries {
    pub items: Rc<[GridEntry]>,
    pub state: ListState,
    /// What each heading and each open panel measured, by its place in `items`.
    pub heights: Rc<RefCell<HashMap<usize, Pixels>>>,
}

pub(crate) struct GridExpand {
    pub rows: Vec<bool>,
    /// The row each display row shows, which its chevron belongs to however the rows are sorted.
    pub keys: Rc<Vec<usize>>,
    pub panel: RowContent,
}

/// The column at the end of each row: the application's controls and the row's menu.
pub(crate) struct GridActions {
    pub content: Option<RowContent>,
    pub menu: bool,
    pub label: SharedString,
    pub menu_label: SharedString,
    pub on_hover: bool,
    pub open: Option<usize>,
    /// The widest of its rows drawn so far.
    pub width: Rc<Cell<Pixels>>,
}

pub(crate) struct GridEditor {
    pub at: GridPosition,
    pub state: Entity<InputState>,
    pub name: SharedString,
}

/// Columns whose cells the application draws, which no text can measure: the source column
/// of each displayed one, and the widest cell of each drawn so far.
#[derive(Clone)]
pub(crate) struct GridMeasure {
    pub columns: Rc<[Option<usize>]>,
    pub widths: Rc<RefCell<HashMap<usize, Pixels>>>,
}

/// The selection column: the header's state, then each displayed row's.
pub(crate) struct GridChecks {
    pub page: CheckboxState,
    pub rows: Vec<bool>,
    /// Why the last bulk action left a displayed row undone; empty when it gave no reason.
    pub failures: std::collections::HashMap<usize, SharedString>,
    /// Escape clears the checks; with none it is left to the view around the table.
    pub any: bool,
}

pub(crate) type GridListener = Rc<dyn Fn(GridGesture, &mut Window, &mut App)>;

pub(crate) type RowHoverListener = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

pub(crate) struct GridNavigation {
    pub inspected_row: Option<usize>,
    pub on_row_hover: Option<RowHoverListener>,
    pub focus: FocusHandle,
    pub scroll: ScrollHandle,
    pub cursor: Option<GridPosition>,
    pub focused: bool,
    pub on_gesture: GridListener,
    /// Rows still arriving, by display index: drawn below their place and faded.
    pub arrivals: Rc<std::collections::HashMap<usize, crate::base::motion::ArrivalFrame>>,
    /// Write receipts, by display row and data column: the success wash's strength.
    pub receipts: Rc<std::collections::HashMap<(usize, usize), f32>>,
    pub checks: Option<Rc<GridChecks>>,
    pub entries: Option<GridEntries>,
    pub expand: Option<Rc<GridExpand>>,
    pub actions: Option<Rc<GridActions>>,
    pub editor: Option<GridEditor>,
    pub measure: Option<GridMeasure>,
    /// What stands in place of the rows.
    pub placeholder: Option<AnyElement>,
}

pub(crate) const NUMBER_WIDTH: f32 = 56.;

/// The web's `w-9` column of the control that opens a row.
const EXPAND_WIDTH: f32 = 36.;

const ROW_GROUP: &str = "table-row";

pub(crate) fn min_cell_width(appearance: &Appearance) -> gpui_kit::Pixels {
    px(100.) + appearance.spatial().inset_md() * 2.
}

/// A data column's content widths, the two a browser's automatic table layout reads,
/// each with the cell's inline padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ColumnWidth {
    /// Min-content. A text column's values stay on one line and end in an ellipsis,
    /// so it gives way down to its inset; a numeric column keeps its full figures.
    pub min: Pixels,
    /// Max-content: the widest heading or cell on one line.
    pub max: Pixels,
    /// The cell's inline padding and rule, which both widths include.
    pub inset: Pixels,
}

impl ColumnWidth {
    /// Size a cell as the browser sizes an auto column. A wide table gives each column
    /// its max-content plus a share of the rest in proportion to that max-content; a
    /// narrower one gives each its min-content plus a share in proportion to how far its
    /// max-content reaches beyond it; below the sum of the min-contents the table scrolls.
    /// As flex: the max-content basis grows by its own width and shrinks by
    /// `(max - min) / inner`, which a flex line scales by the inner basis (the basis
    /// without padding and rule), down to the min-content.
    pub(crate) fn apply<E: Styled>(self, mut cell: E) -> E {
        let max = self.max.max(self.min);
        let reach = (max - self.min).as_f32();
        let inner = (max - self.inset).as_f32();
        let style = cell.style();
        style.flex_grow = Some(max.as_f32());
        style.flex_shrink = Some(if inner > 0. { reach / inner } else { 0. });
        cell.flex_basis(max).min_w(self.min)
    }
}

/// Accessible name and view factory for a data cell.
pub struct TableCell {
    label: SharedString,
    content: CellContent,
}

impl TableCell {
    /// The factory may be called again when GPUI measures a row or redraws it.
    /// Keep interaction state in the owning view or in a GPUI entity.
    pub fn new<E: IntoElement>(
        label: impl Into<SharedString>,
        render: impl Fn(&Appearance) -> E + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            content: Box::new(move |appearance| render(appearance).into_any_element()),
        }
    }
}

/// Invalid table input. Row numbers in errors are one-based.
#[derive(Debug, PartialEq, Eq)]
pub enum TableError {
    NoColumns,
    ColumnCount {
        row: usize,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoColumns => f.write_str("a data table requires at least one column"),
            Self::ColumnCount {
                row,
                expected,
                actual,
            } => write!(f, "table row {row} has {actual} cells, expected {expected}"),
        }
    }
}

impl Error for TableError {}

/// A scrollable data table with a fixed header and virtualized rows.
///
/// Keep a table and its rows in the view when its data is stable. Use a colocated
/// [UniformListScrollHandle] when the caller needs to control vertical scrolling.
/// Row and column divider treatment mirroring Web `TableDividers`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableDividers {
    /// Negative-space rows with no visible horizontal or vertical hairlines.
    None,
    /// Clean horizontal row hairlines with no vertical column dividers.
    #[default]
    Horizontal,
    /// Full horizontal and vertical cell gridlines for dense SQL/spreadsheet views.
    Grid,
}

pub struct Table {
    id: ElementId,
    label: SharedString,
    columns: Vec<SharedString>,
    rows: Rc<[Vec<TableCell>]>,
    numbered: bool,
    striped: bool,
    dividers: TableDividers,
    selected_row: Option<usize>,
    offset: usize,
    total: usize,
    scroll: Option<UniformListScrollHandle>,
    size: specs::data_table::Size,
    summary: bool,
    end_aligned: Vec<bool>,
    /// Draws the label as the caption above the headings, as the web's `<caption>`.
    caption: bool,
    /// Sets the headings and cells in the Code family, as the web's `font-code` on a table.
    mono: bool,
}

impl GridEntries {
    /// Rows, the panels under them and the headings of their groups, each as tall as it
    /// comes out. The body is as tall as all of them, and a shorter host scrolls it.
    fn render<E: IntoElement>(
        self,
        a: &Appearance,
        row_height: Pixels,
        ruled: bool,
        expand: Option<Rc<GridExpand>>,
        on_gesture: Option<GridListener>,
        draw: impl Fn(usize, bool) -> E + 'static,
    ) -> AnyElement {
        let Self { items, state, heights } = self;
        let count = items.len();
        let opened = move |row: usize| expand.as_ref().filter(|expand| expand.rows[row]).cloned();
        let height = items.iter().enumerate().fold(px(0.), |sum, (at, entry)| {
            let own = heights.borrow().get(&at).copied();
            sum + match entry {
                GridEntry::Group { .. } => own.unwrap_or(row_height),
                GridEntry::Row(row) if opened(*row).is_some() => row_height + own.unwrap_or_default(),
                GridEntry::Row(_) if ruled && at + 1 == count => row_height - px(1.),
                GridEntry::Row(_) => row_height,
            }
        });
        let a = a.clone();
        gpui_kit::list(state, move |at, _, _| {
            let end = at + 1 == count;
            let (canvas, sunken) = (a.palette().canvas.gpui(), a.palette().sunken.gpui());
            let rule = a.palette().border_muted().gpui();
            let edge = |line: Div| line.when(ruled && !end, |line| line.border_b_1().border_color(rule));
            let heights = heights.clone();
            let measured = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                let height = bounds.size.height;
                if heights.borrow_mut().insert(at, height) != Some(height) {
                    window.refresh();
                }
            };
            match &items[at] {
                GridEntry::Row(row) => {
                    let panel = opened(*row).map(|expand| {
                        let ground = edge(div()).w_full().bg(canvas.blend(sunken.opacity(if ruled { 0.55 } else { 0.45 })));
                        // The measure leaves borders out, so it is taken around them.
                        div().w_full().on_prepaint(measured).child(
                            ground.child(
                                div()
                                    .w_full()
                                    .px(a.spatial().inset_md())
                                    .py(a.spatial().inset_sm())
                                    .child((expand.panel)(*row, &a)),
                            ),
                        )
                    });
                    div().w_full().flex().flex_col().child(draw(*row, end && panel.is_none())).children(panel)
                }
                GridEntry::Group { key, count, summary, collapsed } => {
                    let (name, on_gesture) = (key.clone(), on_gesture.clone());
                    let caption = |text: SharedString| a.text(TextRole::Caption).whitespace_nowrap().child(text);
                    let ink = a.palette().muted.gpui();
                    let heading = quiet(&a, ("group", at), key.clone(), None, move |window, cx| {
                        if let Some(on_gesture) = &on_gesture {
                            on_gesture(GridGesture::Group(name.clone()), window, cx);
                        }
                    })
                    .aria_expanded(!collapsed)
                    .flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(a.spatial().gap_md())
                    .rounded(crate::data::corner(&a))
                    .px(px(4.))
                    .py(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(a.spatial().gap_sm())
                            .text_color(a.palette().ink.gpui())
                            .child(Chevron::new(&a, (ElementId::from("chevron"), key.clone()), !collapsed, Turn::Quarter, px(a.caption_glyph().size)))
                            .child(caption(key.clone()).font_weight(FontWeight::MEDIUM))
                            .child(crate::data::count_badge(&a, *count, ink)),
                    )
                    .children(summary.clone().map(|summary| {
                        caption(summary)
                            .font_family(a.mono_family())
                            .font_features(crate::tabular_figures())
                            .text_color(ink)
                    }));
                    div().w_full().on_prepaint(measured).child(
                        edge(div())
                            .w_full()
                            .bg(canvas.blend(sunken.opacity(0.65)))
                            .px(a.spatial().inset_md())
                            .py(a.spatial().gap_sm())
                            .child(heading),
                    )
                }
            }
            .into_any_element()
        })
        .h(height)
        .min_h_0()
        .w_full()
        .into_any_element()
    }
}

impl Table {
    /// Validate the shape once, before constructing a table for rendering.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        columns: impl IntoIterator<Item = impl Into<SharedString>>,
        rows: Vec<Vec<TableCell>>,
    ) -> Result<Self, TableError> {
        let columns: Vec<_> = columns.into_iter().map(Into::into).collect();
        if columns.is_empty() {
            return Err(TableError::NoColumns);
        }
        for (index, row) in rows.iter().enumerate() {
            if row.len() != columns.len() {
                return Err(TableError::ColumnCount {
                    row: index + 1,
                    expected: columns.len(),
                    actual: row.len(),
                });
            }
        }
        Ok(Self {
            id: id.into(),
            label: label.into(),
            columns,
            selected_row: None,
            offset: 0,
            total: rows.len(),
            rows: rows.into(),
            numbered: false,
            striped: false,
            dividers: TableDividers::Horizontal,
            scroll: None,
            size: specs::data_table::Size::default(),
            summary: false,
            end_aligned: Vec::new(),
            caption: false,
            mono: false,
        })
    }

    /// Row height on the Density row roles, from the DataTable Spec: `Xs` (row-xs) and
    /// `Sm` (row-sm) for a dense table beside a list or inspector, `Md` (the table row, the
    /// default) or `Lg` (control-2xl) for a roomy overview.
    pub fn size(mut self, size: specs::data_table::Size) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn set_size(&mut self, size: specs::data_table::Size) {
        self.size = size;
    }

    /// Sets the table inside a surrounding section, as the web's `summary`: no frame but the
    /// edge rule below the last row, the headings on the section's surface in their own case,
    /// and the first column a quarter of the width.
    pub(crate) fn summary(mut self, summary: bool) -> Self {
        self.summary = summary;
        self
    }

    /// Draws the label as the caption above the headings, inside the frame. A summary
    /// table never does: its section names it, as the web's SummaryTable hides it.
    pub(crate) fn caption(mut self, caption: bool) -> Self {
        self.caption = caption;
        self
    }

    /// Sets the headings and the row numbers in the Code family, as the web's `font-code`
    /// on the table. The cells' own content chooses its family; measure it with the same.
    pub(crate) fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    fn slots(&self) -> specs::data_table::Slots {
        specs::data_table::resolve(specs::data_table::Props {
            size: self.size,
            summary: if self.summary {
                specs::data_table::Summary::True
            } else {
                specs::data_table::Summary::False
            },
        })
    }

    /// Sets these columns, by position, at the end with tabular figures, as the web's
    /// `align: "end"` sets a numeric column.
    pub(crate) fn end_aligned(mut self, columns: Vec<bool>) -> Self {
        self.end_aligned = columns;
        self
    }

    /// What each cell says, by its row and column.
    pub(crate) fn labels(&self) -> impl Fn(usize, usize) -> SharedString + use<> {
        let rows = self.rows.clone();
        move |row, column| rows[row][column].label.clone()
    }

    /// The height of one row at this size and Density.
    pub fn row_height(&self, a: &Appearance) -> gpui_kit::Pixels {
        self.slots()
            .cell
            .resolve_height(a)
            .unwrap_or_else(|| table_row_height(a))
    }

    /// Alternate the background of displayed body rows with a subtle tint. Disabled by default.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Controls horizontal/vertical divider visibility (`None`, `Horizontal`, `Grid`).
    pub fn dividers(mut self, dividers: TableDividers) -> Self {
        self.dividers = dividers;
        self
    }

    pub(crate) fn set_selected_row(&mut self, selected: Option<usize>) {
        self.selected_row = selected;
    }

    pub(crate) fn with_page_range(mut self, offset: usize, total: usize) -> Self {
        self.offset = offset;
        self.total = total;
        self
    }

    /// Adds the leading row-number column. Its values count the displayed rows.
    pub fn with_row_numbers(mut self) -> Self {
        self.numbered = true;
        self
    }

    /// The content widths of each column: its heading, as the band sets it, and the
    /// displayed cells, from their labels in the body role. The row-number column, when
    /// there is one, comes first and is measured as a numeric column of its figures.
    /// Values stay on one line: a text column's min-content is its inset, as the web's
    /// `minmax(0, max-content)` line gives, and a numeric column's is its max-content,
    /// so its figures are never cut.
    /// A column in `drawn`, by its place, is as wide as the cells the application drew in it,
    /// and the `linked` one sets its values in medium.
    pub(crate) fn column_widths(
        &self,
        a: &Appearance,
        window: &Window,
        drawn: &HashMap<usize, Pixels>,
        linked: Option<usize>,
    ) -> Rc<[ColumnWidth]> {
        let slots = self.slots();
        let cells = a.with_control_size(crate::ControlSize::Sm);
        let grid_rule = if self.dividers == TableDividers::Grid { px(1.) } else { px(0.) };
        let head_inset = slots.head.resolve_padding_x(a) * 2.;
        let cell_inset = slots.cell.resolve_padding_x(a) * 2.;
        let head_weight = match slots.head.weight {
            Some(specs::SpecWeight::Medium) => FontWeight::MEDIUM,
            Some(specs::SpecWeight::Semibold) => FontWeight::SEMIBOLD,
            Some(specs::SpecWeight::Bold) => FontWeight::BOLD,
            _ => FontWeight::NORMAL,
        };
        let head_size = a.text_size(crate::TextRole::Caption);
        let cell_size = cells.text_size(crate::TextRole::Body);
        let cell_weight = cells.text_weight(crate::TextRole::Body).unwrap_or(FontWeight::NORMAL);
        let measure = |text: &str, family: &SharedString, size: Pixels, weight: FontWeight, tabular: bool| -> Pixels {
            if text.is_empty() {
                return px(0.);
            }
            let mut face = font(family.clone());
            face.weight = weight;
            if tabular {
                face.features = crate::tabular_figures();
            }
            let run = TextRun { len: text.len(), font: face, ..Default::default() };
            let line = window.text_system().shape_line(SharedString::from(text.to_owned()), size, &[run], None);
            px(line.width.as_f32().ceil())
        };
        // The faces the band and the cells read: a tracked role, or the heading's own
        // tracking, reads a tracked face.
        // A table in the Code family sets its band and its cells in that family alone.
        let head_family = if self.mono {
            a.mono_family()
        } else {
            slots.head.tracking.map_or_else(
                || a.text_family(crate::TextRole::Caption),
                |tracking| a.tracked_sans_family(tracking.letter_spacing()),
            )
        };
        let cell_family = if self.mono { a.mono_family() } else { cells.text_family(crate::TextRole::Body) };
        let numbered = usize::from(self.numbered);
        let count = self.columns.len() + numbered;
        let width = |position: usize, heading: &str, labels: &mut dyn Iterator<Item = &str>, tabular: bool| {
            let linked = linked.is_some_and(|column| column + numbered == position);
            let cell_weight = if linked { FontWeight::MEDIUM } else { cell_weight };
            let rule = if position + 1 < count { grid_rule } else { px(0.) };
            let heading = if self.summary { heading.to_string() } else { heading.to_uppercase() };
            let mut max = measure(&heading, &head_family, head_size, head_weight, false) + head_inset;
            for label in labels {
                max = max.max(measure(label, &cell_family, cell_size, cell_weight, tabular) + cell_inset);
            }
            let min = if tabular { max } else { head_inset.max(cell_inset) };
            ColumnWidth { min: min + rule, max: max + rule, inset: cell_inset + rule }
        };
        // The row numbers are figures: the widest is the last one on the page.
        let last = (self.offset + self.rows.len()).to_string();
        let number = self
            .numbered
            .then(|| width(0, "#", &mut std::iter::once(last.as_str()), true));
        number
            .into_iter()
            .chain(self.columns.iter().enumerate().map(|(column, heading)| {
                let tabular = self.end_aligned.get(column).copied().unwrap_or(false);
                if let Some(own) = drawn.get(&column) {
                    let heading = width(column + numbered, heading, &mut std::iter::empty(), tabular);
                    let own = *own + heading.inset;
                    return ColumnWidth { min: heading.min.max(own), max: heading.max.max(own), ..heading };
                }
                let mut labels = self.rows.iter().map(|row| row[column].label.as_ref());
                width(column + numbered, heading, &mut labels, tabular)
            }))
            .collect()
    }

    /// Sets the handle used to track vertical scrolling between frames.
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Render in a height-constrained parent, using the density of this region.
    pub fn render(
        &self,
        appearance: &Appearance,
        empty_message: impl Into<SharedString>,
    ) -> Stateful<Div> {
        self.render_grid(appearance, empty_message.into(), None, None)
    }

    pub(crate) fn render_grid(
        &self,
        appearance: &Appearance,
        empty_message: SharedString,
        mut navigation: Option<GridNavigation>,
        widths: Option<Rc<[ColumnWidth]>>,
    ) -> Stateful<Div> {
        let placeholder = navigation.as_mut().and_then(|nav| nav.placeholder.take());
        let entries = navigation.as_mut().and_then(|nav| nav.entries.take());
        let palette = appearance.palette();
        let spacing = appearance.spatial();
        let slots = self.slots();
        let summary = self.summary;
        let row_height = self.row_height(appearance);
        let min_cell_width = min_cell_width(appearance);
        let numbered = self.numbered;
        let mono = self.mono;
        let number_width = px(NUMBER_WIDTH);
        let column_count = self.columns.len() + usize::from(numbered);
        // The selection column: Checkbox's box at its glyph, in from the edge by the cell
        // inset, its whole cell the target, as the web's `dataTableCheckCell`. Between grid
        // lines it keeps the inset on both sides.
        let checks = navigation.as_ref().and_then(|nav| nav.checks.clone());
        let expand = navigation.as_ref().and_then(|nav| nav.expand.clone());
        let trailing = navigation.as_ref().and_then(|nav| nav.actions.clone());
        let gutters = usize::from(checks.is_some()) + usize::from(expand.is_some());
        let grid_check = self.dividers == TableDividers::Grid;
        let rule = palette.border_muted().gpui();
        let check_width = spacing.icon_size_md()
            + slots.cell.resolve_padding_x(appearance) * if grid_check { 2. } else { 1. };
        let check_height = |row: bool| match (row, self.dividers) {
            (true, TableDividers::None) => row_height,
            (true, _) => row_height - px(1.),
            (false, _) if summary => row_height,
            (false, _) => row_height + px(1.),
        };
        let (check_head, check_row) = (check_height(false), check_height(true));
        let head_slot = slots.head.clone();
        let check = navigation.as_ref().map(|nav| {
            let (owned, on_gesture) = (appearance.clone(), nav.on_gesture.clone());
            Rc::new(move |row: Option<usize>, name: String, state: CheckboxState, failure: Option<SharedString>| {
                let on_gesture = on_gesture.clone();
                let name = SharedString::from(match failure.as_ref().map(|reason| reason.as_ref()) {
                    None => name,
                    Some("") => format!("{name}, failed"),
                    Some(reason) => format!("{name}, failed: {reason}"),
                });
                let mut cell = div().w(check_width).flex_none();
                if row.is_none() {
                    // The band's edge rule runs under the checkbox too.
                    cell = head_slot.apply(div(), &owned).p(px(0.)).w(check_width).flex_none();
                }
                cell
                    .id("select")
                    .test_support()
                    .role(if row.is_some() { Role::Cell } else { Role::ColumnHeader })
                    .aria_column_index(0)
                    .aria_label(name.clone())
                    .h(if row.is_some() { check_row } else { check_head })
                    .when(grid_check, |cell| cell.flex().justify_center().border_r_1().border_color(rule))
                    .when_some(failure.clone().filter(|reason| !reason.is_empty()), |cell, reason| {
                        cell.tooltip(move |window, cx| Tooltip::new(reason.clone()).build(window, cx))
                    })
                    .child(
                        Checkbox::new(&owned, row.map_or(("check", usize::MAX), |row| ("check", row)), name.clone(), state)
                            .label_hidden(true)
                            .map(|check| if grid_check { check.cell(true) } else { check.cell_end() })
                            .when(failure.is_some(), |check| check.error(name))
                            .on_change(move |_, window, cx| {
                                on_gesture(row.map_or(GridGesture::CheckPage, GridGesture::Check), window, cx)
                            }),
                    )
            })
        });
        let check = check.filter(|_| checks.is_some());
        // The web's muted rule (ink at 8%): already translucent, so it takes no opacity on top.
        let rule = palette.border_muted().gpui();
        let grid_lines = self.dividers == TableDividers::Grid;
        // The column of the row's own controls takes its share of a wide table, as a text column does.
        let trailing_width = trailing.as_ref().map(|actions| {
            let inset = spacing.inset_sm() * 2.;
            let menu = if actions.menu { px(28.) } else { px(0.) };
            let width = actions.width.get().max(menu) + inset;
            ColumnWidth { min: width, max: width, inset }
        });
        // A gutter's cell of the heading band: empty, over the band's edge rule.
        let gutter_head = |name: SharedString, column: usize| {
            slots
                .head
                .apply(div(), appearance)
                .p(px(0.))
                .id(("gutter", column))
                .role(Role::ColumnHeader)
                .aria_column_index(column)
                .aria_label(name)
                .h(row_height + px(1.))
                .when(summary, |cell| cell.h(row_height))
        };
        let expand_head = expand.as_ref().map(|_| {
            gutter_head("Expand row".into(), gutters - 1)
                .w(px(EXPAND_WIDTH))
                .flex_none()
                .when(grid_check, |cell| cell.border_r_1().border_color(rule))
        });
        let trailing_head = trailing.as_ref().zip(trailing_width).map(|(actions, width)| {
            width.apply(gutter_head(actions.label.clone(), gutters + column_count))
        });
        let expand_cell = expand.clone().zip(navigation.as_ref()).map(|(expand, nav)| {
            let (owned, on_gesture) = (appearance.clone(), nav.on_gesture.clone());
            let gap = spacing.gap_sm();
            move |row: usize, number: usize| {
                let open = expand.rows[row];
                let name = format!("{} row {number}", if open { "Collapse" } else { "Expand" });
                let on_gesture = on_gesture.clone();
                let corner = crate::data::corner(&owned);
                div()
                    .id("expand")
                    .test_support()
                    .role(Role::Cell)
                    .w(px(EXPAND_WIDTH))
                    .h(check_row)
                    .flex()
                    .flex_none()
                    .items_center()
                    .px(gap)
                    .when(grid_check, |cell| cell.border_r_1().border_color(rule))
                    .child(
                        quiet(&owned, "toggle", name, None, move |window, cx| on_gesture(GridGesture::Expand(row), window, cx))
                            .aria_expanded(open)
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .max_h(check_row)
                            .rounded(corner)
                            .when(open, |button| button.text_color(owned.palette().ink.gpui()))
                            .child(Chevron::new(&owned, ("chevron", expand.keys[row]), open, Turn::Quarter, px(owned.caption_glyph().size))),
                    )
            }
        });
        let trailing_cell = trailing.clone().zip(trailing_width).zip(navigation.as_ref()).map(|((actions, width), nav)| {
            let (owned, on_gesture) = (appearance.with_control_size(ControlSize::Sm), nav.on_gesture.clone());
            let cursor = nav.cursor.filter(|_| nav.focused).and_then(|cursor| cursor.row);
            move |row: usize, number: usize, shown: bool| {
                let open = actions.open == Some(row);
                let shown = shown || open || !actions.on_hover || cursor == Some(row);
                let corner = crate::data::corner(&owned);
                let known = actions.width.clone();
                let content = actions.content.as_ref().map(|content| {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(owned.spatial().gap_sm())
                        .when(!shown, |controls| controls.opacity(0.).group_hover(ROW_GROUP, |style| style.opacity(1.)))
                        .child(content(row, &owned))
                });
                let menu = actions.menu.then(|| {
                    let place = Rc::new(Cell::new(Bounds::<Pixels>::default()));
                    let (seen, on_gesture) = (place.clone(), on_gesture.clone());
                    let name = format!("{} for row {number}", actions.menu_label);
                    let palette = owned.palette();
                    quiet(&owned, "menu", name, None, move |window, cx| {
                        on_gesture(GridGesture::RowMenu(row, place.get()), window, cx)
                    })
                    .aria_expanded(open)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(28.))
                    .max_h(check_row)
                    .rounded(corner)
                    .when(open, |button| button.bg(palette.selected.gpui()).text_color(palette.ink.gpui()))
                    .child(crate::IconName::Ellipsis.render(owned.spatial().icon_size_md()))
                    .on_prepaint(move |bounds, _, _| seen.set(bounds))
                });
                let cell = div()
                    .id("actions")
                    .test_support()
                    .role(Role::Cell)
                    .h(check_row)
                    .flex()
                    .items_center()
                    .justify_end()
                    .px(owned.spatial().inset_sm())
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(owned.spatial().gap_sm())
                            // The first frame finds out how wide the column is.
                            .when(actions.width.get() == px(0.), |controls| controls.opacity(0.))
                            .children(content)
                            .children(menu)
                            .on_prepaint(move |bounds, window, _| {
                                if bounds.size.width > known.get() {
                                    known.set(bounds.size.width);
                                    window.refresh();
                                }
                            }),
                    );
                width.apply(cell)
            }
        });
        let navigation = navigation.map(Rc::new);
        let grid = navigation.clone();
        let focus_color = appearance.workspace_colors().focus.gpui();
        // The row numbers are figures, at the end of their column, as the web's `#` column.
        let end_aligned: Rc<[bool]> = numbered
            .then_some(true)
            .into_iter()
            .chain((0..self.columns.len()).map(|i| self.end_aligned.get(i).copied().unwrap_or(false)))
            .collect();
        // A numeric column sits at the end with tabular figures, heading and cells alike.
        let numeric = SpecSlot {
            justify: Some(SpecJustify::End),
            numeric: Some(SpecNumeric::Tabular),
            ..SpecSlot::default()
        };
        let owned = appearance.clone();
        let minimum_width = if checks.is_some() { check_width } else { px(0.) }
            + if expand.is_some() { px(EXPAND_WIDTH) } else { px(0.) }
            + trailing_width.map_or(px(0.), |width| width.min)
            + match &widths {
            Some(widths) => widths.iter().map(|width| width.min).fold(px(0.), |sum, min| sum + min),
            None => {
                min_cell_width * self.columns.len() as f32
                    + if numbered { number_width } else { px(0.) }
            }
        };
        let measure = navigation.as_ref().and_then(|nav| nav.measure.clone());
        let edited = navigation.as_ref().and_then(|nav| nav.editor.as_ref()).map(|editor| editor.at);
        // A text value on one line ends in an ellipsis; its cell shows the whole value on hover.
        let tips = widths.is_some();
        let cell = move |slot: &SpecSlot,
                         index: usize,
                         row: Option<usize>,
                         role: Role,
                         label: SharedString,
                         content: AnyElement| {
            let position = GridPosition { row, column: index };
            let end = end_aligned.get(index).copied().unwrap_or(false);
            let styled = slot.apply(div().flex().items_center(), &owned);
            let styled = if end { numeric.apply(styled, &owned) } else { styled };
            styled
                .id(("cell", index))
                .test_support()
                .role(role)
                .aria_column_index(index + gutters)
                .aria_label(label.clone())
                .map(|cell| {
                    let number = index < usize::from(numbered);
                    match widths.as_ref().and_then(|widths| widths.get(index)) {
                        Some(width) => width.apply(cell),
                        None if number => cell.w(number_width).flex_none(),
                        None if summary && index == 0 && column_count > 1 => {
                            cell.w(relative(0.25)).flex_none()
                        }
                        None => cell.flex_1().min_w(min_cell_width),
                    }
                })
                .when(grid_lines && (index + 1 < column_count || trailing_width.is_some()), |cell| {
                    cell.border_r_1().border_color(rule)
                })
                .when(tips && !end && index >= usize::from(numbered), |cell| {
                    let tip = label.clone();
                    cell.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                })
                .overflow_hidden()
                .child({
                    let held = div().id("cell-content").test_support();
                    let own = measure.as_ref().filter(|_| row.is_some()).and_then(|measure| {
                        let column = index.checked_sub(usize::from(numbered))?;
                        Some((measure.columns.get(column).copied().flatten()?, measure.widths.clone()))
                    });
                    match own {
                        // The application's own content says how wide it is, and a control in it
                        // that took the press and the focus answers it instead of the cell.
                        Some((column, widths)) => held
                            .flex_none()
                            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                if window.default_prevented() {
                                    cx.stop_propagation();
                                }
                            })
                            .child(content)
                            .on_prepaint(move |bounds, window, _| {
                                let known = widths.borrow().get(&column).copied().unwrap_or_default();
                                if bounds.size.width > known {
                                    widths.borrow_mut().insert(column, bounds.size.width);
                                    window.refresh();
                                }
                            }),
                        None if edited == Some(position) => held.w_full().child(content),
                        None => held.min_w_0().max_w_full().child(content),
                    }
                })
                .when_some(grid.clone(), |cell, grid| {
                    let active = grid.cursor == Some(position);
                    cell.when(active, |cell| cell.aria_active_descendant())
                        .when(active && grid.focused, |cell| {
                            cell.bg(focus_color.opacity(0.15))
                                .border_color(focus_color)
                                .border_b_2()
                        })
                        .cursor_pointer()
                        .on_click(move |event, window, cx| {
                            grid.focus.focus(window, cx);
                            (grid.on_gesture)(
                                GridGesture::Click(position, event.click_count()),
                                window,
                                cx,
                            );
                        })
                })
        };
        let row_owned = appearance.clone();
        let row = move |id: ElementId, index, slot: Option<&SpecSlot>| {
            slot.map_or_else(div, |slot| slot.apply(div(), &row_owned))
                .id(id)
                .test_support()
                .role(Role::Row)
                .aria_row_index(index)
                .flex()
                .flex_none()
                .w_full()
                .h(row_height)
                .items_center()
        };
        // The web's collapsed borders draw a rule below its row: the heading band keeps
        // the full row height over its edge rule, and a ruled body row keeps its rule
        // within the row, so the last row, which has none, ends a pixel short.
        // A summary has no frame above its headings, so the web's collapsed rules fall on
        // half pixels the other way: the heading band keeps its rule within the row, and
        // the rows sit half a pixel below it, 40.5 at the table row. Chrome paints that
        // half pixel as a whole one above the first row's rule and another above the
        // frame's edge, and draws the rows' text on the pixel above, where these rows
        // keep it.
        // A frame without a caption has the same half pixels: one more under its last row.
        let rule_width = px(1.);
        let ruled = self.dividers != TableDividers::None;
        let heading_height = if summary { row_height } else { row_height + rule_width };
        // The headings read as an eyebrow: muted caption capitals on the sunken band, over
        // the edge rule. The accessible name keeps the column's own case.
        // Once a row has passed under the headings, they cast the scroll shadow,
        // as the web's sticky header does; at rest they draw none.
        let scrolled = match (&entries, &self.scroll) {
            (Some(entries), _) => {
                let top = -f32::from(entries.state.scroll_px_offset_for_scrollbar().y);
                crate::base::motion::scroll_progress(top, f32::from(row_height))
            }
            (None, Some(handle)) => {
                crate::base::motion::scroll_handle_progress(&handle.0.borrow().base_handle, row_height)
            }
            (None, None) => 0.,
        };
        // The rows paint after the headings, so the shadow is cast over them: a
        // strip at the top of the rows shows only what falls below the
        // headings' edge, as the web's box shadow under its sticky cells.
        let shade = crate::base::motion::scroll_shade(appearance, scrolled, row_height + rule_width);
        let header = row("column-headings".into(), 0, Some(&slots.header))
            .h(heading_height)
            .font_family(appearance.sans_family())
            .children(check.as_ref().zip(checks.as_ref()).map(|(check, checks)| {
                check(None, "Select all rows on page".into(), checks.page, None)
            }))
            .children(expand_head)
            .children(
                numbered
                    .then(|| SharedString::from("#"))
                    .into_iter()
                    .chain(self.columns.iter().cloned())
                    .enumerate()
                    .map(|(index, name)| {
                        let label = if summary { name.clone() } else { name.to_uppercase().into() };
                        let text = slots
                            .text
                            .apply(div(), appearance)
                            .when(mono, |text| text.font_family(appearance.mono_family()))
                            .child(label)
                            .into_any_element();
                        cell(&slots.head, index, None, Role::ColumnHeader, name, text)
                            .h(heading_height)
                    }),
            )
            .children(trailing_head);
        let canvas = palette.canvas.gpui();
        let stripe = appearance
            .system
            .tokens
            .measure_colors(appearance.scheme())
            .muted_surface
            .gpui()
            .opacity(0.22);
        let striped = self.striped;
        let dividers = self.dividers;
        let offset = self.offset;
        let hover = palette.hover.gpui();
        let selection = palette.selected.gpui();
        let failed = crate::base::feedback::colors(appearance, crate::base::Tone::Danger).surface.gpui();
        let selected_row = self.selected_row;
        let inspected = navigation.as_ref().and_then(|nav| nav.inspected_row);
        let row_hover = navigation.as_ref().and_then(|nav| nav.on_row_hover.clone());
        let arrivals = navigation.as_ref().map(|nav| nav.arrivals.clone()).unwrap_or_default();
        let receipts = navigation.as_ref().map(|nav| nav.receipts.clone()).unwrap_or_default();
        let wash = crate::base::feedback::colors(appearance, crate::base::Tone::Success).surface.gpui();
        let muted = palette.muted.gpui();
        let sunken = palette.sunken.gpui();
        let row_count = if placeholder.is_some() { 0 } else { self.rows.len() };
        let editor = navigation.as_ref().and_then(|nav| {
            let editor = nav.editor.as_ref()?;
            let (state, name) = (editor.state.clone(), editor.name.clone());
            let (back, on_gesture) = (nav.focus.clone(), nav.on_gesture.clone());
            Some((editor.at, move |a: &Appearance, size: ControlSize| CellEditor {
                a: a.clone(),
                state: state.clone(),
                name: name.clone(),
                size,
                back: back.clone(),
                on_gesture: on_gesture.clone(),
            }))
        });
        let row_menu = navigation
            .as_ref()
            .filter(|_| trailing.as_ref().is_some_and(|actions| actions.menu))
            .map(|nav| (nav.focus.clone(), nav.on_gesture.clone()));
        let rows = self.rows.clone();
        let row_appearance = appearance.with_control_size(crate::ControlSize::Sm);
        let panels = expand.clone();
        let on_gesture = navigation.as_ref().map(|nav| nav.on_gesture.clone());
        // A row's editor stands no taller than the row leaves it.
        let field_size = if row_height < appearance.spatial().control_height_sm() + px(4.) {
            ControlSize::Xs
        } else {
            ControlSize::Sm
        };
        let draw = {
            let slots = slots.clone();
            move |index: usize, end: bool| {
                    let number_cell = numbered.then(|| {
                        let number = SharedString::from((offset + index + 1).to_string());
                        let content = row_appearance
                            .text(TextRole::Body)
                            // A text role sets its own figures, over the cell's.
                            .font_features(crate::tabular_figures())
                            .when(mono, |text| text.font_family(row_appearance.mono_family()))
                            .child(number.clone())
                            .into_any_element();
                        cell(&slots.cell, 0, Some(index), Role::Cell, number, content)
                            .when(ruled, |cell| cell.h(row_height - rule_width))
                    });
                    let data_cells = rows[index].iter().enumerate().map(|(column, data)| {
                        let here = GridPosition { row: Some(index), column: column + usize::from(numbered) };
                        let content = match editor.as_ref().filter(|(at, _)| *at == here) {
                            Some((_, field)) => field(&row_appearance, field_size).into_any_element(),
                            None => (data.content)(&row_appearance),
                        };
                        cell(
                            &slots.cell,
                            column + usize::from(numbered),
                            Some(index),
                            Role::Cell,
                            data.label.clone(),
                            content,
                        )
                        .when_some(receipts.get(&(index, column)).copied(), |cell, strength| {
                            cell.bg(wash.opacity(strength))
                        })
                        .when(ruled, |cell| cell.h(row_height - rule_width))
                    });
                    // The frame closes the last row, as the web's `last:border-b-0`.
                    let rule = (dividers != TableDividers::None && !end).then_some(&slots.row);
                    let last = ruled && rule.is_none();
                    let failure = checks.as_ref().and_then(|checks| checks.failures.get(&index).cloned());
                    let checked = checks.as_ref().is_some_and(|checks| checks.rows[index]);
                    let selected = selected_row == Some(index) || checked;
                    let check_cell = check.as_ref().map(|check| {
                        let state = if checked { CheckboxState::Checked } else { CheckboxState::Unchecked };
                        check(Some(index), format!("Select row {}", offset + index + 1), state, failure.clone())
                    });
                    let opened = expand.as_ref().is_some_and(|expand| expand.rows[index]);
                    let number = offset + index + 1;
                    row(("result", index).into(), number, rule)
                        .group(ROW_GROUP)
                        .when(last, |row| row.h(row_height - rule_width))
                        .bg(if striped && (offset + index) % 2 == 1 {
                            stripe
                        } else {
                            canvas
                        })
                        .when(opened, |row| row.bg(canvas.blend(sunken.opacity(0.4))))
                        .when(selected, |row| {
                            row.bg(if failure.is_some() { failed } else { selection }).aria_selected(true)
                        })
                        .when(!selected, |row| {
                            row.when(inspected == Some(index), |row| row.bg(hover))
                                .when(!opened, |row| row.hover(|style| style.bg(hover)))
                        })
                        .when_some(row_menu.clone(), |row, (focus, on_gesture)| {
                            row.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                                focus.focus(window, cx);
                                let place = Bounds { origin: event.position, size: Default::default() };
                                on_gesture(GridGesture::RowMenu(index, place), window, cx);
                            })
                        })
                        .when_some(row_hover.clone(), |row, listener| {
                            row.on_hover(move |over, window, cx| listener(index, *over, window, cx))
                        })
                        .when_some(arrivals.get(&index).copied(), |row, frame| {
                            row.relative().top(frame.offset).opacity(frame.opacity)
                        })
                        .children(check_cell)
                        .children(expand_cell.as_ref().map(|cell| cell(index, number)))
                        .children(number_cell.into_iter().chain(data_cells))
                        .children(trailing_cell.as_ref().map(|cell| cell(index, number, selected || opened)))
            }
        };
        let last_rule = if ruled && row_count > 0 { rule_width } else { px(0.) };
        let body = match entries.filter(|_| placeholder.is_none()) {
            None => uniform_list("table-rows", row_count, move |range, _, _| {
                range.map(|index| draw(index, index + 1 == row_count)).collect()
            })
            // The list asks for all its rows, each one row high, as the web's table
            // does; a shorter host shrinks it and the rows scroll.
            .h(row_height * row_count as f32 - last_rule)
            .min_h_0()
            .w_full()
            .when_some(self.scroll.as_ref(), |list, handle| list.track_scroll(handle))
            .into_any_element(),
            Some(entries) => entries.render(appearance, row_height, ruled, panels, on_gesture, draw),
        };
        let caption = (self.caption && !summary).then(|| {
            slots.caption.apply_text(div(), appearance).child(self.label.clone())
        });
        let content = div()
            .flex()
            .flex_col()
            .min_w(minimum_width)
            .min_h_0()
            .w_full()
            .children(caption)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .w_full()
                    .child(header)
                    .when(summary, |rows| rows.child(div().flex_none().h(rule_width)))
                    .child(body)
                    .when((summary || (ruled && !self.caption)) && row_count > 0, |rows| {
                        rows.child(div().flex_none().h(rule_width))
                    })
                    .children(shade),
            )
            .map(|view| match placeholder {
                Some(placeholder) => view.child(placeholder),
                None if row_count == 0 => view.child(
                    appearance
                        .text(TextRole::Body)
                        .flex()
                        .justify_center()
                        .p(spacing.inset_md())
                        .text_color(muted)
                        .child(empty_message),
                ),
                None => view,
            });
        slots
            .frame
            .apply(div(), appearance)
            .id(self.id.clone())
            .role(if navigation.is_some() {
                Role::Grid
            } else {
                Role::Table
            })
            .aria_label(self.label.clone())
            .aria_row_count(self.total + 1)
            .aria_column_count(column_count + gutters + usize::from(trailing.is_some()))
            // The frame hugs its rows, as the web's does; a host shorter than them
            // shrinks it, and the rows scroll.
            .min_h_0()
            .min_w_0()
            .overflow_x_scroll()
            .child(content)
            .when_some(navigation, |table, nav| {
                table
                    .track_focus(&nav.focus.clone().tab_index(0).tab_stop(true))
                    .track_scroll(&nav.scroll)
                    .focus_visible(|style| style.border_color(focus_color))
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        // A control inside the table answers its own keys.
                        if !nav.focus.is_focused(window) {
                            return;
                        }
                        let modifiers = event.keystroke.modifiers;
                        let plain = !(modifiers.control || modifiers.alt || modifiers.platform);
                        let checks = nav.checks.as_ref().is_some_and(|checks| {
                            plain && (key == "x" || key == "escape" && checks.any)
                        });
                        let own = plain && (key == "e" && nav.expand.is_some() || key == "f2");
                        if checks || own || matches!(
                            key,
                            "left"
                                | "right"
                                | "up"
                                | "down"
                                | "home"
                                | "end"
                                | "enter"
                                | "space"
                                | "pageup"
                                | "pagedown"
                        ) {
                            cx.stop_propagation();
                            (nav.on_gesture)(
                                GridGesture::Key(
                                    key.to_owned().into(),
                                    event.keystroke.modifiers.control,
                                ),
                                window,
                                cx,
                            );
                        }
                    })
            })
    }
}

/// One row height per Density stop, the same one the web table uses.
pub fn table_row_height(a: &Appearance) -> gpui_kit::Pixels {
    a.spatial().table_row()
}
