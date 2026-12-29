//! Treemap: the web's `Treemap.svelte` and `treemap.ts`: how a whole divides, each part as large
//! as its value.
use super::charts::automatic_chart_positions;
use super::plot::format_number;
use super::scene::{Label, Mark, Scene, Shape, Stroke};
use super::visualization::{
    CAPTION_CHARACTER, CODE_CHARACTER, Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique,
};
use crate::{Appearance, Color, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::collections::HashMap;
use std::rc::Rc;

/// A part of a [`Treemap`]: a leaf with a value, or a group of other parts.
#[derive(Clone, Debug)]
pub struct TreemapNode {
    id: SharedString,
    label: SharedString,
    value: f64,
    children: Vec<TreemapNode>,
    role: Option<SeriesRole>,
    description: Option<SharedString>,
}

impl TreemapNode {
    /// Creates a part worth nothing yet: give it a [`value`](Self::value) or
    /// [`children`](Self::children).
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), value: 0., children: Vec::new(), role: None, description: None }
    }

    /// What the part is worth. A group is worth its parts, whatever its own value.
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// Divides the part.
    pub fn children(mut self, children: impl IntoIterator<Item = TreemapNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// Tints the part in a series role. Omitted, the automatic palette.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Says more in the data table.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    fn worth(&self) -> f64 {
        if self.children.is_empty() { self.value } else { self.children.iter().map(Self::worth).sum() }
    }

    fn every<'a>(&'a self, into: &mut Vec<&'a TreemapNode>) {
        into.push(self);
        self.children.iter().for_each(|child| child.every(into));
    }
}

/// A part in d3's order, a parent before its children and the largest first.
#[derive(Clone, Debug)]
struct Part {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    value: f64,
    depth: usize,
    children: std::ops::Range<usize>,
}

/// `hierarchy(…).sum(…).sort(…).descendants()`: breadth first.
fn parts(root: &TreemapNode) -> Vec<Part> {
    let mut nodes = vec![(root, 0)];
    let mut parts = Vec::new();
    while let Some(&(node, depth)) = nodes.get(parts.len()) {
        let mut children: Vec<_> = node.children.iter().map(|child| (child, child.worth())).collect();
        children.sort_by(|(a, x), (b, y)| y.total_cmp(x).then_with(|| a.id.cmp(&b.id)));
        let first = nodes.len();
        nodes.extend(children.into_iter().map(|(child, _)| (child, depth + 1)));
        parts.push(Part {
            id: node.id.clone(),
            label: node.label.clone(),
            description: node.description.clone(),
            value: node.worth(),
            depth,
            children: first..nodes.len(),
        });
    }
    parts
}

/// Left, top, right and bottom.
type Tile = [f64; 4];

/// d3's squarified treemap with the web's paddings: four pixels between parts, and a line of
/// text over the ones a group holds.
fn tiles(parts: &[Part], width: f64, height: f64) -> Vec<Tile> {
    const BETWEEN: f64 = 4.;
    let mut tiles = vec![[0.; 4]; parts.len()];
    if let Some(root) = tiles.first_mut() {
        *root = [0., 0., width, height];
    }
    let settle = |[mut x0, mut y0, mut x1, mut y1]: Tile| {
        if x1 < x0 {
            x0 = (x0 + x1) / 2.;
            x1 = x0;
        }
        if y1 < y0 {
            y0 = (y0 + y1) / 2.;
            y1 = y0;
        }
        [x0, y0, x1, y1]
    };
    for (index, part) in parts.iter().enumerate() {
        let half = if part.depth == 0 { 0. } else { BETWEEN / 2. };
        let [x0, y0, x1, y1] = tiles[index];
        let tile = settle([x0 + half, y0 + half, x1 - half, y1 - half]);
        tiles[index] = tile;
        if part.children.is_empty() {
            continue;
        }
        let heading = if part.depth == 0 { 0. } else { 28. };
        let half = BETWEEN / 2.;
        let [x0, y0, x1, y1] = tile;
        let inside = settle([x0 - half, y0 + heading - half, x1 + half, y1 + half]);
        let values: Vec<f64> = parts[part.children.clone()].iter().map(|child| child.value).collect();
        for (child, tile) in part.children.clone().zip(squarify(&values, part.value, inside)) {
            tiles[child] = tile;
        }
    }
    tiles
}

/// d3's `treemapSquarify`: rows as close to the golden ratio as the values allow.
fn squarify(values: &[f64], total: f64, [mut x0, mut y0, x1, y1]: Tile) -> Vec<Tile> {
    let ratio = (1. + 5f64.sqrt()) / 2.;
    // As JavaScript's, a comparison with NaN carries it.
    let max = |a: f64, b: f64| if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) };
    let mut left = total;
    let mut tiles = Vec::with_capacity(values.len());
    let mut first = 0;
    while first < values.len() {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let mut next = first;
        let mut sum = 0.;
        while next < values.len() && sum == 0. {
            sum = values[next];
            next += 1;
        }
        let (mut least, mut most) = (sum, sum);
        let alpha = max(dy / dx, dx / dy) / (left * ratio);
        let beta = sum * sum * alpha;
        let mut best = max(most / beta, beta / least);
        while next < values.len() {
            let value = values[next];
            sum += value;
            (least, most) = (least.min(value), most.max(value));
            let beta = sum * sum * alpha;
            let worst = max(most / beta, beta / least);
            if worst > best {
                sum -= value;
                break;
            }
            best = worst;
            next += 1;
        }
        let row = &values[first..next];
        if dx < dy {
            let bottom = if left != 0. { y0 + dy * sum / left } else { y1 };
            let scale = if sum != 0. { dx / sum } else { 0. };
            let mut x = x0;
            for value in row {
                tiles.push([x, y0, x + value * scale, bottom]);
                x += value * scale;
            }
            y0 = if left != 0. { bottom } else { y0 };
        } else {
            let right = if left != 0. { x0 + dx * sum / left } else { x1 };
            let scale = if sum != 0. { dy / sum } else { 0. };
            let mut y = y0;
            for value in row {
                tiles.push([x0, y, right, y + value * scale]);
                y += value * scale;
            }
            x0 = if left != 0. { right } else { x0 };
        }
        left -= sum;
        first = next;
    }
    tiles
}

/// `treemapText`: what a tile says. Its name, cut when four characters or more fit, and its
/// value when there is room under the name.
fn tile_text(label: &str, value: &str, width: f32, height: f32, group: bool) -> (Option<String>, bool) {
    let room = ((width - 14.) / CAPTION_CHARACTER).floor().max(0.) as usize;
    let named = height > 25. && (room >= 4 || room >= label.chars().count());
    let valued = named && !group && height > 55. && value.chars().count() as f32 * CODE_CHARACTER <= width - 14.;
    (named.then(|| short(label, room)), valued)
}

type Format = Rc<dyn Fn(f64) -> SharedString>;

/// How a whole divides: storage by table, or cost by service.
#[derive(IntoElement)]
pub struct Treemap {
    frame: Frame,
    data: TreemapNode,
    root: Option<SharedString>,
    format: Format,
}

impl Treemap {
    /// Creates a map of `data` and everything inside it.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>, data: TreemapNode) -> Self {
        Self {
            frame: Frame::new(appearance, id, label),
            data,
            root: None,
            format: Rc::new(|value| format_number(value).into()),
        }
    }

    /// Shows one part and what is inside it, for the application to drill down.
    pub fn root_id(mut self, id: impl Into<SharedString>) -> Self {
        self.root = Some(id.into());
        self
    }

    /// Formats the values, with their unit.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The drawing's height in md controls, relative to Density: `Xs` four rows, `Sm` six, `Md`
    /// ten, `Lg` (default) fourteen and `Xl` twenty.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.frame.size = size;
        self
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

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key or the data table selects.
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

    fn draw(data: &TreemapNode, root: Option<SharedString>, format: Format, a: &Appearance) -> Result<Drawn, &'static str> {
        let mut all = Vec::new();
        data.every(&mut all);
        unique(all.iter().map(|node| &node.id), "Each part needs its own id.")?;
        if all.iter().any(|node| !node.value.is_finite() || node.value < 0.) {
            return Err("A part cannot be worth less than nothing.");
        }
        // A part keeps its colour while the application drills down.
        let leaves: Vec<_> = all.iter().filter(|node| node.children.is_empty()).collect();
        let ids: Vec<&str> = leaves.iter().map(|node| node.id.as_ref()).collect();
        let (positions, count) = automatic_chart_positions(&ids);
        let paints: HashMap<SharedString, Color> = leaves
            .iter()
            .zip(positions)
            .map(|(node, position)| {
                (node.id.clone(), node.role.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role)))
            })
            .collect();
        let shown = root.and_then(|id| all.iter().copied().find(|node| node.id == id)).unwrap_or(data);
        let parts = parts(shown);
        let readings: Vec<SharedString> = parts.iter().map(|part| format(part.value)).collect();
        let table = parts
            .iter()
            .zip(&readings)
            .map(|(part, value)| Row {
                id: part.id.clone(),
                label: part.label.clone(),
                value: value.clone(),
                description: part.description.clone(),
            })
            .collect();
        let palette = a.palette();
        let (ink, muted, canvas, line) =
            (palette.ink.gpui(), palette.muted.gpui(), palette.canvas.gpui(), palette.border_muted().gpui());

        let scene = move |stage: &Stage| {
            if parts[0].value <= 0. {
                return Scene::default();
            }
            let tiles = tiles(&parts, stage.width.max(1.).into(), stage.height.max(1.).into());
            let marks = parts.iter().zip(&readings).zip(tiles).filter(|((part, _), _)| part.depth > 0 || part.children.is_empty());
            let marks = marks.map(|((part, reading), tile)| {
                let [x0, y0, x1, y1] = tile.map(|edge| edge as f32);
                let (group, selected) = (!part.children.is_empty(), stage.selected == part.id);
                let paint = paints.get(&part.id).filter(|_| !group);
                let mut shapes = vec![Shape::Rect {
                    at: (x0, y0),
                    size: (x1 - x0, y1 - y0),
                    radius: 0.,
                    fill: paint.map(|paint| tint(paint.gpui(), canvas, if selected { 0.36 } else { 0.14 })),
                    stroke: Some(if selected { Stroke::new(ink, 2.) } else { Stroke::new(line, 1.) }),
                }];
                let (name, valued) = tile_text(&part.label, reading, x1 - x0, y1 - y0, group);
                shapes.extend(name.map(|name| Shape::Text(Label::new(name, (x0 + 8., y0 + 18.), ink))));
                if valued {
                    shapes.push(Shape::Text(Label::new(reading.clone(), (x0 + 8., y0 + 38.), muted).code()));
                }
                Mark::new(part.id.clone(), format!("{}: {reading}", part.label), shapes)
            });
            Scene { marks: marks.collect(), ..Default::default() }
        };
        Ok(Drawn { scene: Rc::new(scene), rows: table, legend: Vec::new() })
    }
}

impl RenderOnce for Treemap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = Self::draw(&self.data, self.root, self.format, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cost() -> TreemapNode {
        let leaf = |id: &'static str, value| TreemapNode::new(id, id).value(value);
        TreemapNode::new("cost", "Cost").children([
            TreemapNode::new("query", "Query").value(1.).children([leaf("primary", 5200.), leaf("replicas", 2100.)]),
            leaf("storage", 1600.),
            TreemapNode::new("ingestion", "Ingestion").children([leaf("queue", 900.), leaf("workers", 1800.)]),
        ])
    }

    /// The edges d3-hierarchy gives the same tree at 480 by 280: `chart-sizes.test.ts`.
    #[test]
    fn the_tiles_are_d3s() {
        let parts = parts(&cost());
        let order: Vec<_> = parts.iter().map(|part| (part.id.to_string(), part.value)).collect();
        let part = |id: &str, value| (id.to_owned(), value);
        assert_eq!(
            order,
            [
                part("cost", 11600.),
                part("query", 7300.),
                part("ingestion", 2700.),
                part("storage", 1600.),
                part("primary", 5200.),
                part("replicas", 2100.),
                part("workers", 1800.),
                part("queue", 900.),
            ]
        );
        let near = |tile: Tile, edges: Tile| tile.iter().zip(edges).all(|(a, b)| (a - b).abs() < 0.01);
        let tiles = tiles(&parts, 480., 280.);
        for (index, edges) in [
            [0., 0., 480., 280.],
            [0., 0., 300.586, 280.],
            [304.586, 0., 480., 174.326],
            [304.586, 178.326, 480., 280.],
            [0., 28., 212.966, 280.],
            [216.966, 28., 300.586, 280.],
            [304.586, 28., 420.195, 174.326],
            [424.195, 28., 480., 174.326],
        ].into_iter().enumerate() {
            assert!(near(tiles[index], edges), "{}: {:?} is not {edges:?}", parts[index].id, tiles[index]);
        }
    }

    #[test]
    fn a_part_worth_nothing_still_has_a_place() {
        let empty = TreemapNode::new("all", "All").children([
            TreemapNode::new("a", "A").children([TreemapNode::new("b", "B"), TreemapNode::new("c", "C")]),
            TreemapNode::new("d", "D").value(4.),
        ]);
        let parts = parts(&empty);
        assert!(tiles(&parts, 400., 200.).iter().flatten().all(|edge| edge.is_finite()));
    }

    /// The web's numbers: `chart-sizes.test.ts`.
    #[test]
    fn a_narrow_tile_keeps_the_start_of_its_name() {
        assert_eq!(tile_text("Storage", "1,600", 48., 120., false), (Some("Stor…".into()), false));
        assert_eq!(tile_text("Storage", "1,600", 66., 120., false), (Some("Storage".into()), true));
        assert_eq!(tile_text("Storage", "1,600", 30., 120., false), (None, false));
        assert_eq!(tile_text("Query", "7,300", 200., 120., true), (Some("Query".into()), false));
    }
}
