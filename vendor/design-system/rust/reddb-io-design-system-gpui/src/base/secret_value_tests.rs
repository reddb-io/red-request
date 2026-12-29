use crate::base::{SecretHideReason, SecretValue};
use crate::{Appearance, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::sync::Arc;
use std::time::Duration;

/// An application that retrieves the secret when asked and drops it when told it hid.
struct Keys {
    appearance: Appearance,
    value: Option<&'static str>,
    revealed: bool,
    hidden: Vec<SecretHideReason>,
}

impl Render for Keys {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let view = cx.entity().downgrade();
        let mut secret = SecretValue::new(a, "key", "API key").revealable(true).revealed(self.revealed).on_revealed_change(
            move |revealed, reason, _, cx| {
                view.update(cx, |keys, cx| {
                    keys.revealed = revealed;
                    if revealed {
                        keys.value = Some("sk-live-1");
                    } else {
                        keys.value = None;
                        keys.hidden.push(reason);
                    }
                    cx.notify();
                })
                .ok();
            },
        );
        if let Some(value) = self.value {
            secret = secret.value(value);
        }
        a.canvas().size_full().child(secret)
    }
}

fn toggle() -> (ElementId, &'static str) {
    (ElementId::from("key"), "toggle")
}

// The web's SecretValue contract (kits/base/src/core/secret-value.ts): masked by
// default, revealed on the application's say-so, hidden again by the Hide action,
// by the exposure lifetime and by a value change while it shows.
#[test]
fn reveals_on_request_and_hides_by_action_lifetime_and_value_change_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(480.), px(240.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Keys { appearance, value: None, revealed: false, hidden: Vec::new() }),
        )
        .unwrap()
    });
    let frame = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
        })
        .unwrap();
    };

    // Masked, whatever the secret: the group is named by its label, the mask reads the hidden label.
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find_by_label("API key").is_some());
        assert!(window.try_find_by_label("Hidden value").is_some());
        assert!(window.try_find_by_label("Reveal API key").is_some());
        window.click(toggle(), cx);
    })
    .unwrap();
    frame(&mut app);
    app.update_window(handle, |_, window, _| {
        assert!(window.try_find_by_label("Hidden value").is_none(), "the value shows once revealed");
        assert!(window.try_find_by_label("Hide API key").is_some());
    })
    .unwrap();

    // The exposure lifetime (30 s) hides it and tells the application.
    app.advance_clock(Duration::from_secs(31));
    app.run_until_parked();
    frame(&mut app);
    assert_eq!(view.read_with(&app, |keys, _| keys.hidden.clone()), [SecretHideReason::Timeout]);
    app.update_window(handle, |_, window, cx| {
        assert!(window.try_find_by_label("Hidden value").is_some(), "masked again after the lifetime");
        window.click(toggle(), cx);
    })
    .unwrap();
    frame(&mut app);

    // The Hide action.
    app.update_window(handle, |_, window, cx| window.click(toggle(), cx)).unwrap();
    frame(&mut app);
    assert_eq!(
        view.read_with(&app, |keys, _| keys.hidden.clone()),
        [SecretHideReason::Timeout, SecretHideReason::Control]
    );

    // A new value while one shows hides it instead of swapping it in.
    app.update_window(handle, |_, window, cx| window.click(toggle(), cx)).unwrap();
    frame(&mut app);
    view.update(&mut app, |keys, cx| {
        keys.value = Some("sk-live-2");
        cx.notify();
    });
    frame(&mut app);
    app.run_until_parked();
    frame(&mut app);
    assert_eq!(
        view.read_with(&app, |keys, _| keys.hidden.last().copied()),
        Some(SecretHideReason::ValueChange)
    );
    app.update_window(handle, |_, window, _| {
        assert!(window.try_find_by_label("Hidden value").is_some(), "masked after the value changed");
    })
    .unwrap();
}
