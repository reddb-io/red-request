use crate::base::roving::RovingFocus;
use crate::specs::{sidebar_panel, sidebar_rail};
pub use crate::specs::sidebar_panel::Size as SidebarPanelSize;
pub use crate::specs::sidebar_rail::Indicator as SidebarRailIndicator;
pub use crate::specs::sidebar_rail::Size as SidebarRailSize;
use crate::{Appearance, Density, TextRole, ThemeDirection};
use gpui_kit::base::LogicalStyledExt as _;
use gpui_kit::component::{Icon, Sizable as _, tooltip::Tooltip};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Axis, ElementId, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Pixels, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, accesskit::Toggled, div, px,
    transparent_black,
};
use std::{rc::Rc, time::Duration};

enum Face {
    Icon(Icon),
    Initials(SharedString),
}

impl Face {
    fn map_icon(self, f: impl FnOnce(Icon) -> Icon) -> Self {
        match self {
            Self::Icon(icon) => Self::Icon(f(icon)),
            initials => initials,
        }
    }
}

/// One destination in the application rail.
pub struct SidebarRailItem {
    id: usize,
    label: SharedString,
    face: Face,
    disabled: bool,
    expanded: Option<bool>,
    notification: Option<(usize, SharedString)>,
}

impl SidebarRailItem {
    pub fn new(id: usize, label: impl Into<SharedString>, icon: Icon) -> Self {
        Self::with_face(id, label.into(), Face::Icon(icon))
    }

    /// A person or workspace without a glyph. The initials fill the same tile.
    pub fn initials(
        id: usize,
        label: impl Into<SharedString>,
        initials: impl Into<SharedString>,
    ) -> Self {
        Self::with_face(id, label.into(), Face::Initials(initials.into()))
    }

    fn with_face(id: usize, label: SharedString, face: Face) -> Self {
        Self {
            id,
            label,
            face,
            disabled: false,
            expanded: None,
            notification: None,
        }
    }

    /// Announces whether this area's menu is open. Omit it for an area without one.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Shows a corner count. The accessible description retains the full count above 99.
    pub fn badge(mut self, count: usize, description: impl Into<SharedString>) -> Self {
        self.notification = Some((count, description.into()));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A controlled rail of named, vertically navigable destinations.
pub struct SidebarRail {
    id: ElementId,
    label: SharedString,
    width: Pixels,
    tile_aspect: f32,
    labels: bool,
    size: SidebarRailSize,
    indicator: SidebarRailIndicator,
    focus: RovingFocus,
    scroll: ScrollHandle,
}

impl SidebarRail {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, width: Pixels) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            width,
            tile_aspect: 4.0 / 3.0,
            labels: false,
            size: SidebarRailSize::Md,
            indicator: SidebarRailIndicator::Bar,
            focus: RovingFocus::default(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Shows each destination's name below its icon, at the width given to `new`.
    /// Without labels the rail is as wide as its tiles and the tooltip carries the name.
    pub fn show_labels(mut self, labels: bool) -> Self {
        self.labels = labels;
        self
    }

    /// The rail's width, tile and icon, relative to Density: `Xs`, `Sm`, `Md`
    /// (the default) or `Lg`, as on the web. Labelled tiles keep their own geometry.
    pub fn size(mut self, size: SidebarRailSize) -> Self {
        self.size = size;
        self
    }

    /// How the current destination is marked, as the web's `indicator`: `Bar` (the
    /// default), the selection fill with a start bar, or `Tint`, the raised ground and
    /// the glyph in the brand ink with no bar, on a tile that fills the rail less its
    /// gap each side.
    pub fn indicator(mut self, indicator: SidebarRailIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// The area and menu state after choosing `id`: the open area folds its menu
    /// away, and any other area opens its own.
    pub fn choose(current: usize, open: bool, id: usize) -> (usize, bool) {
        (id, !(open && current == id))
    }

    /// Sets the uniform width-to-height proportion for labelled tiles (default `4/3`).
    pub fn tile_aspect(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0.0 {
            self.tile_aspect = ratio;
        }
        self
    }

    pub fn render(
        &self,
        a: &Appearance,
        items: Vec<SidebarRailItem>,
        selected: Option<usize>,
        on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        self.render_between(a, None, items, vec![], selected, on_select, cx)
    }

    /// Keeps a brand mark above the destinations, and notices, settings and the
    /// account below them after a divider. Both groups draw the same tile and share
    /// the selection, the callback and one arrow navigation. Only the first scrolls.
    #[allow(clippy::too_many_arguments)]
    pub fn render_between(
        &self,
        a: &Appearance,
        top: Option<AnyElement>,
        items: Vec<SidebarRailItem>,
        footer: Vec<SidebarRailItem>,
        selected: Option<usize>,
        on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let a = &a.for_app(cx);
        let focus = self.focus.prepare(
            items
                .iter()
                .chain(&footer)
                .filter(|item| !item.disabled)
                .map(|item| item.id)
                .collect(),
            None,
            cx,
        );
        let order: Vec<_> = items.iter().map(|item| item.id).collect();
        let scroll = self.scroll.clone();
        let on_select = Rc::new(on_select);
        let p = a.palette();
        let s = a.spatial();
        let labels = self.labels && a.density() != Density::Tiny;
        let tiny = !labels;
        // Tiny folds a labelled rail to icons but keeps the labelled column.
        let collapsed = tiny && self.labels;
        // An icon rail is drawn from its Spec: the rail's width, a square tile
        // one control size above the rail's unit, centred, and the icon's box.
        let plain = !self.labels;
        let spec = sidebar_rail::resolve(sidebar_rail::Props {
            size: self.size,
            indicator: self.indicator,
            labelled: sidebar_rail::Labelled::False,
        });
        let bar = self.indicator == SidebarRailIndicator::Bar;
        let plain_tile = spec.item.resolve_box(a).unwrap_or(s.control_height_lg());
        // At its default size the icon steps down at Tiny, as the web theme draws it.
        let plain_glyph = if a.density() == Density::Tiny && self.size == SidebarRailSize::Md {
            s.icon_size_lg()
        } else {
            spec.glyph.resolve_box(a).unwrap_or(s.icon_size_xl())
        };
        let plain_width = spec.root.resolve_rail_width(a).unwrap_or(plain_tile + px(1.));
        let compact = a.density() == Density::Compact;
        let focus_color = a.workspace_colors().focus.gpui();
        let item_inset = if tiny || compact {
            s.gap_sm()
        } else {
            s.gap_md() / 2.
        };
        let item_outline = px(2.);
        let gutter = item_inset * 2. + px(1.);
        // In Tiny density, keep the same outer rail column width (~48px) while shrinking
        // horizontal padding (`gap_sm`) so icon-only tiles fill the column cleanly.
        // Match the two-line caption on the web rail.
        // Compact draws a smaller label in a square tile.
        let label_size = if compact {
            a.text_size(TextRole::Caption) - px(2.)
        } else {
            a.text_size(TextRole::Caption)
        };
        let label_line_height = if compact {
            label_size * 1.1
        } else {
            a.text_line_height(TextRole::Caption)
        };
        let content_height = label_line_height * 2. + a.text_size(TextRole::Body) + item_inset;
        let labelled_height =
            content_height + (if compact { s.gap_sm() } else { s.gap_md() }) * 2. + item_outline * 2.;
        // Tiny keeps the icon alone in a square tile, one large control across.
        let tiny_tile_w = s.control_height_lg();
        let tiny_tile_h = s.control_height_lg();
        // Compact's square tile is two controls across, as on the web rail (about 64px wide).
        let compact_tile = s.control_height_md() * 2.;
        let tile_width = if collapsed {
            tiny_tile_w
        } else if tiny {
            plain_tile
        } else if compact {
            compact_tile
        } else {
            (self.width - gutter).max(s.control_height_md() * 2.)
        };
        let tile_height = if collapsed {
            tiny_tile_h
        } else if tiny {
            plain_tile
        } else if compact {
            compact_tile
        } else {
            (tile_width / self.tile_aspect).max(labelled_height)
        };
        let label_width = tile_width - item_inset * 2. - item_outline * 2.;
        let tile = |item: SidebarRailItem| {
                let id = item.id;
                let active = selected == Some(id);
                let select = on_select.clone();
                let mut tooltip = item.label.clone();
                let badge = item.notification.map(|(count, description)| {
                    let visible: SharedString = if count > 99 {
                        SharedString::new_static("99+")
                    } else {
                        count.to_string().into()
                    };
                    let detail = if description.is_empty() {
                        format!("{count} notifications")
                    } else {
                        description.to_string()
                    };
                    tooltip = if detail.contains(visible.as_ref()) {
                        format!("{}, {detail}", item.label).into()
                    } else {
                        format!("{}, {visible} ({detail})", item.label).into()
                    };
                    let badge_font = a.text_size(TextRole::Caption);
                    let height = (badge_font * 1.35).max(px(14.));
                    // Compact's count rests flush in the corner of its smaller square tile.
                    let offset = if tiny { px(-2.) } else if compact { px(0.) } else { px(2.) };
                    div()
                        .id(("rail-badge", id))
                        .test_support()
                        .absolute()
                        .top(offset)
                        .inset_e(offset, cx)
                        .h(height)
                        .min_w(height)
                        .px(px(4.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(p.ink.gpui())
                        .child(
                            a.text(TextRole::Caption)
                                .text_size(badge_font)
                                .line_height(badge_font)
                                .text_color(p.canvas.gpui())
                                .child(visible),
                        )
                });
                div()
                    .id(("rail-destination", id))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(tooltip.clone())
                    .aria_toggled(if active {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .relative()
                    .w(tile_width)
                    .h(tile_height)
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .when(!tiny, |el| el.gap(if compact { item_inset / 2. } else { item_inset }).px(item_inset).py(if compact { item_inset } else { s.gap_md() }))
                    .rounded(a.radius())
                    .border_2()
                    .border_color(transparent_black())
                    .text_color(p.muted.gpui())
                    // The Spec's `current` slot: its ground and its ink.
                    .when(active, |item| spec.current.apply_styled(item, a))
                    .when(active && bar, |item| {
                        item.child(
                            div()
                                .absolute()
                                // An icon tile's bar is the web's start border: on the
                                // tile's outer edge, its whole height.
                                .inset_s(if plain { -item_outline } else { px(0.) }, cx)
                                .top(if plain { -item_outline } else if tiny { px(2.) } else { item_inset })
                                .bottom(if plain { -item_outline } else if tiny { px(2.) } else { item_inset })
                                .w(item_outline)
                                .rounded_full()
                                .bg(p.ink.gpui()),
                        )
                    })
                    .when(item.disabled, |item| item.opacity(0.5))
                    .when_some(item.expanded, |el, expanded| el.aria_expanded(expanded))
                    .child(match item.face.map_icon(|icon| {
                        // The Spec's `currentGlyph`: `tint` draws the current icon in the
                        // brand ink, a non-text mark. Initials are copy and keep the tile's ink.
                        if active { spec.current_glyph.apply_styled(icon, a) } else { icon }
                    }) {
                        // Tiny draws the icon alone, half as tall as its square tile.
                        Face::Icon(icon) if collapsed || (a.density() == Density::Tiny && !plain) => {
                            icon.with_size(s.icon_size_lg()).into_any_element()
                        }
                        Face::Icon(icon) if plain => icon.with_size(plain_glyph).into_any_element(),
                        Face::Initials(text) if plain => a
                            .text(TextRole::Label)
                            .line_height(plain_glyph)
                            .child(text)
                            .into_any_element(),
                        // A control's icon in the square Compact tile, clear of a corner count.
                        Face::Icon(icon) if compact && !tiny => {
                            icon.with_size(s.icon_size_md()).into_any_element()
                        }
                        // Initials at the label's size in the same box.
                        Face::Initials(text) if compact && !tiny => a
                            .text(TextRole::Label)
                            .text_size(label_size)
                            .line_height(s.icon_size_md())
                            .text_color(if active { p.ink.gpui() } else { p.muted.gpui() })
                            .child(text)
                            .into_any_element(),
                        Face::Icon(icon) => icon.into_any_element(),
                        Face::Initials(text) => a
                            .text(TextRole::Label)
                            .line_height(s.icon_size_xl())
                            .text_color(if active { p.ink.gpui() } else { p.muted.gpui() })
                            .child(text)
                            .into_any_element(),
                    })
                    .when(!tiny, |el| {
                        el.child(
                            a.text(TextRole::Caption)
                                .text_size(label_size)
                                .line_height(label_line_height)
                                .font_weight(FontWeight::MEDIUM)
                                .w(label_width)
                                .text_center()
                                // Compact keeps one line; the tooltip keeps the full name.
                                .when(compact, |el| el.whitespace_nowrap().text_ellipsis())
                                .when(!compact, |el| el.whitespace_normal().text_ellipsis().line_clamp(2))
                                .child(item.label),
                        )
                    })
                    .children(badge)
                    .when_some(focus.target(id), |item, (handle, _)| {
                        let click_focus = handle.clone();
                        let tactile = a.motion_spec().press_scale < 0.999;
                        item.track_focus(handle)
                            .cursor_pointer()
                            .when(tactile, |item| item.active(|style| style.top(px(1.))))
                            .tooltip(move |window, cx| {
                                Tooltip::new(tooltip.clone()).build(window, cx)
                            })
                            .when(!active, |item| {
                                item.hover(|style| {
                                    style.bg(p.hover.gpui()).text_color(p.ink.gpui())
                                })
                            })
                            .focus_visible(|style| style.border_color(focus_color))
                            .on_click(move |_, window, cx| {
                                click_focus.focus(window, cx);
                                select(id, window, cx);
                            })
                    })
        };
        let region = |content: AnyElement| {
            div().w_full().flex_none().flex().flex_col().items_center().gap(s.gap_md()).child(content)
        };
        let edge = if tiny && !collapsed { s.inset_sm() } else { s.layout_gap_sm() };
        let gap = if collapsed {
            s.gap_lg()
        } else if tiny {
            s.gap_md()
        } else {
            a.system.tokens.trail_gap(a.density())
        };
        let destinations = div()
            .id((self.id.clone(), "destinations"))
            .w_full()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .when(plain, |el| el.py(s.gap_sm()))
            .gap(gap)
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .children(items.into_iter().map(&tile));
        let footer = (!footer.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .when(plain, |el| el.w_full().items_center())
                .gap(gap)
                .child(
                    div()
                        // The web's Divider: a line with gap-sm above and below.
                        .when(plain, |el| el.w_full().my(s.gap_sm()))
                        .when(!plain, |el| el.w(tile_width))
                        .h(px(1.))
                        .flex_none()
                        .bg(p.border.gpui()),
                )
                .children(footer.into_iter().map(&tile))
                .into_any_element()
        });
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Navigation)
            .aria_label(self.label.clone())
            .w(if plain { plain_width } else { tile_width + gutter })
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap(if plain { s.gap_sm() } else { s.gap_md() })
            .px(if plain { s.gap_sm() } else { item_inset })
            .py(edge)
            .bg(p.sunken.gpui())
            .border_e(px(1.), cx)
            .border_color(p.border.gpui())
            .children(top.map(region))
            .child(destinations)
            .children(footer.map(region))
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space")
                    && let Some(id) = focus.focused_id(window)
                {
                    cx.stop_propagation();
                    on_select(id, window, cx);
                    return;
                }
                if let Some(id) = focus.move_focus(Axis::Vertical, event, window, cx)
                    && let Some(index) = order.iter().position(|item| *item == id)
                {
                    scroll.scroll_to_item(index);
                }
            })
            .into_any_element()
    }
}

/// Context panel with a header, controls, a bounded body and an optional footer.
/// The ground a [SidebarPanel] sits on, the web's `surface`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SidebarSurface {
    /// A working pane on the page, beside the editor.
    Base,
    /// Chrome, on the sunken step with the rail.
    Sunken,
}

pub struct SidebarPanel {
    pub(super) id: ElementId,
    surface: Option<SidebarSurface>,
    pub(super) label: SharedString,
    title_hidden: bool,
    size: SidebarPanelSize,
    eyebrow: Option<SharedString>,
    actions: Option<AnyElement>,
    header: Option<AnyElement>,
    pub(super) controls: Option<AnyElement>,
    pub(super) body: AnyElement,
    footer: Option<AnyElement>,
    virtualized: bool,
}

impl SidebarPanel {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        body: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            title_hidden: false,
            size: SidebarPanelSize::Md,
            eyebrow: None,
            actions: None,
            header: None,
            controls: None,
            body: body.into_any_element(),
            footer: None,
            virtualized: false,
            surface: None,
        }
    }

    /// The panel's ground. Unset, it is [SidebarSurface::Base] in the
    /// Application Theme, where only the rail is chrome, and
    /// [SidebarSurface::Sunken] elsewhere.
    pub fn surface(mut self, surface: SidebarSurface) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Marks the body as self-scrolling (e.g. `uniform_list` or `list`) so the
    /// panel bounds the viewport with `overflow_hidden()` instead of wrapping it
    /// in an outer `overflow_y_scroll()` container that defeats virtualization.
    pub fn virtualized(mut self, virtualized: bool) -> Self {
        self.virtualized = virtualized;
        self
    }

    /// Insets and the heading's type, relative to Density: `Xs`, `Sm`, `Md`
    /// (the default) or `Lg`, as on the web.
    pub fn size(mut self, size: SidebarPanelSize) -> Self {
        self.size = size;
        self
    }

    /// Leaves the title out of the drawing when the controls lead the panel.
    /// The region keeps its name.
    pub fn title_hidden(mut self, hidden: bool) -> Self {
        self.title_hidden = hidden;
        self
    }

    /// A short line under the title in the eyebrow role, uppercase and tracked
    /// wide, such as the section the panel lists: the web's `eyebrow`.
    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// Commands at the end of the heading row, such as New: the web's `actions`.
    pub fn actions(mut self, content: impl IntoElement) -> Self {
        self.actions = Some(content.into_any_element());
        self
    }

    /// Builds the heading's actions with compact `ControlSize::Sm` chrome sizing, matching Web `SidebarPanel`.
    pub fn actions_with<E: IntoElement>(
        mut self,
        a: &Appearance,
        build: impl FnOnce(&Appearance) -> E,
    ) -> Self {
        let chrome = a.with_control_size(crate::ControlSize::Sm);
        self.actions = Some(build(&chrome).into_any_element());
        self
    }

    /// Replaces the drawn heading with the caller's own header.
    pub fn header(mut self, content: impl IntoElement) -> Self {
        self.header = Some(content.into_any_element());
        self
    }

    pub fn controls(mut self, content: impl IntoElement) -> Self {
        self.controls = Some(content.into_any_element());
        self
    }

    /// Builds panel controls with compact `ControlSize::Sm` chrome sizing, matching Web `SidebarPanel`.
    pub fn controls_with<E: IntoElement>(
        mut self,
        a: &Appearance,
        build: impl FnOnce(&Appearance) -> E,
    ) -> Self {
        let chrome = a.with_control_size(crate::ControlSize::Sm);
        self.controls = Some(build(&chrome).into_any_element());
        self
    }

    pub fn footer(mut self, content: impl IntoElement) -> Self {
        self.footer = Some(content.into_any_element());
        self
    }

    /// Builds footer controls with compact `ControlSize::Sm` chrome sizing, matching Web `SidebarPanel`.
    pub fn footer_with<E: IntoElement>(
        mut self,
        a: &Appearance,
        build: impl FnOnce(&Appearance) -> E,
    ) -> Self {
        let chrome = a.with_control_size(crate::ControlSize::Sm);
        self.footer = Some(build(&chrome).into_any_element());
        self
    }

    /// A virtualized body can manage its own scrolling inside the bounded region
    /// when `.virtualized(true)` is set.
    pub fn render(self, a: &Appearance) -> AnyElement {
        // A hint inside reads the navigation plane.
        crate::on_plane(crate::Plane::Navigation, self.render_panel(a)).into_any_element()
    }

    fn render_panel(self, a: &Appearance) -> AnyElement {
        let spec = sidebar_panel::resolve(sidebar_panel::Props { size: self.size });
        // At Tiny the default size's title reads as the smaller sizes draw it, in
        // the label role, as the web theme sets it.
        let title = if a.density() == Density::Tiny && self.size == SidebarPanelSize::Md {
            sidebar_panel::resolve(sidebar_panel::Props { size: SidebarPanelSize::Sm }).title
        } else {
            spec.title
        };
        let title_hidden = self.title_hidden;
        let eyebrow = self.eyebrow;
        // The browser lays the lead's lines out on fractional heights (an 11px
        // eyebrow set snug is 13.75px tall) and paints what follows on the nearest pixel, a
        // half rounding up, where GPUI lands a pixel higher. Each line takes the
        // browser's whole pixel, so the lines and the rows below land where the
        // web draws them; the glyphs keep their own line, as the browser sets them.
        // The title and eyebrow set snug (the Spec's `leading`), as one block.
        let whole_line = |line: Option<Pixels>| px(f32::from(line.unwrap_or_default()).round());
        let title_line = whole_line(title.resolve_line_height(a));
        let actions = self.actions.map(|actions| {
            div().ml_auto().flex().flex_shrink_0().items_center().gap(a.spatial().gap_sm()).child(actions)
        });
        // The web's heading, unless the caller draws its own header or the controls
        // lead. Actions keep the row when the title is hidden.
        let header = self.header.or_else(|| {
            (!title_hidden || actions.is_some()).then(|| {
                let lead = (!title_hidden).then(|| {
                    spec.lead
                        .apply(div(), a)
                        .child(
                            title.apply(div(), a).block().h(title_line).child(self.label.clone()),
                        )
                        .children(eyebrow.map(|eyebrow| {
                            spec.eyebrow
                                .apply(div(), a)
                                .h(whole_line(spec.eyebrow.resolve_line_height(a)))
                                // A fractional snug line (13.75px at Tiny) sets its glyph a pixel
                                // higher in the browser than GPUI's: the glyph takes the whole pixel below.
                                .line_height(px(f32::from(spec.eyebrow.resolve_line_height(a).unwrap_or_default()).floor()))
                                .truncate()
                                .child(eyebrow.to_uppercase())
                        }))
                });
                spec.header.apply(div(), a).children(lead).children(actions).into_any_element()
            })
        });
        let controls = self.controls.map(|controls| {
            spec.controls
                .apply(div(), a)
                .when(self.title_hidden, |el| el.pt(a.spatial().inset_sm()))
                .child(controls)
        });
        let footer = self.footer.map(|footer| {
            spec.footer
                .apply(div(), a)
                .border_t_1()
                .border_color(a.palette().border_muted().gpui())
                .child(footer)
        });
        let body = spec
            .body
            .apply_styled(div().id("sidebar-body"), a)
            .flex_col()
            .min_h_0()
            .when(self.virtualized, |el| el.overflow_hidden())
            .when(!self.virtualized, |el| el.overflow_y_scroll())
            .aria_label(self.label.clone())
            .role(Role::Group)
            .child(self.body);
        let panel = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .size_full()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_color(a.palette().ink.gpui())
            .bg(match self.surface.unwrap_or(if a.theme() == ThemeDirection::Application {
                SidebarSurface::Base
            } else {
                SidebarSurface::Sunken
            }) {
                SidebarSurface::Base => a.palette().canvas.gpui(),
                SidebarSurface::Sunken => a.palette().sunken.gpui(),
            })
            .children(header)
            .children(controls)
            .child(body)
            .children(footer);
        let slide_ms = a.motion_spec().slide_duration_ms;
        if slide_ms == 0 {
            panel.into_any_element()
        } else {
            panel
                .with_animation(
                    (self.id, "panel-slide"),
                    Animation::new(Duration::from_millis(u64::from(slide_ms))),
                    |el, progress| {
                        let remaining = (1.0 - progress).powi(3);
                        el.relative()
                            .left(px(-24.) * remaining)
                            .opacity((1.0 - remaining * 0.6).clamp(0.0, 1.0))
                    },
                )
                .into_any_element()
        }
    }
}
