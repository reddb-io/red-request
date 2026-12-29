//! Every form field that carries its own label, at every size, held to the web's heights.

use super::*;
use crate::{Appearance, ControlSize, Density, Scheme};
use gpui_kit::{
    AnyElement, AppContext as _, Bounds, Context, HeadlessAppContext, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, WindowBounds, WindowOptions, component::time_field::HourCycle, div, open_window,
    platform, point, px, size, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::sync::Arc;

const SIZES: [InputSize; 5] = [InputSize::Xs, InputSize::Sm, InputSize::Md, InputSize::Lg, InputSize::Xl];

struct Sheet {
    a: Appearance,
    count: NumberFieldState,
    region: Combobox,
    backup: Select,
}

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = move |name: &str| SharedString::from(format!("{name}-{i}"));
            let control = ControlSize::from(size);
            let stay = DateRange::between(day("2026-12-24"), day("2026-12-28"));
            let fields: [AnyElement; 10] = [
                NumberField::new(a, id("count"), "Replicas", &self.count).size(size).help("Per region.").into_any_element(),
                self.region.render(a, id("region"), "Region").size(control).into_any_element(),
                self.backup.render(a, id("backup"), "Backup").size(control).into_any_element(),
                PhoneInput::new(a, id("phone"), "+1", "+12025550143").label("Phone").size(size).into_any_element(),
                DateField::new(a, id("due"), Some(day("2026-12-24"))).label("Due").help("Year, month, day.").size(size).into_any_element(),
                TimeField::new(a, id("at"), 9, 30).label("At").hour_cycle(HourCycle::H12).size(size).into_any_element(),
                DatePicker::new(a, id("start"), "Start", "Choose", "Start date").value(Some(day("2026-12-24"))).size(size).into_any_element(),
                FileInput::new(a, id("cert"), "Certificate").error("Choose a file.").size(size).into_any_element(),
                OneTimeCodeInput::new(a, id("code"), 6).value("482913").label("Code").help("From your app.").size(size).into_any_element(),
                DateRangeField::new(a, id("stay"), stay).labels("Stay", "From", "To").size(size).into_any_element(),
            ];
            div().flex().flex_col().flex_none().w(px(300.)).children(fields.into_iter().enumerate().map(|(name, field)| {
                let name = SharedString::from(format!("cell-{i}-{name}"));
                div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w_full().child(field)
            }))
        }))
    }
}

// The heights the web draws in a 300px column, measured in a browser, at xs, sm, md, lg and xl,
// in the order of `fields` above.
#[test]
fn every_form_field_is_as_tall_as_on_the_web_at_every_size_and_density() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    for (density, heights) in [
            (Density::Tiny, [
                [58., 39., 39., 39., 58., 39., 39., 58., 62., 107.],
                [62., 42., 42., 42., 62., 42., 42., 62., 74., 118.],
                [64., 44., 44., 44., 64., 44., 44., 64., 76., 122.],
                [72., 50., 50., 50., 72., 50., 50., 72., 80., 134.],
                [76., 54., 54., 54., 76., 54., 54., 76., 100., 150.],
            ]),
            (Density::Compact, [
                [64., 42., 42., 42., 64., 42., 42., 64., 68., 120.],
                [74., 49., 49., 49., 74., 49., 49., 74., 90., 143.],
                [78., 53., 53., 53., 78., 53., 53., 78., 94., 151.],
                [90., 63., 63., 63., 90., 63., 63., 90., 102., 171.],
                [94., 67., 67., 67., 94., 67., 67., 94., 122., 187.],
            ]),
            (Density::Comfortable, [
                [64., 42., 42., 42., 64., 42., 42., 64., 72., 126.],
                [74., 49., 49., 49., 74., 49., 49., 74., 98., 151.],
                [82., 57., 57., 57., 82., 57., 57., 82., 106., 167.],
                [98., 69., 69., 69., 98., 69., 69., 98., 114., 191.],
                [102., 73., 73., 73., 102., 73., 73., 102., 134., 207.],
            ]),
            (Density::Spacious, [
                [76., 50., 50., 50., 76., 50., 50., 76., 84., 154.],
                [90., 61., 61., 61., 90., 61., 61., 90., 122., 191.],
                [98., 69., 69., 69., 98., 69., 69., 98., 130., 207.],
                [114., 81., 81., 81., 114., 81., 137., 114., 194., 231.],
                [122., 89., 89., 89., 122., 89., 153., 122., 242., 263.],
            ]),
    ] {
        let handle = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(1600.), px(1800.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            };
            open_window(options, cx, |window, cx| {
                let count = NumberFieldState::new(window, cx, NumberFieldOptions { value: Some(3.), ..Default::default() }).unwrap();
                let choices = || [SelectOption::new("eu", "Frankfurt"), SelectOption::new("us", "Ashburn")];
                let region = Combobox::new(&a, choices(), window, cx);
                let backup = Select::new(&a, choices(), window, cx);
                cx.new(|_| Sheet { a, count, region, backup })
            })
            .unwrap()
            .0
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for (i, column) in heights.iter().enumerate() {
                let drawn: Vec<f32> = (0..column.len())
                    .map(|name| window.find_by_label(&format!("cell-{i}-{name}")).bounds().size.height.as_f32())
                    .collect();
                assert!(
                    drawn.iter().zip(column).all(|(drawn, web): (&f32, &f32)| (drawn - web).abs() <= 1.),
                    "{density:?} {:?}: {drawn:?}, on the web {column:?}",
                    SIZES[i],
                );
            }
        })
        .unwrap();
    }
}
