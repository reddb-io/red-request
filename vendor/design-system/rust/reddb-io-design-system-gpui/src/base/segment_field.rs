//! The web's segmented date and time entry (`SegmentField.tsx`, `core/date-segments.ts`):
//! one field per segment, the year four digits wide and the rest two, digits only.
//! Focus moves on once a segment is full and with the left and right arrows; hours and
//! minutes step with up and down; a 12-hour clock adds an AM/PM toggle. A value is
//! reported once every segment makes a possible one, and as empty while none does.

use super::{Button, ButtonVariant, Field, Input, InputVariant};
use crate::Appearance;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Styled as _, Subscription, Window,
    component::input::{InputEvent, InputState, MoveDown, MoveLeft, MoveRight, MoveUp},
    div, relative,
};
use std::rc::Rc;

/// One segment of a date or a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Segment {
    Year,
    Month,
    Day,
    Hour,
    Minute,
}

impl Segment {
    fn len(self) -> usize {
        if self == Segment::Year { 4 } else { 2 }
    }

    /// The web's segment name, as each field's accessible name ends: "Date, year".
    fn name(self) -> &'static str {
        match self {
            Segment::Year => "year",
            Segment::Month => "month",
            Segment::Day => "day",
            Segment::Hour => "hour",
            Segment::Minute => "minute",
        }
    }

    fn limits(self) -> (u32, u32) {
        match self {
            Segment::Year => (1, 9999),
            Segment::Month => (1, 12),
            Segment::Day => (1, 31),
            Segment::Hour => (0, 23),
            Segment::Minute => (0, 59),
        }
    }
}

/// The web's `segmentDigits`: a segment's digits, at most its length, and nothing once a
/// full segment is out of its range.
pub(crate) fn segment_digits(text: &str, segment: Segment) -> String {
    let digits: String = text.chars().filter(char::is_ascii_digit).take(segment.len()).collect();
    let (min, max) = segment.limits();
    match digits.parse::<u32>() {
        Ok(number) if digits.len() == segment.len() && !(min..=max).contains(&number) => String::new(),
        _ => digits,
    }
}

/// The web's `clockHour`: a stored 00–23 hour as a 12-hour clock shows it.
pub(crate) fn clock_hour(hour: &str, twelve: bool) -> String {
    match hour.parse::<u32>() {
        Ok(number) if twelve && hour.len() == 2 => format!("{:02}", if number % 12 == 0 { 12 } else { number % 12 }),
        _ => hour.to_string(),
    }
}

/// The web's `readClockHour`: a typed hour as the stored 00–23 hour.
pub(crate) fn read_clock_hour(text: &str, twelve: bool, pm: bool) -> String {
    let digits = segment_digits(text, Segment::Hour);
    if !twelve || digits.len() != 2 {
        return digits;
    }
    match digits.parse::<u32>() {
        Ok(hour @ 1..=12) => format!("{:02}", hour % 12 + if pm { 12 } else { 0 }),
        _ => String::new(),
    }
}

/// The web's `stepClock`: an hour or a minute stepped by `delta`, wrapping.
pub(crate) fn step_clock(value: &str, segment: Segment, delta: i32) -> String {
    let limit = if segment == Segment::Hour { 24 } else { 60 };
    let number: i32 = value.parse().unwrap_or(0);
    format!("{:02}", (number + delta).rem_euclid(limit))
}

/// What a SegmentField edits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SegmentKind {
    Date,
    Time { twelve: bool },
}

impl SegmentKind {
    fn segments(self) -> &'static [Segment] {
        match self {
            SegmentKind::Date => &[Segment::Year, Segment::Month, Segment::Day],
            SegmentKind::Time { .. } => &[Segment::Hour, Segment::Minute],
        }
    }

    fn separator(self) -> &'static str {
        if self == SegmentKind::Date { "-" } else { ":" }
    }

    /// The web's `possibleDate` and `possibleTime`: the canonical value the segments
    /// make, or `None` while they make no possible one.
    pub(crate) fn possible(self, draft: &[String]) -> Option<String> {
        let segments = self.segments();
        let full = draft.len() == segments.len()
            && draft.iter().zip(segments).all(|(text, segment)| text.len() == segment.len());
        if !full {
            return None;
        }
        let number = |index: usize| draft[index].parse::<i32>().ok();
        match self {
            SegmentKind::Date => {
                let (year, month, day) = (number(0)?, number(1)?, number(2)?);
                (year != 0 && super::Date::new(year as i16, month as i8, day as i8).is_ok())
                    .then(|| format!("{year:04}-{month:02}-{day:02}"))
            }
            SegmentKind::Time { .. } => {
                let (hour, minute) = (number(0)?, number(1)?);
                ((0..=23).contains(&hour) && (0..=59).contains(&minute)).then(|| format!("{hour:02}:{minute:02}"))
            }
        }
    }

    fn draft(self, value: &str) -> Vec<String> {
        let parts: Vec<String> = value.split(self.separator()).map(str::to_string).collect();
        let draft = if parts.len() == self.segments().len() { parts } else { Vec::new() };
        if self.possible(&draft).is_some() { draft } else { vec![String::new(); self.segments().len()] }
    }
}

type Report = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The segments' editors and what they hold, kept across frames.
struct SegmentState {
    kind: SegmentKind,
    inputs: Vec<Entity<InputState>>,
    draft: Vec<String>,
    /// The value last reported, or set from the caller.
    published: String,
    /// The value the caller last passed, so a caller that keeps passing it does not undo edits.
    seen: Option<String>,
    last_pm: bool,
    report: Option<Report>,
    _subscriptions: Vec<Subscription>,
}

impl SegmentState {
    fn new(kind: SegmentKind, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let inputs: Vec<_> = kind.segments().iter().map(|_| cx.new(|cx| InputState::new(window, cx))).collect();
        let subscriptions = inputs
            .iter()
            .enumerate()
            .map(|(index, input)| {
                cx.subscribe_in(input, window, move |state, _, event, window, cx| {
                    if matches!(event, InputEvent::Change) {
                        state.typed(index, window, cx);
                    }
                })
            })
            .collect();
        Self {
            kind,
            inputs,
            draft: vec![String::new(); kind.segments().len()],
            published: String::new(),
            seen: None,
            last_pm: false,
            report: None,
            _subscriptions: subscriptions,
        }
    }

    fn twelve(&self) -> bool {
        matches!(self.kind, SegmentKind::Time { twelve: true })
    }

    /// The web's `pm`: from a full hour, else the last one the clock read.
    fn pm(&self) -> bool {
        match self.draft.first().filter(|hour| hour.len() == 2).and_then(|hour| hour.parse::<u32>().ok()) {
            Some(hour) => hour >= 12,
            None => self.last_pm,
        }
    }

    fn shown(&self, index: usize, text: &str) -> String {
        if self.kind.segments()[index] == Segment::Hour { clock_hour(text, self.twelve()) } else { text.to_string() }
    }

    fn show(&self, index: usize, text: &str, window: &mut Window, cx: &mut App) {
        let shown = self.shown(index, text);
        self.inputs[index].update(cx, |input, cx| {
            if input.value() != shown.as_str() {
                input.set_value(shown, window, cx);
            }
        });
    }

    /// A segment's text changed: keep its digits, report the value, move on when full.
    fn typed(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let segment = self.kind.segments()[index];
        let text = self.inputs[index].read(cx).value().to_string();
        let pm = self.pm();
        let clean = if segment == Segment::Hour {
            self.last_pm = pm;
            read_clock_hour(&text, self.twelve(), pm)
        } else {
            segment_digits(&text, segment)
        };
        self.show(index, &clean, window, cx);
        let full = clean.len() == segment.len();
        self.edit(index, clean, window, cx);
        if full {
            self.focus(index + 1, window, cx);
        }
    }

    fn edit(&mut self, index: usize, text: String, window: &mut Window, cx: &mut App) {
        self.draft[index] = text;
        let value = self.kind.possible(&self.draft).unwrap_or_default();
        if value != self.published {
            self.published = value.clone();
            if let Some(report) = self.report.clone() {
                report(&value, window, cx);
            }
        }
    }

    fn focus(&self, index: usize, window: &mut Window, cx: &mut App) {
        if let Some(input) = self.inputs.get(index) {
            input.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    /// Up and down on an hour or a minute.
    fn step(&mut self, index: usize, delta: i32, window: &mut Window, cx: &mut App) {
        let next = step_clock(&self.draft[index], self.kind.segments()[index], delta);
        self.show(index, &next, window, cx);
        self.edit(index, next, window, cx);
    }

    /// The 12-hour clock's AM/PM toggle: a full hour moves by twelve.
    fn toggle_period(&mut self, window: &mut Window, cx: &mut App) {
        self.last_pm = !self.pm();
        if self.draft[0].len() == 2 {
            self.step(0, 12, window, cx);
        }
    }

    /// The caller's value, when it changes to one the segments do not already make.
    fn sync(&mut self, value: String, window: &mut Window, cx: &mut App) {
        if self.seen.as_deref() == Some(value.as_str()) {
            return;
        }
        self.seen = Some(value.clone());
        if value == self.published {
            return;
        }
        self.draft = self.kind.draft(&value);
        self.published = self.kind.possible(&self.draft).unwrap_or_default();
        for index in 0..self.inputs.len() {
            let text = self.draft[index].clone();
            self.show(index, &text, window, cx);
        }
    }
}

/// A segmented date or time field, as the web's `SegmentField`.
pub(crate) struct SegmentField {
    pub appearance: Appearance,
    pub id: ElementId,
    pub label: Option<SharedString>,
    pub kind: SegmentKind,
    pub value: String,
    pub disabled: bool,
    pub help: Option<SharedString>,
    pub error: Option<SharedString>,
    pub required: Option<SharedString>,
    pub report: Option<Report>,
}

impl SegmentField {
    pub fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let a = &self.appearance;
        let s = a.spatial();
        let kind = self.kind;
        let state = window.use_keyed_state((self.id.clone(), "segments"), cx, |window, cx| {
            SegmentState::new(kind, window, cx)
        });
        state.update(cx, |state, cx| {
            state.report = self.report.clone();
            state.sync(self.value.clone(), window, cx);
        });
        let (inputs, pm) = {
            let state = state.read(cx);
            (state.inputs.clone(), state.pm())
        };
        let segments = kind.segments();
        // Under `sm` the text no longer shrinks with the height, so the widths stay the `sm`
        // ones, with room for four digits.
        let (cell, height) = (s.control_height_sm(), a.control_height(None));
        let (cell, year) = if height > cell { (height, height * 1.5) } else { (cell, cell * 1.75) };
        let mut row = div().flex().flex_row().items_center().gap(s.gap_sm());
        for (index, (segment, input)) in segments.iter().copied().zip(&inputs).enumerate() {
            if index > 0 {
                // Its own line never raises the row over the segments.
                row = row.child(div().line_height(relative(1.)).text_color(a.palette().ink.gpui()).child(kind.separator()));
            }
            let name = match &self.label {
                Some(label) => format!("{label}, {}", segment.name()),
                None => segment.name().to_string(),
            };
            let count = segments.len();
            let clock = matches!(segment, Segment::Hour | Segment::Minute);
            // The Input binds the arrows to its own caret actions, which run before
            // any key listener, so the segment takes those actions on their way down.
            let (up, down, left, right) = (state.clone(), state.clone(), state.clone(), state.clone());
            row = row.child(
                div()
                    .capture_action(move |_: &MoveUp, window, cx| {
                        if clock {
                            up.update(cx, |state, cx| state.step(index, 1, window, cx));
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &MoveDown, window, cx| {
                        if clock {
                            down.update(cx, |state, cx| state.step(index, -1, window, cx));
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &MoveLeft, window, cx| {
                        if let Some(target) = index.checked_sub(1) {
                            left.update(cx, |state, cx| state.focus(target, window, cx));
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &MoveRight, window, cx| {
                        if index + 1 < count {
                            right.update(cx, |state, cx| state.focus(index + 1, window, cx));
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        Input::new(a, (self.id.clone(), segment.name()), input, name)
                            // The web's segments are the bare outline recipe at every
                            // Density, not the quiet Filled default.
                            .variant(InputVariant::Outline)
                            .invalid(self.error.is_some())
                            .disabled(self.disabled)
                            .segment(if segment == Segment::Year { year } else { cell }),
                    ),
            );
        }
        if matches!(kind, SegmentKind::Time { twelve: true }) {
            let word = if pm { "PM" } else { "AM" };
            let toggle = state.clone();
            row = row.child(
                Button::new(a, (self.id.clone(), "period"), word)
                    .accessible_label(match &self.label {
                        Some(label) => format!("{label}, {word}"),
                        None => word.to_string(),
                    })
                    .variant(ButtonVariant::Ghost)
                    .disabled(self.disabled)
                    .on_click(move |_, window, cx| toggle.update(cx, |state, cx| state.toggle_period(window, cx))),
            );
        }
        match self.label {
            Some(label) => {
                let mut field = Field::new(a, self.id, label);
                if let Some(help) = self.help {
                    field = field.help(help);
                }
                if let Some(error) = self.error {
                    field = field.error(error);
                }
                if let Some(required) = self.required {
                    field = field.required(required);
                }
                field.control(inputs[0].focus_handle(cx), row)
            }
            None => row.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The web's `core/date-segments.ts`, held to the same readings in
    // kits/base/test/date-segments.test.ts.
    #[test]
    fn segment_digits_keep_digits_up_to_the_length_and_drop_a_full_segment_out_of_range() {
        assert_eq!(segment_digits("2a0b26", Segment::Year), "2026");
        assert_eq!(segment_digits("0", Segment::Month), "0");
        assert_eq!(segment_digits("13", Segment::Month), "");
        assert_eq!(segment_digits("00", Segment::Day), "");
        assert_eq!(segment_digits("23", Segment::Hour), "23");
        assert_eq!(segment_digits("60", Segment::Minute), "");
    }

    #[test]
    fn a_twelve_hour_clock_shows_and_reads_hours_as_the_web_does() {
        assert_eq!(["00", "09", "12", "13", "23"].map(|hour| clock_hour(hour, true)), ["12", "09", "12", "01", "11"]);
        assert_eq!(clock_hour("13", false), "13");
        assert_eq!(read_clock_hour("12", true, false), "00");
        assert_eq!(read_clock_hour("12", true, true), "12");
        assert_eq!(read_clock_hour("01", true, true), "13");
        assert_eq!(read_clock_hour("13", true, false), "");
        assert_eq!(step_clock("23", Segment::Hour, 1), "00");
        assert_eq!(step_clock("00", Segment::Minute, -1), "59");
        assert_eq!(step_clock("09", Segment::Hour, 12), "21");
    }

    #[test]
    fn only_a_possible_date_or_time_is_a_value() {
        let draft = |parts: &[&str]| parts.iter().map(|part| part.to_string()).collect::<Vec<_>>();
        assert_eq!(SegmentKind::Date.possible(&draft(&["2024", "02", "29"])).as_deref(), Some("2024-02-29"));
        assert_eq!(SegmentKind::Date.possible(&draft(&["2023", "02", "29"])), None);
        assert_eq!(SegmentKind::Date.possible(&draft(&["0000", "01", "01"])), None);
        assert_eq!(SegmentKind::Date.possible(&draft(&["2024", "2", "01"])), None);
        // A value the caller clears has no segments at all.
        assert_eq!(SegmentKind::Date.draft(""), draft(&["", "", ""]));
        assert_eq!(SegmentKind::Time { twelve: false }.draft(""), draft(&["", ""]));
        let time = SegmentKind::Time { twelve: false };
        assert_eq!(time.possible(&draft(&["09", "30"])).as_deref(), Some("09:30"));
        assert_eq!(time.possible(&draft(&["9", "30"])), None);
    }
}
