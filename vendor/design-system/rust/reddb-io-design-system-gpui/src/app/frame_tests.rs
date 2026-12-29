//! The frame of an application: its rail, the menu beside it and what becomes of both in a narrow
//! window (`kits/app/test/sidebar-layout.test.ts`, `kits/app/test/sidebar-rail.test.ts`).
use super::{PrimaryNavigationItem, SidebarFootAlign, SidebarLayout, SidebarRail, SidebarRailItem, ToolbarItem};
use crate::{
    Appearance, Density, IconName, MotionLevel, Scheme,
    base::Tone,
    base::status_size_tests::headless,
    base::test_page::{look, part, step, text},
};
use gpui_kit::{
    AnyElement, AnyWindowHandle, AppContext as _, Bounds, Context, HeadlessAppContext, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, Render, Role, Styled as _, TestSupportExt as _, Window, WindowBounds,
    WindowOptions, div, open_window, point, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

type Draw = Box<dyn Fn(&Appearance) -> AnyElement>;

struct Page {
    a: Appearance,
    draw: Draw,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.a.canvas().size_full().child((self.draw)(&self.a))
    }
}

/// A window of this size filled by what `draw` gives, drawn twice.
fn open(
    (width, height): (f32, f32),
    density: Density,
    motion: MotionLevel,
    draw: impl Fn(&Appearance) -> AnyElement + 'static,
) -> (HeadlessAppContext, AnyWindowHandle) {
    let mut app = headless();
    let handle = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        cx.set_reduce_motion(false);
        let a = a.for_app(cx).region(Some(density)).with_motion(motion);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(width), px(height)) })),
            focus: false,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(|_| Page { a, draw: Box::new(draw) })).unwrap().0
    });
    step(&mut app, handle, |_, _| ());
    (app, handle)
}

fn tag(id: &'static str) -> impl gpui_kit::IntoElement + gpui_kit::Styled {
    div().id(id).test_support().w(px(40.)).h(px(24.))
}

fn at(app: &mut HeadlessAppContext, handle: AnyWindowHandle, path: &[&'static str]) -> Bounds<Pixels> {
    look(app, handle, |window| window.find(part(path)).bounds())
}

fn there(app: &mut HeadlessAppContext, handle: AnyWindowHandle, path: &[&'static str]) -> bool {
    look(app, handle, |window| window.try_find(part(path)).is_some())
}

fn says(app: &mut HeadlessAppContext, handle: AnyWindowHandle, path: &[&'static str]) -> Option<String> {
    look(app, handle, |window| window.find(part(path)).label().map(str::to_owned))
}

fn press(app: &mut HeadlessAppContext, handle: AnyWindowHandle, path: &[&'static str]) {
    step(app, handle, |window, cx| window.click(part(path), cx));
}

/// A frame around a rail of the application's own, with every part it can have.
fn frame(a: &Appearance, header: bool, panels: bool) -> AnyElement {
    let layout = SidebarLayout::new(a, "frame")
        .rail(tag("rail").h_full())
        .sidebar(tag("links"))
        .menu_footer_items([ToolbarItem::new("settings", "Settings").icon(IconName::Settings)])
        .sidebar_label("Databases")
        .page_title(tag("breadcrumb"))
        .tools(tag("toggle"))
        .secondary_panel(tag("schema"))
        .secondary_panel_label("Schema")
        .secondary_panel_open(panels)
        .bottom_panel(tag("terminal"))
        .bottom_panel_label("Terminal")
        .bottom_panel_open(panels)
        .child(tag("table"));
    if header { layout.header(tag("navbar")) } else { layout }.into_any_element()
}

#[test]
fn the_title_row_shares_the_rail_line_and_the_panels_take_the_far_edge_and_the_foot() {
    let (mut app, handle) = open((1280., 800.), Density::Compact, MotionLevel::Calm, |a| frame(a, false, true));
    look(&mut app, handle, |window| {
        let rail = window.find("rail").bounds();
        let menu = window.find(part(&["frame", "menu"])).bounds();
        let title = window.find("breadcrumb").bounds();
        let table = window.find("table").bounds();
        let schema = window.find(part(&["frame", "secondary-panel"])).bounds();
        let terminal = window.find(part(&["frame", "bottom-panel"])).bounds();
        assert_eq!(window.find_by_label("Databases").role(), Some(Role::Complementary));
        assert_eq!(window.find_by_label("Schema").role(), Some(Role::Complementary));
        assert_eq!(window.find_by_label("Terminal").role(), Some(Role::Region));
        assert_eq!(window.find(part(&["frame", "main"])).role(), Some(Role::Main));
        assert_eq!(rail.top(), px(0.));
        assert_eq!((menu.left(), menu.size.width), (rail.right(), px(272.)));
        assert!(title.left() >= menu.right() && title.top() < table.top());
        assert!(title.top() - rail.top() <= px(24.), "the title row starts on the rail's first line");
        assert!(table.right() <= schema.left() && schema.right() == px(1280.));
        assert!(terminal.top() >= table.bottom() && terminal.right() <= schema.left());
        assert_eq!(terminal.bottom(), px(800.));
        // The commands sit at the foot of the menu, under the menu's content.
        let foot = window.find(part(&["frame", "menu-foot"])).bounds();
        assert_eq!(foot.bottom(), menu.bottom());
        assert!(foot.top() >= window.find("links").bounds().bottom());
        assert!(window.find(part(&["frame", "menu-tools", "settings"])).bounds().top() >= foot.top());
    });
}

#[test]
fn a_header_takes_the_title_and_the_tools_and_closed_panels_leave_no_trace() {
    let (mut app, handle) = open((1280., 800.), Density::Compact, MotionLevel::Calm, |a| frame(a, true, false));
    look(&mut app, handle, |window| {
        let header = window.find(part(&["frame", "header"]));
        let bar = header.bounds();
        assert_eq!(header.role(), Some(Role::Banner));
        for id in ["navbar", "breadcrumb", "toggle"] {
            let element = window.find(id).bounds();
            assert!(element.top() >= bar.top() && element.bottom() <= bar.bottom(), "{id} sits in the header row");
        }
        assert!(window.find("rail").bounds().top() >= bar.bottom());
        assert!(window.try_find(part(&["frame", "secondary-panel"])).is_none());
        assert!(window.try_find(part(&["frame", "bottom-panel"])).is_none());
        assert!(window.try_find("schema").is_none());
    });
}

/// A state's dot keeps clear of the name under the icon, and is said after the name.
#[test]
fn a_destinations_status_keeps_clear_of_its_name() {
    for labels in [true, false] {
        for density in [Density::Tiny, Density::Compact, Density::Comfortable, Density::Spacious] {
            let (mut app, handle) = open((400., 600.), density, MotionLevel::Calm, move |a| {
                let item = |id: &'static str, label: &'static str| SidebarRailItem::new(id, label).icon(IconName::Star);
                let requests = item("requests", "Requests").badge(120).badge_label("120 unread").status("Connected", Tone::Success);
                SidebarRail::new(a, "rail", "Areas", [requests])
                    .footer_items([item("session", "Session").status("Read-only access", Tone::Warning)])
                    .current_id("requests")
                    .show_labels(labels)
                    .into_any_element()
            });
            let mark = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
                crate::base::status_dot_size(&a)
            });
            look(&mut app, handle, |window| {
                let name = format!("labels {labels} {density:?}");
                for (id, said) in [("requests", "Requests, 99+ (120 unread), Connected"), ("session", "Session, Read-only access")] {
                    let tile = window.find(part(&["rail", id])).bounds();
                    let face = window.find(part(&["rail", "face", id])).bounds();
                    let dot = window.find(part(&["rail", "status", id])).bounds();
                    assert_eq!(dot.size, size(mark, mark), "{name}");
                    assert_eq!(dot.right() - face.right(), if labels { mark * 0.75 } else { mark / 2. }, "{name}");
                    // Under the icon stands the name, or nothing.
                    assert_eq!(dot.bottom() - face.bottom(), if labels { px(0.) } else { mark / 2. }, "{name}");
                    assert!(dot.right() <= tile.right() && dot.bottom() <= tile.bottom(), "{name}");
                    assert_eq!(window.find_by_label(said).bounds(), tile, "{name}");
                }
            });
        }
    }
}

/// The rail and the menu beside it end as one bar at every Density, with and without names.
#[test]
fn the_menus_foot_is_the_rails_own_foot() {
    for (labels, density, height) in [
        // The web's own heights; a labelled native tile is taller from Comfortable up.
        (true, Density::Tiny, Some(47.)),
        (true, Density::Compact, Some(77.)),
        (true, Density::Comfortable, None),
        (true, Density::Spacious, None),
        (false, Density::Tiny, Some(43.)),
        (false, Density::Compact, Some(57.)),
        (false, Density::Comfortable, Some(65.)),
        (false, Density::Spacious, Some(85.)),
    ] {
        let chosen = Rc::new(Cell::new(0));
        let count = chosen.clone();
        let (mut app, handle) = open((1280., 800.), density, MotionLevel::Calm, move |a| {
            let command = |id: &'static str, label: &'static str, step: usize| {
                let count = count.clone();
                ToolbarItem::new(id, label).icon(IconName::Settings).on_select(move |_, _| count.set(count.get() + step))
            };
            SidebarLayout::new(a, "frame")
                .navigation([PrimaryNavigationItem::new("products", "Products").icon(IconName::Database)])
                .footer_navigation([PrimaryNavigationItem::new("session", "Session").icon(IconName::Star)])
                .current_id("products")
                .show_rail_labels(labels)
                .sidebar(div().size_full())
                .sidebar_width(px(271.))
                .menu_heading(false)
                .menu_footer_items([command("settings", "Settings", 1)])
                .menu_footer_status_items([command("preferences", "Preferences", 10), command("update", "Update", 100)])
                .into_any_element()
        });
        let name = format!("labels {labels} {density:?}");
        look(&mut app, handle, |window| {
            let rail = window.find(part(&["frame", "rail"])).bounds();
            let menu = window.find(part(&["frame", "menu"])).bounds();
            let line = window.find(part(&["frame", "menu-foot"])).bounds();
            let session = window.find(part(&["frame", "rail", "session"])).bounds();
            let tiles =
                ["settings", "preferences", "update"].map(|id| window.find(part(&["frame", "menu-tools", id])).bounds());
            if let Some(height) = height {
                assert_eq!(line.size.height, px(height), "{name}");
            }
            // One line over both: the rail's, then the menu's from the rail's edge on.
            let over = window.find(part(&["frame", "rail", "foot-line"])).bounds();
            assert_eq!((over.top(), over.left(), over.right()), (line.top(), rail.left(), rail.right() - px(1.)), "{name}");
            assert_eq!(line.bottom(), menu.bottom(), "{name}");
            assert_eq!(rail.bottom(), menu.bottom(), "{name}");
            for tile in tiles {
                assert_eq!((tile.top(), tile.size.height), (session.top(), session.size.height), "{name}");
                assert!(tile.left() >= menu.left() && tile.right() <= menu.right(), "{name}");
                // No names on either side: every control is the rail's own square.
                if !labels {
                    assert_eq!(tile.size, session.size, "{name}");
                }
                // The rail's own tile, never a share of the menu.
                if labels && density != Density::Tiny {
                    assert!(tile.size.width <= session.size.width, "{name}");
                    // Equal shares of a row that is too short for three whole tiles, to the pixel.
                    assert!((tile.size.width - tiles[0].size.width).abs() < px(1.), "{name}");
                    if density == Density::Compact {
                        assert_eq!(tile.size.width, session.size.width, "{name}");
                    }
                }
            }
            // The first command stands at the start; the two after it are pushed to the end.
            if density == Density::Compact {
                assert!(tiles[1].left() - tiles[0].right() > tiles[2].left() - tiles[1].right(), "{name}");
                // The menu's own edge line is inside its bounds.
                assert_eq!(tiles[0].left() - menu.left(), menu.right() - px(1.) - tiles[2].right(), "{name}");
            }
        });
        press(&mut app, handle, &["frame", "menu-tools", "preferences"]);
        assert_eq!(chosen.get(), 10, "{name}");
    }
}

/// The commands at the foot keep their size. The room to spare goes where it is asked to.
#[test]
fn the_foot_of_the_menu_keeps_its_commands_together_at_either_end() {
    for align in [SidebarFootAlign::Start, SidebarFootAlign::End] {
        let (mut app, handle) = open((1280., 800.), Density::Compact, MotionLevel::Calm, move |a| {
            let command = |id: &'static str| ToolbarItem::new(id, id).icon(IconName::Settings);
            SidebarLayout::new(a, "frame")
                .rail(tag("rail").h_full())
                .sidebar(tag("links"))
                .menu_footer_items([command("one")])
                .menu_footer_status_items([command("two")])
                .menu_footer_align(align)
                .into_any_element()
        });
        let menu = at(&mut app, handle, &["frame", "menu"]);
        let (one, two) =
            (at(&mut app, handle, &["frame", "menu-tools", "one"]), at(&mut app, handle, &["frame", "menu-tools", "two"]));
        assert_eq!(one.size, two.size);
        assert!(two.left() - one.right() < px(12.), "{align:?}");
        // The menu's own edge line is inside its bounds.
        let (before, after) = (one.left() - menu.left(), menu.right() - px(1.) - two.right());
        assert_eq!(if align == SidebarFootAlign::Start { before } else { after }, px(10.), "{align:?}");
    }
}

/// Too short for its names, the rail draws the glyphs alone, and gets them back when it is taller.
#[test]
fn a_rail_too_short_for_its_names_draws_the_glyphs_alone() {
    let tall = Rc::new(Cell::new(600.));
    let height = tall.clone();
    let (mut app, handle) = open((400., 700.), Density::Compact, MotionLevel::Calm, move |a| {
        let items = ["one", "two", "three", "four", "five", "six"].map(|id| SidebarRailItem::new(id, id).icon(IconName::Star));
        div().h(px(height.get())).child(SidebarRail::new(a, "rail", "Areas", items).show_labels(true)).into_any_element()
    });
    let mut tile = |to: f32| {
        tall.set(to);
        step(&mut app, handle, |_, _| ());
        at(&mut app, handle, &["rail", "three"]).size
    };
    assert_eq!(tile(600.), size(px(56.), px(56.)), "a glyph over its name");
    let shorter = tile(384.);
    assert!(shorter.width == px(56.) && shorter.height < px(56.) && shorter.height >= px(48.), "every tile gives up some height");
    assert_eq!(tile(320.), size(px(36.), px(36.)), "no room for a name");
    assert_eq!(tile(320.), size(px(36.), px(36.)), "it does not alternate");
    assert_eq!(tile(600.), size(px(56.), px(56.)), "the names are back");
}

#[test]
fn an_application_sizes_its_rail_in_pixels() {
    let (mut app, handle) = open((400., 600.), Density::Compact, MotionLevel::Calm, |a| {
        let items = ["one", "two"].map(|id| SidebarRailItem::new(id, id).icon(IconName::Star));
        SidebarRail::new(a, "rail", "Areas", items).item_size(px(50.)).rail_padding(px(6.)).item_gap(px(3.)).into_any_element()
    });
    let (one, two) = (at(&mut app, handle, &["rail", "one"]), at(&mut app, handle, &["rail", "two"]));
    assert_eq!(one.size, size(px(50.), px(50.)));
    assert_eq!(two.top() - one.bottom(), px(3.));
    // The tile, the room on both sides and the edge.
    assert_eq!(at(&mut app, handle, &["rail"]).size.width, px(63.));
}

/// The selected surface leaves from the destination it was on and lands on the new one.
#[test]
fn the_selected_surface_travels_between_destinations() {
    let current = Rc::new(Cell::new("one"));
    let now = current.clone();
    let (mut app, handle) = open((400., 600.), Density::Compact, MotionLevel::Tactile, move |a| {
        let items = ["one", "two", "three"].map(|id| SidebarRailItem::new(id, id).icon(IconName::Star));
        SidebarRail::new(a, "rail", "Areas", items).current_id(now.get()).into_any_element()
    });
    let surface = |app: &mut HeadlessAppContext| {
        let tile = at(app, handle, &["rail", "one"]);
        app.update_window(handle, |_, window, cx| {
            let selected = Appearance::initialize(cx, Scheme::Light).palette().selected.gpui();
            let scale = window.scale_factor();
            let found: Vec<_> = window
                .painted_quads()
                .iter()
                .filter(|quad| quad.background.as_solid() == Some(selected) && quad.bounds.size == tile.scale(scale).size)
                .filter(|quad| quad.content_mask.bounds.contains(&quad.bounds.center()))
                .map(|quad| quad.bounds.origin)
                .collect();
            assert_eq!(found.len(), 1, "one surface at a time");
            (found[0], scale)
        })
        .unwrap()
    };
    let (one, three) = (at(&mut app, handle, &["rail", "one"]), at(&mut app, handle, &["rail", "three"]));
    let (rest, scale) = surface(&mut app);
    assert_eq!(rest, one.scale(scale).origin);
    current.set("three");
    step(&mut app, handle, |_, _| ());
    assert_eq!(surface(&mut app).0, one.scale(scale).origin, "it leaves from the one it was on");
    app.advance_clock(Duration::from_secs(2));
    step(&mut app, handle, |_, _| ());
    assert_eq!(surface(&mut app).0, three.scale(scale).origin, "and lands on the new one");
}

/// An application with a page for each area. Requests and Tools own a menu; Tools is one alone.
struct Areas {
    current: Rc<RefCell<&'static str>>,
    told: Rc<RefCell<Vec<&'static str>>>,
}

impl Areas {
    fn new() -> Self {
        Self { current: Rc::new(RefCell::new("requests")), told: Rc::default() }
    }

    fn layout(&self, a: &Appearance) -> SidebarLayout {
        let area = |id: &'static str, label: &'static str| {
            let (current, told) = (self.current.clone(), self.told.clone());
            PrimaryNavigationItem::new(id, label).icon(IconName::Star).on_select(move |_, _| {
                told.borrow_mut().push(id);
                if id != "tools" {
                    *current.borrow_mut() = id;
                }
            })
        };
        SidebarLayout::new(a, "frame")
            .navigation([
                area("home", "Home").href("/"),
                area("requests", "Requests").href("/requests").menu(true),
                area("tools", "Tools"),
                area("logs", "Logs").href("/logs"),
            ])
            .footer_navigation([area("team", "Team").href("/team").badge(3), area("keys", "Keys").href("/keys").badge(4)])
            .current_id(*self.current.borrow())
            .sidebar_with(|panel, _, _| text(if panel.area().is_some_and(|area| area.as_ref() == "tools") { "tools" } else { "links" }))
            .child(text("page"))
    }
}

#[test]
fn an_area_opens_and_folds_its_menu() {
    let areas = Rc::new(Areas::new());
    let drawn = areas.clone();
    let (mut app, handle) = open((1280., 800.), Density::Compact, MotionLevel::Calm, move |a| drawn.layout(a).into_any_element());
    let menu = ["frame", "menu"];
    let expanded = |app: &mut HeadlessAppContext, id: &'static str| {
        look(app, handle, |window| window.find(part(&["frame", "rail", id])).expanded())
    };
    // The page the person is on brings its menu.
    assert_eq!(says(&mut app, handle, &menu).as_deref(), Some("Requests"));
    assert_eq!((expanded(&mut app, "requests"), expanded(&mut app, "tools")), (Some(true), Some(false)));
    assert_eq!(expanded(&mut app, "home"), None, "a page without a menu has none to announce");
    assert!(!there(&mut app, handle, &["frame", "dock"]), "a wide window has a rail and no dock");

    // Choosing it again folds the menu, and once more opens it.
    press(&mut app, handle, &["frame", "rail", "requests"]);
    assert!(!there(&mut app, handle, &menu));
    press(&mut app, handle, &["frame", "rail", "requests"]);
    assert!(there(&mut app, handle, &menu) && there(&mut app, handle, &["links"]));
    // An area that is a menu alone opens it over the same page.
    press(&mut app, handle, &["frame", "rail", "tools"]);
    assert_eq!(says(&mut app, handle, &menu).as_deref(), Some("Tools"));
    assert!(there(&mut app, handle, &["tools"]));
    assert_eq!(*areas.current.borrow(), "requests");
    press(&mut app, handle, &["frame", "menu", "toggle"]);
    assert!(!there(&mut app, handle, &menu));
    // A page without a menu takes the open one away, and a page with one brings it back.
    press(&mut app, handle, &["frame", "rail", "tools"]);
    press(&mut app, handle, &["frame", "rail", "home"]);
    assert!(!there(&mut app, handle, &menu));
    press(&mut app, handle, &["frame", "rail", "requests"]);
    assert_eq!(says(&mut app, handle, &menu).as_deref(), Some("Requests"));
    assert_eq!(*areas.told.borrow(), ["requests", "requests", "tools", "tools", "home", "requests"]);
}

#[test]
fn a_narrow_window_has_a_dock_and_the_menu_over_the_page() {
    let areas = Rc::new(Areas::new());
    let drawn = areas.clone();
    let (mut app, handle) = open((600., 800.), Density::Compact, MotionLevel::Calm, move |a| drawn.layout(a).into_any_element());
    let (menu, more) = (["frame", "menu"], ["frame", "dock", "\0more"]);
    assert!(!there(&mut app, handle, &["frame", "rail"]) && !there(&mut app, handle, &menu));
    let dock = at(&mut app, handle, &["frame", "dock"]);
    assert_eq!((dock.left(), dock.right(), dock.bottom()), (px(0.), px(600.), px(800.)));
    // Four areas, and More with what waits in the others.
    assert!(there(&mut app, handle, &["frame", "dock", "logs"]) && !there(&mut app, handle, &["frame", "dock", "team"]));
    assert_eq!(says(&mut app, handle, &more).as_deref(), Some("More, 7 notifications"));

    press(&mut app, handle, &["frame", "dock", "requests"]);
    let sheet = at(&mut app, handle, &menu);
    assert_eq!((sheet.left(), sheet.top(), sheet.size.width), (px(0.), px(0.), px(320.)));
    assert_eq!(sheet.bottom(), dock.top(), "the dock stays in reach");
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    assert!(!there(&mut app, handle, &menu));
    // The focus goes back to the area that opened it, so Enter there opens it again.
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert_eq!(says(&mut app, handle, &menu).as_deref(), Some("Requests"));
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    assert!(!there(&mut app, handle, &menu));

    // A press on the page closes it too.
    press(&mut app, handle, &["frame", "dock", "tools"]);
    assert_eq!(says(&mut app, handle, &menu).as_deref(), Some("Tools"));
    step(&mut app, handle, |window, cx| window.click_at(part(&["frame", "scrim"]), point(px(500.), px(300.)), cx));
    assert!(!there(&mut app, handle, &menu));

    // More lists the areas the dock has no room for.
    press(&mut app, handle, &more);
    assert_eq!(says(&mut app, handle, &menu).as_deref(), Some("More"));
    assert_eq!(says(&mut app, handle, &["frame", "rest", "team"]).as_deref(), Some("Team, 3 notifications"));
    press(&mut app, handle, &["frame", "rest", "team"]);
    assert!(!there(&mut app, handle, &menu));
    assert_eq!(*areas.current.borrow(), "team");
    let marked = look(&mut app, handle, |window| window.find(part(&more)).selected());
    assert_eq!(marked, Some(true), "the page is one of those in More");
}

#[test]
fn a_panel_without_room_is_a_drawer_and_one_shows_at_a_time() {
    let open_panels = Rc::new(Cell::new((true, true)));
    let layout = |open: &Rc<Cell<(bool, bool)>>| {
        let open = open.clone();
        move |a: &Appearance| {
            let (second, bottom) = (open.clone(), open.clone());
            Areas::new()
                .layout(a)
                .secondary_panel(text("schema"))
                .secondary_panel_label("Schema")
                .secondary_panel_open(open.get().0)
                .on_secondary_panel_open_change(move |open, _, _| second.set((open, second.get().1)))
                .bottom_panel(text("log"))
                .bottom_panel_label("Log")
                .bottom_panel_open(open.get().1)
                .on_bottom_panel_open_change(move |open, _, _| bottom.set((bottom.get().0, open)))
                .into_any_element()
        }
    };
    // Room for the log, and none for the schema.
    let (mut app, handle) = open((900., 800.), Density::Compact, MotionLevel::Calm, layout(&open_panels));
    let drawer = ["frame", "secondary-panel", "panel"];
    assert!(there(&mut app, handle, &["frame", "bottom-panel"]));
    assert!(!there(&mut app, handle, &["frame", "secondary-panel"]));
    assert_eq!(at(&mut app, handle, &drawer).right(), px(900.));
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    assert_eq!(open_panels.get(), (false, true));
    assert!(!there(&mut app, handle, &drawer));

    drop(app);
    // In a narrower one the first of them stays, and the application hears that the other closed.
    open_panels.set((true, true));
    let (mut app, handle) = open((600., 800.), Density::Compact, MotionLevel::Calm, layout(&open_panels));
    assert_eq!(open_panels.get(), (true, false));
    assert!(there(&mut app, handle, &drawer) && !there(&mut app, handle, &["frame", "bottom-panel", "panel"]));
}

#[test]
fn a_menu_and_a_page_alone_are_two_regions() {
    let (mut app, handle) = open((1200., 700.), Density::Compact, MotionLevel::Calm, |a| {
        let regions = |id: &'static str| SidebarLayout::new(a, id).main(false).sidebar(text("filters")).child(text("results"));
        div().flex().flex_col().child(regions("wide")).child(div().w(px(500.)).child(regions("tight"))).into_any_element()
    });
    let (menu, page) = (at(&mut app, handle, &["wide", "menu"]), at(&mut app, handle, &["wide", "main"]));
    assert!(menu.top() == page.top() && menu.right() < page.left());
    assert!((page.size.width - menu.size.width * 3.).abs() <= px(3.), "a quarter and three");
    let (menu, page) = (at(&mut app, handle, &["tight", "menu"]), at(&mut app, handle, &["tight", "main"]));
    assert!(menu.bottom() < page.top());
    assert_eq!((menu.size.width, page.size.width), (px(500.), px(500.)));
    let role = look(&mut app, handle, |window| window.find(part(&["wide", "main"])).role());
    assert_eq!(role, Some(Role::Group), "the page around it has the main landmark");
}

#[test]
fn a_layout_that_cannot_be_drawn_says_why() {
    let (mut app, handle) = open((900., 700.), Density::Compact, MotionLevel::Calm, |a| {
        Areas::new().layout(a).current_id("nowhere").into_any_element()
    });
    assert!(there(&mut app, handle, &["frame"]) && !there(&mut app, handle, &["frame", "rail"]));
}

fn databases(a: &Appearance) -> SidebarLayout {
    use super::{CategoryFilterOption, FilterGroup, SidebarMenu, SidebarNavigationItem};
    let menu = SidebarMenu::new()
        .subtitle("Production workspace")
        .links([
            SidebarNavigationItem::new("all", "All databases"),
            SidebarNavigationItem::new("backups", "Backups"),
        ])
        .current_id("all")
        .search("Find databases")
        .filters([FilterGroup::new("env", "Environment", [
            CategoryFilterOption::new("prod", "Production").count(7),
            CategoryFilterOption::new("stage", "Staging").count(4),
        ])])
        .clearable(true)
        .footer_actions([ToolbarItem::new("sync", "Refresh").icon(IconName::Star)])
        .footer_status("11 databases");
    SidebarLayout::new(a, "frame")
        .navigation([PrimaryNavigationItem::new("databases", "Databases").href("/databases").icon(IconName::Database)])
        .current_id("databases")
        .rail_id("areas")
        .panel_id("context")
        .menu(menu)
        .child(text("page"))
}

#[test]
fn one_menu_keeps_its_search_filters_and_width_when_folded() {
    let (mut app, handle) = open((1100., 680.), Density::Compact, MotionLevel::Calm, |a| databases(a).into_any_element());
    let button = ["context", "toggle"];
    let tool = ["context", "panel", "tools", "toggle-filters"];
    let choice = ["context", "panel", "group", "env", "stage"];
    let main = ["frame", "main"];
    assert!(!there(&mut app, handle, &["frame", "menu-title"]));
    assert!(there(&mut app, handle, &["areas", "databases"]));
    let title = at(&mut app, handle, &["context", "panel", "title"]);
    let subtitle = at(&mut app, handle, &["context", "panel", "subtitle"]);
    let search = at(&mut app, handle, &["context", "panel", "search"]);
    let links = at(&mut app, handle, &["context", "panel", "links"]);
    assert!(title.bottom() <= subtitle.top() && subtitle.bottom() <= search.top() && search.bottom() <= links.top());
    assert!(links.bottom() <= at(&mut app, handle, &choice).top());
    assert!(at(&mut app, handle, &tool).bottom() > px(620.));
    let from = at(&mut app, handle, &["context", "grip"]).center();
    step(&mut app, handle, |window, cx| window.drag(from, point(from.x + px(32.), from.y), cx));
    assert_eq!(at(&mut app, handle, &["context"]).size.width, px(304.));
    step(&mut app, handle, |window, cx| window.press("right", cx));
    assert_eq!(at(&mut app, handle, &["context"]).size.width, px(312.));
    press(&mut app, handle, &choice);
    press(&mut app, handle, &["context", "panel", "search"]);
    step(&mut app, handle, |window, cx| window.input("orders", cx));
    assert_eq!(says(&mut app, handle, &tool).as_deref(), Some("Hide filters (2)"));
    let before = at(&mut app, handle, &main).size.width;
    press(&mut app, handle, &button);
    assert!(!there(&mut app, handle, &["context"]));
    assert_eq!(at(&mut app, handle, &main).size.width, before + px(312.));
    assert_eq!(says(&mut app, handle, &button).as_deref(), Some("Show Databases"));
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    assert_eq!(at(&mut app, handle, &main).size.width, before);
    assert_eq!(says(&mut app, handle, &tool).as_deref(), Some("Hide filters (2)"));
    press(&mut app, handle, &["context", "panel", "tools", "clear-filters"]);
    assert_eq!(says(&mut app, handle, &tool).as_deref(), Some("Hide filters"));
    press(&mut app, handle, &["areas", "databases"]);
    assert!(!there(&mut app, handle, &choice));
    press(&mut app, handle, &button);
    assert!(there(&mut app, handle, &choice));
}

#[test]
fn a_narrow_menu_keeps_selection_and_disclosure_across_dismissal() {
    let (mut app, handle) = open((390., 740.), Density::Compact, MotionLevel::Calm, |a| databases(a).into_any_element());
    let opener = ["frame", "dock", "databases"];
    let choice = ["context", "panel", "group", "env", "stage"];
    let group = ["context", "panel", "group", "env", "trigger"];
    press(&mut app, handle, &opener);
    assert!(!there(&mut app, handle, &["context", "grip"]));
    assert!(!there(&mut app, handle, &["frame", "menu-title"]));
    press(&mut app, handle, &choice);
    press(&mut app, handle, &group);
    press(&mut app, handle, &["context", "panel", "commands", "close-menu"]);
    assert!(!there(&mut app, handle, &["context"]));
    press(&mut app, handle, &opener);
    assert!(!there(&mut app, handle, &choice));
    press(&mut app, handle, &group);
    assert!(there(&mut app, handle, &choice));
    let tool = ["context", "panel", "tools", "toggle-filters"];
    assert_eq!(says(&mut app, handle, &tool).as_deref(), Some("Hide filters (1)"));
    press(&mut app, handle, &tool);
    assert!(!there(&mut app, handle, &choice));
    assert!(there(&mut app, handle, &["context", "panel", "links"]));
    assert!(there(&mut app, handle, &["context", "panel", "search"]));
}

#[test]
fn custom_rail_and_panel_have_independent_controlled_edges() {
    use super::{PanelSizing, SidebarSide};
    let width = Rc::new(Cell::new(px(280.)));
    let visible = Rc::new(Cell::new(true));
    let (w, v) = (width.clone(), visible.clone());
    let (mut app, handle) = open((1100., 700.), Density::Compact, MotionLevel::Calm, move |a| {
        let (w, v) = (w.clone(), v.clone());
        SidebarLayout::new(a, "custom")
            .rail(tag("rail-content").h_full())
            .rail_id("rail")
            .rail_open(v.get())
            .on_rail_open_change(move |next, _, _| v.set(next))
            .sidebar(text("links"))
            .panel_id("menu")
            .side(SidebarSide::End)
            .panel_sizing(PanelSizing { min: px(240.), initial: px(260.), max: px(320.) })
            .panel_width(w.get())
            .on_panel_width_change(move |next, _, _| w.set(next))
            .resizable(true)
            .child(text("page"))
            .into_any_element()
    });
    let from = at(&mut app, handle, &["menu", "grip"]).center();
    step(&mut app, handle, |window, cx| window.drag(from, point(from.x - px(90.), from.y), cx));
    assert_eq!(width.get(), px(320.));
    for (key, value) in [("right", 312.), ("home", 240.), ("end", 320.), ("enter", 260.)] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
        assert_eq!(width.get(), px(value));
        assert_eq!(at(&mut app, handle, &["menu"]).size.width, px(value));
    }
    press(&mut app, handle, &["menu", "toggle"]);
    assert!(!there(&mut app, handle, &["links"]));
    press(&mut app, handle, &["rail", "toggle"]);
    assert!(!visible.get());
    assert_eq!(at(&mut app, handle, &["custom", "main"]).size.width, px(1100.));
    press(&mut app, handle, &["menu", "toggle"]);
    assert!(there(&mut app, handle, &["links"]));
    press(&mut app, handle, &["rail", "toggle"]);
    assert!(visible.get());
}

#[test]
fn a_late_menu_uses_the_current_route_and_honours_controlled_values() {
    use super::{CategoryFilterOption, FilterGroup, FilterValues, SidebarMenu};
    let ready = Rc::new(Cell::new(false));
    let changed = Rc::new(Cell::new(false));
    let (show, heard) = (ready.clone(), changed.clone());
    let (mut app, handle) = open((960., 600.), Density::Compact, MotionLevel::Calm, move |a| {
        let layout = SidebarLayout::new(a, "frame")
            .navigation([PrimaryNavigationItem::new("db", "Databases").href("/db")])
            .current_id("db")
            .resizable(false)
            .panel_id("context")
            .child(text("page"));
        if !show.get() {
            return layout.into_any_element();
        }
        let heard = heard.clone();
        let menu = SidebarMenu::new()
            .title("Databases")
            .filters([FilterGroup::new("env", "Environment", [CategoryFilterOption::new("stage", "Staging")])])
            .value(FilterValues::new())
            .show_active(true)
            .on_value_change(move |next, _, _| heard.set(!next.is_empty()));
        layout.menu(menu).into_any_element()
    });
    assert!(!there(&mut app, handle, &["context"]));
    ready.set(true);
    step(&mut app, handle, |_, _| ());
    assert!(!there(&mut app, handle, &["context", "grip"]));
    press(&mut app, handle, &["context", "panel", "group", "env", "stage"]);
    assert!(changed.get());
    assert!(!there(&mut app, handle, &["context", "panel", "tag", "env: stage"]));
    press(&mut app, handle, &["context", "panel", "commands", "close-menu"]);
    assert!(!there(&mut app, handle, &["context"]));
    press(&mut app, handle, &["frame", "rail", "db"]);
    assert!(there(&mut app, handle, &["context"]));
}
