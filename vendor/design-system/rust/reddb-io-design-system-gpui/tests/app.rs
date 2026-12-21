use reddb_design_system_gpui::{
    Assets,
    app::{NodeBadge, NodeStatus},
    base::{Appearance, Scheme},
    gpui::{
        self, AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, Render, Role,
        Window, WindowBounds, WindowOptions, open_window, point, px, size,
        test::TestWindowExt as _,
    },
};
use std::sync::Arc;

struct Cluster {
    appearance: Appearance,
}

impl Render for Cluster {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        NodeBadge::new(&self.appearance, "node", "iad-03")
            .status(NodeStatus::Offline)
            .show_status(false)
    }
}

#[test]
fn a_dense_cluster_list_still_announces_each_nodes_reading() {
    let text = gpui::platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(Assets));
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Dark);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(320.), px(120.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Cluster { appearance }),
        )
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        // The word is not drawn, but the badge still names the node and its reading.
        let badge = window.find("node");
        assert_eq!(badge.role(), Some(Role::Group));
        assert_eq!(badge.label(), Some("iad-03 offline"));
    })
    .unwrap();
}
