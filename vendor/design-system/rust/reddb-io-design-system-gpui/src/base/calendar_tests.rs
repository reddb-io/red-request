//! Calendar, RangeCalendar and a picker's own calendar at every size, on the pixels the web's
//! classes give (`kits/base/test/calendar-sizes.test.ts`), what a press leaves chosen, and what
//! they answer.

use super::{
    Calendar, CalendarOptions, Date, DatePicker, DateRange, FieldSize, RangeCalendar,
    calendar::picker_calendar,
    status_size_tests::{CONTROLS, SIZES, headless, window},
};
use crate::{Appearance, Density, MotionLevel};
use gpui_kit::{
    AnyWindowHandle, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
    test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

fn part(id: impl Into<ElementId>, name: impl Into<SharedString>) -> ElementId {
    ElementId::from((id.into(), name.into()))
}

fn sized(i: usize) -> SharedString {
    format!("size-{i}").into()
}

/// A calendar at every size, none with a day chosen.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().size_full().flex().flex_wrap().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            div().flex_none().child(Calendar::new(a, sized(i), "Start").size(size).placeholder(day("2031-05-01")))
        }))
    }
}

#[test]
fn a_calendar_is_seven_days_wide_and_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    for (density, days) in [
        (Density::Tiny, [16., 20., 22., 24., 28.]),
        (Density::Compact, [18., 20., 24., 28., 36.]),
        (Density::Comfortable, [18., 20., 24., 32., 40.]),
        (Density::Spacious, [22., 24., 32., 40., 48.]),
    ] {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let insets = [s.inset_sm(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for (i, side) in days.into_iter().enumerate() {
                let at = |name: &str| window.find(part(sized(i), name.to_owned())).bounds();
                let what = format!("{density:?} {:?}", SIZES[i]);
                for square in ["2031-05-15", "previous", "next"] {
                    let size = at(square).size;
                    assert_eq!((size.width.as_f32(), size.height.as_f32()), (side, side), "{what} {square}");
                }
                // The weekdays' names and six weeks.
                assert_eq!(at("grid").size.height.as_f32(), side * 7., "{what}");
                assert_eq!(window.find(sized(i)).bounds().size.width, px(side * 7. + 2.) + insets[i] * 2., "{what}");
            }
        })
        .unwrap();
    }
}

struct Picking(Appearance);

impl Render for Picking {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            DatePicker::new(&self.0, "due", "Due", "Choose due", "Due date").placeholder(day("2031-05-01")).open(true),
        )
    }
}

#[test]
fn a_picker_opens_a_calendar_of_its_own_size() {
    use FieldSize::{Lg, Md, Sm, Xl, Xs};
    assert_eq!(CONTROLS.map(picker_calendar), [Xs, Xs, Sm, Md, Md, Lg, Xl, Xl]);
    let mut app = headless();
    for (size, side) in CONTROLS.into_iter().zip([18., 18., 20., 24., 24., 28., 36., 36.]) {
        let view = move |a: Appearance| Picking(a.with_control_size(size));
        let (handle, a) = window(&mut app, view, Density::Compact, MotionLevel::Calm);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let square = window.find(part(part("due", "calendar"), "2031-05-15")).bounds().size;
            assert_eq!((square.width.as_f32(), square.height.as_f32()), (side, side), "{size:?}");
            let panel = window.find(part(part("due", "picker"), "panel")).bounds().size.width;
            assert_eq!(panel, px(side * 7. + 2.) + a.spatial().inset_md() * 2., "{size:?}");
        })
        .unwrap();
    }
}

type Heard = Rc<RefCell<Vec<String>>>;

fn options(set: impl FnOnce(&mut CalendarOptions)) -> CalendarOptions {
    let mut options = CalendarOptions::default();
    set(&mut options);
    options
}

/// Four calendars that keep their own value and say what they hear.
struct Watched {
    a: Appearance,
    heard: Heard,
}

fn named(date: Option<Date>) -> String {
    date.map_or("none".into(), |date| date.to_string())
}

impl Watched {
    fn hear(&self, name: &'static str) -> Box<dyn Fn(String)> {
        let heard = self.heard.clone();
        Box::new(move |what| heard.borrow_mut().push(format!("{name} {what}")))
    }
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let month = day("2031-05-01");
        let own = options(|own| own.initial_focus = true)
            .unavailable_dates(|date| date == day("2031-05-10"))
            .disable_dates(|date| date == day("2031-05-11"));
        let reading = options(|reading| reading.readonly = true);
        let pair = options(|pair| {
            pair.number_of_months = 2;
            pair.paged_navigation = true;
            pair.fixed_weeks = false;
        });
        let (change, turned, read, turned_read) = (self.hear("own"), self.hear("month"), self.hear("read"), self.hear("read-month"));
        let (range, start, end) = (self.hear("range"), self.hear("start"), self.hear("end"));
        div()
            .size_full()
            .flex()
            .items_start()
            .child(
                Calendar::new(a, "own", "Own")
                    .options(own)
                    .placeholder(month)
                    .on_change(move |value, _, _| change(named(*value)))
                    .on_placeholder_change(move |month, _, _| turned(month.to_string())),
            )
            .child(
                Calendar::new(a, "read", "Read")
                    .options(reading)
                    .placeholder(month)
                    .on_change(move |value, _, _| read(named(*value)))
                    .on_placeholder_change(move |month, _, _| turned_read(month.to_string())),
            )
            .child(
                RangeCalendar::new(a, "range", "Range")
                    .options(CalendarOptions::default().disable_dates(|date| date == day("2031-05-20")))
                    .placeholder(month)
                    .min_days(3)
                    .max_days(5)
                    .exclude_disabled(true)
                    .on_change(move |value: &DateRange, _, _| range(format!("{}/{}", named(value.start), named(value.end))))
                    .on_start_value_change(move |value, _, _| start(named(*value)))
                    .on_end_value_change(move |value, _, _| end(named(*value))),
            )
            .child(Calendar::new(a, "pair", "Pair").options(pair).placeholder(month))
    }
}

/// Clicks the part `name` of the calendar `id`, and draws what came of it.
fn press(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: &'static str, name: &str) {
    let target = part(id, name.to_owned());
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(target, cx);
    })
    .unwrap();
    app.run_until_parked();
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
    })
    .unwrap();
}

fn title(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: &'static str) -> String {
    app.update_window(handle, |_, window, _| window.find(part(id, "month")).label().unwrap_or_default().to_owned()).unwrap()
}

fn focused(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: &'static str, name: &str) -> Option<bool> {
    let target = part(id, name.to_owned());
    app.update_window(handle, |_, window, _| window.find(target).focused()).unwrap()
}

#[test]
fn a_press_chooses_clears_or_starts_over_as_on_the_web() {
    let mut app = headless();
    let heard = Heard::default();
    let shared = heard.clone();
    let view = move |a| Watched { a, heard: shared };
    let (handle, _) = window(&mut app, view, Density::Compact, MotionLevel::Calm);
    let said = |heard: &Heard| std::mem::take(&mut *heard.borrow_mut());
    for _ in 0..2 {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
        })
        .unwrap();
        app.run_until_parked();
    }
    assert_eq!(focused(&mut app, handle, "own", "2031-05-01"), Some(true), "the first day takes the focus once");

    press(&mut app, handle, "own", "2031-05-10");
    press(&mut app, handle, "own", "2031-05-11");
    assert!(said(&heard).is_empty(), "neither an unavailable day nor a disabled one is chosen");
    press(&mut app, handle, "own", "2031-05-15");
    press(&mut app, handle, "own", "2031-05-15");
    assert_eq!(said(&heard), ["own 2031-05-15", "own none"]);
    // A day of the next month takes the calendar there, and keeps the keyboard.
    press(&mut app, handle, "own", "2031-06-03-outside");
    assert_eq!(said(&heard), ["month 2031-06-01", "own 2031-06-03"]);
    assert_eq!(title(&mut app, handle, "own"), "June 2031");
    assert_eq!(focused(&mut app, handle, "own", "2031-06-03"), Some(true));

    press(&mut app, handle, "read", "2031-05-15");
    press(&mut app, handle, "read", "next");
    assert_eq!(said(&heard), ["read-month 2031-06-01"], "reading only browses");

    for date in ["2031-05-05", "2031-05-06", "2031-05-04"] {
        press(&mut app, handle, "range", date);
    }
    let too_short = ["range 2031-05-06/none", "start 2031-05-06"];
    let mut expected = vec!["range 2031-05-05/none", "start 2031-05-05"];
    expected.extend(too_short);
    expected.extend(["range 2031-05-04/2031-05-06", "start 2031-05-04", "end 2031-05-06"]);
    assert_eq!(said(&heard), expected);
    press(&mut app, handle, "range", "2031-05-06");
    assert_eq!(said(&heard), ["range none/none", "start none", "end none"], "its end pressed again clears it");
    press(&mut app, handle, "range", "2031-05-19");
    press(&mut app, handle, "range", "2031-05-21");
    assert_eq!(
        said(&heard),
        ["range 2031-05-19/none", "start 2031-05-19", "range 2031-05-21/none", "start 2031-05-21"],
        "a disabled day between them starts over"
    );

    assert_eq!(title(&mut app, handle, "pair"), "May 2031 – June 2031");
    // May has five weeks, and the names over them.
    let tall = app.update_window(handle, |_, window, _| window.find(part("pair", "grid")).bounds().size.height).unwrap();
    assert_eq!(tall.as_f32(), 24. * 6.);
    press(&mut app, handle, "pair", "next");
    assert_eq!(title(&mut app, handle, "pair"), "July 2031 – August 2031");
}

/// How far the days are from the calendar's own edge, and the widest square of the accent colour.
fn drawn(app: &mut HeadlessAppContext, handle: AnyWindowHandle, a: &Appearance) -> (f32, f32) {
    let accent = a.palette().primary.gpui();
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        let scale = window.scale_factor();
        let edge = window.find("own").bounds().origin.x;
        let days = window.find(part("own", "grid")).bounds().origin.x;
        let widest = window
            .painted_quads()
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(accent))
            .map(|quad| quad.bounds.size.width.as_f32() / scale)
            .fold(0., f32::max);
        ((days - edge).as_f32(), widest)
    })
    .unwrap()
}

#[test]
fn a_month_turned_comes_in_from_its_side_and_a_chosen_day_pops() {
    let mut app = headless();
    for level in [MotionLevel::Playful, MotionLevel::Calm] {
        let heard = Heard::default();
        let (handle, a) = window(&mut app, move |a| Watched { a, heard }, Density::Compact, level);
        let moves = level == MotionLevel::Playful;
        let (rest, none) = drawn(&mut app, handle, &a);
        assert_eq!((drawn(&mut app, handle, &a).0, none), (rest, 0.), "nothing on the first render");
        let far = if moves { a.motion_spec().arrival_rise_px() * 2. } else { 0. };
        for (arrow, from) in [("next", far), ("previous", -far)] {
            press(&mut app, handle, "own", arrow);
            let (at, _) = drawn(&mut app, handle, &a);
            assert!((at - rest - from).abs() < 0.6, "{level:?} {arrow}: {at}, at rest {rest}");
            app.advance_clock(Duration::from_secs(2));
            assert_eq!(drawn(&mut app, handle, &a).0, rest, "{level:?} {arrow}");
        }
        press(&mut app, handle, "own", "2031-05-15");
        drawn(&mut app, handle, &a);
        // The top of the pop is a sixth into its run.
        if let Some((_, run)) = a.pop() {
            app.advance_clock(run.mul_f32(0.2));
        }
        let (at, widest) = drawn(&mut app, handle, &a);
        let popped = if moves { 24. * 1.12 } else { 24. };
        assert_eq!(at, rest, "choosing a day of this month moves nothing");
        assert!((widest - popped).abs() < 0.6, "{level:?}: {widest}, not {popped}");
        app.advance_clock(Duration::from_secs(2));
        assert_eq!(drawn(&mut app, handle, &a).1, 24., "{level:?}");
    }
}
