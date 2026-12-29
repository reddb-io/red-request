//! The scroll shadow from a region's top edge: none at rest, cast over the
//! rows once they have scrolled under it, as the web's. EventLog casts it from
//! its framed region's top edge; InspectorPanel from its header, over the
//! details. VirtualList casts it when asked, as the web's `scrollShadow`.
use reddb_design_system_gpui::gpui as gpui_kit;
use reddb_design_system_gpui::{
    app::InspectorPanel,
    base::{Appearance, Scheme},
    data::{EventLog, LogEvent, VirtualList},
};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement,
    ParentElement as _, PlatformInput, Render, ScrollDelta, ScrollEvent, ScrollHandle, SharedString,
    Styled as _, TouchPhase, Window, WindowBounds, WindowOptions, div, point, px, size,
};
use std::sync::Arc;

fn app() -> HeadlessAppContext {
    let text = gpui_kit::platform::current_platform(true).text_system();
    HeadlessAppContext::with_asset_source(text, Arc::new(reddb_design_system_gpui::Assets))
}

fn options() -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(480.), px(420.))))),
        ..Default::default()
    }
}

fn wheel(window: &mut Window, cx: &mut gpui_kit::App, at: gpui_kit::Point<gpui_kit::Pixels>, down: f32) {
    window.dispatch_event(
        PlatformInput::Scroll(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(-down))),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        }),
        cx,
    );
}

struct Log {
    appearance: Appearance,
}

impl Render for Log {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let events = (0..40)
            .map(|index| LogEvent::new(format!("e{index}"), format!("12:00:{index:02}"), format!("Event {index}")))
            .collect::<Vec<_>>();
        div().size_full().p(px(16.)).child(EventLog::new(&self.appearance, "log", "Requests", events))
    }
}

#[test]
fn an_event_log_casts_the_scroll_shadow_from_its_top_edge_once_an_event_has_passed() {
    let mut app = app();
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |_, cx| cx.new(|_| Log { appearance })).unwrap()
    });
    let handle: AnyWindowHandle = handle.into();
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        // At rest the edge casts none.
        assert!(window.try_find("scroll-shadow").is_none());
        let log = window.find("log").bounds();
        wheel(window, cx, point(log.origin.x + log.size.width / 2., log.origin.y + log.size.height - px(12.)), 90.);
        window.render_frame(cx);
        window.render_frame(cx);
        // Events have passed under the edge: the shadow falls over the rows from
        // the region's top, inside its frame, across its width.
        let shade = window.find("scroll-shadow").bounds();
        assert!(shade.origin.y > log.origin.y, "{shade:?} inside {log:?}");
        assert!(shade.size.width > log.size.width - px(4.), "{shade:?} spans {log:?}");
        // Back at the top, it goes.
        wheel(window, cx, point(log.origin.x + log.size.width / 2., log.origin.y + log.size.height - px(12.)), -900.);
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find("scroll-shadow").is_none());
    })
    .unwrap();
}

struct Inspector {
    appearance: Appearance,
    scroll: ScrollHandle,
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let details = div()
            .flex()
            .flex_col()
            .children((0..30).map(|index| div().h(px(32.)).child(SharedString::from(format!("Detail {index}")))));
        div().size_full().child(
            InspectorPanel::new("inspector", "Order 1042", div().child("Order 1042"), details)
                .track_scroll(a, &self.scroll)
                .render(a),
        )
    }
}

#[test]
fn an_inspector_panel_header_casts_the_scroll_shadow_once_a_detail_row_has_passed() {
    let mut app = app();
    let scroll = ScrollHandle::new();
    let tracked = scroll.clone();
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |_, cx| cx.new(|_| Inspector { appearance, scroll: tracked })).unwrap()
    });
    let handle: AnyWindowHandle = handle.into();
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("scroll-shadow").is_none());
        let panel = window.find("inspector").bounds();
        wheel(window, cx, point(panel.origin.x + panel.size.width / 2., panel.origin.y + panel.size.height - px(20.)), 120.);
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(scroll.offset().y < px(0.), "the details scrolled: {:?}", scroll.offset());
        // It falls from the header's bottom edge, over the details.
        let shade = window.find("scroll-shadow").bounds();
        assert!(shade.origin.y > panel.origin.y, "{shade:?} below the header in {panel:?}");
        assert_eq!(shade.size.width, panel.size.width);
    })
    .unwrap();
}

struct List {
    appearance: Appearance,
}

impl Render for List {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let list = VirtualList::new(&self.appearance, "list", "Requests", 200, |index, _, _| {
            div().child(format!("Request {index}")).into_any_element()
        })
        .row_key(|index| SharedString::from(format!("r{index}")))
        .scroll_shadow(true);
        div().size_full().p(px(16.)).child(list)
    }
}

#[test]
fn a_virtual_list_draws_only_the_rows_in_view_at_its_pitch_and_casts_the_shadow_once_one_has_passed() {
    let mut app = app();
    let ((handle, _), appearance) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let list = appearance.clone();
        (gpui_kit::open_window(options(), cx, |_, cx| cx.new(|_| List { appearance: list })).unwrap(), appearance)
    });
    let handle: AnyWindowHandle = handle.into();
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        // Six rows of two md units, as the web's defaults; each row one fixed pitch.
        let unit = appearance.spatial().control_height_md();
        let list = window.find("list").bounds();
        assert!((list.size.height - unit * 12.).abs() < px(0.5), "{list:?}");
        let (first, second) = (window.find("r0").bounds(), window.find("r1").bounds());
        assert!((second.origin.y - first.origin.y - unit * 2.).abs() < px(0.5), "{first:?} {second:?}");
        // Only the rows in view are drawn.
        assert!(window.try_find("r40").is_none());
        assert!(window.try_find("scroll-shadow").is_none());
        wheel(window, cx, point(list.origin.x + list.size.width / 2., list.origin.y + px(40.)), unit.as_f32() * 2. * 30.);
        window.render_frame(cx);
        window.render_frame(cx);
        assert!(window.try_find("r0").is_none());
        assert!(window.try_find("r30").is_some());
        assert!(window.try_find("scroll-shadow").is_some());
    })
    .unwrap();
}
