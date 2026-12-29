//! HorizonChart: many series as folded strips one control tall, the web's `HorizonChart.svelte`.
use super::dense_frame::{DenseChartSize, Format, Pointer, figure, formatter, name, nearest, reading_card, series_paint};
use super::geometry::peak;
use super::viz_sync::{Linked, VizSyncStore};
use super::{VizTooltip, VizTooltipRow};
use crate::viz_core::CompactUnit;
use crate::{Appearance, Color, TextRole};
use gpui_kit::{
    App, Bounds, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, PathBuilder, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, canvas, div, fill, point, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// The label's column and the value's, as the web's grid.
const LABEL_MAX: f32 = 140.;
const LABEL_MIN: f32 = 96.;
const VALUE_WIDTH: f32 = 64.;

#[derive(Clone, Debug, Default)]
pub struct HorizonSeries {
    pub id: SharedString,
    pub label: SharedString,
    pub values: Vec<f64>,
    /// What each value is called in the reading, such as its time. Its position without one.
    pub labels: Vec<SharedString>,
    /// The strip's colour; its place in the stack picks a Series Role without one.
    pub color: Option<Color>,
}

impl HorizonSeries {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, values: impl IntoIterator<Item = f64>) -> Self {
        Self { id: id.into(), label: label.into(), values: values.into_iter().collect(), ..Default::default() }
    }

    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// The web's `buildHorizonBandPaths` on a drawing one by one: each band's outline over the
/// strip's floor, every value above the band's top cut to it.
fn horizon_bands(values: &[f64], bands: usize, max: f64) -> Vec<Vec<(f32, f32)>> {
    if values.len() < 2 || bands == 0 || max <= 0. {
        return Vec::new();
    }
    let step = max / bands as f64;
    let last = (values.len() - 1) as f32;
    (0..bands)
        .map(|band| {
            let low = band as f64 * step;
            let mut path: Vec<_> = values
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    let over = if value.is_finite() { (value - low).clamp(0., step) } else { 0. };
                    (index as f32 / last, 1. - (over / step) as f32)
                })
                .collect();
            path.extend([(1., 1.), (0., 1.)]);
            path
        })
        .collect()
}

/// Dense telemetry: each series folds its range into bands of rising strength inside one row, so
/// many of them fit a screen and a peak still reads at a glance.
#[derive(IntoElement)]
pub struct HorizonChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    series: Vec<HorizonSeries>,
    bands: usize,
    unit: CompactUnit,
    format: Option<Format>,
    size: DenseChartSize,
    band_height: Option<Pixels>,
    timestamps: Vec<i64>,
    store: Option<Entity<VizSyncStore>>,
}

impl HorizonChart {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, series: Vec<HorizonSeries>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Horizon telemetry".into(),
            series,
            bands: 3,
            unit: CompactUnit::Number,
            format: None,
            size: DenseChartSize::Md,
            band_height: None,
            timestamps: Vec::new(),
            store: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn bands(mut self, bands: usize) -> Self {
        self.bands = bands.max(1);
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

    /// Each strip's height, relative to Density: control steps from `Xs` to `Xl`. Defaults to `Md`.
    pub fn size(mut self, size: DenseChartSize) -> Self {
        self.size = size;
        self
    }

    /// Each strip's height, in place of the size.
    pub fn band_height(mut self, height: Pixels) -> Self {
        self.band_height = Some(height);
        self
    }

    /// When each value was taken, in milliseconds since the epoch and in the order of the
    /// values, so a linked chart with a time axis stops at the same moment.
    pub fn timestamps(mut self, timestamps: impl IntoIterator<Item = i64>) -> Self {
        self.timestamps = timestamps.into_iter().collect();
        self
    }

    /// Shares the inspected moment with the other charts of a group: its time with
    /// [`timestamps`](Self::timestamps), its position without. Give each chart its own id.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }
}

impl RenderOnce for HorizonChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let format = formatter(self.format.clone(), self.unit);
        let max = peak(self.series.iter().flat_map(|row| row.values.iter().copied())).max(1e-9);
        let height = self.band_height.unwrap_or_else(|| self.size.track(a));
        let radius = a.choice_radius();
        let link = Linked::new(self.store.as_ref(), &self.id, &self.timestamps);
        let pointer = Pointer::<(usize, usize)>::new(&self.id, window, cx)
            .shared(link.clone().map(|link| move |at: Option<&(usize, usize)>, cx: &mut App| link.share(at.map(|at| at.1), cx)));
        let reading = pointer.read(cx);
        // Every strip reads the moment under the pointer, whichever one it is on, or its group's.
        let longest = self.series.iter().map(|row| row.values.len()).max().unwrap_or(0);
        let read = reading.as_ref().map(|((_, index), ..)| *index).or_else(|| link.as_ref()?.index(longest, cx));

        let tooltip = reading.and_then(|((row, index), at, frame)| {
            let series = self.series.get(row)?;
            let value = *series.values.get(index)?;
            let sample = series.labels.get(index).cloned().unwrap_or_else(|| format!("#{}", index + 1).into());
            let card = VizTooltip::new(a, (self.id.clone(), "horizon-tooltip"))
                .title(format!("{} · {sample}", series.label))
                .rows([VizTooltipRow::new("Value", format(value)).swatch(series_paint(a, series.color, row))]);
            Some(reading_card(card, at, frame))
        });

        let mut root = pointer
            .figure(div().id(self.id.clone()))
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(s.gap_sm());
        let ink = p.ink.gpui();
        for (row, series) in self.series.into_iter().enumerate() {
            let paint = series_paint(a, series.color, row).gpui();
            let count = series.values.len();
            let current = read.unwrap_or(count).min(count.saturating_sub(1));
            let value = series.values.get(current).copied().unwrap_or(0.);
            let bands = horizon_bands(&series.values, self.bands, max);
            let drawn = Rc::new(Cell::new(Bounds::<Pixels>::default()));
            let measure = drawn.clone();
            let cursor = read.filter(|_| count > 1).map(|_| current as f32 / (count - 1) as f32);
            let drawing = canvas(
                move |bounds, _, _| measure.set(bounds),
                move |bounds, (), window, _| {
                    let at = |(x, y): (f32, f32)| {
                        point(bounds.left() + bounds.size.width * x, bounds.top() + bounds.size.height * y)
                    };
                    for (index, band) in bands.iter().enumerate() {
                        let mut path = PathBuilder::fill();
                        path.move_to(at(band[0]));
                        band[1..].iter().for_each(|corner| path.line_to(at(*corner)));
                        path.close();
                        if let Ok(path) = path.build() {
                            window.paint_path(path, paint.opacity((0.22 + index as f32 * 0.26).min(0.95)));
                        }
                    }
                    if let Some(x) = cursor {
                        let left = bounds.left() + bounds.size.width * x - px(0.6);
                        let line = Bounds::new(point(left, bounds.top()), size(px(1.2), bounds.size.height));
                        window.paint_quad(fill(line, ink.opacity(0.7)));
                    }
                },
            )
            .size_full();
            let strip = pointer.follow(
                div()
                    .id(SharedString::from(format!("horizon-{}", series.id)))
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .h(height)
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(p.sunken.gpui())
                    .child(drawing),
                move |at| {
                    let strip = drawn.get();
                    nearest(at.x - strip.left(), strip.size.width, count).map(|index| (row, index))
                },
            );
            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .gap(s.gap_md())
                    .w_full()
                    .min_w_0()
                    .child(name(a, TextRole::Caption, series.label).flex_shrink(1.).min_w(px(LABEL_MIN)).w(px(LABEL_MAX)))
                    .child(strip)
                    .child(
                        figure(a, TextRole::Caption)
                            .flex_none()
                            .w(px(VALUE_WIDTH))
                            .flex()
                            .justify_end()
                            .text_color(ink)
                            .child(format(value)),
                    ),
            );
        }
        root.children(tooltip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_peak_fills_every_band_and_a_low_value_only_the_first() {
        let bands = horizon_bands(&[0., 50., 100.], 2, 100.);
        assert_eq!(bands.len(), 2);
        let tops = |band: &[(f32, f32)]| band[..3].iter().map(|corner| corner.1).collect::<Vec<_>>();
        assert_eq!(tops(&bands[0]), [1., 0., 0.]);
        assert_eq!(tops(&bands[1]), [1., 1., 0.]);
        // Each outline closes along the strip's floor.
        assert_eq!(bands[0][3..], [(1., 1.), (0., 1.)]);
        assert!(horizon_bands(&[5.], 3, 5.).is_empty());
        assert!(horizon_bands(&[1., 2.], 3, 0.).is_empty());
    }
}
