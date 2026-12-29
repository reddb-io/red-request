use crate::base::{SectionSlide, SlideSurface, TitleSlide};
use crate::{Appearance, Density, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, Role, Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px,
    size, test::TestWindowExt as _,
};
use std::sync::Arc;

struct Stage {
    appearance: Appearance,
    slide: fn(&Appearance) -> AnyElement,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.appearance.canvas().size_full().child((self.slide)(&self.appearance))
    }
}

fn open(slide: fn(&Appearance) -> AnyElement) -> (HeadlessAppContext, AnyWindowHandle, Appearance) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, appearance) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let stage = appearance.clone();
        let handle = open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(800.), px(450.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Stage { appearance: stage, slide }),
        )
        .unwrap();
        (handle.0, appearance)
    });
    (app, handle, appearance)
}

// The web's slide layouts: the header (title and lede) sits centred in the safe
// area, the presenter at its foot, and the slide is named by its title.
#[test]
fn a_title_and_a_section_slide_centre_their_header_and_foot_the_presenter_as_the_web_does() {
    let (mut app, handle, appearance) = open(|a| {
        TitleSlide::new(a, "Review")
            .level(3)
            .subtitle("Quarterly numbers")
            .presenter("Ana Lima")
            .surface(SlideSurface::Raised)
            .into_any_element()
    });
    // The frame pins its margin to the neutral stop, inside its hairline.
    let inset = f32::from(appearance.region(Some(Density::Comfortable)).spatial().section_inset()) + 1.;
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let slide = window.find_by_label("Review");
        assert_eq!(slide.role(), Some(Role::Group), "the slide is named by its title");
        let frame = slide.bounds();
        let title = window.find("slide-title");
        assert_eq!(title.role(), Some(Role::Heading));
        let foot = window.find("slide-presenter").bounds();
        let foot_bottom = f32::from(foot.bottom());
        let frame_bottom = f32::from(frame.bottom()) - inset;
        assert!((foot_bottom - frame_bottom).abs() <= 1., "the presenter sits at the foot: {foot_bottom} vs {frame_bottom}");
        let lede = window.find("slide-lede").bounds();
        assert!(lede.top() > title.bounds().bottom(), "the subtitle follows the title");
    })
    .unwrap();

    let (mut app, handle, _) = open(|a| SectionSlide::new(a, "Coverage").summary("The next rollout").into_any_element());
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let frame = window.find_by_label("Coverage").bounds();
        let title = window.find("slide-title").bounds();
        let summary = window.find("slide-lede").bounds();
        let header = (f32::from(title.top()) + f32::from(summary.bottom())) / 2.;
        let middle = (f32::from(frame.top()) + f32::from(frame.bottom())) / 2.;
        assert!((header - middle).abs() <= 1., "the header is centred: {header} vs {middle}");
    })
    .unwrap();
}
