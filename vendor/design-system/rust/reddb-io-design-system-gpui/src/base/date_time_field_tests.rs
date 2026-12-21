use crate::base::{Date, DateField, TimeField};
use crate::{Appearance, Scheme};
use gpui_kit::component::time_field::HourCycle;
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, Styled as _, Window, WindowBounds, WindowOptions, div, open_window, platform,
    point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

/// A form that keeps passing its first values, as an app that only listens would.
struct Form {
    appearance: Appearance,
    dates: Vec<Option<Date>>,
    times: Vec<Option<(u8, u8)>>,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let (dates, times) = (cx.entity().downgrade(), cx.entity().downgrade());
        a.canvas().size_full().child(
            div()
                .flex()
                .flex_col()
                .child(DateField::new(a, "due", None).label("Due").on_change(move |date, _, cx| {
                    dates.update(cx, |form, _| form.dates.push(date)).ok();
                }))
                .child(TimeField::new(a, "at", 9, 30).label("At").hour_cycle(HourCycle::H12).on_change(
                    move |time, _, cx| {
                        times.update(cx, |form, _| form.times.push(time)).ok();
                    },
                )),
        )
    }
}

fn part(field: &'static str, part: &'static str) -> (ElementId, &'static str) {
    (ElementId::from(field), part)
}

/// One user step per window update, so the segments hear each edit before the next.
fn step(app: &mut HeadlessAppContext, handle: impl Into<AnyWindowHandle>, act: impl FnOnce(&mut Window, &mut App)) {
    app.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
}

fn focused(window: &Window, field: &'static str, segment: &'static str) -> bool {
    window.find(part(field, segment)).focused() == Some(true)
}

// The web's SegmentField (kits/base/react/src/SegmentField.tsx): one field per
// segment named "<label>, <part>", digits only, focus moving on once a segment is
// full, a value only once the segments make a possible one, the arrows between
// segments, up and down stepping a clock, and a 12-hour clock's AM/PM toggle.
#[test]
fn segments_take_digits_move_on_when_full_and_report_only_a_possible_value_as_the_web_does() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(480.), px(320.)),
                })),
                focus: true,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Form { appearance, dates: Vec::new(), times: Vec::new() }),
        )
        .unwrap()
    });
    step(&mut app, handle, |window, cx| {
        for name in ["Due, year", "Due, month", "Due, day", "At, hour", "At, minute", "At, AM"] {
            assert!(window.try_find_by_label(name).is_some(), "{name}");
        }
        window.click(part("due", "year"), cx);
    });
    // Letters drop, and a full year moves focus on to the month.
    for character in ["2", "a", "0", "2", "4"] {
        step(&mut app, handle, |window, cx| window.input(character, cx));
    }
    step(&mut app, handle, |window, _| assert!(focused(window, "due", "month"), "a full year moves on"));
    for character in ["0", "2"] {
        step(&mut app, handle, |window, cx| window.input(character, cx));
    }
    step(&mut app, handle, |window, _| assert!(focused(window, "due", "day")));
    // February 30th makes no date, so nothing is reported until the 29th.
    for character in ["3", "0"] {
        step(&mut app, handle, |window, cx| window.input(character, cx));
    }
    assert!(view.read_with(&app, |form, _| form.dates.is_empty()), "no date for February 30th");
    for key in ["backspace", "backspace"] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
    }
    for character in ["2", "9"] {
        step(&mut app, handle, |window, cx| window.input(character, cx));
    }
    let date = |text: &str| text.parse::<Date>().ok();
    assert_eq!(view.read_with(&app, |form, _| form.dates.clone()), [date("2024-02-29")]);
    step(&mut app, handle, |window, cx| window.press("left", cx));
    step(&mut app, handle, |window, _| assert!(focused(window, "due", "month"), "left moves to the month"));

    // Up steps the hour; the 12-hour clock's toggle moves it by twelve.
    step(&mut app, handle, |window, cx| window.click(part("at", "hour"), cx));
    step(&mut app, handle, |window, cx| window.press("up", cx));
    step(&mut app, handle, |window, cx| window.click(part("at", "period"), cx));
    step(&mut app, handle, |window, _| {
        assert!(window.try_find_by_label("At, PM").is_some(), "the toggle reads PM after it");
    });
    assert_eq!(view.read_with(&app, |form, _| form.times.clone()), [Some((10, 30)), Some((22, 30))]);
}
