//! ActivityTimeline: the web's `activityTimelineModel` and its tracks.
use super::chart_paint::paint_rect;
use super::explorer::Request;
use super::visualization::refusal;
use crate::base::{
    Button, ButtonVariant, CollectionState, FieldSize,
    motion::{self, ArrivalFrame},
    spec_sizes::field_step,
};
use crate::{Appearance, SeriesRole, TextRole, specs::activity_timeline as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, canvas, div, point, px,
};
use std::collections::HashSet;
use std::rc::Rc;

/// One interval within a row. Times share the timeline's unit.
#[derive(Clone, Debug)]
pub struct ActivityTimelineEvent {
    id: SharedString,
    label: SharedString,
    start: f64,
    end: f64,
    lane: u8,
    role: SeriesRole,
}

impl ActivityTimelineEvent {
    /// An event named `label` from `start` to `end`; when they are equal it is an instant.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, start: f64, end: f64) -> Self {
        Self { id: id.into(), label: label.into(), start, end, lane: 0, role: SeriesRole::One }
    }

    /// The line the event is on, 0 to 7, so events at the same time stay apart.
    pub fn lane(mut self, lane: u8) -> Self {
        self.lane = lane;
        self
    }

    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }
}

/// An activity: its name, its measurements and its events.
#[derive(Clone, Debug)]
pub struct ActivityTimelineRow {
    id: SharedString,
    label: SharedString,
    context: Option<SharedString>,
    summary: Option<SharedString>,
    value: Option<SharedString>,
    detail: Option<SharedString>,
    events: Vec<ActivityTimelineEvent>,
}

impl ActivityTimelineRow {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        events: impl IntoIterator<Item = ActivityTimelineEvent>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            context: None,
            summary: None,
            value: None,
            detail: None,
            events: events.into_iter().collect(),
        }
    }

    /// Who or what ran it, beside the name.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Measurements under the name.
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// The main measurement, at the end of the name's line.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// A time or a status under the value.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// The time every track spans: `domain`, or all the events.
fn span(rows: &[ActivityTimelineRow], domain: Option<(f64, f64)>) -> Result<(f64, f64), &'static str> {
    let mut ids = HashSet::new();
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for row in rows {
        if row.id.is_empty() || !ids.insert(&row.id) {
            return Err("Each activity needs its own id.");
        }
        let mut ids = HashSet::new();
        for event in &row.events {
            if event.id.is_empty() || !ids.insert(&event.id) {
                return Err("Each event of an activity needs its own id.");
            }
            if !event.start.is_finite() || !event.end.is_finite() || event.end < event.start {
                return Err("An event ends at its start or after it.");
            }
            if event.lane > 7 {
                return Err("An event's lane goes from 0 to 7.");
            }
            (low, high) = (low.min(event.start), high.max(event.end));
        }
    }
    let (low, high) = match domain {
        Some((low, high)) if !low.is_finite() || !high.is_finite() || low >= high => {
            return Err("A timeline's time goes from an earlier point to a later one.");
        }
        Some(domain) => domain,
        None if low.is_finite() => (low, high),
        None => (0., 1.),
    };
    Ok((low, if high == low { low + 1. } else { high }))
}

/// Compact tracks of what ran when: one row per activity, its events on their lanes.
#[derive(IntoElement)]
pub struct ActivityTimeline {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    rows: Vec<ActivityTimelineRow>,
    domain: Option<(f64, f64)>,
    format_time: Rc<dyn Fn(f64) -> SharedString>,
    end_label: SharedString,
    request: Request,
}

impl ActivityTimeline {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        rows: impl IntoIterator<Item = ActivityTimelineRow>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            rows: rows.into_iter().collect(),
            domain: None,
            format_time: Rc::new(|value| value.to_string().into()),
            end_label: "Scroll to end".into(),
            request: Request::new("Could not load activity."),
        }
    }

    /// The names, the measurements, the lanes with their bars and the control together, relative to
    /// Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.request.size = size;
        self
    }

    /// The time the tracks span, instead of the first event's start to the last one's end.
    pub fn domain(mut self, start: f64, end: f64) -> Self {
        self.domain = Some((start, end));
        self
    }

    /// Writes an event's times for assistive technology.
    pub fn format_time(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format_time = Rc::new(format);
        self
    }

    /// The words of the control that shows the latest events.
    pub fn end_label(mut self, label: impl Into<SharedString>) -> Self {
        self.end_label = label.into();
        self
    }

    /// The request behind the rows. The control under the tracks stays while they load.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// The failure's words when the state names none.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    /// Placeholder rows while the first load runs, one to twenty. Defaults to 5.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows.clamp(1, 20);
        self
    }

    /// Called when the person retries after a failed load.
    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }
}

/// One activity's words, its track, and its events by name for assistive technology.
#[allow(clippy::too_many_arguments)]
fn track(
    a: &Appearance,
    id: &ElementId,
    parts: &spec::Slots,
    row: ActivityTimelineRow,
    (low, high): (f64, f64),
    format: &dyn Fn(f64) -> SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let s = a.spatial();
    let gap = parts.lane.resolve_thickness(a).unwrap_or_default();
    let bar = parts.bar.resolve_thickness(a).unwrap_or_default().as_f32();
    let muted = a.palette().muted.gpui();
    let line = || div().flex().flex_wrap().items_baseline().justify_between().gap_x(s.layout_gap_md()).gap_y(s.gap_sm());
    let meta = |text: SharedString| parts.meta.apply_text(div(), a).child(text);
    let events: Vec<_> = row.events.iter().filter(|event| event.end >= low && event.start <= high).collect();
    let lanes = events.iter().map(|event| event.lane as usize + 1).max().unwrap_or(1);
    let bars: Vec<_> = events
        .iter()
        .map(|event| {
            let share = |time: f64| ((time.clamp(low, high) - low) / (high - low)) as f32;
            // A bar goes to its new times, and never past one that was true. In another lane it
            // is another bar.
            let bar = (id.clone(), format!("{}\n{}\n{}", row.id, event.id, event.lane));
            let drawn = motion::follow(bar, vec![share(event.start), share(event.end)], a, window, cx);
            (drawn[0], drawn[1], event.end == event.start, event.lane, a.series_color(event.role).gpui())
        })
        .collect();
    let lane = gap.as_f32();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let width = bounds.size.width.as_f32();
        for (start, end, instant, on, color) in &bars {
            let (left, top) = (start * width, *on as f32 * lane);
            let right = if *instant { (end * width).max(left + 1.) } else { end * width }.min(width);
            paint_rect(window, bounds.origin, left, top, right, top + bar, *color);
        }
    };
    div()
        .min_w_0()
        .child(
            line()
                .child(
                    parts
                        .title
                        .apply(div(), a)
                        .child(row.label)
                        .children(row.context.map(|context| {
                            div().font_weight(FontWeight::NORMAL).text_color(muted).child(format!(" · {context}"))
                        })),
                )
                .children(row.value.map(|value| parts.value.apply_text(div(), a).child(value))),
        )
        .when(row.summary.is_some() || row.detail.is_some(), |body| {
            body.child(line().child(meta(row.summary.unwrap_or_default())).children(row.detail.map(meta)))
        })
        .child(
            div()
                .mt(s.gap_sm())
                .h(gap * lanes as f32)
                .w_full()
                .relative()
                .overflow_hidden()
                .child(canvas(|_, _, _| (), paint).size_full())
                .children(events.iter().map(|event| {
                    let time = format!("{}: {} – {}", event.label, format(event.start), format(event.end));
                    div()
                        .id(event.id.clone())
                        .role(Role::ListItem)
                        .aria_label(time)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_0()
                })),
        )
}

impl RenderOnce for ActivityTimeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let size = self.request.size;
        let parts = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let id = self.id;
        let time = match span(&self.rows, self.domain) {
            Ok(time) => time,
            Err(reason) => return refusal(a, id, self.label, reason),
        };
        let count = self.rows.len();
        let scroll = window.use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        let placeholder = self.request.placeholder(a, &id, "No activity", count);
        // An activity that joins the tracks while they are watched comes in as a new row does.
        let shown = self.rows.iter().filter(|_| placeholder.is_none()).map(|row| row.id.clone());
        let arriving = motion::row_arrivals(id.clone(), shown, a, window, cx);
        let body: AnyElement = match placeholder {
            Some(placeholder) => placeholder.into_any_element(),
            None => div()
                .id((id.clone(), "tracks"))
                .test_support()
                .role(Role::List)
                .aria_label(format!("{} timeline", self.label))
                .w_full()
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .child(
                    parts
                        .rows
                        .apply(div(), a)
                        .flex_col()
                        .w_full()
                        .min_w(s.control_height_md() * 20.)
                        .children(self.rows.into_iter().map(|row| {
                            let (key, name) = (row.id.clone(), row.label.clone());
                            let arrival: Option<ArrivalFrame> = arriving.get(&key).copied();
                            track(a, &id, &parts, row, time, &*self.format_time, window, cx)
                                .when_some(arrival, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity))
                                .id(key)
                                .test_support()
                                .role(Role::ListItem)
                                .aria_label(name)
                        })),
                )
                .into_any_element(),
        };
        let end = Button::new(a, (id.clone(), "end"), self.end_label)
            .variant(ButtonVariant::Ghost)
            .size(size.header())
            .on_click(move |_, window, _| {
                scroll.set_offset(point(-scroll.max_offset().x, px(0.)));
                window.refresh();
            });
        a.text(TextRole::Body)
            .text_color(a.palette().ink.gpui())
            .id(id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .w_full()
            .min_w_0()
            .children(self.request.stale(a, &id, count).map(|stale| stale.mb(s.gap_sm())))
            .child(body)
            .child(
                div()
                    .mt(s.gap_sm())
                    .map(|line| parts.action.apply(line, a))
                    .when(self.request.refreshing(count), |line| line.child(self.request.loading(a, &id)))
                    .child(end),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_span_their_events_or_the_domain_and_refuse_what_the_web_refuses() {
        let row = |events: Vec<ActivityTimelineEvent>| vec![ActivityTimelineRow::new("a", "Import", events)];
        let event = |start: f64, end: f64| ActivityTimelineEvent::new("e", "Read", start, end);
        assert_eq!(span(&row(vec![event(10., 40.)]), None), Ok((10., 40.)));
        assert_eq!(span(&row(vec![event(10., 40.)]), Some((0., 100.))), Ok((0., 100.)));
        assert_eq!(span(&row(vec![event(10., 10.)]), None), Ok((10., 11.)));
        assert_eq!(span(&row(vec![]), None), Ok((0., 1.)));
        assert!(span(&row(vec![event(40., 10.)]), None).is_err());
        assert!(span(&row(vec![event(0., 1.).lane(8)]), None).is_err());
        assert!(span(&row(vec![event(0., 1.), event(1., 2.)]), None).is_err());
        assert!(span(&row(vec![]), Some((5., 5.))).is_err());
    }
}
