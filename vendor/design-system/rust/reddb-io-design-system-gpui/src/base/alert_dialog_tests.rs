use crate::base::{AlertDialog, MorphSource};
use crate::{Appearance, MotionLevel, Scheme};
use gpui_kit::{
    App, AppContext as _, Bounds, Context, ElementId, Entity, HeadlessAppContext, IntoElement,
    InteractiveElement as _, ParentElement as _, Render, Role, Styled as _, TestSupportExt as _, Window,
    WindowBounds, WindowOptions, div,
    open_window, platform, point, px, size, test::{TestQueryExt as _, TestWindowExt as _},
};
use std::sync::Arc;

struct Remove {
    appearance: Appearance,
    cancelled: usize,
}

impl Render for Remove {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page: Entity<Self> = cx.entity();
        self.appearance.canvas().size_full().child(
            AlertDialog::new(&self.appearance, "remove", "Remove project?", "")
                .trigger("Remove project")
                .confirm_label("Remove")
                .on_cancel(move |_, _, cx| page.update(cx, |page, _| page.cancelled += 1)),
        )
    }
}

// The web's AlertDialog: its trigger opens a modal `alertdialog` named by its
// title, and Cancel closes it.
#[test]
fn an_alert_dialog_opens_from_its_trigger_and_cancel_closes_it() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(640.), px(480.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(|_| Remove { appearance, cancelled: 0 })).unwrap()
    });
    let control = |name: &'static str| (ElementId::from("remove"), name);
    let mut step = |act: &dyn Fn(&mut Window, &mut App)| {
        app.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
    };
    step(&|window, cx| window.click(control("trigger"), cx));
    step(&|window, _| {
        assert!(window.try_find_by_label("Remove project?").is_some(), "named by its title");
        assert_eq!(window.find(control("panel")).role(), Some(Role::AlertDialog));
        assert!(window.try_find(control("close")).is_none(), "no close control");
    });
    step(&|window, cx| window.click(control("cancel"), cx));
    step(&|window, _| assert!(window.try_find_by_label("Remove project?").is_none()));
    assert_eq!(view.read_with(&app, |page, _| page.cancelled), 1);
}

struct RemoveRow {
    appearance: Appearance,
}

impl Render for RemoveRow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        a.canvas()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(8.))
            .gap(px(8.))
            .child(MorphSource::new("row-3", div().id("row-3").test_support().w(px(600.)).h(px(36.))))
            .child(AlertDialog::new(a, "remove", "Remove row 3?", "").trigger("Remove").confirm_label("Remove").morph_from("row-3"))
    }
}

fn remove_row(app: &mut HeadlessAppContext, motion: MotionLevel) -> (gpui_kit::AnyWindowHandle, Option<(crate::SpringSpec, std::time::Duration)>) {
    app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        cx.set_reduce_motion(false);
        let appearance = appearance.for_app(cx).with_motion(motion);
        let settle = appearance.settle();
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(640.), px(480.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: false,
            show: false,
            ..Default::default()
        };
        let (handle, _) = open_window(options, cx, |_, cx| cx.new(|_| RemoveRow { appearance })).unwrap();
        (handle, settle)
    })
}

// The web's AlertDialog forwards morphFrom to its Dialog: the alert grows out of
// the row on the settle spring and lands centred, an `alertdialog` throughout.
#[test]
fn an_alert_dialog_opens_out_of_its_morph_source_on_the_settle_spring() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, settle) = remove_row(&mut app, MotionLevel::Tactile);
    let (spring, run) = settle.expect("tactile settles");
    let panel = (ElementId::from("remove"), "panel");
    let (row, first) = app
        .update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click((ElementId::from("remove"), "trigger"), cx);
            window.render_frame(cx);
            assert_eq!(window.find(panel.clone()).role(), Some(Role::AlertDialog));
            (window.find("row-3").bounds(), window.find(panel.clone()).bounds())
        })
        .unwrap();
    assert_eq!(first.origin, row.origin, "it starts on the row's top-left");
    app.advance_clock(run / 2);
    let middle = app
        .update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.find(panel.clone()).bounds()
        })
        .unwrap();
    app.advance_clock(run);
    let rest = app
        .update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.find(panel.clone()).bounds()
        })
        .unwrap();
    assert_eq!(rest.size.width, px(448.), "the alert's own width");
    assert!((rest.center().x - px(320.)).abs() < px(1.), "{rest:?}");
    let p = spring.position(0.5 * spring.settle_ms as f32 / 1000.);
    let expected = row.origin.x + (rest.origin.x - row.origin.x) * p;
    assert!((middle.origin.x - expected).abs() < px(1.), "{middle:?} vs {expected:?} at {p}");
}

// At calm there is no settle spring: the alert enters in its own place, as always.
#[test]
fn a_calm_alert_dialog_with_a_morph_source_enters_as_it_always_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, settle) = remove_row(&mut app, MotionLevel::Calm);
    assert!(settle.is_none());
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click((ElementId::from("remove"), "trigger"), cx);
        window.render_frame(cx);
        let panel = window.find((ElementId::from("remove"), "panel")).bounds();
        assert!((panel.center().x - px(320.)).abs() < px(1.), "{panel:?}");
    })
    .unwrap();
}
