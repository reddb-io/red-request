use crate::data::{ChartColorPreset, DashboardColumns, DashboardGrid, DashboardTile, VizFrame, VizTableRow};
use crate::{Appearance, Color, Scheme, SeriesRole};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, RenderOnce, Styled as _, TestSupportExt as _, Window,
    WindowBounds, WindowOptions, div, open_window, platform, point, px, size, test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

type Colors = Rc<RefCell<Vec<Color>>>;

/// Writes down the first series color where it is laid out.
#[derive(IntoElement)]
struct Ink {
    appearance: Appearance,
    said: Colors,
}

impl RenderOnce for Ink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.said.borrow_mut().push(self.appearance.series_color(SeriesRole::One));
        div()
    }
}

struct Board {
    appearance: Appearance,
    /// Of the menu beside the board.
    menu: Pixels,
    full: bool,
    palette: ChartColorPreset,
    said: Colors,
}

impl Render for Board {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let page = cx.entity();
        let tall = div().id("tall").test_support().h(px(200.));
        let rows = [VizTableRow::new("us-east-1").value("p50", "12")];
        let frame = VizFrame::new(a, "short", "Reads").table_rows(rows).child(div().id("plot").test_support().h(px(20.)));
        let grid = DashboardGrid::new(a, "board")
            .columns(DashboardColumns::Twelve)
            .fullscreen(self.full)
            .on_fullscreen_change(move |full, _, cx| {
                page.update(cx, |page, cx| {
                    page.full = full;
                    cx.notify();
                })
            })
            .palette(self.palette)
            .tile(DashboardTile::new(tall).span(4))
            .tile(DashboardTile::new(frame).span(8).key("short"))
            .tile(DashboardTile::new(div().id("wide").test_support().h(px(30.))).span_all())
            .child(Ink { appearance: a.clone(), said: self.said.clone() });
        a.canvas().size_full().child(
            div()
                .size_full()
                .flex()
                .child(div().id("menu").test_support().flex_none().w(self.menu).h_full())
                .child(div().flex_1().min_w_0().child(grid).child(div().id("below").test_support().h(px(10.)))),
        )
    }
}

fn board(menu: f32) -> (HeadlessAppContext, AnyWindowHandle, gpui_kit::Entity<Board>) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Dark);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1400.), px(900.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| {
            cx.new(|_| Board { appearance, menu: px(menu), full: false, palette: ChartColorPreset::Series, said: Colors::default() })
        })
        .unwrap()
    });
    (app, handle.into(), view)
}

/// Two frames measure and settle, then `act` sees the third.
fn frame<R>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
    for _ in 0..2 {
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
        app.run_until_parked();
    }
    let said = app
        .update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx)
        })
        .unwrap();
    app.run_until_parked();
    said
}

fn boxes(window: &mut Window) -> [Bounds<Pixels>; 3] {
    ["tall", "short", "wide"].map(|name| window.find(name).bounds())
}

#[test]
fn tiles_share_a_row_by_their_spans_and_are_as_tall_as_its_tallest() {
    let (mut app, handle, _) = board(0.);
    let [tall, short, wide] = frame(&mut app, handle, |window, _| boxes(window));
    assert_eq!(tall.origin.y, short.origin.y);
    assert_eq!(short.size.height, px(200.), "the VizFrame's card fills its row");
    assert!((f32::from(short.size.width) / f32::from(tall.size.width) - 2.).abs() < 0.05, "{tall:?} {short:?}");
    assert_eq!(wide.size.width, px(1400.));
    assert!(wide.origin.y > tall.origin.y + tall.size.height);
}

#[test]
fn the_board_answers_to_its_own_width_beside_a_menu() {
    // 1400 less 700 is under the first break, whatever the window measures.
    let (mut app, handle, _) = board(700.);
    let [tall, short, _] = frame(&mut app, handle, |window, _| boxes(window));
    assert_eq!((tall.size.width, short.size.width), (px(700.), px(700.)));
    assert!(short.origin.y > tall.origin.y);
}

#[test]
fn a_full_board_covers_the_window_and_escape_leaves_it() {
    let (mut app, handle, view) = board(300.);
    frame(&mut app, handle, |window, cx| window.click((ElementId::from("short"), "Table"), cx));
    let below = frame(&mut app, handle, |window, _| window.find("below").bounds());
    view.update(&mut app, |page, cx| {
        page.full = true;
        cx.notify();
    });
    let (cover, tall, under) = frame(&mut app, handle, |window, _| {
        (window.find((ElementId::from("board"), "wallboard")).bounds(), window.find("tall").bounds(), window.find("below").bounds())
    });
    assert_eq!(cover, Bounds { origin: point(px(0.), px(0.)), size: size(px(1400.), px(900.)) });
    assert!(tall.origin.x < px(300.), "over the menu");
    assert_eq!(under, below, "the page keeps its place");
    assert!(frame(&mut app, handle, |window, _| window.try_find("plot").is_none()), "the panel still lists its rows");
    frame(&mut app, handle, |window, cx| window.press("escape", cx));
    assert!(!view.read_with(&app, |page, _| page.full));
    let back = frame(&mut app, handle, |window, _| window.find("tall").bounds());
    assert_eq!(back.origin.x, px(300.));
}

#[test]
fn a_palette_colors_the_charts_on_the_board_and_nothing_else() {
    let (mut app, handle, view) = board(0.);
    let first = |app: &mut HeadlessAppContext| {
        frame(app, handle, |_, _| {});
        view.read_with(app, |page, _| page.said.borrow().last().copied()).unwrap()
    };
    let (own, brand, primary, ink) = view.read_with(&app, |page, _| {
        let p = page.appearance.palette();
        (page.appearance.series_color(SeriesRole::One), p.brand(), p.primary, p.ink)
    });
    for (palette, color) in [
        (ChartColorPreset::Series, own),
        (ChartColorPreset::Brand, brand),
        (ChartColorPreset::Theme, primary),
        (ChartColorPreset::Monochrome, ink),
    ] {
        view.update(&mut app, |page, cx| {
            page.palette = palette;
            cx.notify();
        });
        assert_eq!(first(&mut app).gpui(), color.gpui(), "{palette:?}");
    }
    view.read_with(&app, |page, _| assert_eq!(page.appearance.series_color(SeriesRole::One).gpui(), own.gpui()));
}
