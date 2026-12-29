use super::{HexViewer, HexViewerSize};
use crate::{Appearance, Density, Scheme};
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Bytes {
    appearance: Appearance,
    size: HexViewerSize,
}

impl Render for Bytes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let viewer = HexViewer::new(&self.appearance, b"red".to_vec()).size(self.size);
        self.appearance.canvas().size_full().child(viewer)
    }
}

#[test]
fn each_size_sets_the_byte_row_on_its_row_role() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    for density in Density::ALL {
        let (handle, view) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light).region(Some(density));
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(800.), px(240.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            };
            open_window(options, cx, |_, cx| cx.new(|_| Bytes { appearance, size: HexViewerSize::Xs })).unwrap()
        });
        app.update_window(handle, |_, window, cx| {
            let s = view.read(cx).appearance.spatial();
            let roles = [
                (HexViewerSize::Xs, s.row_code()),
                (HexViewerSize::Sm, s.row_2xs()),
                (HexViewerSize::Md, s.row_xs()),
                (HexViewerSize::Lg, s.row_sm()),
                (HexViewerSize::Xl, s.row_md()),
            ];
            for (size, row) in roles {
                view.update(cx, |view, cx| {
                    view.size = size;
                    cx.notify();
                });
                window.render_frame(cx);
                assert_eq!(window.find(("hex-row", 0usize)).bounds().size.height, row, "{density:?} {size:?}");
            }
        })
        .unwrap();
    }
}
