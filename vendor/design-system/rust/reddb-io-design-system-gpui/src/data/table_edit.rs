//! Edits that wait for the application: the change-set, by the web's rules
//! (`stageChange` in `kits/data/src/table.ts`), and the field that makes one.
use super::table::{DataTable, DataTableChange};
use crate::Appearance;
use crate::base::{ControlSize, Input};
use crate::table::{GridGesture, GridListener, GridPosition};
use gpui_kit::{
    App, Bounds, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Pixels, RenderOnce, SharedString, Styled as _, Subscription, TestSupportExt as _, Window,
    component::input::{InputEvent, InputState},
    AppContext as _, div,
};
use std::{cell::RefCell, rc::Rc};

/// One cell's value waiting to be saved. The rows the application gave stay as they were.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableChange {
    /// The row's `with_row_key` value, or its index without one.
    pub row: SharedString,
    /// The column's key.
    pub column: SharedString,
    pub previous: SharedString,
    pub value: SharedString,
}

/// Adds or replaces one cell's change. A value taken back to what it was leaves the set.
fn stage(changes: &mut Vec<TableChange>, mut next: TableChange) {
    match changes.iter().position(|change| change.row == next.row && change.column == next.column) {
        Some(at) => {
            next.previous = changes[at].previous.clone();
            if next.previous == next.value {
                changes.remove(at);
            } else {
                changes[at] = next;
            }
        }
        None if next.previous != next.value => changes.push(next),
        None => {}
    }
}

type Allowed = Rc<dyn Fn(usize, usize) -> bool>;

#[derive(Default)]
pub(super) struct Edits {
    pub field: Option<Entity<InputState>>,
    /// The cell under edit, by its row's key and its source column.
    pub at: Option<(SharedString, usize)>,
    pub allowed: Option<Allowed>,
    pub changes: Vec<TableChange>,
}

impl Edits {
    pub fn value(&self, row: &SharedString, column: &SharedString) -> Option<&SharedString> {
        self.changes.iter().find(|change| change.row == *row && change.column == *column).map(|change| &change.value)
    }
}

impl DataTable {
    /// Lets the person edit the `editable` columns in place, as the web's `editable`: Enter,
    /// F2 or a double press opens the cell, Enter or leaving keeps the text and Escape drops
    /// it. What was kept waits in [`changes`](Self::changes) and shows in the cells until the
    /// application saves it.
    pub fn with_staged_edits(mut self, window: &mut Window, cx: &mut App) -> Self {
        self.edits.field = Some(cx.new(|cx| InputState::new(window, cx)));
        self
    }

    /// Narrows the edits to some rows, by source row and source column.
    pub fn with_editable_cells(mut self, allowed: impl Fn(usize, usize) -> bool + 'static) -> Self {
        self.edits.allowed = Some(Rc::new(allowed));
        self
    }

    /// The edits not saved yet, in the order they were made.
    pub fn changes(&self) -> &[TableChange] {
        &self.edits.changes
    }

    /// Replaces the edits not saved yet: with none once they are saved or dropped.
    pub fn set_changes(&mut self, changes: Vec<TableChange>) {
        self.edits.changes = changes;
        self.rebuild();
    }

    /// Keeps a new value for a cell, as the field in it does.
    pub fn stage_change(&mut self, source_row: usize, column: usize, value: impl Into<SharedString>) {
        let (Some(row), Some(name)) = (self.rows.get(source_row), self.columns().get(column).map(|column| column.key_name())) else {
            return;
        };
        let change = TableChange { row: self.key_of(source_row), column: name, previous: row[column].clone(), value: value.into() };
        stage(&mut self.edits.changes, change);
        self.rebuild();
    }

    pub(super) fn begin_edit(&mut self, at: GridPosition) {
        let place = at.row.and_then(|row| self.visible_rows().get(row).copied()).zip(self.source_column(at.column));
        self.edits.at = place.map(|(row, column)| (self.key_of(row), column));
    }

    pub(super) fn end_edit(&mut self, value: Option<String>) {
        let Some((key, column)) = self.edits.at.take() else { return };
        let row = (0..self.rows.len()).find(|&row| self.key_of(row) == key);
        if let (Some(row), Some(value)) = (row, value) {
            let before = self.edits.changes.clone();
            self.stage_change(row, column, value);
            if before != self.edits.changes {
                self.last_change = Some(DataTableChange::Edits);
            }
        }
    }

    /// Where the cell under edit is drawn now.
    pub(super) fn edited(&self) -> Option<GridPosition> {
        let (key, column) = self.edits.at.as_ref()?;
        let row = self.visible_rows().iter().position(|&row| self.key_of(row) == *key)?;
        let column = self.visible_columns().iter().position(|visible| visible == column)?;
        Some(GridPosition { row: Some(row), column: column + self.first_column() })
    }
}

type Heard = Rc<dyn Fn(&InputEvent, &str, &mut Window, &mut App)>;

struct Listening {
    heard: Rc<RefCell<Option<Heard>>>,
    _subscription: Subscription,
}

/// Hears a field of the table for as long as it is drawn, by the latest frame's listener.
pub(super) fn listen(
    id: ElementId,
    state: &Entity<InputState>,
    heard: impl Fn(&InputEvent, &str, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let field = state.clone();
    let listening = window.use_keyed_state((id, "listening"), cx, move |window, cx| {
        let heard: Rc<RefCell<Option<Heard>>> = Rc::default();
        let latest = heard.clone();
        let subscription = cx.subscribe_in(&field, window, move |_, field, event, window, cx| {
            let text = field.read(cx).value();
            let heard = latest.borrow().clone();
            if let Some(heard) = heard {
                heard(event, text.as_ref(), window, cx);
            }
        });
        Listening { heard, _subscription: subscription }
    });
    *listening.read(cx).heard.borrow_mut() = Some(Rc::new(heard));
}

/// The field in the place of a cell's value.
#[derive(IntoElement)]
pub(crate) struct CellEditor {
    pub a: Appearance,
    pub state: Entity<InputState>,
    pub name: SharedString,
    pub size: ControlSize,
    /// The table, which takes the focus back.
    pub back: FocusHandle,
    pub on_gesture: GridListener,
}

impl RenderOnce for CellEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (keep, drop, back) = (self.on_gesture.clone(), self.on_gesture, self.back.clone());
        listen(
            "editor".into(),
            &self.state,
            move |event, text, window, cx| match event {
                InputEvent::PressEnter { .. } => {
                    keep(GridGesture::Commit(text.to_owned()), window, cx);
                    back.focus(window, cx);
                }
                InputEvent::Blur => keep(GridGesture::Commit(text.to_owned()), window, cx),
                _ => {}
            },
            window,
            cx,
        );
        let back = self.back;
        div()
            .id("editor")
            .test_support()
            .w_full()
            // The field's own presses never reach the cell.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    drop(GridGesture::Cancel, window, cx);
                    back.focus(window, cx);
                }
            })
            .child(Input::new(&self.a, "field", &self.state, self.name).size(self.size))
    }
}

/// Whether a panel's place is a control, and not a point under the pointer.
pub(super) fn is_control(place: &Bounds<Pixels>) -> bool {
    place.size.width > gpui_kit::px(0.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_keeps_the_first_value_and_leaves_once_it_is_taken_back() {
        let change = |previous: &str, value: &str| TableChange {
            row: "1".into(),
            column: "name".into(),
            previous: previous.to_owned().into(),
            value: value.to_owned().into(),
        };
        let mut changes = vec![];
        stage(&mut changes, change("Ana", "Ana"));
        assert!(changes.is_empty());
        stage(&mut changes, change("Ana", "Bia"));
        stage(&mut changes, change("Bia", "Cris"));
        assert_eq!(changes, [change("Ana", "Cris")]);
        stage(&mut changes, change("Cris", "Ana"));
        assert!(changes.is_empty());
    }
}
