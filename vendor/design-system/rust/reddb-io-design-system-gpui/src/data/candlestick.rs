//! Candlestick: the web's `Candlestick.svelte`, a CompositeChart whose first layer is the
//! candles, with lines, areas and columns over them.
use super::composite_chart::{
    CandlePoint, ChartLayout, ChartReadout, CompositeAxis, CompositeChart, CompositeChartSize, CompositeReference,
    CompositeSeries, CompositeX,
};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};

/// Open, high, low and close over time, as the web's Candlestick: hollow when rising,
/// filled when falling, a cross when unchanged.
#[derive(IntoElement)]
pub struct Candlestick {
    chart: CompositeChart,
    data: Vec<CandlePoint>,
    overlays: Vec<CompositeSeries>,
    candle_label: SharedString,
    series: SeriesRole,
}

impl Candlestick {
    /// Creates a chart of candles, in the order of their samples.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = CandlePoint>,
    ) -> Self {
        Self {
            chart: CompositeChart::new(appearance, id, label, []),
            data: data.into_iter().collect(),
            overlays: Vec::new(),
            candle_label: "OHLC".into(),
            series: SeriesRole::One,
        }
    }

    /// Lines, areas or columns over the candles, in drawing order. The id `candles` is taken.
    pub fn overlays(mut self, overlays: impl IntoIterator<Item = CompositeSeries>) -> Self {
        self.overlays = overlays.into_iter().collect();
        self
    }

    /// Names the candles in the legend and the readout; "OHLC" by default.
    pub fn candle_label(mut self, label: impl Into<SharedString>) -> Self {
        self.candle_label = label.into();
        self
    }

    /// Paints the candles in a series role; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.series = role;
        self
    }

    /// Names, formats or bounds the price scale.
    pub fn primary_axis(mut self, axis: CompositeAxis) -> Self {
        self.chart = self.chart.primary_axis(axis);
        self
    }

    /// Names, formats or bounds the second value scale, which `secondary` overlays read.
    pub fn secondary_axis(mut self, axis: CompositeAxis) -> Self {
        self.chart = self.chart.secondary_axis(axis);
        self
    }

    /// Dashed rules at levels or samples.
    pub fn references(mut self, references: impl IntoIterator<Item = CompositeReference>) -> Self {
        self.chart = self.chart.references(references);
        self
    }

    /// Formats the sample axis and the readout.
    pub fn format_x(mut self, format: impl Fn(&CompositeX) -> SharedString + 'static) -> Self {
        self.chart = self.chart.format_x(format);
        self
    }

    /// Drops the axes, the grid and their gutters.
    pub fn minimal(mut self) -> Self {
        self.chart = self.chart.minimal();
        self
    }

    /// Shows the series toggles; `true` by default.
    pub fn legend(mut self, legend: bool) -> Self {
        self.chart = self.chart.legend(legend);
        self
    }

    /// Inspects samples with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.chart = self.chart.interactive(interactive);
        self
    }

    /// How much room the details take; roomy by default.
    pub fn layout(mut self, layout: ChartLayout) -> Self {
        self.chart = self.chart.layout(layout);
        self
    }

    /// Where the readings go; the layout chooses by default.
    pub fn readout(mut self, readout: ChartReadout) -> Self {
        self.chart = self.chart.readout(readout);
        self
    }

    /// The plot's height in md controls, relative to Density. Omitted, the layout chooses.
    pub fn size(mut self, size: impl Into<CompositeChartSize>) -> Self {
        self.chart = self.chart.size(size);
        self
    }

    /// Overrides the Density-based plot height, or its minimum when filling the parent.
    pub fn height(mut self, height: Pixels) -> Self {
        self.chart = self.chart.height(height);
        self
    }

    /// Fills a bounded parent vertically, keeping the nominal plot height as a minimum.
    pub fn fill_height(mut self) -> Self {
        self.chart = self.chart.fill_height();
        self
    }

    /// Shows an exact range of the sample axis: numbers, or milliseconds since the epoch.
    pub fn time_range(mut self, start: f64, end: f64) -> Self {
        self.chart = self.chart.time_range(start, end);
        self
    }

    /// The width of the candles' strokes and of the overlays' lines.
    pub fn stroke_width(mut self, width: Pixels) -> Self {
        self.chart = self.chart.stroke_width(width);
        self
    }

    /// The ids left out of the drawing and the readout; the candles are `candles`.
    pub fn hidden_series(mut self, hidden: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.chart = self.chart.hidden_series(hidden);
        self
    }

    /// Reports the ids a legend toggle leaves hidden.
    pub fn on_hidden_series_change(mut self, change: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.chart = self.chart.on_hidden_series_change(change);
        self
    }

    /// The inspected coordinate, shared with other charts.
    pub fn active_x(mut self, active: Option<f64>) -> Self {
        self.chart = self.chart.active_x(active);
        self
    }

    /// Reports the coordinate under inspection.
    pub fn on_active_x_change(mut self, change: impl Fn(Option<f64>, &mut Window, &mut App) + 'static) -> Self {
        self.chart = self.chart.on_active_x_change(change);
        self
    }

    /// Offers Maximize and its expanded view; `true` by default.
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.chart = self.chart.expandable(expandable);
        self
    }

    /// Shows the expanded view.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.chart = self.chart.expanded(expanded);
        self
    }

    /// Reports opening and closing the expanded view.
    pub fn on_expanded_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.chart = self.chart.on_expanded_change(change);
        self
    }

    /// The maximize button's text.
    pub fn expand_label(mut self, label: impl Into<SharedString>) -> Self {
        self.chart = self.chart.expand_label(label);
        self
    }
}

impl RenderOnce for Candlestick {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let candles = CompositeSeries::candlestick("candles", self.candle_label, self.data).series(self.series);
        self.chart.layers(std::iter::once(candles).chain(self.overlays))
    }
}
