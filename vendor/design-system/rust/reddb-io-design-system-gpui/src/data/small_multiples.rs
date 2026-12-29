//! SmallMultiples: one small plot per series on a shared scale, the web's
//! `SmallMultiples.svelte`.
use super::chart_paint::paint_rule;
use super::dense_frame::{
    DenseChartSize, Format, Pointer, TILE_ROWS, TILE_WIDTHS, figure, formatter, name, nearest, paint_dot, reading_card,
    series_paint, signed_percent,
};
use super::plot::{ChartCurve, paint_trace};
use super::viewers::state_grid_columns;
use super::viz_sync::{Choose, Linked, VizSyncStore};
use super::{VizTooltip, VizTooltipRow};
use crate::base::parts::{line_base, measured, own_width, quiet, text_base};
use crate::viz_core::{CompactUnit, finite_domain, project};
use crate::{Appearance, Color, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, canvas, div, point, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// The marks' inset from the sides of their plot, and from its top and foot.
const PAD_X: f32 = 4.;
const PAD_Y: f32 = 6.;

#[derive(Clone, Debug, Default)]
pub struct SmallMultipleSeries {
    pub id: SharedString,
    pub label: SharedString,
    pub values: Vec<f64>,
    /// A line under the name, which also names the value in the reading.
    pub subtitle: Option<SharedString>,
    /// What each value is called in the reading, such as its time. Its position without one.
    pub labels: Vec<SharedString>,
    /// The tile's colour; its place picks a Series Role without one.
    pub color: Option<Color>,
}

impl SmallMultipleSeries {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, values: impl IntoIterator<Item = f64>) -> Self {
        Self { id: id.into(), label: label.into(), values: values.into_iter().collect(), ..Default::default() }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The change from the first value to the last in percent, or `None` from zero.
    fn change(&self) -> Option<f64> {
        let (first, last) = (*self.values.first()?, *self.values.last()?);
        (first.abs() > 1e-9).then(|| (last - first) / first.abs() * 100.)
    }
}

/// Where an observation sits across a plot `width` wide: the only one in its middle.
fn across(index: usize, count: usize, width: f32) -> f32 {
    if count < 2 { width / 2. } else { PAD_X + index as f32 / (count - 1) as f32 * (width - PAD_X * 2.) }
}

/// Many comparable metrics in equal tiles on one scale. The moment under the pointer is read in
/// every tile at once.
#[derive(IntoElement)]
pub struct SmallMultiples {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    series: Vec<SmallMultipleSeries>,
    shared_scale: bool,
    unit: CompactUnit,
    format: Option<Format>,
    size: DenseChartSize,
    min_tile_width: Option<Pixels>,
    on_select: Option<Choose>,
    timestamps: Vec<i64>,
    store: Option<Entity<VizSyncStore>>,
}

impl SmallMultiples {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, series: Vec<SmallMultipleSeries>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Small multiples".into(),
            series,
            shared_scale: true,
            unit: CompactUnit::Number,
            format: None,
            size: DenseChartSize::Md,
            min_tile_width: None,
            on_select: None,
            timestamps: Vec::new(),
            store: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Whether every tile shares one value scale, to compare them. On by default.
    pub fn shared_scale(mut self, shared: bool) -> Self {
        self.shared_scale = shared;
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

    /// Each tile's plot, its narrowest width and its figure, relative to Density: `Xs` is a name,
    /// a value and one row of trend, `Lg` sets the value in the body role and `Xl` in the title
    /// role. Defaults to `Md`.
    pub fn size(mut self, size: DenseChartSize) -> Self {
        self.size = size;
        self
    }

    /// The narrowest a tile may be, in place of the size's.
    pub fn min_tile_width(mut self, width: Pixels) -> Self {
        self.min_tile_width = Some(width);
        self
    }

    /// Hears a tile the reader chooses, to focus it or filter by it.
    pub fn on_select(mut self, select: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    /// When each value was taken, in milliseconds since the epoch and in the order of the
    /// values, so a linked chart with a time axis stops at the same moment.
    pub fn timestamps(mut self, timestamps: impl IntoIterator<Item = i64>) -> Self {
        self.timestamps = timestamps.into_iter().collect();
        self
    }

    /// Shares the inspected moment with the other charts of a group: its time with
    /// [`timestamps`](Self::timestamps), its position without. Choosing a tile
    /// filters the group by its id, and the other tiles fade. Give each chart its own id.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }
}

impl RenderOnce for SmallMultiples {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let dense = self.size == DenseChartSize::Xs;
        let format = formatter(self.format.clone(), self.unit);
        let gap = s.gap_sm();
        let plot_height = s.control_height_md() * self.size.of(TILE_ROWS);
        let cell = self.min_tile_width.unwrap_or_else(|| s.control_height_md() * self.size.of(TILE_WIDTHS));
        let width = own_width(&self.id, window, cx);
        let columns = width.read(cx).map_or(self.series.len().max(1), |width| {
            state_grid_columns(width.as_f32(), cell.as_f32(), gap.as_f32(), usize::MAX)
        });
        let link = Linked::new(self.store.as_ref(), &self.id, &self.timestamps);
        let pointer = Pointer::<(usize, usize)>::new(&self.id, window, cx)
            .shared(link.clone().map(|link| move |at: Option<&(usize, usize)>, cx: &mut App| link.share(at.map(|at| at.1), cx)));
        let reading = pointer.read(cx);
        let longest = self.series.iter().map(|series| series.values.len()).max().unwrap_or(0);
        let read = reading.as_ref().map(|((_, index), ..)| *index).or_else(|| link.as_ref()?.index(longest, cx));
        let category = link.as_ref().and_then(|link| link.category(cx));

        let tooltip = reading.and_then(|((tile, index), at, frame)| {
            let series = self.series.get(tile)?;
            let value = *series.values.get(index)?;
            let sample = series.labels.get(index).cloned().unwrap_or_else(|| format!("#{}", index + 1).into());
            let named = series.subtitle.clone().unwrap_or_else(|| "Value".into());
            let card = VizTooltip::new(a, (self.id.clone(), "multiples-tooltip"))
                .title(format!("{} · {sample}", series.label))
                .rows([VizTooltipRow::new(named, format(value)).swatch(series_paint(a, series.color, tile))]);
            Some(reading_card(card, at, frame))
        });

        let shared: Vec<f64> = self.series.iter().flat_map(|series| series.values.iter().copied()).collect();
        let shared = finite_domain(&shared, None);
        // The value is set larger than the name beside it from `Lg` on, on the same baseline.
        let role = self.size.of([TextRole::Caption, TextRole::Caption, TextRole::Caption, TextRole::Body, TextRole::Title]);
        let value_line = match role {
            TextRole::Title => Appearance::whole_line(a.text_size(role), a.tight_line_height()),
            _ => a.text_line_height(role),
        };
        let name_base = text_base(a, TextRole::Caption, a.text_family(TextRole::Caption), window);
        let value_base = line_base(a.mono_family(), a.text_size(role), value_line, window);
        let base = name_base.max(value_base);
        let (ink, muted, canvas_color) = (p.ink.gpui(), p.muted.gpui(), p.canvas.gpui());
        let [danger, success] =
            [crate::base::Tone::Danger, crate::base::Tone::Success].map(|tone| crate::base::feedback::colors(a, tone).foreground.gpui());

        let selected = Linked::choose(link.as_ref(), self.on_select.clone());
        let tiles = self.series.into_iter().enumerate().map(|(tile, series)| {
            let count = series.values.len();
            let color = series_paint(a, series.color, tile).gpui();
            let cursor = read.filter(|_| count > 0).map(|index| index.min(count - 1));
            let value = format(cursor.map_or_else(|| series.values.last().copied().unwrap_or(0.), |index| series.values[index]));
            let change = series.change();
            let accessible = SharedString::from(format!("{}, {value}", series.label));
            let domain = if self.shared_scale { shared } else { finite_domain(&series.values, None) };
            let values = series.values;
            let drawn = Rc::new(Cell::new(Bounds::<Pixels>::default()));
            let measure = drawn.clone();
            let plot = canvas(
                move |bounds, _, _| measure.set(bounds),
                move |bounds, (), window, _| {
                    let (width, height) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
                    let at = |index: usize, value: f64| {
                        let y = project(value, domain, (height - PAD_Y) as f64, PAD_Y as f64) as f32;
                        point(bounds.left() + px(across(index, count, width)), bounds.top() + px(y))
                    };
                    let points = values.iter().enumerate().filter(|(_, value)| value.is_finite()).map(|(index, value)| at(index, *value));
                    let foot = bounds.top() + px(height - PAD_Y);
                    paint_trace(window, points, Some(foot), color, 0.14, ChartCurve::Linear, false, px(1.75));
                    if let Some(index) = cursor.filter(|index| values[*index].is_finite()) {
                        let dot = at(index, values[index]);
                        let origin = point(bounds.left(), bounds.top() + px(2.));
                        paint_rule(window, origin, true, (dot.x - bounds.left()).as_f32(), height - 4., [2., 2.], muted);
                        paint_dot(window, dot, 3.5, color, canvas_color, 1.5);
                    }
                },
            )
            .w_full()
            .h(plot_height);
            let heading = div()
                .flex()
                .items_start()
                .justify_between()
                .gap(s.gap_md())
                .min_w_0()
                .child(name(a, TextRole::Caption, series.label).mt(base - name_base))
                .child(
                    figure(a, role)
                        .flex_none()
                        .line_height(value_line)
                        .mt(base - value_base)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ink)
                        .child(value),
                );
            let details = (!dense && (series.subtitle.is_some() || change.is_some())).then(|| {
                a.text(TextRole::Caption)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(s.gap_md())
                    .min_w_0()
                    .text_color(muted)
                    .child(div().min_w_0().truncate().children(series.subtitle))
                    .children(change.map(|change| {
                        figure(a, TextRole::Caption)
                            .flex_none()
                            .text_color(if change >= 0. { success } else { danger })
                            .child(signed_percent(change))
                    }))
            });
            fn dress<E: Styled + ParentElement>(tile: E, a: &Appearance, dense: bool) -> E {
                let s = a.spatial();
                tile.flex()
                    .flex_col()
                    .size_full()
                    .min_w_0()
                    .gap(px(if dense { 4. } else { 6. }))
                    .p(if dense { s.gap_md() } else { s.inset_sm() })
                    .rounded(a.radius())
                    .border_1()
                    .border_color(a.palette().border_muted().gpui())
                    .bg(a.palette().sunken.gpui())
            }
            let key = SharedString::from(format!("tile-{}", series.id));
            let chosen = category.as_ref().map(|category| *category == series.id);
            let part: AnyElement = match &selected {
                Some(select) => {
                    let (select, id) = (select.clone(), series.id.clone());
                    dress(quiet(a, key, accessible, link.as_ref().map(|_| chosen == Some(true)), move |window, cx| {
                        select(id.clone(), window, cx)
                    }), a, dense)
                        .child(heading)
                        .children(details)
                        .child(plot)
                        .into_any_element()
                }
                None => dress(div().id(key).test_support().role(Role::Group).aria_label(accessible), a, dense)
                    .child(heading)
                    .children(details)
                    .child(plot)
                    .into_any_element(),
            };
            pointer.follow(div().min_w_0().when(chosen == Some(false), |tile| tile.opacity(0.42)).child(part), move |at| {
                let plot = drawn.get();
                let inset = px(PAD_X);
                nearest(at.x - plot.left() - inset, plot.size.width - inset * 2., count).map(|index| (tile, index))
            })
        });
        let grid = pointer
            .figure(div().id(self.id.clone()))
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .child(div().grid().grid_cols(columns as u16).gap(gap).w_full().min_w_0().children(tiles.collect::<Vec<_>>()))
            .when_some(tooltip, |grid, tooltip| grid.child(tooltip));
        measured(grid, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_spreads_its_observations_and_centres_the_only_one() {
        assert_eq!([0, 1, 2].map(|index| across(index, 3, 108.)), [4., 54., 104.]);
        assert_eq!(across(0, 1, 108.), 54.);
    }

    #[test]
    fn a_tile_reads_its_change_from_the_first_value() {
        assert_eq!(SmallMultipleSeries::new("a", "CPU", [50., 60., 75.]).change(), Some(50.));
        assert_eq!(SmallMultipleSeries::new("a", "CPU", [0., 60.]).change(), None);
        assert_eq!(SmallMultipleSeries::new("a", "CPU", []).change(), None);
    }
}
