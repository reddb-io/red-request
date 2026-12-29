use crate::base::{Avatar, AvatarSize};
use crate::{Appearance, IconName, Scheme};
use gpui_kit::{
    AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;

struct Stage {
    appearance: Appearance,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas()
            .size_full()
            .flex()
            .items_start()
            .gap_4()
            .child(Avatar::new(a, "xs", "Ana Silva", "AS").size(AvatarSize::ExtraSmall))
            .child(Avatar::new(a, "sm", "Ana Silva", "AS").size(AvatarSize::Small))
            .child(Avatar::new(a, "md", "Ana Silva", "AS"))
            .child(Avatar::new(a, "lg", "Ana Silva", "AS").size(AvatarSize::Large).icon(IconName::Home))
            .child(Avatar::new(a, "xl", "Ana Silva", "AS").size(AvatarSize::ExtraLarge))
    }
}

// The web's Avatar (kits/base/src/avatar.variants.ts): xs, sm, md, lg and xl stand on
// the xs, sm, md, lg and xl control heights, as round squares; an icon fallback keeps it.
#[test]
fn each_size_stands_on_its_control_step_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, spatial) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let spatial = appearance.spatial();
        let handle = open_window(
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
            |_, cx| cx.new(|_| Stage { appearance }),
        )
        .unwrap()
        .0;
        (handle, spatial)
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        for (id, extent) in [
            ("xs", spatial.control_height_xs()),
            ("sm", spatial.control_height_sm()),
            ("md", spatial.control_height_md()),
            ("lg", spatial.control_height_lg()),
            ("xl", spatial.control_height_xl()),
        ] {
            let bounds = window.find(id).bounds();
            assert_eq!((bounds.size.width, bounds.size.height), (extent, extent), "{id}");
        }
    })
    .unwrap();
}
