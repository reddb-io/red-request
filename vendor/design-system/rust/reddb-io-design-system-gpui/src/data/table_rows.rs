//! What a DataTable's rows carry besides their values: a panel under each, the groups they
//! belong to, their own controls and menu, and cells the application draws.
use super::table::{DataTable, DataTableChange, TableActionItem};
use crate::{Appearance, TextRole};
use crate::table::{GridEntry, RowContent};
use gpui_kit::{AnyElement, Bounds, IntoElement, Pixels, SharedString};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// When a row's own controls show, as the web's `actionsReveal`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableActionsReveal {
    #[default]
    Always,
    /// Under the pointer, and on the active, a checked or an open row.
    Hover,
}

type CellRender = Rc<dyn Fn(usize, &SharedString, &Appearance) -> AnyElement>;
type Menu = Rc<dyn Fn(usize) -> Vec<TableActionItem>>;
type Summary = Rc<dyn Fn(&str, &[&[SharedString]]) -> SharedString>;

pub(super) struct RowParts {
    /// The panel of a source row, and the keys of the rows that have it open.
    pub panel: Option<RowContent>,
    pub expanded: Vec<SharedString>,
    /// The controls of a source row, and the widest drawn so far.
    pub actions: Option<RowContent>,
    pub width: Rc<Cell<Pixels>>,
    pub reveal: TableActionsReveal,
    pub menu: Option<Menu>,
    /// The row whose menu is open, by its key, and where.
    pub open: Option<(SharedString, Bounds<Pixels>)>,
    pub actions_label: SharedString,
    pub menu_label: SharedString,
    /// Cells the application draws, by source column, and the widest of each drawn so far.
    pub cells: HashMap<usize, CellRender>,
    pub widths: Rc<RefCell<HashMap<usize, Pixels>>>,
    /// The sizes both were drawn at.
    pub drawn_at: Cell<Option<[Pixels; 3]>>,
    pub summary: Option<Summary>,
    pub collapsed: HashSet<SharedString>,
}

impl Default for RowParts {
    fn default() -> Self {
        Self {
            panel: None,
            expanded: Vec::new(),
            actions: None,
            width: Rc::default(),
            reveal: TableActionsReveal::default(),
            menu: None,
            open: None,
            actions_label: "Actions".into(),
            menu_label: "Row actions".into(),
            cells: HashMap::new(),
            widths: Rc::default(),
            drawn_at: Cell::default(),
            summary: None,
            collapsed: HashSet::new(),
        }
    }
}

impl RowParts {
    /// What was drawn at another Density or type scale says nothing of this one.
    pub fn forget_widths(&self, a: &Appearance) {
        let sizes = [a.text_size(TextRole::Body), a.spatial().inset_md(), a.spatial().control_height_sm()];
        if self.drawn_at.replace(Some(sizes)) != Some(sizes) {
            self.widths.borrow_mut().clear();
            self.width.set(Pixels::default());
        }
    }
}

/// The groups of a page's rows in the order they first appear, as the web's `groupTableRows`:
/// a blank value is "Other".
pub(super) fn group_rows(rows: &[Vec<SharedString>], page: &[usize], column: usize) -> Vec<(SharedString, Vec<usize>)> {
    let mut groups: Vec<(SharedString, Vec<usize>)> = Vec::new();
    let mut places: HashMap<SharedString, usize> = HashMap::new();
    for &row in page {
        let value = &rows[row][column];
        let key = if value.trim().is_empty() { "Other".into() } else { value.clone() };
        let place = *places.entry(key.clone()).or_insert_with(|| {
            groups.push((key, Vec::new()));
            groups.len() - 1
        });
        groups[place].1.push(row);
    }
    groups
}

impl DataTable {
    /// Opens a panel of the application's under a row, as the web's `expandedRow`: a leading
    /// column has its control, and E opens the active row. The builder takes a source row and
    /// may run again on any frame.
    pub fn with_expanded_row<E: IntoElement>(mut self, panel: impl Fn(usize, &Appearance) -> E + 'static) -> Self {
        self.parts.panel = Some(Rc::new(move |row, a| panel(row, a).into_any_element()));
        self.rebuild();
        self
    }

    /// Opens or closes a source row's panel.
    pub fn toggle_row_expanded(&mut self, source_row: usize) {
        if source_row >= self.rows.len() {
            return;
        }
        let key = self.key_of(source_row);
        match self.parts.expanded.iter().position(|other| *other == key) {
            Some(at) => {
                self.parts.expanded.remove(at);
            }
            None => self.parts.expanded.push(key),
        }
        self.last_change = Some(DataTableChange::Expanded);
    }

    /// The source rows whose panels are open, among the rows the table holds. An open row is
    /// known by its key, so it stays open when the rows are replaced.
    pub fn expanded_rows(&self) -> Vec<usize> {
        if self.parts.expanded.is_empty() {
            return Vec::new();
        }
        (0..self.rows.len()).filter(|&row| self.is_expanded(row)).collect()
    }

    pub(super) fn is_expanded(&self, source_row: usize) -> bool {
        !self.parts.expanded.is_empty() && self.parts.expanded.contains(&self.key_of(source_row))
    }

    /// Opens these source rows' panels and closes the others.
    pub fn set_expanded_rows(&mut self, source_rows: &[usize]) {
        self.parts.expanded = source_rows.iter().filter(|&&row| row < self.rows.len()).map(|&row| self.key_of(row)).collect();
    }

    /// Text at the end of each group's heading, from the group's value and its rows' values on
    /// this page.
    pub fn with_group_summary<S: Into<SharedString>>(
        mut self,
        summary: impl Fn(&str, &[&[SharedString]]) -> S + 'static,
    ) -> Self {
        self.parts.summary = Some(Rc::new(move |key, rows| summary(key, rows).into()));
        self.rebuild();
        self
    }

    /// Folds a group's rows under its heading, or shows them again.
    pub fn toggle_group(&mut self, key: &str) {
        let key = SharedString::from(key.to_owned());
        if !self.parts.collapsed.remove(&key) {
            self.parts.collapsed.insert(key);
        }
        self.lay_out();
    }

    /// The application's controls at the end of each row, as the web's `rowActions`. The
    /// builder takes a source row and may run again on any frame.
    pub fn with_row_actions<E: IntoElement>(mut self, actions: impl Fn(usize, &Appearance) -> E + 'static) -> Self {
        self.parts.actions = Some(Rc::new(move |row, a| actions(row, a).into_any_element()));
        self
    }

    /// Shows the row's controls always, the default, or on the row in hand alone.
    pub fn actions_reveal(mut self, reveal: TableActionsReveal) -> Self {
        self.parts.reveal = reveal;
        self
    }

    /// Names the column of the rows' controls for assistive technology, "Actions" by default.
    pub fn actions_label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.actions_label = label.into();
        self
    }

    /// A menu for each source row, under the control at its end and at a right press on it.
    /// The choice comes back through `DataTableEvent::row_action`.
    pub fn with_row_menu(mut self, items: impl Fn(usize) -> Vec<TableActionItem> + 'static) -> Self {
        self.parts.menu = Some(Rc::new(items));
        self
    }

    /// Names the rows' menus for assistive technology, "Row actions" by default.
    pub fn row_menu_label(mut self, label: impl Into<SharedString>) -> Self {
        self.parts.menu_label = label.into();
        self
    }

    /// Draws the cells of one column, by its key, in place of their text: a badge, a mark or a
    /// link. The builder takes the source row and the value. The column is as wide as what it
    /// draws, and the value stays the cell's name, its sort and its search.
    pub fn with_cell<E: IntoElement>(
        mut self,
        key: &str,
        cell: impl Fn(usize, &SharedString, &Appearance) -> E + 'static,
    ) -> Self {
        if let Some(column) = self.columns().iter().position(|column| column.key_name() == key) {
            self.parts.cells.insert(column, Rc::new(move |row, value, a| cell(row, value, a).into_any_element()));
            self.rebuild();
        }
        self
    }

    /// The lines of the body, when some have a height of their own: a panel or a heading.
    pub(super) fn lines(&self) -> Vec<GridEntry> {
        let rows = self.visible_rows();
        let Some(column) = self.group_by else {
            let open = self.parts.panel.is_some();
            return if open { (0..rows.len()).map(GridEntry::Row).collect() } else { Vec::new() };
        };
        let mut lines = Vec::new();
        let mut at = 0;
        for (key, rows) in group_rows(&self.rows, rows, column) {
            let collapsed = self.parts.collapsed.contains(&key);
            let summary = self.parts.summary.as_ref().map(|summary| {
                let values: Vec<&[SharedString]> = rows.iter().map(|&row| self.rows[row].as_slice()).collect();
                summary(&key, &values)
            });
            lines.push(GridEntry::Group { key, count: rows.len(), summary, collapsed });
            if !collapsed {
                lines.extend((at..at + rows.len()).map(GridEntry::Row));
            }
            at += rows.len();
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_come_in_the_order_they_first_appear_and_a_blank_value_is_other() {
        let rows: Vec<Vec<SharedString>> = ["b", "", "a", "b", " "].map(|value| vec![value.into()]).into();
        let groups = group_rows(&rows, &[0, 1, 2, 3, 4], 0);
        assert_eq!(groups, [("b".into(), vec![0, 3]), ("Other".into(), vec![1, 4]), ("a".into(), vec![2])]);
    }
}
