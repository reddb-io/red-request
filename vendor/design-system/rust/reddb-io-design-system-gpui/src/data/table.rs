use super::table_edit::{Edits, is_control};
use super::table_menu::{TablePanel, corner};
use super::table_rows::{RowParts, TableActionsReveal, group_rows};
use super::table_selection::{DataTableSelection, Rows, Selection, SelectionView, TableBulkFailure};
use super::table_tools::{TableTools, ToolState, facet_chips};
use crate::base::{
    CollectionState, ContentStateKind, ControlSize, Pagination, SkeletonShape,
    parts::{Open, Request, destination},
};
use crate::base::motion::{Arrivals, Receipts};
use crate::table::{
    ColumnWidth, GridActions, GridChecks, GridEditor, GridEntries, GridEntry, GridExpand, GridGesture, GridListener,
    GridMeasure, GridNavigation, GridPosition, NUMBER_WIDTH, RowContent, RowHoverListener, TableDividers, min_cell_width,
};
use crate::{Appearance, Table, TableCell, TableError, TextRole};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement,
    ListAlignment, ListOffset, ListState, MouseButton, ParentElement, Pixels, ScrollHandle, ScrollStrategy,
    SharedString, Stateful, Styled, UniformListScrollHandle, Window, base::Align, div, point, px,
};
use gpui_kit::prelude::FluentBuilder as _;
use std::{cell::RefCell, cmp::Ordering, collections::HashMap, rc::Rc, time::Instant};

/// A DataTable row height, from the shared Spec (`data-table.spec.json`).
pub use crate::specs::data_table::Size as DataTableSize;

/// A display column. Its position in the model remains stable while it is hidden.
pub struct DataColumn {
    pub label: SharedString,
    key: SharedString,
    numeric: bool,
    editable: bool,
    sortable: bool,
    filterable: bool,
    sort_field: Option<SharedString>,
    filter_field: Option<SharedString>,
    filter_placeholder: SharedString,
}

impl DataColumn {
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            key: label.clone(),
            sort_field: None,
            filter_field: None,
            filter_placeholder: SharedString::default(),
            editable: false,
            sortable: true,
            filterable: true,
            label,
            numeric: false,
        }
    }

    /// Stable local key used in lists and as the default API field. Defaults to the label.
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = key.into();
        self
    }

    /// Enables edit requests when the view uses handle_event_with_edit.
    pub fn editable(mut self, enabled: bool) -> Self {
        self.editable = enabled;
        self
    }

    /// Enables sorting by clicking or activating the column header.
    pub fn sortable(mut self, enabled: bool) -> Self {
        self.sortable = enabled;
        self
    }

    /// Allows the owning view to apply a filter to this column.
    pub fn filterable(mut self, enabled: bool) -> Self {
        self.filterable = enabled;
        self
    }

    /// Stable field sent for remote sorting. Defaults to the column key.
    pub fn sort_field(mut self, field: impl Into<SharedString>) -> Self {
        self.sort_field = Some(field.into());
        self
    }

    /// Stable field sent for remote filters. Defaults to the column key.
    pub fn filter_field(mut self, field: impl Into<SharedString>) -> Self {
        self.filter_field = Some(field.into());
        self
    }

    /// Example query shown in this column's empty filter field.
    pub fn filter_placeholder(mut self, example: impl Into<SharedString>) -> Self {
        self.filter_placeholder = example.into();
        self
    }

    pub(super) fn filter_example(&self) -> SharedString {
        self.filter_placeholder.clone()
    }

    pub(super) fn key_name(&self) -> SharedString {
        self.key.clone()
    }

    /// Sorts values that parse as numbers by their numeric value, and sets the column at
    /// the end with tabular figures, as the web's `align: "end"` does.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Placement for the multi-select bulk action dock.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableBulkBarPosition {
    #[default]
    Inline,
    Floating,
}

/// Semantic tone for table and row menu actions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableActionTone {
    #[default]
    Default,
    Danger,
}

/// Portable action item shared between table-level dropdown menus and per-row context menus.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableActionItem {
    pub id: SharedString,
    pub label: SharedString,
    pub section: Option<SharedString>,
    pub shortcut: Option<SharedString>,
    pub tone: TableActionTone,
    pub href: Option<SharedString>,
    pub disabled: bool,
}

impl TableActionItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            section: None,
            shortcut: None,
            tone: TableActionTone::Default,
            href: None,
            disabled: false,
        }
    }

    pub fn section(mut self, section: impl Into<SharedString>) -> Self {
        self.section = Some(section.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn danger(mut self) -> Self {
        self.tone = TableActionTone::Danger;
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A keyboard or pointer interaction. Apply it to its originating table.
pub struct DataTableEvent(GridGesture);

impl DataTableEvent {
    /// The id of the bulk action the person chose, when this event is one. Start it with
    /// `begin_bulk` and report how it ended with `finish_bulk`.
    pub fn bulk_action(&self) -> Option<&str> {
        match &self.0 {
            GridGesture::Bulk(id) => Some(id),
            _ => None,
        }
    }

    /// The id of the table's own action the person chose, when this event is one.
    pub fn table_action(&self) -> Option<&str> {
        match &self.0 {
            GridGesture::TableAction(id) => Some(id),
            _ => None,
        }
    }

    /// The source row and the id of the action chosen in its menu, when this event is one.
    pub fn row_action(&self) -> Option<(usize, &str)> {
        match &self.0 {
            GridGesture::RowAction(row, id) => Some((*row, id)),
            _ => None,
        }
    }
}

/// What the person changed with the last event. Read the new value from the table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataTableChange {
    /// `search()`.
    Search,
    /// `filters()`.
    Filters,
    /// `active_facets()`.
    Facets,
    /// `sort()`.
    Sort,
    /// `page()`.
    Page,
    /// `visible_columns()`.
    Columns,
    /// `selection()`.
    Selection,
    /// `expanded_rows()`.
    Expanded,
    /// `changes()`.
    Edits,
}

/// Complete query the owning view can translate to its API and cache key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataTableQuery {
    /// One-based requested page.
    pub page: usize,
    pub page_size: usize,
    pub sort: Option<(SharedString, SortDirection)>,
    pub filters: Vec<(SharedString, String)>,
    /// What the search field asks for, over every column.
    pub search: String,
    /// The chosen values of each facet, by its column's filter field.
    pub facets: Vec<(SharedString, Vec<String>)>,
}

/// A requested edit, addressed within the rows supplied by the application.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataTableEdit {
    pub row: usize,
    pub column: usize,
}

/// A virtualized grid with column filtering, sorting, visibility
/// and an active cell. The caller owns data retrieval and filter field placement.
pub struct DataTable {
    id: ElementId,
    label: SharedString,
    columns: Vec<DataColumn>,
    pub(super) rows: Vec<Vec<SharedString>>,
    filters: Vec<String>,
    pub(super) facets: Vec<(usize, Vec<String>)>,
    search: String,
    column_order: Vec<usize>,
    visible_columns: Vec<usize>,
    // Event handlers share a projection until the next sort, filter or page change.
    visible_rows: Rc<Vec<usize>>,
    /// Every row the filters leave, in order, across pages.
    matching: Vec<usize>,
    /// Each row's key, by source index, kept while rows can be checked.
    keys: Vec<SharedString>,
    row_hover: Option<RowHoverListener>,
    inspected_row: Option<usize>,
    sort: Option<(usize, SortDirection)>,
    pub(super) group_by: Option<usize>,
    cursor: Option<GridPosition>,
    selected_row: Option<usize>,
    checks: Selection,
    pub(super) tools: ToolState,
    pub(super) parts: RowParts,
    pub(super) edits: Edits,
    pub(super) last_change: Option<DataTableChange>,
    request: Request,
    empty: Option<Rc<dyn Fn(&Appearance) -> AnyElement>>,
    numbered: bool,
    striped: bool,
    dividers: TableDividers,
    size: DataTableSize,
    summary: bool,
    /// Keeps the caption for assistive technology alone, as the web's `captionHidden`.
    caption_hidden: bool,
    /// Sets the headings and the cells in the Code family, as the web's `font-code`.
    mono: bool,
    row_href: Option<Rc<dyn Fn(usize) -> Option<SharedString>>>,
    primary: Option<usize>,
    /// Shared with the cells' links, which may be built first.
    on_open: Rc<RefCell<Option<Open>>>,
    page: usize,
    page_size: Option<usize>,
    server_total: Option<usize>,
    total: usize,
    focus: FocusHandle,
    vertical: UniformListScrollHandle,
    /// The lines of a body with panels or groups, and where it is scrolled to.
    lines: Rc<[GridEntry]>,
    list: ListState,
    line_heights: Rc<RefCell<HashMap<usize, Pixels>>>,
    horizontal: ScrollHandle,
    table: Table,
    /// The content widths the last render laid the columns out from.
    widths: RefCell<Option<Rc<[ColumnWidth]>>>,
    /// The column whose value names a row, as the web `rowKey`; else its index.
    row_key: Option<usize>,
    /// Rows that joined the page since the last rebuild, entering on the settle spring.
    arrivals: Arrivals<SharedString>,
    /// Cells that took a new value, by row key and source column: a write receipt.
    receipts: Receipts<(SharedString, usize)>,
}

impl DataTable {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        columns: Vec<DataColumn>,
        rows: Vec<Vec<SharedString>>,
        cx: &App,
    ) -> Result<Self, TableError> {
        validate_rows(&columns, &rows)?;
        let id = id.into();
        let label = label.into();
        let table = Table::new(
            id.clone(),
            label.clone(),
            columns.iter().map(|column| column.label.clone()),
            vec![],
        )?;
        let mut grid = Self {
            id,
            label,
            filters: vec![String::new(); columns.len()],
            facets: Vec::new(),
            search: String::new(),
            column_order: (0..columns.len()).collect(),
            visible_columns: (0..columns.len()).collect(),
            columns,
            rows,
            visible_rows: Rc::default(),
            matching: Vec::new(),
            keys: Vec::new(),
            row_hover: None,
            inspected_row: None,
            sort: None,
            group_by: None,
            cursor: None,
            selected_row: None,
            checks: Selection::default(),
            tools: ToolState::default(),
            parts: RowParts::default(),
            edits: Edits::default(),
            last_change: None,
            request: Request::new("Could not load rows."),
            empty: None,
            numbered: false,
            striped: false,
            dividers: TableDividers::Horizontal,
            size: DataTableSize::default(),
            summary: false,
            caption_hidden: false,
            mono: false,
            row_href: None,
            primary: None,
            on_open: Rc::default(),
            page: 1,
            page_size: None,
            server_total: None,
            total: 0,
            focus: cx.focus_handle(),
            vertical: UniformListScrollHandle::new(),
            lines: Rc::new([]),
            list: ListState::new(0, ListAlignment::Top, px(200.)),
            line_heights: Rc::default(),
            horizontal: ScrollHandle::new(),
            table,
            widths: RefCell::new(None),
            row_key: None,
            arrivals: Arrivals::default(),
            receipts: Receipts::default(),
        };
        grid.rebuild();
        Ok(grid)
    }

    /// Alternate the background of displayed body rows with a subtle tint. Disabled by default.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self.table = self.table.striped(striped);
        self
    }

    /// Controls horizontal/vertical divider visibility (`None`, `Horizontal`, `Grid`).
    pub fn dividers(mut self, dividers: TableDividers) -> Self {
        self.dividers = dividers;
        self.table = self.table.dividers(dividers);
        self
    }

    /// Row height on the Density row roles, from the shared Spec: `Xs` (row-xs) and `Sm`
    /// (row-sm) for a dense table beside a list or inspector, `Md` (the table row, the
    /// default) or `Lg` (control-2xl) for a roomy overview. The web's `size`.
    pub fn size(mut self, size: DataTableSize) -> Self {
        self.size = size;
        self.table = self.table.size(size);
        self
    }

    /// Changes the row height of a table already on screen.
    pub fn set_size(&mut self, size: DataTableSize) {
        self.size = size;
        self.table.set_size(size);
    }

    /// Keeps the caption for assistive technology alone, as the web's `captionHidden`,
    /// when a heading or a pane beside the table already names it.
    pub fn caption_hidden(mut self, hidden: bool) -> Self {
        self.caption_hidden = hidden;
        self.table = self.table.caption(!hidden);
        self
    }

    /// Sets the headings and the values in the Code family, as the web's `font-code` on
    /// the table, for a query result whose values are identifiers and figures.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self.rebuild();
        self
    }

    /// Sets the table inside a surrounding section, as the web's `summary`: no frame but the
    /// edge rule below the last row, and the headings on the section's surface in their own case.
    pub fn summary(mut self, summary: bool) -> Self {
        self.summary = summary;
        self.table = self.table.summary(summary);
        self
    }

    /// The height of one row at this size and Density.
    pub fn row_height(&self, a: &Appearance) -> gpui_kit::Pixels {
        self.table.row_height(a)
    }

    /// Configures inline vs floating bulk action dock placement.
    pub fn bulk_bar_position(mut self, position: TableBulkBarPosition) -> Self {
        self.checks.position = position;
        self
    }

    /// Returns the configured bulk action bar position.
    pub fn bulk_bar_placement(&self) -> TableBulkBarPosition {
        self.checks.position
    }

    /// Where the request that loads the rows stands, as the web's `state`: the rows' place
    /// shows the loading or the failure, and the toolbar that they are being read again.
    pub fn set_state(&mut self, state: CollectionState) {
        self.request.state = state;
    }

    /// The initial [`set_state`](Self::set_state).
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// What a failed request says when the state carries no message of its own.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    /// How many rows the loading table draws: 5 by default.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows;
        self
    }

    /// Offers to load again after a failure.
    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }

    /// The application's content for a table with no rows, in place of `render`'s message.
    /// The builder may run again on any frame.
    pub fn with_empty<E: IntoElement>(mut self, empty: impl Fn(&Appearance) -> E + 'static) -> Self {
        self.empty = Some(Rc::new(move |a| empty(a).into_any_element()));
        self
    }

    /// Follows a row's address or an action's. Without it the system opens the address.
    pub fn on_open(self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        *self.on_open.borrow_mut() = Some(Rc::new(open));
        self
    }

    /// The column whose value links to the row's address, by its key: the first one shown by
    /// default.
    pub fn with_primary_link(mut self, key: &str) -> Self {
        self.primary = self.columns.iter().position(|column| column.key.as_str() == key);
        self.rebuild();
        self
    }

    /// Attaches a detail-page URL resolver for each source row index. The primary column links
    /// to it, and a press anywhere on the row or Enter follows it. A cell that takes an edit, and
    /// a control a cell draws, keep their own press.
    pub fn with_row_href(
        mut self,
        resolver: impl Fn(usize) -> Option<SharedString> + 'static,
    ) -> Self {
        self.row_href = Some(Rc::new(resolver));
        self.rebuild();
        self
    }

    /// Resolves the dedicated page URL for `source_row`, when configured.
    pub fn row_href(&self, source_row: usize) -> Option<SharedString> {
        self.row_href.as_ref().and_then(|f| f(source_row))
    }

    /// Groups each page's rows by a source column index, under a heading that folds them.
    pub fn with_group_by(mut self, column: Option<usize>) -> Self {
        self.set_group_by(column);
        self
    }

    /// Updates the active grouping column.
    pub fn set_group_by(&mut self, column: Option<usize>) {
        self.group_by = column.filter(|&col| col < self.columns.len());
        self.rebuild();
    }

    /// Applies multi-value facet filtering on a column (AND across facets, OR within one facet).
    pub fn set_facet_filter(&mut self, column: usize, values: Vec<String>) {
        if column >= self.columns.len() {
            return;
        }
        self.facets.retain(|(col, _)| *col != column);
        if !values.is_empty() {
            self.facets.push((column, values));
        }
        self.forget_server_checks();
        self.page = 1;
        self.refresh_query();
    }

    /// Clears all active faceted filters.
    pub fn clear_facets(&mut self) {
        if !self.facets.is_empty() {
            self.facets.clear();
            self.forget_server_checks();
            self.page = 1;
            self.refresh_query();
        }
    }

    /// Adds the selection column, as the web's `selectionMode="multi"`: a checkbox on each
    /// row, one in the header for the page, and a bar over the table while rows are checked.
    /// X checks the active row and Escape clears. Name the rows with `with_row_key`, so a
    /// check stays on its record when the rows are replaced; without it, replacing clears.
    pub fn with_selection(mut self) -> Self {
        self.checks.enabled = true;
        self.rebuild();
        self
    }

    /// The bar's actions. The person's choice comes back through `DataTableEvent::bulk_action`.
    pub fn with_bulk_actions(mut self, actions: Vec<TableActionItem>) -> Self {
        self.checks.actions = actions;
        self
    }

    /// With server pages, once a page is all checked, offers every row that matches, pages
    /// not loaded included. The action must then run by `query()` when the selection says
    /// `all_matching`. Local rows always have the offer.
    pub fn with_select_all_matching(mut self) -> Self {
        self.checks.offer_all = true;
        self
    }

    fn row_set(&self) -> Rows<'_> {
        Rows {
            source: &self.keys,
            matching: &self.matching,
            page: &self.visible_rows,
            server_total: self.server_total,
        }
    }

    fn with_checks<R>(&mut self, change: impl FnOnce(&mut Selection, &Rows) -> R) -> R {
        let mut checks = std::mem::take(&mut self.checks);
        let result = change(&mut checks, &self.row_set());
        self.checks = checks;
        result
    }

    /// The table cannot tell which rows of a server result still match a new filter, so the
    /// checks made under the last one go.
    fn forget_server_checks(&mut self) {
        if self.server_total.is_some() {
            self.checks.clear();
        }
    }

    /// The checked rows as an action must read them: the ones the filters hide are apart.
    pub fn selection(&self) -> DataTableSelection {
        self.checks.view(&self.row_set()).selection
    }

    /// Checks a source row, or unchecks it.
    pub fn toggle_row_selected(&mut self, source_row: usize) {
        if let Some(key) = self.keys.get(source_row).cloned() {
            self.with_checks(|checks, rows| checks.toggle(key, rows));
        }
    }

    /// Checks the rest of the page, or clears a page that is all checked, as its header does.
    pub fn toggle_page_selected(&mut self) {
        self.with_checks(Selection::toggle_page);
    }

    /// Checks every row that matches the filters, on every page.
    pub fn select_all_matching(&mut self) {
        self.with_checks(Selection::check_matching);
    }

    /// Clears all checked rows, the ones the filters hide included.
    pub fn clear_selected_rows(&mut self) {
        self.checks.clear();
    }

    /// Starts an action over the selection and shows the bar working. `None` when nothing
    /// is checked or another action is under way.
    pub fn begin_bulk(&mut self) -> Option<DataTableSelection> {
        self.with_checks(Selection::begin)
    }

    /// Ends the action `begin_bulk` started. The rows it did are unchecked; the ones named
    /// here stay checked, marked and explained, ready for another try.
    pub fn finish_bulk(&mut self, failed: Vec<TableBulkFailure>) {
        self.checks.finish(failed);
    }

    /// Allows interactive sorting only on these local column keys.
    pub fn with_sortable_fields(mut self, keys: &[&str]) -> Self {
        for column in &mut self.columns {
            column.sortable = keys.contains(&column.key.as_str());
        }
        if self.sort.is_some_and(|(i, _)| !self.columns[i].sortable) {
            self.sort = None;
            self.page = 1;
            self.refresh_query();
        }
        self
    }

    /// Allows filters only on these local column keys.
    pub fn with_filterable_fields(mut self, keys: &[&str]) -> Self {
        let mut changed = false;
        for (column, filter) in self.columns.iter_mut().zip(&mut self.filters) {
            column.filterable = keys.contains(&column.key.as_str());
            if !column.filterable && !filter.is_empty() {
                filter.clear();
                changed = true;
            }
        }
        if changed {
            self.page = 1;
            self.refresh_query();
        }
        self
    }

    /// Displays the named columns first, then the remaining columns in source order.
    pub fn with_column_order(mut self, keys: &[&str]) -> Self {
        let active = self.active_column();
        let rank = |i: &usize| {
            keys.iter()
                .position(|&key| key == self.columns[*i].key.as_str())
                .map_or((keys.len(), *i), |rank| (rank, *i))
        };
        self.column_order.sort_by_key(rank);
        self.visible_columns.sort_by_key(rank);
        self.restore_active_column(active);
        self.rebuild();
        self
    }

    /// Names each row by this column's value, as the web `rowKey`, so rows added to
    /// the page are told apart from rows that stayed: they rise in on the motion
    /// level's settle spring, one stagger step apart, and a cell that takes a new
    /// value shows a write receipt. Without it a row is its index.
    pub fn with_row_key(mut self, key: &str) -> Self {
        if let Some(column) = self.columns.iter().position(|column| column.key.as_str() == key) {
            self.row_key = Some(column);
            self.arrivals.reset();
            self.receipts.reset();
            self.rebuild();
        }
        self
    }

    pub(super) fn key_of(&self, row: usize) -> SharedString {
        match self.row_key {
            Some(column) => self.rows[row][column].clone(),
            None => row.to_string().into(),
        }
    }

    /// Seeds the sort by local key. Server callers supply the matching first page.
    pub fn with_initial_sort(mut self, key: &str, direction: SortDirection) -> Self {
        if let Some(i) = self
            .columns
            .iter()
            .position(|column| column.key.as_str() == key && column.sortable)
        {
            self.sort = Some((i, direction));
            self.page = 1;
            self.rebuild();
        }
        self
    }

    /// Paginates after local filtering and sorting.
    pub fn with_page_size(mut self, size: usize) -> Self {
        self.page_size = Some(size.max(1));
        self.server_total = None;
        self.page = 1;
        self.rebuild();
        self
    }

    /// Treats the supplied rows as one page of an externally ordered result.
    pub fn with_server_pagination(mut self, size: usize, total: usize) -> Self {
        self.page_size = Some(size.max(1));
        self.server_total = Some(total);
        self.page = 1;
        self.rebuild();
        self
    }

    /// Returns the requested state when pagination is enabled.
    pub fn query(&self) -> Option<DataTableQuery> {
        Some(DataTableQuery {
            page: self.page,
            page_size: self.page_size?,
            sort: self.sort.map(|(i, dir)| {
                let column = &self.columns[i];
                (
                    column.sort_field.as_ref().unwrap_or(&column.key).clone(),
                    dir,
                )
            }),
            filters: self
                .columns
                .iter()
                .zip(&self.filters)
                .filter(|(_, value)| !value.is_empty())
                .map(|(column, value)| {
                    (
                        column.filter_field.as_ref().unwrap_or(&column.key).clone(),
                        value.clone(),
                    )
                })
                .collect(),
            search: self.search.clone(),
            facets: self
                .facets
                .iter()
                .map(|(column, values)| {
                    let column = &self.columns[*column];
                    (column.filter_field.as_ref().unwrap_or(&column.key).clone(), values.clone())
                })
                .collect(),
        })
    }

    /// The page shown, from one.
    pub fn page(&self) -> usize {
        self.page
    }

    /// What the last event changed, for the application to load or to keep.
    pub fn last_change(&self) -> Option<DataTableChange> {
        self.last_change
    }

    fn page_count(&self) -> usize {
        self.page_size
            .map_or(1, |size| self.total.div_ceil(size).max(1))
    }

    /// Requests a page within the known result count.
    pub fn set_page(&mut self, page: usize) {
        let page = page.clamp(1, self.page_count());
        if page != self.page {
            self.page = page;
            self.cursor = None;
            self.refresh_query();
        }
    }

    fn refresh_query(&mut self) {
        if self.server_total.is_some() {
            self.rows.clear();
            self.selected_row = None;
            self.inspected_row = None;
        }
        self.rebuild();
        self.scroll_to_top();
    }

    fn scroll_to_top(&self) {
        self.vertical.scroll_to_item_strict(0, ScrollStrategy::Top);
        self.list.scroll_to(ListOffset::default());
    }

    /// Applies only responses matching the current query. If the total shrinks past
    /// the requested page, returns false and exposes the corrected page via query().
    pub fn apply_server_page(
        &mut self,
        query: &DataTableQuery,
        rows: Vec<Vec<SharedString>>,
        total: usize,
    ) -> Result<bool, TableError> {
        if self.server_total.is_none() || self.query().as_ref() != Some(query) {
            return Ok(false);
        }
        validate_rows(&self.columns, &rows)?;
        self.server_total = Some(total);
        self.total = total;
        if self.page > self.page_count() {
            self.set_page(self.page_count());
            return Ok(false);
        }
        self.replace_rows(rows)?;
        Ok(true)
    }

    pub fn with_row_numbers(mut self) -> Self {
        self.numbered = true;
        self.rebuild();
        self
    }

    pub fn columns(&self) -> &[DataColumn] {
        &self.columns
    }
    pub fn visible_columns(&self) -> &[usize] {
        &self.visible_columns
    }
    pub fn visible_rows(&self) -> &[usize] {
        &self.visible_rows
    }
    pub fn sort(&self) -> Option<(usize, SortDirection)> {
        self.sort
    }

    pub(super) fn source_rows(&self) -> &[Vec<SharedString>] {
        &self.rows
    }

    /// The rows that pass the search and filters, on every page: the count a result reports.
    pub(super) fn matching_rows(&self) -> usize {
        self.total
    }

    pub(super) fn active_row(&self) -> Option<usize> {
        self.visible_rows.get(self.cursor?.row?).copied()
    }

    pub(super) fn select_source_row(&mut self, source: usize) -> bool {
        let Some(row) = self.visible_rows.iter().position(|&index| index == source) else {
            return false;
        };
        let column = self
            .cursor
            .map_or(usize::from(self.numbered), |cursor| cursor.column);
        self.cursor = Some(GridPosition {
            row: Some(row),
            column,
        });
        self.reveal_row();
        true
    }

    /// Keeps the rows that say `search` in any column. The field of `with_search` calls it as
    /// the person types; to change what the field says too, write in `search_state`.
    pub fn set_search(&mut self, search: &str) {
        let search = search.trim();
        if self.search != search {
            self.search = search.to_owned();
            self.forget_server_checks();
            self.page = 1;
            self.refresh_query();
            self.reveal_row();
        }
    }

    /// What the search asks for.
    pub fn search(&self) -> &str {
        &self.search
    }

    /// The filter of each source column, blank where there is none.
    pub fn filters(&self) -> &[String] {
        &self.filters
    }

    /// Returns the source row and source column of the active data cell.
    pub fn active_cell(&self) -> Option<(usize, usize)> {
        let cursor = self.cursor?;
        let column = cursor.column.checked_sub(usize::from(self.numbered))?;
        Some((
            *self.visible_rows.get(cursor.row?)?,
            *self.visible_columns.get(column)?,
        ))
    }

    /// Report pointer entry and exit by source row, regardless of visual order or page.
    /// This does not activate a row, select it or change the keyboard cursor.
    pub fn on_row_hover(
        mut self,
        listener: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.row_hover = Some(Rc::new(listener));
        self
    }

    /// Mirror a transient reading from another view, separately from persistent selection.
    /// Reapply by stable record identity after replacing the rows.
    pub fn set_inspected_row(&mut self, row: Option<usize>) {
        self.inspected_row = row.filter(|&index| index < self.rows.len());
    }

    /// Highlights a source row, preserving its selection through local sorting and paging.
    /// Applications with stable record IDs can reapply selection after replacing rows.
    pub fn set_selected_row(&mut self, row: Option<usize>) {
        self.selected_row = row.filter(|&index| index < self.rows.len());
        self.table
            .set_selected_row(self.selected_row.and_then(|index| {
                self.visible_rows
                    .iter()
                    .position(|&visible| visible == index)
            }));
    }

    pub fn replace_rows(&mut self, rows: Vec<Vec<SharedString>>) -> Result<(), TableError> {
        validate_rows(&self.columns, &rows)?;
        self.selected_row = None;
        self.inspected_row = None;
        // Without a key a row is its index, which now names another record.
        if self.row_key.is_none() {
            self.checks.clear();
        }
        self.rows = rows;
        self.cursor = None;
        // Its actions were the ones of the row it opened on.
        self.parts.open = None;
        self.parts.drawn_at.set(None);
        self.rebuild();
        self.scroll_to_top();
        Ok(())
    }

    pub fn set_filter(&mut self, column: usize, filter: &str) {
        if !self
            .columns
            .get(column)
            .is_some_and(|column| column.filterable)
        {
            return;
        }
        if let Some(current) = self.filters.get_mut(column) {
            let filter = if self.server_total.is_some() {
                filter.trim().to_owned()
            } else {
                filter.trim().to_lowercase()
            };
            if *current != filter {
                *current = filter;
                self.forget_server_checks();
                self.page = 1;
                self.refresh_query();
                self.reveal_row();
            }
        }
    }

    /// Returns false when the column is absent or is the only visible one.
    pub fn set_column_visible(&mut self, column: usize, visible: bool) -> bool {
        if column >= self.columns.len() {
            return false;
        }
        let active = self.active_column();
        match self
            .visible_columns
            .iter()
            .position(|&visible| visible == column)
        {
            Some(index) if !visible && self.visible_columns.len() > 1 => {
                self.visible_columns.remove(index);
            }
            Some(_) if !visible => return false,
            None if visible => {
                let index = self
                    .column_order
                    .iter()
                    .take_while(|&&i| i != column)
                    .filter(|i| self.visible_columns.contains(i))
                    .count();
                self.visible_columns.insert(index, column);
            }
            _ => return true,
        }
        self.restore_active_column(active);
        self.rebuild();
        self.reveal_row();
        true
    }

    fn active_column(&self) -> Option<usize> {
        let index = self
            .cursor?
            .column
            .checked_sub(usize::from(self.numbered))?;
        self.visible_columns.get(index).copied()
    }

    fn restore_active_column(&mut self, active: Option<usize>) {
        if let (Some(active), Some(cursor)) = (active, &mut self.cursor) {
            let numbered = usize::from(self.numbered);
            let fallback = (cursor.column - numbered).min(self.visible_columns.len() - 1);
            cursor.column = numbered
                + self
                    .visible_columns
                    .iter()
                    .position(|&i| i == active)
                    .unwrap_or(fallback);
        }
    }

    /// Draws the grid in `a`'s region. Rows that arrive move on `a`'s motion
    /// level: pass `appearance.for_app(cx)` so the platform's reduced motion holds.
    pub fn render(
        &self,
        a: &Appearance,
        empty: impl Into<SharedString>,
        window: &Window,
        on_event: impl Fn(DataTableEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let focused = self.focus.is_focused(window);
        self.parts.forget_widths(a);
        let on_event = Rc::new(on_event);
        let grid_event = on_event.clone();
        // A summary keeps its section's column rules; a grid sizes its columns to their
        // content, as the browser's automatic table layout does.
        let checks = self.checks.enabled.then(|| self.checks.view(&self.row_set()));
        let checked_rows: Vec<bool> = checks.as_ref().map_or_else(Vec::new, |view| {
            let all = view.selection.all_matching;
            let rows: std::collections::HashSet<usize> = view.selection.rows.iter().copied().collect();
            self.visible_rows.iter().map(|row| all || rows.contains(row)).collect()
        });
        let widths = (!self.summary).then(|| {
            let linked = self.row_href.as_ref().and_then(|_| self.visible_columns.iter().position(|&i| i == self.primary_column()));
            self.table.column_widths(a, window, &self.drawn_widths(), linked)
        });
        self.widths.replace(widths.clone());
        // Rows that joined the page rise in on the settle spring, as the web's
        // `data-row-arriving`; the uniform list draws only those in view.
        let arriving = self.arrivals.frames(a, Instant::now());
        let arrivals: HashMap<usize, _> = self
            .visible_rows
            .iter()
            .enumerate()
            .filter_map(|(index, &row)| arriving.get(&self.key_of(row)).map(|frame| (index, *frame)))
            .collect();
        // A cell that took a new value holds the success wash, then fades it on
        // the gentle spring, as the web's `data-cell-receipt`; calm clears it at once.
        let washes = self.receipts.frames(a, Instant::now());
        let receipts: HashMap<(usize, usize), f32> = if washes.is_empty() {
            HashMap::new()
        } else {
            self.visible_rows
                .iter()
                .enumerate()
                .flat_map(|(index, &row)| {
                    let key = self.key_of(row);
                    let washes = &washes;
                    self.visible_columns.iter().enumerate().filter_map(move |(position, &column)| {
                        washes.get(&(key.clone(), column)).map(|wash| ((index, position), *wash))
                    })
                })
                .collect()
        };
        if !arrivals.is_empty() || !receipts.is_empty() {
            window.request_animation_frame();
        }
        let cursor = self.cursor.unwrap_or(GridPosition {
            row: (!self.visible_rows.is_empty()).then_some(0),
            column: usize::from(self.numbered),
        });
        let opens = self.editor_opener();
        let editable = self.editable_cell();
        let follow = self.follower();
        let address = self.row_href.clone().map(|href| (href, self.visible_rows.clone(), follow.clone()));
        let editing = self.edits.at.as_ref().and(self.edits.field.clone());
        let on_gesture: GridListener = Rc::new(move |gesture, window, cx| {
            // Whatever the person does next keeps the text they were writing, before the field
            // serves another cell.
            if let Some(field) = editing.as_ref().filter(|_| !matches!(gesture, GridGesture::Commit(_) | GridGesture::Cancel)) {
                let text = field.read(cx).value().to_string();
                grid_event(DataTableEvent(GridGesture::Commit(text)), window, cx);
            }
            let at = match &gesture {
                GridGesture::Click(at, 2) => Some(*at),
                GridGesture::Key(key, _) if matches!(key.as_str(), "enter" | "f2") => Some(cursor),
                _ => None,
            };
            if let Some(at) = at.filter(|at| opens(*at, window, cx)) {
                return grid_event(DataTableEvent(GridGesture::Edit(at)), window, cx);
            }
            let pressed = matches!(&gesture, GridGesture::Click(..));
            let line = match &gesture {
                GridGesture::Key(key, _) if key.as_str() == "enter" => cursor.row,
                GridGesture::Click(at, 1) if editable(*at).is_none() => at.row,
                _ => None,
            };
            if let Some((href, rows, follow)) = address.as_ref()
                && let Some(href) = line.and_then(|line| rows.get(line)).and_then(|&row| href(row))
            {
                // The cursor stands on the row that was pressed when the person comes back.
                if pressed {
                    grid_event(DataTableEvent(gesture), window, cx);
                }
                return follow(&href, window, cx);
            }
            grid_event(DataTableEvent(gesture), window, cx)
        });
        let bar = checks
            .as_ref()
            .and_then(|view| self.checks.bar(a, &self.id, view, &on_gesture, window));
        let tools = self.toolbar(a, &on_gesture, &follow);
        let chips = facet_chips(a, &self.id, &tools.facets, &on_gesture);
        let row_menu = self.row_menu(a, &on_gesture, &follow);
        let stale = self.request.stale(a, &self.id, self.rows.len());
        let grid = self.table.render_grid(
            a,
            empty.into(),
            Some(GridNavigation {
                inspected_row: self
                    .inspected_row
                    .and_then(|source| self.visible_rows.iter().position(|&row| row == source)),
                on_row_hover: self.row_hover.as_ref().map(|listener| {
                    let listener = listener.clone();
                    let rows = self.visible_rows.clone();
                    Rc::new(
                        move |index: usize, over: bool, window: &mut Window, cx: &mut App| {
                            listener(rows[index], over, window, cx);
                        },
                    ) as RowHoverListener
                }),
                focus: self.focus.clone(),
                scroll: self.horizontal.clone(),
                cursor: Some(cursor),
                focused,
                entries: (self.group_by.is_some() || self.parts.panel.is_some()).then(|| GridEntries {
                    items: self.lines.clone(),
                    state: self.list.clone(),
                    heights: self.line_heights.clone(),
                }),
                expand: self.parts.panel.as_ref().map(|panel| {
                    Rc::new(GridExpand {
                        rows: self.visible_rows.iter().map(|&row| self.is_expanded(row)).collect(),
                        keys: self.visible_rows.clone(),
                        panel: self.by_display(panel),
                    })
                }),
                actions: self.grid_actions(),
                editor: self.grid_editor(),
                measure: (!self.parts.cells.is_empty()).then(|| GridMeasure {
                    columns: self.visible_columns.iter().map(|&i| self.parts.cells.contains_key(&i).then_some(i)).collect(),
                    widths: self.parts.widths.clone(),
                }),
                placeholder: self.placeholder(a),
                on_gesture,
                checks: checks.map(|view| self.grid_checks(view, checked_rows)),
                arrivals: Rc::new(arrivals),
                receipts: Rc::new(receipts),
            }),
            widths,
        );
        let paged = self.page_size.is_some() && self.page_count() > 1;
        if !paged && bar.is_none() && tools.is_empty() && chips.is_none() && row_menu.is_none() && stale.is_none() {
            return grid;
        }
        let above = |part: AnyElement| div().flex_none().pb(a.spatial().layout_gap_sm()).child(part);
        let pager = paged.then(|| Pagination::new(
            a,
            (self.id.clone(), "pages"),
            format!("{} pages", self.label),
            self.page,
            self.page_count(),
        )
        // The web's `paginationWindow`: five pages around the current one.
        .pages({
            let first = self.page.saturating_sub(2).clamp(1, self.page_count().saturating_sub(4).max(1));
            first..=(first + 4).min(self.page_count())
        })
        .step_labels("Previous", "Next")
        .status(format!("Page {} of {}", self.page, self.page_count()))
        .on_change(move |page, window, cx| {
            on_event(DataTableEvent(GridGesture::Page(page)), window, cx)
        }));
        div()
            .id((self.id.clone(), "paged"))
            .w_full()
            .flex()
            .flex_col()
            .min_h_0()
            .children((!tools.is_empty()).then(|| above(tools.into_any_element())))
            .children(chips.map(|chips| above(chips.into_any_element())))
            .children(bar.map(|bar| match self.checks.position {
                TableBulkBarPosition::Inline => above(bar.into_any_element()),
                TableBulkBarPosition::Floating => div().flex_none().child(bar),
            }))
            .children(stale.map(|stale| above(stale.into_any_element())))
            .child(grid)
            .children(row_menu)
            .children(pager.map(|pager| {
                div().flex_none().flex().justify_end().pt(a.spatial().layout_gap_sm()).child(pager)
            }))
    }

    fn toolbar(&self, a: &Appearance, on_gesture: &GridListener, follow: &Open) -> TableTools {
        let (choose, follow) = (on_gesture.clone(), follow.clone());
        let fields = self.tools.filters.iter().enumerate().filter(|(column, _)| self.columns[*column].filterable);
        let refreshing = self.request.refreshing(self.rows.len());
        TableTools {
            a: a.clone(),
            id: self.id.clone(),
            caption: self.label.clone(),
            search: self.tools.search.clone(),
            facets: self.facet_views(),
            filters: fields.map(|(column, state)| (column, self.columns[column].label.clone(), state.clone())).collect(),
            columns: self.tools.picker.then(|| {
                let columns = self.column_order.iter();
                columns.map(|&i| (i, self.columns[i].label.clone(), self.visible_columns.contains(&i))).collect()
            }),
            actions: self.tools.actions.clone(),
            actions_label: self.tools.actions_label.clone(),
            extra: self.tools.extra.as_ref().map(|extra| extra(&a.with_control_size(ControlSize::Md))),
            refreshing: refreshing.then(|| self.request.refreshing.clone()),
            open: self.tools.open,
            on_gesture: on_gesture.clone(),
            on_choose: Rc::new(move |item, window, cx| {
                choose(GridGesture::TableAction(item.id.clone()), window, cx);
                if let Some(href) = &item.href {
                    follow(href, window, cx);
                }
            }),
        }
    }

    /// Where a column's place on the grid comes from among the columns the application gave.
    pub(super) fn source_column(&self, place: usize) -> Option<usize> {
        self.visible_columns.get(place.checked_sub(self.first_column())?).copied()
    }

    /// The place of the first data column.
    pub(super) fn first_column(&self) -> usize {
        usize::from(self.numbered)
    }

    /// The column that links to the row's address.
    fn primary_column(&self) -> usize {
        self.primary.filter(|column| self.visible_columns.contains(column)).unwrap_or(self.visible_columns[0])
    }

    /// A builder of a source row, for the row's place on the page.
    fn by_display(&self, content: &RowContent) -> RowContent {
        let (rows, content) = (self.visible_rows.clone(), content.clone());
        Rc::new(move |row, a| content(rows[row], a))
    }

    fn grid_actions(&self) -> Option<Rc<GridActions>> {
        let parts = &self.parts;
        (parts.actions.is_some() || parts.menu.is_some()).then(|| {
            let open = parts.open.as_ref();
            Rc::new(GridActions {
                content: parts.actions.as_ref().map(|actions| self.by_display(actions)),
                menu: parts.menu.is_some(),
                label: parts.actions_label.clone(),
                menu_label: parts.menu_label.clone(),
                on_hover: parts.reveal == TableActionsReveal::Hover,
                open: open.and_then(|(key, _)| self.visible_rows.iter().position(|&row| self.key_of(row) == *key)),
                width: parts.width.clone(),
            })
        })
    }

    fn grid_editor(&self) -> Option<GridEditor> {
        let (at, state) = self.edited().zip(self.edits.field.clone())?;
        let heading = &self.columns[self.source_column(at.column)?].label;
        let row = (self.page - 1) * self.page_size.unwrap_or(0) + at.row? + 1;
        Some(GridEditor { at, state, name: format!("Edit {heading} for row {row}").into() })
    }

    /// Follows an address by the application, or by the system without it.
    fn follower(&self) -> Open {
        let on_open = self.on_open.clone();
        Rc::new(move |href, window, cx| {
            let open = on_open.borrow().clone();
            match open {
                Some(open) => open(href, window, cx),
                None => cx.open_url(href),
            }
        })
    }

    /// The shown row and column of a cell that takes an edit.
    fn editable_cell(&self) -> impl Fn(GridPosition) -> Option<(usize, usize)> + 'static {
        let (rows, first) = (self.visible_rows.clone(), self.first_column());
        let columns: Vec<(usize, bool)> = self.visible_columns.iter().map(|&i| (i, self.columns[i].editable)).collect();
        let allowed = self.edits.allowed.clone();
        move |at| {
            let (row, column) = at.row.zip(at.column.checked_sub(first))?;
            let (&source, &(place, editable)) = rows.get(row).zip(columns.get(column))?;
            (editable && allowed.as_ref().is_none_or(|allowed| allowed(source, place))).then_some((row, column))
        }
    }

    /// Opens the staged editor on a cell that takes one: the field gets the text and the focus.
    fn editor_opener(&self) -> impl Fn(GridPosition, &mut Window, &mut App) -> bool + 'static {
        let (field, editable) = (self.edits.field.clone(), self.editable_cell());
        let texts = self.table.labels();
        move |at, window, cx| {
            let Some(field) = &field else { return false };
            let Some((row, column)) = editable(at) else { return false };
            let text = texts(row, column);
            field.update(cx, |field, cx| {
                field.set_value(text, window, cx);
                field.focus(window, cx);
                field.select_all(window, cx);
            });
            true
        }
    }

    /// The menu of the row that has it open.
    fn row_menu(&self, a: &Appearance, on_gesture: &GridListener, follow: &Open) -> Option<TablePanel> {
        let (key, place) = self.parts.open.clone()?;
        let row = self.visible_rows.iter().copied().find(|&row| self.key_of(row) == key)?;
        let items = self.parts.menu.as_ref()?(row);
        let (close, choose, follow) = (on_gesture.clone(), on_gesture.clone(), follow.clone());
        (!items.is_empty()).then(|| {
            TablePanel::actions(
                a,
                (self.id.clone(), "row-menu"),
                self.parts.menu_label.clone(),
                place,
                items,
                Rc::new(move |window, cx| close(GridGesture::CloseRowMenu, window, cx)),
                Rc::new(move |item, window, cx| {
                    choose(GridGesture::RowAction(row, item.id.clone()), window, cx);
                    if let Some(href) = &item.href {
                        follow(href, window, cx);
                    }
                }),
            )
            .align(if is_control(&place) { Align::End } else { Align::Start })
            .radius(a.radius())
        })
    }

    /// What stands where the rows would: the loading, the failure or the application's own
    /// words for no rows.
    fn placeholder(&self, a: &Appearance) -> Option<AnyElement> {
        let count = self.rows.len();
        if let Some(ContentStateKind::Loading | ContentStateKind::Error(_)) = self.request.state.view(count).placeholder {
            let content = self.request.placeholder(a, &self.id, "", count)?;
            let columns = self.visible_columns.len().clamp(1, 12);
            let content = content.label(self.label.clone()).shape(SkeletonShape::Table).columns(columns);
            return Some(div().p(a.spatial().inset_sm()).child(content).into_any_element());
        }
        let empty = self.empty.as_ref().filter(|_| self.visible_rows.is_empty())?;
        let line = a.text(TextRole::Body).flex().justify_center().p(a.spatial().inset_md());
        Some(line.text_color(a.palette().muted.gpui()).child(empty(a)).into_any_element())
    }

    /// The widest cell drawn so far of each column the application draws, by its place.
    fn drawn_widths(&self) -> HashMap<usize, Pixels> {
        let known = self.parts.widths.borrow();
        let columns = self.visible_columns.iter().enumerate();
        columns
            .filter_map(|(place, column)| Some((place, *known.get(column)?)))
            .collect()
    }

    fn grid_checks(&self, view: SelectionView, rows: Vec<bool>) -> Rc<GridChecks> {
        let failures = self
            .visible_rows
            .iter()
            .enumerate()
            .filter_map(|(index, &row)| view.failures.get(&self.keys[row]).map(|reason| (index, reason.clone())))
            .collect();
        Rc::new(GridChecks { page: view.page, rows, failures, any: !self.checks.is_empty() })
    }

    /// Applies navigation and returns an edit request on Enter or double click when
    /// the source column is editable. The owning view supplies the editor and saves changes.
    pub fn handle_event_with_edit(
        &mut self,
        event: DataTableEvent,
        a: &Appearance,
    ) -> Option<DataTableEdit> {
        let edit = match &event.0 {
            GridGesture::Click(_, 2) => true,
            GridGesture::Key(key, _) => key.as_str() == "enter",
            _ => false,
        };
        self.handle_event(event, a);
        let (row, column) = self.active_cell()?;
        (edit && self.columns[column].editable).then_some(DataTableEdit { row, column })
    }

    /// Handles navigation and returns the activated source row for a read-only
    /// table. Paging, sorting and cursor movement alone never activate a row.
    pub fn handle_event_with_activation(
        &mut self,
        event: DataTableEvent,
        a: &Appearance,
    ) -> Option<usize> {
        let activate = match &event.0 {
            GridGesture::Click(position, 1) => position.row.is_some(),
            GridGesture::Key(key, _) => matches!(key.as_str(), "enter" | "space"),
            _ => false,
        };
        self.handle_event(event, a);
        if activate {
            self.active_cell().map(|(row, _)| row)
        } else {
            None
        }
    }

    /// Updates the local view and reveals the newly active cell.
    pub fn handle_event(&mut self, event: DataTableEvent, a: &Appearance) {
        self.last_change = None;
        let first = usize::from(self.numbered);
        let last_column = self.visible_columns.len() + first - 1;
        let last_row = self.visible_rows.len().checked_sub(1);
        let initial = GridPosition {
            row: last_row.map(|_| 0),
            column: first,
        };
        let mut cursor = self.cursor.unwrap_or(initial);
        let mut sort = false;
        match event.0 {
            GridGesture::Page(page) => {
                self.set_page(page);
                self.last_change = Some(DataTableChange::Page);
                return;
            }
            GridGesture::Check(index) => {
                if let Some(source) = self.visible_rows.get(index).copied() {
                    self.toggle_row_selected(source);
                }
                self.last_change = Some(DataTableChange::Selection);
                return;
            }
            GridGesture::CheckPage => {
                self.toggle_page_selected();
                self.last_change = Some(DataTableChange::Selection);
                return;
            }
            GridGesture::CheckMatching => {
                self.select_all_matching();
                self.last_change = Some(DataTableChange::Selection);
                return;
            }
            GridGesture::ClearChecks => {
                self.clear_selected_rows();
                self.last_change = Some(DataTableChange::Selection);
                return;
            }
            // The view runs it: `DataTableEvent::bulk_action`.
            GridGesture::Bulk(_) => return,
            GridGesture::Open(tool) => {
                self.parts.open = None;
                self.tools.open = (self.tools.open != Some(tool)).then_some(tool);
                return;
            }
            GridGesture::Close(tool) => {
                self.tools.open = self.tools.open.filter(|open| *open != tool);
                return;
            }
            GridGesture::Search(text) => {
                if self.search != text.trim() {
                    self.set_search(&text);
                    self.last_change = Some(DataTableChange::Search);
                }
                return;
            }
            GridGesture::Filter(column, text) => {
                let before = self.filters.clone();
                self.set_filter(column, &text);
                if before != self.filters {
                    self.last_change = Some(DataTableChange::Filters);
                }
                return;
            }
            GridGesture::Facet(column, value) => return self.toggle_facet(column, value),
            GridGesture::ClearFacets => {
                self.clear_facets();
                self.last_change = Some(DataTableChange::Facets);
                return;
            }
            GridGesture::Column(column) => {
                self.set_column_visible(column, !self.visible_columns.contains(&column));
                self.last_change = Some(DataTableChange::Columns);
                return;
            }
            // The view runs them: `DataTableEvent::table_action` and `row_action`.
            GridGesture::TableAction(_) => {
                self.tools.open = None;
                return;
            }
            GridGesture::RowAction(..) | GridGesture::CloseRowMenu => {
                self.parts.open = None;
                return;
            }
            GridGesture::RowMenu(index, place) => {
                self.tools.open = None;
                let key = self.visible_rows.get(index).map(|&row| self.key_of(row));
                let shown = self.parts.open.take().map(|(key, _)| key);
                // A second press on the row's control closes its menu.
                self.parts.open = key.filter(|key| !is_control(&place) || shown.as_ref() != Some(key)).map(|key| (key, place));
                return;
            }
            GridGesture::Expand(index) => {
                if let Some(source) = self.visible_rows.get(index).copied() {
                    self.toggle_row_expanded(source);
                }
                return;
            }
            GridGesture::Group(key) => return self.toggle_group(&key),
            GridGesture::Edit(at) => {
                self.cursor = Some(at);
                return self.begin_edit(at);
            }
            GridGesture::Commit(text) => return self.end_edit(Some(text)),
            GridGesture::Cancel => return self.end_edit(None),
            GridGesture::Click(position, _) => {
                cursor = position;
                sort = position.row.is_none();
            }
            GridGesture::Key(key, control) => match key.as_str() {
                "left" => cursor.column = cursor.column.saturating_sub(1),
                "right" => cursor.column = (cursor.column + 1).min(last_column),
                "up" => cursor.row = cursor.row.and_then(|row| self.shown_rows().rfind(|&shown| shown < row)),
                "down" => {
                    let next = self.shown_rows().find(|&shown| cursor.row.is_none_or(|row| shown > row));
                    cursor.row = next.or(cursor.row);
                }
                "home" => {
                    cursor.column = 0;
                    if control {
                        cursor.row = None;
                    }
                }
                "end" => {
                    cursor.column = last_column;
                    if control {
                        cursor.row = self.shown_rows().next_back();
                    }
                }
                "pageup" | "pagedown" => {
                    let height = if self.lines.is_empty() {
                        self.vertical.0.borrow().base_handle.bounds().size.height
                    } else {
                        self.list.viewport_bounds().size.height
                    };
                    let step = ((height / self.table.row_height(a)).floor() as usize).max(1);
                    let row = cursor.row.unwrap_or(0);
                    let to = if key.as_str() == "pageup" { row.saturating_sub(step) } else { row + step };
                    cursor.row = self.shown_rows().rfind(|&shown| shown <= to).or_else(|| self.shown_rows().next());
                }
                "x" => {
                    if let Some(source) = cursor
                        .row
                        .and_then(|row| self.visible_rows.get(row))
                        .copied()
                    {
                        self.toggle_row_selected(source);
                        self.last_change = Some(DataTableChange::Selection);
                    }
                    return;
                }
                "escape" => {
                    self.clear_selected_rows();
                    self.last_change = Some(DataTableChange::Selection);
                    return;
                }
                "e" => {
                    if let Some(source) = cursor
                        .row
                        .and_then(|row| self.visible_rows.get(row))
                        .copied()
                    {
                        self.toggle_row_expanded(source);
                    }
                    return;
                }
                "enter" | "space" => sort = cursor.row.is_none(),
                _ => return,
            },
        }
        self.cursor = Some(cursor);
        if sort
            && let Some(column) = cursor
                .column
                .checked_sub(first)
                .and_then(|index| self.visible_columns.get(index))
                .copied()
            && self.columns[column].sortable
        {
            self.sort = match self.sort {
                Some((current, SortDirection::Ascending)) if current == column => {
                    Some((column, SortDirection::Descending))
                }
                Some((current, SortDirection::Descending)) if current == column => None,
                _ => Some((column, SortDirection::Ascending)),
            };
            self.page = 1;
            self.refresh_query();
            self.last_change = Some(DataTableChange::Sort);
        }
        self.reveal(a);
    }

    /// The displayed rows no group keeps folded.
    fn shown_rows(&self) -> Box<dyn DoubleEndedIterator<Item = usize> + '_> {
        if self.lines.is_empty() {
            return Box::new(0..self.visible_rows.len());
        }
        Box::new(self.lines.iter().filter_map(|line| match line {
            GridEntry::Row(row) => Some(*row),
            GridEntry::Group { .. } => None,
        }))
    }

    /// Lays out the lines of a body with panels or groups. What stayed keeps its place, so
    /// folding a group does not scroll the rows over it.
    pub(super) fn lay_out(&mut self) {
        let lines = self.lines();
        let kept = self.lines.iter().zip(&lines).take_while(|(old, new)| old == new).count();
        let rest = self.lines.len().min(lines.len()) - kept;
        let tail = self.lines.iter().rev().zip(lines.iter().rev()).take(rest).take_while(|(old, new)| old == new).count();
        if kept != lines.len() || kept != self.lines.len() {
            self.line_heights.borrow_mut().clear();
            self.list.splice(kept..self.lines.len() - tail, lines.len() - kept - tail);
        }
        self.lines = lines.into();
    }

    /// Whether a row passes the column filters alone, which the facets count within.
    pub(super) fn passes_filters(&self, row: &[SharedString]) -> bool {
        self.server_total.is_some()
            || row.iter().zip(&self.filters).all(|(value, filter)| filter.is_empty() || value.to_lowercase().contains(filter))
    }

    fn passes_facets(&self, row: &[SharedString]) -> bool {
        self.facets.iter().all(|(column, values)| {
            let key = &self.columns[*column].key;
            match self.tools.facets.iter().find(|facet| facet.column == *key) {
                Some(facet) => facet.passes(row, *column, values),
                None => values.iter().any(|value| value == row[*column].as_str()),
            }
        })
    }

    fn reveal_row(&self) {
        if let Some(row) = self.cursor.and_then(|cursor| cursor.row) {
            match self.lines.iter().position(|line| *line == GridEntry::Row(row)) {
                Some(line) => self.list.scroll_to_reveal_item(line),
                None => self.vertical.scroll_to_item(row, ScrollStrategy::Nearest),
            }
        }
    }

    fn reveal(&self, a: &Appearance) {
        self.reveal_row();
        let Some(cursor) = self.cursor else {
            return;
        };
        let numbered = usize::from(self.numbered);
        let viewport = self.horizontal.bounds().size.width;
        let max = self.horizontal.max_offset().x;
        // A grid only scrolls when its columns sit at their min-content, so a column's
        // edges are the sum of the min-contents before it. The widths count the
        // row-number column first, as the cursor does.
        let widths = self.widths.borrow();
        let width = |column: usize| {
            widths
                .as_ref()
                .and_then(|widths| widths.get(column))
                .map_or_else(
                    || if column < numbered { px(NUMBER_WIDTH) } else { min_cell_width(a) },
                    |width| width.min,
                )
        };
        let left = (0..cursor.column).fold(px(0.), |left, i| left + width(i));
        let right = left + width(cursor.column);
        let offset = self.horizontal.offset();
        let target = (-offset.x).clamp((right - viewport).min(left).max(px(0.)), left);
        self.horizontal
            .set_offset(point(-target.min(max), offset.y));
    }

    pub(super) fn rebuild(&mut self) {
        let active_row = self
            .cursor
            .and_then(|position| position.row)
            .and_then(|row| self.visible_rows.get(row).copied());
        let search = self.search.to_lowercase();
        let mut visible_rows: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                self.server_total.is_some()
                    || (search.is_empty() || row.iter().any(|value| value.to_lowercase().contains(&search)))
                        && self.passes_filters(row)
                        && self.passes_facets(row)
            })
            .map(|(index, _)| index)
            .collect();
        if self.server_total.is_none()
            && let Some((column, direction)) = self.sort
        {
            let rows = &self.rows;
            let numeric = self.columns[column].numeric;
            visible_rows.sort_by(|&left, &right| {
                let lhs = rows[left][column].as_str();
                let rhs = rows[right][column].as_str();
                let order = if numeric {
                    compare_numbers(lhs, rhs)
                } else {
                    lhs.cmp(rhs)
                };
                if direction == SortDirection::Ascending {
                    order
                } else {
                    order.reverse()
                }
            });
        }
        self.total = self.server_total.unwrap_or(visible_rows.len());
        if self.checks.enabled {
            self.keys = (0..self.rows.len()).map(|row| self.key_of(row)).collect();
            self.matching.clone_from(&visible_rows);
        }
        self.page = self.page.min(self.page_count());
        let offset = (self.page - 1) * self.page_size.unwrap_or(0);
        if self.server_total.is_none()
            && let Some(size) = self.page_size
        {
            visible_rows = visible_rows.drain(offset..).take(size).collect();
        }
        if let Some(column) = self.group_by {
            visible_rows = group_rows(&self.rows, &visible_rows, column).into_iter().flat_map(|(_, rows)| rows).collect();
        }
        self.visible_rows = Rc::new(visible_rows);
        let keys: Vec<SharedString> = self.visible_rows.iter().map(|&row| self.key_of(row)).collect();
        let now = Instant::now();
        let cells: Vec<_> = self
            .visible_rows
            .iter()
            .zip(&keys)
            .flat_map(|(&row, key)| {
                self.rows[row].iter().enumerate().map(move |(column, value)| ((key.clone(), column), value.clone()))
            })
            .collect();
        self.arrivals.update(keys, now);
        self.receipts.update(cells, now);
        if let Some(cursor) = &mut self.cursor {
            cursor.column = cursor
                .column
                .min(self.visible_columns.len() + usize::from(self.numbered) - 1);
            if cursor.row.is_some() {
                cursor.row = self
                    .visible_rows
                    .iter()
                    .position(|index| Some(*index) == active_row)
                    .or_else(|| (!self.visible_rows.is_empty()).then_some(0));
            }
        }
        let columns = self.visible_columns.iter().map(|&column| {
            let label = &self.columns[column].label;
            match self.sort {
                Some((current, direction)) if current == column => {
                    let indicator = if direction == SortDirection::Ascending {
                        "↑"
                    } else {
                        "↓"
                    };
                    format!("{label} {indicator}").into()
                }
                _ => label.clone(),
            }
        });
        let mono = self.mono;
        let primary = self.primary_column();
        let follow = self.follower();
        let rows = self
            .visible_rows
            .iter()
            .map(|&row| {
                self.visible_columns
                    .iter()
                    .map(|&column| {
                        let staged = (!self.edits.changes.is_empty())
                            .then(|| self.edits.value(&self.key_of(row), &self.columns[column].key).cloned())
                            .flatten();
                        let pending = staged.is_some();
                        let value = staged.unwrap_or_else(|| self.rows[row][column].clone());
                        let numeric = self.columns[column].numeric;
                        if let Some(cell) = self.parts.cells.get(&column).filter(|_| !pending) {
                            let (cell, name) = (cell.clone(), value.clone());
                            return TableCell::new(name, move |a| cell(row, &value, a));
                        }
                        let href = (column == primary && !pending).then(|| self.row_href(row)).flatten();
                        if let Some(href) = href {
                            let (name, follow) = (value.clone(), follow.clone());
                            return TableCell::new(name, move |a| row_link(a, value.clone(), href.clone(), mono, follow.clone()));
                        }
                        TableCell::new(value.clone(), move |a| {
                            a.text(TextRole::Body)
                                // A text role sets its own figures, over the cell's.
                                .when(numeric, |text| text.font_features(crate::tabular_figures()))
                                .when(mono, |text| text.font_family(a.mono_family()))
                                .truncate()
                                .child(value.clone())
                        })
                    })
                    .collect()
            })
            .collect();
        let table = Table::new(self.id.clone(), self.label.clone(), columns, rows)
            .expect("projected rows match the visible columns")
            .striped(self.striped)
            .dividers(self.dividers)
            .size(self.size)
            .summary(self.summary)
            .caption(!self.caption_hidden)
            .mono(self.mono)
            .end_aligned(
                self.visible_columns
                    .iter()
                    .map(|&column| self.columns[column].numeric)
                    .collect(),
            )
            .with_page_range(offset, self.total)
            .track_scroll(&self.vertical);
        self.table = if self.numbered {
            table.with_row_numbers()
        } else {
            table
        };
        self.set_selected_row(self.selected_row);
        self.lay_out();
    }
}

/// The value that links to its row's page, as the web's primary cell: medium, underlined
/// under the pointer.
fn row_link(a: &Appearance, value: SharedString, href: SharedString, mono: bool, follow: Open) -> impl IntoElement + use<> {
    const LINK: &str = "row-link";
    div().flex().child(
        destination(a, "link", value.clone(), href, Some(follow))
            .group(LINK)
            .mx(px(-4.))
            .px(px(4.))
            .min_w_0()
            .rounded(corner(a))
            // The link answers its own press, and not the cell.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                a.text(TextRole::Body)
                    .font_weight(FontWeight::MEDIUM)
                    .when(mono, |text| text.font_family(a.mono_family()))
                    .truncate()
                    .group_hover(LINK, |text| text.underline())
                    .child(value),
            ),
    )
}

fn validate_rows(columns: &[DataColumn], rows: &[Vec<SharedString>]) -> Result<(), TableError> {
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
    Ok(())
}

fn compare_numbers(lhs: &str, rhs: &str) -> Ordering {
    match (lhs.parse::<f64>(), rhs.parse::<f64>()) {
        (Ok(lhs), Ok(rhs)) => lhs.total_cmp(&rhs),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => lhs.cmp(rhs),
    }
}

#[cfg(test)]
mod arrival_tests {
    use super::*;
    use crate::{MotionLevel, Scheme};
    use gpui_kit::{HeadlessAppContext, platform};

    #[test]
    fn rows_added_to_the_page_arrive_by_their_key_and_a_new_result_does_not() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        app.update(|cx| {
            // Installing the Kit reads the host's reduced motion (Windows with
            // animation effects off reads as reduced). Motion is what is under test.
            let a = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            let a = a.for_app(cx).with_motion(MotionLevel::Tactile);
            let row = |id: &str, region: &str| vec![SharedString::from(id.to_owned()), region.to_owned().into()];
            let columns = || vec![DataColumn::new("ID").key("id"), DataColumn::new("Region").key("region")];
            let mut grid = DataTable::new("requests", "Requests", columns(), vec![row("1", "sao"), row("2", "fra")], cx)
                .unwrap()
                .with_row_key("id");
            let arriving = |grid: &DataTable| {
                let mut keys: Vec<_> = grid.arrivals.frames(&a, Instant::now()).into_keys().collect();
                keys.sort();
                keys
            };
            // The first load is already there.
            assert!(arriving(&grid).is_empty());
            // A row put ahead of the others arrives by its key, not its index.
            grid.replace_rows(vec![row("0", "gru"), row("1", "sao"), row("2", "fra")]).unwrap();
            assert_eq!(arriving(&grid), [SharedString::from("0")]);
            // A whole new result replaces the rows; it does not arrive.
            grid.replace_rows(vec![row("7", "sao"), row("8", "fra")]).unwrap();
            assert!(arriving(&grid).is_empty());
            // Calm is simply there, and so is every row under the platform's reduced motion.
            grid.replace_rows(vec![row("7", "sao"), row("8", "fra"), row("9", "gru")]).unwrap();
            assert_eq!(arriving(&grid), [SharedString::from("9")]);
            assert!(grid.arrivals.frames(&a.with_motion(MotionLevel::Calm), Instant::now()).is_empty());
            cx.set_reduce_motion(true);
            assert!(grid.arrivals.frames(&a.for_app(cx), Instant::now()).is_empty());
        });
    }

    #[test]
    fn a_cell_that_takes_a_new_value_gets_a_receipt_by_its_row_key() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        app.update(|cx| {
            // Installing the Kit reads the host's reduced motion (Windows with
            // animation effects off reads as reduced). Motion is what is under test.
            let a = Appearance::initialize(cx, Scheme::Light);
            cx.set_reduce_motion(false);
            let a = a.for_app(cx).with_motion(MotionLevel::Tactile);
            let row = |id: &str, state: &str| vec![SharedString::from(id.to_owned()), state.to_owned().into()];
            let columns = vec![DataColumn::new("Job").key("id"), DataColumn::new("State").key("state")];
            let mut grid = DataTable::new("jobs", "Jobs", columns, vec![row("1", "queued"), row("2", "queued")], cx)
                .unwrap()
                .with_row_key("id");
            let receipts = |grid: &DataTable| {
                let mut cells: Vec<_> = grid.receipts.frames(&a, Instant::now()).into_keys().collect();
                cells.sort();
                cells
            };
            assert!(receipts(&grid).is_empty());
            // Job 2 moved ahead and job 1 finished: only the changed cell is a write.
            grid.replace_rows(vec![row("2", "queued"), row("1", "done")]).unwrap();
            assert_eq!(receipts(&grid), [(SharedString::from("1"), 1)]);
            // Calm holds the highlight too: it clears at once later, without motion.
            assert!(!grid.receipts.frames(&a.with_motion(MotionLevel::Calm), Instant::now()).is_empty());
        });
    }
}
