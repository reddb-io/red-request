//! StatsExplorer: numeric measurements as cards, as gauges or as a table.
use super::explorer::{Frame, locale_number};
use super::scene::{Stroke, Trail, View, paint_path};
use super::{DataColumn, KpiCard};
use crate::base::{FieldSize, motion, spec_sizes::field_step};
use crate::specs::{kpi_card as card_spec, stats_explorer as spec};
use crate::{Appearance, ContainerStep};
use gpui_kit::{
    AnyElement, App, Bounds, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    base::ElementExt as _, canvas, div,
};
use std::rc::Rc;

/// One measured value.
#[derive(Clone, Debug, PartialEq)]
pub struct StatsMetric {
    key: SharedString,
    label: SharedString,
    value: f64,
    unit: SharedString,
}

impl StatsMetric {
    /// A value named `label`. `unit` is what follows it: `bytes`, `ms`, `/s`, `%` or nothing.
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value: f64,
        unit: impl Into<SharedString>,
    ) -> Self {
        Self { key: key.into(), label: label.into(), value, unit: unit.into() }
    }

    /// The value and its unit, as the web's `formatStatsMetric`.
    fn text(&self) -> String {
        let value = self.value;
        match self.unit.as_ref() {
            "bytes" => {
                let size = value.abs();
                let (step, unit) = match size {
                    _ if size >= 1024f64.powi(3) => (3, "GiB"),
                    _ if size >= 1024f64.powi(2) => (2, "MiB"),
                    _ if size >= 1024. => (1, "KiB"),
                    _ => return format!("{value} B"),
                };
                format!("{:.1} {unit}", value / 1024f64.powi(step))
            }
            unit @ ("%" | "ms" | "/s") => format!("{}{unit}", locale_number(value)),
            _ => locale_number(value),
        }
    }

    /// How full its gauge is, 0 to 100: a percentage as it is, any other magnitude against
    /// the largest one.
    fn percent(&self, maximum: f64) -> f64 {
        if (0. ..=100.).contains(&self.value) {
            self.value
        } else {
            (self.value.abs() / maximum.max(1.) * 100.).min(100.)
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Mode {
    #[default]
    Kpis,
    Gauges,
    Table,
}

/// The measurements of a result, in the reading the person picks.
#[derive(IntoElement)]
pub struct StatsExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    metrics: Rc<[StatsMetric]>,
    context: Option<SharedString>,
    empty_label: SharedString,
    size: FieldSize,
}

impl StatsExplorer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        metrics: impl Into<Rc<[StatsMetric]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            metrics: metrics.into(),
            context: None,
            empty_label: "No numeric statistics in this result.".into(),
            size: FieldSize::default(),
        }
    }

    /// The bars, the cards, the gauges and the table, together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Where the values come from, beside their count.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// What to say when there is no value.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }
}

/// Half a ring from the lower left over the top to the lower right, in the web's 120 by 70
/// box, up to `share` of it.
fn arc(share: f32) -> Trail {
    let steps = (share * 48.).ceil().max(1.) as usize;
    let at = |step: usize| {
        let turn = std::f32::consts::PI * (1. - share * step as f32 / steps as f32);
        (60. + 45. * turn.cos(), 60. - 45. * turn.sin())
    };
    let start = at(0);
    (1..=steps).map(at).fold(Trail::new(start.0, start.1), |trail, (x, y)| trail.l(x, y))
}

/// A gauge filled to `share`, 0 to 1.
fn gauge(a: &Appearance, slots: &spec::Slots, metric: &StatsMetric, share: f32) -> Div {
    let p = a.palette();
    // The web's `muted`, laid on the page first: the caps overlap the line they end.
    let (ground, ink) = (p.canvas.gpui().blend(p.border_muted().gpui()), p.ink.gpui());
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        let view = View { origin: bounds.origin, scale: bounds.size.width.as_f32() / 120. };
        for (share, color) in [(1., ground), (share, ink)] {
            if share <= 0. {
                continue;
            }
            let trail = arc(share);
            // The web's round caps: a disc at each end of the line.
            let ends = [trail.along(0.), trail.along(1.)];
            trail.paint_on(window, &view, Stroke::new(color, 10.).round());
            for end in ends {
                paint_path(window, &view, &super::scene::circle(end, 5.), Some(color), None);
            }
        }
    };
    slots
        .gauge
        .apply(div(), a)
        .flex_col()
        .items_center()
        .child(div().w_full().aspect_ratio(12. / 7.).child(canvas(|_, _, _| (), paint).size_full()))
        .child(div().text_center().child(format!("{}: {}", metric.label, metric.text())))
}

impl RenderOnce for StatsExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let frame = Frame::new(&appearance, self.size);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let a = &frame.a;
        let id = self.id;
        let view = frame.root(id.clone(), self.label.clone());
        if self.metrics.is_empty() {
            return view.child(frame.message(self.empty_label));
        }
        let mode = window.use_keyed_state((id.clone(), "mode"), cx, |_, _| Mode::default());
        let now = *mode.read(cx);
        let choices = [("kpis", Mode::Kpis), ("gauges", Mode::Gauges), ("table", Mode::Table)].map(|(label, choice)| {
            let mode = mode.clone();
            frame.command((id.clone(), label), label, Some(now == choice), move |_, cx| {
                mode.update(cx, |mode, cx| {
                    *mode = choice;
                    cx.notify();
                })
            })
        });
        let bar = frame
            .toolbar()
            .children(choices)
            .child(format!("{} metrics", locale_number(self.metrics.len() as f64)))
            .children(self.context.map(|context| div().text_color(a.palette().muted.gpui()).child(context)));
        let body: AnyElement = if now == Mode::Table {
            let columns = || vec![DataColumn::new("Metric"), DataColumn::new("Value").numeric(), DataColumn::new("Unit")];
            let rows = self.metrics.iter().map(|metric| {
                let unit = if metric.unit.is_empty() { "-".into() } else { metric.unit.clone() };
                vec![metric.label.clone(), locale_number(metric.value).into(), unit]
            });
            frame.table(&id, self.label, columns, rows.collect(), None, window, cx).min_h_0().into_any_element()
        } else {
            let width = window.use_keyed_state((id.clone(), "width"), cx, |_, _| None::<Pixels>);
            let columns = match *width.read(cx) {
                Some(width) if width < a.container(ContainerStep::Md) => 1,
                Some(width) if width < a.container(ContainerStep::Xl) => 2,
                _ => 3,
            };
            let maximum = self.metrics.iter().fold(1., |most: f64, metric| most.max(metric.value.abs()));
            // A gauge moves to its new share; the cards take their figures at once.
            let shares = if now == Mode::Gauges {
                let shares = self.metrics.iter().map(|metric| (metric.percent(maximum) / 100.) as f32).collect();
                motion::follow((id.clone(), "gauges"), shares, a, window, cx)
            } else {
                Vec::new()
            };
            let items = self.metrics.iter().enumerate().map(|(index, metric)| match now {
                Mode::Gauges => gauge(a, &slots, metric, shares[index])
                    .id((id.clone(), format!("gauge-{index}")))
                    .test_support()
                    .role(Role::Image)
                    .aria_label(format!("{}: {}", metric.label, metric.text()))
                    .into_any_element(),
                _ => {
                    let key = (id.clone(), format!("{}-{index}", metric.key));
                    KpiCard::new(&appearance, key, metric.label.clone(), metric.text())
                        .size(field_step!(card_spec, self.size))
                        .into_any_element()
                }
            });
            div()
                .id((id.clone(), "values"))
                .test_support()
                .role(Role::Region)
                .aria_label(format!("{} values", self.label))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(frame.inset())
                .on_prepaint(move |bounds, _, cx| {
                    let measured = Some(bounds.size.width);
                    if *width.read(cx) != measured {
                        width.update(cx, |width, cx| {
                            *width = measured;
                            cx.notify();
                        });
                    }
                })
                .child(div().w_full().grid().grid_cols(columns).gap(slots.grid.resolve_gap(a).unwrap_or_default()).children(items))
                .into_any_element()
        };
        view.child(bar).child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_with_their_units_and_gauges_fill_as_the_webs() {
        let metric = |value: f64, unit: &'static str| StatsMetric::new("k", "K", value, unit);
        let read = [(84., "ms"), (734_003_200., "bytes"), (512., "bytes"), (97.5, "%"), (1_204_311., "")];
        assert_eq!(
            read.map(|(value, unit)| metric(value, unit).text()),
            ["84ms", "700.0 MiB", "512 B", "97.5%", "1,204,311"]
        );
        assert_eq!(metric(84., "ms").percent(500.), 84.);
        assert_eq!(metric(250., "ms").percent(500.), 50.);
        assert_eq!(metric(-5., "ms").percent(500.), 1.);
        let (x, y) = arc(0.5).along(1.);
        assert!((x - 60.).abs() < 0.01 && (y - 15.).abs() < 0.01);
    }
}
