use super::{Sparkline, plot::number};
use crate::{Appearance, Color, IconName, TextRole, base::{Tone, feedback}, specs::kpi_card as spec};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, relative,
};

/// A KpiCard's size, each relative to Density: `Xs` and `Sm` are dense tiles on the
/// small inset and gap (`Xs` sets the figure in the heading role), `Md` (default) is
/// the card, `Lg` opens to the large inset and gap.
pub use spec::Size as KpiCardSize;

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
    /// A wallboard tile: the delta inline beside the label, tight insets.
    Compact,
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
    tone: Tone,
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
            tone: Tone::Neutral,
            layout: KpiCardLayout::Default,
            size: KpiCardSize::Md,
            tick: None,
            progress: None,
            empty_row: None,
        }
    }

    /// Whether the card draws a details row under its reading: the comparison, or a description.
    pub(super) fn has_details(&self) -> bool {
        (self.layout != KpiCardLayout::Compact && self.delta.is_some()) || self.description.is_some()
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

    /// Applies the same semantic surface, border and text roles as the web KPI card.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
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

    /// Adds supporting text below the main reading.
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
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let palette = a.palette();
        let slots = spec::resolve(spec::Props { size: self.size });
        let compact = self.layout == KpiCardLayout::Compact;
        // The neutral card keeps the Spec's muted edge, as the web's `border-muted`.
        let (surface, border, label, value) = if self.tone == Tone::Neutral {
            (palette.raised, palette.border_muted(), palette.muted, palette.ink)
        } else {
            let colors = feedback::colors(a, self.tone);
            (colors.surface, colors.border, colors.foreground, colors.foreground)
        };
        let spacing = a.spatial();
        let gap = spacing.gap_sm();
        let name = format!("{}, {}", self.label, self.value);
        let change = self.delta.map(|delta| delta_presentation(a, delta, &self.delta_suffix, self.polarity));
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
                el.child(format!("{glyph} {figure}"))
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
        let label_el = label_slot.apply(div(), a).min_w_0().text_color(label.gpui()).child(
            div().min_w_0().truncate().child(label_text),
        );
        // The figure: the Spec's role, or the heading role in the compact tile, as the web.
        let mut value_slot = slots.value;
        if compact {
            value_slot.type_role = Some(crate::specs::SpecTypeRole::Heading);
            value_slot.weight = Some(crate::specs::SpecWeight::Bold);
        }
        let tick = self.tick.filter(|tick| *tick != KpiTick::Flat).map(|tick| {
            let fill = feedback::colors(a, if tick == KpiTick::Up { Tone::Success } else { Tone::Warning });
            div()
                .flex_none()
                .size(gpui_kit::px(6.))
                .rounded_full()
                .bg(fill.fill.unwrap_or(fill.foreground).gpui())
        });
        let figure = div()
            .flex()
            .min_w_0()
            .items_baseline()
            .gap(gap)
            .child(
                value_slot
                    .apply(div(), a)
                    .id("kpi-value")
                    .test_support()
                    .text_color(value.gpui())
                    .child(self.value),
            )
            .children(tick);
        let reading = if compact {
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .flex_1()
                .gap(gap)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(gap)
                        .child(label_el)
                        .children(change.as_ref().map(|c| {
                            a.text(TextRole::Caption)
                                .font_family(a.mono_family())
                                .child(delta_text(c, &self.delta_label, false))
                        })),
                )
                .child(figure)
        } else {
            // The web's reading column sets the figure straight under its label.
            div().flex().flex_col().min_w_0().flex_1().child(label_el).child(figure)
        };
        let progress_bar = self.progress.map(|pct| {
            div()
                .w_full()
                .h(gpui_kit::px(2.0))
                .rounded_full()
                .bg(palette.sunken.gpui())
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(pct / 100.0))
                        .bg(a.series_color(crate::SeriesRole::One).gpui()),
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
                        .text_color(palette.muted.gpui())
                        .child(self.delta_label.clone()),
                )
        });
        let details = (context.is_some() || self.description.is_some()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(spacing.gap_md())
                .children(context)
                .children(self.description.map(|description| {
                    a.text(TextRole::Caption)
                        .text_color(palette.muted.gpui())
                        .child(description)
                }))
        });
        let mut root = slots.root.apply(div(), a);
        if compact {
            root = root.p(spacing.inset_sm()).gap(gap);
        }
        root.id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(name)
            .h_full()
            .flex_col()
            .border_color(border.gpui())
            .bg(surface.gpui())
            .text_color(value.gpui())
            .child(
                if compact {
                    div().flex().flex_col().gap(gap).child(reading).children(
                        self.sparkline.map(|chart| div().w_full().min_w_0().child(chart.bare())),
                    )
                } else {
                    div().flex().flex_1().items_start().gap(spacing.gap_md()).child(reading).children(
                        self.sparkline
                            .map(|chart| div().w(relative(0.32)).min_w_0().self_center().child(chart.bare())),
                    )
                },
            )
            .children(details)
            .children(self.action)
            .children(progress_bar)
            .children(self.empty_row.map(|height| div().flex_none().h(height)))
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
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform, px};
    use std::sync::Arc;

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
