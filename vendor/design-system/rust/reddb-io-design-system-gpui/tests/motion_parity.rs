//! The motion parity frame, rendered natively. It mirrors the "Parity frame"
//! in the /motion lab: one 260px column per motion level holding a Switch,
//! a Checkbox, a Slider, Tabs, every loader and an indeterminate Progress,
//! `inset-md` padded and `gap-md` apart. The script is the same as on the web:
//!
//! - at 400ms Flip turns the Switch on, checks the Checkbox, moves the Slider
//!   from 3 to 8 and selects the last tab;
//! - at 1600ms the pointer rests on one column's Slider thumb, presses it at
//!   2200ms, releases it at 2800ms and leaves at 3400ms;
//! - capture ends at 4000ms.
//!
//! Environment: `MOTION_CAPTURE_OUT` (folder), `MOTION_CAPTURE_SCHEME`
//! (`light` or `dark`), `MOTION_CAPTURE_DENSITY` (`tiny`, `compact`,
//! `comfortable` or `spacious`), `MOTION_CAPTURE_HOVER` (the hovered column,
//! 0 to 3). Each frame is raw RGBA, with an index of sizes and times.
use reddb_design_system_gpui::{
    Assets, Density, MotionLevel,
    base::{
        Appearance, Checkbox, CheckboxState, LoadingIndicator, LoadingIndicatorVariant, Progress,
        Scheme, Slider, SliderState, Switch, TabItem, Tabs,
    },
    gpui::{
        self, AnyWindowHandle, AppContext as _, Bounds, Context, Entity, IntoElement, Modifiers,
        MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
        PlatformInput, Point, Render, SharedString, Styled as _, Window, WindowBounds,
        WindowOptions, div, point, px, size, test::TestWindowExt as _,
    },
};
use std::{path::PathBuf, time::{Duration, Instant}};

const COLUMN: f32 = 260.;
const HEIGHT: f32 = 420.;
const FLIP: u64 = 400;
const HOVER: u64 = 1600;
const DOWN: u64 = 2200;
const UP: u64 = 2800;
const LEAVE: u64 = 3400;
const END: u64 = 4000;

struct Frame {
    base: Appearance,
    on: bool,
    levels: Vec<MotionLevel>,
    sliders: Vec<Entity<SliderState>>,
}

impl Render for Frame {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let spatial = self.base.spatial();
        self.base.canvas().size_full().flex().children(self.levels.iter().enumerate().map(
            |(index, level)| {
                let a = self.base.with_motion(*level);
                let key = level.key();
                let id = |part: &str| SharedString::from(format!("{part}-{key}"));
                let loader = |variant, name: &str| {
                    LoadingIndicator::new(&a, id(name), "Loading").variant(variant).label_hidden(true)
                };
                div()
                    .w(px(COLUMN))
                    .flex_shrink_0()
                    .p(spatial.inset_md())
                    .flex()
                    .flex_col()
                    .gap(spatial.gap_md())
                    .child(Switch::new(&a, id("switch"), "Power", self.on))
                    .child(Checkbox::new(
                        &a,
                        id("check"),
                        "Approve",
                        if self.on { CheckboxState::Checked } else { CheckboxState::Unchecked },
                    ))
                    .child(Slider::new(&a, id("slider"), "Replicas", &self.sliders[index]))
                    .child(
                        Tabs::new(
                            &a,
                            id("tabs"),
                            "Database views",
                            [
                                TabItem::new("overview", "Rows", ""),
                                TabItem::new("jobs", "Jobs", ""),
                                TabItem::new("settings", "Logs", ""),
                            ],
                        )
                        .value(SharedString::from(if self.on { "settings" } else { "overview" }))
                        .list_only(true),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spatial.gap_md())
                            .child(loader(LoadingIndicatorVariant::Spinner, "spinner"))
                            .child(loader(LoadingIndicatorVariant::Dots, "dots"))
                            .child(loader(LoadingIndicatorVariant::Bars, "bars"))
                            .child(loader(LoadingIndicatorVariant::Orbit, "orbit"))
                            .child(loader(LoadingIndicatorVariant::Field, "field")),
                    )
                    .child(Progress::new(&a, id("progress"), "Rebuilding the index", None))
            },
        ))
    }
}

/// The hovered column's Slider thumb, found as the third band of primary
/// pixels from the top (Switch track, Checkbox box, then the Slider), at its
/// rightmost edge less the thumb radius.
fn thumb_center(image: &[u8], width: u32, column: u32, primary: u32) -> Point<gpui::Pixels> {
    let [r, g, b] = [(primary >> 24) as u8, (primary >> 16) as u8, (primary >> 8) as u8];
    let near = |a: u8, b: u8| a.abs_diff(b) < 24;
    let height = image.len() as u32 / 4 / width;
    let (from, to) = (column * COLUMN as u32, (column + 1) * COLUMN as u32);
    let hits = |y: u32| {
        (from..to).filter(move |x| {
            let i = ((y * width + x) * 4) as usize;
            near(image[i], r) && near(image[i + 1], g) && near(image[i + 2], b)
        })
    };
    let mut bands: Vec<(u32, u32)> = Vec::new();
    for y in 0..height {
        if hits(y).next().is_some() {
            match bands.last_mut() {
                Some(band) if band.1 + 1 == y => band.1 = y,
                _ => bands.push((y, y)),
            }
        }
    }
    let (top, bottom) = bands[2];
    let right = (top..=bottom).filter_map(|y| hits(y).max()).max().unwrap();
    let radius = (bottom - top + 1) as f32 / 2.;
    point(px(right as f32 + 1. - radius), px(top as f32 + radius))
}

#[test]
fn record_the_parity_frame() {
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
    // `MOTION_CAPTURE_LEVEL` (0 to 3) records that column alone, which reads
    // back four times faster; without it all four render and one is hovered.
    let only: Option<usize> = std::env::var("MOTION_CAPTURE_LEVEL").ok().and_then(|v| v.parse().ok());
    let levels: Vec<MotionLevel> = match only {
        Some(level) => vec![MotionLevel::ALL[level]],
        None => MotionLevel::ALL.to_vec(),
    };
    let hover: u32 = if only.is_some() {
        0
    } else {
        std::env::var("MOTION_CAPTURE_HOVER").ok().and_then(|v| v.parse().ok()).unwrap_or(1)
    };
    let (width, height) = (COLUMN * levels.len() as f32, HEIGHT);
    gpui::application().with_assets(Assets).run(move |cx| {
        // Windows with animation effects off reads as reduced motion; record full motion.
        cx.set_reduce_motion(false);
        let base = Appearance::initialize(cx, scheme).region(Some(density));
        let rgba = gpui::Rgba::from(base.palette().primary.gpui());
        let primary = ((rgba.r * 255.).round() as u32) << 24 | ((rgba.g * 255.).round() as u32) << 16 | ((rgba.b * 255.).round() as u32) << 8 | 0xff;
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
                    let sliders = (0..levels.len())
                        .map(|_| cx.new(|_| SliderState::new().min(1.).max(9.).step(1.).default_value(3.)))
                        .collect();
                    let root = cx.new(|_| Frame { base: base.clone(), on: false, levels: levels.clone(), sliders });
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
            let mut done = [false; 5];
            let mut last: Vec<u8> = Vec::new();
            let mut thumb = point(px(0.), px(0.));
            let mut n = 0;
            loop {
                let t = start.elapsed().as_millis() as u64;
                if t >= END {
                    break;
                }
                let input = |event: PlatformInput, cx: &mut gpui::AsyncApp| {
                    cx.update(|cx| {
                        cx.update_window(window, |_, window, cx| {
                            window.dispatch_event(event, cx);
                        })
                        .unwrap()
                    });
                };
                if t >= FLIP && !done[0] {
                    done[0] = true;
                    let frame = frame.clone();
                    cx.update(|cx| {
                        cx.update_window(window, |_, window, cx| {
                            frame.update(cx, |frame, cx| {
                                frame.on = true;
                                for slider in &frame.sliders {
                                    slider.update(cx, |s, cx| s.set_value(8., window, cx));
                                }
                                cx.notify();
                            });
                        })
                        .unwrap()
                    });
                }
                if t >= HOVER && !done[1] {
                    done[1] = true;
                    thumb = thumb_center(&last, width as u32, hover, primary);
                    input(PlatformInput::MouseMove(MouseMoveEvent { position: thumb, ..Default::default() }), cx);
                }
                if t >= DOWN && !done[2] {
                    done[2] = true;
                    input(
                        PlatformInput::MouseDown(MouseDownEvent {
                            button: MouseButton::Left,
                            position: thumb,
                            click_count: 1,
                            modifiers: Modifiers::default(),
                            ..Default::default()
                        }),
                        cx,
                    );
                }
                if t >= UP && !done[3] {
                    done[3] = true;
                    input(
                        PlatformInput::MouseUp(MouseUpEvent {
                            button: MouseButton::Left,
                            position: thumb,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                }
                if t >= LEAVE && !done[4] {
                    done[4] = true;
                    let away = point(px(width - 2.), px(height - 2.));
                    input(PlatformInput::MouseMove(MouseMoveEvent { position: away, ..Default::default() }), cx);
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
                last = shot.2;
                n += 1;
                cx.background_executor().timer(Duration::from_millis(10)).await;
            }
            let meta = serde_json::json!({ "thumb": [f32::from(thumb.x), f32::from(thumb.y)], "frames": index });
            std::fs::write(out.join("index.json"), serde_json::to_vec_pretty(&meta).unwrap()).unwrap();
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
