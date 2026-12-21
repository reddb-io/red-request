//! High-density wallboard & NOC dashboard primitives for GPUI (3-way parity):
//! `GaugeChart`, `DashboardGrid`, and `DashboardToolbar`.

use super::geometry::{drawn, share};
use crate::base::{Tone, feedback};
use crate::viz_core::{CompactUnit, format_compact_number};
use crate::specs::dashboard_grid as grid_spec;
use crate::specs::gauge_chart as gauge_spec;
use crate::specs::dashboard_toolbar as toolbar_spec;
use crate::{Appearance, Color, SeriesRole, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, PathBuilder, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, TextRun, Window,
    base::Toggle, canvas, div, font, point, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// Explicit chart color source mirroring Web `ColorToken` (Brand, Theme primary/secondary,
/// feedback tones, series roles, or custom color).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartColor {
    Series(SeriesRole),
    Primary,
    Brand,
    Secondary,
    Success,
    Warning,
    Danger,
    Info,
    Custom(Color),
}

impl ChartColor {
    pub fn resolve(self, a: &Appearance) -> Color {
        let p = a.palette();
        match self {
            ChartColor::Series(role) => a.series_color(role),
            ChartColor::Primary | ChartColor::Brand => p.primary,
            ChartColor::Secondary => a.series_color(SeriesRole::Two),
            ChartColor::Success => p.success,
            ChartColor::Warning => a.series_color(SeriesRole::Two),
            ChartColor::Danger => p.danger,
            ChartColor::Info => a.series_color(SeriesRole::One),
            ChartColor::Custom(c) => c,
        }
    }
}

/// Scoped dashboard chart palette preset mirroring Web `ChartColorPreset`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartColorPreset {
    #[default]
    Series,
    Brand,
    Theme,
    Monochrome,
}

/// A GaugeChart's size, relative to Density: `Xs` (the compact tile), `Sm`, `Md` (default)
/// or `Lg`. The shared Spec owns each size's inset and rhythm; the arc's height follows it.
pub type GaugeChartSize = gauge_spec::Size;

/// The arc's height at each size, as the web's `GAUGE_CHART_PLOT_HEIGHTS`.
fn gauge_plot_height(size: GaugeChartSize) -> Pixels {
    px(match size {
        GaugeChartSize::Xs => 80.,
        GaugeChartSize::Sm => 104.,
        GaugeChartSize::Md => 128.,
        GaugeChartSize::Lg => 160.,
    })
}

/// High-density radial saturation gauge for real-time NOC/TV wallboards.
///
/// It draws the web's arc: a 190Â° track with warning and danger bands, the value arc
/// in the tone's fill, an optional target dot, and the value and range inside.
#[derive(IntoElement)]
pub struct GaugeChart {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    subtitle: Option<SharedString>,
    value: f64,
    min: f64,
    max: f64,
    warning_at: f64,
    danger_at: f64,
    target: Option<f64>,
    unit: CompactUnit,
    color: Option<ChartColor>,
    size: GaugeChartSize,
}

impl GaugeChart {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f64,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            subtitle: None,
            value,
            min: 0.0,
            max: 100.0,
            warning_at: 70.0,
            danger_at: 88.0,
            target: None,
            unit: CompactUnit::Percent,
            color: None,
            size: GaugeChartSize::Md,
        }
    }

    pub fn color(mut self, color: ChartColor) -> Self {
        self.color = Some(color);
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn thresholds(mut self, warning_at: f64, danger_at: f64) -> Self {
        self.warning_at = warning_at;
        self.danger_at = danger_at;
        self
    }

    /// An SLA target: a dot on the arc, and `tgt` in place of the status tag.
    pub fn target(mut self, target: f64) -> Self {
        self.target = Some(target);
        self
    }

    pub fn unit(mut self, unit: CompactUnit) -> Self {
        self.unit = unit;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// The card's inset, rhythm and arc height. `Xs` hides the subtitle.
    pub fn size(mut self, size: GaugeChartSize) -> Self {
        self.size = size;
        self
    }

    /// The compact wallboard tile: `size(GaugeChartSize::Xs)`.
    pub fn compact(mut self, compact: bool) -> Self {
        self.size = if compact { GaugeChartSize::Xs } else { GaugeChartSize::Md };
        self
    }
}

/// The web's SVG geometry: a 160 Ã— 94 view box, the arc centred at (80, 68).
mod gauge_geometry {
    pub const VIEW_W: f32 = 160.;
    pub const VIEW_H: f32 = 94.;
    pub const CX: f32 = 80.;
    pub const CY: f32 = 68.;
    pub const RADIUS: f32 = 56.;
    pub const STROKE: f32 = 11.;
    pub const START_DEG: f32 = -185.;
    pub const SWEEP_DEG: f32 = 190.;
}

/// One stroked arc band, as an outline filled once so translucent round caps keep one alpha.
fn gauge_band(start_deg: f32, end_deg: f32, round: bool) -> Vec<(f32, f32)> {
    use gauge_geometry::*;
    let end_deg = start_deg + (end_deg - start_deg).max(0.01);
    let half = STROKE / 2.;
    let at = |r: f32, deg: f32| {
        let rad = deg.to_radians();
        (CX + r * rad.cos(), CY + r * rad.sin())
    };
    let arc_steps = ((end_deg - start_deg).abs().ceil() as usize).max(2);
    let mut points = Vec::with_capacity(arc_steps * 2 + 40);
    for i in 0..=arc_steps {
        points.push(at(RADIUS + half, start_deg + (end_deg - start_deg) * i as f32 / arc_steps as f32));
    }
    let cap = |points: &mut Vec<(f32, f32)>, deg: f32, from: f32| {
        let (x, y) = at(RADIUS, deg);
        for i in 1..18 {
            let rad = (from + 180. * i as f32 / 18.).to_radians();
            points.push((x + half * rad.cos(), y + half * rad.sin()));
        }
    };
    if round {
        cap(&mut points, end_deg, end_deg);
    }
    for i in (0..=arc_steps).rev() {
        points.push(at(RADIUS - half, start_deg + (end_deg - start_deg) * i as f32 / arc_steps as f32));
    }
    if round {
        cap(&mut points, start_deg, start_deg + 180.);
    }
    points
}

fn gauge_circle(x: f32, y: f32, r: f32) -> Vec<(f32, f32)> {
    (0..48)
        .map(|i| {
            let rad = (i as f32 * 7.5).to_radians();
            (x + r * rad.cos(), y + r * rad.sin())
        })
        .collect()
}

#[derive(Clone, Copy)]
enum GaugeAnchor {
    /// The text's middle sits on the point, as SVG `dominant-baseline="middle"`.
    Middle,
    /// The text's baseline sits on the point.
    Baseline,
}

struct GaugeText {
    text: SharedString,
    x: f32,
    y: f32,
    anchor: GaugeAnchor,
    size: Pixels,
    weight: FontWeight,
    color: Hsla,
}

impl RenderOnce for GaugeChart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        use gauge_geometry::*;
        let a = &self.appearance;
        let p = a.palette();
        let slots = gauge_spec::resolve(gauge_spec::Props { size: self.size });
        let span = (self.max - self.min).max(1e-9);
        let fraction = drawn(share(self.value - self.min, span)) as f32;
        let warn = drawn(share(self.warning_at - self.min, span)) as f32;
        let danger = (drawn(share(self.danger_at - self.min, span)) as f32).max(warn);
        let tone_fill = |tone: Tone| {
            let colors = feedback::colors(a, tone);
            colors.fill.unwrap_or(colors.foreground).gpui()
        };
        // The arc stops at the range; the readout and the tone follow the value.
        let (tone, tag) = if !self.value.is_finite() {
            (Tone::Success, "â€”")
        } else if self.value >= self.danger_at {
            (Tone::Danger, "CRIT")
        } else if self.value >= self.warning_at {
            (Tone::Warning, "WARN")
        } else {
            (Tone::Success, "OK")
        };
        let fill_color = self.color.map_or_else(|| tone_fill(tone), |c| c.resolve(a).gpui());
        let formatted = format_compact_number(self.value, self.unit);
        let tag: SharedString = match self.target {
            Some(target) => format!("tgt {}", format_compact_number(target, self.unit)).into(),
            None => tag.into(),
        };

        let deg = |share: f32| START_DEG + share * SWEEP_DEG;
        let mut bands: Vec<(Vec<(f32, f32)>, Hsla)> =
            vec![(gauge_band(deg(0.), deg(1.), true), p.sunken.gpui())];
        if danger - warn > 0.01 {
            bands.push((gauge_band(deg(warn), deg(danger), false), tone_fill(Tone::Warning).opacity(0.22)));
        }
        if 1. - danger > 0.01 {
            bands.push((gauge_band(deg(danger), deg(1.), true), tone_fill(Tone::Danger).opacity(0.25)));
        }
        if fraction > 0.001 {
            bands.push((gauge_band(deg(0.), deg(fraction.max(0.01)), true), fill_color));
        }
        if let Some(target) = self.target.filter(|t| t.is_finite()) {
            let rad = deg(drawn(share(target - self.min, span)) as f32).to_radians();
            let (x, y) = (CX + RADIUS * rad.cos(), CY + RADIUS * rad.sin());
            bands.push((gauge_circle(x, y, 3.8 + 0.8), p.canvas.gpui()));
            bands.push((gauge_circle(x, y, 3.8 - 0.8), p.ink.gpui()));
        }
        let texts = [
            GaugeText {
                text: formatted.clone().into(),
                x: CX,
                y: 60.,
                anchor: GaugeAnchor::Middle,
                size: a.text_size(TextRole::Title),
                weight: FontWeight::BOLD,
                color: p.ink.gpui(),
            },
            GaugeText {
                text: format!("{}", self.min).into(),
                x: 24.,
                y: 91.,
                anchor: GaugeAnchor::Baseline,
                size: a.text_size(TextRole::Caption),
                weight: FontWeight::NORMAL,
                color: p.muted.gpui(),
            },
            GaugeText {
                text: format!("{}", self.max).into(),
                x: 136.,
                y: 91.,
                anchor: GaugeAnchor::Baseline,
                size: a.text_size(TextRole::Caption),
                weight: FontWeight::NORMAL,
                color: p.muted.gpui(),
            },
        ];
        let mono = a.mono_family();
        let plot = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let (w, h) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
                if w <= 0. || h <= 0. {
                    return;
                }
                // `preserveAspectRatio="xMidYMid meet"`.
                let k = (w / VIEW_W).min(h / VIEW_H);
                let ox = bounds.origin.x.as_f32() + (w - VIEW_W * k) / 2.;
                let oy = bounds.origin.y.as_f32() + (h - VIEW_H * k) / 2.;
                let to = |(x, y): (f32, f32)| point(px(ox + x * k), px(oy + y * k));
                for (outline, color) in &bands {
                    let mut path = PathBuilder::fill();
                    path.move_to(to(outline[0]));
                    for &pt in &outline[1..] {
                        path.line_to(to(pt));
                    }
                    path.close();
                    if let Ok(path) = path.build() {
                        window.paint_path(path, *color);
                    }
                }
                for t in &texts {
                    let mut face = font(mono.clone());
                    face.weight = t.weight;
                    let size = t.size * k;
                    let run = TextRun { len: t.text.len(), font: face.clone(), color: t.color, ..Default::default() };
                    let line = window.text_system().shape_line(t.text.clone(), size, &[run], None);
                    let lift = match t.anchor {
                        GaugeAnchor::Baseline => px(0.),
                        GaugeAnchor::Middle => {
                            let id = window.text_system().resolve_font(&face);
                            window.text_system().x_height(id, size) / 2.
                        }
                    };
                    // SVG text: the baseline sits exactly on the point. Each shaped glyph is
                    // painted at it, so no line box rounds the baseline, whichever text
                    // layer renders (the patched one places a CSS line's baseline as Blink).
                    let start = px(ox + t.x * k) - line.width() / 2.;
                    let baseline = px(oy + t.y * k) + lift;
                    for run in &line.runs {
                        for glyph in &run.glyphs {
                            let origin = point(start + glyph.position.x, baseline);
                            let _ = window.paint_glyph(origin, run.font_id, glyph.id, size, t.color);
                        }
                    }
                }
            },
        )
        .size_full();

        let mut root = slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(format!("{}: {}", self.label, formatted))
            .child(
                slots
                    .header
                    .apply(div(), a)
                    .child(
                        slots
                            .label
                            .apply(div(), a)
                            .truncate()
                            .child(SharedString::from(self.label.to_uppercase())),
                    )
                    .child(slots.tag.apply(div(), a).flex_none().child(tag)),
            )
            .child(div().w_full().h(gauge_plot_height(self.size)).child(plot));

        if let Some(sub) = self.subtitle {
            if self.size != GaugeChartSize::Xs {
                // A flex row centres its text run with `justify_center`, as the web's `text-center`.
                root = root.child(
                    slots.subtitle.apply(div(), a).w_full().justify_center().truncate().child(sub),
                );
            }
        }
        root
    }
}

/// The gutter between a DashboardGrid's tiles, relative to Density, as the web's `size`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DashboardGridSize {
    /// The sm gap, what `dense` draws.
    Xs,
    /// The md gap (default).
    #[default]
    Sm,
    /// The lg gap.
    Md,
    /// The md layout gap.
    Lg,
}

/// High-density responsive Bento grid for NOC / TV wallboards.
#[derive(IntoElement)]
pub struct DashboardGrid {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    dense: bool,
    fullscreen: bool,
    size: Option<DashboardGridSize>,
    palette: ChartColorPreset,
    /// Tiles in display order; a keyed tile slides to its new place when the keys change.
    children: Vec<(Option<SharedString>, AnyElement)>,
}

impl DashboardGrid {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Dashboard".into(),
            dense: false,
            fullscreen: false,
            size: None,
            palette: ChartColorPreset::Series,
            children: Vec::new(),
        }
    }

    pub fn palette(mut self, palette: ChartColorPreset) -> Self {
        self.palette = palette;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The wallboard gutter: `Xs` unless a size is named.
    pub fn dense(mut self, dense: bool) -> Self {
        self.dense = dense;
        self
    }

    /// Fills its window as a TV wallboard: the base surface, the sm inset and its own scroll.
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// The gutter between tiles, relative to Density. Defaults to `Sm`, or `Xs` when dense.
    pub fn size(mut self, size: DashboardGridSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn child(mut self, element: impl IntoElement) -> Self {
        self.children.push((None, element.into_any_element()));
        self
    }

    pub fn children(mut self, elements: impl IntoIterator<Item = AnyElement>) -> Self {
        self.children.extend(elements.into_iter().map(|element| (None, element)));
        self
    }

    /// A tile with a key unique in this grid. When tiles are added, removed
    /// or reordered, each keyed tile that stays slides from where it was drawn
    /// to its new place on the motion level's settle spring, as the web grid's
    /// tiles do (`layoutFlip`). Calm and reduced motion land at once.
    pub fn keyed_child(mut self, key: impl Into<SharedString>, element: impl IntoElement) -> Self {
        self.children.push((Some(key.into()), element.into_any_element()));
        self
    }
}

impl RenderOnce for DashboardGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or(if self.dense { DashboardGridSize::Xs } else { DashboardGridSize::Sm });
        let slots = grid_spec::resolve(grid_spec::Props {
            size: match size {
                DashboardGridSize::Xs => grid_spec::Size::Xs,
                DashboardGridSize::Sm => grid_spec::Size::Sm,
                DashboardGridSize::Md => grid_spec::Size::Md,
                DashboardGridSize::Lg => grid_spec::Size::Lg,
            },
        });
        // One column, as the web grid below its first container break.
        let a = &self.appearance;
        let keys: Vec<SharedString> = self.children.iter().filter_map(|(key, _)| key.clone()).collect();
        let flip = window.use_keyed_state((self.id.clone(), "layout-flip"), cx, |_, _| crate::base::motion::LayoutFlip::default());
        flip.update(cx, |flip, _| flip.begin(&keys));
        let tiles: Vec<AnyElement> = self
            .children
            .into_iter()
            .map(|(key, element)| match key {
                Some(key) => crate::base::motion::layout_flip_item(flip.clone(), key, a, element),
                None => element,
            })
            .collect();
        let grid = slots
            .root
            .apply(div(), a)
            .flex_col()
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .children(tiles);
        if !self.fullscreen {
            return grid.into_any_element();
        }
        div()
            .id(child_id(&self.id, "wallboard"))
            .size_full()
            .overflow_y_scroll()
            .bg(a.palette().canvas.gpui())
            .p(a.spatial().inset_sm())
            .child(grid)
            .into_any_element()
    }
}

/// A DashboardToolbar's pills and actions, relative to Density, as the web's `size`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DashboardToolbarSize {
    /// The xs control height, with no block padding on the strip or its groups.
    Xs,
    /// The sm control height in the caption role (default).
    #[default]
    Sm,
    /// The md control height in the label role.
    Md,
    /// The lg control height in the label role, on the md inset.
    Lg,
}

/// One option of a DashboardToolbar facet, as the web's `DashboardFacetOption`.
#[derive(Clone, Debug, PartialEq)]
pub struct DashboardFacetOption {
    pub id: SharedString,
    pub label: SharedString,
    pub count: Option<u64>,
}

impl DashboardFacetOption {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), count: None }
    }

    /// A count shown after the label in muted ink.
    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }
}

/// A named group of toggleable filter pills, as the web's `DashboardFacet`.
#[derive(Clone, Debug, PartialEq)]
pub struct DashboardFacet {
    pub id: SharedString,
    pub label: SharedString,
    pub options: Vec<DashboardFacetOption>,
}

impl DashboardFacet {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = DashboardFacetOption>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), options: options.into_iter().collect() }
    }
}

type FacetChange = Rc<dyn Fn(&SharedString, Option<&SharedString>, &mut Window, &mut App)>;
type OnToggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Refresh = Rc<dyn Fn(u32, &mut Window, &mut App)>;
type Clear = Rc<dyn Fn(&mut Window, &mut App)>;

/// Compact single-row command toolbar for real-time NOC/wallboard dashboards.
#[derive(IntoElement)]
pub struct DashboardToolbar {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    live: bool,
    paused: bool,
    on_paused_change: Option<OnToggle>,
    refresh_ms: u32,
    refresh_options: Vec<u32>,
    on_refresh_change: Option<Refresh>,
    facets: Vec<DashboardFacet>,
    active_facets: Vec<(SharedString, SharedString)>,
    on_facet_change: Option<FacetChange>,
    on_clear: Option<Clear>,
    fullscreen: bool,
    on_fullscreen_change: Option<OnToggle>,
    chips: Vec<SharedString>,
    actions: Vec<AnyElement>,
    size: DashboardToolbarSize,
}

impl DashboardToolbar {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            subtitle: None,
            live: false,
            paused: false,
            on_paused_change: None,
            refresh_ms: 1000,
            refresh_options: vec![500, 1000, 2000, 5000],
            on_refresh_change: None,
            facets: Vec::new(),
            active_facets: Vec::new(),
            on_facet_change: None,
            on_clear: None,
            fullscreen: false,
            on_fullscreen_change: None,
            chips: Vec::new(),
            actions: Vec::new(),
            size: DashboardToolbarSize::Sm,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Shows the Live/Paused pill, `paused` when the stream is held.
    pub fn live(mut self, paused: bool) -> Self {
        self.live = true;
        self.paused = paused;
        self
    }

    /// Whether the live stream is held, as the web's `paused`; `live` shows the pill.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Makes the Live/Paused pill a toggle; it reports the next paused state.
    pub fn on_paused_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_paused_change = Some(Rc::new(change));
        self
    }

    /// The active refresh interval in milliseconds. Defaults to 1000.
    pub fn refresh_ms(mut self, ms: u32) -> Self {
        self.refresh_ms = ms;
        self
    }

    /// The selectable refresh intervals in milliseconds. Defaults to 500, 1000, 2000 and 5000.
    pub fn refresh_options(mut self, options: impl IntoIterator<Item = u32>) -> Self {
        self.refresh_options = options.into_iter().collect();
        self
    }

    /// Shows the refresh cadence group while live; it reports the chosen interval.
    pub fn on_refresh_change(mut self, change: impl Fn(u32, &mut Window, &mut App) + 'static) -> Self {
        self.on_refresh_change = Some(Rc::new(change));
        self
    }

    /// Faceted filter groups drawn as toggleable pills.
    pub fn facets(mut self, facets: impl IntoIterator<Item = DashboardFacet>) -> Self {
        self.facets = facets.into_iter().collect();
        self
    }

    /// The active option of each facet, as `(facet id, option id)` pairs.
    pub fn active_facets(
        mut self,
        active: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>,
    ) -> Self {
        self.active_facets = active.into_iter().map(|(f, o)| (f.into(), o.into())).collect();
        self
    }

    /// Reports a toggled facet option; `None` clears that facet.
    pub fn on_facet_change(
        mut self,
        change: impl Fn(&SharedString, Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_facet_change = Some(Rc::new(change));
        self
    }

    /// Reports the `Clear (n)` action, shown while any facet is active.
    pub fn on_clear(mut self, clear: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(clear));
        self
    }

    /// Whether the TV wallboard mode is active.
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Shows the TV toggle; it reports the next fullscreen state.
    pub fn on_fullscreen_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_fullscreen_change = Some(Rc::new(change));
        self
    }

    /// Read-only filter chips after the facets, for a summary without controls.
    pub fn filter_chips(mut self, chips: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.chips = chips.into_iter().map(Into::into).collect();
        self
    }

    /// Custom trailing actions, before the TV toggle, as the web's `actions`.
    pub fn actions(mut self, actions: impl IntoIterator<Item = AnyElement>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Adds one custom trailing action.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// The pills' and actions' size, relative to Density. Defaults to `Sm`.
    pub fn size(mut self, size: DashboardToolbarSize) -> Self {
        self.size = size;
        self
    }
}

fn child_id(parent: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(std::sync::Arc::new(parent.clone()), name.into())
}

fn format_refresh(ms: u32) -> SharedString {
    if ms < 1000 {
        format!("{ms}ms").into()
    } else if ms % 1000 == 0 {
        format!("{}s", ms / 1000).into()
    } else {
        format!("{}s", ms as f32 / 1000.).into()
    }
}

impl RenderOnce for DashboardToolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let s = a.spatial();
        let slots = toolbar_spec::resolve(toolbar_spec::Props {
            size: match self.size {
                DashboardToolbarSize::Xs => toolbar_spec::Size::Xs,
                DashboardToolbarSize::Sm => toolbar_spec::Size::Sm,
                DashboardToolbarSize::Md => toolbar_spec::Size::Md,
                DashboardToolbarSize::Lg => toolbar_spec::Size::Lg,
            },
        });
        // A pill never drops under the pointer target floor, as on the web.
        let floor = |slot: &crate::specs::SpecSlot| {
            slot.resolve_min_height(a).unwrap_or(s.target_min()).max(s.target_min())
        };
        let hover = p.hover.gpui();
        let action_role = match self.size {
            DashboardToolbarSize::Xs | DashboardToolbarSize::Sm => TextRole::Caption,
            DashboardToolbarSize::Md | DashboardToolbarSize::Lg => a.label_role(),
        };
        let pill = |id: ElementId, pressed: bool| {
            slots
                .action
                .apply_styled(Toggle::new(id), a)
                .min_h(floor(&slots.action))
                .type_role_tight(a, action_role)
                .font_family(a.mono_family())
                .pressed(pressed)
                .text_color(if pressed { p.ink.gpui() } else { p.muted.gpui() })
                .when(pressed, |pill| pill.bg(p.raised.gpui()).font_weight(FontWeight::MEDIUM))
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
        };

        let mut identity = slots.identity.apply(div(), a).child(
            div()
                .min_w_0()
                .flex()
                .flex_row()
                .items_baseline()
                .gap(s.gap_sm())
                .child(
                    a.text(TextRole::Label)
                        .id(child_id(&self.id, "title"))
                        .role(Role::Heading)
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.ink.gpui())
                        .truncate()
                        .child(self.title),
                )
                .when_some(self.subtitle, |row, sub| {
                    row.child(
                        a.text(TextRole::Caption)
                            .font_family(a.mono_family())
                            .text_color(p.muted.gpui())
                            .truncate()
                            .child(sub),
                    )
                }),
        );
        if self.live {
            let tone = feedback::colors(a, if self.paused { Tone::Warning } else { Tone::Success });
            let dot = tone.fill.unwrap_or(tone.foreground).gpui();
            let paused = self.paused;
            identity = identity.child(
                slots
                    .live
                    .apply_styled(Toggle::new(child_id(&self.id, "live")), a)
                    .min_h(floor(&slots.live))
                    .pressed(paused)
                    .border_1()
                    .border_color(tone.border.gpui())
                    .bg(tone.surface.gpui())
                    .text_color(tone.foreground.gpui())
                    .when_some(self.on_paused_change, |pill, change| {
                        pill.cursor_pointer().on_change(move |next, _, window, cx| change(next, window, cx))
                    })
                    .child(div().size(px(6.)).rounded_full().bg(dot))
                    .child(if paused { "Paused" } else { "Live" }),
            );
        }

        let active = |facet: &SharedString| {
            self.active_facets.iter().find(|(f, _)| f == facet).map(|(_, o)| o.clone())
        };
        let active_count = self.facets.iter().filter(|f| active(&f.id).is_some()).count();
        let facets = (!self.facets.is_empty() || !self.chips.is_empty()).then(|| {
            let mut row = slots.facets.apply(div(), a);
            for facet in &self.facets {
                let current = active(&facet.id);
                let mut group = slots
                    .group
                    .apply(div(), a)
                    .id(child_id(&self.id, format!("facet-{}", facet.id)))
                    .role(Role::Group)
                    .aria_label(facet.label.clone())
                    .gap(s.gap_sm())
                    .child(
                        a.text(TextRole::Caption)
                            .px(s.inset_sm())
                            .font_family(a.mono_family())
                            .text_color(p.muted.gpui())
                            .child(facet.label.clone()),
                    );
                for option in &facet.options {
                    let pressed = current.as_ref() == Some(&option.id);
                    let mut button = pill(
                        child_id(&self.id, format!("facet-{}-{}", facet.id, option.id)),
                        pressed,
                    )
                    .accessibility_label(option.label.clone())
                    .child(option.label.clone())
                    .when_some(option.count, |button, count| {
                        button.child(
                            div().ml(s.gap_sm()).text_color(p.muted.gpui()).child(count.to_string()),
                        )
                    });
                    if let Some(change) = self.on_facet_change.clone() {
                        let (facet_id, option_id) = (facet.id.clone(), option.id.clone());
                        button = button.on_change(move |next, _, window, cx| {
                            change(&facet_id, next.then_some(&option_id), window, cx)
                        });
                    }
                    group = group.child(button);
                }
                row = row.child(group);
            }
            if active_count > 0 {
                let clear = self.on_clear.clone();
                row = row.child(
                    pill(child_id(&self.id, "clear"), false)
                        .text_color(p.ink.gpui())
                        .border_1()
                        .border_color(p.border.gpui())
                        .bg(p.sunken.gpui())
                        .when_some(clear, |button, clear| {
                            button.on_change(move |_, _, window, cx| clear(window, cx))
                        })
                        .child(format!("Clear ({active_count})")),
                );
            }
            for chip in &self.chips {
                row = row.child(
                    slots
                        .action
                        .apply(div(), a)
                        .min_h(floor(&slots.action))
                        .type_role_tight(a, action_role)
                        .bg(p.sunken.gpui())
                        .border_1()
                        .border_color(p.border.gpui())
                        .text_color(p.ink.gpui())
                        .child(chip.clone()),
                );
            }
            row
        });

        let mut actions = slots.actions.apply(div(), a);
        if self.live && !self.refresh_options.is_empty() {
            if let Some(change) = self.on_refresh_change.clone() {
                let mut group = slots
                    .group
                    .apply(div(), a)
                    .id(child_id(&self.id, "refresh"))
                    .role(Role::Group)
                    .aria_label("Refresh interval");
                for &ms in &self.refresh_options {
                    let change = change.clone();
                    group = group.child(
                        pill(child_id(&self.id, format!("refresh-{ms}")), self.refresh_ms == ms)
                            .on_change(move |_, _, window, cx| change(ms, window, cx))
                            .child(format_refresh(ms)),
                    );
                }
                actions = actions.child(group);
            }
        }
        actions = actions.children(self.actions);
        if let Some(change) = self.on_fullscreen_change {
            let fullscreen = self.fullscreen;
            actions = actions.child(
                pill(child_id(&self.id, "fullscreen"), fullscreen)
                    .border_1()
                    .border_color(p.border.gpui())
                    .font_weight(FontWeight::MEDIUM)
                    .bg(if fullscreen { p.raised.gpui() } else { p.sunken.gpui() })
                    .on_change(move |next, _, window, cx| change(next, window, cx))
                    .child(if fullscreen { "Exit TV" } else { "TV (F)" }),
            );
        }

        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .child(identity)
            .children(facets)
            .child(actions)
    }
}
