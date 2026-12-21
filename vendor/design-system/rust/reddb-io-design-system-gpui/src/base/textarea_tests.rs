use crate::base::Textarea;
use crate::{Appearance, Scheme};
use gpui_kit::component::input::TextareaState;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, Focusable as _,
    HeadlessAppContext, IntoElement, ParentElement as _, Render, Styled as _, Window, WindowBounds,
    WindowOptions, open_window, platform, point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

/// A form that echoes every edit back as the Textarea's `value`, as a controlled web field.
struct Notes {
    appearance: Appearance,
    state: Entity<TextareaState>,
    value: String,
    changes: Vec<String>,
}

impl Render for Notes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notes = cx.entity().downgrade();
        self.appearance.canvas().size_full().child(
            Textarea::new(&self.appearance, "notes", &self.state, "Notes")
                .value(self.value.clone())
                .on_change(move |text, _, cx| {
                    notes
                        .update(cx, |notes, cx| {
                            notes.value = text.to_string();
                            notes.changes.push(text.to_string());
                            cx.notify();
                        })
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

// The web's Textarea: `value` is shown, `onvaluechange` hears each edit with the whole
// text, and Enter breaks the line.
#[test]
fn a_textarea_shows_its_value_and_reports_each_edit() {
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
                let state = cx.new(|cx| TextareaState::new(window, cx));
                cx.new(|_| Notes {
                    appearance,
                    state,
                    value: "Draft".into(),
                    changes: Vec::new(),
                })
            },
        )
        .unwrap()
    });
    step(&mut app, handle, |window, cx| {
        let state = view.read(cx).state.clone();
        state.read(cx).focus_handle(cx).focus(window, cx);
    });
    let shown = view.read_with(&app, |notes, cx| notes.state.read(cx).value().to_string());
    assert_eq!(
        shown, "Draft",
        "the caller's value is written into the field"
    );

    step(&mut app, handle, |window, cx| window.press("end", cx));
    step(&mut app, handle, |window, cx| window.input("!", cx));
    let changes = view.read_with(&app, |notes, _| notes.changes.clone());
    assert_eq!(
        changes.last().map(String::as_str),
        Some("Draft!"),
        "each edit reports the whole text"
    );
    assert_eq!(changes.len(), 1);

    // Multi-line, as a native <textarea>: Enter starts a new line.
    step(&mut app, handle, |window, cx| window.press("enter", cx));
    step(&mut app, handle, |window, cx| window.input("Ship", cx));
    let last = view.read_with(&app, |notes, _| notes.changes.last().cloned());
    assert_eq!(last.as_deref(), Some("Draft!
Ship"));
}
