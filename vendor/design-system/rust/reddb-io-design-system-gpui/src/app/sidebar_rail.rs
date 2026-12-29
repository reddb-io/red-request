//! The rail of an application's areas, as the web's `SidebarRail`.
use super::markers::Markers;
use super::selection_glide::SelectionGlide;
use crate::base::parts::refusal;
use crate::base::roving::{FocusSet, RovingFocus};
use crate::base::{Badge, BadgeVariant, Tone, status_dot, status_dot_size};
use crate::specs::sidebar_rail as spec;
pub use crate::specs::sidebar_rail::Indicator as SidebarRailIndicator;
pub use crate::specs::sidebar_rail::Size as SidebarRailSize;
use crate::{Appearance, Density, TextRole};
use gpui_kit::component::{Icon, Sizable as _, tooltip::Tooltip};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Axis, Div, ElementId, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, ScrollHandle, SharedString, Size,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    accesskit::Toggled,
    base::{ElementExt as _, LogicalStyledExt as _},
    div, px, size, transparent_black,
};
use std::{cell::Cell, rc::Rc};

/// The edge every tile carries: the current one's bar, and the focus.
const EDGE: Pixels = px(2.);
/// A tile shorter than this has no room for a name, as the web's `rail-tile` rule.
const NAMED: f32 = 48.;

pub(super) type Select = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One destination in the application rail.
#[derive(Clone)]
pub struct SidebarRailItem {
    pub id: SharedString,
    pub label: SharedString,
    link: bool,
    icon: Option<Icon>,
    fallback: Option<SharedString>,
    pub(super) markers: Markers,
    expanded: Option<bool>,
    disabled: bool,
    separator: bool,
}

/// The words of `text`, for a name that may already hold what a tile shows.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase().split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_owned).collect()
}

impl SidebarRailItem {
    /// `label` is its name, and what its tooltip says. Every destination of a rail needs an `id` of
    /// its own.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            link: false,
            icon: None,
            fallback: None,
            markers: Markers::default(),
            expanded: None,
            disabled: false,
            separator: false,
        }
    }

    /// The page it opens, which makes it a link. Without it the item is a button.
    pub fn href(mut self, _: impl Into<SharedString>) -> Self {
        self.link = true;
        self
    }

    /// The glyph, at the rail's own size: an [`crate::IconName`] or an [`Icon`] of the application's.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Initials, or a sign such as "+", where there is no glyph; the first two letters of the label
    /// by default.
    pub fn fallback(mut self, initials: impl Into<SharedString>) -> Self {
        self.fallback = Some(initials.into());
        self
    }

    /// How many notifications wait there. Above 99 it shows "99+" and still announces the number.
    pub fn badge(mut self, count: usize) -> Self {
        self.markers.count(count);
        self
    }

    /// A short word in place of a count.
    pub fn badge_text(mut self, text: impl Into<SharedString>) -> Self {
        self.markers.word(text.into());
        self
    }

    /// The whole notice for assistive technology, such as "91 unread conversations".
    pub fn badge_label(mut self, label: impl Into<SharedString>) -> Self {
        self.markers.label = Some(label.into());
        self
    }

    pub fn badge_tone(mut self, tone: Tone) -> Self {
        self.markers.tone = tone;
        self
    }

    /// Presence, health or access: a dot on the glyph, with the words that carry its meaning beyond
    /// the color.
    pub fn status(mut self, label: impl Into<SharedString>, tone: Tone) -> Self {
        self.markers.status = Some((label.into(), tone));
        self
    }

    /// Announces whether the menu of this area is open. Leave it out for an area without one.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws a line before this destination to separate groups. It adds no focus stop.
    pub fn separator_before(mut self) -> Self {
        self.separator = true;
        self
    }

    /// Every notice and status of another surface's item.
    pub(super) fn with_markers(mut self, markers: Markers) -> Self {
        self.markers = markers;
        self
    }

    /// The text a tile without a glyph shows.
    fn face(&self) -> SharedString {
        self.fallback.clone().unwrap_or_else(|| self.label.chars().take(2).collect::<String>().to_uppercase().into())
    }

    /// The tile's name, which holds what it shows: a person says what they see. A glyph and a sign
    /// such as "+" show no words, so the label alone names them.
    fn name(&self, labelled: bool) -> SharedString {
        if self.icon.is_some() {
            return self.label.clone();
        }
        let (face, badge) = (self.face(), self.markers.shown());
        if labelled {
            let parts = [Some(self.label.clone()), badge, Some(face)];
            return parts.into_iter().flatten().collect::<Vec<_>>().join(", ").into();
        }
        let shown = words(&face);
        if shown.is_empty() {
            return self.label.clone();
        }
        if let Some(badge) = badge {
            return format!("{badge} {face}, {}", self.label).into();
        }
        if words(&self.label).windows(shown.len()).any(|held| held == shown) {
            return self.label.clone();
        }
        format!("{face}, {}", self.label).into()
    }
}

/// Sizes in pixels in place of the Density's, as the web's. A field left out keeps its role.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SidebarRailSizing {
    /// The tile's side, or its glyph's box under a name.
    pub item_size: Option<Pixels>,
    /// Width over height of a tile with a name; 4:3 by default, and square at Compact.
    pub item_aspect: Option<f32>,
    /// The glyph, inside its tile.
    pub icon_size: Option<Pixels>,
    /// Between two destinations.
    pub item_gap: Option<Pixels>,
    /// Between the glyph and the name.
    pub label_gap: Option<Pixels>,
    /// The rail's width. It grows when its tiles need more.
    pub rail_width: Option<Pixels>,
    /// Around the tiles.
    pub rail_padding: Option<Pixels>,
    /// The names' and the initials' type.
    pub label_size: Option<Pixels>,
}

impl SidebarRailSizing {
    /// What cannot be drawn, in the web's words.
    fn fault(&self) -> Option<String> {
        let pixels = |size: Option<Pixels>| size.map(f32::from);
        [
            ("item_size", pixels(self.item_size), false),
            ("item_aspect", self.item_aspect, false),
            ("icon_size", pixels(self.icon_size), false),
            ("item_gap", pixels(self.item_gap), true),
            ("label_gap", pixels(self.label_gap), true),
            ("rail_width", pixels(self.rail_width), false),
            ("rail_padding", pixels(self.rail_padding), true),
            ("label_size", pixels(self.label_size), false),
        ]
        .into_iter()
        .find(|(_, value, zero)| value.is_some_and(|value| !value.is_finite() || value < 0. || (!zero && value == 0.)))
        .map(|(name, _, zero)| {
            format!("SidebarRail {name} must be a finite {} number", if zero { "non-negative" } else { "positive" })
        })
    }

    /// Whether the rail's own width is no longer the Density's.
    fn widens(&self, labelled: bool) -> bool {
        self.item_size.is_some()
            || self.rail_width.is_some()
            || self.rail_padding.is_some()
            || labelled && (self.label_size.is_some() || self.label_gap.is_some() || self.icon_size.is_some())
    }
}

/// What the rail draws at its size and Density, read by its tiles and by the menu's foot beside it.
pub(super) struct RailBox {
    /// Names under the glyphs. Tiny folds a rail with names to its glyphs.
    named: bool,
    /// The rail's whole width, with its edge.
    width: Pixels,
    /// Around the tiles.
    sides: Pixels,
    ends: Pixels,
    tile: Size<Pixels>,
    /// The box the glyph stands in, when the application sizes it under a name.
    face: Option<Pixels>,
    glyph: Pixels,
    /// Inside a tile with a name: at its sides, over and under, and between the glyph and the name.
    inset: Size<Pixels>,
    label_gap: Pixels,
    label: Pixels,
    line: Pixels,
    initials: Pixels,
    /// Between two tiles.
    gap: Pixels,
}

impl RailBox {
    pub fn new(
        a: &Appearance,
        size_step: SidebarRailSize,
        indicator: SidebarRailIndicator,
        labelled: bool,
        sizing: &SidebarRailSizing,
    ) -> Self {
        let s = a.spatial();
        let (tiny, compact) = (a.density() == Density::Tiny, a.density() == Density::Compact);
        let named = labelled && !tiny;
        let slots = spec::resolve(spec::Props {
            size: size_step,
            indicator,
            labelled: if labelled { spec::Labelled::True } else { spec::Labelled::False },
        });
        let hit = sizing.item_size.unwrap_or(s.control_height_md()).max(s.target_min());
        let edge = px(1.);
        let sides = sizing.rail_padding.unwrap_or(s.gap_sm());
        let ends = sizing.rail_padding.unwrap_or(if named && compact { s.gap_md() } else { s.inset_sm() });
        let width = if sizing.widens(labelled) {
            let around = sizing.rail_padding.unwrap_or(if labelled { s.gap_sm() } else { s.inset_sm() }) * 2.;
            let (own, least) = if labelled { (hit * 2., hit.max(s.control_height_md() * 2.)) } else { (hit, hit) };
            sizing.rail_width.unwrap_or(own + around).max(least + around + edge)
        } else if named {
            // Two controls across, with the web's room at their sides.
            let around = if compact { s.gap_sm() } else { s.inset_md() };
            (s.control_height_md() + around) * 2. + edge
        } else if labelled {
            s.control_height_lg() + s.gap_sm() * 2. + edge
        } else {
            slots.root.resolve_rail_width(a).unwrap_or(s.control_height_lg() + s.gap_sm() * 2. + edge)
        };
        let inner = width - edge - sides * 2.;
        // A size of the application's holds at the least.
        let least = sizing.item_size.map_or(px(0.), |_| hit);
        let tile = if named {
            // Every tile is as tall, with a name on one line or on two.
            let tall = if compact { s.control_height_md() * 2. } else { inner / sizing.item_aspect.unwrap_or(4. / 3.) };
            size(inner, tall.max(least))
        } else if labelled {
            size(inner, inner.max(least))
        } else {
            let side = if sizing.item_size.is_some() { hit } else { slots.item.resolve_box(a).unwrap_or(s.control_height_lg()) };
            size(side, side)
        };
        let glyph = match (named, tiny) {
            (true, _) if compact => s.icon_size_md(),
            // At its default size the glyph steps down at Tiny, as the web theme draws it.
            (_, true) if labelled || size_step == SidebarRailSize::Md => s.icon_size_lg(),
            _ => slots.glyph.resolve_box(a).unwrap_or(s.icon_size_xl()),
        };
        let tight = named && compact;
        let caption = a.text_size(TextRole::Caption) - if tight { px(2.) } else { px(0.) };
        let label = sizing.label_size.unwrap_or(caption);
        Self {
            named,
            width,
            sides,
            ends,
            tile,
            face: sizing.item_size.filter(|_| labelled).map(|_| hit),
            glyph: sizing.icon_size.map_or(glyph, |icon| icon.min(hit - px(4.))),
            inset: size(if tight { px(0.) } else { s.gap_sm() }, (s.gap_sm() - EDGE).max(px(0.))),
            label_gap: sizing.label_gap.unwrap_or(if tight { s.gap_sm() / 2. } else { s.gap_sm() }),
            label,
            line: label * if tight { 1.1 } else { 1.25 },
            initials: sizing.label_size.unwrap_or(if tight { caption } else { a.text_size(TextRole::Label) }),
            gap: sizing.item_gap.or(slots.list.resolve_gap(a)).unwrap_or(s.gap_md()),
        }
    }

    /// The tile of the commands at the foot of the menu beside the rail, which ends as one bar with
    /// it. `names` is whether the rail was asked for them.
    pub fn foot(&self, a: &Appearance, names: bool) -> RailTile {
        let s = a.spatial();
        let glyph = if names && !self.named { s.icon_size_md() } else { self.glyph };
        RailTile {
            // Beside its glyph a name makes the tile as wide as both.
            width: (self.named || !names).then_some(self.tile.width),
            height: self.tile.height,
            glyph,
            gap: if self.named { self.label_gap } else { s.gap_sm() },
            name: names.then_some((self.label, self.line)),
            under: self.named,
            over_line: s.gap_sm() + self.gap,
            ends: self.ends,
        }
    }
}

/// The rail's tile, for what stands beside the rail.
#[derive(Clone, Copy)]
pub(super) struct RailTile {
    /// `None` is as wide as its glyph and its name.
    pub width: Option<Pixels>,
    pub height: Pixels,
    pub glyph: Pixels,
    pub gap: Pixels,
    /// The name's type and its line. Without it the glyph stands alone and the name is a tooltip.
    pub name: Option<(Pixels, Pixels)>,
    /// The name stands under the glyph, or beside it.
    pub under: bool,
    /// From the line over the foot to its tiles, and from them to the end of the rail.
    pub over_line: Pixels,
    pub ends: Pixels,
}

/// What a rail keeps between frames.
pub(super) struct RailState {
    focus: RovingFocus<SharedString>,
    /// Whether Tab has its first place, the current destination.
    placed: bool,
    scroll: ScrollHandle,
    count: usize,
    /// How tall the rail was when its names stopped fitting. It tries them again once taller, so
    /// the two layouts cannot alternate at one height.
    short: Option<Pixels>,
    /// How tall a tile with a name was drawn: a short rail takes some of its height back.
    tile: Option<Pixels>,
}

impl RailState {
    pub fn new() -> Self {
        Self { focus: RovingFocus::default(), placed: false, scroll: ScrollHandle::new(), count: 0, short: None, tile: None }
    }

    /// Whether the rail has room for the names it is asked for.
    pub fn names_fit(&self) -> bool {
        self.short.is_none()
    }
}

/// The areas of an application in a narrow column, one of them current.
///
/// It has one tab stop, with the arrows between its destinations, which stay on the first and the
/// last. A destination is found by `(id, item id)`. A rail too short for its names draws the glyphs
/// alone, and every tile keeps its name and its tooltip.
#[derive(IntoElement)]
pub struct SidebarRail {
    a: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<SidebarRailItem>,
    footer_items: Vec<SidebarRailItem>,
    current: Option<SharedString>,
    size: SidebarRailSize,
    indicator: SidebarRailIndicator,
    show_labels: bool,
    sizing: SidebarRailSizing,
    top: Option<AnyElement>,
    bottom: Option<AnyElement>,
    on_select: Option<Select>,
    state: Option<Entity<RailState>>,
}

impl SidebarRail {
    /// `label` names the landmark for assistive technology.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = SidebarRailItem>,
    ) -> Self {
        Self {
            a: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            footer_items: Vec::new(),
            current: None,
            size: SidebarRailSize::Md,
            indicator: SidebarRailIndicator::Bar,
            show_labels: false,
            sizing: SidebarRailSizing::default(),
            top: None,
            bottom: None,
            on_select: None,
            state: None,
        }
    }

    /// Notices, settings, the account and what else belongs to the whole product, below a line at
    /// the foot of the rail. They share the selection and the arrows with the areas over them.
    pub fn footer_items(mut self, items: impl IntoIterator<Item = SidebarRailItem>) -> Self {
        self.footer_items = items.into_iter().collect();
        self
    }

    /// The area the person is in. Its surface travels from the one they left.
    pub fn current_id(mut self, id: impl Into<SharedString>) -> Self {
        self.current = Some(id.into());
        self
    }

    /// The rail's width, tile and glyph, relative to Density: `Xs`, `Sm`, `Md` (the default), `Lg`
    /// or `Xl`, as on the web. Tiles with names keep their Density's own geometry.
    pub fn size(mut self, size: SidebarRailSize) -> Self {
        self.size = size;
        self
    }

    /// How the current area is marked, as the web's `indicator`: `Bar` (the default), the selection
    /// fill with a bar on the start edge, or `Tint`, the raised ground and the glyph in the brand
    /// ink with no bar.
    pub fn indicator(mut self, indicator: SidebarRailIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Shows each name under its glyph, in a wider rail. Tiny keeps the glyphs alone.
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Sizes in pixels in place of the Density's, all of them at once.
    pub fn sizing(mut self, sizing: SidebarRailSizing) -> Self {
        self.sizing = sizing;
        self
    }

    /// The tile's side in pixels, or its glyph's box under a name.
    pub fn item_size(mut self, size: impl Into<Pixels>) -> Self {
        self.sizing.item_size = Some(size.into());
        self
    }

    /// Width over height of a tile with a name; 4:3 by default, and square at Compact.
    pub fn item_aspect(mut self, aspect: f32) -> Self {
        self.sizing.item_aspect = Some(aspect);
        self
    }

    /// The glyph in pixels. It stays inside its tile.
    pub fn icon_size(mut self, size: impl Into<Pixels>) -> Self {
        self.sizing.icon_size = Some(size.into());
        self
    }

    /// The room between two destinations, in pixels.
    pub fn item_gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.sizing.item_gap = Some(gap.into());
        self
    }

    /// The room between a glyph and its name, in pixels.
    pub fn label_gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.sizing.label_gap = Some(gap.into());
        self
    }

    /// The rail's width in pixels. It grows when its tiles need more.
    pub fn rail_width(mut self, width: impl Into<Pixels>) -> Self {
        self.sizing.rail_width = Some(width.into());
        self
    }

    /// The room around the tiles, in pixels.
    pub fn rail_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.sizing.rail_padding = Some(padding.into());
        self
    }

    /// The names' and the initials' type, in pixels.
    pub fn label_size(mut self, size: impl Into<Pixels>) -> Self {
        self.sizing.label_size = Some(size.into());
        self
    }

    /// A mark or a home button over the areas. It stays while they scroll.
    pub fn top(mut self, content: impl IntoElement) -> Self {
        self.top = Some(content.into_any_element());
        self
    }

    /// The application's own content under everything else, such as an account.
    pub fn bottom(mut self, content: impl IntoElement) -> Self {
        self.bottom = Some(content.into_any_element());
        self
    }

    /// Asks for an area. The current one stays the application's.
    pub fn on_select(mut self, select: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    /// Whether the menu beside the rail is open once `id` is chosen: the current area folds its open
    /// menu away, and any other opens its own.
    pub fn choose(current: &str, open: bool, id: &str) -> bool {
        !(open && current == id)
    }

    /// Keeps its state where the layout around it reads it too.
    pub(super) fn state(mut self, state: Entity<RailState>) -> Self {
        self.state = Some(state);
        self
    }
}

/// The current tile's bar, on the outer edge of a tile that carries `edge` around it.
fn bar(a: &Appearance, edge: Pixels, cx: &App) -> Div {
    div().absolute().inset_s(-edge, cx).top(-edge).bottom(-edge).w(EDGE).rounded_full().bg(a.palette().ink.gpui())
}

/// What every tile of one rail shares.
struct Tiles<'a> {
    a: &'a Appearance,
    id: &'a ElementId,
    rail: &'a RailBox,
    slots: spec::Slots,
    bar: bool,
    labelled: bool,
    /// How many lines a name may take in a tile this tall.
    lines: usize,
    glide: &'a SelectionGlide,
    focus: &'a FocusSet<SharedString>,
    select: Option<Select>,
    /// How many destinations stand over the foot. They share what the rail's height leaves them.
    areas: usize,
    /// How tall each of them was drawn.
    drawn: Rc<Cell<Option<Pixels>>>,
}

impl Tiles<'_> {
    /// Destination `at`, with the line before it when it has one.
    fn entry(&self, item: SidebarRailItem, at: usize, current: bool, divided: bool, cx: &App) -> Div {
        let (a, rail) = (self.a, self.rail);
        let (p, s) = (a.palette(), a.spatial());
        let (hover, ink, focus) = (p.hover.gpui(), p.ink.gpui(), a.workspace_colors().focus.gpui());
        let tight = rail.named && a.density() == Density::Compact;
        let part = |name: &'static str| ElementId::from((ElementId::from((self.id.clone(), name)), item.id.clone()));
        let (initials, shown) = (item.face(), item.markers.shown());
        let announced = item.markers.announced(&item.name(self.labelled));
        let hint = item.markers.announced(&item.label);

        let face = match item.icon.clone() {
            // `tint` draws the current glyph in the brand ink, a mark. Initials are copy and keep
            // the tile's own.
            Some(icon) if current => self.slots.current_glyph.apply_styled(icon, a).with_size(rail.glyph).into_any_element(),
            Some(icon) => icon.with_size(rail.glyph).into_any_element(),
            None => a.text(TextRole::Label).text_size(rail.initials).line_height(rail.glyph).child(initials).into_any_element(),
        };
        // The state stands half outside the glyph's lower corner. Over a name it ends where the
        // glyph does and stands further out, clear of initials.
        let face = match &item.markers.status {
            Some((_, tone)) => {
                let dot = status_dot_size(a);
                let (out, under) = if self.labelled { (-dot * 0.75, px(0.)) } else { (-dot / 2., -dot / 2.) };
                let mark = div().id(part("status")).test_support().absolute().inset_e(out, cx).bottom(under);
                let mark = mark.child(status_dot(a, *tone));
                div().id(part("face")).test_support().relative().flex_none().child(face).child(mark).into_any_element()
            }
            None => face,
        };
        let face = match rail.face {
            Some(side) => div().flex_none().size(side).flex().items_center().justify_center().child(face).into_any_element(),
            None => face,
        };
        let badge = shown.map(|shown| {
            let disc = s.icon_size_md();
            // Over the corner of a square, and in the corner of a tile with a name.
            let (top, end) = if tight {
                (-EDGE, -EDGE)
            } else if self.labelled {
                (px(0.), px(0.))
            } else {
                (-EDGE - disc * 0.22, -disc * 0.22)
            };
            let count = Badge::new(a, part("count"), shown).tone(item.markers.tone).variant(BadgeVariant::Filled).round(disc);
            div().id(part("badge")).test_support().absolute().top(top).inset_e(end, cx).child(count)
        });
        let name = rail.named.then(|| {
            a.text(TextRole::Caption)
                .text_size(rail.label)
                .line_height(rail.line)
                .font_weight(FontWeight::MEDIUM)
                .flex_none()
                .w(rail.tile.width - (rail.inset.width + EDGE) * 2.)
                .text_center()
                .text_ellipsis()
                // The tooltip keeps the name whole.
                .map(|name| if tight { name.whitespace_nowrap() } else { name.whitespace_normal().line_clamp(self.lines) })
                .child(item.label.clone())
        });
        let moving = current && self.glide.at.is_some();
        let target = self.focus.target(item.id.clone());
        let press = self.select.clone();
        let id = item.id.clone();
        let tile = div()
            .id((self.id.clone(), item.id.clone()))
            .test_support()
            .role(if item.link { Role::Link } else { Role::Button })
            .aria_label(announced)
            .map(|tile| {
                if item.link {
                    tile.aria_selected(current)
                } else {
                    tile.aria_toggled(if current { Toggled::True } else { Toggled::False })
                }
            })
            .when_some(item.expanded, |tile, open| tile.aria_expanded(open))
            .relative()
            .w(rail.tile.width)
            .h(rail.tile.height)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .map(|tile| {
                if rail.named {
                    // It gives height back in a short rail, down to a control's.
                    tile.flex_initial().min_h_0().gap(rail.label_gap).px(rail.inset.width).py(rail.inset.height)
                } else {
                    tile.flex_none()
                }
            })
            .rounded(a.radius())
            .border_2()
            .border_color(transparent_black())
            .text_color(p.muted.gpui())
            // The Spec's `current` slot: its ground and its ink. While they travel the tile waits
            // under them.
            .when(current, |tile| self.slots.current.apply_styled(tile, a))
            .when(moving, |tile| tile.bg(transparent_black()))
            .when(current && self.bar && !moving, |tile| tile.child(bar(a, EDGE, cx)))
            .when(item.disabled, |tile| tile.opacity(0.5))
            .child(face)
            .children(name)
            .children(badge)
            .when_some(target, |tile, (handle, _)| {
                let own = handle.clone();
                let tactile = a.motion_spec().press_scale < 0.999;
                tile.track_focus(handle)
                    .cursor_pointer()
                    .when(tactile, |tile| tile.active(|style| style.top(px(1.))))
                    .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
                    .when(!current, |tile| tile.hover(move |style| style.bg(hover).text_color(ink)))
                    .focus_visible(move |style| style.border_color(focus))
                    .on_click(move |_, window, cx| {
                        own.focus(window, cx);
                        if let Some(select) = &press {
                            select(&id, window, cx);
                        }
                    })
            });
        let record = self.glide.rows(at);
        let drawn = (at < self.areas).then(|| self.drawn.clone());
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .map(|entry| if rail.named { entry.flex_initial().min_h(s.control_height_md()) } else { entry.flex_none() })
            .when(divided && item.separator, |entry| {
                let line = div().flex_none().w_full().h(px(1.)).mt(s.gap_sm()).mb(s.gap_md());
                entry.child(line.bg(p.border_muted().gpui()))
            })
            .child(tile)
            .on_children_prepainted(move |mut parts, window, cx| {
                if let Some(tile) = parts.pop() {
                    if let Some(drawn) = &drawn {
                        drawn.set(Some(tile.size.height));
                    }
                    record(vec![tile], window, cx);
                }
            })
    }
}

impl RenderOnce for SidebarRail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        if let Some(fault) = self.sizing.fault() {
            return refusal(a, self.id, self.label, fault);
        }
        let (p, s) = (a.palette(), a.spatial());
        let Self { id, label, items, footer_items, current, size, indicator, show_labels, sizing, top, bottom, on_select, state, .. } = self;
        let state = state.unwrap_or_else(|| window.use_keyed_state((id.clone(), "rail"), cx, |_, _| RailState::new()));
        let count = items.len() + footer_items.len();
        // Other destinations may fit with their names.
        if state.read(cx).count != count {
            state.update(cx, |state, _| {
                state.count = count;
                state.short = None;
            });
        }
        let labelled = show_labels && state.read(cx).names_fit();
        let rail = RailBox::new(a, size, indicator, labelled, &sizing);

        let first = current.clone().filter(|_| !state.read(cx).placed);
        if !state.read(cx).placed {
            state.update(cx, |state, _| state.placed = true);
        }
        let enabled = items.iter().chain(&footer_items).filter(|item| !item.disabled).map(|item| item.id.clone()).collect();
        let focus = state.read(cx).focus.prepare(enabled, first, cx);
        let index = current.as_ref().and_then(|id| items.iter().chain(&footer_items).position(|item| item.id == *id));
        let glide = SelectionGlide::new(a, &id, index, count, window, cx);
        let drawn = Rc::new(Cell::new(None));
        // A name on two lines needs its whole tile. In a shorter one it takes one line.
        let whole = rail.glyph + rail.label_gap + rail.line * 2.;
        let areas = items.len();
        let order: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
        let (layer, destinations, foot) = {
            let tiles = Tiles {
                a,
                id: &id,
                rail: &rail,
                slots: spec::resolve(spec::Props { size, indicator, labelled: spec::Labelled::False }),
                bar: indicator == SidebarRailIndicator::Bar,
                labelled,
                lines: if state.read(cx).tile.is_some_and(|tall| tall < whole) { 1 } else { 2 },
                glide: &glide,
                focus: &focus,
                select: on_select,
                areas,
                drawn: drawn.clone(),
            };
            let layer = glide.at.map(|at| {
                let layer = div().absolute().left(at.origin.x).top(at.origin.y).w(at.size.width).h(at.size.height);
                let layer = tiles.slots.current.apply_styled(layer.rounded(a.radius()), a);
                layer.when(tiles.bar, |layer| layer.child(bar(a, px(0.), cx)))
            });
            let draw = |items: Vec<SidebarRailItem>, first: usize| -> Vec<AnyElement> {
                let entries = items.into_iter().enumerate();
                entries.map(|(at, item)| tiles.entry(item, first + at, index == Some(first + at), at > 0, cx).into_any_element()).collect()
            };
            (layer, draw(items, 0), draw(footer_items, areas))
        };
        let list = |parts: Vec<AnyElement>| div().w_full().flex_none().flex().flex_col().items_center().gap(rail.gap).children(parts);
        let foot = (!foot.is_empty()).then(|| {
            // The line goes from edge to edge, so that the foot of the menu beside the rail carries
            // it on.
            let line = div().id((id.clone(), "foot-line")).test_support().flex_none().w(rail.width - px(1.)).h(px(1.));
            let line = line.my(s.gap_sm()).bg(p.border_muted().gpui());
            list(vec![line.into_any_element(), list(foot).into_any_element()])
        });
        let ends = (foot.is_some() || bottom.is_some()).then(|| {
            div().w_full().flex_none().flex().flex_col().items_center().gap(rail.gap).children(foot).children(bottom)
        });

        let scroll = state.read(cx).scroll.clone();
        // As wide as the rail, so that a count over a tile's corner is not cut.
        let middle = div()
            .id((id.clone(), "destinations"))
            .w(rail.width - px(1.))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .px(rail.sides)
            .py(s.gap_sm())
            .gap(rail.gap)
            .track_scroll(&scroll)
            .overflow_y_scroll()
            .children(destinations);
        let named = rail.named;
        div()
            .id(id)
            .test_support()
            .role(Role::Navigation)
            .aria_label(label)
            .relative()
            .w(rail.width)
            .h_full()
            .min_h_0()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap(s.gap_sm())
            .px(rail.sides)
            .py(rail.ends)
            .bg(p.sunken.gpui())
            .border_e(px(1.), cx)
            .border_color(p.border.gpui())
            .child(glide.root())
            .children(layer)
            .children(top.map(|top| div().w_full().flex_none().flex().flex_col().items_center().child(top)))
            .child(middle)
            .children(ends)
            .on_key_down(move |event, window, cx| {
                if let Some(id) = focus.move_focus(Axis::Vertical, event, window, cx)
                    && let Some(at) = order.iter().position(|item| *item == id)
                {
                    scroll.scroll_to_item(at);
                }
            })
            .on_prepaint(move |bounds, _, cx| {
                let tall = bounds.size.height;
                let tile = drawn.get().filter(|_| named);
                let now = state.read(cx);
                let short = match now.short {
                    Some(stopped) => (tall <= stopped).then_some(stopped),
                    None => tile.filter(|tile| *tile < px(NAMED - 0.5)).map(|_| tall),
                };
                if short != now.short || tile != now.tile {
                    state.update(cx, |state, cx| {
                        state.short = short;
                        state.tile = tile;
                        cx.notify();
                    });
                }
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_is_named_with_what_it_shows() {
        let item = |fallback: Option<&'static str>| {
            let item = SidebarRailItem::new("orbit", "Orbit workspace");
            match fallback {
                Some(text) => item.fallback(text),
                None => item,
            }
        };
        // What the web's `nameOf` gives.
        assert_eq!(item(None).name(false), "OR, Orbit workspace");
        assert_eq!(item(None).name(true), "Orbit workspace, OR");
        assert_eq!(item(Some("+")).name(false), "Orbit workspace");
        assert_eq!(item(Some("Orbit")).name(false), "Orbit workspace");
        assert_eq!(item(None).badge(120).name(false), "99+ OR, Orbit workspace");
        assert_eq!(item(None).badge(3).name(true), "Orbit workspace, 3, OR");
        assert_eq!(item(None).icon(crate::IconName::Star).badge(3).name(false), "Orbit workspace");
    }

    #[test]
    fn a_size_that_cannot_be_drawn_is_told() {
        let sizing = SidebarRailSizing { item_gap: Some(px(0.)), rail_padding: Some(px(0.)), ..Default::default() };
        assert_eq!(sizing.fault(), None);
        let sizing = SidebarRailSizing { icon_size: Some(px(0.)), ..sizing };
        assert_eq!(sizing.fault().as_deref(), Some("SidebarRail icon_size must be a finite positive number"));
        let sizing = SidebarRailSizing { item_gap: Some(px(-1.)), ..sizing };
        assert_eq!(sizing.fault().as_deref(), Some("SidebarRail icon_size must be a finite positive number"));
    }

    #[test]
    fn the_current_area_folds_its_open_menu_and_any_other_opens_its_own() {
        assert!(!SidebarRail::choose("requests", true, "requests"));
        assert!(SidebarRail::choose("requests", false, "requests"));
        assert!(SidebarRail::choose("requests", true, "home"));
    }
}
