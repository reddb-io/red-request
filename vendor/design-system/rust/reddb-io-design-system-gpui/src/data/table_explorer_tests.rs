use super::{DataColumn, DataTable, TableExplorer, TableExplorerEvent};
use crate::{Appearance, Scheme};
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Explorer {
    appearance: Appearance,
    explorer: TableExplorer,
}

impl Render for Explorer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let explorer = self.explorer.render(&self.appearance, window, cx, |_, _, _| {});
        self.appearance.canvas().size_full().child(explorer)
    }
}

#[test]
fn the_column_filters_narrow_the_rows_and_clear_together_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(0.), px(0.)),
                size: size(px(540.), px(320.)),
            })),
            focus: false,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            let rows = ["r1", "r2", "s3"].map(|id| vec![id.into()]).to_vec();
            let grid = DataTable::new("rows", "Rows", vec![DataColumn::new("ID")], rows, cx).unwrap();
            let keys = ["r1", "r2", "s3"].map(Into::into).to_vec();
            let explorer = TableExplorer::new("explorer", grid, keys, "Search", window, cx).unwrap();
            cx.new(|_| Explorer { appearance, explorer })
        })
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        view.update(cx, |view, cx| {
            let a = view.appearance.clone();
            let explorer = &mut view.explorer;
            explorer.handle(TableExplorerEvent::FiltersOpen(true), &a, window, cx);
            explorer.filter_states()[0].update(cx, |state, cx| state.set_value("r", window, cx));
            explorer.sync_filters(cx);
            assert_eq!((explorer.active_filters(cx), explorer.grid().visible_rows()), (1, &[0, 1][..]));
            explorer.handle(TableExplorerEvent::ClearFilters, &a, window, cx);
            assert_eq!((explorer.active_filters(cx), explorer.grid().visible_rows()), (0, &[0, 1, 2][..]));
        });
        // The open filters lay their field out above the grid.
        window.render_frame(cx);
    })
    .unwrap();
}
