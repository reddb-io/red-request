//! Waterfall: the web's `Waterfall.svelte` and `waterfall.ts`: how one amount becomes another,
//! change by change.
use super::chart_paint::Anchor;
use super::chart_scale::{chart_ticks, nice_domain};
use super::charts::automatic_chart_positions;
use super::plot::format_number;
use super::scatter::domain;
use super::scene::{Label, Mark, Scene, Shape, Stroke};
use super::visualization::{
    CAPTION_CHARACTER, CODE_CHARACTER, Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique,
};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Delta,
    Total,
    Subtotal,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Delta => "delta",
            Self::Total => "total",
            Self::Subtotal => "subtotal",
        }
    }
}

/// A step of a [`Waterfall`]: a change, or the balance at that point.
#[derive(Clone, Debug)]
pub struct WaterfallStep {
    id: SharedString,
    label: SharedString,
    value: f64,
    kind: Kind,
    role: Option<SeriesRole>,
}

impl WaterfallStep {
    /// Creates a change, up or down, from the balance before it.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, change: f64) -> Self {
        Self { id: id.into(), label: label.into(), value: change, kind: Kind::Delta, role: None }
    }

    /// Creates a total, which sets the balance.
    pub fn total(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self { kind: Kind::Total, ..Self::new(id, label, value) }
    }

    /// Creates a subtotal, which shows the balance as it is.
    pub fn subtotal(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { kind: Kind::Subtotal, ..Self::new(id, label, 0.) }
    }

    /// Paints the step in a series role. Omitted, the automatic palette.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// Where a step starts and ends, and what it says.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    start: f64,
    end: f64,
    amount: f64,
}

/// The web's `waterfallSteps`: totals set the running balance, subtotals observe it and changes
/// move it.
fn waterfall_steps(steps: &[WaterfallStep]) -> Result<Vec<Reach>, &'static str> {
    unique(steps.iter().map(|step| &step.id), "Each step needs its own id.")?;
    if steps.iter().any(|step| !step.value.is_finite()) {
        return Err("A step's value must be finite.");
    }
    let mut balance = 0.;
    Ok(steps
        .iter()
        .map(|step| match step.kind {
            Kind::Subtotal => Reach { start: 0., end: balance, amount: balance },
            Kind::Total => {
                balance = step.value;
                Reach { start: 0., end: balance, amount: balance }
            }
            Kind::Delta => {
                let start = balance;
                balance += step.value;
                Reach { start, end: balance, amount: step.value }
            }
        })
        .collect())
}

/// `waterfallNames`: whether every step is named or every second or third, and how many
/// characters a name has room for.
fn waterfall_names(band: f32) -> (usize, usize) {
    let every = ((5. * CAPTION_CHARACTER + 6.) / band).ceil().max(1.);
    (every as usize, (((band * every - 6.) / CAPTION_CHARACTER) as usize).max(5))
}

/// `waterfallFits`: whether an amount fits over its bar without touching the next one.
fn waterfall_fits(text: &str, band: f32) -> bool {
    text.chars().count() as f32 * CODE_CHARACTER <= band + 2.
}

type Format = Rc<dyn Fn(f64) -> SharedString>;

/// How one amount becomes another: each change starts where the one before it ended.
#[derive(IntoElement)]
pub struct Waterfall {
    frame: Frame,
    data: Vec<WaterfallStep>,
    format: Format,
}

impl Waterfall {
    /// Creates a balance from its steps, in order.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = WaterfallStep>,
    ) -> Self {
        Self {
            frame: Frame::new(appearance, id, label),
            data: data.into_iter().collect(),
            format: Rc::new(|value| format_number(value).into()),
        }
    }

    /// Formats the amounts and the axis, with their unit.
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

    fn draw(data: Vec<WaterfallStep>, format: Format, a: &Appearance) -> Result<Drawn, &'static str> {
        let steps = waterfall_steps(&data)?;
        let table = data
            .iter()
            .zip(&steps)
            .map(|(step, reach)| Row {
                id: step.id.clone(),
                label: step.label.clone(),
                value: format(reach.amount),
                description: Some(format!("{} · balance {}", step.kind.name(), format(reach.end)).into()),
            })
            .collect();
        let ids: Vec<&str> = data.iter().map(|step| step.id.as_ref()).collect();
        let (positions, count) = automatic_chart_positions(&ids);
        let paints: Vec<_> = data
            .iter()
            .zip(positions)
            .map(|(step, position)| step.role.map_or_else(|| a.chart_color(position, count), |role| a.series_color(role)).gpui())
            .collect();
        let palette = a.palette();
        let (ink, muted, canvas, line) =
            (palette.ink.gpui(), palette.muted.gpui(), palette.canvas.gpui(), palette.border_muted().gpui());
        let read = format.clone();
        let (low, high) = domain([0.].into_iter().chain(steps.iter().flat_map(|step| [step.start, step.end])), None)?;
        let range = nice_domain(low, high, Some(&|value| read(value)));

        let scene = move |stage: &Stage| {
            let (w, h) = (stage.width, stage.height);
            // The amounts stand above the bars, and the names below the plot.
            let (top, bottom) = (28., h - 50.);
            let y = |value: f64| bottom + ((value - range.0) / (range.1 - range.0)) as f32 * (top - bottom);
            let ticks: Vec<_> = chart_ticks(range, f64::from((bottom - top) / 64.).max(2.), Some(&|value| format(value)))
                .into_iter()
                .map(|tick| (tick, format(tick)))
                .collect();
            let widest = ticks.iter().map(|(_, text)| text.chars().count() as f32 * 7. + 12.);
            let left = widest.fold(44., f32::max).min(w * 0.2);
            let band = (w - left - 12.) / data.len().max(1) as f32;
            let (every, length) = waterfall_names(band);

            let mut ground = Vec::new();
            for (tick, text) in ticks {
                ground.push(Shape::line((left, y(tick)), (w - 12., y(tick)), Stroke::new(line, 1.)));
                ground.push(Shape::Text(Label::new(text, (left - 8., y(tick)), muted).anchor(Anchor::End).middle().code()));
            }
            let mut marks = Vec::with_capacity(data.len());
            for (index, ((step, reach), &paint)) in data.iter().zip(&steps).zip(&paints).enumerate() {
                let x = left + index as f32 * band + band * 0.13;
                let (start, end) = (y(reach.start), y(reach.end));
                let over = start.min(end);
                let change = step.kind == Kind::Delta;
                let sign = if change && reach.amount > 0. { "+" } else { "" };
                let amount = format!("{sign}{}", format(reach.amount));
                let selected = stage.selected == step.id;
                let fill = match (change, reach.amount < 0.) {
                    (false, _) => tint(paint, canvas, 0.3),
                    (true, true) => canvas,
                    (true, false) => tint(paint, canvas, 0.14),
                };
                let mut shapes = vec![Shape::Rect {
                    at: (x, over),
                    size: (band * 0.74, (end - start).abs().max(1.)),
                    radius: 0.,
                    fill: Some(fill),
                    stroke: Some(if selected { Stroke::new(ink, 2.5) } else { Stroke::new(paint, 1.5) }),
                }];
                let middle = x + band * 0.37;
                let said = if change {
                    format!("{} · Change: {amount} · Balance: {}", step.label, format(reach.end))
                } else {
                    format!("{}: {}", step.label, format(reach.end))
                };
                if waterfall_fits(&amount, band) {
                    shapes.push(Shape::Text(Label::new(amount, (middle, over - 8.), ink).anchor(Anchor::Middle).code()));
                }
                if index % every == 0 {
                    let name = Label::new(short(&step.label, length), (middle, bottom + 20.), muted);
                    shapes.push(Shape::Text(name.anchor(Anchor::Middle)));
                }
                marks.push(Mark::new(step.id.clone(), said, shapes));
                if index + 1 < data.len() {
                    ground.push(Shape::line((x + band * 0.74, end), (x + band, end), Stroke::new(muted, 1.)));
                }
            }
            Scene { ground, marks, ..Default::default() }
        };
        Ok(Drawn { scene: Rc::new(scene), rows: table, legend: Vec::new() })
    }
}

impl RenderOnce for Waterfall {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drawn = Self::draw(self.data, self.format, &self.frame.appearance);
        self.frame.render(drawn, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `visualization-models.test.ts` asks the same of `waterfallSteps`.
    #[test]
    fn a_total_sets_the_balance_and_a_subtotal_reads_it() {
        let steps = [
            WaterfallStep::total("base", "Baseline", 240.),
            WaterfallStep::new("traffic", "Traffic", 64.),
            WaterfallStep::new("tiering", "Tiering", -68.),
            WaterfallStep::subtotal("now", "Current"),
            WaterfallStep::total("reset", "Reset", -10.),
            WaterfallStep::new("next", "Next", 3.),
        ];
        let reach = |start, end, amount| Reach { start, end, amount };
        assert_eq!(
            waterfall_steps(&steps).unwrap(),
            [
                reach(0., 240., 240.),
                reach(240., 304., 64.),
                reach(304., 236., -68.),
                reach(0., 236., 236.),
                reach(0., -10., -10.),
                reach(-10., -7., 3.),
            ]
        );
        assert!(waterfall_steps(&[WaterfallStep::new("a", "A", f64::NAN)]).is_err());
        assert!(waterfall_steps(&[WaterfallStep::new("a", "A", 1.), WaterfallStep::new("a", "B", 1.)]).is_err());
    }

    #[test]
    fn a_change_starts_where_the_one_before_ended() {
        let a = super::super::visualization::test_appearance();
        let step = |id: &'static str, change: f64| WaterfallStep::new(id, id, change);
        let data = vec![step("sales", 100.), step("refunds", -40.), step("fees", -20.)];
        let drawn = Waterfall::draw(data, Rc::new(|value| value.to_string().into()), &a).unwrap();
        let stage = Stage { width: 480., height: 378., unit: 28., hovered: None, selected: SharedString::default() };
        let bars: Vec<_> = (drawn.scene)(&stage)
            .marks
            .iter()
            .filter_map(|mark| match &mark.shapes[0] {
                Shape::Rect { at, size, .. } => Some((at.1, size.1)),
                _ => None,
            })
            .collect();
        // From 100 at 28px to zero at 328px.
        assert_eq!(bars, [(28., 300.), (28., 120.), (148., 60.)]);
        assert_eq!(drawn.rows[1].description.as_deref(), Some("delta · balance 60"));
    }

    /// The web's numbers: `chart-sizes.test.ts`.
    #[test]
    fn names_and_amounts_keep_off_their_neighbours() {
        assert_eq!(waterfall_names(64.), (1, 8));
        assert_eq!(waterfall_names(30.), (2, 8));
        assert!(waterfall_fits("+64", 35.) && !waterfall_fits("+1,234", 35.));
    }
}
