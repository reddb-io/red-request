//! ExplodedLayers: the web's `ExplodedLayers.svelte` and `exploded-layers.ts`: the layers of a
//! system as rounded isometric plates, one above the other, with their callouts.
use super::scene::{Face, Label, Mark, Scene, Shape, Stroke, Trail};
use super::visualization::{Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, tint, unique};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

/// A layer of the stack.
#[derive(Clone, Debug)]
pub struct ExplodedLayer {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    role: Option<SeriesRole>,
}

impl ExplodedLayer {
    /// Creates a layer.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), description: None, role: None }
    }

    /// Says what the layer does, under its name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Tints the layer with a series role. Omitted, the layers take the six roles in turn.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// Wraps a callout without squeezing its type or dropping its words.
fn wrap(text: &str, columns: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let length = word.chars().count();
        match lines.last_mut() {
            Some(line) if line.chars().count() + length < columns => {
                line.push(' ');
                line.push_str(word);
            }
            // A long identifier still fits its column.
            _ => {
                let word: Vec<char> = word.chars().collect();
                lines.extend(word.chunks(columns).map(|part| part.iter().collect::<String>()));
            }
        }
    }
    lines
}

/// The first `count` lines, the last one closed with an ellipsis when more follow. The data
/// table keeps the whole text.
fn fit(mut lines: Vec<String>, count: usize, columns: usize) -> Vec<String> {
    if lines.len() > count {
        lines.truncate(count);
        if let Some(last) = lines.last_mut() {
            *last = last.chars().take(columns - 1).chain(['…']).collect();
        }
    }
    lines
}

/// The plates' shared measures, fitted to the drawing.
struct Plates {
    centre: f32,
    half: f32,
    depth: f32,
    thickness: f32,
    first: f32,
    step: f32,
    corner: (f32, f32),
    label: f32,
    label_width: f32,
}

impl Plates {
    fn new(count: usize, width: f32, height: f32, unit: f32) -> Self {
        let drawing = width.min(height * 2.);
        // The callouts keep room for words beside a low stack.
        let callout = (drawing * 0.33).max((width - drawing * 0.67).min(240.));
        let offset = (width - drawing * 0.67 - callout) / 2.;
        let inset = (unit * 0.625).min(height * 0.05);
        let thickness = (unit * 0.5).min(height * 0.05);
        let gaps = count.saturating_sub(1) as f32;
        let half = (drawing * 0.26).min((height - inset * 2. - thickness) / (1. + gaps * 0.625));
        let depth = half * 0.5;
        let corner = (unit * 0.5).min(half * 0.08);
        let label = offset + drawing * 0.67;
        let alone = count < 2;
        Self {
            centre: offset + drawing * 0.32,
            half,
            depth,
            thickness,
            first: if alone { (height - thickness) / 2. } else { inset + depth },
            step: if alone { 0. } else { (height - inset * 2. - depth * 2. - thickness) / gaps },
            corner: (corner, corner * 0.5),
            label,
            label_width: callout - inset,
        }
    }

    /// The plate's left and right extremes: a rounded corner stops half its radius short.
    fn tips(&self) -> (f32, f32) {
        (self.centre - self.half + self.corner.0 / 2., self.centre + self.half - self.corner.0 / 2.)
    }

    /// The upper face. Every corner is tangent to the same projected rectangle.
    fn top(&self, cy: f32) -> Trail {
        let (cx, depth, (rx, ry)) = (self.centre, self.depth, self.corner);
        let (left, right) = (cx - self.half, cx + self.half);
        Trail::new(cx - rx, cy - depth + ry)
            .q(cx, cy - depth, cx + rx, cy - depth + ry)
            .l(right - rx, cy - ry)
            .q(right, cy, right - rx, cy + ry)
            .l(cx + rx, cy + depth - ry)
            .q(cx, cy + depth, cx - rx, cy + depth - ry)
            .l(left + rx, cy + ry)
            .q(left, cy, left + rx, cy - ry)
            .z()
    }

    /// The left and right halves of the rim, joined at the front corner's lowest point.
    fn sides(&self, cy: f32) -> (Trail, Trail) {
        let (cx, depth, high, (rx, ry)) = (self.centre, self.depth, self.thickness, self.corner);
        let (left, right) = (cx - self.half, cx + self.half);
        let (left_tip, right_tip) = self.tips();
        let front = cy + depth - ry / 2.;
        (
            Trail::new(left_tip, cy)
                .q(left_tip, cy + ry / 2., left + rx, cy + ry)
                .l(cx - rx, cy + depth - ry)
                .q(cx - rx / 2., front, cx, front)
                .v(front + high)
                .q(cx - rx / 2., front + high, cx - rx, cy + depth + high - ry)
                .l(left + rx, cy + high + ry)
                .q(left_tip, cy + high + ry / 2., left_tip, cy + high)
                .z(),
            Trail::new(cx, front)
                .q(cx + rx / 2., front, cx + rx, cy + depth - ry)
                .l(right - rx, cy + ry)
                .q(right_tip, cy + ry / 2., right_tip, cy)
                .v(cy + high)
                .q(right_tip, cy + high + ry / 2., right - rx, cy + high + ry)
                .l(cx + rx, cy + depth + high - ry)
                .q(cx + rx / 2., front + high, cx, front + high)
                .z(),
        )
    }

    /// The rim's outline.
    fn front(&self, cy: f32) -> Trail {
        let (cx, depth, high, (rx, ry)) = (self.centre, self.depth, self.thickness, self.corner);
        let (left, right) = (cx - self.half, cx + self.half);
        let (left_tip, right_tip) = self.tips();
        Trail::new(left_tip, cy)
            .q(left_tip, cy + ry / 2., left + rx, cy + ry)
            .l(cx - rx, cy + depth - ry)
            .q(cx, cy + depth, cx + rx, cy + depth - ry)
            .l(right - rx, cy + ry)
            .q(right_tip, cy + ry / 2., right_tip, cy)
            .v(cy + high)
            .q(right_tip, cy + high + ry / 2., right - rx, cy + high + ry)
            .l(cx + rx, cy + depth + high - ry)
            .q(cx, cy + depth + high, cx - rx, cy + depth + high - ry)
            .l(left + rx, cy + high + ry)
            .q(left_tip, cy + high + ry / 2., left_tip, cy + high)
            .z()
    }
}

/// The six roles the layers take in turn.
const ROLES: [SeriesRole; 6] =
    [SeriesRole::One, SeriesRole::Two, SeriesRole::Three, SeriesRole::Four, SeriesRole::Five, SeriesRole::Six];

/// The layers of a system pulled apart, as the web's ExplodedLayers.
#[derive(IntoElement)]
pub struct ExplodedLayers {
    frame: Frame,
    layers: Vec<ExplodedLayer>,
}

impl ExplodedLayers {
    /// Creates a stack; the first layer is on top.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        layers: impl IntoIterator<Item = ExplodedLayer>,
    ) -> Self {
        Self { frame: Frame::new(appearance, id, label), layers: layers.into_iter().collect() }
    }

    fn draw(layers: Vec<ExplodedLayer>, a: &Appearance) -> Result<Drawn, &'static str> {
        unique(layers.iter().map(|layer| &layer.id), "Each layer needs its own id.")?;
        let rows = layers
            .iter()
            .map(|layer| Row {
                id: layer.id.clone(),
                label: layer.label.clone(),
                value: layer.description.clone().unwrap_or_default(),
                description: layer.description.clone(),
            })
            .collect();

        let palette = a.palette();
        let (ink, muted, canvas) = (palette.ink.gpui(), palette.muted.gpui(), palette.canvas.gpui());
        let paints: Vec<_> = layers
            .iter()
            .enumerate()
            .map(|(index, layer)| a.series_color(layer.role.unwrap_or(ROLES[index % ROLES.len()])).gpui())
            .collect();
        let scene = move |stage: &Stage| {
            let plates = Plates::new(layers.len(), stage.width, stage.height, stage.unit);
            let level = |index: usize| plates.first + index as f32 * plates.step;
            let (left, right) = plates.tips();
            let mut ground = Vec::new();
            if layers.len() > 1 {
                let (from, to) = (level(0), level(layers.len() - 1));
                let guide = Stroke::new(tint(ink, canvas, 0.18), 1.).dashed(4., 5.);
                ground = vec![Shape::line((left, from), (left, to), guide), Shape::line((right, from), (right, to), guide)];
            }
            // The room a callout has before the next one starts.
            let room = if layers.len() > 1 { plates.step } else { f32::INFINITY };
            let columns = |character: f32, least: usize| (((plates.label_width - 28.) / character).max(0.) as usize).max(least);
            let (name_columns, description_columns) = (columns(7.5, 8), columns(6.5, 10));
            // From the bottom up, so each plate covers the one under it.
            let marks = layers.iter().zip(&paints).enumerate().rev().map(|(index, (layer, &paint))| {
                let cy = level(index);
                let active = stage.selected == layer.id;
                let shade = |amount: f32| tint(paint, canvas, amount);
                let (left_side, right_side) = plates.sides(cy);
                let edge = shade(0.55);
                let callout = cy + plates.thickness / 2.;
                let text = plates.label + 28.;
                let mut shapes = vec![
                    left_side.fill(shade(if active { 0.3 } else { 0.26 })),
                    right_side.fill(shade(if active { 0.4 } else { 0.36 })),
                    plates.front(cy).stroke(Stroke::new(edge, 1.).round()),
                    plates.top(cy).paint(
                        shade(if active { 0.14 } else { 0.06 }),
                        if active { Stroke::new(ink, 2.) } else { Stroke::new(edge, 1.25) },
                    ),
                    Shape::line((right + 8., callout), (plates.label - 16., callout), Stroke::new(tint(ink, canvas, 0.24), 1.)),
                    Shape::Circle { at: (right, callout), radius: 2.5, fill: Some(muted), stroke: None },
                    Shape::Text(Label::new(format!("{:02}", index + 1), (plates.label, cy - 2.), muted).code()),
                ];
                let title = fit(wrap(&layer.label, name_columns), ((room / 18.) as usize).max(1), name_columns);
                let under = cy + 20. + title.len().saturating_sub(1) as f32 * 18.;
                let lines = ((room - 5. - title.len() as f32 * 18.) / 17.).max(0.) as usize;
                shapes.extend(title.into_iter().enumerate().map(|(line, words)| {
                    Shape::Text(Label::new(words, (text, cy - 2. + line as f32 * 18.), ink).face(Face::Label))
                }));
                let description = layer.description.clone().unwrap_or_default();
                let words = fit(wrap(&description, description_columns), lines, description_columns);
                shapes.extend(words.into_iter().enumerate().map(|(line, words)| {
                    Shape::Text(Label::new(words, (text, under + line as f32 * 17.), muted))
                }));
                Mark::new(layer.id.clone(), format!("{}: {description}", layer.label), shapes)
            });
            Scene { ground, marks: marks.collect(), ..Default::default() }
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

impl RenderOnce for ExplodedLayers {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = Self::draw(self.layers, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callouts_wrap_between_words_and_split_only_long_ones() {
        assert_eq!(wrap("Reads and writes every page", 12), ["Reads and", "writes every", "page"]);
        assert_eq!(wrap("a_very_long_identifier", 10), ["a_very_lon", "g_identifi", "er"]);
        assert!(wrap("", 10).is_empty());
        assert_eq!(fit(wrap("Reads and writes every page", 12), 2, 12), ["Reads and", "writes ever…"]);
        assert!(fit(wrap("Reads", 12), 0, 12).is_empty());
    }

    #[test]
    fn the_plates_fill_the_height_without_leaving_it() {
        let plates = Plates::new(4, 900., 480., 36.);
        let last = plates.first + 3. * plates.step + plates.depth + plates.thickness;
        assert!(plates.first - plates.depth >= 0. && last <= 480.);
        assert!(plates.step > 0.);
    }
}
