//! Column priority projection over a persistent DataTable.
use super::{DataTable, DataTableEvent, DataTableSize};
use crate::Appearance;
use crate::specs::summary_table as spec;
use gpui_kit::{App, Div, Pixels, SharedString, Stateful, Styled as _, Window, px};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryPriority {
    Always,
    Medium,
    Wide,
}

impl SummaryPriority {
    pub fn visible(self, width: Pixels) -> bool {
        match self {
            Self::Always => true,
            Self::Medium => width >= px(576.),
            Self::Wide => width >= px(896.),
        }
    }
}

/// A summary's size, from its Spec (summary-table.spec.json): the table's row height, as
/// DataTable's. `Xs` the xs row, `Sm` the sm row, `Md` (default) the table row, `Lg` control-2xl,
/// `Xl` row-lg.
pub type SummaryTableSize = spec::Size;

/// Keep the existing grid, selection, keyboard cursor and source IDs as the pane changes width.
pub struct SummaryTable {
    pub grid: DataTable,
    priorities: Vec<SummaryPriority>,
    size: SummaryTableSize,
}

impl SummaryTable {
    pub fn new(grid: DataTable, mut priorities: Vec<SummaryPriority>) -> Self {
        let grid = grid.summary(true);
        priorities.resize(grid.columns().len(), SummaryPriority::Always);
        if !priorities.contains(&SummaryPriority::Always) && !priorities.is_empty() {
            priorities[0] = SummaryPriority::Always;
        }
        Self { grid, priorities, size: SummaryTableSize::default() }
    }
    /// The row height, as the web's `size`.
    pub fn size(mut self, size: SummaryTableSize) -> Self {
        self.size = size;
        self.grid = self.grid.size(match size {
            SummaryTableSize::Xs => DataTableSize::Xs,
            SummaryTableSize::Sm => DataTableSize::Sm,
            SummaryTableSize::Md => DataTableSize::Md,
            SummaryTableSize::Lg => DataTableSize::Lg,
            SummaryTableSize::Xl => DataTableSize::Xl,
        });
        self
    }
    pub fn resize(&mut self, width: Pixels) {
        for (index, priority) in self.priorities.iter().enumerate() {
            self.grid.set_column_visible(index, priority.visible(width));
        }
    }
    pub fn render(
        &self,
        a: &Appearance,
        empty: impl Into<SharedString>,
        window: &Window,
        event: impl Fn(DataTableEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let height = self.grid.row_height(a) * (1 + self.grid.visible_rows().len().max(1)) as f32;
        // The pixel under the headings and the edge below the last row, as the web's
        // collapsed rules paint them. A fixed basis: a growing grid in a column would
        // collapse to its heading.
        let slots = spec::resolve(spec::Props { size: self.size });
        slots.root.apply_styled(self.grid.render(a, empty, window, event), a).flex_none().h(height + px(2.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use crate::data::DataColumn;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, Context, ElementId, HeadlessAppContext, IntoElement, Render, WindowOptions, open_window, platform};
    use std::sync::Arc;

    struct Projects(Appearance, SummaryTable);

    impl Render for Projects {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.1.render(&self.0, "No projects", window, |_, _, _| {})
        }
    }

    /// The web's collapsed rules: the headings and each row a table row high, with the
    /// pixel the web paints under the headings and the edge rule under the last row.
    #[test]
    fn a_summary_is_its_rows_and_the_webs_two_rule_pixels() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        for size in [SummaryTableSize::Md, SummaryTableSize::Xs, SummaryTableSize::Xl] {
            let (handle, a) = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Dark);
                let grid = DataTable::new(
                    "summary",
                    "Projects",
                    vec![DataColumn::new("Project").key("name"), DataColumn::new("Queries").key("queries")],
                    vec![vec!["Cloud".into(), "1420".into()], vec!["Edge".into(), "360".into()]],
                    cx,
                )
                .unwrap();
                let summary = SummaryTable::new(grid, vec![]).size(size);
                let a2 = a.clone();
                let window = open_window(
                    WindowOptions { show: false, focus: false, ..Default::default() },
                    cx,
                    move |_, cx| cx.new(|_| Projects(a2, summary)),
                )
                .unwrap();
                (window.0, a)
            });
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                let row = match size {
                    SummaryTableSize::Xs => a.spatial().row_xs(),
                    SummaryTableSize::Xl => a.spatial().row_lg(),
                    _ => a.spatial().table_row(),
                };
                let headings = window.find("column-headings").bounds();
                let first = window.find(ElementId::NamedInteger("result".into(), 0)).bounds();
                let last = window.find(ElementId::NamedInteger("result".into(), 1)).bounds();
                // The headings keep their rule within the row; a pixel parts them from the
                // first row; the last row, unruled, leaves a pixel above the frame's edge.
                assert_eq!(headings.size.height, row);
                assert_eq!(first.origin.y, headings.origin.y + row + px(1.));
                assert_eq!(last.origin.y + last.size.height - headings.origin.y, row * 3.);
            })
            .unwrap();
        }
    }

    #[test]
    fn summary_column_tiers() {
        assert!(SummaryPriority::Always.visible(px(320.)));
        assert!(!SummaryPriority::Medium.visible(px(390.)));
        assert!(SummaryPriority::Medium.visible(px(576.)));
        assert!(!SummaryPriority::Wide.visible(px(895.)));
        assert!(SummaryPriority::Wide.visible(px(896.)));
    }
}
