//! MatrixHeatmap: the web's `MatrixHeatmap.svelte` and `matrix-heatmap.ts`: how much there is
//! where each row meets each column.
use super::chart_paint::Anchor;
use super::plot::format_number;
use super::scatter::domain;
use super::scene::{Label, Mark, Scene, Shape, Stroke};
use super::visualization::{CODE_CHARACTER, Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::collections::HashMap;
use std::rc::Rc;

/// A row or a column of a [`MatrixHeatmap`].
#[derive(Clone, Debug)]
pub struct MatrixAxis {
    id: SharedString,
    label: SharedString,
}

impl MatrixAxis {
    /// Creates a row or a column; cells name it by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into() }
    }
}

/// What a [`MatrixHeatmap`] reads where a row meets a column.
#[derive(Clone, Debug)]
pub struct MatrixCell {
    id: SharedString,
    label: SharedString,
    row: SharedString,
    column: SharedString,
    value: Option<f64>,
    role: SeriesRole,
    description: Option<SharedString>,
}

impl MatrixCell {
    /// Creates a cell. `None` is a reading that is not available, which is not zero.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        row: impl Into<SharedString>,
        column: impl Into<SharedString>,
        value: impl Into<Option<f64>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            row: row.into(),
            column: column.into(),
            value: value.into(),
            role: SeriesRole::One,
            description: None,
        }
    }

    /// The Series Role the cell is tinted in.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }

    /// Says more in the data table.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// `matrixHeight`: the size's own height, or what a line of text in every row needs. The column
/// names stand above the cells and the scale below.
fn matrix_height(rows: usize, size: VisualizationSize, unit: f32) -> f32 {
    (size.rows() * unit).max(54. + rows.max(1) as f32 * size.row(unit))
}

/// `matrixRoom`: where the cells stand in a drawing, and how many characters the names have
/// room for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Room {
    left: f32,
    cell: f32,
    row: f32,
    /// Narrow columns name every second or third of them.
    every: usize,
    row_name: usize,
    column_name: usize,
}

fn matrix_room(rows: &[MatrixAxis], columns: &[MatrixAxis], width: f32, height: f32) -> Room {
    let characters = |axis: &MatrixAxis| axis.label.chars().count();
    let left = rows.iter().map(|row| characters(row) as f32 * CODE_CHARACTER + 14.).fold(64., f32::max).min(width * 0.24);
    let cell = (width - left - 8.) / columns.len().max(1) as f32;
    let row = (height - 54.) / rows.len().max(1) as f32;
    // Four characters still tell one column from the next.
    let needed = columns.iter().map(characters).max().unwrap_or(0).clamp(1, 4);
    let every = ((needed as f32 * CODE_CHARACTER + 6.) / cell).ceil().max(1.);
    Room {
        left,
        cell,
        row,
        every: every as usize,
        row_name: ((left - 12.) / CODE_CHARACTER) as usize,
        column_name: needed.max(((cell * every - 6.) / CODE_CHARACTER) as usize),
    }
}

/// `matrixFits`: whether a cell's value fits inside it. The tooltip and the table always have it.
fn matrix_fits(text: &str, cell: f32, row: f32) -> bool {
    row >= 16. && text.chars().count() as f32 * CODE_CHARACTER <= cell - 4.
}

type Format = Rc<dyn Fn(f64) -> SharedString>;

/// Intensity where each row meets each column: failures by service and hour, or load by shard
/// and node.
#[derive(IntoElement)]
pub struct MatrixHeatmap {
    frame: Frame,
    rows: Vec<MatrixAxis>,
    columns: Vec<MatrixAxis>,
    data: Vec<MatrixCell>,
    value_domain: Option<(f64, f64)>,
    format: Format,
}

impl MatrixHeatmap {
    /// Creates a matrix. A cell nobody gives is drawn as not available.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        row_axis: impl IntoIterator<Item = MatrixAxis>,
        column_axis: impl IntoIterator<Item = MatrixAxis>,
        data: impl IntoIterator<Item = MatrixCell>,
    ) -> Self {
        Self {
            frame: Frame::new(appearance, id, label),
            rows: row_axis.into_iter().collect(),
            columns: column_axis.into_iter().collect(),
            data: data.into_iter().collect(),
            value_domain: None,
            format: Rc::new(|value| format_number(value).into()),
        }
    }

    /// Fixes the values the lightest and the strongest tint stand for, so two matrices compare.
    /// Omitted, zero and the readings'.
    pub fn value_domain(mut self, low: f64, high: f64) -> Self {
        self.value_domain = Some((low, high));
        self
    }

    /// Formats the values, with their unit.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The drawing's height in md controls, relative to Density: `Xs` four rows, `Sm` six, `Md`
    /// ten, `Lg` (default) fourteen and `Xl` twenty, or what a line of text in every row needs;
    /// past twenty it scrolls.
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

    fn draw(self_rows: Vec<MatrixAxis>, columns: Vec<MatrixAxis>, data: Vec<MatrixCell>, explicit: Option<(f64, f64)>, format: Format, a: &Appearance) -> Result<Drawn, &'static str> {
        let rows = self_rows;
        unique(rows.iter().map(|row| &row.id), "Each row needs its own id.")?;
        unique(columns.iter().map(|column| &column.id), "Each column needs its own id.")?;
        unique(data.iter().map(|cell| &cell.id), "Each cell needs its own id.")?;
        let mut at: HashMap<(usize, usize), usize> = HashMap::new();
        for (index, cell) in data.iter().enumerate() {
            let row = rows.iter().position(|row| row.id == cell.row).ok_or("A cell names a row that is not there.")?;
            let column = columns.iter().position(|column| column.id == cell.column).ok_or("A cell names a column that is not there.")?;
            if at.insert((row, column), index).is_some() {
                return Err("Two cells stand in the same place.");
            }
            if cell.value.is_some_and(|value| !value.is_finite()) {
                return Err("A cell's value must be finite.");
            }
        }
        let (low, high) = domain([0.].into_iter().chain(data.iter().filter_map(|cell| cell.value)), explicit)?;
        let table = data
            .iter()
            .map(|cell| Row {
                id: cell.id.clone(),
                label: cell.label.clone(),
                value: cell.value.map_or_else(|| "Unavailable".into(), |value| format(value)),
                description: cell.description.clone(),
            })
            .collect();
        let palette = a.palette();
        let (ink, muted, canvas, line) =
            (palette.ink.gpui(), palette.muted.gpui(), palette.canvas.gpui(), palette.border_muted().gpui());
        let paints: Vec<_> = data.iter().map(|cell| a.series_color(cell.role).gpui()).collect();
        let legend = format!("{} to {} · intensity", format(low), format(high));

        let scene = move |stage: &Stage| {
            let (w, h) = (stage.width, stage.height);
            let room = matrix_room(&rows, &columns, w, h);
            let Room { left, cell: cw, row: ch, .. } = room;
            let mut ground: Vec<Shape> = columns
                .iter()
                .enumerate()
                .step_by(room.every)
                .map(|(index, column)| {
                    let at = (left + (index as f32 + 0.5) * cw, 18.);
                    Shape::Text(Label::new(short(&column.label, room.column_name), at, muted).anchor(Anchor::Middle).code())
                })
                .collect();
            ground.push(Shape::Text(Label::new(legend.clone(), (left, h - 4.), muted)));
            let mut marks = Vec::with_capacity(rows.len() * columns.len());
            for (i, row) in rows.iter().enumerate() {
                let middle = 32. + (i as f32 + 0.5) * ch;
                let name = Label::new(short(&row.label, room.row_name), (left - 12., middle), muted);
                ground.push(Shape::Text(name.anchor(Anchor::End).middle().code()));
                for (j, column) in columns.iter().enumerate() {
                    let index = at.get(&(i, j)).copied();
                    let cell = index.map(|index| &data[index]);
                    let value = cell.and_then(|cell| cell.value);
                    let id = cell.map_or_else(|| format!("[\"{}\",\"{}\"]", row.id, column.id).into(), |cell| cell.id.clone());
                    let reading = value.map_or_else(|| "—".into(), |value| format(value));
                    let said = if value.is_some() { reading.as_ref() } else { "Unavailable" };
                    let said = format!("{} / {}: {said}", row.label, column.label);
                    let fill = value.zip(index).map(|(value, index)| {
                        let intensity = ((value - low) / (high - low)).clamp(0., 1.) as f32;
                        tint(paints[index], canvas, 0.08 + intensity * 0.48)
                    });
                    let edge = Stroke::new(if cell.is_some() && stage.selected == id { ink } else { line }, 1.);
                    let mut shapes = vec![Shape::Rect {
                        at: (left + j as f32 * cw + 2., 32. + i as f32 * ch + 2.),
                        size: ((cw - 4.).max(0.), (ch - 4.).max(0.)),
                        radius: 0.,
                        fill,
                        stroke: Some(if value.is_some() { edge } else { edge.dashed(3., 3.) }),
                    }];
                    if matrix_fits(&reading, cw, ch) {
                        let at = (left + (j as f32 + 0.5) * cw, middle);
                        shapes.push(Shape::Text(Label::new(reading, at, ink).anchor(Anchor::Middle).middle().code()));
                    }
                    marks.push(Mark::new(id, said, shapes).fixed(cell.is_none()));
                }
            }
            Scene { ground, marks, ..Default::default() }
        };
        Ok(Drawn { scene: Rc::new(scene), rows: table, legend: Vec::new() })
    }
}

impl RenderOnce for MatrixHeatmap {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (rows, size) = (self.rows.len(), self.frame.size);
        // A height the caller sets is the drawing's own; without one the rows have their say.
        if self.frame.height.is_none() {
            self.frame.content_height = Some(Rc::new(move |_, unit| matrix_height(rows, size, unit)));
        }
        let drawn = Self::draw(self.rows, self.columns, self.data, self.value_domain, self.format, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axes(names: &[&'static str]) -> Vec<MatrixAxis> {
        names.iter().map(|name| MatrixAxis::new(*name, *name)).collect()
    }

    /// The web's numbers: `chart-sizes.test.ts`.
    #[test]
    fn every_row_has_a_line_of_text_and_every_name_its_room() {
        assert_eq!(matrix_height(4, VisualizationSize::Lg, 28.), 392.);
        assert!((matrix_height(4, VisualizationSize::Xs, 28.) - 142.2).abs() < 0.01);
        assert_eq!(matrix_height(0, VisualizationSize::Xs, 28.), 112.);
        let hours: Vec<MatrixAxis> = (0..24).map(|hour| MatrixAxis::new(format!("{hour:02}"), format!("{hour:02}"))).collect();
        let room = matrix_room(&axes(&["API gateway", "Query engine"]), &hours, 480., 142.);
        assert!((room.left - 101.6).abs() < 0.01);
        assert_eq!((room.every, room.row_name, room.column_name), (2, 12, 3));
        let wide = matrix_room(&axes(&["A"]), &axes(&["10:00", "11:00"]), 480., 142.);
        assert_eq!((wide.left, wide.every), (64., 1));
        assert!(matrix_fits("9.2", 48., 22.) && !matrix_fits("1,420", 30., 22.) && !matrix_fits("0", 48., 14.));
    }

    #[test]
    fn two_readings_never_share_a_place() {
        let read = |cells: Vec<MatrixCell>| {
            let a = super::super::visualization::test_appearance();
            MatrixHeatmap::draw(axes(&["a"]), axes(&["x", "y"]), cells, None, Rc::new(|value| value.to_string().into()), &a).map(|drawn| drawn.rows.len())
        };
        let cell = |id: &'static str, column: &'static str| MatrixCell::new(id, id, "a", column, 1.);
        assert_eq!(read(vec![cell("1", "x"), cell("2", "y")]), Ok(2));
        assert!(read(vec![cell("1", "x"), cell("2", "x")]).is_err());
        assert!(read(vec![cell("1", "z")]).is_err());
        assert!(read(vec![MatrixCell::new("1", "1", "a", "x", f64::NAN)]).is_err());
    }
}
