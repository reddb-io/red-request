//! Diff: rows the caller compared, in one reading order or aligned in two resizable panes, as the
//! web's `Diff`.
use super::SplitView;
use super::application_workspace::OwnWidth;
use crate::base::change_lines::{Change, Lines, numbered};
use crate::base::spec_sizes::field_step;
use crate::base::{FieldSize, motion};
use crate::{Appearance, specs::diff as spec};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
};

/// One aligned row of a comparison, which the caller computes: a line as it was, as it is, or both.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DiffRow {
    before: Option<SharedString>,
    after: Option<SharedString>,
}

impl DiffRow {
    /// A line that did not change.
    pub fn same(line: impl Into<SharedString>) -> Self {
        let line = line.into();
        Self { before: Some(line.clone()), after: Some(line) }
    }

    /// A line that took another's place. Two equal lines are one that did not change.
    pub fn changed(before: impl Into<SharedString>, after: impl Into<SharedString>) -> Self {
        Self { before: Some(before.into()), after: Some(after.into()) }
    }

    /// A line that was not there before.
    pub fn added(line: impl Into<SharedString>) -> Self {
        Self { before: None, after: Some(line.into()) }
    }

    /// A line that is no longer there.
    pub fn removed(line: impl Into<SharedString>) -> Self {
        Self { before: Some(line.into()), after: None }
    }

    /// The lines the row reads as in one order.
    fn inline(&self) -> Vec<(Change, &SharedString)> {
        match (&self.before, &self.after) {
            (Some(before), Some(after)) if before == after => vec![(Change::Same, before)],
            (before, after) => {
                let removed = before.iter().map(|line| (Change::Removed, line));
                removed.chain(after.iter().map(|line| (Change::Added, line))).collect()
            }
        }
    }

    /// The line the row draws in one pane.
    fn side(&self, side: Side) -> Option<(Change, &SharedString)> {
        let (line, change) = match side {
            Side::Before => (self.before.as_ref()?, Change::Removed),
            Side::After => (self.after.as_ref()?, Change::Added),
        };
        Some((if self.before == self.after { Change::Same } else { change }, line))
    }
}

#[derive(Clone, Copy)]
enum Side {
    Before,
    After,
}

/// How a Diff lays its rows out, matching Web `mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DiffMode {
    /// One reading order: what left, then what came (default).
    #[default]
    Inline,
    /// Two panes level with each other, with a divider to move between them.
    SideBySide,
}

/// Change rows whose meaning survives when feedback colours do not.
#[derive(IntoElement)]
pub struct Diff {
    appearance: Appearance,
    id: ElementId,
    rows: Vec<DiffRow>,
    mode: DiffMode,
    size: FieldSize,
    label: SharedString,
    before_label: SharedString,
    after_label: SharedString,
    separator_label: SharedString,
}

impl Diff {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, rows: impl IntoIterator<Item = DiffRow>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            rows: rows.into_iter().collect(),
            mode: DiffMode::default(),
            size: FieldSize::default(),
            label: "Changes".into(),
            before_label: "Before".into(),
            after_label: "After".into(),
            separator_label: "Resize before and after panes".into(),
        }
    }

    pub fn mode(mut self, mode: DiffMode) -> Self {
        self.mode = mode;
        self
    }

    /// The size of the code, the headings and their insets together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The comparison's name for assistive technology. Defaults to `Changes`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The old side's heading and name. Defaults to `Before`.
    pub fn before_label(mut self, label: impl Into<SharedString>) -> Self {
        self.before_label = label.into();
        self
    }

    /// The new side's heading and name. Defaults to `After`.
    pub fn after_label(mut self, label: impl Into<SharedString>) -> Self {
        self.after_label = label.into();
        self
    }

    /// The name of the control that moves the divider.
    pub fn separator_label(mut self, label: impl Into<SharedString>) -> Self {
        self.separator_label = label.into();
        self
    }
}

/// What assistive technology hears for a line.
fn spoken(change: Change, line: &SharedString) -> SharedString {
    match change {
        Change::Added => format!("Added: {line}").into(),
        Change::Removed => format!("Removed: {line}").into(),
        Change::Same | Change::Changed => line.clone(),
    }
}

impl RenderOnce for Diff {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let lines = Lines::new(a, slots.line, window);
        // Rows that join the comparison while it is watched come in one stagger step apart. Another
        // mode is another reading, so none of its rows are new.
        let keys: Vec<_> = numbered(self.rows.iter().cloned()).into_iter().map(|key| (self.mode, key)).collect();
        let arriving = motion::row_arrivals(self.id.clone(), keys.iter().cloned(), a, window, cx);
        let frame = |row: usize| arriving.get(&keys[row]).copied();

        let root = slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone());
        if self.mode == DiffMode::Inline {
            let drawn = self.rows.iter().enumerate().flat_map(|(row, content)| {
                content.inline().into_iter().map(move |line| (row, line))
            });
            let drawn = drawn
                .enumerate()
                .map(|(at, (row, (change, line)))| {
                    lines.line(("line", at), spoken(change, line), change, div().child(line.clone()), frame(row))
                })
                .collect();
            return root.child(lines.list((self.id, "lines").into(), self.label, slots.lines, drawn, window, cx));
        }

        let mut pane = |side: Side| -> AnyElement {
            let (name, label) = match side {
                Side::Before => ("before", self.before_label.clone()),
                Side::After => ("after", self.after_label.clone()),
            };
            let drawn = self.rows.iter().enumerate().map(|(row, content)| match content.side(side) {
                Some((change, line)) => {
                    lines.line(("line", row), spoken(change, line), change, div().child(line.clone()), frame(row))
                }
                None => lines.gap(),
            });
            let list: ElementId = (self.id.clone(), if name == "before" { "before-lines" } else { "after-lines" }).into();
            let list = lines.list(list, label.clone(), slots.lines, drawn.collect(), window, cx);
            div()
                .id((self.id.clone(), name))
                .test_support()
                .role(Role::Region)
                .aria_label(label.clone())
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .child(slots.heading.apply(div(), a).child(label))
                .child(list)
                .into_any_element()
        };
        let (before, after) = (pane(Side::Before), pane(Side::After));
        let share = window.use_keyed_state((self.id.clone(), "share"), cx, |_, _| 0.5_f32);
        let focus = window.use_keyed_state((self.id.clone(), "separator"), cx, |_, cx| cx.focus_handle()).read(cx).clone();
        let (now, separator, appearance) = (*share.read(cx), self.separator_label, a.clone());
        let split: ElementId = (self.id.clone(), "split").into();
        root.child(OwnWidth::new((self.id, "width"), move |width| match width.filter(|width| *width > px(0.)) {
            Some(width) => {
                // The web's bounds: a tenth of the width on either side.
                let limits = width * 0.1..=width * 0.9;
                SplitView::new(split, separator, Axis::Horizontal, width * now, limits, focus)
                    .reset_extent(width * 0.5)
                    .appearance(&appearance)
                    .render(before, after, move |extent, _, cx| {
                        share.update(cx, |share, cx| {
                            *share = extent / width;
                            cx.notify();
                        })
                    })
                    .into_any_element()
            }
            // Not measured yet: two halves, for the one frame it takes.
            None => div()
                .flex()
                .child(div().flex_1().min_w_0().child(before))
                .child(div().flex_1().min_w_0().child(after))
                .into_any_element(),
        }))
    }
}
