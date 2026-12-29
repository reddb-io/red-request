use crate::app::{ListRow, ListRowVariant};
use crate::{Appearance, Density, Scheme};
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, div, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Groups {
    appearance: Appearance,
}

impl Render for Groups {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let group = |id: &'static str, title: &'static str| {
            ListRow::new(a, id, title).variant(ListRowVariant::Group).count(1).expanded(true)
        };
        a.canvas().size_full().child(
            div()
                .flex()
                .flex_col()
                .child(group("orders", "Orders API").first(true))
                .child(ListRow::new(a, "list", "List orders"))
                .child(group("admin", "Admin"))
                .child(ListRow::new(a, "health", "Health")),
        )
    }
}

#[test]
fn a_later_group_stands_off_the_rows_above_it_and_the_first_takes_no_space() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    for density in Density::ALL {
        let (handle, gap) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light).region(Some(density));
            let gap = appearance.spatial().gap_lg();
            let handle = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(480.), px(400.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Groups { appearance }),
            )
            .unwrap()
            .0;
            (handle, gap)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let orders = window.find("orders").bounds();
            let list = window.find("list").bounds();
            let admin = window.find("admin").bounds();
            let health = window.find("health").bounds();
            assert_eq!(orders.top(), px(0.), "{density:?}: the leading group takes no space above it");
            assert_eq!(list.top(), orders.bottom(), "{density:?}: a header sits on the rows it heads");
            assert_eq!(admin.top() - list.bottom(), gap, "{density:?}: a later group stands off by gap-lg");
            assert_eq!(health.top(), admin.bottom(), "{density:?}");
        })
        .unwrap();
    }
}
