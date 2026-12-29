use crate::base::{Date, DatePicker, DateRange, DateRangeField, FileInput, OneTimeCodeInput, Rating, TimeRangeField};
use crate::{Appearance, Scheme};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, ClipboardItem, Context, ElementId, Entity, HeadlessAppContext,
    IntoElement, ParentElement as _, Render, Styled as _, Window, WindowBounds, WindowOptions, div,
    open_window, platform, point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

type Span = (Option<(u8, u8)>, Option<(u8, u8)>);

/// A form that keeps passing its first values, as an app that only listens would.
struct Form {
    appearance: Appearance,
    codes: Vec<String>,
    complete: Vec<String>,
    ratings: Vec<u8>,
    ranges: Vec<DateRange>,
    spans: Vec<Span>,
    days: Vec<Option<Date>>,
    picks: usize,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let form = || cx.entity().downgrade();
        let (codes, complete, ratings, ranges, spans, days, picks) = (form(), form(), form(), form(), form(), form(), form());
        a.canvas().size_full().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    OneTimeCodeInput::new(a, "code", 4)
                        .label("Code")
                        .on_change(move |code, _, cx| {
                            codes.update(cx, |form, _| form.codes.push(code.into())).ok();
                        })
                        .on_complete(move |code, _, cx| {
                            complete.update(cx, |form, _| form.complete.push(code.into())).ok();
                        }),
                )
                .child(Rating::new(a, "score", "Score", 2).on_change(move |value, _, cx| {
                    ratings.update(cx, |form, _| form.ratings.push(value)).ok();
                }))
                .child(
                    DateRangeField::new(a, "stay", DateRange::between(day("2026-12-04"), day("2026-12-09")))
                        .labels("Stay", "From", "To")
                        .on_change(move |range, _, cx| {
                            ranges.update(cx, |form, _| form.ranges.push(*range)).ok();
                        }),
                )
                .child(
                    TimeRangeField::new(a, "shift", (9, 30), (17, 0)).labels("Shift", "Start", "Finish").on_change(
                        move |start, end, _, cx| {
                            spans.update(cx, |form, _| form.spans.push((start, end))).ok();
                        },
                    ),
                )
                .child(
                    DatePicker::new(a, "due", "Due", "Choose due", "Due date")
                        .placeholder(day("2026-12-01"))
                        .on_change(move |value, _, cx| {
                            days.update(cx, |form, _| form.days.push(*value)).ok();
                        }),
                )
                .child(FileInput::new(a, "proof", "Proof").on_pick(move |_, _, cx| {
                    picks.update(cx, |form, _| form.picks += 1).ok();
                })),
        )
    }
}

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

fn part(field: impl Into<ElementId>, part: &'static str) -> ElementId {
    ElementId::from((field.into(), part))
}

/// One user step per window update, so the controls hear each edit before the next.
fn step(app: &mut HeadlessAppContext, handle: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        act(window, cx);
    })
    .unwrap();
    app.run_until_parked();
}

fn keys(app: &mut HeadlessAppContext, handle: AnyWindowHandle, text: &str) {
    for character in text.chars() {
        step(app, handle, |window, cx| window.input(&character.to_string(), cx));
    }
}

fn open() -> (HeadlessAppContext, AnyWindowHandle, Entity<Form>) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(720.), px(900.)),
                })),
                focus: true,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| {
                cx.new(|_| Form {
                    appearance,
                    codes: Vec::new(),
                    complete: Vec::new(),
                    ratings: Vec::new(),
                    ranges: Vec::new(),
                    spans: Vec::new(),
                    days: Vec::new(),
                    picks: 0,
                })
            },
        )
        .unwrap()
    });
    (app, handle.into(), view)
}

// kits/base/react/src/OneTimeCodeInput.tsx: one character per cell, the focus moving on,
// a pasted code spreading from its cell, and backspace in an empty cell going back.
#[test]
fn a_code_moves_on_as_it_is_typed_spreads_when_pasted_and_goes_back_on_backspace() {
    let (mut app, handle, view) = open();
    let focused = |app: &mut HeadlessAppContext, cell: &'static str| {
        step(app, handle, move |window, _| assert_eq!(window.find(part("code", cell)).focused(), Some(true), "cell {cell}"));
    };
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find_by_label("Digit 1 of 4").is_some());
        window.click(part("code", "0"), cx);
    });
    keys(&mut app, handle, "1-2");
    focused(&mut app, "2");
    assert_eq!(view.read_with(&app, |form, _| form.codes.clone()), ["1", "12"]);
    step(&mut app, handle, |window, cx| window.press("backspace", cx));
    focused(&mut app, "1");
    assert_eq!(view.read_with(&app, |form, _| form.codes.clone()), ["1", "12", "1"]);
    step(&mut app, handle, |window, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string("7-8 9 0".into()));
        window.press("ctrl-v", cx);
    });
    focused(&mut app, "3");
    assert_eq!(view.read_with(&app, |form, _| form.complete.clone()), ["1789"]);
    step(&mut app, handle, |window, cx| window.press("home", cx));
    focused(&mut app, "0");
    // A digit typed over another replaces it.
    keys(&mut app, handle, "5");
    assert_eq!(view.read_with(&app, |form, _| form.complete.clone()), ["1789", "5789"]);
}

// kits/base/react/src/Rating.tsx: one radio per star; a click and the arrows choose.
#[test]
fn a_rating_is_a_radio_per_star_chosen_by_click_and_arrows() {
    let (mut app, handle, view) = open();
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find_by_label("4 of 5").is_some());
        window.click(part("score", "4"), cx);
    });
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find_by_label("4 of 5").is_some());
        window.press("right", cx);
    });
    step(&mut app, handle, |window, cx| window.press("home", cx));
    // The same star again changes nothing.
    step(&mut app, handle, |window, cx| window.click(part("score", "1"), cx));
    assert_eq!(view.read_with(&app, |form, _| form.ratings.clone()), [4, 5, 1]);
}

// DateRangeField.tsx and TimeRangeField.tsx: every edit reports both ends, an incomplete
// end keeps its typing, and an end before the start is an error of the pair.
#[test]
fn a_range_reports_both_ends_and_names_an_end_before_its_start() {
    let (mut app, handle, view) = open();
    let end = part("stay", "end");
    step(&mut app, handle, |window, cx| {
        assert!(window.try_find(part("stay", "error")).is_none());
        window.click(part(end.clone(), "day"), cx);
    });
    for key in ["end", "backspace", "backspace"] {
        step(&mut app, handle, |window, cx| window.press(key, cx));
    }
    step(&mut app, handle, |window, _| assert_eq!(window.find(part(end.clone(), "day")).value().unwrap_or_default(), ""));
    keys(&mut app, handle, "01");
    let start = Some(day("2026-12-04"));
    assert_eq!(
        view.read_with(&app, |form, _| form.ranges.clone()),
        [DateRange { start, end: None }, DateRange { start, end: Some(day("2026-12-01")) }]
    );
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(part("stay", "error")).label(), Some("End date cannot be before start date."));
        window.click(part(part("shift", "start"), "hour"), cx);
    });
    step(&mut app, handle, |window, cx| window.press("up", cx));
    assert_eq!(view.read_with(&app, |form, _| form.spans.clone()), [(Some((10, 30)), Some((17, 0)))]);
}

// DatePicker.tsx: the date is typed or picked, and a picked one shows in the segments.
#[test]
fn a_date_picker_takes_a_typed_date_and_shows_a_picked_one_in_its_field() {
    let (mut app, handle, view) = open();
    let field = part("due", "field");
    step(&mut app, handle, |window, cx| window.click(part(field.clone(), "year"), cx));
    keys(&mut app, handle, "20261215");
    assert_eq!(view.read_with(&app, |form, _| form.days.clone()), [Some(day("2026-12-15"))]);
    step(&mut app, handle, |window, cx| window.click(part(part("due", "picker"), "trigger"), cx));
    step(&mut app, handle, |window, cx| window.click(part(part("due", "calendar"), "2026-12-21"), cx));
    step(&mut app, handle, |window, cx| {
        assert_eq!(window.find(part(field.clone(), "day")).value(), Some("21"));
        assert!(window.try_find(part(part("due", "picker"), "panel")).is_none());
        window.click(part("proof", "pick"), cx);
    });
    assert_eq!(view.read_with(&app, |form, _| form.days.last().copied()), Some(Some(day("2026-12-21"))));
    assert_eq!(view.read_with(&app, |form, _| form.picks), 1);
}
