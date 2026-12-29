//! Canonical spec-driven Data Visualization envelope for GPUI.
//!
//! Consumes `crate::specs::viz_frame` directly for geometry, tokens, and motion,
//! and mirrors `kits/data/src/VizFrame.svelte` and `kits/data/react/src/VizFrame.tsx`.

use crate::specs::viz_frame::{self, Props as SpecProps};
pub use crate::specs::viz_frame::{Size as VizFrameSize, Surface as VizFrameSurface};
pub use crate::viz_core::{
    CompactUnit, MinMaxAvgBucket, RingStream, TooltipPlacement, VizAnnotationTone,
    VizDensityProfile, VizDensityTier, VizEventAnnotation, VizInteraction, VizLegendPlacement,
    VizMotionLevel, VizMotionPolicy, VizReferenceLine, VizScaleMode, VizState, VizThresholdBand,
    YAxisHysteresis, compute_tooltip_placement, downsample_minmax_avg, format_compact_number,
    solve_label_collisions,
};
use super::over_page::{OverPage, over_window};
use super::{VizSyncAction, VizSyncStore, room};
use crate::base::{
    Icon, IconSize, LoadingIndicator, LoadingIndicatorSize, Tone, feedback, layer,
    motion::{morph, morph_opacity, morph_position},
    parts::{Block, quiet},
};
use crate::{Appearance, Color, IconName, MotionLevel, Plane, TextRole, on_plane};
use gpui_kit::{
    Anchor, AnyElement, App, Context, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, TextRun, Window, anchored, base::FocusTrapElement as _, canvas,
    deferred, div, font, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// One row of a VizFrame's table view, as the web's `VizTableRow`: its label and its
/// values by column, in the order they were given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VizTableRow {
    /// The row's label, its first cell.
    pub label: SharedString,
    /// The row's values by column name.
    pub values: Vec<(SharedString, SharedString)>,
}

impl VizTableRow {
    /// A row labelled `label`, with no values yet.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), values: Vec::new() }
    }

    /// The row's `value` in `column`.
    pub fn value(mut self, column: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.values.push((column.into(), value.into()));
        self
    }

    fn get(&self, column: &SharedString) -> Option<&SharedString> {
        self.values.iter().find(|(key, _)| key == column).map(|(_, value)| value)
    }
}

/// The table view's value columns, as the web's `vizTableColumns`: every column a row
/// names, in the order it is first seen.
pub fn viz_table_columns(rows: &[VizTableRow]) -> Vec<SharedString> {
    let mut columns: Vec<SharedString> = Vec::new();
    for row in rows {
        for (key, _) in &row.values {
            if !columns.contains(key) {
                columns.push(key.clone());
            }
        }
    }
    columns
}

/// The table view's rows as CSV, as the web's `serializeVizCsv`: a `Label` column, then every
/// column a row names.
pub fn viz_table_csv(rows: &[VizTableRow]) -> String {
    let cell = |text: &str| {
        if text.contains([',', '"', '\r', '\n']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text.to_owned() }
    };
    let columns = viz_table_columns(rows);
    let line = |label: &str, values: Vec<String>| {
        std::iter::once(cell(label)).chain(values).collect::<Vec<_>>().join(",")
    };
    let head = line("Label", columns.iter().map(|column| cell(column)).collect());
    let body = rows.iter().map(|row| {
        line(&row.label, columns.iter().map(|column| row.get(column).map_or_else(String::new, |value| cell(value))).collect())
    });
    std::iter::once(head).chain(body).collect::<Vec<_>>().join("\n")
}

/// A file name for what a chart exports, as the web's `slugifyFilename`.
fn file_name(title: &str, extension: &str) -> String {
    let lower = title.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).collect();
    let slug = words.join("-");
    format!("{}.{extension}", if slug.is_empty() { "visualization" } else { &slug })
}

/// Asks where to keep `text` and writes it there.
fn save_as(name: &str, text: String, cx: &mut App) {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from).unwrap_or_default();
    let downloads = home.join("Downloads");
    let asked = cx.prompt_for_new_path(if downloads.is_dir() { &downloads } else { &home }, Some(name));
    cx.spawn(async move |_| {
        if let Ok(Ok(Some(path))) = asked.await {
            _ = std::fs::write(path, text);
        }
    })
    .detach();
}

/// The web table view's fixed insets (`px-2.5`, `py-1.5` on a heading, `py-1` on a cell):
/// its rows take no Density role.
const TABLE_CELL_X: f32 = 10.;
const TABLE_HEAD_Y: f32 = 6.;
const TABLE_CELL_Y: f32 = 4.;
/// The web table view's `max-h-72`.
const TABLE_MAX_HEIGHT: f32 = 288.;

/// Resolves the unified data-visualization motion policy from an `Appearance`'s global `MotionLevel`.
pub fn viz_motion_policy(appearance: &Appearance) -> VizMotionPolicy {
    let level = match appearance.motion() {
        MotionLevel::Calm => VizMotionLevel::Calm,
        MotionLevel::Tactile => VizMotionLevel::Tactile,
        MotionLevel::Expressive => VizMotionLevel::Expressive,
        MotionLevel::Playful => VizMotionLevel::Playful,
    };
    VizMotionPolicy::for_level(level)
}

type Change<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// What a frame keeps between renders.
struct Held {
    /// It lists the rows rather than draws the chart.
    table: bool,
    scale: VizScaleMode,
    expanded: bool,
    over: OverPage,
    /// Its stage's height over the window.
    room: Option<Pixels>,
}

impl Held {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            table: false,
            scale: VizScaleMode::Linear,
            expanded: false,
            over: OverPage::new(cx),
            room: None,
        }
    }

    fn sync(&mut self, over: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.over.sync(over, window, cx);
        if !over {
            self.room = None;
        }
    }
}

/// Canonical Data Visualization container with uniform header, toolbar, stage, legend,
/// footer, and mandatory `ready | loading | empty | error | truncated` lifecycle states.
#[derive(IntoElement)]
pub struct VizFrame {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    surface: VizFrameSurface,
    size: VizFrameSize,
    state: VizState,
    state_message: Option<SharedString>,
    live: bool,
    stream_paused: bool,
    pending_count: usize,
    on_stream_paused_change: Option<Change<bool>>,
    show_scale_toggle: bool,
    scale_mode: Option<VizScaleMode>,
    on_scale_mode_change: Option<Change<VizScaleMode>>,
    store: Option<Entity<VizSyncStore>>,
    exportable: bool,
    compact: bool,
    fill_height: bool,
    expandable: bool,
    expanded: Option<bool>,
    on_expanded_change: Option<Change<bool>>,
    stats: Option<(f64, f64, f64, f64, CompactUnit)>,
    toolbar: Option<AnyElement>,
    legend: Option<AnyElement>,
    footer: Option<AnyElement>,
    table_rows: Vec<VizTableRow>,
    children: crate::Children,
}

impl VizFrame {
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
            surface: VizFrameSurface::Card,
            size: VizFrameSize::default(),
            state: VizState::Ready,
            state_message: None,
            live: false,
            stream_paused: false,
            pending_count: 0,
            on_stream_paused_change: None,
            show_scale_toggle: false,
            scale_mode: None,
            on_scale_mode_change: None,
            store: None,
            exportable: false,
            compact: false,
            fill_height: false,
            expandable: false,
            expanded: None,
            on_expanded_change: None,
            stats: None,
            toolbar: None,
            legend: None,
            footer: None,
            table_rows: Vec::new(),
            children: crate::Children::new(),
        }
    }

    /// The frame's inset, its rhythm and the title's role, each relative to Density: `Xs` a
    /// tile for a wall of charts, `Md` (default) today's card, `Xl` the one chart a view leads
    /// with. The chart inside keeps its own size.
    pub fn size(mut self, size: VizFrameSize) -> Self {
        self.size = size;
        self
    }

    /// Shows the stream's state beside the title: `Live`, or `Paused` with the samples waiting.
    pub fn live(mut self, paused: bool, pending_count: usize) -> Self {
        self.live = true;
        self.stream_paused = paused;
        self.pending_count = pending_count;
        self
    }

    /// Makes the stream's state a button; it reports the next paused state.
    pub fn on_stream_paused_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_stream_paused_change = Some(Rc::new(change));
        self
    }

    /// Shows the Lin / Log / % options in the header.
    pub fn show_scale_toggle(mut self, show: bool) -> Self {
        self.show_scale_toggle = show;
        self
    }

    /// The scale in use, when the application keeps it. Without it the frame follows its group,
    /// or keeps its own.
    pub fn scale_mode(mut self, mode: VizScaleMode) -> Self {
        self.scale_mode = Some(mode);
        self
    }

    /// Reports the scale chosen in the header.
    pub fn on_scale_mode_change(mut self, change: impl Fn(VizScaleMode, &mut Window, &mut App) + 'static) -> Self {
        self.on_scale_mode_change = Some(Rc::new(change));
        self
    }

    /// Joins a group: the header's scale is the group's.
    pub fn linked(mut self, store: &Entity<VizSyncStore>) -> Self {
        self.store = Some(store.clone());
        self
    }

    /// Offers the rows of the table view as a CSV file, where the system asks to keep it.
    pub fn exportable(mut self, exportable: bool) -> Self {
        self.exportable = exportable;
        self
    }

    /// Tight wallboard chrome: `Xs` chrome around a stage that takes the frame's spare height.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Fills a bounded parent vertically; the stage takes the spare height.
    pub fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// Adds a button that draws the frame over the whole window, its chart grown to the room
    /// there. Escape, the button or a press beside it puts it back.
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.expandable = expandable;
        self
    }

    /// Whether the frame is over the window, when the application keeps it.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Reports the frame going over the window or back into the page.
    pub fn on_expanded_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_expanded_change = Some(Rc::new(change));
        self
    }

    pub fn stats(mut self, min: f64, avg: f64, p95: f64, max: f64, unit: CompactUnit) -> Self {
        self.stats = Some((min, avg, p95, max, unit));
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn surface(mut self, surface: VizFrameSurface) -> Self {
        self.surface = surface;
        self
    }

    pub fn state(mut self, state: VizState) -> Self {
        self.state = state;
        self
    }

    pub fn state_message(mut self, message: impl Into<SharedString>) -> Self {
        self.state_message = Some(message.into());
        self
    }

    pub fn toolbar(mut self, toolbar: impl IntoElement) -> Self {
        self.toolbar = Some(toolbar.into_any_element());
        self
    }

    pub fn legend(mut self, legend: impl IntoElement) -> Self {
        self.legend = Some(legend.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// A tabular representation of the data: the toolbar gains a Chart / Table toggle, and
    /// the table view lists the rows under a sticky heading that casts the scroll shadow
    /// once a row has passed under it, as the web's.
    pub fn table_rows(mut self, rows: impl IntoIterator<Item = VizTableRow>) -> Self {
        self.table_rows = rows.into_iter().collect();
        self
    }
}

impl ParentElement for VizFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VizFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let (s, p) = (a.spatial(), a.palette());
        let held = window.use_keyed_state((self.id.clone(), "frame"), cx, |_, cx| Held::new(cx));
        let expanded = self.expanded.unwrap_or(held.read(cx).expanded);
        held.update(cx, |held, cx| held.sync(expanded, window, cx));

        // Over the window it is a panel of its own, whatever it was in the page.
        let small = matches!(self.size, VizFrameSize::Xs | VizFrameSize::Sm);
        let size = if expanded && small { VizFrameSize::Md } else { self.size };
        let surface = if expanded { VizFrameSurface::Card } else { self.surface };
        let mut slots = viz_frame::resolve(SpecProps { surface, size });
        let compact = self.compact && !expanded;
        if expanded {
            slots.root.padding = Some(crate::specs::SpecPadding::Lg);
        }
        if compact {
            let tile = viz_frame::resolve(SpecProps { surface: VizFrameSurface::Card, size: VizFrameSize::Xs });
            (slots.root.gap, slots.root.padding, slots.root.radius) = (tile.root.gap, tile.root.padding, tile.root.radius);
            (slots.header, slots.heading, slots.title, slots.subtitle) = (tile.header, tile.heading, tile.title, tile.subtitle);
        }
        // The view the toggle shows: the chart, or the table when there are rows to list.
        let has_table = !self.table_rows.is_empty();
        let table_view = has_table && held.read(cx).table;
        let part = |name: &'static str| -> ElementId { (self.id.clone(), name).into() };

        let set_expanded: Rc<dyn Fn(bool, &mut Window, &mut App)> = Rc::new({
            let (held, change) = (held.clone(), self.on_expanded_change);
            move |open, window, cx| {
                held.update(cx, |held, cx| {
                    held.expanded = open;
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(open, window, cx);
                }
            }
        });

        let live = self.live.then(|| {
            let paused = self.stream_paused;
            let text = match (paused, self.pending_count) {
                (false, _) => "Live".to_owned(),
                (true, 0) => "Paused".to_owned(),
                (true, waiting) => format!("Paused · +{waiting}"),
            };
            let tone = feedback::colors(a, if paused { Tone::Warning } else { Tone::Success });
            // A still dot: one that breathes would keep the whole window painting.
            let dot = div().flex_none().size(px(6.)).rounded_full().bg(tone.fill.unwrap_or(tone.foreground).gpui());
            let face = a
                .text(TextRole::Caption)
                .font_features(crate::tabular_figures())
                .font_weight(FontWeight::MEDIUM)
                .flex()
                .items_center()
                .gap(px(6.))
                .child(dot)
                .child(SharedString::from(text.clone()));
            let id = part("live");
            match self.on_stream_paused_change {
                Some(change) => {
                    quiet(a, id, text, Some(paused), move |window, cx| change(!paused, window, cx)).min_h(s.target_min())
                }
                None => div().id(id).test_support().role(Role::Status).aria_label(SharedString::from(text)),
            }
            .flex_none()
            .flex()
            .items_center()
            .px(s.inset_sm())
            .py(px(2.))
            .rounded_full()
            .border_1()
            .border_color(tone.border.gpui())
            .bg(tone.surface.gpui())
            .text_color(tone.foreground.gpui())
            .child(face)
        });

        let title = slots.title.apply_text(div(), a).when(compact, |title| title.truncate()).child(self.title.clone());
        let heading = slots
            .heading
            .apply(div(), a)
            .child(div().flex().items_center().gap(s.gap_md()).min_w_0().child(title).children(live))
            .children(self.subtitle.map(|subtitle| slots.subtitle.apply_text(div(), a).child(subtitle)));

        let scale = self.show_scale_toggle.then(|| {
            let mode = self
                .scale_mode
                .or_else(|| self.store.as_ref().map(|store| store.read(cx).snapshot().scale_mode))
                .unwrap_or(held.read(cx).scale);
            let options = [(VizScaleMode::Linear, "Lin"), (VizScaleMode::Log, "Log"), (VizScaleMode::Normalized, "%")];
            segments(a, part("scale"), "Scale mode").children(options.map(|(value, label)| {
                let (held, store, change) = (held.clone(), self.store.clone(), self.on_scale_mode_change.clone());
                segment(a, part(label), label, mode == value, move |window, cx| {
                    held.update(cx, |held, cx| {
                        held.scale = value;
                        cx.notify();
                    });
                    if let Some(store) = &store {
                        store.update(cx, |store, cx| store.dispatch(VizSyncAction::Scale(value), cx));
                    }
                    if let Some(change) = &change {
                        change(value, window, cx);
                    }
                })
                .font_family(a.mono_family())
            }))
        });
        let view = has_table.then(|| {
            segments(a, part("view"), "Visualization view").children([("Chart", false), ("Table", true)].map(|(label, table)| {
                let held = held.clone();
                segment(a, part(label), label, table_view == table, move |_, cx| {
                    held.update(cx, |held, cx| {
                        held.table = table;
                        cx.notify();
                    })
                })
            }))
        });
        let export = (self.exportable && has_table).then(|| {
            let (rows, title) = (self.table_rows.clone(), self.title.clone());
            chip(a, part("export-csv"), format!("Export {} as CSV", self.title), None, move |_, cx| {
                save_as(&file_name(&title, "csv"), viz_table_csv(&rows), cx)
            })
            .child("CSV")
        });
        let expand = self.expandable.then(|| {
            let set_expanded = set_expanded.clone();
            let name = if expanded { format!("Collapse {}", self.title) } else { format!("Expand {} to full screen", self.title) };
            chip(a, part("expand"), name, Some(expanded), move |window, cx| set_expanded(!expanded, window, cx))
                .child(Icon::new(a, if expanded { IconName::X } else { IconName::Maximize }).size(IconSize::Xs))
        });
        let controls = scale.is_some() || view.is_some() || export.is_some() || self.toolbar.is_some() || expand.is_some();
        let toolbar = self.toolbar;
        let header = slots.header.apply(div(), a).child(heading).children(controls.then(|| {
            slots.toolbar.apply(div(), a).children(scale).children(view).children(export).children(toolbar).children(expand)
        }));

        let message = self.state_message.unwrap_or_else(|| {
            SharedString::from(match self.state {
                VizState::Ready => "",
                VizState::Loading => "Loading visualization…",
                VizState::Empty => "No data available for this query.",
                VizState::Error => "Unable to render visualization.",
                VizState::Truncated => "Showing downsampled view for large dataset.",
            })
        });
        let mut content: Vec<AnyElement> = Vec::new();
        match self.state {
            VizState::Ready | VizState::Truncated => {
                if matches!(self.state, VizState::Truncated) {
                    content.push(
                        a.text(TextRole::Caption)
                            .id(part("state-notice"))
                            .test_support()
                            .role(Role::Status)
                            .aria_label(message.clone())
                            .flex_none()
                            .px(s.inset_sm())
                            .py(s.gap_sm())
                            .rounded(a.radius())
                            .bg(p.sunken.gpui())
                            .text_color(p.muted.gpui())
                            .child(message)
                            .into_any_element(),
                    );
                }
                if table_view {
                    content.push(table(a, &self.id, &self.table_rows, expanded, window, cx));
                } else {
                    content.extend(self.children);
                }
            }
            VizState::Loading | VizState::Empty | VizState::Error => {
                let role = if matches!(self.state, VizState::Error) { Role::Alert } else { Role::Status };
                let panel = div().id(part("state-panel")).test_support().role(role).aria_label(message.clone());
                let panel = if matches!(self.state, VizState::Loading) {
                    panel.child(LoadingIndicator::new(a, part("loading"), message).size(LoadingIndicatorSize::Small))
                } else {
                    panel.child(message)
                };
                content.push(slots.state.apply_animated(div().child(panel), part("state-panel-anim"), a).into_any_element());
            }
        }

        // The stage takes what the header and the footer leave: over the window, in a compact
        // frame and in one that fills its parent.
        let takes = expanded || compact || self.fill_height;
        let room = expanded.then(|| {
            held.read(cx).room.unwrap_or_else(|| {
                // Until it is measured: the window less the panel's insets, its header and a footer.
                let around = (s.inset_md() + s.inset_lg()) * 2. + s.control_height_md() * 3.;
                (window.viewport_size().height - around).max(px(1.))
            })
        });
        // The notice over a downsampled chart keeps its row.
        let notice = if matches!(self.state, VizState::Truncated) { a.text_line_height(TextRole::Caption) + s.gap_sm() * 3. } else { px(0.) };
        let room = room.map(|room| (room - notice).max(px(1.)));
        let stage = slots
            .stage
            .apply(div(), a)
            .id(part("stage"))
            .test_support()
            .gap(s.gap_sm())
            .when(takes, |stage| stage.flex_1().min_h_0())
            .when(expanded, |stage| {
                let held = held.clone();
                let measure = canvas(
                    move |bounds, window, cx| {
                        if held.read(cx).room != Some(bounds.size.height) {
                            let held = held.clone();
                            window.on_next_frame(move |_, cx| {
                                held.update(cx, |held, cx| {
                                    held.room = held.over.since.map(|_| bounds.size.height);
                                    cx.notify();
                                })
                            });
                        }
                    },
                    |_, _, _, _| {},
                );
                stage.relative().overflow_y_scroll().child(measure.absolute().top_0().left_0().size_full())
            })
            .children(content);
        // A tight frame and a bare one hold the inset for the chart in them, as the web's, and a
        // dense board holds it for every chart on it.
        let flush = room::flush() || (!expanded && (compact || small || self.surface == VizFrameSurface::Bare));
        let stage = room::offer(room::Room { height: room, flush }, stage);

        let footer = (self.footer.is_some() || self.stats.is_some()).then(|| {
            let stats = self.stats.map(|(min, avg, p95, max, unit)| {
                a.text(TextRole::Caption)
                    .font_family(a.mono_family())
                    .font_features(crate::tabular_figures())
                    .text_color(p.muted.gpui())
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(s.gap_lg())
                    .children([("min", min), ("avg", avg), ("p95", p95), ("max", max)].map(|(name, value)| {
                        let value = div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.ink.gpui())
                            .child(format_compact_number(value, unit));
                        div().flex().child(format!("{name}\u{a0}")).child(value)
                    }))
            });
            slots.footer.apply(div(), a).children(stats).children(self.footer)
        });

        let root = slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .aria_label(self.title.clone())
            .child(header)
            .child(stage)
            .children(self.legend.map(|legend| slots.legend.apply(div(), a).child(legend)))
            .children(footer);

        if !expanded {
            let place = canvas(move |bounds, _, cx| held.update(cx, |held, _| held.over.place = bounds), |_, _, _, _| {});
            let fills = self.fill_height;
            // The card surface's hover lift follows a box that stays put, so the strip it rises from stays its own.
            return crate::base::motion::hover_lift_shell(root.role(Role::Region).when(fills, |root| root.h_full()))
                // Beside a taller one in a row the card is as tall as the row, as the web's.
                .map(|shell| if fills { shell.h_full() } else { shell.grid().grid_cols(1) })
                .relative()
                .child(place.absolute().top_0().left_0().size_full());
        }

        // Over the window: the same element, on the same path, so the chart keeps what it was
        // drawing. It opens out of its place in the page, as the web's morph.
        let (place, focus, over) = {
            let over = &held.read(cx).over;
            (over.place, over.focus.clone(), over.since)
        };
        let step = over.zip(a.settle()).and_then(|(at, (spring, run))| {
            morph_position(spring, run, cx.background_executor().now().saturating_duration_since(at))
        });
        let step = step.filter(|_| place.size.height > px(0.));
        let viewport = window.viewport_size();
        let margin = s.inset_md();
        let close = set_expanded.clone();
        let panel = root
            .role(Role::Dialog)
            .size_full()
            .shadow(a.elevation_shadow(crate::Elevation::Overlay))
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    cx.stop_propagation();
                    close(false, window, cx);
                }
            })
            .when_some(step, |panel, step| panel.opacity(morph_opacity(step)))
            .focus_trap(self.id.clone(), &focus);
        let panel = match step {
            Some(step) => {
                window.request_animation_frame();
                morph(panel, place, step)
            }
            None => panel.into_any_element(),
        };
        let shade = step.map_or(1., |step| step.clamp(0., 1.));
        let scrim = div()
            .id(part("scrim"))
            .test_support()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(p.scrim.unwrap_or(p.ink).gpui().opacity(0.6 * shade))
            .on_click(move |_, window, cx| set_expanded(false, window, cx));
        let sheet = div()
            .absolute()
            .top(margin)
            .left(margin)
            .w((viewport.width - margin * 2.).max(px(1.)))
            .h((viewport.height - margin * 2.).max(px(1.)))
            .child(on_plane(Plane::Raised, panel));
        over_window(place.size.height, div().child(scrim).child(sheet), window)
    }
}


/// A named group of pressed-state options in the header: sunken, with an edge.
fn segments(a: &Appearance, id: ElementId, name: &'static str) -> Block {
    let p = a.palette();
    div()
        .id(id)
        .test_support()
        .role(Role::Group)
        .aria_label(name)
        .flex()
        .flex_none()
        .items_center()
        .p(px(2.))
        .rounded(a.radius())
        .border_1()
        .border_color(p.border_muted().gpui())
        .bg(p.sunken.gpui())
}

/// A header control's box: never under the touch target, as the web's `chartActionTarget`.
fn target(
    a: &Appearance,
    id: ElementId,
    name: impl Into<SharedString>,
    pressed: Option<bool>,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> Block {
    quiet(a, id, name, pressed, act)
        .text_size(a.text_size(TextRole::Caption))
        .line_height(a.text_line_height(TextRole::Caption))
        .font_family(a.text_family(TextRole::Caption))
        .font_weight(FontWeight::NORMAL)
        .flex_none()
        .min_h(a.spatial().target_min())
        .min_w(a.spatial().target_min())
        .flex()
        .items_center()
        .justify_center()
        .px(px(6.))
        .py(px(2.))
        .rounded(a.choice_radius())
}

/// One option of [`segments`]: the pressed one on the raised surface.
fn segment(
    a: &Appearance,
    id: ElementId,
    label: &'static str,
    pressed: bool,
    choose: impl Fn(&mut Window, &mut App) + 'static,
) -> Block {
    target(a, id, label, Some(pressed), choose).when(pressed, |option| option.bg(a.palette().raised.gpui())).child(label)
}

/// A control of its own in the header: sunken, with an edge.
fn chip(
    a: &Appearance,
    id: ElementId,
    name: impl Into<SharedString>,
    pressed: Option<bool>,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> Block {
    let p = a.palette();
    target(a, id, name, pressed, act).border_1().border_color(p.border_muted().gpui()).bg(p.sunken.gpui())
}

/// The web's table view: an edged, sunken region at most `max-h-72` tall, its heading on
/// the raised surface over a muted rule, the rows scrolling under it. Columns are as wide
/// as their content and share what is left over by it, as the web's auto table layout
/// does; once one row has passed under the heading, it casts the scroll shadow.
fn table(
    a: &Appearance,
    id: &ElementId,
    rows: &[VizTableRow],
    expanded: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = a.palette();
    let columns = viz_table_columns(rows);
    let caption = a.text_size(TextRole::Caption);
    let line = a.text_line_height(TextRole::Caption);
    let sans = a.text_family(TextRole::Caption);
    let mono = a.mono_family();
    // The web's table is `numeric`: every cell, the headings too, in tabular figures.
    let measure = |text: &str, family: &SharedString, weight: FontWeight| -> Pixels {
        if text.is_empty() {
            return px(0.);
        }
        let mut face = font(family.clone());
        face.weight = weight;
        face.features = crate::tabular_figures();
        let run = TextRun { len: text.len(), font: face, ..Default::default() };
        window.text_system().shape_line(SharedString::from(text.to_owned()), caption, &[run], None).width
    };
    let missing = SharedString::from("—");
    // Each column's max-content: its heading and every cell, in their faces, with the insets.
    let inset = px(TABLE_CELL_X * 2.);
    let mut widths = vec![rows.iter().fold(measure("Label", &sans, FontWeight::MEDIUM), |max, row| {
        max.max(measure(&row.label, &sans, FontWeight::MEDIUM))
    }) + inset];
    for column in &columns {
        let head = measure(column, &sans, FontWeight::MEDIUM);
        let cells = rows.iter().fold(px(0.), |max, row| {
            max.max(measure(row.get(column).unwrap_or(&missing), &mono, FontWeight::NORMAL))
        });
        widths.push(head.max(cells) + inset);
    }
    // A cell on its column's track: the max-content as its basis, growing by the same
    // weight, so the columns share the spare width in proportion, as an auto table does.
    let cell = move |width: Pixels| {
        let mut cell = div().flex_basis(width).min_w_0().px(px(TABLE_CELL_X));
        cell.style().flex_grow = Some(width.as_f32());
        cell.style().flex_shrink = Some(width.as_f32());
        cell
    };
    let head = div()
        .flex()
        .flex_none()
        .bg(p.raised.gpui())
        .text_color(p.muted.gpui())
        .font_weight(FontWeight::MEDIUM)
        .children(std::iter::once(SharedString::from("Label")).chain(columns.iter().cloned()).enumerate().map(
            |(index, heading)| {
                cell(widths[index])
                    .id((id.clone(), SharedString::from(format!("table-head-{index}"))))
                    .test_support()
                    .pt(px(TABLE_HEAD_Y))
                    .pb(px(TABLE_HEAD_Y - 1.))
                    // The web's heading rule: a muted line over the inset's last pixel, then
                    // the heading's transparent edge.
                    .border_b_1()
                    .border_color(p.border_muted().gpui())
                    .mb(px(1.))
                    .when(index > 0, |cell| cell.flex().justify_end())
                    .child(heading)
            },
        ));
    let last = rows.len().saturating_sub(1);
    let body = rows.iter().enumerate().map(|(index, row)| {
        let hover = p.hover.gpui();
        div()
            .id((id.clone(), SharedString::from(format!("table-row-{index}"))))
            .test_support()
            .flex()
            .flex_none()
            .when(index < last, |row| row.border_b_1().border_color(p.border_muted().gpui()))
            .hover(move |style| style.bg(hover))
            .child(
                cell(widths[0])
                    .py(px(TABLE_CELL_Y))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink.gpui())
                    .child(row.label.clone()),
            )
            .children(columns.iter().enumerate().map(|(column_index, column)| {
                let face = div()
                    .font_family(mono.clone())
                    .text_color(p.muted.gpui())
                    .child(row.get(column).cloned().unwrap_or_else(|| missing.clone()));
                cell(widths[column_index + 1]).py(px(TABLE_CELL_Y)).flex().justify_end().child(face)
            }))
    });
    let scroll = window.use_keyed_state((id.clone(), "table-scroll"), cx, |_, _| ScrollHandle::new()).read(cx).clone();
    // The heading's height and the first row's: the shadow comes in over one row once the
    // rows start to pass under the heading.
    let head_height = line + px(TABLE_HEAD_Y * 2. + 1.);
    let first_row = line + px(TABLE_CELL_Y * 2.) + if rows.len() > 1 { px(1.) } else { px(0.) };
    let shade = crate::base::motion::scroll_shade(a, crate::base::motion::scroll_handle_progress(&scroll, first_row), head_height);
    a.text(TextRole::Caption)
        .id((id.clone(), "table"))
        .test_support()
        .font_family(sans.clone())
        .font_features(crate::tabular_figures())
        .relative()
        .flex()
        .flex_col()
        .map(|table| if expanded { table.max_h_full() } else { table.max_h(px(TABLE_MAX_HEIGHT)) })
        .overflow_hidden()
        .rounded(a.radius())
        .border_1()
        .border_color(p.border_muted().gpui())
        .bg(p.sunken.gpui())
        .child(head)
        .child(
            div()
                .id((id.clone(), "table-rows"))
                .test_support()
                .flex()
                .flex_col()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .children(body),
        )
        .children(shade)
        .into_any_element()
}

/// One structured series/value row inside a floating translucent `VizTooltip`.
#[derive(Clone, Debug)]
pub struct VizTooltipRow {
    pub label: SharedString,
    pub value: SharedString,
    pub detail: Option<SharedString>,
    pub swatch: Option<Color>,
}

impl VizTooltipRow {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            detail: None,
            swatch: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn swatch(mut self, color: Color) -> Self {
        self.swatch = Some(color);
        self
    }
}

/// Floating translucent hover tooltip for GPUI Data Kit charts (`BarChart`, `Sparkline`,
/// `TimeSeries`, `DonutChart`, `PieChart`, `Radar`, `Graph`), mirroring Web `ChartHoverTooltip`.
#[derive(IntoElement)]
pub struct VizTooltip {
    appearance: Appearance,
    id: ElementId,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    rows: Vec<VizTooltipRow>,
    left: f32,
    top: f32,
    /// The card hangs left of `left` and above `top`, as the web's `translate(-100%)`.
    flip_x: bool,
    flip_y: bool,
}

/// The web tooltip's `max-w-64`.
const TOOLTIP_MAX_WIDTH: f32 = 256.;
/// The card keeps this distance from the window's edges.
const TOOLTIP_WINDOW_MARGIN: f32 = 4.;

impl VizTooltip {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: None,
            subtitle: None,
            rows: Vec::new(),
            left: 12.0,
            top: 12.0,
            flip_x: false,
            flip_y: false,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = VizTooltipRow>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    /// A sample's readings: its name over them, or one line when the chart has a single
    /// series, which needs no name beside its own chart's.
    pub(super) fn sample(mut self, sample: impl Into<SharedString>, mut rows: Vec<VizTooltipRow>, alone: bool) -> Self {
        match rows.as_mut_slice() {
            [row] if alone => row.label = sample.into(),
            _ => self.title = Some(sample.into()),
        }
        self.rows = rows;
        self
    }

    /// Positions the tooltip cleanly inside `(container_w, container_h)` using shared edge clamping.
    pub fn anchor(
        mut self,
        x: f64,
        y: f64,
        container_w: f64,
        container_h: f64,
    ) -> Self {
        let p = compute_tooltip_placement(x, y, container_w, container_h, 12.0);
        self.left = p.left as f32;
        self.top = p.top as f32;
        self.flip_x = p.flip_x;
        self.flip_y = p.flip_y;
        self
    }
}

impl RenderOnce for VizTooltip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let p = a.palette();
        // Solid: its muted labels would lose their contrast over a coloured mark.
        let bg = p.overlay().gpui();
        let border = p.overlay_border().gpui();

        let mut card = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Tooltip)
            .max_w(px(TOOLTIP_MAX_WIDTH))
            .px(s.inset_sm())
            .py(s.gap_sm())
            .rounded(a.radius())
            .border_1()
            .border_color(border)
            .bg(bg)
            // The web's `shadow-elevation-overlay`.
            .shadow(a.elevation_shadow(crate::Elevation::Overlay))
            .flex()
            .flex_col()
            .gap(s.gap_sm());

        if self.title.is_some() || self.subtitle.is_some() {
            let mut header = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(s.gap_md())
                .pb(s.gap_sm())
                .border_b_1()
                .border_color(p.border.gpui().opacity(0.5));
            if let Some(title) = self.title {
                header = header.child(
                    a.text(TextRole::Caption)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.ink.gpui())
                        .child(title),
                );
            }
            if let Some(subtitle) = self.subtitle {
                header = header.child(
                    a.text(TextRole::Caption)
                        .font_family(a.mono_family())
                        .text_color(p.muted.gpui())
                        .child(subtitle),
                );
            }
            card = card.child(header);
        }

        for row in self.rows {
            let mut label_group = div().flex().flex_row().items_center().gap(s.gap_sm()).min_w_0();
            if let Some(swatch) = row.swatch {
                label_group = label_group.child(
                    div()
                        .size(s.gap_md())
                        .rounded_full()
                        .flex_shrink_0()
                        .bg(swatch.gpui()),
                );
            }
            label_group = label_group.child(
                a.text(TextRole::Caption)
                    .text_color(p.muted.gpui())
                    .truncate()
                    .child(row.label),
            );

            let filled = !row.value.is_empty() || row.detail.is_some();
            let mut value_group = div().flex().flex_none().flex_row().items_center().gap(s.gap_sm());
            value_group = value_group.child(
                a.text(TextRole::Caption)
                    .font_family(a.mono_family())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink.gpui())
                    .child(row.value),
            );
            if let Some(detail) = row.detail {
                value_group = value_group.child(
                    a.text(TextRole::Caption)
                        .font_family(a.mono_family())
                        .text_color(p.muted.gpui())
                        .child(detail),
                );
            }

            card = card.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(s.inset_sm())
                    .child(label_group)
                    .children(filled.then_some(value_group)),
            );
        }

        // The card hangs from an out-of-flow point by its nearest corner, as the web's top
        // layer places it: over the charts around it, so neither a short plot nor a scrolling
        // card cuts it, and inside the window. The pop moves the card inside its place.
        let pop = crate::base::motion::surface_pop(card, (self.id, "pop"), a);
        let corner = match (self.flip_x, self.flip_y) {
            (false, false) => Anchor::TopLeft,
            (true, false) => Anchor::TopRight,
            (false, true) => Anchor::BottomLeft,
            (true, true) => Anchor::BottomRight,
        };
        div().absolute().left(px(self.left)).top(px(self.top)).size_0().child(
            deferred(anchored().anchor(corner).snap_to_window_with_margin(px(TOOLTIP_WINDOW_MARGIN)).child(pop))
                .with_priority(layer::above(layer::READING)),
        )
    }
}
