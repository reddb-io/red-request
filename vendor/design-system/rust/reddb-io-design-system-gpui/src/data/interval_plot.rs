//! Gantt and TraceWaterfall: the web's `internal/IntervalPlot` and `intervals.ts`: spans of
//! time in rows, indented under the ones that hold them, with their zoom, their parents'
//! disclosure and the details of the selected one.
use super::chart_paint::Anchor;
use super::chart_scale::chart_ticks;
use super::plot::format_number;
use super::scatter::domain;
use super::scene::{Face, Label, Mark, Scene, Shape, Stroke, Trail};
use super::visualization::{CODE_CHARACTER, Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique};
use crate::base::focus::keyboard_ring;
use crate::base::{Link, Slider, SliderState, Tone, feedback};
use crate::{Appearance, IconName, SeriesRole, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::collections::HashMap;
use std::rc::Rc;

/// A span of time with its own row. Its start and end are in one unit, the caller's.
#[derive(Clone, Debug)]
pub struct TimeInterval {
    id: SharedString,
    label: SharedString,
    start: f64,
    end: f64,
    parent: Option<SharedString>,
    dependencies: Vec<SharedString>,
    progress: Option<f64>,
    tone: Tone,
    role: SeriesRole,
    description: Option<SharedString>,
    attributes: Vec<(SharedString, SharedString)>,
    href: Option<SharedString>,
}

impl TimeInterval {
    /// Creates a span from `start` to `end`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, start: f64, end: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            start,
            end,
            parent: None,
            dependencies: Vec::new(),
            progress: None,
            tone: Tone::Neutral,
            role: SeriesRole::One,
            description: None,
            attributes: Vec::new(),
            href: None,
        }
    }

    /// Puts the span inside another, which can hide it.
    pub fn parent(mut self, id: impl Into<SharedString>) -> Self {
        self.parent = Some(id.into());
        self
    }

    /// The spans that must end before this one. A Gantt draws a line from each.
    pub fn dependencies<T: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = T>) -> Self {
        self.dependencies = ids.into_iter().map(Into::into).collect();
        self
    }

    /// How much is done, from zero to one.
    pub fn progress(mut self, share: f64) -> Self {
        self.progress = Some(share);
        self
    }

    /// Its state. Anything but neutral also gives it its colour.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The Series Role a neutral span is drawn in.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }

    /// Says more when the span is selected.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a name and a value to the selected span's details.
    pub fn attribute(mut self, name: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.attributes.push((name.into(), value.into()));
        self
    }

    /// Links the selected span's details to a page of its own.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }
}

/// A deadline, the present or another moment of a [`Gantt`], drawn over its rows.
#[derive(Clone, Debug)]
pub struct ScheduleMarker {
    id: SharedString,
    label: SharedString,
    time: f64,
    tone: Tone,
}

impl ScheduleMarker {
    /// Creates a marker at `time`, in the spans' unit. No clock moves it.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, time: f64) -> Self {
        Self { id: id.into(), label: label.into(), time, tone: Tone::Neutral }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// A time nothing can be scheduled in, shaded behind a [`Gantt`]'s rows.
#[derive(Clone, Debug)]
pub struct ScheduleWindow {
    id: SharedString,
    label: SharedString,
    start: f64,
    end: f64,
    interval: Option<SharedString>,
}

impl ScheduleWindow {
    /// Creates a window from `start` to `end`, in the spans' unit, across every row.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, start: f64, end: f64) -> Self {
        Self { id: id.into(), label: label.into(), start, end, interval: None }
    }

    /// Shades the row of one span only.
    pub fn interval(mut self, id: impl Into<SharedString>) -> Self {
        self.interval = Some(id.into());
        self
    }
}

fn tone_word(tone: Tone) -> &'static str {
    match tone {
        Tone::Neutral => "neutral",
        Tone::Info => "info",
        Tone::Success => "success",
        Tone::Warning => "warning",
        Tone::Danger => "danger",
    }
}

/// The web's `intervalRows`: the spans that show and how deep each is, a parent before what it
/// holds whatever the order they came in.
fn interval_rows(data: &[TimeInterval], collapsed: &[SharedString]) -> Result<Vec<(usize, usize)>, &'static str> {
    unique(data.iter().map(|item| &item.id), "Each interval needs its own id.")?;
    let place: HashMap<&SharedString, usize> = data.iter().enumerate().map(|(index, item)| (&item.id, index)).collect();
    let mut inside: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
    let mut depths = vec![0; data.len()];
    for (index, item) in data.iter().enumerate() {
        if !item.start.is_finite() || !item.end.is_finite() {
            return Err("An interval needs a start and an end.");
        }
        if item.end < item.start {
            return Err("An interval ends before it starts.");
        }
        if item.progress.is_some_and(|share| !(0. ..=1.).contains(&share)) {
            return Err("Progress goes from zero to one.");
        }
        if item.dependencies.iter().any(|id| *id == item.id || !place.contains_key(id)) {
            return Err("An interval depends on one that is not there.");
        }
        let (mut above, mut depth, mut visible) = (item.parent.as_ref(), 0, true);
        while let Some(id) = above {
            depth += 1;
            if depth > data.len() {
                return Err("An interval cannot be inside itself.");
            }
            let parent = *place.get(id).ok_or("An interval is inside one that is not there.")?;
            visible &= !collapsed.contains(id);
            above = data[parent].parent.as_ref();
        }
        depths[index] = depth;
        if visible {
            inside.entry(item.parent.as_ref().map(|id| place[id])).or_default().push(index);
        }
    }
    let mut rows = Vec::with_capacity(data.len());
    let mut next: Vec<usize> = inside.remove(&None).unwrap_or_default().into_iter().rev().collect();
    while let Some(index) = next.pop() {
        rows.push((index, depths[index]));
        next.extend(inside.remove(&Some(index)).unwrap_or_default().into_iter().rev());
    }
    Ok(rows)
}

/// The web's `intervalScale`: a row, its bar, where the first bar starts, the baseline of the
/// text in it, and the whole height with the time axis above the rows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scale {
    row: f32,
    bar: f32,
    inset: f32,
    baseline: f32,
    height: f32,
}

fn interval_scale(count: usize, size: VisualizationSize, unit: f32) -> Scale {
    let row = size.row(unit);
    let bar = (row * 0.6).max(12.);
    Scale { row, bar, inset: 32. + (row - bar) / 2., baseline: bar / 2. + 4., height: 42. + count.max(1) as f32 * row }
}

/// `scheduleOverlays`: the marks over a schedule name themselves and what they are about.
fn overlays(data: &[TimeInterval], markers: &[ScheduleMarker], windows: &[ScheduleWindow]) -> Result<(), &'static str> {
    unique(markers.iter().map(|marker| &marker.id), "Each marker needs its own id.")?;
    unique(windows.iter().map(|window| &window.id), "Each window needs its own id.")?;
    if markers.iter().any(|marker| !marker.time.is_finite()) {
        return Err("A marker needs a time.");
    }
    if windows.iter().any(|window| !window.start.is_finite() || !window.end.is_finite() || window.start >= window.end) {
        return Err("A window ends after it starts.");
    }
    if windows.iter().filter_map(|window| window.interval.as_ref()).any(|id| data.iter().all(|item| item.id != *id)) {
        return Err("A window names an interval that is not there.");
    }
    Ok(())
}

type Format = Rc<dyn Fn(f64) -> SharedString>;
type CollapsedChange = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;

/// What a [`Gantt`] and a [`TraceWaterfall`] share.
struct Plot {
    frame: Frame,
    /// A trace's axis counts from its start, and a schedule's from the caller's zero.
    trace: bool,
    data: Vec<TimeInterval>,
    time_domain: Option<(f64, f64)>,
    format_time: Format,
    format_duration: Format,
    collapsed: Option<Vec<SharedString>>,
    on_collapsed_change: Option<CollapsedChange>,
    markers: Vec<ScheduleMarker>,
    windows: Vec<ScheduleWindow>,
    details: bool,
}

/// How far a plot is zoomed, and where in the whole it stands then.
#[derive(Clone, Copy)]
struct Zoom {
    times: f64,
    offset: f64,
}

impl Plot {
    fn new(appearance: &Appearance, id: ElementId, label: SharedString, data: impl IntoIterator<Item = TimeInterval>, trace: bool) -> Self {
        let format: Format = Rc::new(|value| format_number(value).into());
        Self {
            frame: Frame::new(appearance, id, label),
            trace,
            data: data.into_iter().collect(),
            time_domain: None,
            format_time: format.clone(),
            format_duration: format,
            collapsed: None,
            on_collapsed_change: None,
            markers: Vec::new(),
            windows: Vec::new(),
            details: true,
        }
    }

    fn draw(&self, rows: &[(usize, usize)], zoom: Zoom) -> Result<Drawn, &'static str> {
        overlays(&self.data, &self.markers, &self.windows)?;
        let a = &self.frame.appearance;
        let ends = self.data.iter().flat_map(|item| [item.start, item.end]);
        let (low, high) = domain(ends.clone(), self.time_domain)?;
        // A single instant opens a unit after itself.
        let instant = self.time_domain.is_none() && ends.clone().all(|time| Some(time) == ends.clone().next());
        let full = match ends.clone().next() {
            Some(time) if instant => (time, time + 1.),
            _ => (low, high),
        };
        let from = full.0 + (full.1 - full.0) * (1. - 1. / zoom.times) * zoom.offset;
        let view = (from, from + (full.1 - full.0) / zoom.times);

        let table = rows
            .iter()
            .map(|&(index, _)| {
                let item = &self.data[index];
                let [start, end] = [item.start, item.end].map(|time| (self.format_time)(time));
                Row {
                    id: item.id.clone(),
                    label: item.label.clone(),
                    value: (self.format_duration)(item.end - item.start),
                    description: Some(format!("{start} to {end} · {}", tone_word(item.tone)).into()),
                }
            })
            .collect();

        let palette = a.palette();
        let (ink, muted, canvas, line) =
            (palette.ink.gpui(), palette.muted.gpui(), palette.canvas.gpui(), palette.border_muted().gpui());
        let toned = |tone: Tone, other: Hsla| if tone == Tone::Neutral { other } else { feedback::colors(a, tone).foreground.gpui() };
        let visible: Vec<_> = rows
            .iter()
            .map(|&(index, depth)| {
                let item = self.data[index].clone();
                let paint = toned(item.tone, a.series_color(item.role).gpui());
                let reading = (self.format_duration)(item.end - item.start);
                (item, depth, paint, reading)
            })
            .collect();
        let zero = if self.trace { full.0 } else { 0. };
        let times: Vec<(f64, SharedString)> = chart_ticks((view.0 - zero, view.1 - zero), 4., Some(&|time| (self.format_time)(time)))
            .into_iter()
            .map(|time| (time + zero, (self.format_time)(time)))
            .collect();
        let markers: Vec<_> = self
            .markers
            .iter()
            .filter(|marker| marker.time >= view.0 && marker.time <= view.1)
            .map(|marker| (marker.time, marker.label.clone(), toned(marker.tone, ink)))
            .collect();
        // The part of each window that is in view, and its row.
        let windows: Vec<_> = self
            .windows
            .iter()
            .filter_map(|shade| {
                let (from, to) = (shade.start.max(view.0), shade.end.min(view.1));
                let row = match &shade.interval {
                    Some(id) => Some(visible.iter().position(|(item, ..)| item.id == *id)?),
                    None => None,
                };
                (to > from).then_some((from, to, row))
            })
            .collect();
        let (size, dependencies) = (self.frame.size, !self.trace);

        let scene = move |stage: &Stage| {
            let w = stage.width;
            let widest = visible.iter().map(|(item, depth, ..)| (item.label.chars().count() + depth * 2).min(28) as f32 * 7. + 24.);
            let left = widest.fold(128., f32::max).min(w * 0.38);
            let scale = interval_scale(visible.len(), size, stage.unit);
            let height = stage.height.max(scale.height);
            let x = |time: f64| left + ((time - view.0) / (view.1 - view.0)) as f32 * (w - 12. - left);
            let shown = |at: f32| at >= left && at <= w - 12.;

            let mut ground = Vec::new();
            for &(from, to, row) in &windows {
                let (top, tall) = row.map_or((28., height - 28.), |row| (32. + row as f32 * scale.row, scale.row));
                ground.push(Shape::Rect {
                    at: (x(from), top),
                    size: (x(to) - x(from), tall),
                    radius: 0.,
                    fill: Some(line),
                    stroke: Some(Stroke::new(line, 1.).dashed(3., 3.)),
                });
            }
            for (time, text) in &times {
                let at = x(*time);
                ground.push(Shape::line((at, 28.), (at, height), Stroke::new(line, 1.)));
                ground.push(Shape::Text(Label::new(text.clone(), (at, 16.), muted).anchor(Anchor::Middle).code()));
            }
            let mut marks = Vec::with_capacity(visible.len());
            for (index, (item, depth, paint, reading)) in visible.iter().enumerate() {
                let under = 32. + (index + 1) as f32 * scale.row;
                ground.push(Shape::line((0., under), (w, under), Stroke::new(line, 1.)));
                let y = scale.inset + index as f32 * scale.row;
                let (start, end) = (x(item.start), x(item.end));
                for before in item.dependencies.iter().filter(|_| dependencies) {
                    let Some(source) = visible.iter().position(|(other, ..)| other.id == *before) else { continue };
                    let at = x(visible[source].0.end);
                    if shown(at) && shown(start) {
                        let middle = scale.inset + source as f32 * scale.row + scale.bar / 2.;
                        let path = Trail::new(at, middle).h((at + 8.).min(w - 8.)).v(y + scale.bar / 2.).h(start);
                        ground.push(path.stroke(Stroke::new(muted, 1.).dashed(3., 3.)));
                    }
                }
                let inset = *depth as f32 * 12.;
                let room = (((left - inset - 16.) / 6.2).floor() as usize).max(6);
                let mut shapes = vec![Shape::Text(Label::new(short(&item.label, room), (inset + 4., y + scale.baseline), ink))];
                if end >= left && start <= w - 12. {
                    let selected = stage.selected == item.id;
                    let from = start.max(left);
                    let long = (end.min(w - 12.) - from).max(2.);
                    shapes.push(Shape::Rect {
                        at: (from, y),
                        size: (long, scale.bar),
                        radius: 3.,
                        fill: Some(tint(*paint, canvas, if selected { 0.4 } else { 0.18 })),
                        stroke: Some(Stroke::new(*paint, if selected { 2. } else { 1. })),
                    });
                    if let Some(share) = item.progress {
                        shapes.push(Shape::Rect {
                            at: (from, y + scale.bar * 0.8),
                            size: (long * share as f32, scale.bar * 0.2),
                            radius: 0.,
                            fill: Some(*paint),
                            stroke: None,
                        });
                    }
                    let failed = item.tone == Tone::Danger;
                    if interval_fits(reading, long, failed) {
                        shapes.push(Shape::Text(Label::new(reading.clone(), (from + 6., y + scale.baseline), ink).code()));
                    }
                    if failed {
                        let at = ((from + long - 10.).min(w - 22.), y + scale.baseline);
                        shapes.push(Shape::Text(Label::new("!", at, *paint).face(Face::Strong)));
                    }
                }
                marks.push(Mark::new(item.id.clone(), format!("{}: {reading} · {}", item.label, tone_word(item.tone)), shapes));
            }
            let mut over = Vec::new();
            for (time, text, paint) in &markers {
                let at = x(*time);
                let anchor = if at > (left + w) / 2. { Anchor::End } else { Anchor::Start };
                over.push(Shape::line((at, 28.), (at, height), Stroke::new(*paint, 2.).dashed(4., 3.)));
                over.push(Shape::Text(Label::new(text.clone(), (at, 30.), *paint).anchor(anchor)));
            }
            Scene { ground, marks, over }
        };
        Ok(Drawn { scene: Rc::new(scene), rows: table, legend: Vec::new() })
    }

    /// The moments and the windows again, in words.
    fn references(&self) -> Option<AnyElement> {
        if self.markers.is_empty() && self.windows.is_empty() {
            return None;
        }
        let a = &self.frame.appearance;
        let s = a.spatial();
        let line = || div().flex().items_center().gap(s.gap_sm());
        let time = |time| (self.format_time)(time);
        let markers = self.markers.iter().map(|marker| line().child(format!("{}: {}", marker.label, time(marker.time))));
        let windows = self.windows.iter().map(|shade| {
            line()
                .child(format!("{}: {}", shade.label, time(shade.start)))
                .child(IconName::ArrowRight.render(a.text_size(TextRole::Caption)))
                .child(time(shade.end))
        });
        Some(
            a.text(TextRole::Caption)
                .id((self.frame.id.clone(), "references"))
                .test_support()
                .role(Role::List)
                .aria_label(format!("{} schedule references", self.frame.label))
                .mt(s.gap_sm())
                .flex()
                .flex_wrap()
                .gap(s.gap_md())
                .text_color(a.palette().muted.gpui())
                .children(markers)
                .children(windows)
                .into_any_element(),
        )
    }

    /// The selected span's own words.
    fn selected(&self, selected: &SharedString) -> Option<AnyElement> {
        let item = self.data.iter().find(|item| self.details && item.id == *selected)?;
        let a = &self.frame.appearance;
        let s = a.spatial();
        let palette = a.palette();
        let (ink, muted) = (palette.ink.gpui(), palette.muted.gpui());
        let named = item.attributes.iter().map(|(name, _)| name.chars().count()).max().unwrap_or(0) as f32;
        let names = a.text_size(TextRole::Caption) * (named * 0.6 + 0.5);
        let facts = item.attributes.iter().map(|(name, value)| {
            div()
                .flex()
                .gap(s.gap_lg())
                .child(div().flex_none().w(names).text_color(muted).child(name.clone()))
                .child(div().flex_1().min_w_0().child(value.clone()))
        });
        let duration = (self.format_duration)(item.end - item.start);
        Some(
            a.text(TextRole::Caption)
                .id((self.frame.id.clone(), "details"))
                .test_support()
                .role(Role::Group)
                .aria_label(format!("{} details", item.label))
                .mt(s.gap_md())
                .pt(s.inset_md())
                .border_t_1()
                .border_color(palette.border_muted().gpui())
                .flex()
                .flex_col()
                .items_start()
                .gap(s.gap_sm())
                .text_color(ink)
                .child(div().font_weight(FontWeight::MEDIUM).child(format!("{} · {duration} · {}", item.label, tone_word(item.tone))))
                .children(item.description.clone().map(|text| div().text_color(muted).child(text)))
                .when(!item.attributes.is_empty(), |details| {
                    details.child(
                        div().w_full().flex().flex_col().gap(s.gap_sm()).font_family(a.mono_family()).children(facts),
                    )
                })
                .children(item.href.clone().map(|href| {
                    Link::new(a, (self.frame.id.clone(), "open-details"), "Open details", href, |href, _, _, cx| cx.open_url(href))
                }))
                .into_any_element(),
        )
    }

    fn render(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        let a = self.frame.appearance.clone();
        let s = a.spatial();
        let (ink, muted, ring) = (a.palette().ink.gpui(), a.palette().muted.gpui(), a.workspace_colors().focus.gpui());
        let id = self.frame.id.clone();
        let own = window.use_keyed_state((id.clone(), "collapsed"), cx, |_, _| Vec::<SharedString>::new());
        let zoom = window.use_keyed_state((id.clone(), "zoom"), cx, |_, _| {
            SliderState::new().min(1.).max(16.).step(1.).default_value(1.)
        });
        let position = window.use_keyed_state((id.clone(), "position"), cx, |_, _| {
            SliderState::new().min(0.).max(1.).step(0.01).default_value(0.)
        });
        let collapsed = self.collapsed.clone().unwrap_or_else(|| own.read(cx).clone());
        let [times, offset] = [&zoom, &position].map(|slider| slider.read(cx).value().end() as f64);
        let selected = self.frame.selection(window, cx);
        let rows = interval_rows(&self.data, &collapsed);
        let count = rows.as_ref().map_or(0, Vec::len);
        let size = self.frame.size;
        self.frame.content_height = Some(Rc::new(move |_, unit| interval_scale(count, size, unit).height));
        let drawn = rows.and_then(|rows| self.draw(&rows, Zoom { times, offset }));

        let broken = drawn.is_err();
        let references = self.references().filter(|_| !broken);
        let interactive = self.frame.interactive && !broken;
        let details = interactive.then(|| self.selected(&selected)).flatten();
        let controls = interactive.then(|| {
            let field = |slider: Slider| {
                // The web's `24ch` of the caption.
                let least = a.text_size(TextRole::Caption) * 15.;
                div().flex_grow(1.).flex_shrink(1.).flex_basis(least).min_w_0().child(slider)
            };
            let parents = self.data.iter().filter(|item| self.data.iter().any(|other| other.parent.as_ref() == Some(&item.id)));
            div()
                .mt(s.gap_md())
                .flex()
                .flex_wrap()
                .items_center()
                .gap(s.gap_md())
                .child(field(
                    Slider::new(&a, (id.clone(), "zoom"), "Zoom", &zoom).beside().caption().format_value(|times| format!("{times}×").into()),
                ))
                .when(times > 1., |controls| {
                    controls.child(field(
                        Slider::new(&a, (id.clone(), "position"), "Position", &position)
                            .beside()
                            .caption()
                            .format_value(|share| format!("{:.0}%", share * 100.).into()),
                    ))
                })
                .children(parents.map(|parent| {
                    let closed = collapsed.contains(&parent.id);
                    let mut next = collapsed.clone();
                    if closed { next.retain(|id| *id != parent.id) } else { next.push(parent.id.clone()) }
                    let (own, controlled, change) = (own.clone(), self.collapsed.is_some(), self.on_collapsed_change.clone());
                    let word = if closed { "Expand" } else { "Collapse" };
                    let said = SharedString::from(format!("{word} {}", parent.label));
                    a.text(TextRole::Caption)
                        .id((id.clone(), format!("collapse-{}", parent.id)))
                        .test_support()
                        .role(Role::Button)
                        .aria_label(said.clone())
                        .aria_expanded(!closed)
                        .focusable()
                        .tab_index(0)
                        .map(|action| keyboard_ring(action, ring))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .max_w_full()
                        .min_h(s.control_height_sm())
                        .min_w(s.target_min())
                        .text_color(muted)
                        .underline()
                        .hover(move |style| style.text_color(ink))
                        .child(said)
                        .on_click(move |_, window, cx| {
                            if !controlled {
                                let next = next.clone();
                                own.update(cx, |collapsed, cx| {
                                    *collapsed = next;
                                    cx.notify();
                                });
                            }
                            if let Some(change) = &change {
                                change(next.clone(), window, cx);
                            }
                        })
                }))
        });
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(self.frame.render(drawn, window, cx))
            .children(references)
            .children(controls)
            .children(details)
            .into_any_element()
    }
}

/// The web's `intervalFits`: a bar says how long it is when the words fit inside it, beside
/// the sign of a failure.
fn interval_fits(text: &str, width: f32, failed: bool) -> bool {
    text.chars().count() as f32 * CODE_CHARACTER + if failed { 26. } else { 12. } <= width
}

/// A schedule: what happens when, what waits for what, and how much of each is done.
#[derive(IntoElement)]
pub struct Gantt {
    plot: Plot,
}

impl Gantt {
    /// Creates a schedule with a row for each interval, a parent before what it holds.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = TimeInterval>,
    ) -> Self {
        Self { plot: Plot::new(appearance, id.into(), label.into(), data, false) }
    }

    /// Draws deadlines, the present or other moments over the rows.
    pub fn markers(mut self, markers: impl IntoIterator<Item = ScheduleMarker>) -> Self {
        self.plot.markers = markers.into_iter().collect();
        self
    }

    /// Shades the times nothing can be scheduled in.
    pub fn windows(mut self, windows: impl IntoIterator<Item = ScheduleWindow>) -> Self {
        self.plot.windows = windows.into_iter().collect();
        self
    }

    /// Shows the selected interval's details under the chart; `true` by default. `false` leaves
    /// them to the application.
    pub fn show_details(mut self, show: bool) -> Self {
        self.plot.details = show;
        self
    }

    /// The exact range of time in view. Omitted, all of the data's.
    pub fn time_domain(mut self, start: f64, end: f64) -> Self {
        self.plot.time_domain = Some((start, end));
        self
    }

    /// Formats the times of the axis.
    pub fn format_time(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.plot.format_time = Rc::new(format);
        self
    }

    /// Formats how long an interval is, in its bar, the data table and the details.
    pub fn format_duration(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.plot.format_duration = Rc::new(format);
        self
    }

    /// The parents whose intervals are hidden. Omitted, the chart keeps its own.
    pub fn collapsed<T: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = T>) -> Self {
        self.plot.collapsed = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Reports the parents left hidden when one is collapsed or expanded.
    pub fn on_collapsed_change(mut self, change: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.plot.on_collapsed_change = Some(Rc::new(change));
        self
    }

    /// How large the rows are, relative to Density: `Lg` by default. The drawing is as tall as
    /// its rows, up to twenty md controls, and scrolls beyond.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.plot.frame.size = size;
        self
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.plot.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.plot.frame.width = Some(width);
        self
    }

    /// A height the drawing scrolls in. Omitted, it is as tall as its rows.
    pub fn height(mut self, height: Pixels) -> Self {
        self.plot.frame.height = Some(height);
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.plot.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.plot.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.plot.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.plot.frame.detail_href = Some(href.into());
        self
    }
}

impl RenderOnce for Gantt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.plot.render(window, cx)
    }
}

/// One request, from its start: each step where it began and as long as it took.
#[derive(IntoElement)]
pub struct TraceWaterfall {
    plot: Plot,
}

impl TraceWaterfall {
    /// Creates a trace with a row for each span, a parent before what it holds.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = TimeInterval>,
    ) -> Self {
        Self { plot: Plot::new(appearance, id.into(), label.into(), data, true) }
    }

    /// The exact range of time in view. Omitted, all of the data's.
    pub fn time_domain(mut self, start: f64, end: f64) -> Self {
        self.plot.time_domain = Some((start, end));
        self
    }

    /// Formats the times of the axis.
    pub fn format_time(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.plot.format_time = Rc::new(format);
        self
    }

    /// Formats how long an interval is, in its bar, the data table and the details.
    pub fn format_duration(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.plot.format_duration = Rc::new(format);
        self
    }

    /// The parents whose intervals are hidden. Omitted, the chart keeps its own.
    pub fn collapsed<T: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = T>) -> Self {
        self.plot.collapsed = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Reports the parents left hidden when one is collapsed or expanded.
    pub fn on_collapsed_change(mut self, change: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.plot.on_collapsed_change = Some(Rc::new(change));
        self
    }

    /// How large the rows are, relative to Density: `Lg` by default. The drawing is as tall as
    /// its rows, up to twenty md controls, and scrolls beyond.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.plot.frame.size = size;
        self
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.plot.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.plot.frame.width = Some(width);
        self
    }

    /// A height the drawing scrolls in. Omitted, it is as tall as its rows.
    pub fn height(mut self, height: Pixels) -> Self {
        self.plot.frame.height = Some(height);
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.plot.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.plot.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.plot.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.plot.frame.detail_href = Some(href.into());
        self
    }
}

impl RenderOnce for TraceWaterfall {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.plot.render(window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(id: &'static str, start: f64, end: f64) -> TimeInterval {
        TimeInterval::new(id, id, start, end)
    }

    /// `visualization-models.test.ts` asks the same of `intervalRows`.
    #[test]
    fn a_parent_comes_before_what_it_holds_and_hides_it() {
        let request = [
            span("sql", 60., 150.).parent("execute"),
            span("execute", 60., 210.).parent("request"),
            span("auth", 4., 22.).parent("request"),
            span("request", 0., 245.),
        ];
        let names = |collapsed: &[&'static str]| {
            let collapsed: Vec<SharedString> = collapsed.iter().map(|id| (*id).into()).collect();
            let rows = interval_rows(&request, &collapsed).unwrap();
            rows.into_iter().map(|(index, depth)| (request[index].id.to_string(), depth)).collect::<Vec<_>>()
        };
        let row = |id: &str, depth| (id.to_owned(), depth);
        assert_eq!(names(&[]), [row("request", 0), row("execute", 1), row("sql", 2), row("auth", 1)]);
        assert_eq!(names(&["execute"]), [row("request", 0), row("execute", 1), row("auth", 1)]);
        let refused = |data: &[TimeInterval]| interval_rows(data, &[]).unwrap_err();
        assert_eq!(refused(&[span("a", 0., 1.).parent("b"), span("b", 0., 1.).parent("a")]), "An interval cannot be inside itself.");
        assert_eq!(refused(&[span("a", 2., 1.)]), "An interval ends before it starts.");
        assert_eq!(refused(&[span("a", 0., 1.).dependencies(["a"])]), "An interval depends on one that is not there.");
        assert_eq!(refused(&[span("a", 0., 1.).progress(1.2)]), "Progress goes from zero to one.");
    }

    #[test]
    fn a_window_and_a_marker_say_where_they_stand() {
        let data = [span("a", 0., 1.)];
        let shade = ScheduleWindow::new("freeze", "Freeze", 0., 1.);
        assert!(overlays(&data, &[ScheduleMarker::new("now", "Now", 0.5)], &[shade.clone().interval("a")]).is_ok());
        assert!(overlays(&data, &[], &[shade.interval("b")]).is_err());
        assert!(overlays(&data, &[], &[ScheduleWindow::new("w", "W", 1., 1.)]).is_err());
        assert!(overlays(&data, &[ScheduleMarker::new("now", "Now", f64::NAN)], &[]).is_err());
    }

    #[test]
    fn a_day_is_as_long_as_a_day_and_a_zoom_shows_a_part() {
        let a = super::super::visualization::test_appearance();
        let bars = |trace: bool, zoom: Zoom| {
            let data = [span("year", 100., 200.), span("day", 150., 151.).dependencies(["year"]).progress(0.5)];
            let plot = Plot::new(&a, "plan".into(), "Plan".into(), data, trace);
            let drawn = plot.draw(&[(0, 0), (1, 0)], zoom).unwrap();
            let stage = Stage { width: 640., height: 100., unit: 28., hovered: None, selected: "day".into() };
            let scene = (drawn.scene)(&stage);
            let first: Vec<_> = scene
                .marks
                .iter()
                .map(|mark| {
                    mark.shapes.iter().find_map(|shape| match shape {
                        Shape::Rect { at, size, .. } => Some((at.0, size.0)),
                        _ => None,
                    })
                })
                .collect();
            let times: Vec<_> = scene
                .ground
                .iter()
                .filter_map(|shape| match shape {
                    Shape::Text(label) => Some(label.text.to_string()),
                    _ => None,
                })
                .collect();
            (first, times)
        };
        let whole = Zoom { times: 1., offset: 0. };
        // The names take 128px, and the plot ends 12px before the edge.
        let (first, times) = bars(false, whole);
        assert_eq!(first, [Some((128., 500.)), Some((378., 5.))]);
        assert_eq!(times, ["100", "120", "140", "160", "180", "200"]);
        // A trace counts from its own start.
        assert_eq!(bars(true, whole).1, ["0", "20", "40", "60", "80", "100"]);
        // Four times closer, at the end of the year: the day is no longer in view.
        let (first, _) = bars(false, Zoom { times: 4., offset: 1. });
        assert_eq!(first, [Some((128., 500.)), None]);
    }

    /// The web's numbers for one md control of 28px.
    #[test]
    fn a_row_holds_a_line_of_text_at_every_size() {
        let scale = interval_scale(4, VisualizationSize::Lg, 28.);
        assert_eq!((scale.row, scale.height), (31.5, 168.));
        assert_eq!(interval_scale(1, VisualizationSize::Xs, 20.).row, 18.);
        assert!(interval_fits("85", 26.6, false) && !interval_fits("85", 26.6, true));
    }
}
