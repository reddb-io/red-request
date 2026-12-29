//! The list a Select and a SearchSelect open, at every size and Density, on the pixels the web's
//! rows take (`kits/base/test/framework-managed.test.ts`): each is as tall as its field.

use super::{status_size_tests::{CONTROLS, headless}, *};
use crate::{Appearance, ControlSize, Density, Scheme, TextRole};
use gpui_kit::{
    AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
    TestSupportExt as _, Window, WindowBounds, WindowOptions, div, open_window, point, px, size, test::TestWindowExt as _,
};

struct Sheet {
    a: Appearance,
    size: ControlSize,
    one: Select,
    many: SearchSelect,
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let group = a.with_control_size(self.size);
        div()
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(div().id("one").test_support().w(px(200.)).child(self.one.render(a, "region", "Region").size(self.size)))
            .child(
                div().id("many").test_support().w(px(200.)).child(self.many.in_field(
                    Field::new(&group, "replicas", "Replicas"),
                    "Any",
                    window,
                    cx,
                )),
            )
    }
}

// The control heights the web gives each step, 3xs to 2xl.
const HEIGHTS: [(Density, [f32; 8]); 4] = [
    (Density::Tiny, [14., 16., 20., 22., 24., 28., 32., 36.]),
    (Density::Compact, [16., 18., 20., 24., 28., 36., 40., 44.]),
    (Density::Comfortable, [16., 18., 20., 24., 32., 40., 44., 48.]),
    (Density::Spacious, [20., 22., 24., 32., 40., 48., 56., 64.]),
];

#[test]
fn a_list_opens_with_rows_as_tall_as_its_field_at_every_size_and_density() {
    let mut app = headless();
    for (density, heights) in HEIGHTS {
        for (step, height) in CONTROLS.into_iter().zip(heights) {
            for described in [false, true] {
                let (handle, a) = app.update(|cx| {
                    let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
                    let options = WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: point(px(0.), px(0.)),
                            size: size(px(900.), px(1200.)),
                        })),
                        focus: true,
                        show: false,
                        ..Default::default()
                    };
                    let look = a.clone();
                    let handle = open_window(options, cx, |window, cx| {
                        let choices = |names: [&'static str; 2]| {
                            names.map(|name| {
                                let option = SelectOption::new(name, name);
                                if described { option.description("Europe") } else { option }
                            })
                        };
                        let one = Select::new(&a, choices(["Paris", "Lisbon"]), window, cx);
                        let many = SearchSelect::new(&a, choices(["Oslo", "Rome"]), window, cx);
                        cx.new(|_| Sheet { a, size: step, one, many })
                    })
                    .unwrap()
                    .0;
                    (handle, look)
                });
                let small = matches!(step, ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm);
                let list = a.with_control_size(step);
                let widths = app
                    .update_window(handle, |_, window, _| [px(0.), px(400.)].map(|field| selection::popup_width(&list, field, window)))
                    .unwrap();
                assert_eq!(widths, [px(if small { 256. } else { 320. }), px(400.)], "{density:?} {step:?}");
                // Text on its own line, and the row's two edges around it.
                let line = |role| Appearance::whole_line(a.text_size(role), 1.25).as_f32();
                let words = match step {
                    ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => line(TextRole::Caption),
                    ControlSize::Sm | ControlSize::Md => line(TextRole::Label),
                    _ => 0.,
                };
                let lines = if described { words + line(TextRole::Caption) + a.spatial().gap_sm().as_f32() * 2. } else { words + 4. };
                for (field, open, rows) in [("one", "select-trigger", ["Paris", "Lisbon"]), ("many", "open", ["Oslo", "Rome"])] {
                    // The large text's own line is not in this table, so its described rows are only held to the floor.
                    let exact = !described || words > 0.;
                    app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
                    app.update_window(handle, |_, window, cx| window.within(field).click(open, cx)).unwrap();
                    app.run_until_parked();
                    app.update_window(handle, |_, window, cx| {
                        window.render_frame(cx);
                        let [first, second] = rows.map(|row| window.find(row).bounds());
                        let pitch = (second.origin.y - first.origin.y).as_f32();
                        let web = height.max(lines);
                        assert!(
                            if exact { (pitch - web).abs() <= 1. } else { pitch >= height - 1. },
                            "{density:?} {step:?} {field}, described {described}: {pitch}, on the web {web}",
                        );
                        window.press("escape", cx);
                    })
                    .unwrap();
                    app.run_until_parked();
                }
            }
        }
    }
}
