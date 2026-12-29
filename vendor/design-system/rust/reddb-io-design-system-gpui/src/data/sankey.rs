//! Sankey: the web's `Sankey.svelte` and `sankey.ts`: weighted flows between stages.
use super::chart_paint::Anchor;
use super::plot::format_number;
use super::sankey_layout::{Layout, circular};
use super::scene::{Label, Mark, Scene, Shape, Step, Stroke};
use super::visualization::{Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, unique};
use crate::{Appearance, Color, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

/// A stage of the flow.
#[derive(Clone, Debug)]
pub struct SankeyNode {
    id: SharedString,
    label: SharedString,
    role: Option<SeriesRole>,
}

impl SankeyNode {
    /// Creates a stage; links name it by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), role: None }
    }

    /// Paints the stage and what leaves it in a series role. Omitted, the automatic palette.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// A weighted flow between two stages.
#[derive(Clone, Debug)]
pub struct SankeyLink {
    id: SharedString,
    label: SharedString,
    source: SharedString,
    target: SharedString,
    value: f64,
    role: Option<SeriesRole>,
}

impl SankeyLink {
    /// Creates a flow from the stage `source` to the stage `target`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
        value: f64,
    ) -> Self {
        Self { id: id.into(), label: label.into(), source: source.into(), target: target.into(), value, role: None }
    }

    /// Paints the flow in a series role. Omitted, it takes its source's colour.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

type Format = Rc<dyn Fn(f64) -> SharedString>;

/// Weighted flows between stages, as the web's Sankey.
#[derive(IntoElement)]
pub struct Sankey {
    frame: Frame,
    nodes: Vec<SankeyNode>,
    links: Vec<SankeyLink>,
    format: Format,
}

impl Sankey {
    /// Creates a flow. It cannot return to a stage it left: draw a retry as its own stage.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        nodes: impl IntoIterator<Item = SankeyNode>,
        links: impl IntoIterator<Item = SankeyLink>,
    ) -> Self {
        Self {
            frame: Frame::new(appearance, id, label),
            nodes: nodes.into_iter().collect(),
            links: links.into_iter().collect(),
            format: Rc::new(|value| format_number(value).into()),
        }
    }

    /// Formats the weights, with their unit.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    fn draw(nodes: Vec<SankeyNode>, links: Vec<SankeyLink>, format: Format, a: &Appearance) -> Result<Drawn, &'static str> {
        unique(nodes.iter().map(|node| &node.id), "Each stage needs its own id.")?;
        unique(links.iter().map(|link| &link.id), "Each flow needs its own id.")?;
        let place = |id: &SharedString| nodes.iter().position(|node| node.id == *id).ok_or("A flow names a stage that is not there.");
        let ends = links.iter().map(|link| Ok::<_, &'static str>((place(&link.source)?, place(&link.target)?))).collect::<Result<Vec<_>, _>>()?;
        if links.iter().any(|link| !link.value.is_finite() || link.value < 0.) {
            return Err("A flow's weight cannot be negative.");
        }
        let flows: Vec<_> = links.iter().zip(&ends).map(|(link, &(source, target))| (source, target, link.value)).collect();
        if circular(nodes.len(), &flows) {
            return Err("A flow cannot return to a stage it left.");
        }
        let ids: Vec<&str> = nodes.iter().map(|node| node.id.as_ref()).collect();
        let (positions, count) = super::charts::automatic_chart_positions(&ids);
        let paints: Vec<Color> = nodes
            .iter()
            .zip(positions)
            .map(|(node, position)| node.role.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role)))
            .collect();

        // What is drawn: the flows with a weight, and the stages they join.
        let shown: Vec<usize> = (0..links.len()).filter(|&link| links[link].value > 0.).collect();
        let used: Vec<usize> =
            (0..nodes.len()).filter(|node| shown.iter().any(|&link| ends[link].0 == *node || ends[link].1 == *node)).collect();
        let at = |node: usize| used.iter().position(|other| *other == node).unwrap_or(0);
        let drawn: Vec<_> = shown.iter().map(|&link| (at(ends[link].0), at(ends[link].1), links[link].value)).collect();
        let through = |node: usize| {
            let sum = |end: fn(&(usize, usize)) -> usize| {
                shown.iter().filter(|&&link| end(&ends[link]) == node).map(|&link| links[link].value).sum::<f64>()
            };
            sum(|ends| ends.0).max(sum(|ends| ends.1))
        };
        let mut rows: Vec<Row> = links
            .iter()
            .zip(&ends)
            .map(|(link, &(source, target))| Row {
                id: link.id.clone(),
                label: link.label.clone(),
                value: format(link.value),
                description: Some(format!("{} to {}", nodes[source].label, nodes[target].label).into()),
            })
            .collect();
        rows.extend(used.iter().map(|&node| Row {
            id: nodes[node].id.clone(),
            label: nodes[node].label.clone(),
            value: format(through(node)),
            description: None,
        }));

        let palette = a.palette();
        let (ink, muted) = (palette.ink.gpui(), palette.muted.gpui());
        let flow_paints: Vec<Color> =
            links.iter().zip(&ends).map(|(link, &(source, _))| link.role.map_or(paints[source], |role| a.series_color(role))).collect();
        let scene = move |stage: &Stage| {
            if drawn.is_empty() {
                return Scene::default();
            }
            // The names stand in the side gutters.
            let (left, top) = (100., if stage.height < 160. { 10. } else { 24. });
            let layout = Layout::new(used.len(), &drawn, stage.width as f64 - 200., (stage.height - top * 2.) as f64);
            let point = |x: f64, y: f64| (x as f32 + left, y as f32 + top);
            let mut marks: Vec<Mark> = Vec::new();
            for (place, &index) in layout.links.iter().zip(&shown) {
                let link = &links[index];
                let (x0, x1) = (layout.nodes[place.source].x1, layout.nodes[place.target].x0);
                let middle = (x0 + x1) / 2.;
                let from = point(x0, place.y0);
                let steps = vec![
                    Step::Move(from.0, from.1),
                    Step::Cubic(point(middle, place.y0), point(middle, place.y1), point(x1, place.y1)),
                ];
                let paint = flow_paints[index].gpui().opacity(if stage.selected == link.id { 0.8 } else { 0.25 });
                let stroke = Stroke::new(paint, (place.width as f32).max(1.));
                marks.push(Mark::new(
                    link.id.clone(),
                    format!("{}: {}", link.label, format(link.value)),
                    vec![Shape::Reach { steps: steps.clone(), width: 24. }, Shape::Path { steps, fill: None, stroke: Some(stroke) }],
                ));
            }
            for ((place, lines), &index) in layout.nodes.iter().zip(layout.lines()).zip(&used) {
                let node = &nodes[index];
                let first = place.x0 < 1.;
                let (x, anchor) = if first { (place.x0 - 10., Anchor::End) } else { (place.x1 + 10., Anchor::Start) };
                let middle = (place.y0 + place.y1) / 2.;
                let value = format(place.value);
                let label = format!("{}: {value}", node.label);
                let mut shapes = vec![Shape::Rect {
                    at: point(place.x0, place.y0),
                    size: ((place.x1 - place.x0) as f32, (place.y1 - place.y0) as f32),
                    radius: 2.,
                    fill: Some(paints[index].gpui()),
                    stroke: None,
                }];
                if lines > 0 {
                    let y = middle + if lines == 2 { -3. } else { 4. };
                    shapes.push(Shape::Text(Label::new(short(&node.label, 15), point(x, y), ink).anchor(anchor)));
                }
                if lines == 2 {
                    shapes.push(Shape::Text(Label::new(value, point(x, middle + 13.), muted).anchor(anchor).code()));
                }
                marks.push(Mark::new(node.id.clone(), label, shapes));
            }
            Scene { ground: Vec::new(), marks, ..Default::default() }
        };
        Ok(Drawn { scene: Rc::new(scene), rows, legend: Vec::new() })
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.frame.width = Some(width);
        self
    }

    /// The drawing's exact height. Omitted, the size's.
    pub fn height(mut self, height: Pixels) -> Self {
        self.frame.height = Some(height);
        self
    }

    /// The drawing's height in md controls, relative to Density; `Lg` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.frame.size = size;
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key, the legend or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.frame.detail_href = Some(href.into());
        self
    }
}

impl RenderOnce for Sankey {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = Self::draw(self.nodes, self.links, self.format, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}
