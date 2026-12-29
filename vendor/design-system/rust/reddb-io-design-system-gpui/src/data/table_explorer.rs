use super::{DataTable, DataTableEvent};
use crate::base::{Button, Input, ToggleButton};
use crate::specs::{self, SpecFamily, table_explorer as spec};
use crate::{Appearance, ButtonStyle, ControlSize, TableError};
use gpui_kit::component::{Disableable as _, input::InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext, ClickEvent, ElementId, Entity, InteractiveElement as _,
    IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use std::{collections::HashSet, error::Error, fmt, rc::Rc, sync::Arc};

/// The result table's size, which also sets the toolbar and footer inset and the controls in
/// them, one step below it: `Xs`, `Sm`, `Md` (the default) or `Lg`, from the shared Spec. The
/// web's `size`.
pub type TableExplorerSize = spec::Size;

/// What the explorer's own controls ask of the view that owns it. Pass each one to
/// [`TableExplorer::handle`], then redraw.
pub enum TableExplorerEvent {
    /// Navigation, sorting or editing in the result grid.
    Grid(DataTableEvent),
    /// The filters toggle asks to show or hide the column filters.
    FiltersOpen(bool),
    /// The clear button asks to empty every column filter.
    ClearFilters,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExplorerError {
    Table(TableError),
    KeyCount { rows: usize, keys: usize },
    DuplicateKey(SharedString),
}

impl fmt::Display for ExplorerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Table(error) => error.fmt(f),
            Self::KeyCount { rows, keys } => {
                write!(f, "{rows} rows require {rows} keys, got {keys}")
            }
            Self::DuplicateKey(key) => write!(f, "duplicate row key {key:?}"),
        }
    }
}

impl Error for ExplorerError {}

/// A caller-owned row, addressed by its key rather than its visible position.
pub struct ExplorerRecord<'a> {
    pub key: &'a SharedString,
    pub source_index: usize,
    pub values: &'a [SharedString],
}

/// A read-only result explorer over a DataTable. The caller owns rows,
/// data retrieval and the destination of the inspect action.
pub struct TableExplorer {
    id: ElementId,
    grid: DataTable,
    keys: Vec<SharedString>,
    search: Entity<InputState>,
    /// One field per source column, in column order.
    filters: Vec<Entity<InputState>>,
    filters_open: bool,
    size: TableExplorerSize,
    total: Option<usize>,
    context: Option<SharedString>,
    identity_label: Option<SharedString>,
}

impl TableExplorer {
    /// Reads `grid` as a query result, as the web's TableExplorer: a `#` column first,
    /// the values in the Code family and the caption kept for assistive technology,
    /// with the result's name on the toolbar and the footer instead.
    pub fn new(
        id: impl Into<ElementId>,
        grid: DataTable,
        keys: Vec<SharedString>,
        search_hint: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<Self, ExplorerError> {
        validate_keys(grid.source_rows().len(), &keys)?;
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(search_hint));
        let filters = grid
            .columns()
            .iter()
            .map(|_| cx.new(|cx| InputState::new(window, cx)))
            .collect();
        let size = TableExplorerSize::default();
        let mono = slots(size).table.family == Some(SpecFamily::Code);
        let grid = grid
            .with_row_numbers()
            .caption_hidden(true)
            .mono(mono)
            .size(table_size(size));
        Ok(Self {
            id: id.into(),
            grid,
            keys,
            search,
            filters,
            filters_open: false,
            size,
            total: None,
            context: None,
            identity_label: None,
        })
    }

    /// The table's row size, which also sets the toolbar and footer inset and their controls. The
    /// web's `size`.
    pub fn size(mut self, size: TableExplorerSize) -> Self {
        self.size = size;
        self.grid = self.grid.size(table_size(size));
        self
    }

    /// The whole result's row count, including rows outside the loaded window. The web's `total`.
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// Names the dataset after the count in the footer. The web's `context`.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Describes the row identity after the count in the footer. The web's `identityLabel`.
    pub fn identity_label(mut self, label: impl Into<SharedString>) -> Self {
        self.identity_label = Some(label.into());
        self
    }

    /// The column filter fields, one per source column. Observe them and call
    /// [`TableExplorer::sync_filters`] when one changes.
    pub fn filter_states(&self) -> &[Entity<InputState>] {
        &self.filters
    }

    /// Applies the column filter fields to the grid.
    pub fn sync_filters(&mut self, cx: &App) {
        for (column, state) in self.filters.iter().enumerate() {
            let value = state.read(cx).value().to_string();
            self.grid.set_filter(column, &value);
        }
    }

    /// The number of column filters that hold a value, as the toggle counts them.
    pub fn active_filters(&self, cx: &App) -> usize {
        self.filters
            .iter()
            .filter(|state| !state.read(cx).value().trim().is_empty())
            .count()
    }

    pub fn filters_open(&self) -> bool {
        self.filters_open
    }

    /// Applies an event from [`TableExplorer::render`].
    pub fn handle(
        &mut self,
        event: TableExplorerEvent,
        a: &Appearance,
        window: &mut Window,
        cx: &mut App,
    ) {
        match event {
            TableExplorerEvent::Grid(event) => self.grid.handle_event(event, a),
            TableExplorerEvent::FiltersOpen(open) => self.filters_open = open,
            TableExplorerEvent::ClearFilters => {
                for state in &self.filters {
                    state.update(cx, |state, cx| state.set_value("", window, cx));
                }
                self.sync_filters(cx);
            }
        }
    }

    pub fn search_id(id: impl Into<ElementId>) -> ElementId {
        ElementId::NamedChild(Arc::new(id.into()), "search".into())
    }

    pub fn inspect_id(id: impl Into<ElementId>) -> ElementId {
        ElementId::NamedChild(Arc::new(id.into()), "inspect".into())
    }

    pub fn search_state(&self) -> &Entity<InputState> {
        &self.search
    }
    pub fn grid(&self) -> &DataTable {
        &self.grid
    }

    pub fn active_record(&self) -> Option<ExplorerRecord<'_>> {
        let index = self.grid.active_row()?;
        Some(ExplorerRecord {
            key: &self.keys[index],
            source_index: index,
            values: &self.grid.source_rows()[index],
        })
    }

    pub fn replace_rows(
        &mut self,
        rows: Vec<Vec<SharedString>>,
        keys: Vec<SharedString>,
    ) -> Result<(), ExplorerError> {
        validate_keys(rows.len(), &keys)?;
        let selected = self.active_record().map(|record| record.key.clone());
        self.grid.replace_rows(rows).map_err(ExplorerError::Table)?;
        self.keys = keys;
        if let Some(selected) = selected {
            self.select_key(selected.as_str());
        }
        Ok(())
    }

    /// Selects a visible row by its caller-supplied identity.
    pub fn select_key(&mut self, key: &str) -> bool {
        if let Some(index) = self.keys.iter().position(|entry| entry.as_str() == key) {
            return self.grid.select_source_row(index);
        }
        false
    }

    pub fn set_search(&mut self, search: &str) {
        self.grid.set_search(search);
    }

    pub fn set_filter(&mut self, column: usize, filter: &str) {
        self.grid.set_filter(column, filter);
    }

    pub fn set_column_visible(&mut self, column: usize, visible: bool) -> bool {
        self.grid.set_column_visible(column, visible)
    }

    pub fn handle_event(&mut self, event: DataTableEvent, a: &Appearance) {
        self.grid.handle_event(event, a);
    }

    pub fn render_controls(
        &self,
        a: &Appearance,
        search_label: impl Into<SharedString>,
        inspect_label: impl Into<SharedString>,
        on_inspect: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(a.spatial().gap_md())
            .child(div().flex_1().min_w_0().child(a.field(
                Self::search_id(self.id.clone()),
                &self.search,
                search_label,
            )))
            .child(
                a.button(
                    Self::inspect_id(self.id.clone()),
                    inspect_label,
                    ButtonStyle::Outline,
                    None,
                )
                .disabled(self.active_record().is_none())
                .on_click(on_inspect),
            )
            .into_any_element()
    }
}

impl TableExplorer {
    /// Draws the explorer as the web does: the toolbar with the filters toggle and the
    /// row count, the column filters while they are open, the result grid on its inset
    /// and the footer with the count, the dataset and the row identity.
    pub fn render(
        &self,
        a: &Appearance,
        window: &Window,
        cx: &App,
        on_event: impl Fn(TableExplorerEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let slots = slots(self.size);
        // The controls stand one step below the explorer, as in every explorer's bars.
        let bars = &a.with_control_size(controls(self.size));
        let on_event = Rc::new(on_event);
        let count = self.active_filters(cx);
        let rows = format!(
            "{} of {} rows",
            self.grid.matching_rows(),
            self.total.unwrap_or(self.grid.source_rows().len()),
        );
        let toggle = on_event.clone();
        let clear = on_event.clone();
        let toolbar = slots
            .toolbar
            .apply(div(), a)
            .flex_shrink_0()
            .child(
                ToggleButton::new(
                    bars,
                    (self.id.clone(), "filters"),
                    if count > 0 { SharedString::from(format!("filters {count}")) } else { "filters".into() },
                    self.filters_open,
                )
                .on_change(move |open, window, cx| toggle(TableExplorerEvent::FiltersOpen(*open), window, cx)),
            )
            .when(count > 0, |bar| {
                bar.child(
                    Button::new(bars, (self.id.clone(), "clear"), "clear")
                        .accessible_label("Clear all filters")
                        .on_click(move |_, window, cx| clear(TableExplorerEvent::ClearFilters, window, cx)),
                )
            })
            .child(div().child(rows.clone()));
        let filters = self.filters_open.then(|| {
            // The web's `repeat(auto-fit, minmax(min(100%, 12rem), 1fr))`: fields share the
            // row in columns of at least 12rem.
            slots
                .filters
                .apply(div(), a)
                .flex_row()
                .flex_wrap()
                .flex_shrink_0()
                .children(self.grid.columns().iter().zip(&self.filters).enumerate().map(
                    |(column, (heading, state))| {
                        slots
                            .filter
                            .apply(div(), a)
                            .flex_col()
                            .flex_1()
                            .min_w(px(192.))
                            .child(heading.label.clone())
                            .child(Input::new(
                                bars,
                                (self.id.clone(), SharedString::from(format!("filter-{column}"))),
                                state,
                                format!("Filter {}", heading.label),
                            ))
                    },
                ))
        });
        let grid_event = on_event.clone();
        // The table fills the grid's width, as the web's block wrapper lets it.
        let grid = slots.grid.apply(div(), a).flex_col().child(self.grid.render(
            a,
            "No rows match these filters",
            window,
            move |event, window, cx| grid_event(TableExplorerEvent::Grid(event), window, cx),
        ));
        let mut footer = rows;
        for part in [&self.context, &self.identity_label].into_iter().flatten() {
            footer.push_str(" · ");
            footer.push_str(part);
        }
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .bg(a.palette().canvas.gpui())
            .min_h_0()
            .child(toolbar)
            .children(filters)
            .child(grid)
            .child(slots.footer.apply_text(div(), a).flex_shrink_0().child(footer))
            .into_any_element()
    }
}

fn slots(size: TableExplorerSize) -> spec::Slots {
    spec::resolve(spec::Props { size })
}

/// The web's `explorerParts`.
fn controls(size: TableExplorerSize) -> ControlSize {
    match size {
        spec::Size::Xs => ControlSize::TwoXs,
        spec::Size::Sm => ControlSize::Xs,
        spec::Size::Md => ControlSize::Sm,
        spec::Size::Lg => ControlSize::Md,
        spec::Size::Xl => ControlSize::Lg,
    }
}

/// The explorer's size is its table's.
fn table_size(size: TableExplorerSize) -> specs::data_table::Size {
    match size {
        spec::Size::Xs => specs::data_table::Size::Xs,
        spec::Size::Sm => specs::data_table::Size::Sm,
        spec::Size::Md => specs::data_table::Size::Md,
        spec::Size::Lg => specs::data_table::Size::Lg,
        spec::Size::Xl => specs::data_table::Size::Xl,
    }
}

fn validate_keys(rows: usize, keys: &[SharedString]) -> Result<(), ExplorerError> {
    if rows != keys.len() {
        return Err(ExplorerError::KeyCount {
            rows,
            keys: keys.len(),
        });
    }
    let mut unique = HashSet::with_capacity(keys.len());
    for key in keys {
        if !unique.insert(key.as_str()) {
            return Err(ExplorerError::DuplicateKey(key.clone()));
        }
    }
    Ok(())
}
