//! BarChart: the web's `BarChart.svelte`, a CompositeChart of one column layer, or one per
//! series, over the categories, and the table behind its corner button.
use super::chart_actions::{CHART, ChartAction, data_table, in_corner};
use super::composite_chart::{
    CompositeAxis, CompositeChart, CompositeChartSize, CompositeColumnMode, CompositePoint, CompositeReference,
    CompositeSeries, CompositeX,
};
use crate::{Appearance, SeriesRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::rc::Rc;

/// A bar chart's size, from the CompositeChart Spec: the plot's height in md controls.
/// `Xs` draws two rows without axes, `Sm` three, `Md` six, `Lg` ten, `Xl` fourteen; omitted, ten, as the web's roomy
/// layout does.
pub type BarChartSize = CompositeChartSize;

/// A labeled comparison category in a BarChart.
#[derive(Clone, Debug)]
pub struct BarCategory {
    label: SharedString,
    value: Option<f64>,
    values: Vec<(SharedString, Option<f64>)>,
    series: Option<SeriesRole>,
}

impl BarCategory {
    /// Creates a category. Missing readings reserve a slot with no bar.
    pub fn new(label: impl Into<SharedString>, value: impl Into<Option<f64>>) -> Self {
        Self { label: label.into(), value: value.into().filter(|value| value.is_finite()), values: Vec::new(), series: None }
    }

    /// Creates a category with one reading per series id, for `BarChart::compare`.
    pub fn values<K: Into<SharedString>, V: Into<Option<f64>>>(
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        let values = values.into_iter().map(|(id, value)| (id.into(), value.into().filter(|value| value.is_finite()))).collect();
        Self { label: label.into(), value: None, values, series: None }
    }

    /// Paints this category's bar in a series role, as the web's per-category `color`.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.series = Some(role);
        self
    }

    fn reading(&self, series: &str) -> Option<f64> {
        self.values.iter().rev().find(|(id, _)| id == series).and_then(|(_, value)| *value)
    }
}

/// A named contribution present across a BarChart's categories.
#[derive(Clone, Debug)]
pub struct BarSeries {
    id: SharedString,
    label: SharedString,
    role: Option<SeriesRole>,
}

impl BarSeries {
    /// Creates a series; `id` matches the readings in `BarCategory::values`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), role: None }
    }

    /// Paints the series in a series role. Omitted, the automatic chart palette by id.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// The order of a BarChart's categories.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BarSort {
    /// As given.
    #[default]
    Input,
    /// By value, or by the sum of the series, smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// A comparison chart with a zero baseline and signed values, as the web's BarChart.
#[derive(IntoElement)]
pub struct BarChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    categories: Vec<BarCategory>,
    contributions: Vec<BarSeries>,
    columns: CompositeColumnMode,
    sort: BarSort,
    axis: Option<CompositeAxis>,
    references: Vec<CompositeReference>,
    horizontal: bool,
    size: Option<BarChartSize>,
    height: Option<Pixels>,
    fill_height: bool,
    series: Option<SeriesRole>,
    data_labels: bool,
    totals: bool,
    legend: Option<bool>,
    expandable: bool,
    data_table: bool,
}

impl BarChart {
    /// Creates a vertical bar chart in the caller's category order.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        categories: impl IntoIterator<Item = BarCategory>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            categories: categories.into_iter().collect(),
            contributions: Vec::new(),
            columns: CompositeColumnMode::Grouped,
            sort: BarSort::Input,
            axis: None,
            references: Vec::new(),
            horizontal: false,
            size: None,
            height: None,
            fill_height: false,
            series: None,
            data_labels: false,
            totals: false,
            legend: None,
            expandable: true,
            data_table: true,
        }
    }

    /// Compares several series in each category, read from `BarCategory::values`.
    pub fn compare(mut self, series: impl IntoIterator<Item = BarSeries>) -> Self {
        self.contributions = series.into_iter().collect();
        self
    }

    /// Compared series side by side, or stacked; side by side by default.
    pub fn column_mode(mut self, mode: CompositeColumnMode) -> Self {
        self.columns = mode;
        self
    }

    /// The categories' order; as given by default.
    pub fn sort(mut self, sort: BarSort) -> Self {
        self.sort = sort;
        self
    }

    /// Names, formats or bounds the value scale.
    pub fn primary_axis(mut self, axis: CompositeAxis) -> Self {
        self.axis = Some(axis);
        self
    }

    /// Dashed rules at levels or categories.
    pub fn references(mut self, references: impl IntoIterator<Item = CompositeReference>) -> Self {
        self.references = references.into_iter().collect();
        self
    }

    /// The plot's height in md controls, relative to Density. Omitted, ten rows.
    pub fn size(mut self, size: impl Into<BarChartSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Overrides the Density-based plot height, or its minimum when filling the parent.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = (height.as_f32().is_finite() && height.as_f32() > 0.).then_some(height);
        self
    }

    /// Fills a bounded parent vertically, keeping the nominal plot height as a minimum.
    pub fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// Paints every bar in one series role. Omitted, each category takes its own role,
    /// or the automatic chart palette by label, as the web's.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.series = Some(role);
        self
    }

    /// Lays the categories down the side, each bar running across, as the web's
    /// `orientation="horizontal"`.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Writes each bar's value at its end, as the web's `dataLabels="value"`.
    pub fn data_labels(mut self, on: bool) -> Self {
        self.data_labels = on;
        self
    }

    /// Writes each stack's total, as the web's `showTotals`.
    pub fn show_totals(mut self, on: bool) -> Self {
        self.totals = on;
        self
    }

    /// Shows the series toggles. By default only compared series have them: one unnamed
    /// series is the chart itself.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = Some(legend);
        self
    }

    /// Offers Maximize and its expanded view; `true` by default, as the web's `expandable`.
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.expandable = expandable;
        self
    }

    /// Offers the values as a table, behind the corner's data button; `true` by default, as the
    /// web's `dataTable`. Turn it off where a list beside the chart already holds them.
    pub fn data_table(mut self, offered: bool) -> Self {
        self.data_table = offered;
        self
    }
}

impl RenderOnce for BarChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let local = window.use_keyed_state((self.id.clone(), "bar-chart"), cx, |_, _| false);
        let explored = *local.read(cx);
        let format = self.axis.clone().unwrap_or_default();
        let reading = |value: Option<f64>| -> SharedString {
            value.map_or_else(|| "No sample".into(), |value| format.read(value))
        };
        let total = |category: &BarCategory| -> f64 {
            if self.contributions.is_empty() {
                category.value.unwrap_or(0.)
            } else {
                self.contributions.iter().filter_map(|series| category.reading(&series.id)).sum()
            }
        };
        let mut categories = self.categories.clone();
        match self.sort {
            BarSort::Input => {}
            BarSort::Ascending => categories.sort_by(|a, b| total(a).total_cmp(&total(b))),
            BarSort::Descending => categories.sort_by(|a, b| total(b).total_cmp(&total(a))),
        }
        // Two categories may share a label, so each sits on its own place in the list.
        let place = |index: usize| CompositeX::from(index.to_string());
        let layers: Vec<CompositeSeries> = if self.contributions.is_empty() {
            let names: Vec<&str> = categories.iter().map(|category| category.label.as_ref()).collect();
            let (positions, count) = super::charts::automatic_chart_positions(&names);
            let points = categories.iter().zip(positions).enumerate().map(|(index, (category, position))| {
                let paint = match self.series.or(category.series) {
                    Some(role) => a.series_color(role),
                    None => a.chart_color(position, count),
                };
                CompositePoint::new(place(index), category.value).paint(paint)
            });
            // The one layer, "Value", takes the automatic palette's first colour.
            let layer = CompositeSeries::column("value", "Value", points);
            vec![match self.series { Some(role) => layer.series(role), None => layer }]
        } else {
            self.contributions
                .iter()
                .map(|series| {
                    let points = categories
                        .iter()
                        .enumerate()
                        .map(|(index, category)| CompositePoint::new(place(index), category.reading(&series.id)));
                    let layer = CompositeSeries::column(series.id.clone(), series.label.clone(), points);
                    match series.role { Some(role) => layer.series(role), None => layer }
                })
                .collect()
        };
        let legend = self.legend.unwrap_or(!self.contributions.is_empty());
        let labels: Rc<Vec<SharedString>> = Rc::new(categories.iter().map(|category| category.label.clone()).collect());
        let mut chart = CompositeChart::new(a, self.id.clone(), self.label.clone(), layers)
            .references(self.references)
            .column_mode(self.columns)
            .data_labels(self.data_labels)
            .show_totals(self.totals)
            .legend(legend)
            .expandable(self.expandable)
            .format_x(move |x| match x {
                CompositeX::Category(index) => {
                    index.parse::<usize>().ok().and_then(|index| labels.get(index).cloned()).unwrap_or_else(|| index.clone())
                }
                _ => SharedString::default(),
            });
        if let Some(axis) = self.axis.clone() {
            chart = chart.primary_axis(axis);
        }
        if let Some(size) = self.size {
            chart = chart.size(size);
        }
        if let Some(height) = self.height {
            chart = chart.height(height);
        }
        if self.horizontal {
            chart = chart.horizontal();
        }
        if self.fill_height {
            chart = chart.fill_height();
        }
        chart.embedded = true;
        chart.cornered = self.data_table;
        // Each category answers for its reading, as the web's explorer announces it.
        if self.contributions.is_empty() {
            chart.announced = categories
                .iter()
                .map(|category| format!("{}, {}", category.label, reading(category.value)).into())
                .collect();
        }

        // The chart's first row holds the button, or its corner when there is no row.
        let has_row = legend || self.axis.as_ref().is_some_and(|axis| axis.titled(&self.label));
        let toggle = {
            let local = local.clone();
            move |_: &mut Window, cx: &mut App| {
                local.update(cx, |explored, cx| {
                    *explored = !*explored;
                    cx.notify();
                })
            }
        };
        let explore = self.data_table.then(|| {
            ChartAction::data((self.id.clone(), "explore"), categories.len(), explored)
                .floating(!has_row)
                .render(a, window, cx, toggle)
        });
        let data = (self.data_table && explored).then(|| {
            let mut headings: Vec<SharedString> = vec!["Category".into()];
            if self.contributions.is_empty() {
                headings.push("Value".into());
            }
            headings.extend(self.contributions.iter().map(|series| series.label.clone()));
            let rows = categories
                .iter()
                .map(|category| {
                    let mut row = vec![category.label.clone()];
                    if self.contributions.is_empty() {
                        row.push(reading(category.value));
                    }
                    row.extend(self.contributions.iter().map(|series| reading(category.reading(&series.id))));
                    row
                })
                .collect();
            data_table(a, (self.id.clone(), "data"), crate::base::Table::new(a, headings, rows))
        });

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .group(CHART)
            .relative()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .when(self.fill_height, |chart| chart.h_full().flex_1())
            .when(super::room::offered().is_some(), |chart| chart.flex_1())
            .child(chart)
            .children(data)
            .children(explore.map(in_corner))
            .into_any_element()
    }
}
