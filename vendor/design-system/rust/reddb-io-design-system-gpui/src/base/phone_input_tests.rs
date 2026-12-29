use crate::base::PhoneInput;
use crate::{Appearance, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, Styled as _, Window, WindowBounds, WindowOptions, open_window, platform, point,
    px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

/// A form that keeps passing its first value, as an app that only listens would.
struct Form {
    appearance: Appearance,
    values: Vec<String>,
    countries: Vec<String>,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (values, countries) = (cx.entity().downgrade(), cx.entity().downgrade());
        self.appearance.canvas().size_full().child(
            PhoneInput::new(&self.appearance, "phone", "+1", "")
                .label("Phone")
                .on_change(move |value, _, cx| {
                    values.update(cx, |form, _| form.values.push(value.to_string())).ok();
                })
                .on_country_change(move |country, _, cx| {
                    countries.update(cx, |form, _| form.countries.push(country.to_string())).ok();
                }),
        )
    }
}

/// One user step per window update, so the field hears each edit before the next.
fn step(app: &mut HeadlessAppContext, handle: impl Into<AnyWindowHandle>, act: impl FnOnce(&mut Window, &mut App)) {
    app.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
}

/// A window holding one US PhoneInput.
fn open_form() -> (HeadlessAppContext, AnyWindowHandle, gpui_kit::Entity<Form>) {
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
            |_, cx| cx.new(|_| Form { appearance, values: Vec::new(), countries: Vec::new() }),
        )
        .unwrap()
    });
    (app, handle, view)
}

fn number() -> (ElementId, &'static str) {
    (ElementId::from("phone"), "number")
}

// The web's PhoneInput: the country choice reads as the flag and calling code and
// is named "Country: <name>"; the number reports `+<code><digits>`; a pasted
// international number takes its own country; a country chosen from the search
// re-reads the number under its code.
#[test]
fn the_country_choice_and_the_number_report_an_international_value_as_the_web_does() {
    let (mut app, handle, view) = open_form();
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find_by_label("Country: United States").is_some(), "the choice names its country");
        window.click(number(), cx);
    });
    step(&mut app, handle, |window, cx| window.input("(201) 555-0123", cx));
    assert_eq!(view.read_with(&app, |form, _| form.values.last().cloned()), Some("+12015550123".into()));

    // An international paste takes its own country and shows its national digits.
    step(&mut app, handle, |window, cx| window.press("ctrl-a", cx));
    step(&mut app, handle, |window, cx| window.input("+44 20 7946 0958", cx));
    step(&mut app, handle, |window, _| {
        assert!(window.try_find_by_label("Country: United Kingdom").is_some(), "the paste picks its country");
    });
    let (values, countries) = view.read_with(&app, |form, _| (form.values.clone(), form.countries.clone()));
    assert_eq!(values.last().map(String::as_str), Some("+442079460958"));
    assert_eq!(countries, ["GB"]);

    // Searching by name and choosing re-reads the number under the new code.
    step(&mut app, handle, |window, cx| window.click("select-trigger", cx));
    step(&mut app, handle, |window, cx| window.input("Brazil", cx));
    step(&mut app, handle, |window, cx| window.hover("BR", cx));
    step(&mut app, handle, |window, cx| window.click("BR", cx));
    step(&mut app, handle, |window, _| {
        assert!(window.try_find_by_label("Country: Brazil").is_some());
        assert_eq!(window.find(number()).focused(), Some(true), "focus returns to the number");
    });
    let (values, countries) = view.read_with(&app, |form, _| (form.values.clone(), form.countries.clone()));
    assert_eq!(values.last().map(String::as_str), Some("+552079460958"));
    assert_eq!(countries, ["GB", "BR"]);
}

// As the web's `bindPhoneEditing`: the number is written as its country writes
// it while it is typed, and Backspace on a separator takes the digit before it.
#[test]
fn the_number_is_written_as_its_country_writes_it_and_a_separator_takes_its_digit() {
    let (mut app, handle, view) = open_form();
    step(&mut app, handle, |window, cx| window.click(number(), cx));
    step(&mut app, handle, |window, cx| window.input("201555", cx));
    step(&mut app, handle, |window, _| assert_eq!(window.find(number()).value(), Some("(201) 555")));
    step(&mut app, handle, |window, cx| window.input("0123", cx));
    step(&mut app, handle, |window, _| assert_eq!(window.find(number()).value(), Some("(201) 555-0123")));
    for _ in 0..4 {
        step(&mut app, handle, |window, cx| window.press("left", cx));
    }
    step(&mut app, handle, |window, cx| window.press("backspace", cx));
    step(&mut app, handle, |window, _| assert_eq!(window.find(number()).value(), Some("(201) 550-123")));
    assert_eq!(view.read_with(&app, |form, _| form.values.last().cloned()), Some("+1201550123".into()));
    // The caret stays after the same digits: the next digit goes where the 5 was.
    step(&mut app, handle, |window, cx| window.input("5", cx));
    step(&mut app, handle, |window, _| assert_eq!(window.find(number()).value(), Some("(201) 555-0123")));
}
