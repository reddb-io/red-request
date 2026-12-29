//! FlameGraph: a stack of frames, each over the time it took and under the one that called it,
//! the web's `FlameGraph.svelte`.
use super::charts_dense::{feedback_fill, mix_srgb};
use super::dense_frame::{DenseChartSize, FLAME_FRAME_ROWS, Format, Pointer, figure, formatter, reading_card, series_paint, target_row};
use super::{VizTooltip, VizTooltipRow};
use crate::base::Tone;
use crate::base::parts::{measured, own_width, quiet};
use crate::viz_core::CompactUnit;
use crate::{Appearance, Color, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, pattern_slash, px,
    relative,
};
use std::rc::Rc;

/// `chartLabelSurface`: a frame's colour in the raised surface under its name.
const SURFACE_MIX: f32 = 0.28;
/// The gap a frame leaves beside and under it.
const FRAME_GAP: f32 = 1.;
/// A frame this wide says its name.
const NAMED_WIDTH: f32 = 38.;
/// A wait's stripes and what is between them, across the stripes.
const HATCH: f32 = 3.;
/// A frame that spends more than this share in itself marks how much.
const SELF_SHARE: f64 = 0.25;
/// The parts of the ruler, and of the lines behind the stack.
const QUARTERS: [f64; 5] = [0., 0.25, 0.5, 0.75, 1.];

#[derive(Clone, Debug, Default)]
pub struct FlameNode {
    pub id: SharedString,
    pub name: SharedString,
    /// Its whole duration, size or samples, with its children's.
    pub value: f64,
    pub children: Vec<FlameNode>,
    /// Where it starts on the trace. After the sibling before it without one, so a wait can leave
    /// a gap.
    pub start: Option<f64>,
    /// What kind of work it is, which gives it its colour: `wait`, `idle`, `lock`, `gc`, `io` and
    /// `network` are drawn as waits. Its name colours it without one.
    pub category: Option<SharedString>,
}

impl FlameNode {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, value: f64) -> Self {
        Self { id: id.into(), name: name.into(), value, ..Default::default() }
    }

    pub fn children(mut self, children: impl IntoIterator<Item = FlameNode>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn start(mut self, start: f64) -> Self {
        self.start = Some(start);
        self
    }

    pub fn category(mut self, category: impl Into<SharedString>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// The frames from this one down to `target`, or none when it is not here.
    fn path<'a>(&'a self, target: &str, path: &mut Vec<&'a FlameNode>) -> bool {
        path.push(self);
        if self.id.as_ref() == target || self.children.iter().any(|child| child.path(target, path)) {
            return true;
        }
        path.pop();
        false
    }
}

/// What gives a frame its colour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Wait,
    Collect,
    Transfer,
    /// Its place among the Series Roles.
    Work(usize),
}

impl Kind {
    fn of(node: &FlameNode) -> Self {
        let category = node.category.as_ref().map(|category| category.to_lowercase());
        match category.as_deref() {
            Some("wait" | "idle" | "lock") => return Self::Wait,
            Some("gc") => return Self::Collect,
            Some("io" | "network") => return Self::Transfer,
            _ => {}
        }
        // The web's hash, over the same UTF-16 units and in the same 32 bits.
        let key = node.category.as_ref().unwrap_or(&node.name);
        let hash = key.encode_utf16().fold(0_i32, |hash, unit| hash.wrapping_mul(31).wrapping_add(unit.into()));
        Self::Work(hash.unsigned_abs() as usize % 6)
    }

    fn waits(self) -> bool {
        !matches!(self, Self::Work(_))
    }

    fn color(self, a: &Appearance) -> Color {
        match self {
            Self::Wait => a.palette().muted,
            Self::Collect => feedback_fill(a, Tone::Warning),
            Self::Transfer => feedback_fill(a, Tone::Info),
            Self::Work(index) => series_paint(a, None, index),
        }
    }
}

/// One frame where it is drawn: its start and width are shares of the frame at the foot.
#[derive(Clone, Copy, Debug)]
struct Frame<'a> {
    node: &'a FlameNode,
    kind: Kind,
    depth: usize,
    start: f64,
    width: f64,
    /// When it began, on the trace.
    began: f64,
    /// What it spends outside its children.
    own: f64,
}

/// `layoutFlameGraph`: the frames of the one in view, from it up.
struct Stack<'a> {
    frames: Vec<Frame<'a>>,
    /// From the trace's own frame to the one in view.
    path: Vec<&'a FlameNode>,
    total: f64,
    began: f64,
    /// The part of the trace in view.
    window: (f64, f64),
}

impl<'a> Stack<'a> {
    fn new(root: &'a FlameNode, zoomed: Option<&str>) -> Self {
        let mut path = Vec::new();
        if zoomed.is_none_or(|id| !root.path(id, &mut path)) {
            path = vec![root];
        }
        let focus = *path.last().unwrap_or(&root);
        // Where each frame on the way to the one in view began.
        let first = root.start.unwrap_or(0.);
        let mut began = first;
        for pair in path.windows(2) {
            let mut next = began;
            for child in &pair[0].children {
                let start = child.start.unwrap_or(next);
                if std::ptr::eq(child, pair[1]) {
                    began = start;
                    break;
                }
                next = next.max(start + child.value);
            }
        }
        let (whole, total) = (root.value.max(1e-9), focus.value.max(1e-9));
        let mut frames = Vec::new();
        fn place<'a>(node: &'a FlameNode, depth: usize, began: f64, (from, total): (f64, f64), frames: &mut Vec<Frame<'a>>) {
            let start = ((began - from) / total).clamp(0., 1.);
            let own = (node.value - node.children.iter().map(|child| child.value).sum::<f64>()).max(0.);
            let width = (node.value / total).clamp(0., 1. - start);
            frames.push(Frame { node, kind: Kind::of(node), depth, start, width, began, own });
            let mut next = began;
            for child in &node.children {
                let start = child.start.unwrap_or(next);
                place(child, depth + 1, start, (from, total), frames);
                next = next.max(start + child.value);
            }
        }
        place(focus, 0, began, (began, total), &mut frames);
        Self {
            frames,
            path,
            total,
            began,
            window: (((began - first) / whole).clamp(0., 1.), (total / whole).clamp(0.01, 1.)),
        }
    }

    fn levels(&self) -> usize {
        self.frames.iter().map(|frame| frame.depth + 1).max().unwrap_or(1)
    }
}

impl Frame<'_> {
    fn says(&self, query: &str) -> bool {
        let holds = |text: &SharedString| text.to_lowercase().contains(query);
        holds(&self.node.name) || self.node.category.as_ref().is_some_and(holds)
    }
}

type OnZoom = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;

/// Where a trace spends its time: every frame over what it took, under the one that called it.
/// A click brings one into view; its path, the strip over it and Escape lead back.
#[derive(IntoElement)]
pub struct FlameGraph {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    root: FlameNode,
    query: SharedString,
    unit: CompactUnit,
    format: Option<Format>,
    size: DenseChartSize,
    row_height: Option<Pixels>,
    on_zoom: Option<OnZoom>,
}

impl FlameGraph {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, root: FlameNode) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Execution flame graph".into(),
            root,
            query: SharedString::default(),
            unit: CompactUnit::DurationMs,
            format: None,
            size: DenseChartSize::Sm,
            row_height: None,
            on_zoom: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Keeps the frames whose name or category holds this text, fades the others, and counts
    /// them with the time they spend in themselves.
    pub fn highlight_query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = query.into();
        self
    }

    pub fn unit(mut self, unit: CompactUnit) -> Self {
        self.unit = unit;
        self
    }

    /// Writes the values your way, in place of the `unit`.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// Each frame's height, relative to Density, never under a pointer target: `Xs` is the stack
    /// alone, without its path and ruler until it is zoomed or searched; `Lg` and `Xl` read in
    /// the body role. Defaults to `Sm`.
    pub fn size(mut self, size: DenseChartSize) -> Self {
        self.size = size;
        self
    }

    /// Each frame's height, in place of the size. The pointer target sets the minimum.
    pub fn row_height(mut self, height: Pixels) -> Self {
        self.row_height = Some(height);
        self
    }

    /// Hears the frame the reader brings into view, or `None` for the whole trace.
    pub fn on_zoom(mut self, zoom: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(zoom));
        self
    }
}

impl RenderOnce for FlameGraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let format = formatter(self.format.clone(), self.unit);
        let zoom = window.use_keyed_state((self.id.clone(), "zoomed"), cx, |_, _| None::<SharedString>);
        let zoomed = zoom.read(cx).clone();
        let stack = Stack::new(&self.root, zoomed.as_deref());
        // A trace that no longer holds the frame in view is seen whole.
        let zoomed = zoomed.filter(|_| stack.path.len() > 1);
        let query = self.query.trim().to_lowercase();
        let row = target_row(a, self.size.of(FLAME_FRAME_ROWS), self.row_height);
        let row = if self.row_height.is_some() { row } else { row.round() };
        let role = self.size.role();
        // A stack in a dense cell keeps its frames; its path comes back when there is one to read.
        let chrome = self.size != DenseChartSize::Xs || zoomed.is_some() || !query.is_empty();
        let radius = a.choice_radius();
        let (muted, sunken, ground) = (p.muted.gpui(), p.sunken.gpui(), p.canvas.gpui());
        let line = p.border_muted().gpui();
        let percent = |share: f64| format!("{:.1}%", share * 100.);

        let (whole, told) = (self.root.id.clone(), self.on_zoom.clone());
        let go: Rc<dyn Fn(SharedString, &mut Window, &mut App)> = Rc::new(move |id, window, cx| {
            let next = (id != whole).then_some(id);
            zoom.update(cx, |state, _| *state = next.clone());
            window.refresh();
            if let Some(told) = &told {
                told(next, window, cx);
            }
        });
        let back = {
            let (go, whole) = (go.clone(), self.root.id.clone());
            move |window: &mut Window, cx: &mut App| go(whole.clone(), window, cx)
        };

        let pointer = Pointer::<SharedString>::new(&self.id, window, cx);
        let reading = pointer.read(cx);
        let read = reading.as_ref().and_then(|(id, ..)| stack.frames.iter().find(|frame| frame.node.id == *id)).copied();
        let tooltip = reading.zip(read).map(|((_, at, frame), read)| {
            let node = read.node;
            let span = format!("{} to {}", format(read.began), format(read.began + node.value));
            let card = VizTooltip::new(a, (self.id.clone(), "flame-tooltip"))
                .title(node.name.clone())
                .subtitle(node.category.as_ref().map_or(span.clone(), |category| format!("{category} · {span}")))
                .rows([
                    VizTooltipRow::new("Total", format(node.value)).detail(percent(node.value / stack.total)).swatch(read.kind.color(a)),
                    VizTooltipRow::new("Self", format(read.own)).detail(percent(read.own / stack.total)),
                ]);
            reading_card(card, at, frame)
        });

        let target = s.target_min();
        let action = |id: ElementId, text: SharedString, inset: f32, ink: bool, press: Rc<dyn Fn(&mut Window, &mut App)>| {
            quiet(a, id, text.clone(), None, move |window, cx| press(window, cx))
                .when(ink, |control| control.text_color(p.ink.gpui()))
                .flex()
                .items_center()
                .justify_center()
                .min_h(target)
                .min_w(target)
                .rounded(radius)
                .px(px(inset))
                .child(text)
        };
        let header = chrome.then(|| {
            let last = stack.path.len() - 1;
            let crumbs = stack.path.iter().enumerate().flat_map(|(index, node)| {
                let (go, id) = (go.clone(), node.id.clone());
                let press: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| go(id.clone(), window, cx));
                let key = SharedString::from(format!("crumb-{}", node.id)).into();
                let crumb = action(key, node.name.clone(), 4., index == last, press).into_any_element();
                (index > 0).then(|| div().child("›").into_any_element()).into_iter().chain([crumb])
            });
            let summary: SharedString = if query.is_empty() {
                format!("{} frames · {}", stack.frames.len(), format(stack.total)).into()
            } else {
                let found: Vec<_> = stack.frames.iter().filter(|frame| frame.says(&query)).collect();
                let own: f64 = found.iter().map(|frame| frame.own).sum();
                let word = if found.len() == 1 { "match" } else { "matches" };
                format!("{} {word} · {} ({})", found.len(), format(own), percent(own / stack.total)).into()
            };
            figure(a, TextRole::Caption)
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(s.gap_sm())
                .rounded(radius)
                .border_1()
                .border_color(line)
                .bg(sunken)
                .px(s.inset_sm())
                .py(px(4.))
                .text_color(muted)
                .child(div().flex().flex_wrap().items_center().min_w_0().gap(s.gap_sm()).children(crumbs))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(s.gap_md())
                        .child(div().when(!query.is_empty(), |found| found.text_color(p.ink.gpui())).child(summary))
                        .when(zoomed.is_some(), |side| {
                            side.child(action("reset-zoom".into(), "Reset zoom".into(), 6., true, Rc::new(back.clone())).font_weight(FontWeight::MEDIUM))
                        }),
                )
        });
        // The part of the trace in view. The strip leads back to the whole.
        let overview = zoomed.as_ref().map(|_| {
            let primary = p.primary.gpui();
            let (start, width) = stack.window;
            quiet(a, "flame-minimap", "Reset flame graph zoom to full trace", None, back.clone())
                .relative()
                .w_full()
                .h(target)
                .overflow_hidden()
                .rounded(radius)
                .border_1()
                .border_color(line)
                .bg(sunken)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(start as f32))
                        .w(relative(width as f32))
                        .bg(primary.opacity(0.4))
                        .border_l_1()
                        .border_r_1()
                        .border_color(primary),
                )
        });
        let ruler = chrome.then(|| {
            figure(a, TextRole::Caption)
                .flex()
                .items_end()
                .justify_between()
                .w_full()
                .h(s.control_height_3xs())
                .border_b_1()
                .border_color(line)
                .text_color(muted)
                .children(QUARTERS.map(|part| div().child(format(stack.began + part * stack.total))))
        });

        let width = own_width(&self.id, window, cx);
        let across = width.read(cx).map_or(640., |width| width.as_f32());
        let step = row + px(FRAME_GAP);
        let raised = p.raised.gpui();
        let muted_surface = a.system.tokens.measure_colors(a.scheme()).muted_surface.gpui();
        let focus = a.workspace_colors().focus.gpui();
        // The pattern is measured along the frame in device pixels, and its stripes lean by 45°.
        let hatch = HATCH * std::f32::consts::SQRT_2 * window.scale_factor();
        let frames: Vec<Div> = stack
            .frames
            .iter()
            .map(|frame| {
                let node = frame.node;
                let waits = frame.kind.waits();
                let surface = mix_srgb(frame.kind.color(a).gpui(), SURFACE_MIX, raised);
                let hovered = read.is_some_and(|read| read.node.id == node.id);
                let aside = read.is_some_and(|read| read.depth == frame.depth) && !hovered;
                let faded = aside || (!query.is_empty() && !frame.says(&query));
                let own = if node.value > 0. { frame.own / node.value } else { 0. };
                let (go, id, key) = (go.clone(), node.id.clone(), node.id.clone());
                let body = figure(a, role)
                    .id(SharedString::from(format!("frame-{}", node.id)))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(node.name.clone())
                    .tab_index(0)
                    .cursor_pointer()
                    .relative()
                    .flex()
                    .items_center()
                    .size_full()
                    .overflow_hidden()
                    .line_height(Appearance::whole_line(a.text_size(role), a.tight_line_height()))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink.gpui())
                    .map(|body| if waits { body.bg(pattern_slash(surface, hatch, hatch)) } else { body.bg(surface) })
                    .focus_visible(move |style| style.border_2().border_color(focus))
                    .on_click(move |_, window, cx| go(id.clone(), window, cx))
                    .when(frame.width as f32 * across >= NAMED_WIDTH, |body| {
                        body.child(div().min_w_0().px(px(4.)).truncate().child(node.name.clone()))
                    })
                    .when(own > SELF_SHARE && !waits, |body| {
                        body.child(div().absolute().left_0().bottom_0().h(px(2.)).w(relative(own.min(1.) as f32)).bg(ground.opacity(0.6)))
                    });
                div()
                    .absolute()
                    .top(step * frame.depth as f32 + px(2.))
                    .left(relative(frame.start as f32))
                    .w(relative(frame.width as f32))
                    .min_w(px(FRAME_GAP * 2.))
                    .h(row)
                    .pr(px(FRAME_GAP))
                    .opacity(if faded { 0.28 } else if hovered { 1. } else if waits { 0.78 } else { 0.92 })
                    .child(pointer.follow(body, move |_| Some(key.clone())))
            })
            .collect();
        let quarters = QUARTERS[1..4].iter().map(|part| {
            div().absolute().top_0().bottom_0().left(relative(*part as f32)).w(px(1.)).bg(muted_surface)
        });
        let stage = div()
            .id("flame-stack")
            .test_support()
            .relative()
            .w_full()
            .h(step * stack.levels() as f32 + px(4.))
            .overflow_hidden()
            .rounded(radius)
            .bg(sunken)
            .children(quarters)
            .children(frames);

        let figure = pointer
            .figure(div().id(self.id.clone()))
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .w_full()
            .min_w_0()
            .when(zoomed.is_some(), |figure| {
                figure.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        back(window, cx);
                    }
                })
            })
            .children(header)
            .children(overview)
            .children(ruler)
            .child(stage)
            .children(tooltip);
        measured(figure, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace() -> FlameNode {
        FlameNode::new("root", "main", 100.).children([
            FlameNode::new("early", "parse", 40.),
            FlameNode::new("late", "query", 50.).start(45.).children([FlameNode::new("inner", "read", 20.).category("IO")]),
        ])
    }

    #[test]
    fn a_frame_sits_under_its_parent_and_keeps_its_own_start() {
        let trace = trace();
        let stack = Stack::new(&trace, None);
        let placed: Vec<_> = stack.frames.iter().map(|frame| (frame.node.id.as_ref(), frame.depth, frame.start, frame.width)).collect();
        assert_eq!(placed, [("root", 0, 0., 1.), ("early", 1, 0., 0.4), ("late", 1, 0.45, 0.5), ("inner", 2, 0.45, 0.2)]);
        assert_eq!(stack.frames[0].own, 10.);
        assert_eq!(stack.levels(), 3);
        assert_eq!(stack.window, (0., 1.));
    }

    #[test]
    fn a_frame_in_view_takes_the_whole_width_and_names_its_way_back() {
        let trace = trace();
        let stack = Stack::new(&trace, Some("late"));
        assert_eq!(stack.path.iter().map(|node| node.id.as_ref()).collect::<Vec<_>>(), ["root", "late"]);
        assert_eq!((stack.frames[0].start, stack.frames[0].width, stack.began), (0., 1., 45.));
        assert_eq!((stack.frames[1].start, stack.frames[1].width), (0., 0.4));
        assert_eq!(stack.window, (0.45, 0.5));
        // A frame the trace no longer holds leads back to the whole.
        assert_eq!(Stack::new(&trace, Some("gone")).frames.len(), 4);
    }

    #[test]
    fn a_kind_of_work_keeps_its_colour_and_a_wait_is_hatched() {
        let kind = |node: FlameNode| Kind::of(&node);
        assert_eq!(kind(FlameNode::new("a", "read", 1.).category("Network")), Kind::Transfer);
        assert_eq!(kind(FlameNode::new("a", "read", 1.).category("gc")), Kind::Collect);
        assert_eq!(kind(FlameNode::new("a", "read", 1.).category("lock")), Kind::Wait);
        assert!(kind(FlameNode::new("a", "read", 1.).category("idle")).waits());
        // "ab" hashes to 97 * 31 + 98 = 3105, as in the browser.
        assert_eq!(kind(FlameNode::new("a", "ab", 1.)), Kind::Work(3105 % 6));
    }

    #[test]
    fn a_search_reads_names_and_categories() {
        let trace = trace();
        let stack = Stack::new(&trace, None);
        let found = |query: &str| stack.frames.iter().filter(|frame| frame.says(query)).count();
        assert_eq!((found("quer"), found("io"), found("nothing")), (1, 1, 0));
    }
}
