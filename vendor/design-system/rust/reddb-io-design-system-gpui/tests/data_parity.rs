//! The live data frames, rendered natively. They mirror the /motion lab, one
//! 260px column per motion level, `inset-md` padded and `gap-md` apart, with
//! the web's script:
//!
//! - "Live data" (the default scene): an EventLog (line layout) and a
//!   DataTable keyed by order; at 400ms two events and two rows arrive.
//! - "Write receipt" (`MOTION_CAPTURE_SCENE=receipt`): a DataTable of jobs
//!   keyed by id; at 400ms one job's state takes a new value.
//! - "Field progress" (`MOTION_CAPTURE_SCENE=field`): a large determinate
//!   field loader, "Backing up", at 20%; at 400ms it reads 80%.
//! - "Query result" (`MOTION_CAPTURE_SCENE=count`): a StatusBar reading
//!   "1,204 rows" and "38 ms"; at 400ms a new run reads 86 rows in 12 ms.
//! - "Request sections" (`MOTION_CAPTURE_SCENE=tabs`): Tabs on Summary; at
//!   400ms Settings is selected, and its panel follows the edge in.
//!
//! Capture ends at 2000ms.
//!
//! Environment: `MOTION_CAPTURE_OUT` (folder), `MOTION_CAPTURE_SCHEME`
//! (`light` or `dark`), `MOTION_CAPTURE_DENSITY` (`tiny`, `compact`,
//! `comfortable` or `spacious`) and `MOTION_CAPTURE_LEVEL` (0 to 3, one
//! column alone). Each frame is raw RGBA, with an index of sizes and times.
use reddb_design_system_gpui::{
    Assets, Density, MotionLevel,
    app::{StatusBar, StatusBarItem},
    base::{
        Appearance, LoadingIndicator, LoadingIndicatorSize, LoadingIndicatorVariant, NumberTickerFormat, Scheme, TabItem,
        Tabs,
    },
    data::{DataColumn, DataTable, EventLog, EventLogLayout, LogEvent},
    gpui::{
        self, AnyWindowHandle, AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _,
        Render, SharedString, Styled as _, Window, WindowBounds, WindowOptions, div, point, px, size,
        test::TestWindowExt as _,
    },
};
use std::{path::PathBuf, time::{Duration, Instant}};

const COLUMN: f32 = 260.;
const HEIGHT: f32 = 560.;
const ARRIVE: u64 = 400;
const END: u64 = 2000;

const EVENTS: [(&str, &str, &str); 6] = [
    ("e1", "17:07:01", "send: GET /orders"),
    ("e2", "17:07:02", "recv: 200 in 41ms"),
    ("e3", "17:07:03", "send: GET /orders/12"),
    ("e4", "17:07:04", "recv: 200 in 18ms"),
    ("e5", "17:07:05", "send: POST /orders"),
    ("e6", "17:07:06", "recv: 201 in 63ms"),
];
const ROWS: [(&str, &str); 4] = [("ord-1041", "sao"), ("ord-1042", "fra"), ("ord-1043", "gru"), ("ord-1044", "iad")];

fn rows(count: usize) -> Vec<Vec<SharedString>> {
    ROWS[..count].iter().map(|(id, region)| vec![SharedString::from(*id), SharedString::from(*region)]).collect()
}

fn jobs(written: bool) -> Vec<Vec<SharedString>> {
    [("job-12", "done"), ("job-13", if written { "done" } else { "running" }), ("job-14", "queued")]
        .iter()
        .map(|(id, state)| vec![SharedString::from(*id), SharedString::from(*state)])
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Live,
    Receipt,
    Field,
    Count,
    Tabs,
}

struct Frame {
    base: Appearance,
    scene: Scene,
    live: bool,
    levels: Vec<MotionLevel>,
    tables: Vec<DataTable>,
}

impl Render for Frame {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spatial = self.base.spatial();
        // The platform's reduced motion, read live, as an application's render does.
        let base = self.base.for_app(cx);
        let events: Vec<LogEvent> = EVENTS[..if self.live { 6 } else { 4 }]
            .iter()
            .map(|(id, time, message)| LogEvent::new(*id, *time, *message).source("App"))
            .collect();
        self.base.canvas().size_full().flex().children(self.levels.iter().enumerate().map(|(index, level)| {
            let a = base.with_motion(*level);
            let key = level.key();
            let column = div().w(px(COLUMN)).flex_shrink_0().p(spatial.inset_md()).flex().flex_col().gap(spatial.gap_md());
            if self.scene == Scene::Receipt {
                return column.child(self.tables[index].render(&a, "No jobs", window, |_, _, _| {}));
            }
            if self.scene == Scene::Field {
                return column.child(
                    LoadingIndicator::new(&a, SharedString::from(format!("backup-{key}")), "Backing up")
                        .variant(LoadingIndicatorVariant::Field)
                        .size(LoadingIndicatorSize::Large)
                        .value(if self.live { 0.8 } else { 0.2 }),
                );
            }
            if self.scene == Scene::Count {
                let (rows, ms) = if self.live { (86., 12.) } else { (1204., 38.) };
                return column.child(StatusBar::new(&a, SharedString::from(format!("query-{key}"))).label("Query result").items([
                    StatusBarItem::new("rows", "rows").value(rows),
                    StatusBarItem::new("time", "").value(ms).format(NumberTickerFormat::Duration).end(),
                ]));
            }
            if self.scene == Scene::Tabs {
                let panel = |text: &'static str| div().child(text);
                return column.child(
                    Tabs::new(&a, SharedString::from(format!("sections-{key}")), "Request sections", [
                        TabItem::new("summary", "Summary", panel("GET /orders returned 200 in 38 ms.")),
                        TabItem::new("events", "Events", panel("Four events, the last a receive.")),
                        TabItem::new("settings", "Settings", panel("Timeout 30 s, follow redirects.")),
                    ])
                    .value(if self.live { "settings" } else { "summary" }),
                );
            }
            column
                .child(
                    EventLog::new(&a, SharedString::from(format!("log-{key}")), "Requests", events.clone())
                        .layout(EventLogLayout::Line),
                )
                .child(self.tables[index].render(&a, "No orders", window, |_, _, _| {}))
        }))
    }
}

#[test]
fn record_the_live_data_frame() {
    let Ok(out) = std::env::var("MOTION_CAPTURE_OUT") else {
        return;
    };
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let scheme = match std::env::var("MOTION_CAPTURE_SCHEME").as_deref() {
        Ok("dark") => Scheme::Dark,
        _ => Scheme::Light,
    };
    let density = match std::env::var("MOTION_CAPTURE_DENSITY").as_deref() {
        Ok("tiny") => Density::Tiny,
        Ok("compact") => Density::Compact,
        Ok("spacious") => Density::Spacious,
        _ => Density::Comfortable,
    };
    let only: Option<usize> = std::env::var("MOTION_CAPTURE_LEVEL").ok().and_then(|v| v.parse().ok());
    let levels: Vec<MotionLevel> = match only {
        Some(level) => vec![MotionLevel::ALL[level]],
        None => MotionLevel::ALL.to_vec(),
    };
    let scene = match std::env::var("MOTION_CAPTURE_SCENE").as_deref() {
        Ok("receipt") => Scene::Receipt,
        Ok("field") => Scene::Field,
        Ok("count") => Scene::Count,
        Ok("tabs") => Scene::Tabs,
        _ => Scene::Live,
    };
    let receipt = scene == Scene::Receipt;
    let (width, height) = (COLUMN * levels.len() as f32, HEIGHT);
    gpui::application().with_assets(Assets).run(move |cx| {
        // Windows with animation effects off reads as reduced motion; record full motion.
        cx.set_reduce_motion(false);
        let base = Appearance::initialize(cx, scheme).region(Some(density));
        let mut frame: Option<Entity<Frame>> = None;
        let handle = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(width), px(height)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                |_, cx| {
                    let tables = levels
                        .iter()
                        .map(|level| {
                            let (id, label, columns, first) = if receipt {
                                let columns = vec![DataColumn::new("Job").key("id"), DataColumn::new("State").key("state")];
                                ("jobs", "Jobs", columns, jobs(false))
                            } else {
                                let columns = vec![DataColumn::new("Order").key("id"), DataColumn::new("Region").key("region")];
                                ("orders", "Orders", columns, rows(2))
                            };
                            DataTable::new(SharedString::from(format!("{id}-{}", level.key())), label, columns, first, cx)
                                .unwrap()
                                .with_row_key("id")
                        })
                        .collect();
                    let root = cx.new(|_| Frame { base: base.clone(), scene, live: false, levels: levels.clone(), tables });
                    frame = Some(root.clone());
                    root
                },
            )
            .unwrap();
        let frame = frame.unwrap();
        let window: AnyWindowHandle = handle.into();
        cx.update_window(window, |_, window, _| window.resize(size(px(width), px(height)))).unwrap();
        cx.spawn(async move |cx| {
            let mut index = Vec::new();
            let start = Instant::now();
            let mut arrived: Option<f64> = None;
            let mut n = 0;
            loop {
                let t = start.elapsed().as_millis() as u64;
                if t >= END {
                    break;
                }
                if t >= ARRIVE && arrived.is_none() {
                    arrived = Some(start.elapsed().as_secs_f64() * 1000.);
                    let frame = frame.clone();
                    cx.update(|cx| {
                        frame.update(cx, |frame, cx| {
                            frame.live = true;
                            let next = if frame.scene == Scene::Receipt { jobs(true) } else { rows(4) };
                            for table in &mut frame.tables {
                                table.replace_rows(next.clone()).unwrap();
                            }
                            cx.notify();
                        })
                    });
                }
                let shot = cx.update(|cx| {
                    cx.set_reduce_motion(false);
                    cx.update_window(window, |_, window, cx| {
                        window.render_frame(cx);
                        let image = window.render_to_image().unwrap();
                        (image.width(), image.height(), image.into_raw())
                    })
                    .unwrap()
                });
                let at = start.elapsed().as_secs_f64() * 1000.;
                std::fs::write(out.join(format!("frame-{n:03}.rgba")), &shot.2).unwrap();
                index.push(serde_json::json!({ "frame": n, "ms": at, "width": shot.0, "height": shot.1 }));
                n += 1;
                cx.background_executor().timer(Duration::from_millis(10)).await;
            }
            let meta = serde_json::json!({ "arrived": arrived, "frames": index });
            std::fs::write(out.join("index.json"), serde_json::to_vec_pretty(&meta).unwrap()).unwrap();
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
