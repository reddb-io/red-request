//! Progress, Meter, RadialProgress, Rating, Steps and Pagination at every size, on the pixels the
//! web's classes give (`kits/base/test/status-sizes.test.ts`), and what they do as they finish.

use super::*;
use crate::{Appearance, ControlSize, Density, MotionLevel, Scheme};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, WindowBounds, WindowOptions, div, open_window, platform, point, px, size,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

pub(crate) const SIZES: [FieldSize; 5] = [FieldSize::Xs, FieldSize::Sm, FieldSize::Md, FieldSize::Lg, FieldSize::Xl];
pub(crate) const CONTROLS: [ControlSize; 8] = [
    ControlSize::ThreeXs,
    ControlSize::TwoXs,
    ControlSize::Xs,
    ControlSize::Sm,
    ControlSize::Md,
    ControlSize::Lg,
    ControlSize::Xl,
    ControlSize::TwoXl,
];

pub(crate) fn window<V: Render>(
    app: &mut HeadlessAppContext,
    view: impl FnOnce(Appearance) -> V + 'static,
    density: Density,
    motion: MotionLevel,
) -> (AnyWindowHandle, Appearance) {
    app.update(|cx| {
        let a = Appearance::initialize(cx, Scheme::Light);
        cx.set_reduce_motion(false);
        let a = a.for_app(cx).region(Some(density)).with_motion(motion);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(1200.), px(1600.)) })),
            focus: false,
            show: false,
            ..Default::default()
        };
        let sheet = view(a.clone());
        (open_window(options, cx, |_, cx| cx.new(|_| sheet)).unwrap().0, a)
    })
}

pub(crate) fn headless() -> HeadlessAppContext {
    let text = platform::current_platform(true).text_system();
    HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets))
}

/// Every component at every size, or one Progress and one Steps that `done` finishes.
struct Sheet {
    a: Appearance,
    done: Option<Rc<Cell<bool>>>,
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let cell = |name: SharedString| div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(200.));
        if let Some(done) = &self.done {
            let done = done.get();
            let state = if done { StepState::Complete } else { StepState::Current };
            return div()
                .p(px(20.))
                .child(cell("bar".into()).child(Progress::new(a, "work", "Work", Some(if done { 100. } else { 80. }))))
                .child(cell("trail".into()).child(Steps::new(a, "steps", "Steps", [StepItem::new("plan", "Plan", state)])))
                .into_any_element();
        }
        let sizes = SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(cell(id("bar")).child(Progress::new(a, id("progress"), "Work", Some(40.)).size(size)))
                .child(cell(id("reading")).child(Meter::new(a, id("meter"), "Disk", 40.).label_hidden(true).value_hidden(true).size(size)))
                .child(RadialProgress::new(a, id("ring"), id("ring"), Some(40.)).size(size))
                .child(Rating::new(a, id("score"), "Score", 3).size(size))
                .child(cell(id("trail")).child(Steps::new(a, id("steps"), "Steps", [StepItem::new("plan", "Plan", StepState::Complete)]).size(size)))
        });
        let pagers = CONTROLS.iter().enumerate().map(|(i, &size)| {
            Pagination::new(a, SharedString::from(format!("pager-{i}")), "Results", 2, 9).pages([1, 2]).size(size).on_change(|_, _, _| {})
        });
        div()
            .child(div().flex().items_start().children(sizes))
            .child(div().flex().flex_col().children(pagers))
            .into_any_element()
    }
}

#[test]
fn each_size_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    // The bar, the ring, the star's square and the pages: the pixels of the web's classes.
    for (density, bars, rings, squares, pages) in [
        (Density::Tiny, [2., 3., 4., 6., 8.], [20., 44., 48., 67.2, 96.], [16., 20., 22., 24., 28.], [14., 16., 20., 22., 24., 28., 32., 36.]),
        (Density::Compact, [3., 5., 6., 9., 12.], [20., 48., 56., 86.4, 120.], [18., 20., 24., 28., 36.], [16., 18., 20., 24., 28., 36., 40., 44.]),
        (Density::Comfortable, [4., 6., 8., 12., 16.], [20., 48., 64., 96., 132.], [18., 20., 24., 32., 40.], [16., 18., 20., 24., 32., 40., 44., 48.]),
        (Density::Spacious, [6., 9., 12., 18., 24.], [24., 64., 80., 115.2, 168.], [22., 24., 32., 40., 48.], [20., 22., 24., 32., 40., 48., 56., 64.]),
    ] {
        let (handle, _) = window(&mut app, |a| Sheet { a, done: None }, density, MotionLevel::Tactile);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let label = |window: &Window, name: String| window.find_by_label(&name).bounds().size.height.as_f32();
            for i in 0..SIZES.len() {
                assert_eq!(label(window, format!("bar-{i}")), bars[i], "{density:?} Progress {:?}", SIZES[i]);
                assert_eq!(label(window, format!("reading-{i}")), bars[i], "{density:?} Meter {:?}", SIZES[i]);
                let ring = label(window, format!("ring-{i}"));
                assert!((ring - rings[i]).abs() < 0.6, "{density:?} ring {:?}: {ring}, on the web {}", SIZES[i], rings[i]);
                let star = window.find((ElementId::from(SharedString::from(format!("score-{i}"))), "1")).bounds().size;
                assert_eq!((star.width.as_f32(), star.height.as_f32()), (squares[i], squares[i]), "{density:?} star {:?}", SIZES[i]);
                let trail = label(window, format!("trail-{i}"));
                assert!(trail >= squares[i], "{density:?} marker {:?}: {trail}", SIZES[i]);
            }
            for (i, height) in pages.iter().enumerate() {
                let page = window.find((ElementId::from(SharedString::from(format!("pager-{i}"))), "page-2")).bounds().size;
                assert_eq!(page.height.as_f32(), *height, "{density:?} page {:?}", CONTROLS[i]);
                assert!(page.width >= page.height, "{density:?} page {:?}: {page:?}", CONTROLS[i]);
            }
        })
        .unwrap();
    }
}

/// The top and the height of every quad inside the element named `label`, as drawn now. A quad
/// with a radius is painted in strips, each the whole quad behind its own mask: it counts once.
pub(crate) fn marks(app: &mut HeadlessAppContext, handle: AnyWindowHandle, label: &str) -> Vec<(f32, f32)> {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        let scale = window.scale_factor();
        let cell = window.find_by_label(label).bounds();
        let (left, right) = (cell.origin.x.as_f32() * scale, (cell.origin.x + cell.size.width).as_f32() * scale);
        let (top, bottom) = (cell.origin.y.as_f32() * scale, (cell.origin.y + cell.size.height).as_f32() * scale);
        let mut seen = Vec::new();
        window
            .painted_quads()
            .iter()
            .filter(|quad| {
                let first = !seen.contains(&quad.bounds);
                if first {
                    seen.push(quad.bounds);
                }
                first
            })
            .filter(|quad| {
                let middle = quad.bounds.origin.y.as_f32() + quad.bounds.size.height.as_f32() / 2.;
                let x = quad.bounds.origin.x.as_f32();
                x >= left - 8. * scale && x < right && middle >= top && middle <= bottom && quad.bounds.size.height.as_f32() < 60. * scale
            })
            .map(|quad| (quad.bounds.origin.y.as_f32() / scale, quad.bounds.size.height.as_f32() / scale))
            .collect()
    })
    .unwrap()
}

/// The tallest quad inside the element named `label`, as drawn now.
fn tallest(app: &mut HeadlessAppContext, handle: AnyWindowHandle, label: &str) -> f32 {
    marks(app, handle, label).iter().map(|mark| mark.1).fold(0., f32::max)
}

#[test]
fn a_bar_that_gets_to_its_end_swells_once_and_a_finished_step_pops() {
    let mut app = headless();
    let done = Rc::new(Cell::new(false));
    let shared = done.clone();
    let (handle, a) = window(&mut app, |a| Sheet { a, done: Some(shared) }, Density::Compact, MotionLevel::Playful);
    assert_eq!(tallest(&mut app, handle, "bar"), 6.);
    assert_eq!(tallest(&mut app, handle, "trail"), 24.);
    done.set(true);
    assert_eq!(tallest(&mut app, handle, "bar"), 6., "the fill gets there first");
    // The marker is at its largest the moment it is done: 1 + 0.05 × 2.4.
    assert!((tallest(&mut app, handle, "trail") - 24. * 1.12).abs() < 0.6);
    let (_, run) = a.pop().expect("playful pops");
    let mut thickest = 0f32;
    for _ in 0..40 {
        app.advance_clock(run.mul_f32(0.05));
        thickest = thickest.max(tallest(&mut app, handle, "bar"));
    }
    assert!((thickest - 12.).abs() < 1.2, "twice its thickness at playful: {thickest}");
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(tallest(&mut app, handle, "bar"), 6.);
    assert_eq!(tallest(&mut app, handle, "trail"), 24.);
}
