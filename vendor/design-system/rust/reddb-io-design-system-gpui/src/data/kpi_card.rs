use super::{Sparkline, plot::number};
use crate::{
    Appearance, Color, ContainerStep, IconName, TextRole, TypeRole as _,
    base::{Tone, feedback, parts::{line_base, measured, own_width, text_base}},
    specs::kpi_card as spec,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, px, relative, transparent_black,
};

/// A KpiCard's size, each relative to Density: `Xs` and `Sm` are dense tiles on the
/// small inset and gap (`Xs` sets the figure in the heading role), `Md` (default) is
/// the card, `Lg` opens to the large inset and gap.
pub use spec::Size as KpiCardSize;

/// The trend's height in a compact card, in md control rows: the web's `KPI_TILE_ROWS`.
const TILE_ROWS: f32 = 3.;

/// Determines whether an increase or decrease is favorable for this metric.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum KpiPolarity {
    #[default]
    HigherIsBetter,
    LowerIsBetter,
    Neutral,
}

/// How a KpiCard lays out its reading, as the web's `layout`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KpiCardLayout {
    /// The full card with the comparison copy under the figure.
    #[default]
    Default,
    /// A wallboard tile that belongs to its figure and its trend: one line for the label, the
    /// delta on the figure's line, the description beside both, and a taller trend across the card.
    Compact,
}

/// What a KpiCard's metric means, or how much it matters: the shared [`Tone`]s, then the two
/// that name no state, as the web's `tone`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KpiCardTone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
    /// The Brand's accent, for the one metric a view leads with.
    Primary,
    /// The page's ink, for a metric set apart without a colour.
    Secondary,
}

impl From<Tone> for KpiCardTone {
    fn from(tone: Tone) -> Self {
        match tone {
            Tone::Neutral => Self::Neutral,
            Tone::Info => Self::Info,
            Tone::Success => Self::Success,
            Tone::Warning => Self::Warning,
            Tone::Danger => Self::Danger,
        }
    }
}

/// How strongly a KpiCard draws its tone, as the web's `variant`. A neutral card has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KpiCardVariant {
    /// A tint under the page's ink, with the edge and the chart in the tone.
    #[default]
    Tinted,
    /// A solid fill under the ink that reads on it.
    Filled,
}

/// The colours a tone gives a card, from the same roles as the web recipe's `TINTED` and
/// `FILLED`. A tint is laid on the card's own surface, so it is the same whatever holds the card.
struct Materials {
    ground: Color,
    edge: Option<Color>,
    /// The figure and the change.
    ink: Color,
    /// The label and the description.
    words: Color,
    /// The chart and the progress line; a neutral card leaves them to the Series.
    mark: Option<Color>,
    track: Color,
}

impl Materials {
    fn new(a: &Appearance, tone: KpiCardTone, variant: KpiCardVariant) -> Self {
        let palette = a.palette();
        let raised = palette.raised;
        let feedback = |tone| {
            let colors = feedback::colors(a, tone);
            let fill = if tone == Tone::Danger { colors.fill } else { colors.fill_active };
            let fill = fill.unwrap_or(colors.foreground);
            (colors.surface.mix(0.6, raised), colors.border, fill, colors.on_fill.unwrap_or(palette.canvas))
        };
        let (ground, mark, fill, on_fill) = match tone {
            KpiCardTone::Neutral => {
                return Self {
                    ground: raised,
                    // The Spec's muted edge, as the web's `border-muted`.
                    edge: Some(palette.border_muted()),
                    ink: palette.ink,
                    words: palette.muted,
                    mark: None,
                    track: palette.border_muted(),
                };
            }
            KpiCardTone::Info => feedback(Tone::Info),
            KpiCardTone::Success => feedback(Tone::Success),
            KpiCardTone::Warning => feedback(Tone::Warning),
            KpiCardTone::Danger => feedback(Tone::Danger),
            // A red ground is what danger looks like, so the accent keeps the plain one.
            KpiCardTone::Primary => (raised, palette.primary, palette.primary, palette.on_primary),
            KpiCardTone::Secondary => (palette.state_subtle().mix(1., raised), palette.muted, palette.ink, palette.canvas),
        };
        match variant {
            KpiCardVariant::Tinted => Self {
                ground,
                edge: Some(mark.alpha(0.4)),
                ink: palette.ink,
                words: palette.muted,
                mark: Some(mark),
                track: palette.border_muted(),
            },
            KpiCardVariant::Filled => Self {
                ground: fill,
                edge: None,
                ink: on_fill,
                words: on_fill,
                mark: Some(on_fill.mix(0.8, fill)),
                track: on_fill.mix(0.2, fill),
            },
        }
    }
}

/// The direction of a live update, marked by a dot beside the figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KpiTick {
    Up,
    Down,
    Flat,
}

/// A labeled KPI reading with optional trend and comparison.
#[derive(IntoElement)]
pub struct KpiCard {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    value: SharedString,
    delta: Option<f64>,
    delta_label: SharedString,
    delta_suffix: SharedString,
    polarity: KpiPolarity,
    description: Option<SharedString>,
    sparkline: Option<Sparkline>,
    action: Option<AnyElement>,
    tone: KpiCardTone,
    variant: KpiCardVariant,
    layout: KpiCardLayout,
    size: KpiCardSize,
    tick: Option<KpiTick>,
    progress: Option<f32>,
    /// The empty details row a MetricStrip's subgrid leaves under a bare reading.
    empty_row: Option<gpui_kit::Pixels>,
}

impl KpiCard {
    /// Creates a card from a label and a caller-formatted measurement.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            value: value.into(),
            delta: None,
            delta_label: "versus previous period".into(),
            delta_suffix: "%".into(),
            polarity: KpiPolarity::HigherIsBetter,
            description: None,
            sparkline: None,
            action: None,
            tone: KpiCardTone::Neutral,
            variant: KpiCardVariant::Tinted,
            layout: KpiCardLayout::Default,
            size: KpiCardSize::Md,
            tick: None,
            progress: None,
            empty_row: None,
        }
    }

    /// Whether the card draws a row under its reading: the comparison or a description, or the
    /// trend of a compact tile.
    pub(super) fn has_details(&self) -> bool {
        match self.layout {
            KpiCardLayout::Default => self.delta.is_some() || self.description.is_some(),
            // The tile's head holds both, so only the trend stands under it.
            KpiCardLayout::Compact => self.sparkline.is_some(),
        }
    }

    /// The gap between the card's rows, at its size and layout.
    pub(super) fn row_gap(&self, a: &Appearance) -> gpui_kit::Pixels {
        if self.layout == KpiCardLayout::Compact {
            return a.spatial().gap_sm();
        }
        spec::resolve(spec::Props { size: self.size }).root.resolve_gap(a).unwrap_or_default()
    }

    /// Ends the card with an empty details row this high, after its row gap.
    pub(super) fn empty_row(mut self, height: gpui_kit::Pixels) -> Self {
        self.empty_row = Some(height);
        self
    }

    /// Colours the card by what the metric means: a [`Tone`], or `Primary` and `Secondary` for
    /// one that leads without being a state.
    pub fn tone(mut self, tone: impl Into<KpiCardTone>) -> Self {
        self.tone = tone.into();
        self
    }

    /// Sets how strongly the tone is drawn. Defaults to `Tinted`; keep `Filled` for the one card
    /// a view leads with.
    pub fn variant(mut self, variant: KpiCardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the card's inset, rhythm and figure role, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: KpiCardSize) -> Self {
        self.size = size;
        self
    }

    /// Chooses the full card or the compact wallboard tile.
    pub fn layout(mut self, layout: KpiCardLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Switches to a compact wallboard/NOC layout with inline delta and tighter insets.
    pub fn compact(self, compact: bool) -> Self {
        self.layout(if compact { KpiCardLayout::Compact } else { KpiCardLayout::Default })
    }

    /// Marks a live update beside the figure: up in the success fill, down in the warning
    /// fill; `Flat` draws nothing.
    pub fn tick(mut self, tick: KpiTick) -> Self {
        self.tick = Some(tick);
        self
    }

    /// Adds a hairline bottom SLA/target progress meter (`0.0..=100.0`).
    pub fn progress(mut self, pct: f32) -> Self {
        self.progress = pct.is_finite().then(|| pct.clamp(0.0, 100.0));
        self
    }

    /// Adds a signed change and its comparison period. Non-finite changes are omitted.
    pub fn delta(mut self, value: f64, comparison: impl Into<SharedString>) -> Self {
        self.delta = value.is_finite().then_some(value);
        self.delta_label = comparison.into();
        self
    }

    /// The comparison context shown and read after the delta. Defaults to
    /// `versus previous period`.
    pub fn delta_label(mut self, label: impl Into<SharedString>) -> Self {
        self.delta_label = label.into();
        self
    }

    /// Replaces the default percent suffix, for example with " ms" or " pp".
    pub fn delta_suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.delta_suffix = suffix.into();
        self
    }

    /// Sets how to interpret the signed change for this metric.
    pub fn polarity(mut self, polarity: KpiPolarity) -> Self {
        self.polarity = polarity;
        self
    }

    /// Adds supporting text below the main reading. In the compact layout it stands at the top end
    /// of the card, smaller, and breaks into two lines at the first ` · `. A card narrower than
    /// 20rem sets it below the reading, or leaves it to screen readers when a trend needs the
    /// room. Do not repeat the delta in it.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds an application-owned control at the foot of the card.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Places an axis-free trend beside the reading.
    pub fn sparkline(mut self, sparkline: Sparkline) -> Self {
        self.sparkline = Some(sparkline);
        self
    }
}

impl RenderOnce for KpiCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let palette = a.palette();
        let slots = spec::resolve(spec::Props { size: self.size });
        let compact = self.layout == KpiCardLayout::Compact;
        let neutral = self.tone == KpiCardTone::Neutral;
        let filled = !neutral && self.variant == KpiCardVariant::Filled;
        let Materials { ground, edge, ink: value, words: note, mark, track } = Materials::new(a, self.tone, self.variant);
        let label = note;
        let spacing = a.spatial();
        let gap = spacing.gap_sm();
        let name = format!("{}, {}", self.label, self.value);
        // The tone has said its piece in the card, so the change keeps the figure's ink, as on the web.
        let change = self.delta.map(|delta| {
            let (trend, figure, meaning, color) = delta_presentation(a, delta, &self.delta_suffix, self.polarity);
            (trend, figure, meaning, if neutral { color } else { value })
        });
        // Compact sets the change in the mono face, which carries the arrows, so it keeps
        // them as text; the default sets it in the label role and draws the trend, as the
        // web does. The accessible name reads the figure, never the arrow.
        let delta_text = |(trend, figure, meaning, color): &(IconName, String, &'static str, Color),
                          delta_label: &SharedString,
                          drawn: bool| {
            let glyph = match trend {
                IconName::ArrowUp => "↑",
                IconName::ArrowDown => "↓",
                _ => "→",
            };
            let el = div()
                .id("delta")
                .test_support()
                .role(Role::Label)
                .aria_label(format!("{figure}, {meaning}, {delta_label}"))
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                // The web's `numeric`: the figure keeps its width as the digits change.
                .font_features(crate::tabular_figures())
                .text_color(color.gpui());
            if drawn {
                el.flex()
                    .items_center()
                    .gap(a.spatial().gap_sm())
                    .child(trend.render(a.text_size(a.label_role())))
                    .child(figure.clone())
            } else {
                el.flex().items_center().gap(a.spatial().gap_sm()).child(glyph).child(figure.clone())
            }
        };
        // The compact tile sets its label in tracked capitals, as the web's
        // `uppercase tracking-wide`: the Spaced face, through the Spec slot.
        let mut label_slot = slots.label;
        let label_text = if compact {
            label_slot.tracking = Some(crate::specs::SpecTracking::Wide);
            SharedString::from(self.label.to_uppercase())
        } else {
            self.label
        };
        let label_line = if compact {
            Appearance::whole_line(a.text_size(TextRole::Caption), 1.25)
        } else {
            a.text_line_height(TextRole::Caption)
        };
        let label_el = label_slot.apply(div(), a).line_height(label_line).min_w_0().text_color(label.gpui()).child(
            div().min_w_0().truncate().child(label_text),
        );
        // The compact tile answers to its own width, as the web's `@container/kpi-card`.
        let width = own_width(&self.id, window, cx);
        let measure = *width.read(cx);
        let reaches = |step| measure.is_none_or(|width| width >= a.container(step));
        // The figure: the Spec's role, or the heading role in a tile too narrow for a long one.
        let mut value_slot = slots.value;
        if compact {
            if !reaches(ContainerStep::ThreeXs) {
                value_slot.type_role = Some(crate::specs::SpecTypeRole::Heading);
            } else if self.size == KpiCardSize::Xl && !reaches(ContainerStep::Xs) {
                value_slot.type_role = Some(crate::specs::SpecTypeRole::Title);
            }
            value_slot.weight = Some(crate::specs::SpecWeight::Bold);
        }
        let value_role = value_slot.resolve_role(a).unwrap_or(TextRole::Title);
        let value_line = if compact {
            Appearance::whole_line(a.text_size(value_role), a.tight_line_height())
        } else {
            a.text_line_height(value_role)
        };
        // Where the figure's letters sit in its line, for what the web sets on their baseline.
        let value_base = line_base(a.text_family(value_role), a.text_size(value_role), value_line, window);
        let tick = self.tick.filter(|tick| *tick != KpiTick::Flat).map(|tick| {
            let fill = feedback::colors(a, if tick == KpiTick::Up { Tone::Success } else { Tone::Warning });
            let fill = if filled { value } else { fill.fill.unwrap_or(fill.foreground) };
            div()
                .flex_none()
                .mt(value_base - px(6.))
                .size(px(6.))
                .rounded_full()
                .bg(fill.gpui())
        });
        let figure = div()
            .flex()
            .min_w_0()
            .items_start()
            .gap(gap)
            .child(
                value_slot
                    .apply(div(), a)
                    .line_height(value_line)
                    .id("kpi-value")
                    .test_support()
                    .text_color(value.gpui())
                    .child(self.value),
            )
            .children(tick);
        let reading = if compact {
            let wide = reaches(ContainerStep::Xs);
            // The change stands on the figure's baseline, in the mono face. Both are set from
            // the foot of the line, so a change that wraps carries no room of the figure's.
            let under = value_line - value_base;
            let delta_under =
                a.text_line_height(TextRole::Caption) - text_base(a, TextRole::Caption, a.mono_family(), window);
            let delta = change.as_ref().map(|c| {
                a.text(TextRole::Caption)
                    .flex_none()
                    .font_family(a.mono_family())
                    .mb((under - delta_under).max(px(0.)))
                    .child(delta_text(c, &self.delta_label, false))
            });
            let figure = figure.flex_none().when(delta.is_some(), |el| el.mb((delta_under - under).max(px(0.))));
            let line = div().flex().items_end().gap_x(spacing.gap_md()).child(figure).children(delta);
            // The figure's line sets the column's least width: the label is cut and the words
            // wrap before it does.
            let column = div()
                .flex()
                .flex_col()
                .flex_auto()
                .when(wide, |column| column.flex_shrink_0())
                .child(label_el.w(px(0.)).min_w_full())
                .child(if wide { line } else { line.flex_wrap() });
            // With no room beside the figure, the words give theirs to the trend.
            let words = self.description.as_ref().filter(|_| wide || self.sparkline.is_none()).map(|description| {
                let (first, rest) = description_parts(description);
                let el = div().note_role(a).id("kpi-description").test_support().text_color(note.gpui());
                if wide {
                    // The first line shares the label's baseline.
                    let face = a.text_family(TextRole::Caption);
                    let (size, line) = a.note_text();
                    let label = line_base(face.clone(), a.text_size(TextRole::Caption), label_line, window);
                    return el
                        .flex_shrink(1.)
                        .min_w_0()
                        .max_w(relative(0.5))
                        .mt((label - line_base(face, size, line, window)).max(px(0.)))
                        .text_right()
                        .child(first)
                        .children(rest.map(|rest| div().child(rest)));
                }
                let first = if rest.is_some() { format!("{first}\u{a0}· ").into() } else { first };
                el.flex()
                    .flex_wrap()
                    .child(div().max_w_full().child(first))
                    .children(rest.map(|rest| div().max_w_full().child(rest)))
            });
            let head = div().flex().child(column).children(words);
            let head = if wide { head.items_start().gap(spacing.gap_md()) } else { head.flex_col() };
            measured(head.w_full().min_w_0(), width)
        } else {
            // The web's reading column sets the figure straight under its label.
            div().flex().flex_col().min_w_0().flex_1().child(label_el).child(figure)
        };
        let progress_bar = self.progress.map(|pct| {
            div()
                .flex_none()
                .mt_auto()
                .w_full()
                .h(gpui_kit::px(2.0))
                .rounded_full()
                .bg(track.gpui())
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(pct / 100.0))
                        .bg(mark.unwrap_or_else(|| a.series_color(crate::SeriesRole::One)).gpui()),
                )
        });
        let context = (!compact).then_some(change.as_ref()).flatten().map(|c| {
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .justify_between()
                .gap(spacing.gap_md())
                .child(a.text(a.label_role()).child(delta_text(c, &self.delta_label, true)))
                .child(
                    a.text(TextRole::Caption)
                        .text_color(note.gpui())
                        .child(self.delta_label.clone()),
                )
        });
        let words = self.description.clone();
        let description = self.description.filter(|_| !compact);
        let details = (context.is_some() || description.is_some()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(spacing.gap_md())
                .children(context)
                .children(description.map(|description| {
                    a.text(TextRole::Caption)
                        .text_color(note.gpui())
                        .child(description)
                }))
        });
        let unseen = self.sparkline.as_ref().filter(|_| compact && !reaches(ContainerStep::Xs)).and(words);
        // A toned card's trend is drawn in its mark.
        let trend = self.sparkline.map(|chart| match mark {
            Some(mark) => chart.bare().mark(mark),
            None => chart.bare(),
        });
        // On a fill the control keeps the page's ink, so it brings the page's ground with it.
        let action = self.action.map(|action| {
            if filled {
                let ground = div().rounded(a.radius()).bg(palette.canvas.gpui()).text_color(palette.ink.gpui());
                div().flex().child(ground.child(action)).into_any_element()
            } else {
                action
            }
        });
        let mut root = slots.root.apply(div(), a);
        if compact {
            root = root.p(spacing.inset_sm()).gap(gap);
        }
        let card = root
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(name)
            .when_some(unseen, |card, words| card.aria_description(words))
            .h_full()
            .flex_col()
            .border_color(edge.map_or_else(transparent_black, Color::gpui))
            .bg(ground.gpui())
            .text_color(value.gpui())
            .child(
                if compact {
                    div().flex().flex_col().gap(gap).child(reading).children(
                        trend.map(|chart| div().w_full().min_w_0().child(chart.tile(TILE_ROWS))),
                    )
                } else {
                    div().flex().flex_1().items_start().gap(spacing.gap_md()).child(reading).children(
                        trend.map(|chart| div().w(relative(0.32)).min_w_0().self_center().child(chart)),
                    )
                },
            )
            .children(details)
            .children(action)
            .children(progress_bar)
            .children(self.empty_row.map(|height| div().flex_none().h(height)));
        // The Spec's hover lift follows a box that stays put, so the strip the card rises from stays its own.
        crate::base::motion::hover_lift_shell(card).h_full()
    }
}

/// The two lines a compact card gives its description: what comes before the first ` · `, and
/// the rest, as the web's `kpiDescriptionParts`.
fn description_parts(description: &SharedString) -> (SharedString, Option<SharedString>) {
    match description.split_once(" · ") {
        Some((first, rest)) => (first.to_owned().into(), Some(rest.to_owned().into())),
        None => (description.clone(), None),
    }
}

fn delta_presentation(
    a: &Appearance,
    delta: f64,
    suffix: &str,
    polarity: KpiPolarity,
) -> (IconName, String, &'static str, Color) {
    let (trend, figure) = if delta > 0. {
        (IconName::ArrowUp, format!("+{}{suffix}", number(delta)))
    } else if delta < 0. {
        (IconName::ArrowDown, format!("{}{suffix}", number(delta)))
    } else {
        (IconName::ArrowRight, format!("0{suffix}"))
    };
    let palette = a.palette();
    let (meaning, color) = if delta == 0. || polarity == KpiPolarity::Neutral {
        (
            if delta == 0. { "Unchanged" } else { "Change" },
            palette.muted,
        )
    } else if (delta > 0.) == (polarity == KpiPolarity::HigherIsBetter) {
        ("Improvement", palette.success)
    } else {
        ("Regression", palette.danger)
    };
    (trend, figure, meaning, color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Pixels, Render, WindowOptions, open_window, platform, px};
    use std::sync::Arc;

    /// A compact card with a trend at a width, for what the tile does with its room.
    struct Tile(Appearance, Pixels);

    impl Render for Tile {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.0;
            let trend = Sparkline::new(a, "trend", "Daily tokens", [1., 4., 2.]);
            div().w(self.1).child(
                KpiCard::new(a, "tokens", "Tokens", "694")
                    .compact(true)
                    .delta(12.4, "vs previous 7 days")
                    .description("7 active days · avg 99/day")
                    .sparkline(trend),
            )
        }
    }

    /// The figure and the trend take about 70% of a compact tile, and the words never add a line.
    #[test]
    fn a_compact_tile_belongs_to_its_figure_and_its_trend() {
        for (width, words) in [(px(440.), true), (px(200.), false)] {
            let mut app = HeadlessAppContext::with_asset_source(
                platform::current_platform(true).text_system(),
                Arc::new(crate::Assets),
            );
            let (handle, a) = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Light);
                let a2 = a.clone();
                let options = WindowOptions { show: false, focus: false, ..Default::default() };
                let window = open_window(options, cx, move |_, cx| cx.new(|_| Tile(a2, width))).unwrap();
                (window.0, a)
            });
            app.update_window(handle, |_, window, cx| {
                // The first frame measures the tile; the next one answers to it.
                window.render_frame(cx);
                window.render_frame(cx);
                let card = window.find("tokens").bounds();
                let value = window.find("kpi-value").bounds();
                let delta = window.find("delta").bounds();
                let trend = a.spatial().control_height_md() * TILE_ROWS;
                assert!((value.size.height + trend) / card.size.height >= 0.7, "{width:?}: {card:?}");
                assert!(delta.origin.x > value.right() && delta.bottom() <= value.bottom() + px(2.), "{width:?}");
                assert_eq!(window.try_find("kpi-description").is_some(), words, "{width:?}");
            })
            .unwrap();
        }
    }

    /// Every tone keeps its words at 4.5:1 and its chart at 3:1, on a tint and on a fill.
    #[test]
    fn every_tone_reads_tinted_and_filled_in_both_schemes() {
        use KpiCardTone::*;
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        for scheme in [Scheme::Light, Scheme::Dark] {
            let a = app.update(|cx| Appearance::initialize(cx, scheme));
            for tone in [Neutral, Info, Success, Warning, Danger, Primary, Secondary] {
                for variant in [KpiCardVariant::Tinted, KpiCardVariant::Filled] {
                    let materials = Materials::new(&a, tone, variant);
                    let on_ground = |color: Color| feedback::contrast(color.gpui(), materials.ground.gpui());
                    for (words, color) in [("figure", materials.ink), ("words", materials.words)] {
                        let ratio = on_ground(color);
                        assert!(ratio >= 4.5, "{scheme:?} {tone:?} {variant:?} {words}: {ratio:.2}");
                    }
                    if let Some(mark) = materials.mark {
                        let ratio = on_ground(mark);
                        assert!(ratio >= 3., "{scheme:?} {tone:?} {variant:?} mark: {ratio:.2}");
                    }
                }
            }
        }
    }

    struct Card(Appearance);

    impl Render for Card {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(480.)).child(KpiCard::new(&self.0, "queries", "Queries", "1,420"))
        }
    }

    /// The web's reading column: the figure straight under its label, inside the md inset.
    #[test]
    fn the_figure_sits_straight_under_its_label_as_the_webs() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let a2 = a.clone();
            let window = open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                move |_, cx| cx.new(|_| Card(a2)),
            )
            .unwrap();
            (window.0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let card = window.find("queries").bounds();
            let value = window.find("kpi-value").bounds();
            let s = a.spatial();
            assert_eq!(value.origin.y - card.origin.y, s.inset_md() + px(1.) + a.text_line_height(TextRole::Caption));
            assert_eq!(card.size.height, (s.inset_md() + px(1.)) * 2. + a.text_line_height(TextRole::Caption) + a.text_line_height(TextRole::Title));
        })
        .unwrap();
    }
}
