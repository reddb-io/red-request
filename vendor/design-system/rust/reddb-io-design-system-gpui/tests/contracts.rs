use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, Disableable};
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, Entity, HeadlessAppContext, InteractiveElement,
    ElementId, IntoElement, ParentElement, Render, Role, ScrollStrategy, SharedString,
    StatefulInteractiveElement, Styled, Task, TestSupportExt, UniformListScrollHandle, Window,
    WindowBounds, WindowOptions, div, point, px, size,
};
use reddb_design_system_gpui::gpui as gpui_kit;
use reddb_design_system_gpui::{
    BrandAssets, DesignSystemBundle, DesignSystemError, ThemeDirection,
    app::{
        ApplicationWorkspace, BottomNavigation, BottomNavigationItem, CategoryPreview, ChangeReview, EntityInspector,
        EntityJourney, Filter, GateState, InspectorEntity, JourneyStage, JourneyState, Menubar, MenubarMenu, OrderHistory,
        OrderHistoryEntry, PhaseGate, PhaseSummary, PlaybackControls, ProductList, ProductListItem, ProductQuickview,
        PromptComposer, PromptComposerStatus, ReviewChange, ReviewState, ShoppingCart, ShoppingCartItem, SidebarPanel,
        SidebarRail, SidebarRailItem, TaskCard, TaskList, TaskListItem, TaskState, ToolActivity, ToolStep, ToolStepStatus,
        Toolbar, ToolbarItem,
    },
    base::{
        Appearance, Button, ButtonStyle, CarouselSlide, CollectionState, Density, Heading, IconName, MenuAction, NavigationMenu,
        NavigationMenuEntry, NavigationMenuLink, NavigationMenuSection, Scheme, Text, ToggleOption,
    },
    data::{
        CodeField, DataColumn, DataTable, DeveloperPanel, DeveloperRequest, DeveloperRequestInspector, DiffExplorer,
        DiffExplorerEntry, DocumentViewer, EventPoint, EventSeries, EventSeriesExplorer, Graph, GraphData, GraphEdge,
        GraphExplorer, GraphNode, GraphQuery, KeyValueExplorer, KvEntry,
        QueueExplorer, QueueMessage, StatsExplorer, StatsMetric, Table, TableCell, TableError, TerminalInteraction,
        TerminalPhase, TerminalSession, VectorExplorer, VectorRow,
    },
    marketing::{
        BackgroundVideo, BlogArchive, BlogArchivePost, BlogCarousel, BlogCarouselItem, CategoryChipItem, CategoryChipNav,
        Faq, FaqItem, FlipCard, HoverGallery, HoverGalleryItem, Megamenu, MegamenuGroup, MegamenuPrimaryAction,
        MegamenuVariant, NewsletterSignup, NewsletterSignupStatus, ParallaxLayer, ParallaxScene, PerspectiveCarousel,
        ScrollDeck, ScrollDeckSlide, TextRotate, TextRotatePhrase, Typing,
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

fn app() -> HeadlessAppContext {
    let text = gpui_kit::platform::current_platform(true).text_system();
    HeadlessAppContext::with_asset_source(text, Arc::new(reddb_design_system_gpui::Assets))
}

const EXPORTED_TOKENS: &str = include_str!("../assets/tokens.json");

fn exported_brand() -> BrandAssets {
    BrandAssets::new(
        include_bytes!("../assets/SpaceGrotesk.ttf").as_slice(),
        include_bytes!("../assets/JetBrainsMono.ttf").as_slice(),
        include_bytes!("../assets/reddb-horizontal-color-h128.png").as_slice(),
        include_bytes!("../assets/reddb-horizontal-inverse-h128.png").as_slice(),
    )
}

#[test]
fn an_incompatible_or_inconsistent_export_is_rejected() {
    let incompatible = r#"{"schema_version":99}"#;
    assert!(matches!(
        DesignSystemBundle::from_json(incompatible, BrandAssets::bundled()),
        Err(DesignSystemError::UnsupportedSchema(99))
    ));
    let mut tokens: serde_json::Value = serde_json::from_str(EXPORTED_TOKENS).unwrap();
    tokens["gpui_theme"]["themes"][0]["colors"]["background"] = "#eeddaa".into();
    assert!(matches!(
        DesignSystemBundle::from_json(&tokens.to_string(), BrandAssets::bundled()),
        Err(DesignSystemError::InvalidContract(detail)) if detail.contains("light GPUI color background")
    ));
    tokens["spacing"]["compact"]["row"] = 0.into();
    assert!(matches!(
        DesignSystemBundle::from_json(&tokens.to_string(), BrandAssets::bundled()),
        Err(DesignSystemError::InvalidContract(detail)) if detail.contains("compact")
    ));
}

struct ConsumerWorkspace {
    table_density: Density,
    appearance: Appearance,
    workspace: ApplicationWorkspace,
    grid: DataTable,
}

impl Render for ConsumerWorkspace {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let appearance = &self.appearance;
        let table_appearance = appearance.region(Some(self.table_density));
        appearance.canvas().size_full().child(
            self.workspace
                .frame(appearance)
                .toolbar(appearance.button("add", "Adicionar", ButtonStyle::Primary, None))
                .content(self.grid.render(
                    &table_appearance,
                    "Sem registros",
                    window,
                    |_, _, _| {},
                )),
        )
    }
}

#[test]
fn a_consumer_installs_an_export_and_composes_base_app_and_data() {
    assert!(DesignSystemBundle::from_json(EXPORTED_TOKENS, exported_brand()).is_ok());
    let mut document: serde_json::Value = serde_json::from_str(EXPORTED_TOKENS).unwrap();
    document["revision"] = "consumer-fixture".into();
    if let Some(alternate) = document.get_mut("alternate_theme") {
        alternate["revision"] = "consumer-fixture".into();
    }
    document["spatial_roles"]["compact"]["control_height_md"] = 30.into();
    document["spatial_roles"]["compact"]["table_row"] = 36.into();
    for (index, (scheme, color)) in [("light", "#fcfaee"), ("dark", "#111227")]
        .into_iter()
        .enumerate()
    {
        document["gpui_theme"]["themes"][index]["colors"]["background"] = color.into();
        document["palettes"][scheme]["canvas"] = color.into();
    }
    let colors = [0xfcfaeeff, 0x111227ff];

    let mut app = app();
    let (handle, view) = app.update(|cx| {
        let malformed = BrandAssets::new(Vec::new(), Vec::new(), vec![1], vec![2]);
        let bad_bundle = DesignSystemBundle::from_json(&document.to_string(), malformed).unwrap();
        assert!(matches!(
            Appearance::install(cx, Scheme::Light, bad_bundle),
            Err(DesignSystemError::InvalidBrand {
                asset: "light mark",
                ..
            })
        ));
        let bundle =
            DesignSystemBundle::from_json(&document.to_string(), exported_brand()).unwrap();
        assert_eq!(bundle.source().revision, "consumer-fixture");
        let appearance = Appearance::install(cx, Scheme::Light, bundle).unwrap();
        assert!(matches!(
            Appearance::install(cx, Scheme::Dark, DesignSystemBundle::bundled()),
            Err(DesignSystemError::AlreadyInstalled)
        ));
        gpui_kit::open_window(options(), cx, |_, cx| {
            cx.new(|cx| ConsumerWorkspace {
                table_density: Density::Compact,
                appearance,
                workspace: ApplicationWorkspace::new("consumer-workspace", "Catálogo", "Itens", cx),
                grid: DataTable::new(
                    "resources",
                    "Recursos",
                    vec![DataColumn::new("Nome")],
                    vec![vec!["Catálogo RedDB".into()]],
                    cx,
                )
                .unwrap(),
            })
        })
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        for (scheme, color) in Scheme::ALL.into_iter().zip(colors) {
            view.update(cx, |view, cx| {
                assert_eq!(view.appearance.source().revision, "consumer-fixture");
                view.appearance.set_scheme(scheme, cx);
                cx.notify();
            });
            window.render_frame(cx);
            let fill = gpui_kit::rgba(color).into();
            assert_eq!(cx.theme().background, fill);
            assert!(window.painted_quads().iter().any(|quad| {
                quad.background.as_solid() == Some(fill)
                    && quad.bounds.size.width.as_f32() >= 500.
                    && quad.bounds.size.height.as_f32() >= 300.
            }));
            // Application opens at Compact, read from the export.
            assert_eq!(window.find("add").bounds().size.height, px(30.));
            // An export's own density role reaches its region and the rows of its tables.
            assert_eq!(
                view.read(cx)
                    .appearance
                    .region(Some(Density::Compact))
                    .spatial()
                    .control_height_md(),
                px(30.)
            );
            for (density, height) in [(Density::Tiny, 28.), (Density::Compact, 36.)] {
                view.update(cx, |view, cx| {
                    view.table_density = density;
                    cx.notify();
                });
                window.render_frame(cx);
                let rows = window.find_all_by_role(Role::Row);
                assert_eq!(rows.len(), 2);
                // The heading keeps the pixel of the rule under it.
                let heights: Vec<_> = rows.iter().map(|row| row.bounds().size.height).collect();
                assert_eq!(heights[0] + heights[1], px(height * 2.), "{density:?}: {heights:?}");
            }
            assert_eq!(
                window.find_by_label("Catálogo RedDB").role(),
                Some(Role::Cell)
            );
        }
    })
    .unwrap();
}

struct CommandSurface {
    appearance: Appearance,
    workspace: ApplicationWorkspace,
    destination: SharedString,
    command: Option<usize>,
}

impl Render for CommandSurface {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let select = cx.listener(|view, id: &SharedString, _, cx| {
            view.destination = id.clone();
            cx.notify();
        });
        let rail = SidebarRail::new(
            a,
            "rail",
            "Workspace",
            [
                SidebarRailItem::new("temporary", "Temporários")
                    .icon(IconName::Code)
                    .badge(125)
                    .badge_label("125 notificações"),
                SidebarRailItem::new("unavailable", "Unavailable").icon(IconName::Code).disabled(true),
                SidebarRailItem::new("saved", "Consultas salvas recentemente").icon(IconName::Database),
            ],
        )
        .show_labels(true)
        .current_id(self.destination.clone())
        .on_select(select);
        let actions = ["Run", "Unavailable", "Describe"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let button = a
                    .button(("action", index), label, ButtonStyle::Outline, None)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.command = Some(index);
                        cx.notify();
                    }));
                ToolbarItem::button(label, button).disabled(index == 1)
            });
        let panel = SidebarPanel::new(a, "panel", "Details").child("Resources");
        let toolbar = Toolbar::new(a, "toolbar", "Commands", actions).plain();
        a.canvas().size_full().child(
            self.workspace
                .frame(a)
                .rail(rail)
                .navigation("Resources", px(120.), panel)
                .toolbar(toolbar)
                .content(
                    div()
                        .id("custom-tool")
                        .test_support()
                        .role(Role::Group)
                        .aria_label("Tools"),
                ),
        )
    }
}

#[test]
fn density_starts_with_the_direction_until_a_region_declares_one() {
    let mut app = app();
    app.update(|cx| {
        let page = Appearance::initialize(cx, Scheme::Light);
        assert_eq!(page.density(), Density::Compact);
        assert_eq!(page.region(None).density(), Density::Compact);
        let pinned = page.region(Some(Density::Comfortable));
        assert_eq!(pinned.region(None).density(), Density::Comfortable);
        assert_eq!(ThemeDirection::Marketing.default_density(), Density::Comfortable);
        assert_eq!(ThemeDirection::Article.default_density(), Density::Comfortable);
        // A delivery with both directions follows the switch, except where pinned.
        if page.set_theme(ThemeDirection::Marketing, cx).is_ok() {
            let dense = page.region(Some(Density::Tiny));
            assert_eq!(page.density(), Density::Comfortable);
            assert_eq!(dense.density(), Density::Tiny);
            page.set_theme(ThemeDirection::Application, cx).unwrap();
            assert_eq!(page.density(), Density::Compact);
        }
        // A document reads at the neutral stop, as on the web.
        if page.set_theme(ThemeDirection::Article, cx).is_ok() {
            assert_eq!(page.density(), Density::Comfortable);
            page.set_theme(ThemeDirection::Application, cx).unwrap();
        }
    });
}

#[test]
fn rail_and_toolbar_navigate_between_enabled_controls_with_one_tab_stop_each() {
    let mut app = app();
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        // Wide enough for the navigation to stand beside the content.
        let mut options = options();
        options.window_bounds = Some(WindowBounds::Windowed(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(960.), px(320.)),
        }));
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|cx| CommandSurface {
                workspace: ApplicationWorkspace::new("tools-workspace", "Tools", "Documents", cx)
                    .embedded(),
                appearance,
                destination: "temporary".into(),
                command: None,
            })
        })
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        for id in [
            "tools-workspace",
            "workspace-navigation",
            "workspace-content",
            "custom-tool",
        ] {
            assert_eq!(window.find(id).role(), Some(Role::Group));
        }
        assert!(window.find_all_by_role(Role::TabList).is_empty());
        assert_eq!(
            window.find("workspace-navigation").bounds().size.width,
            px(120.)
        );
        let destination = |id: &'static str| ElementId::from((ElementId::from("rail"), id));
        let count = || ElementId::from((ElementId::from((ElementId::from("rail"), "badge")), "temporary"));
        let active = window.find(destination("temporary"));
        let longer = window.find(destination("saved"));
        assert_eq!(active.label(), Some("Temporários, 99+ (125 notificações)"));
        assert_eq!(longer.label(), Some("Consultas salvas recentemente"));
        assert_eq!(active.bounds().size, longer.bounds().size);
        let tile = active.bounds();
        let badge = window.find(count()).bounds();
        let top = badge.top() - tile.top();
        let right = tile.right() - badge.right();
        assert!(tile.size.height <= tile.size.width && tile.size.height > px(0.));
        assert!(top >= px(0.) && (top - right).abs() <= px(1.));
        let next = window.find(destination("unavailable")).bounds();
        let tokens: serde_json::Value = serde_json::from_str(EXPORTED_TOKENS).unwrap();
        let gap = px(tokens["trail_gaps"]["compact"].as_f64().unwrap() as f32);
        assert!((next.top() - tile.bottom() - gap).abs() <= px(1.));
        window.press("tab", cx);
        assert_eq!(
            window.find(destination("temporary")).focused(),
            Some(true),
            "Tab should enter the rail"
        );
        window.press("down", cx);
        assert_eq!(
            window.find(destination("saved")).focused(),
            Some(true),
            "Down should skip the disabled destination"
        );
        window.press("enter", cx);
        assert_eq!(view.read(cx).destination, "saved");
        window.press("tab", cx);
        window.press("right", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).command, Some(2));

        gpui_kit::base::LayoutDirection::Rtl.set_global(cx);
        window.render_frame(cx);
        let tile = window.find(destination("temporary")).bounds();
        let badge = window.find(count()).bounds();
        assert!((badge.left() - tile.left() - (badge.top() - tile.top())).abs() <= px(1.));
    })
    .unwrap();
}

fn options() -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(540.), px(320.)),
        })),
        focus: false,
        show: false,
        ..Default::default()
    }
}

struct Controls {
    appearance: Appearance,
    field: Entity<InputState>,
    clicks: usize,
}

impl Controls {
    fn open(
        app: &mut HeadlessAppContext,
        appearance: Appearance,
    ) -> (AnyWindowHandle, Entity<Self>) {
        app.update(|cx| {
            gpui_kit::open_window(options(), cx, |window, cx| {
                cx.new(|cx| Self {
                    appearance,
                    field: cx.new(|cx| InputState::new(window, cx)),
                    clicks: 0,
                })
            })
            .unwrap()
        })
    }
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas()
            .size_full()
            .p(px(16.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .child(
                a.button(
                    "run",
                    "Run",
                    ButtonStyle::Primary,
                    Some(IconName::Play.render(px(12.))),
                )
                .on_click(cx.listener(|view, _, _, cx| {
                    view.clicks += 1;
                    cx.notify();
                })),
            )
            .child(
                a.button("disabled", "Disabled", ButtonStyle::Outline, None)
                    .disabled(true)
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.clicks += 100;
                        cx.notify();
                    })),
            )
            .child(a.field("query", &self.field, "Query"))
    }
}

#[test]
fn controls_follow_local_density_and_share_scheme_across_windows() {
    let mut app = app();
    let appearance = app.update(|cx| {
        let first = Appearance::initialize(cx, Scheme::Dark);
        let second = Appearance::initialize(cx, Scheme::Light);
        assert_eq!(second.scheme(), Scheme::Dark);
        assert_eq!(cx.theme().background, first.palette().canvas.gpui());
        first
    });
    let (main, main_view) = Controls::open(&mut app, appearance.clone());
    let (other, other_view) = Controls::open(&mut app, appearance.region(Some(Density::Spacious)));
    app.update_window(main, |_, window, cx| {
        appearance.set_scheme(Scheme::Light, cx);
        let tokens: serde_json::Value = serde_json::from_str(EXPORTED_TOKENS).unwrap();
        for scheme in Scheme::ALL {
            appearance.set_scheme(scheme, cx);
            for (density, height) in [
                (Density::Tiny, 24.),
                (Density::Compact, 28.),
                (Density::Comfortable, 32.),
                (Density::Spacious, 40.),
            ] {
                main_view.update(cx, |view, cx| {
                    view.appearance = appearance.region(Some(density));
                    cx.notify();
                });
                window.render_frame(cx);
                let button = window.find("run");
                assert_eq!(button.label(), Some("Run"));
                assert_eq!(button.bounds().size.height, px(height));
                let icon = window.within("run").find("workspace-button-icon").bounds();
                let inset = tokens["control_insets"][density.key()].as_f64().unwrap() as f32;
                assert_eq!(icon.left() - button.bounds().left(), px(inset + 1.));
                assert_eq!(window.find("query").bounds().size.height, px(height));
            }
        }
        window.click("run", cx);
        window.press("tab", cx);
        window.render_frame(cx);
        window.press("enter", cx);
        window.press("space", cx);
        window.click("disabled", cx);
        assert_eq!(main_view.read(cx).clicks, 3);
    })
    .unwrap();
    app.update_window(other, |_, window, cx| {
        window.render_frame(cx);
        let appearance = &other_view.read(cx).appearance;
        assert_eq!(appearance.scheme(), Scheme::Dark);
        assert_eq!(appearance.density(), Density::Spacious);
        assert_eq!(window.find("query").bounds().size.height, px(40.));
        assert_eq!(cx.theme().background, appearance.palette().canvas.gpui());
        assert!(window.painted_quads().iter().any(|quad| {
            quad.bounds.size.width.as_f32() >= 500.
                && quad.bounds.size.height.as_f32() >= 250.
                && quad.background.as_solid() == Some(appearance.palette().canvas.gpui())
        }));
    })
    .unwrap();
}

#[test]
fn malformed_table_data_returns_an_error() {
    assert!(matches!(
        Table::new("test", "Test", [] as [&str; 0], vec![]),
        Err(TableError::NoColumns)
    ));
    assert!(matches!(
        Table::new(
            "test",
            "Test",
            ["A", "B"],
            vec![vec![TableCell::new("Cell", |_| div().child("Cell"))]],
        ),
        Err(TableError::ColumnCount {
            row: 1,
            expected: 2,
            actual: 1
        })
    ));
}

struct TableView {
    appearance: Appearance,
    table: Table,
}

impl Render for TableView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.appearance
            .canvas()
            .size_full()
            .flex()
            .flex_col()
            .child(self.table.render(&self.appearance, "No rows"))
    }
}

#[test]
fn a_large_table_only_renders_rows_near_its_viewport() {
    const ROWS: usize = 20_000;
    let painted_cells = Rc::new(Cell::new(0));
    let rows = (0..ROWS)
        .map(|index| {
            let text = SharedString::from(format!("row {index}"));
            let calls = painted_cells.clone();
            vec![TableCell::new(text.clone(), move |_| {
                calls.set(calls.get() + 1);
                div().child(text.clone())
            })]
        })
        .collect();
    let scroll = UniformListScrollHandle::new();
    let table = Table::new("large-table", "Large table", ["#"], rows)
        .unwrap()
        .track_scroll(&scroll);
    let mut app = app();
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |_, cx| {
            cx.new(|_| TableView { appearance, table })
        })
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let header = window.find("column-headings").bounds();
        // At rest the headings cast no scroll shadow.
        assert!(window.try_find("scroll-shadow").is_none());
        assert_eq!(window.find_by_label("row 0").role(), Some(Role::Cell));
        assert!(window.find_all_by_role(Role::Row).len() < 30);
        let initial_count = painted_cells.get();
        assert!(initial_count < 40);
        painted_cells.set(0);
        scroll.scroll_to_item_strict(18_000, ScrollStrategy::Top);
        window.render_frame(cx);
        assert_eq!(window.find_by_label("row 18000").role(), Some(Role::Cell));
        assert_eq!(window.find("column-headings").bounds(), header);
        // Rows have passed under the headings: they cast it, over the rows' top edge.
        window.render_frame(cx);
        let shade = window.find("scroll-shadow").bounds();
        assert_eq!(shade.origin.y, header.origin.y + header.size.height);
        assert!(
            painted_cells.get() < 40,
            "{} cells created for a frame",
            painted_cells.get()
        );
        println!(
            "{ROWS} rows | {initial_count} cell views initially | {} after scrolling",
            painted_cells.get()
        );
    })
    .unwrap();
}

struct PagedGrid {
    appearance: Appearance,
    grid: DataTable,
    edit: Option<reddb_design_system_gpui::data::DataTableEdit>,
}

impl Render for PagedGrid {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().downgrade();
        self.appearance.canvas().size_full().child(self.grid.render(
            &self.appearance,
            "Empty",
            window,
            move |event, _, cx| {
                let _ = entity.update(cx, |view, cx| {
                    view.edit = view.grid.handle_event_with_edit(event, &view.appearance);
                    cx.notify();
                });
            },
        ))
    }
}

#[test]
fn paged_grid_paints_stripes_hover_and_active_cell_and_maps_server_queries() {
    let mut app = app();
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |_, cx| {
            cx.new(|cx| PagedGrid {
                appearance,
                grid: DataTable::new(
                    "customers",
                    "Customers",
                    vec![
                        DataColumn::new("Cliente")
                            .sort_field("customer_name")
                            .filter_field("customer_search")
                            .editable(true),
                    ],
                    ["Zoe", "Ana", "Bo", "Li"]
                        .map(|name| vec![name.into()])
                        .into(),
                    cx,
                )
                .unwrap()
                .striped(true)
                .with_page_size(3),
                edit: None,
            })
        })
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        for scheme in Scheme::ALL {
            view.update(cx, |view, cx| {
                view.appearance.set_scheme(scheme, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.hover("column-headings", cx);
            window.render_frame(cx);
            let band = window
                .find(("result", 1usize))
                .bounds()
                .scale(window.scale_factor());
            let fill = |window: &Window| {
                window
                    .painted_quads()
                    .iter()
                    .find(|quad| quad.bounds == band && quad.background.as_solid().is_some())
                    .and_then(|quad| quad.background.as_solid())
                    .unwrap()
            };
            let stripe = fill(window);
            window.hover(("result", 1usize), cx);
            window.render_frame(cx);
            let hovered = fill(window);
            assert_ne!(hovered, stripe);
            view.update(cx, |view, cx| {
                view.grid.set_selected_row(Some(1));
                cx.notify();
            });
            window.render_frame(cx);
            let selected = view.read(cx).appearance.palette().selected.gpui();
            assert_eq!(fill(window), selected);
            window.hover("column-headings", cx);
            window.render_frame(cx);
            assert_eq!(fill(window), selected);
            view.update(cx, |view, cx| {
                view.grid.set_selected_row(None);
                cx.notify();
            });
            window
                .within(("result", 1usize))
                .click(("cell", 0usize), cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).grid.active_cell(), Some((1, 0)));
            let focus = view
                .read(cx)
                .appearance
                .workspace_colors()
                .focus
                .gpui()
                .opacity(0.15);
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|quad| quad.background.as_solid() == Some(focus))
            );
            window.press("enter", cx);
            assert_eq!(view.read(cx).edit.as_ref().unwrap().row, 1);
        }
        view.update(cx, |view, cx| {
            view.grid.set_page(2);
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(window.find_by_label("Li").role(), Some(Role::Cell));
        window.within("column-headings").click(("cell", 0usize), cx);
        assert_eq!(view.read(cx).grid.query().unwrap().page, 1);
        assert_eq!(view.read(cx).grid.visible_rows(), &[1, 2, 3]);
        view.update(cx, |view, cx| {
            let mut grid = DataTable::new(
                "remote",
                "Remote",
                vec![
                    DataColumn::new("Cliente")
                        .sort_field("customer_name")
                        .filter_field("customer_search"),
                ],
                vec![vec!["Zoe".into()]],
                cx,
            )
            .unwrap()
            .with_server_pagination(3, 10);
            grid.set_page(3);
            let previous = grid.query().unwrap();
            grid.set_filter(0, "Ana");
            let current = grid.query().unwrap();
            assert_eq!(current.page, 1);
            assert_eq!(
                current.filters,
                vec![("customer_search".into(), "Ana".into())]
            );
            assert!(!grid.apply_server_page(&previous, vec![], 10).unwrap());
            assert!(
                grid.apply_server_page(&current, vec![vec!["Zoe".into()], vec!["Ana".into()]], 10)
                    .unwrap()
            );
            assert_eq!(grid.visible_rows(), &[0, 1]);
            view.grid = grid;
            cx.notify();
        });
        window.render_frame(cx);
        window.within("column-headings").click(("cell", 0usize), cx);
        assert_eq!(
            view.read(cx).grid.query().unwrap().sort.unwrap().0.as_str(),
            "customer_name"
        );
    })
    .unwrap();
}

struct Checked {
    appearance: Appearance,
    grid: DataTable,
    /// The actions the person chose, a row's with its source row.
    asked: Vec<String>,
    changed: Vec<reddb_design_system_gpui::data::DataTableChange>,
}

impl Render for Checked {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity().downgrade();
        self.appearance.canvas().size_full().child(self.grid.render(
            &self.appearance,
            "Empty",
            window,
            move |event, _, cx| {
                let _ = entity.update(cx, |view, cx| {
                    view.asked.extend(event.bulk_action().or(event.table_action()).map(str::to_owned));
                    view.asked.extend(event.row_action().map(|(row, id)| format!("{id} {row}")));
                    view.grid.handle_event(event, &view.appearance);
                    view.changed.extend(view.grid.last_change());
                    cx.notify();
                });
            },
        ))
    }
}

#[test]
fn a_table_checks_rows_by_pointer_and_key_and_hands_the_bar_only_the_ones_in_view() {
    use reddb_design_system_gpui::data::{TableActionItem, TableBulkFailure};
    let mut app = app();
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |_, cx| {
            cx.new(|cx| Checked {
                appearance,
                asked: vec![],
                changed: vec![],
                grid: DataTable::new(
                    "people",
                    "People",
                    vec![DataColumn::new("Name").key("name")],
                    ["Ana", "Bo", "Li"].map(|name| vec![name.into()]).into(),
                    cx,
                )
                .unwrap()
                .with_row_key("name")
                .with_page_size(2)
                .with_selection()
                .with_bulk_actions(vec![TableActionItem::new("delete", "Delete").danger()]),
            })
        })
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        let keys = |cx: &gpui_kit::App| -> Vec<String> {
            view.read(cx).grid.selection().keys.iter().map(|key| key.to_string()).collect()
        };
        window.render_frame(cx);
        window.within(("result", 0usize)).click("select", cx);
        window.render_frame(cx);
        assert_eq!(keys(cx), ["Ana"]);
        // The header checks the rest of the page, then the bar offers the other page.
        window.within("column-headings").click("select", cx);
        window.render_frame(cx);
        assert_eq!(keys(cx), ["Ana", "Bo"]);
        let id = |part: &'static str| (gpui_kit::ElementId::from("people"), part);
        window.click(id("select-matching"), cx);
        window.render_frame(cx);
        assert_eq!(keys(cx), ["Ana", "Bo", "Li"]);
        // A filter holds rows back from the action, and the bar says how many.
        view.update(cx, |view, cx| {
            view.grid.set_filter(0, "bo");
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(keys(cx), ["Bo"]);
        assert_eq!(window.find(id("bulk-bar")).label(), Some("1 selected, 2 hidden by filters"));
        window.click(id("bulk-delete"), cx);
        assert_eq!(view.read(cx).asked, ["delete"]);
        view.update(cx, |view, cx| {
            assert_eq!(view.grid.begin_bulk().unwrap().count, 1);
            view.grid.finish_bulk(vec![TableBulkFailure::new("Bo").reason("In use")]);
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            window.find(id("bulk-bar")).label(),
            Some("1 selected, 2 hidden by filters, 1 failed: In use")
        );
        // Escape lets everything go; X checks the active row.
        window.within(("result", 0usize)).click(("cell", 0usize), cx);
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(view.read(cx).grid.selection().hidden_keys.is_empty());
        window.press("x", cx);
        assert_eq!(keys(cx), ["Bo"]);
        // A replaced result keeps the checks on their records.
        view.update(cx, |view, _| {
            view.grid.set_filter(0, "");
            view.grid.replace_rows(vec![vec!["Zoe".into()], vec!["Bo".into()]]).unwrap();
            assert_eq!(view.grid.selection().rows, [1]);
        });
    })
    .unwrap();
}

/// People with a team and an age, in a window of their own.
fn people(
    app: &mut HeadlessAppContext,
    build: impl FnOnce(DataTable, &mut Window, &mut App) -> DataTable,
) -> (AnyWindowHandle, Entity<Checked>) {
    app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |window, cx| {
            let columns = vec![
                DataColumn::new("Name").key("name").editable(true),
                DataColumn::new("Team").key("team"),
                DataColumn::new("Age").key("age").numeric(),
            ];
            let rows = [["Ana", "Core", "31"], ["Bo", "Web", "27"], ["Li", "Core", "45"]];
            let rows = rows.into_iter().map(|row| row.map(SharedString::from).into()).collect();
            let grid = DataTable::new("people", "People", columns, rows, cx).unwrap().with_row_key("name");
            let grid = build(grid, window, cx);
            cx.new(|_| Checked { appearance, asked: vec![], changed: vec![], grid })
        })
        .unwrap()
    })
}

/// What a control tells its listeners arrives once the step that changed it is over, and a
/// panel stands where the frame before it left its button.
fn step(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
    })
    .unwrap();
}

fn part(name: impl Into<SharedString>) -> ElementId {
    (ElementId::from("people"), name.into()).into()
}

fn fixed(name: &'static str) -> ElementId {
    (ElementId::from("people"), name).into()
}

#[test]
fn a_table_searches_filters_and_hides_columns_from_its_toolbar() {
    use reddb_design_system_gpui::data::{DataTableChange, TableActionItem, TableFacet};
    let mut app = app();
    let (handle, view) = people(&mut app, |grid, window, cx| {
        grid.with_search("Search people", window, cx)
            .with_filter_fields(window, cx)
            .with_facets(vec![TableFacet::new("team", "Team").option("Core", "Core").option("Web", "Web")])
            .with_column_picker()
            .with_table_actions(vec![TableActionItem::new("export", "Export"), TableActionItem::new("purge", "Purge").danger()])
    });
    let rows = |cx: &App| view.read(cx).grid.visible_rows().to_vec();
    let changed = |cx: &App| view.read(cx).changed.last().copied();
    step(&mut app, handle, |window, cx| window.click(fixed("search"), cx));
    step(&mut app, handle, |window, cx| window.input("ore", cx));
    step(&mut app, handle, |window, cx| {
        assert_eq!((rows(cx), changed(cx)), (vec![0, 2], Some(DataTableChange::Search)));
        window.click(part("filter-0"), cx);
    });
    step(&mut app, handle, |window, cx| window.input("li", cx));
    step(&mut app, handle, |window, cx| {
        assert_eq!((rows(cx), changed(cx)), (vec![2], Some(DataTableChange::Filters)));
        view.update(cx, |view, cx| {
            let field = view.grid.search_state().unwrap().clone();
            field.update(cx, |field, cx| field.set_value("", window, cx));
            view.grid.set_search("");
            view.grid.set_filter(0, "");
        });
    });
    // The facet narrows the rows, and its chip under the toolbar lets them back.
    step(&mut app, handle, |window, cx| window.click(fixed("facets"), cx));
    step(&mut app, handle, |window, cx| window.click(part("facet-1-Web"), cx));
    step(&mut app, handle, |window, cx| {
        assert_eq!((rows(cx), changed(cx)), (vec![1], Some(DataTableChange::Facets)));
        assert_eq!(view.read(cx).grid.active_facets(), [("team".into(), vec!["Web".to_owned()])]);
        window.press("escape", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(fixed("facets-panel")).is_none());
        window.click(part("chip-1-Web"), cx);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(rows(cx), [0, 1, 2]);
        window.click(fixed("columns"), cx);
    });
    step(&mut app, handle, |window, cx| window.click(part("column-1"), cx));
    // Another button closes the first one's panel, and the arrows go along the actions.
    step(&mut app, handle, |window, cx| {
        assert_eq!((view.read(cx).grid.visible_columns(), changed(cx)), ([0, 2].as_slice(), Some(DataTableChange::Columns)));
        window.click(fixed("actions"), cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(fixed("columns-panel")).is_none());
        window.press("down", cx);
        window.press("down", cx);
        window.press("enter", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).asked, ["purge"]);
        assert!(window.try_find(fixed("actions-menu")).is_none());
    });
}

#[test]
fn a_table_row_has_its_own_menu_and_link() {
    use reddb_design_system_gpui::data::TableActionItem;
    let mut app = app();
    let opened: Rc<RefCell<Vec<String>>> = Rc::default();
    let seen = opened.clone();
    let (handle, view) = people(&mut app, |grid, _, _| {
        grid.with_row_href(|row| Some(format!("/people/{row}").into()))
            .with_row_menu(|_| vec![TableActionItem::new("copy", "Copy"), TableActionItem::new("see", "See").href("/see")])
            .on_open(move |href, _, _| seen.borrow_mut().push(href.to_owned()))
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let item = |id: &'static str| ElementId::from((fixed("row-menu"), SharedString::from(id)));
        window.within(("result", 1usize)).click("menu", cx);
        window.render_frame(cx);
        window.click(item("copy"), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).asked, ["copy 1"]);
        assert!(window.try_find(fixed("row-menu")).is_none());
        // A right press opens it at the pointer, for the row under it.
        window.right_click(("result", 2usize), cx);
        window.render_frame(cx);
        window.right_click(("result", 0usize), cx);
        window.render_frame(cx);
        window.press("end", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).asked, ["copy 1", "see 0"]);
        assert_eq!(*opened.borrow(), ["/see"]);
        // The value links to the row's page, and a press on the row or Enter goes there too.
        window.within(("result", 2usize)).click("link", cx);
        window.within(("result", 1usize)).click(("cell", 1usize), cx);
        assert_eq!(*opened.borrow(), ["/see", "/people/2", "/people/1"]);
        window.render_frame(cx);
        window.press("enter", cx);
        assert_eq!(*opened.borrow(), ["/see", "/people/2", "/people/1", "/people/1"]);
    })
    .unwrap();
}

#[test]
fn a_linked_row_leaves_the_press_to_a_control_and_to_a_cell_that_takes_an_edit() {
    let mut app = app();
    let opened: Rc<RefCell<Vec<String>>> = Rc::default();
    let seen = opened.clone();
    let (handle, _) = people(&mut app, |grid, _, _| {
        grid.with_row_href(|row| Some(format!("/people/{row}").into()))
            .with_primary_link("age")
            .with_cell("team", |_, value, a| Button::new(a, "ask", value.clone()).on_click(|_, _, _| {}))
            .on_open(move |href, _, _| seen.borrow_mut().push(href.to_owned()))
    });
    step(&mut app, handle, |window, cx| window.within(("result", 1usize)).click(("cell", 0usize), cx));
    step(&mut app, handle, |window, cx| window.within(("result", 1usize)).click("ask", cx));
    assert!(opened.borrow().is_empty());
}

#[test]
fn a_table_groups_its_rows_and_opens_one() {
    use reddb_design_system_gpui::data::{DataTableChange, SortDirection};
    let mut app = app();
    let (handle, view) = people(&mut app, |grid, _, _| {
        grid.with_group_by(Some(1))
            .with_group_summary(|_, rows| format!("{} in all", rows.len()))
            .with_expanded_row(|row, _| div().h(px(60.)).child(format!("Panel {row}")))
            .with_initial_sort("age", SortDirection::Ascending)
    });
    let last = |window: &Window| window.find(("result", 2usize)).bounds().origin.y;
    let mut before = px(0.);
    step(&mut app, handle, |window, cx| {
        // Bo is the youngest, so Web leads, and the sort holds within Core.
        assert_eq!(view.read(cx).grid.visible_rows(), [1, 0, 2]);
        before = last(window);
        window.within(("result", 1usize)).click("toggle", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).grid.expanded_rows(), [0]);
        assert_eq!(view.read(cx).grid.last_change(), Some(DataTableChange::Expanded));
        assert!(last(window) >= before + px(60.), "the rows under it make room for the panel");
        window.click(("group", 0usize), cx);
    });
    // The arrows pass over what a group keeps folded.
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(("result", 0usize)).is_none());
        window.within(("result", 1usize)).click(("cell", 0usize), cx);
        window.press("up", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).grid.active_cell(), None);
        window.press("down", cx);
    });
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).grid.active_cell(), Some((0, 0)));
        window.press("e", cx);
    });
    step(&mut app, handle, |_, cx| {
        assert!(view.read(cx).grid.expanded_rows().is_empty());
        // An open row is known by its key.
        view.update(cx, |view, _| {
            view.grid.set_expanded_rows(&[2]);
            view.grid.replace_rows(vec![vec!["Li".into(), "Web".into(), "45".into()]]).unwrap();
            assert_eq!(view.grid.expanded_rows(), [0]);
        });
    });
}

#[test]
fn a_table_stages_an_edit_until_the_application_saves_it() {
    use reddb_design_system_gpui::data::{DataTableChange, TableChange};
    let mut app = app();
    let (handle, view) = people(&mut app, |grid, window, cx| {
        grid.with_staged_edits(window, cx).with_editable_cells(|row, _| row != 2)
    });
    let eva = TableChange { row: "Ana".into(), column: "name".into(), previous: "Ana".into(), value: "Eva".into() };
    step(&mut app, handle, |window, cx| window.within(("result", 0usize)).double_click(("cell", 0usize), cx));
    step(&mut app, handle, |window, cx| window.input("Eva", cx));
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    // The table has the focus back: F2 opens the cell with the staged text, Escape drops it.
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).grid.changes(), [eva.clone()]);
        assert_eq!(view.read(cx).grid.last_change(), Some(DataTableChange::Edits));
        assert!(window.try_find("editor").is_none());
        window.press("f2", cx);
    });
    step(&mut app, handle, |window, cx| window.input("Zoe", cx));
    step(&mut app, handle, |window, cx| window.press("escape", cx));
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).grid.changes(), [eva.clone()]);
        window.press("f2", cx);
    });
    // Leaving the field keeps what it says, and the first value takes the change back.
    step(&mut app, handle, |window, cx| window.input("Ana", cx));
    step(&mut app, handle, |window, cx| window.within(("result", 1usize)).click(("cell", 1usize), cx));
    // Neither a column that is not editable nor a row the application holds back opens.
    step(&mut app, handle, |window, cx| {
        assert_eq!(view.read(cx).grid.changes(), []);
        window.press("f2", cx);
        window.within(("result", 2usize)).double_click(("cell", 0usize), cx);
    });
    step(&mut app, handle, |window, _| assert!(window.try_find("editor").is_none()));
}

#[test]
fn a_table_says_where_its_request_stands_and_offers_another() {
    let mut app = app();
    let retried: Rc<Cell<usize>> = Rc::default();
    let count = retried.clone();
    let (handle, view) = people(&mut app, |grid, _, _| {
        grid.with_empty(|a| a.text(reddb_design_system_gpui::TextRole::Body).id("own-empty").test_support().child("Invite someone"))
            .on_retry(move |_, _, _| count.set(count.get() + 1))
            .state(CollectionState::Error("Offline".into()))
    });
    app.update_window(handle, |_, window, cx| {
        // The rows that were loaded stay under the failure.
        window.render_frame(cx);
        assert_eq!(window.find(fixed("stale")).label(), Some("Offline"));
        assert!(window.try_find(("result", 0usize)).is_some());
        window.click(fixed("retry"), cx);
        assert_eq!(retried.get(), 1);
        view.update(cx, |view, cx| {
            view.grid.set_state(CollectionState::Loading);
            view.grid.replace_rows(vec![]).unwrap();
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find(fixed("state")).is_some() && window.try_find("own-empty").is_none());
        view.update(cx, |view, cx| {
            view.grid.set_state(CollectionState::Ready);
            cx.notify();
        });
        window.render_frame(cx);
        assert!(window.try_find("own-empty").is_some());
    })
    .unwrap();
}

#[test]
fn field_lists_display_order_and_initial_sort_use_stable_keys() {
    use reddb_design_system_gpui::data::SortDirection;
    let mut app = app();
    app.update(|cx| {
        let mut grid = DataTable::new(
            "nodes",
            "Nodes",
            vec![
                DataColumn::new("ID").key("id"),
                DataColumn::new("Nome").key("name").sort_field("node_name"),
                DataColumn::new("Região").key("region"),
            ],
            vec![
                vec!["1".into(), "Ana".into(), "EU".into()],
                vec!["2".into(), "Zoe".into(), "BR".into()],
            ],
            cx,
        )
        .unwrap()
        .with_page_size(2)
        .with_sortable_fields(&["name"])
        .with_filterable_fields(&["region"])
        .with_column_order(&["region", "unknown", "region", "name"])
        .with_initial_sort("name", SortDirection::Descending);
        assert_eq!(grid.visible_columns(), &[2, 1, 0]);
        assert_eq!(grid.visible_rows(), &[1, 0]);
        assert_eq!(
            grid.query().unwrap().sort,
            Some(("node_name".into(), SortDirection::Descending))
        );
        assert!(grid.set_column_visible(1, false));
        assert!(grid.set_column_visible(1, true));
        assert_eq!(grid.visible_columns(), &[2, 1, 0]);
        grid.set_filter(0, "ignored");
        assert_eq!(grid.visible_rows(), &[1, 0]);
        grid.set_filter(2, "br");
        assert_eq!(grid.visible_rows(), &[1]);
        assert_eq!(
            grid.query().unwrap().filters,
            vec![("region".into(), "br".into())]
        );
    });
}

#[test]
fn usage_meter_and_toggle_group_respect_label_hidden_and_control_size() {
    use reddb_design_system_gpui::{
        app::UsageMeter,
        base::{Button, ControlSize, ToggleButton, ToggleGroup, ToggleOption},
    };

    struct ConsistencySurface {
        appearance: Appearance,
    }

    impl Render for ConsistencySurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sm = self.appearance.with_control_size(ControlSize::Sm);
            let md = &self.appearance;
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    UsageMeter::new(md, "ctx-usage", "Contexto", 64., 128.).summary("64k / 128k"),
                )
                .child(
                    div()
                        .id("sm-bar")
                        .test_support()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(Button::new(&sm, "sm-btn", "Aplicar"))
                        .child(ToggleButton::new(&sm, "sm-toggle", "Pin", true))
                        .child(
                            div().id("hidden-group-wrap").test_support().child(
                                ToggleGroup::new(
                                    &sm,
                                    "sm-group-hidden",
                                    "Modo",
                                    [
                                        ToggleOption::new("code", "Code"),
                                        ToggleOption::new("diff", "Diff"),
                                    ],
                                )
                                .value("code")
                                .label_hidden(true),
                            ),
                        )
                        .child(
                            div().id("visible-group-wrap").test_support().child(
                                ToggleGroup::new(
                                    &sm,
                                    "sm-group-visible",
                                    "Visualização",
                                    [
                                        ToggleOption::new("list", "Lista"),
                                        ToggleOption::new("grid", "Grade"),
                                    ],
                                )
                                .value("list"),
                            ),
                        ),
                )
        }
    }

    let mut app = app();
    let (handle, view) = app.update(|cx| {
        let appearance =
            Appearance::install(cx, Scheme::Light, DesignSystemBundle::bundled()).unwrap();
        gpui_kit::open_window(options(), cx, |_, cx| {
            cx.new(|_| ConsistencySurface { appearance })
        })
        .unwrap()
    });

    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let appearance = &view.read(cx).appearance;
        let sm = appearance.with_control_size(ControlSize::Sm);
        let sm_h = sm.control_height(None);
        let md_h = appearance.control_height(None);
        assert!(
            sm_h < md_h,
            "expected Sm control height ({sm_h:?}) < Md ({md_h:?})"
        );

        // (1) UsageMeter is one Meter, as the web's: its name and its amounts over the 8px
        // track, said once.
        let meter = window.find("ctx-usage");
        assert_eq!(meter.role(), Some(Role::Meter));
        assert_eq!(meter.label(), Some("Contexto"));
        assert_eq!(meter.value(), Some("64k / 128k"));
        assert!(meter.bounds().size.height > px(20.), "{:?}", meter.bounds());

        // (2) ToggleGroup::label_hidden(true) omits the visible legend wrapper while keeping
        // the accessible group name, so its total height matches the control bar height.
        let hidden_wrap = window.find("hidden-group-wrap");
        let visible_wrap = window.find("visible-group-wrap");
        assert_eq!(hidden_wrap.bounds().size.height, sm_h);
        assert!(
            visible_wrap.bounds().size.height > sm_h,
            "expected ToggleGroup with visible legend to be taller than bar height"
        );

        // (3) Button, ToggleButton, and ToggleGroup all share identical Sm height on the same bar
        // (group segments sit inside the 1px top/bottom border, so segment height == sm_h - 2px).
        assert_eq!(window.find("sm-btn").bounds().size.height, sm_h);
        assert_eq!(window.find("sm-toggle").bounds().size.height, sm_h);
        assert_eq!(
            window
                .find((gpui_kit::ElementId::from("sm-group-hidden"), "code"))
                .bounds()
                .size
                .height,
            sm_h - px(2.)
        );
        assert_eq!(
            window
                .find((gpui_kit::ElementId::from("sm-group-visible"), "list"))
                .bounds()
                .size
                .height,
            sm_h - px(2.)
        );
    })
    .unwrap();
}

#[test]
fn empty_facets_show_everything_and_groups_combine_without_losing_other_filters() {
    let mut app = app();
    app.update(|cx| {
        let mut grid = DataTable::new(
            "hosts",
            "Hosts",
            vec![DataColumn::new("Region"), DataColumn::new("Environment")],
            vec![
                vec!["West".into(), "Prod".into()],
                vec!["East".into(), "Prod".into()],
                vec!["East".into(), "Test".into()],
            ],
            cx,
        )
        .unwrap();
        assert_eq!(grid.visible_rows(), &[0, 1, 2]);
        grid.set_facet_filter(0, vec!["East".into()]);
        assert_eq!(grid.visible_rows(), &[1, 2]);
        grid.set_facet_filter(1, vec!["Prod".into()]);
        assert_eq!(grid.visible_rows(), &[1]);
        grid.set_facet_filter(0, vec!["East".into(), "West".into()]);
        assert_eq!(grid.visible_rows(), &[0, 1]);
        grid.set_facet_filter(0, vec![]);
        assert_eq!(grid.visible_rows(), &[0, 1]);
        grid.clear_facets();
        assert_eq!(grid.visible_rows(), &[0, 1, 2]);
    });
}

struct Explorers(Appearance);

impl Render for Explorers {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let json = |text: &str| serde_json::Value::from(text);
        let event = |time: i64| EventPoint::new(time, 2., serde_json::Value::Null);
        let shelf = || div().h(px(400.));
        a.canvas()
            .size_full()
            .child(shelf().child(KeyValueExplorer::new(a, "keys", "Keys", vec![
                KvEntry::new("app/name", "Cloud"),
                KvEntry::new("limits", 500),
            ])))
            .child(shelf().child(DiffExplorer::new(a, "diff", "Changes", vec![
                DiffExplorerEntry::new("1", "modified", json("open"), json("paid")),
                DiffExplorerEntry::new("2", "removed", json("draft"), serde_json::Value::Null),
            ])))
            .child(shelf().child(StatsExplorer::new(a, "stats", "Stats", vec![StatsMetric::new("hits", "Cache hits", 97.5, "%")])))
            .child(shelf().child(EventSeriesExplorer::new(a, "series", "Series", vec![
                EventSeries::new("latency", "Latency", [event(0), event(60_000)]),
            ])))
    }
}

#[test]
fn explorers_change_their_reading_on_a_click_and_filter_as_the_person_types() {
    let mut app = app();
    let (handle, _) = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1000.), px(1600.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Explorers(a))).unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
        window.render_frame(cx);
        window.render_frame(cx);

        // JSON takes the place of the tree and its detail, and the tree comes back.
        assert!(window.try_find(part("keys", "raw")).is_none());
        window.click(part("keys", "JSON"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("keys", "raw")).is_some());
        assert!(window.try_find(part("keys", "keys")).is_none());
        window.click(part("keys", "Tree"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("keys", "keys")).is_some());

        // The filter hides the change that does not match, and clearing it brings it back.
        window.click(part("diff", "change-2"), cx);
        window.click(part("diff", "filter"), cx);
        window.input("paid", cx);
        window.render_frame(cx);
        assert!(window.try_find(part("diff", "change-1")).is_some());
        assert!(window.try_find(part("diff", "change-2")).is_none());
        window.click(part("diff", "clear"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("diff", "change-2")).is_some());
        window.click(part("diff", "as-raw"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("diff", "raw")).is_some());

        window.click(part("stats", "gauges"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("stats", "gauge-0")).is_some());

        // Values have no stretch to choose.
        assert!(window.try_find(part("series", "Bucket")).is_some());
        window.click(part("series", "line"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("series", "Bucket")).is_none());
    })
    .unwrap();
}

/// What the viewers told the application, a line for each call.
struct Viewers(Appearance, Rc<RefCell<Vec<String>>>);

impl Render for Viewers {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let [typed, sent, picked, put, opened] = [(); 5].map(|()| self.1.clone());
        let shelf = || div().relative().h(px(400.));
        let document = |title: &str| serde_json::json!({ "title": title, "body": "Within thirty days." });
        let panel = DeveloperPanel::new(a, "panel", "Requests", |_, _, _| "GET /orders")
            .open(true)
            .on_open_change(move |open, _, _| opened.borrow_mut().push(format!("open {open}")));
        let terminal = TerminalSession::new(a, "terminal", "Console", TerminalPhase::Ready, |_, _, _| "ready")
            .on_interaction(move |interaction, _, _| {
                if let TerminalInteraction::Data(data) = interaction {
                    sent.borrow_mut().push(format!("sent {data:?}"));
                }
            });
        a.canvas()
            .size_full()
            .child(
                CodeField::new(a, "field", "Address")
                    .suggestions(["host", "home", "token"])
                    .on_change(move |text, _, _| typed.borrow_mut().push(format!("typed {text}"))),
            )
            .child(terminal)
            .child(shelf().child(DeveloperRequestInspector::new(a, "requests", vec![
                DeveloperRequest::new("1", "GET", "/orders", "200").response_body("[]"),
                DeveloperRequest::new("2", "POST", "/payments", "503").response_body("busy"),
            ])))
            .child(shelf().child(
                DocumentViewer::new(a, "documents", "Documents", vec![document("Refunds"), document("Delivery")])
                    .on_select(move |index, _, _| picked.borrow_mut().push(format!("document {index}"))),
            ))
            .child(shelf().child(
                QueueExplorer::new(a, "queue", "Queue", vec![QueueMessage::new(0, "m1", "Rebuild", "pending")])
                    .on_enqueue(move |payload, _, _| {
                        put.borrow_mut().push(format!("put {payload}"));
                        Task::ready(Ok(()))
                    }),
            ))
            .child(shelf().child(VectorExplorer::new(a, "vectors", "Vectors", vec![
                VectorRow::new(0, "order-1", vec![0.5, -1.]),
                VectorRow::new(1, "order-2", vec![1., 0.]),
            ])))
            .child(shelf().child(panel))
    }
}

#[test]
fn viewers_answer_the_keyboard_and_the_pointer() {
    let mut app = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let lines = told.clone();
    let (handle, _) = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1000.), px(2600.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Viewers(a, lines))).unwrap()
    });
    let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
    let last = || told.borrow().last().cloned().unwrap_or_default();
    // What a control tells its listeners arrives once the step that changed it is over.
    let mut step = |act: &mut dyn FnMut(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    };

    // Two braces open the variables, letters narrow them, and Enter takes the one marked.
    step(&mut |window, cx| window.click("field", cx));
    step(&mut |window, cx| window.input("{{ho", cx));
    step(&mut |window, cx| {
        assert!(window.try_find(part("field", "suggestion-host")).is_some());
        assert!(window.try_find(part("field", "suggestion-token")).is_none());
        window.press("down", cx);
        window.press("down", cx);
        window.press("enter", cx);
    });
    assert_eq!(last(), "typed {{home}}");
    step(&mut |window, _| assert!(window.try_find(part("field", "suggestions")).is_none()));

    // The terminal keeps the keys an interface would take, and sends what each one means.
    step(&mut |window, cx| window.click(part("terminal", "screen"), cx));
    told.borrow_mut().clear();
    step(&mut |window, cx| window.input("ls", cx));
    step(&mut |window, cx| {
        for key in ["tab", "enter", "up", "ctrl-c"] {
            window.press(key, cx);
        }
    });
    let sent = told.borrow().concat().replace("sent ", "").replace("\"\"", "");
    assert_eq!(sent, r#""ls\t\r\u{1b}[A\u{3}""#);

    // The last request comes first. The filter leaves the other one, which can be copied.
    step(&mut |window, cx| window.click(part("requests", "filter"), cx));
    step(&mut |window, cx| window.input("orders", cx));
    step(&mut |window, cx| {
        assert!(window.try_find(part("requests", "request-2")).is_none());
        window.click(part("requests", "request-1"), cx);
    });
    step(&mut |window, cx| {
        window.click(part("requests", "copy"), cx);
        let copied = cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default();
        assert!(copied.starts_with("GET /orders · 200"), "{copied}");
    });

    step(&mut |window, cx| window.click(part("documents", "document-1"), cx));
    assert_eq!(last(), "document 1");

    step(&mut |window, cx| {
        assert!(window.try_find(part("queue", "composer")).is_none());
        window.click(part("queue", "insert"), cx);
    });
    step(&mut |window, cx| window.click_at(part("queue", "composer"), point(px(40.), px(50.)), cx));
    step(&mut |window, cx| window.input("{\"job\":7}", cx));
    step(&mut |window, cx| window.click(part("queue", "send"), cx));
    assert_eq!(last(), "put {\"job\":7}");
    step(&mut |window, _| assert!(window.try_find(part("queue", "answer")).is_some()));

    step(&mut |window, cx| window.click(part("vectors", "vector"), cx));
    step(&mut |window, cx| window.click(part("vectors", "full"), cx));
    step(&mut |window, _| assert!(window.try_find(part("vectors", "coordinates")).is_some()));

    // The panel's edge moves with the arrows, and closing it says so.
    let mut tall = px(0.);
    step(&mut |window, cx| {
        tall = window.find("panel").bounds().size.height;
        window.click(part("panel", "resize"), cx);
        window.press("down", cx);
    });
    step(&mut |window, cx| {
        assert!(window.find("panel").bounds().size.height < tall);
        window.click(part("panel", "close"), cx);
    });
    assert_eq!(last(), "open false");
}

/// What the network told the application, a line for each call.
struct Networks(Appearance, Rc<RefCell<Vec<String>>>);

impl Render for Networks {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let [turned, told, closed, asked] = [(); 4].map(|()| self.1.clone());
        let node = |id: &'static str, name: &'static str, team: &'static str| {
            GraphNode::new(id).label(name).metadata(serde_json::json!({ "type": team, "community": team }))
        };
        let data = GraphData::new(
            vec![node("api", "API", "service"), node("store", "Store", "data"), node("cache", "Cache", "data")],
            vec![GraphEdge::new("api", "store").id("reads").label("Reads"), GraphEdge::new("store", "cache").id("warms")],
        );
        let graph = Graph::new(a, "graph", data.clone())
            .show_details(true)
            .controls(true)
            .on_focused_node_change(move |node, _, _| {
                let node = node.as_ref().map_or("nothing", |node| node.as_ref());
                turned.borrow_mut().push(format!("focus {node}"));
            })
            .on_interaction(move |interaction, _, _| {
                told.borrow_mut().push(format!("{:?} {:?} {}", interaction.action, interaction.part, interaction.id));
            })
            .on_collapsed_communities_change(move |communities, _, _| closed.borrow_mut().push(format!("closed {}", communities.len())));
        let explorer = GraphExplorer::new(a, "explorer", "Services", data).on_query(move |query, _, _| {
            asked.borrow_mut().push(format!("{query:?}"));
            Task::ready(match query {
                GraphQuery::Text(_) => Err("The query was refused.".into()),
                _ => Ok(GraphData::new(vec![GraphNode::new("queue").label("Queue")], Vec::new())),
            })
        });
        a.canvas().size_full().child(div().w(px(700.)).child(graph)).child(div().h(px(1200.)).child(explorer))
    }
}

#[test]
fn a_network_is_searched_focused_filtered_and_asked_about() {
    let mut app = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let lines = told.clone();
    let (handle, _) = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1000.), px(2000.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Networks(a, lines))).unwrap()
    });
    let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
    let said = || told.take().join(", ");
    let mut step = |act: &mut dyn FnMut(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    };

    // A name found is a node to turn to, and the empty ground lets go of it.
    step(&mut |window, cx| window.click(part("graph", "search"), cx));
    step(&mut |window, cx| window.input("sto", cx));
    step(&mut |window, cx| {
        assert!(window.try_find(part("graph", "result-api")).is_none());
        window.click(part("graph", "result-store"), cx);
    });
    assert_eq!(said(), "Click Node store, focus store");
    step(&mut |window, cx| {
        assert!(window.try_find(part("graph", "details")).is_some());
        window.click_at(part("graph", "stage"), point(px(3.), px(3.)), cx);
    });
    assert_eq!(said(), "focus nothing");

    // The keyboard reaches a mark, says so, and Enter presses it. Closer, marks stand further apart.
    let apart = |window: &Window| {
        let [api, cache] = ["mark-node:api", "mark-node:cache"].map(|mark| window.find(part("graph", mark)).bounds().center());
        (api.x - cache.x).abs() + (api.y - cache.y).abs()
    };
    let mut before = px(0.);
    step(&mut |window, cx| {
        before = apart(window);
        window.click(part("graph", "Zoom in"), cx);
    });
    step(&mut |window, _| assert!(apart(window) > before * 1.3));
    step(&mut |window, cx| {
        window.click(part("graph", "Fit graph"), cx);
        window.press("tab", cx);
    });
    let reached = said();
    assert!(reached.starts_with("Focus "), "{reached}");
    step(&mut |window, cx| window.press("enter", cx));
    assert!(said().starts_with(&reached.replace("Focus", "Click")));

    // A word in the explorer leaves the nodes it names, and a word that names none says so.
    step(&mut |window, cx| window.click(part("explorer", "filter"), cx));
    step(&mut |window, cx| window.input("api", cx));
    step(&mut |window, _| {
        assert!(window.try_find(part("explorer", "type-data")).is_some());
        assert!(window.try_find(part("explorer", "empty")).is_none());
    });
    step(&mut |window, cx| window.input("x", cx));
    step(&mut |window, cx| {
        assert!(window.try_find(part("explorer", "empty")).is_some());
        window.click(part("explorer", "clear"), cx);
    });
    step(&mut |window, cx| {
        assert!(window.try_find(part("explorer", "empty")).is_none());
        window.click(part("explorer", "Query graph"), cx);
    });

    // A refused query keeps the network and says why. An answer takes its place, until reset.
    step(&mut |window, cx| {
        window.click(part("explorer", "Path from"), cx);
        window.press("shift-tab", cx);
        window.press("shift-tab", cx);
    });
    step(&mut |window, cx| window.input("MATCH (n)", cx));
    step(&mut |window, cx| window.click(part("explorer", "run"), cx));
    assert_eq!(said(), "Text(\"MATCH (n)\")");
    step(&mut |window, cx| {
        assert!(window.try_find(part("explorer", "failure")).is_some());
        assert!(window.try_find(part("explorer", "type-service")).is_some());
        window.click(part("explorer", "central"), cx);
    });
    assert_eq!(said(), "Centrality");
    step(&mut |window, cx| {
        assert!(window.try_find(part("explorer", "failure")).is_none());
        assert!(window.try_find(part("explorer", "type-service")).is_none());
        window.click(part("explorer", "reset"), cx);
    });
    step(&mut |window, _| assert!(window.try_find(part("explorer", "type-service")).is_some()));
}

/// What the desk told the application, a line for each call, and where the reply stands.
struct Desk(Appearance, Rc<RefCell<Vec<String>>>, PromptComposerStatus);

impl Render for Desk {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let told = |name: &'static str| {
            let lines = self.1.clone();
            move |what: String| lines.borrow_mut().push(format!("{name} {what}"))
        };
        let [sent, stopped, played, sought, stepped] = ["sent", "stopped", "played", "sought", "stepped"].map(told);
        let [picked, closed, looked, applied, discarded] = ["picked", "closed", "looked", "applied", "discarded"].map(told);
        let [filtered, cancelled, retried] = ["filtered", "cancelled", "retried"].map(told);
        let composer = PromptComposer::new(a, "composer", "Message")
            .status(self.2)
            .on_send_request(move |text, _, _| sent(format!("{text:?}")))
            .on_stop_request(move |_, _| stopped(String::new()));
        let replay = PlaybackControls::new(a, "replay", "Replay", false, 10., 60.)
            .on_playing_change(move |playing, _, _| played(playing.to_string()))
            .on_position_change(move |position, _, _| sought(position.to_string()))
            .on_step(move |_, _| stepped(String::new()));
        let places = ["cloud", "edge"].map(|id| InspectorEntity::new(id, id));
        let inspector = EntityInspector::new(a, "inspector", "Places", places, Some("cloud"))
            .on_selected_change(move |id, _, _| picked(id.to_string()))
            .on_dismiss(move |_, _| closed(String::new()));
        let stages = [("placed", JourneyState::Complete), ("sent", JourneyState::Current)];
        let journey = EntityJourney::new(a, "journey", "Order", stages.map(|(id, state)| JourneyStage::new(id, id, state)))
            .on_selected_change(move |id, _, _| looked(id.to_string()));
        let changes = [
            ReviewChange::new("timeout", "Timeout", "1", "2"),
            ReviewChange::new("region", "Region", "eu", "us").state(ReviewState::Applied),
            ReviewChange::new("disk", "Disk", "10", "20").state(ReviewState::Failed).error("No room."),
        ];
        let review = ChangeReview::new(a, "review", "Review", changes)
            .on_apply_request(move |ids, _, _| applied(ids.join("+")))
            .on_discard_request(move |ids, _, _| discarded(ids.join("+")));
        let filter = Filter::new(a, "filter", "Region", [ToggleOption::new("eu", "Europe"), ToggleOption::new("us", "America")])
            .on_value_change(move |value, _, _| filtered(value.to_string()));
        let theme = a.clone();
        let cancel = Rc::new(cancelled);
        let tasks = TaskList::new(a, "tasks", "Tasks", [TaskListItem::new("backup", "Backup", TaskState::Running).progress(40.)])
            .state(CollectionState::Error("The list is old.".into()))
            .on_retry(move |_, _, _| retried(String::new()))
            .actions(move |item, _, _| {
                let (cancel, id) = (cancel.clone(), item.id.to_string());
                Button::new(&theme, "cancel", "Cancel").on_click(move |_, _, _| cancel(id.clone())).into_any_element()
            });
        let steps = [ToolStep::new("read", "src/lib.rs", ToolStepStatus::Succeeded)];
        let twice = [(); 2].map(|()| PhaseGate::new("same", "Backup", GateState::Passed));
        a.canvas()
            .size_full()
            .child(composer)
            .child(replay)
            .child(inspector)
            .child(journey)
            .child(review)
            .child(filter)
            .child(tasks)
            .child(ToolActivity::new(a, "tools", "Read 1 file", steps))
            .child(PhaseSummary::new(a, "gates", "Gates", twice))
    }
}

#[test]
fn a_desk_asks_the_application_and_changes_nothing_itself() {
    let mut app = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let lines = told.clone();
    let (handle, desk) = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1000.), px(2000.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let mut desk = None;
        let handle = gpui_kit::open_window(options, cx, |_, cx| {
            let view = cx.new(|_| Desk(a, lines, PromptComposerStatus::Idle));
            desk = Some(view.clone());
            view
        });
        (handle.unwrap().0, desk.unwrap())
    });
    let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
    let said = || told.take().join(", ");
    let step = |app: &mut HeadlessAppContext, act: &mut dyn FnMut(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    };

    // Nothing written, nothing sent. Shift+Enter starts a line, Enter sends, and the text stays.
    step(&mut app, &mut |window, cx| window.click(part("composer", "field"), cx));
    step(&mut app, &mut |window, cx| window.press("enter", cx));
    assert_eq!(said(), "");
    let mut low = px(0.);
    step(&mut app, &mut |window, cx| {
        low = window.find(part("composer", "field")).bounds().size.height;
        window.input("One", cx);
    });
    step(&mut app, &mut |window, cx| window.press("shift-enter", cx));
    step(&mut app, &mut |window, cx| window.input("Two", cx));
    step(&mut app, &mut |window, cx| window.press("shift-enter", cx));
    assert_eq!(said(), "");
    step(&mut app, &mut |window, cx| {
        assert!(window.find(part("composer", "field")).bounds().size.height > low);
        window.press("enter", cx);
    });
    step(&mut app, &mut |window, cx| window.click(part("composer", "send"), cx));
    assert_eq!(said(), r#"sent "One\nTwo\n", sent "One\nTwo\n""#);

    // While the reply comes in the button stops it, and Enter sends nothing.
    app.update(|cx| desk.update(cx, |desk, cx| (desk.2 = PromptComposerStatus::Streaming, cx.notify())));
    step(&mut app, &mut |window, cx| window.click(part("composer", "field"), cx));
    step(&mut app, &mut |window, cx| window.press("enter", cx));
    step(&mut app, &mut |window, cx| {
        assert!(window.try_find(part("composer", "send")).is_none());
        window.click(part("composer", "stop"), cx);
    });
    assert_eq!(said(), "stopped ");

    for (id, name, answer) in [
        ("replay", "play", "played true"),
        ("replay", "step", "stepped "),
        ("inspector", "previous", ""),
        ("inspector", "next", "picked edge"),
        ("inspector", "close", "closed "),
        ("journey", "sent", "looked sent"),
        ("review", "apply", "applied timeout+disk"),
        ("review", "discard", "discarded timeout+disk"),
        ("review", "discard-disk", "discarded disk"),
        ("filter", "us", "filtered us"),
        ("tasks", "retry", "retried "),
    ] {
        step(&mut app, &mut |window, cx| window.click(part(id, name), cx));
        assert_eq!(said(), answer, "{id} {name}");
    }
    step(&mut app, &mut |window, cx| window.click("cancel", cx));
    assert_eq!(said(), "cancelled backup");
    step(&mut app, &mut |window, cx| window.click(part("replay", "seek"), cx));
    step(&mut app, &mut |window, cx| window.press("right", cx));
    assert_eq!(said(), "sought 11");

    // The steps wait behind their summary. Two checks of one name are refused, not guessed at.
    step(&mut app, &mut |window, cx| {
        assert!(window.try_find(part("review", "discard-region")).is_none());
        assert!(window.try_find(part("gates", "same")).is_none());
        assert!(window.try_find(part("tools", "read")).is_none());
        window.click(part("tools", "trigger"), cx);
    });
    step(&mut app, &mut |window, _| assert!(window.try_find(part("tools", "read")).is_some()));
}

/// What the shop told the application, a line for each call.
struct Shop(Appearance, Rc<RefCell<Vec<String>>>);

impl Render for Shop {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let told = |name: &'static str| {
            let lines = self.1.clone();
            move |what: &str| lines.borrow_mut().push(format!("{name} {what}"))
        };
        let [saved, copied, showed, opened, listed, went] = ["saved", "copied", "showed", "opened", "listed", "went"].map(told);
        let [counted, removed, looked, ran] = ["counted", "removed", "looked", "ran"].map(told);
        let menus = [
            MenubarMenu::new("file", "File", [
                MenuAction::new("Print", |_, _| {}).disabled(true),
                MenuAction::new("Save", move |_, _| saved("")),
            ]),
            MenubarMenu::new("help", "Help", [MenuAction::new("About", |_, _| {})]).disabled(true),
            MenubarMenu::new("edit", "Edit", [MenuAction::new("Undo", |_, _| {}), MenuAction::new("Copy", move |_, _| copied(""))]),
        ];
        let bar = Menubar::new(a, "menus", "Editor", menus).on_value_change(move |menu, _, _| showed(menu));
        let shelf = CategoryPreview::new(a, "shelf", "Compute", "/compute").on_open(move |href, _, _| opened(href));
        let goods = [ProductListItem::new("cloud", "Cloud").href("/cloud"), ProductListItem::new("edge", "Edge")];
        let list = ProductList::new(a, "goods", "Services", goods).on_open(move |href, _, _| listed(href));
        let cart = ShoppingCart::new(
            a,
            "cart",
            "Cart",
            [ShoppingCartItem::new("api", "API", "$42", 2.), ShoppingCartItem::new("lab", "Lab", "$1", 1.).disabled(true)],
            "Total",
            "$43",
        )
        .on_quantity_change(move |id, count, _, _| counted(&format!("{id} {count:?}")))
        .on_remove(move |id, _, _| removed(id));
        let theme = a.clone();
        let look = ProductQuickview::new(a, "look", "Inspect", "API").on_open_change(move |open, _, _| looked(&open.to_string())).actions(
            move |panel, _, _| Button::new(&theme, "done", "Done").on_click(move |_, window, cx| panel.dismiss(window, cx)),
        );
        let places = ["home", "orders"].map(|id| BottomNavigationItem::new(id, id));
        let places = places.into_iter().chain([BottomNavigationItem::new("off", "Off").disabled(true)]);
        let bottom = BottomNavigation::new(a, "bottom", "Shop", places).current_id("home").on_select(move |id, _, _| went(id));
        let orders = [OrderHistoryEntry::new("one", "January 20", "Paid", "$42")];
        let job = TaskListItem::new("job", "Replay", TaskState::Running).href("/job");
        a.canvas()
            .size_full()
            .child(bar)
            .child(shelf)
            .child(list)
            .child(cart)
            .child(OrderHistory::new(a, "orders", "Orders", "History", orders))
            .child(TaskCard::new(a, "card", job).on_open(move |href, _, _| ran(href)))
            .child(look)
            .child(bottom)
            // Two current places are refused, not guessed at.
            .child(BottomNavigation::new(a, "twice", "Shop", ["same", "same"].map(|id| BottomNavigationItem::new(id, id))).current_id("same"))
    }
}

#[test]
fn a_shop_opens_its_menus_and_tells_the_application_what_was_chosen() {
    let mut app = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let lines = told.clone();
    let handle: AnyWindowHandle = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1000.), px(2400.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Shop(a, lines))).unwrap().0
    });
    let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
    let inner = |id: &'static str, item: &'static str, name: &'static str| ElementId::from((part(id, item), name));
    let said = || told.take().join(", ");
    let step = |app: &mut HeadlessAppContext, act: &mut dyn FnMut(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
        })
        .unwrap();
    };
    let press = |app: &mut HeadlessAppContext, key: &'static str| step(app, &mut |window, cx| window.press(key, cx));

    // A click opens a menu. Down passes the unavailable row, Enter runs the command and closes.
    step(&mut app, &mut |window, cx| window.click(part("menus", "file"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find(part("menus", "menu")).is_some()));
    press(&mut app, "down");
    press(&mut app, "enter");
    assert_eq!(said(), "showed file, showed , saved ");
    step(&mut app, &mut |window, _| assert!(window.try_find(part("menus", "menu")).is_none()));
    // The focus is back on the name. Down opens the menu again, Right passes the unavailable one.
    press(&mut app, "down");
    press(&mut app, "right");
    assert_eq!(said(), "showed file, showed edit");
    press(&mut app, "c");
    press(&mut app, "enter");
    assert_eq!(said(), "showed , copied ");
    // Escape closes and runs nothing.
    press(&mut app, "down");
    press(&mut app, "escape");
    assert_eq!(said(), "showed edit, showed ");
    step(&mut app, &mut |window, _| assert!(window.try_find(part("menus", "menu")).is_none()));

    // Up adds one; what is typed is told as it stands. An unavailable line answers nothing.
    step(&mut app, &mut |window, cx| window.click(inner("cart", "api", "quantity-input"), cx));
    press(&mut app, "up");
    assert_eq!(said(), "counted api Some(3.0)");
    step(&mut app, &mut |window, cx| window.click(inner("cart", "lab", "remove"), cx));
    assert_eq!(said(), "");
    step(&mut app, &mut |window, cx| window.click(inner("cart", "api", "remove"), cx));
    assert_eq!(said(), "removed api");

    for (id, answer) in [
        (part("bottom", "orders"), "went orders"),
        (part("bottom", "off"), ""),
        (part("look", "trigger"), "looked true"),
        (ElementId::from("done"), "looked false"),
        (part("shelf", "open"), "opened /compute"),
        (inner("goods", "cloud", "open"), "listed /cloud"),
        (part("card", "open"), "ran /job"),
    ] {
        step(&mut app, &mut |window, cx| window.click(id.clone(), cx));
        assert_eq!(said(), answer, "{id:?}");
    }
    step(&mut app, &mut |window, _| {
        assert!(window.try_find(part("twice", "same")).is_none());
        // A service with nowhere to go has no link.
        assert!(window.try_find(inner("goods", "edge", "open")).is_none());
    });
}

/// What the site told the application, a line for each call.
struct Site(Appearance, Rc<RefCell<Vec<String>>>);

impl Render for Site {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let told = |name: &'static str| {
            let lines = self.1.clone();
            move |what: &str| lines.borrow_mut().push(format!("{name} {what}"))
        };
        let [shown, went, chose, read, passed] = ["shown", "went", "chose", "read", "passed"].map(told);
        let [picked, asked, looked, sent] = ["picked", "asked", "looked", "sent"].map(told);
        let [refused, followed] = ["refused", "followed"].map(told);
        let kits = [
            NavigationMenuLink::new("app", "App", "/app"),
            NavigationMenuLink::new("data", "Data", "/data").on_select(move |_, _| chose("data")),
        ];
        let entries = [
            NavigationMenuEntry::from(NavigationMenuLink::new("home", "Overview", "/")),
            NavigationMenuSection::new("kits", "Kits", kits.clone()).into(),
            NavigationMenuSection::new("more", "More", [NavigationMenuLink::new("blog", "Blog", "/blog")]).into(),
        ];
        let menu = NavigationMenu::new(a, "menu", "Site", entries)
            .on_value_change(move |open, _, _| shown(open))
            .on_open(move |href, _, _| went(href));
        let posts = [BlogArchivePost::new("edge", "Queries at the edge", "/edge", "News", "2026-01-08", "January 8")];
        let archive = BlogArchive::new(a, "archive", posts).on_open(move |href, _, _| read(href));
        let cards = (0..6).map(|at| BlogCarouselItem::new(format!("card-{at}"), format!("Card {at}"), format!("/card-{at}")));
        let cards = BlogCarousel::new(a, "cards", "Latest", cards).on_open(move |href, _, _| passed(href));
        let chips = CategoryChipNav::new(a, "chips", "Categories", [CategoryChipItem::new("cloud", "Cloud", "/cloud", 1)])
            .on_open(move |href, _, _| picked(href));
        let questions = [
            FaqItem::new("keep", "How long is it kept?", Text::new(a, "Thirty days").id("answer")),
            FaqItem::new("free", "Is it free?", "No"),
            FaqItem::new("shut", "And this one?", "Never").disabled(true),
        ];
        let questions = Faq::new(a, "faq", "Questions", questions).on_change(move |open, _, _| asked(&open.join("+")));
        let views = [
            HoverGalleryItem::content("trace", "Trace", Text::new(a, "Every call").id("view-trace")),
            HoverGalleryItem::content("logs", "Logs", Text::new(a, "Every line").id("view-logs")),
        ];
        let views = HoverGallery::new(a, "views", "Views", views).on_change(move |view, _, _| looked(view));
        let mega = Megamenu::new(a, "mega")
            .variant(MegamenuVariant::Mega)
            .groups([MegamenuGroup::new("kits", "Kits", kits)])
            .primary_action(MegamenuPrimaryAction::new("Start", "/start"))
            .on_open(move |href, _, _| followed(href));
        let letter = NewsletterSignup::new(a, "letter", "Email", "Subscribe").on_submit(move |email, _, _| sent(email));
        let busy = NewsletterSignup::new(a, "busy", "Email", "Subscribe")
            .status(NewsletterSignupStatus::Submitting)
            .on_submit(move |email, _, _| refused(email));
        div()
            .w_full()
            .child(menu)
            .child(div().h(px(300.)))
            .child(archive)
            .child(cards)
            .child(chips)
            .child(questions)
            .child(views)
            .child(mega)
            .child(letter)
            .child(busy)
    }
}

#[test]
fn a_site_opens_its_pages_and_tells_the_application_what_was_asked() {
    let mut app = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let lines = told.clone();
    let handle: AnyWindowHandle = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(1000.), px(2400.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Site(a, lines))).unwrap().0
    });
    let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
    let inner = |id: &'static str, item: &'static str, name: &'static str| ElementId::from((part(id, item), name));
    let said = || told.take().join(", ");
    let step = |app: &mut HeadlessAppContext, act: &mut dyn FnMut(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
        })
        .unwrap();
    };
    let press = |app: &mut HeadlessAppContext, key: &'static str| step(app, &mut |window, cx| window.press(key, cx));

    // A click opens a section and another one takes its place. A destination closes it.
    step(&mut app, &mut |window, cx| window.click(part("menu", "kits"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find(part("menu", "kits/data")).is_some()));
    step(&mut app, &mut |window, cx| window.click(part("menu", "more"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find(part("menu", "kits/data")).is_none()));
    step(&mut app, &mut |window, cx| window.click(part("menu", "more/blog"), cx));
    assert_eq!(said(), "shown kits, shown more, shown , went /blog");
    // From the keyboard the arrows go along the names, Down into the links, and Escape back.
    step(&mut app, &mut |window, cx| window.click(part("menu", "home"), cx));
    assert_eq!(said(), "went /");
    press(&mut app, "right");
    press(&mut app, "enter");
    press(&mut app, "down");
    press(&mut app, "enter");
    assert_eq!(said(), "shown kits, shown , chose data, went /data");
    press(&mut app, "enter");
    press(&mut app, "escape");
    assert_eq!(said(), "shown kits, shown ");
    step(&mut app, &mut |window, _| assert!(window.try_find(part("menu", "kits/data")).is_none()));

    // One question at a time, and an unavailable one stays shut.
    step(&mut app, &mut |window, _| assert!(window.try_find("answer").is_none()));
    step(&mut app, &mut |window, cx| window.click(inner("faq", "questions", "keep"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find("answer").is_some()));
    step(&mut app, &mut |window, cx| window.click(inner("faq", "questions", "free"), cx));
    step(&mut app, &mut |window, cx| window.click(inner("faq", "questions", "shut"), cx));
    assert_eq!(said(), "asked keep, asked free");
    step(&mut app, &mut |window, _| assert!(window.try_find("answer").is_none()));

    // The pointer is enough to change the view, and passing again says nothing new.
    step(&mut app, &mut |window, _| assert!(window.try_find("view-trace").is_some()));
    step(&mut app, &mut |window, cx| window.hover(inner("views", "names", "logs"), cx));
    step(&mut app, &mut |window, cx| window.hover(inner("views", "names", "logs"), cx));
    assert_eq!(said(), "looked logs");
    step(&mut app, &mut |window, _| assert!(window.try_find("view-logs").is_some()));

    // Enter and the button send the same address. One already on its way is not sent again.
    step(&mut app, &mut |window, cx| window.click(part("letter", "email"), cx));
    step(&mut app, &mut |window, cx| window.input("ana@example.com", cx));
    press(&mut app, "enter");
    step(&mut app, &mut |window, cx| window.click(part("letter", "submit"), cx));
    step(&mut app, &mut |window, cx| window.click(part("busy", "submit"), cx));
    assert_eq!(said(), "sent ana@example.com, sent ana@example.com");

    for (id, answer) in [
        (part("archive", "edge"), "read /edge"),
        (part("cards", "card-0"), "passed /card-0"),
        (part("chips", "cloud"), "picked /cloud"),
        (inner("mega", "kits", "app"), "followed /app"),
        (inner("mega", "kits", "data"), "chose data, followed /data"),
        (part("mega", "primary-action"), "followed /start"),
    ] {
        step(&mut app, &mut |window, cx| window.click(id.clone(), cx));
        assert_eq!(said(), answer, "{id:?}");
    }
}

/// Copy longer than the place it has.
struct Narrow(Appearance);

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let copy = "A query runs beside the data it reads and never waits for the ocean.";
        let column = div().w(px(200.)).flex().flex_col();
        column.child(Text::new(&self.0, copy).id("copy")).child(Heading::new(&self.0, copy).id("heading"))
    }
}

#[test]
fn copy_and_headings_wrap_in_the_width_they_have() {
    let mut app = app();
    let handle: AnyWindowHandle = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        gpui_kit::open_window(options(), cx, |_, cx| cx.new(|_| Narrow(a))).unwrap().0
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        for id in ["copy", "heading"] {
            let place = window.find(id).bounds();
            assert!(place.size.width <= px(200.) && place.size.height > px(40.), "{id} keeps one line: {place:?}");
        }
    })
    .unwrap();
}

/// The Marketing components that move, in a page that scrolls.
struct Moving {
    a: Appearance,
    told: Rc<RefCell<Vec<String>>>,
    scroll: gpui_kit::ScrollHandle,
}

/// Two frames of 4 by 3 pixels, 100 and 200 milliseconds long.
const FRAMES: [u8; 115] = [
    71, 73, 70, 56, 57, 97, 4, 0, 3, 0, 129, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 33, 255, 11, 78, 69, 84, 83, 67,
    65, 80, 69, 50, 46, 48, 3, 1, 0, 0, 0, 33, 249, 4, 0, 10, 0, 0, 0, 44, 0, 0, 0, 0, 4, 0, 3, 0, 0, 8, 8, 0, 1, 8, 28,
    72, 80, 96, 64, 0, 33, 249, 4, 1, 20, 0, 1, 0, 44, 0, 0, 0, 0, 4, 0, 3, 0, 129, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    8, 8, 0, 1, 8, 28, 72, 80, 96, 64, 0, 59,
];

impl Render for Moving {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let tell = |what: &'static str| {
            let told = self.told.clone();
            move |value: String| told.borrow_mut().push(format!("{what} {value}"))
        };
        let (card, evidence, phrases, story) = (tell("turned"), tell("evidence"), tell("phrase"), tell("story"));
        let moving = Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Gif, FRAMES.to_vec()));
        let slide = |name: &'static str, tall: f32| CarouselSlide::new(name, div().id(name).test_support().h(px(tall)));
        div()
            .id("page")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                FlipCard::new(
                    a,
                    "card",
                    "Plan",
                    div().id("front").test_support().h(px(20.)),
                    div().id("back").test_support().h(px(80.)),
                )
                .on_change(move |details, _, _| card(details.to_string())),
            )
            .child(
                PerspectiveCarousel::new(a, "evidence", "Evidence", [slide("log", 20.), slide("trace", 90.), slide("row", 20.)])
                    .on_change(move |index, _, _| evidence(index.to_string())),
            )
            .child(
                TextRotate::new(a, "phrases", "Built for", ["Cloud", "Edge"].map(TextRotatePhrase::new))
                    .interval(Duration::from_secs(60))
                    .on_change(move |index, _, _| phrases(index.to_string())),
            )
            .child(
                ScrollDeck::new(
                    a,
                    "story",
                    "Story",
                    ["Capture", "Query", "Share"].map(|name| ScrollDeckSlide::new(name, name)),
                )
                .height(px(300.))
                .initial_index(1)
                .on_change(move |index, _, _| story(index.to_string())),
            )
            .child(BackgroundVideo::new(a, "film", moving).label("Edge regions").child(div().h(px(40.))))
            .child(Typing::new(a, "typing", "Query"))
            .child(
                ParallaxScene::new()
                    .h(px(400.))
                    .child(ParallaxLayer::new().speed(0.25).child(div().id("deep").test_support().h(px(50.)))),
            )
            .child(div().flex_none().h(px(2000.)))
    }
}

#[test]
fn marketing_components_move_and_stop_where_they_are_asked() {
    let mut app = app();
    let told = Rc::new(RefCell::new(Vec::new()));
    let (lines, scroll) = (told.clone(), gpui_kit::ScrollHandle::new());
    let page = scroll.clone();
    let handle: AnyWindowHandle = app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        cx.set_reduce_motion(false);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(700.), px(1600.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Moving { a, told: lines, scroll: page })).unwrap().0
    });
    let part = |id: &'static str, part: &'static str| ElementId::from((ElementId::from(id), part));
    let said = || told.take().join(", ");
    let step = |app: &mut HeadlessAppContext, act: &mut dyn FnMut(&mut Window, &mut App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        // Everything that moves is still within a second.
        for _ in 0..25 {
            app.advance_clock(Duration::from_millis(40));
            app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
        }
    };
    step(&mut app, &mut |_, _| {});
    assert_eq!(said(), "");

    // One side at a time, in the room of the taller one.
    let mut tall = px(0.);
    step(&mut app, &mut |window, _| {
        assert!(window.try_find("front").is_some() && window.try_find("back").is_none());
        tall = window.find("card").bounds().size.height;
        assert!(tall > px(100.), "{tall}");
    });
    step(&mut app, &mut |window, cx| window.click(part("card", "turn"), cx));
    step(&mut app, &mut |window, _| {
        assert!(window.try_find("back").is_some() && window.try_find("front").is_none());
        assert_eq!(window.find("card").bounds().size.height, tall);
    });
    assert_eq!(said(), "turned true");

    // The neighbours stand beside the current slide, behind it and lower.
    step(&mut app, &mut |window, _| {
        let [log, trace, row] = ["log", "trace", "row"].map(|name| window.find(name).bounds());
        assert!(trace.center().x > log.center().x && row.center().x < log.center().x, "{log:?} {trace:?} {row:?}");
        assert!(trace.size.width < log.size.width);
    });
    step(&mut app, &mut |window, cx| window.click(part("evidence", "next"), cx));
    step(&mut app, &mut |window, _| {
        let [log, trace] = ["log", "trace"].map(|name| window.find(name).bounds());
        assert!(log.center().x < trace.center().x && log.size.width < trace.size.width, "{log:?} {trace:?}");
    });
    assert_eq!(said(), "evidence 1");

    step(&mut app, &mut |window, cx| window.click(part("phrases", "next"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("2 of 2 — Edge").is_some()));
    assert_eq!(said(), "phrase 1");

    // The deck opens on the slide asked for; a dot and the keys go to another.
    let shown = |window: &mut Window| {
        let top = window.find("story").bounds().origin.y;
        ["slide-0", "slide-1", "slide-2"].map(|slide| (window.find(part("story", slide)).bounds().origin.y - top).as_f32())
    };
    step(&mut app, &mut |window, _| assert_eq!(shown(window), [-300., 0., 300.]));
    step(&mut app, &mut |window, cx| window.click(part("story", "dot-0"), cx));
    step(&mut app, &mut |window, _| assert_eq!(shown(window), [0., 300., 600.]));
    assert_eq!(said(), "story 0", "once, however long the way");
    step(&mut app, &mut |window, cx| window.click(part("story", "slide-0"), cx));
    step(&mut app, &mut |window, cx| window.press("pagedown", cx));
    step(&mut app, &mut |window, cx| window.press("pagedown", cx));
    step(&mut app, &mut |window, _| assert_eq!(shown(window), [-600., -300., 0.]));
    step(&mut app, &mut |window, cx| window.press("pageup", cx));
    assert_eq!(said(), "story 1, story 2, story 1");

    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("Play video").is_some()));
    step(&mut app, &mut |window, cx| window.click(part("film", "control"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("Pause video").is_some()));

    // The layer keeps three quarters of the scroll its scene has gone by.
    let mut place = px(0.);
    step(&mut app, &mut |window, _| place = window.find("deep").bounds().origin.y);
    let gone = place + px(100.);
    step(&mut app, &mut |_, _| scroll.set_offset(point(px(0.), -gone)));
    step(&mut app, &mut |window, _| {
        let at = window.find("deep").bounds().origin.y;
        assert_eq!(at, px(-25.), "it went {gone} from {place}");
    });
}
