use crate::base::{NumberField, NumberFieldOptions, NumberFieldState};
use crate::{Appearance, Scheme};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext,
    IntoElement, ParentElement as _, Render, Styled as _, Window, WindowBounds, WindowOptions,
    open_window, platform, point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

/// An app that hears each change of a stepped field.
struct Limits {
    appearance: Appearance,
    limit: NumberFieldState,
    changes: Vec<Option<f64>>,
}

impl Render for Limits {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let limits = cx.entity().downgrade();
        self.appearance.canvas().size_full().child(
            NumberField::new(&self.appearance, "limit", "Limit", &self.limit)
                .default_value(5.)
                .min(0.)
                .max(10.)
                .step(5.)
                .on_change(move |value, _, cx| {
                    limits
                        .update(cx, |limits, _| limits.changes.push(value))
                        .ok();
                }),
        )
    }
}

/// One user step per window update, so the field hears each edit before the next.
fn step(
    app: &mut HeadlessAppContext,
    handle: impl Into<AnyWindowHandle>,
    act: impl FnOnce(&mut Window, &mut App),
) {
    app.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
}

// The web's NumberField: the default fills the field unreported, the increase
// Button steps by `step` and rests at `max`, and the arrow keys step too.
#[test]
fn a_number_field_steps_within_its_bounds_from_buttons_and_keys() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(640.), px(480.)),
                })),
                focus: true,
                show: false,
                ..Default::default()
            },
            cx,
            |window, cx| {
                let limit =
                    NumberFieldState::new(window, cx, NumberFieldOptions::default()).unwrap();
                cx.new(|_| Limits {
                    appearance,
                    limit,
                    changes: Vec::new(),
                })
            },
        )
        .unwrap()
    });
    let value = |app: &HeadlessAppContext| view.read_with(app, |limits, cx| limits.limit.value(cx));
    let changes =
        |app: &HeadlessAppContext| view.read_with(app, |limits, _| limits.changes.clone());
    let increment = || ElementId::from((ElementId::from("limit"), "increment"));
    step(&mut app, handle, |_, _| {});
    assert_eq!(value(&app), Some(5.), "the default fills the empty field");
    assert!(changes(&app).is_empty(), "a default is not an edit");

    step(&mut app, handle, |window, cx| window.click(increment(), cx));
    assert_eq!(changes(&app), vec![Some(10.)]);
    step(&mut app, handle, |window, cx| window.click(increment(), cx));
    assert_eq!(
        changes(&app),
        vec![Some(10.)],
        "the increase action rests at max"
    );

    step(&mut app, handle, |window, cx| window.press("down", cx));
    assert_eq!(
        changes(&app),
        vec![Some(10.), Some(5.)],
        "Down steps from the keyboard"
    );
}
