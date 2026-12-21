//! Generated renderer-agnostic Component Specs for GPUI.
//!
//! DO NOT EDIT BY HAND â€” regenerate with `pnpm --filter @reddb-io/catalogue spec:build`.
//! Every slot resolves against `&Appearance` using the exact same spatial, radius,
//! surface, border, and typography tokens compiled to Web Tailwind recipes.
//!
//! Every slot is a flex box, and a flex box keeps a line of text whole: a slot
//! that holds text goes through `SpecSlot::apply_text`, a block, or a long
//! line runs on past the slot's edge instead of wrapping.

#![allow(dead_code)]

use crate::{Appearance, ContainerStep, LetterSpacing, SeriesRole, TextRole, TypeRole as _};
use gpui_kit::{AnyElement, Div, ElementId, FontWeight, IntoElement as _, Pixels, Styled, px, relative, transparent_black};

#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecDirection { Column, Row }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecAlign { Stretch, Start, Center, End, Baseline }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecJustify { Start, Center, End, Between }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecGap { None, GlyphCaption, GlyphLabel, Sm, Md, Lg, LayoutSm, LayoutMd, LayoutLg, Section }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecPadding { None, GapSm, GapMd, TableInset, Sm, Md, Lg, Section, SectionGap, Region }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecMinHeight { Zero, Control3xs, Control2xs, ControlXs, ControlSm, ControlMd, ControlLg, ControlXl, Control2xl, TableRow, RowCode, Row2xs, RowXs, RowSm, RowMd, TargetMin }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecMinWidth { Zero, TargetMin }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecThickness { Hairline, GapSm, GapMd }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecBox { IconSm, IconMd, IconLg, IconXl, Glyph, GlyphCaption, ControlXs, ControlSm, ControlMd, ControlLg, ControlXl, RailTileXs, RailTileSm, RailTileMd, RailTileLg }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecRailWidth { Xs, Sm, Md, Lg }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecRadius { None, Sm, Md, Lg, Full }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecSurface { Transparent, Base, Raised, Sunken, Overlay, Primary, Muted, Subtle, Selected }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecBorder { None, Muted, ControlEdge, ControlEdgeSubtle, Primary, Transparent, Divider, Edge, EdgeDivider, SunkenEdge, OverlayEdge }
/// The side a full border is drawn on; `Start` and `End` are the left and right edges here, as GPUI lays out left to right.
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecBorderSide { All, Top, Bottom, Start, End }
/// The line a border is drawn with; `Dashed` marks a region waiting to be filled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecBorderStyle { Solid, Dashed }
/// A flex basis: zero, the whole line, or a container step (`--reddb-container-*`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecBasis { Zero, Full, Container3xs, Container2xs, ContainerXs, ContainerSm, ContainerMd, ContainerLg, ContainerXl, Container2xl, Container3xl }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecText { Foreground, InkMuted, InkSubtle, InkHint, Danger, OnPrimary, OnFeedback, Primary, Series1Text, Series2Text, Series3Text, Series4Text, Series5Text, Series6Text, SeriesHighlightText }
impl SpecText {
    /// The ink this text colour resolves to under `a`, for a part a renderer draws itself.
    pub fn color(self, a: &Appearance) -> gpui_kit::Hsla {
        let p = a.palette();
        // A series' copy ink; an export without it keeps the foreground.
        let series = |role: SeriesRole| a.series_text_color(role).map_or(p.ink.gpui(), |ink| ink.gpui());
        match self {
            SpecText::Foreground => p.ink.gpui(),
            SpecText::InkMuted => p.muted.gpui(),
            SpecText::InkSubtle => p.ink_subtle().gpui(),
            SpecText::InkHint => a.hint_ink(),
            SpecText::Danger => p.danger.gpui(),
            SpecText::OnPrimary => p.on_primary.gpui(),
            SpecText::OnFeedback => p.on_primary.gpui(),
            SpecText::Primary => p.primary.gpui(),
            SpecText::Series1Text => series(SeriesRole::One),
            SpecText::Series2Text => series(SeriesRole::Two),
            SpecText::Series3Text => series(SeriesRole::Three),
            SpecText::Series4Text => series(SeriesRole::Four),
            SpecText::Series5Text => series(SeriesRole::Five),
            SpecText::Series6Text => series(SeriesRole::Six),
            SpecText::SeriesHighlightText => series(SeriesRole::Highlight),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecTypeRole { Caption, Label, Body, Code, Heading, Title, Eyebrow, Display }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecWeight { Regular, Medium, Semibold, Bold }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecFamily { Sans, Code }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecNumeric { Tabular }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecTracking { Normal, Tight, Tighter, Wide }
/// The Brand's line height over a type role's own: `Snug` is `--reddb-line-height-snug` (1.25),
/// `Tight` is `--reddb-line-height-tight`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecLeading { Snug, Tight }

impl SpecTracking {
    /// The Brand letter spacing this names.
    pub fn letter_spacing(self) -> LetterSpacing {
        match self {
            SpecTracking::Normal => LetterSpacing::Normal,
            SpecTracking::Tight => LetterSpacing::Tight,
            SpecTracking::Tighter => LetterSpacing::Tighter,
            SpecTracking::Wide => LetterSpacing::Wide,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecTextAlign { Start, Center, End }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecOverflow { Visible, Hidden, Auto }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecMotion { None, Tactile, HoverLift, SurfacePop, SlideReveal }

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpecSlot {
    pub direction: Option<SpecDirection>,
    pub wrap: Option<bool>,
    pub align: Option<SpecAlign>,
    pub justify: Option<SpecJustify>,
    pub gap: Option<SpecGap>,
    pub padding: Option<SpecPadding>,
    pub padding_x: Option<SpecPadding>,
    pub padding_y: Option<SpecPadding>,
    pub padding_top: Option<SpecPadding>,
    pub padding_bottom: Option<SpecPadding>,
    /// Space above the part after a sibling. `apply` leaves it to the component, which
    /// alone knows whether the part leads its parent: see `resolve_space_before`.
    pub space_before: Option<SpecGap>,
    pub min_height: Option<SpecMinHeight>,
    pub min_width: Option<SpecMinWidth>,
    pub width_full: Option<bool>,
    /// A 1px width: a vertical rule's.
    pub width_hairline: Option<bool>,
    /// An icon rail's width: a control of this size with an inset each side, and its edge.
    pub rail_width: Option<SpecRailWidth>,
    pub height_full: Option<bool>,
    /// A fixed height on a Density row role, as a table row's.
    pub height: Option<SpecMinHeight>,
    pub thickness: Option<SpecThickness>,
    pub square: Option<SpecBox>,
    pub grow: Option<bool>,
    pub shrink: Option<bool>,
    /// The size the part starts at on the parent's main axis, after `grow`.
    pub basis: Option<SpecBasis>,
    pub radius: Option<SpecRadius>,
    pub surface: Option<SpecSurface>,
    pub border: Option<SpecBorder>,
    /// The one side a full `border` is drawn on; every side when unset.
    pub border_side: Option<SpecBorderSide>,
    /// The line the `border` is drawn with; solid when unset.
    pub border_style: Option<SpecBorderStyle>,
    pub text: Option<SpecText>,
    pub type_role: Option<SpecTypeRole>,
    pub weight: Option<SpecWeight>,
    pub family: Option<SpecFamily>,
    pub numeric: Option<SpecNumeric>,
    /// The letter spacing: a tracked face of the sans, as GPUI carries tracking in the family.
    pub tracking: Option<SpecTracking>,
    /// The line height over the type role's own, as the web's `leading-*`.
    pub leading: Option<SpecLeading>,
    pub text_align: Option<SpecTextAlign>,
    pub overflow: Option<SpecOverflow>,
    pub truncate: Option<bool>,
    pub motion: Option<SpecMotion>,
}

impl SpecSlot {
    /// A height role in pixels at this Density.
    pub fn resolve_height_role(role: SpecMinHeight, a: &Appearance) -> Pixels {
        let s = a.spatial();
        match role {
            SpecMinHeight::Zero => px(0.),
            SpecMinHeight::Control3xs => s.control_height_3xs(),
            SpecMinHeight::Control2xs => s.control_height_2xs(),
            SpecMinHeight::ControlXs => s.control_height_xs(),
            SpecMinHeight::ControlSm => s.control_height_sm(),
            SpecMinHeight::ControlMd => s.control_height_md(),
            SpecMinHeight::ControlLg => s.control_height_lg(),
            SpecMinHeight::ControlXl => s.control_height_xl(),
            SpecMinHeight::Control2xl => s.control_height_2xl(),
            SpecMinHeight::TableRow => s.table_row(),
            SpecMinHeight::RowCode => s.row_code(),
            SpecMinHeight::Row2xs => s.row_2xs(),
            SpecMinHeight::RowXs => s.row_xs(),
            SpecMinHeight::RowSm => s.row_sm(),
            SpecMinHeight::RowMd => s.row_md(),
            SpecMinHeight::TargetMin => s.target_min(),
        }
    }
    /// The slot's text role at this Density, if the Spec sets one.
    pub fn resolve_role(&self, a: &Appearance) -> Option<TextRole> {
        self.type_role.map(|role| match role {
            SpecTypeRole::Caption => TextRole::Caption,
            SpecTypeRole::Eyebrow => TextRole::Eyebrow,
            SpecTypeRole::Label => a.label_role(),
            SpecTypeRole::Body => TextRole::Body,
            SpecTypeRole::Code => TextRole::Code,
            SpecTypeRole::Heading => TextRole::Heading,
            SpecTypeRole::Title => TextRole::Title,
            SpecTypeRole::Display => TextRole::Display,
        })
    }
    /// The slot's line height in pixels: its role's, or the Spec's `leading` times the role's size,
    /// on a whole pixel as the web's `leading-*` sets it.
    pub fn resolve_line_height(&self, a: &Appearance) -> Option<Pixels> {
        self.resolve_role(a).map(|role| match self.leading {
            Some(SpecLeading::Snug) => Appearance::whole_line(a.text_size(role), 1.25),
            Some(SpecLeading::Tight) => Appearance::whole_line(a.text_size(role), a.tight_line_height()),
            None => a.text_line_height(role),
        })
    }
    /// The slot's min height in pixels at this Density, if the Spec sets one.
    pub fn resolve_min_height(&self, a: &Appearance) -> Option<Pixels> {
        self.min_height.map(|role| Self::resolve_height_role(role, a))
    }
    /// The slot's fixed height in pixels at this Density, if the Spec sets a row role.
    pub fn resolve_height(&self, a: &Appearance) -> Option<Pixels> {
        self.height.map(|role| Self::resolve_height_role(role, a))
    }
    /// The slot's `paddingX` on one side, in pixels at this Density (zero when unset).
    pub fn resolve_padding_x(&self, a: &Appearance) -> Pixels {
        self.padding_x.map_or(px(0.), |pad| Self::resolve_padding(pad, a))
    }
    /// The slot's `paddingY` on one side, in pixels at this Density (zero when unset).
    pub fn resolve_padding_y(&self, a: &Appearance) -> Pixels {
        self.padding_y.map_or(px(0.), |pad| Self::resolve_padding(pad, a))
    }
    pub fn resolve_gap(&self, a: &Appearance) -> Option<Pixels> {
        self.gap.map(|g| Self::resolve_gap_role(g, a))
    }
    /// The space above the part when a sibling precedes it, if the Spec sets `spaceBefore`.
    pub fn resolve_space_before(&self, a: &Appearance) -> Option<Pixels> {
        self.space_before.map(|g| Self::resolve_gap_role(g, a))
    }
    fn resolve_gap_role(g: SpecGap, a: &Appearance) -> Pixels {
        let s = a.spatial();
        match g {
            SpecGap::None => px(0.),
            SpecGap::GlyphCaption => px(a.caption_glyph().gap),
            SpecGap::GlyphLabel => px(a.label_glyph().gap),
            SpecGap::Sm => s.gap_sm(),
            SpecGap::Md => s.gap_md(),
            SpecGap::Lg => s.gap_lg(),
            SpecGap::LayoutSm => s.layout_gap_sm(),
            SpecGap::LayoutMd => s.layout_gap_md(),
            SpecGap::LayoutLg => s.layout_gap_lg(),
            SpecGap::Section => s.section_gap(),
        }
    }

    /// A bar's height on a gap role, if the Spec sets a `thickness`.
    pub fn resolve_thickness(&self, a: &Appearance) -> Option<Pixels> {
        let s = a.spatial();
        self.thickness.map(|t| match t {
            SpecThickness::Hairline => px(1.),
            SpecThickness::GapSm => s.gap_sm(),
            SpecThickness::GapMd => s.gap_md(),
        })
    }

    /// The square a `box` slot draws: a Density icon role, the label's glyph size, or the caption's.
    pub fn resolve_box(&self, a: &Appearance) -> Option<Pixels> {
        let s = a.spatial();
        self.square.map(|b| match b {
            SpecBox::IconSm => s.icon_size_sm(),
            SpecBox::IconMd => s.icon_size_md(),
            SpecBox::IconLg => s.icon_size_lg(),
            SpecBox::IconXl => s.icon_size_xl(),
            SpecBox::Glyph => px(a.label_glyph().size),
            SpecBox::GlyphCaption => px(a.caption_glyph().size),
            SpecBox::ControlXs => s.control_height_xs(),
            SpecBox::ControlSm => s.control_height_sm(),
            SpecBox::ControlMd => s.control_height_md(),
            SpecBox::ControlLg => s.control_height_lg(),
            SpecBox::ControlXl => s.control_height_xl(),
            // The rail's own width, without its edge, less a gap-md each side.
            SpecBox::RailTileXs => Self::rail_inner(s.control_height_xs(), a) - s.gap_md() * 2.,
            SpecBox::RailTileSm => Self::rail_inner(s.control_height_sm(), a) - s.gap_md() * 2.,
            SpecBox::RailTileMd => Self::rail_inner(s.control_height_md(), a) - s.gap_md() * 2.,
            SpecBox::RailTileLg => Self::rail_inner(s.control_height_lg(), a) - s.gap_md() * 2.,
        })
    }

    /// An icon rail's width: one control with an inset each side, never narrower
    /// than a touch target with its gutters, and the rail's 1px edge.
    pub fn resolve_rail_width(&self, a: &Appearance) -> Option<Pixels> {
        let s = a.spatial();
        self.rail_width.map(|w| {
            let unit = match w {
                SpecRailWidth::Xs => s.control_height_xs(),
                SpecRailWidth::Sm => s.control_height_sm(),
                SpecRailWidth::Md => s.control_height_md(),
                SpecRailWidth::Lg => s.control_height_lg(),
            };
            Self::rail_inner(unit, a) + px(1.)
        })
    }

    /// An icon rail's width inside its edge: one control with an inset each side,
    /// never narrower than a touch target with its gutters.
    fn rail_inner(unit: Pixels, a: &Appearance) -> Pixels {
        let s = a.spatial();
        (unit + s.inset_sm() * 2.).max(s.target_min() + s.gap_sm() * 2.)
    }

    fn resolve_padding(p: SpecPadding, a: &Appearance) -> Pixels {
        let s = a.spatial();
        match p {
            SpecPadding::None => px(0.),
            SpecPadding::GapSm => s.gap_sm(),
            SpecPadding::GapMd => s.gap_md(),
            SpecPadding::TableInset => s.table_inset(),
            SpecPadding::Sm => s.inset_sm(),
            SpecPadding::Md => s.inset_md(),
            SpecPadding::Lg => s.inset_lg(),
            SpecPadding::Section => s.section_inset(),
            SpecPadding::SectionGap => s.section_gap(),
            // The web's `py-10`: 2.5rem at every Density.
            SpecPadding::Region => px(40.),
        }
    }

    /// Apply every resolved token from this slot onto a block that holds text, as the
    /// web's text slots are: a long line wraps to the slot's width. Use it for any slot
    /// whose child is a string; `apply` makes a flex box, which keeps the line whole.
    pub fn apply_text(&self, el: Div, a: &Appearance) -> Div {
        self.apply(el, a).block()
    }

    /// Apply every resolved token from this slot directly onto a GPUI `Div`, as a flex box.
    /// A slot that holds text takes `apply_text` instead, or a long line won't wrap.
    pub fn apply(&self, el: Div, a: &Appearance) -> Div {
        let mut el = self.apply_styled(el, a);
        if self.motion == Some(SpecMotion::HoverLift) {
            el = crate::base::motion::with_hover_lift(el, a, false);
        }
        el
    }

    /// Apply the slot's layout, spacing, edge, colour and type tokens onto any styled element,
    /// such as a GPUI Kit tab list or button that is not a `Div`. Motion stays with `apply`.
    pub fn apply_styled<E: Styled>(&self, mut el: E, a: &Appearance) -> E {
        let s = a.spatial();
        let p = a.palette();
        el = el.flex();
        if let Some(dir) = self.direction {
            el = match dir {
                SpecDirection::Column => el.flex_col(),
                SpecDirection::Row => el.flex_row(),
            };
        }
        if self.wrap == Some(true) { el = el.flex_wrap(); }
        if let Some(align) = self.align {
            el = match align {
                SpecAlign::Stretch => el,
                SpecAlign::Start => el.items_start(),
                SpecAlign::Center | SpecAlign::Baseline => el.items_center(),
                SpecAlign::End => el.items_end(),
            };
        }
        if let Some(justify) = self.justify {
            el = match justify {
                SpecJustify::Start => el.justify_start(),
                SpecJustify::Center => el.justify_center(),
                SpecJustify::End => el.justify_end(),
                SpecJustify::Between => el.justify_between(),
            };
        }
        if let Some(gap) = self.resolve_gap(a) { el = el.gap(gap); }
        if let Some(pad) = self.padding { el = el.p(Self::resolve_padding(pad, a)); }
        if let Some(pad) = self.padding_x { el = el.px(Self::resolve_padding(pad, a)); }
        if let Some(pad) = self.padding_y { el = el.py(Self::resolve_padding(pad, a)); }
        if let Some(pad) = self.padding_top { el = el.pt(Self::resolve_padding(pad, a)); }
        if let Some(pad) = self.padding_bottom { el = el.pb(Self::resolve_padding(pad, a)); }
        if let Some(h) = self.resolve_min_height(a) { el = el.min_h(h); }
        if let Some(mw) = self.min_width {
            el = match mw {
                SpecMinWidth::Zero => el.min_w_0(),
                SpecMinWidth::TargetMin => el.min_w(s.target_min()),
            };
        }
        if self.width_full == Some(true) { el = el.w_full(); }
        if self.width_hairline == Some(true) { el = el.w(px(1.)); }
        if let Some(w) = self.resolve_rail_width(a) { el = el.w(w); }
        if self.height_full == Some(true) { el = el.h_full(); }
        if let Some(h) = self.resolve_height(a) { el = el.h(h); }
        if let Some(thickness) = self.resolve_thickness(a) { el = el.h(thickness); }
        if let Some(square) = self.resolve_box(a) { el = el.size(square); }
        if self.grow == Some(true) { el = el.flex_1(); }
        if let Some(shrink) = self.shrink { el = if shrink { el.flex_shrink_1() } else { el.flex_shrink_0() }; }
        if let Some(basis) = self.basis {
            el = match basis {
                SpecBasis::Zero => el.flex_basis(px(0.)),
                SpecBasis::Full => el.flex_basis(relative(1.)),
                SpecBasis::Container3xs => el.flex_basis(a.container(ContainerStep::ThreeXs)),
                SpecBasis::Container2xs => el.flex_basis(a.container(ContainerStep::TwoXs)),
                SpecBasis::ContainerXs => el.flex_basis(a.container(ContainerStep::Xs)),
                SpecBasis::ContainerSm => el.flex_basis(a.container(ContainerStep::Sm)),
                SpecBasis::ContainerMd => el.flex_basis(a.container(ContainerStep::Md)),
                SpecBasis::ContainerLg => el.flex_basis(a.container(ContainerStep::Lg)),
                SpecBasis::ContainerXl => el.flex_basis(a.container(ContainerStep::Xl)),
                SpecBasis::Container2xl => el.flex_basis(a.container(ContainerStep::TwoXl)),
                SpecBasis::Container3xl => el.flex_basis(a.container(ContainerStep::ThreeXl)),
            };
        }
        if let Some(radius) = self.radius {
            el = match radius {
                SpecRadius::None => el.rounded(px(0.)),
                // The web's `rounded-sm`: the Theme's radius-sm, 2px unless the Theme sets one.
                SpecRadius::Sm => el.rounded(a.system.tokens.typography().choice_radius.map_or(px(2.), px)),
                SpecRadius::Md => el.rounded(a.radius()),
                SpecRadius::Lg => el.rounded(a.panel_radius()),
                SpecRadius::Full => el.rounded(px(9999.)),
            };
        }
        if let Some(surface) = self.surface {
            el = match surface {
                SpecSurface::Transparent => el.bg(transparent_black()),
                SpecSurface::Base => el.bg(p.canvas.gpui()),
                SpecSurface::Raised => el.bg(p.raised.gpui()),
                SpecSurface::Sunken => el.bg(p.sunken.gpui()),
                SpecSurface::Overlay => el.bg(p.overlay().gpui()),
                SpecSurface::Primary => el.bg(p.primary.gpui()),
                // The web's `bg-muted` and `bg-state-subtle`, from the Theme's own roles.
                SpecSurface::Muted => el.bg(p.border_muted().gpui()),
                SpecSurface::Subtle => el.bg(p.state_subtle().gpui()),
                SpecSurface::Selected => el.bg(p.selected.gpui()),
            };
        }
        if let Some(border) = self.border {
            let color = match border {
                SpecBorder::None => None,
                // The web's `border-muted`: the translucent `muted` role, as `divider` below.
                SpecBorder::Muted | SpecBorder::Divider => Some(p.border_muted().gpui()),
                SpecBorder::ControlEdge => Some(a.workspace_colors().edge.gpui()),
                SpecBorder::ControlEdgeSubtle => Some(a.workspace_colors().edge_subtle().gpui()),
                SpecBorder::Primary => Some(p.primary.gpui()),
                SpecBorder::Transparent => Some(transparent_black()),
                // The palette carries one edge: the Application theme's base and sunken edges are one colour.
                SpecBorder::Edge | SpecBorder::EdgeDivider | SpecBorder::SunkenEdge => Some(p.border.gpui()),
                SpecBorder::OverlayEdge => Some(p.overlay_border().gpui()),
            };
            if let Some(color) = color {
                let side = match border {
                    SpecBorder::Divider | SpecBorder::EdgeDivider => SpecBorderSide::Bottom,
                    _ => self.border_side.unwrap_or(SpecBorderSide::All),
                };
                el = match side {
                    SpecBorderSide::All => el.border_1(),
                    SpecBorderSide::Top => el.border_t_1(),
                    SpecBorderSide::Bottom => el.border_b_1(),
                    SpecBorderSide::Start => el.border_l_1(),
                    SpecBorderSide::End => el.border_r_1(),
                }
                .border_color(color);
                if self.border_style == Some(SpecBorderStyle::Dashed) {
                    el = el.border_dashed();
                }
            }
        }
        if let Some(text) = self.text {
            el = el.text_color(text.color(a));
        }
        let role = self.resolve_role(a);
        if let Some(r) = role {
            el = el.type_role(a, r);
        }
        if self.leading.is_some() {
            if let Some(line) = self.resolve_line_height(a) { el = el.line_height(line); }
        }
        if let Some(weight) = self.weight {
            el = el.font_weight(match weight {
                SpecWeight::Regular => FontWeight::NORMAL,
                SpecWeight::Medium => FontWeight::MEDIUM,
                SpecWeight::Semibold => FontWeight::SEMIBOLD,
                SpecWeight::Bold => FontWeight::BOLD,
            });
        }
        // After the type role, which sets the Code role's own family. A sans
        // role keeps its tracked face: GPUI carries letter spacing in the family.
        if let Some(family) = self.family {
            el = el.font_family(match (family, role) {
                (SpecFamily::Sans, None | Some(TextRole::Code | TextRole::Tag)) => a.sans_family(),
                (SpecFamily::Sans, Some(r)) => a.text_family(r),
                (SpecFamily::Code, _) => a.mono_family(),
            });
        }
        // A sans text's tracking, as the web's `tracking-*`: code keeps its own spacing.
        let code = self.family == Some(SpecFamily::Code)
            || (self.family.is_none() && matches!(role, Some(TextRole::Code | TextRole::Tag)));
        if let (Some(tracking), false) = (self.tracking, code) {
            el = el.font_family(a.tracked_sans_family(tracking.letter_spacing()));
        }
        if self.numeric == Some(SpecNumeric::Tabular) {
            el = el.font_features(crate::tabular_figures());
        }
        if let Some(align) = self.text_align {
            el = match align {
                SpecTextAlign::Start => el.text_left(),
                SpecTextAlign::Center => el.text_center(),
                SpecTextAlign::End => el.text_right(),
            };
        }
        if self.overflow == Some(SpecOverflow::Hidden) { el = el.overflow_hidden(); }
        // A block, not the flex every slot is: a flex item keeps its text whole, so it would clip, not end in an ellipsis.
        if self.truncate == Some(true) { el = el.block().truncate(); }
        el
    }

    /// Apply every resolved token plus any entrance animation declared by `SpecMotion`.
    pub fn apply_animated(&self, el: Div, id: impl Into<ElementId>, a: &Appearance) -> AnyElement {
        let styled = self.apply(el, a);
        match self.motion {
            Some(SpecMotion::SurfacePop) => crate::base::motion::surface_pop(styled, id, a),
            Some(SpecMotion::SlideReveal) => crate::base::motion::slide_reveal(styled, id, a, px(0.), px(6.)),
            _ => styled.into_any_element(),
        }
    }
}

pub mod action_panel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub content: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.justify = Some(SpecJustify::End);
        slots.actions.gap = Some(SpecGap::Md);
        slots.actions.width_full = Some(true);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots
    }
}

pub mod command_palette {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub group: SpecSlot,
        pub heading: SpecSlot,
        pub identity: SpecSlot,
        pub item: SpecSlot,
        pub keys: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.group.direction = Some(SpecDirection::Column);
        slots.group.gap = Some(SpecGap::Sm);
        slots.heading.padding_y = Some(SpecPadding::Sm);
        slots.heading.text = Some(SpecText::InkMuted);
        slots.heading.type_role = Some(SpecTypeRole::Caption);
        slots.identity.direction = Some(SpecDirection::Column);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.identity.grow = Some(true);
        slots.item.direction = Some(SpecDirection::Row);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.width_full = Some(true);
        slots.item.radius = Some(SpecRadius::Md);
        slots.item.text = Some(SpecText::Foreground);
        slots.item.type_role = Some(SpecTypeRole::Label);
        slots.item.weight = Some(SpecWeight::Regular);
        slots.keys.direction = Some(SpecDirection::Row);
        slots.keys.align = Some(SpecAlign::Center);
        slots.keys.gap = Some(SpecGap::Sm);
        slots.keys.shrink = Some(false);
        match props.size {
            Size::Lg => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
                slots.heading.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
                slots.item.padding_x = Some(SpecPadding::Md);
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
                slots.heading.padding_x = Some(SpecPadding::Md);
            }
            Size::Sm => {
                slots.item.padding_x = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlSm);
                slots.heading.padding_x = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.item.padding_x = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlXs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.heading.padding_x = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod inspector_panel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub header: SpecSlot,
        pub identity: SpecSlot,
        pub root: SpecSlot,
        pub views: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.actions.shrink = Some(false);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Start);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.header.shrink = Some(false);
        slots.header.surface = Some(SpecSurface::Base);
        slots.header.border = Some(SpecBorder::Divider);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.identity.grow = Some(true);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.surface = Some(SpecSurface::Base);
        slots.root.text = Some(SpecText::Foreground);
        slots.views.min_width = Some(SpecMinWidth::Zero);
        slots.views.basis = Some(SpecBasis::Full);
        match props.size {
            Size::Lg => {
                slots.header.gap = Some(SpecGap::Md);
                slots.header.padding = Some(SpecPadding::Lg);
                slots.body.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
                slots.header.gap = Some(SpecGap::Md);
                slots.header.padding = Some(SpecPadding::Md);
                slots.body.padding = Some(SpecPadding::Md);
            }
            Size::Sm => {
                slots.header.gap = Some(SpecGap::Sm);
                slots.header.padding = Some(SpecPadding::Sm);
                slots.body.padding = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.header.gap = Some(SpecGap::Sm);
                slots.header.padding = Some(SpecPadding::GapMd);
                slots.body.padding = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod list_row {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub count: SpecSlot,
        pub description: SpecSlot,
        pub indicator: SpecSlot,
        pub leading: SpecSlot,
        pub root: SpecSlot,
        pub text: SpecSlot,
        pub title: SpecSlot,
        pub trailing: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Group,
        #[default]
        List,
        Nav,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.align = Some(SpecAlign::Center);
        slots.action.gap = Some(SpecGap::Md);
        slots.count.text = Some(SpecText::InkMuted);
        slots.count.type_role = Some(SpecTypeRole::Caption);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.indicator.align = Some(SpecAlign::Center);
        slots.indicator.text = Some(SpecText::InkMuted);
        slots.leading.align = Some(SpecAlign::Center);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.width_full = Some(true);
        slots.root.shrink = Some(false);
        slots.text.direction = Some(SpecDirection::Column);
        slots.text.min_width = Some(SpecMinWidth::Zero);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Label);
        slots.trailing.align = Some(SpecAlign::Center);
        slots.trailing.gap = Some(SpecGap::Md);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::RowMd);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::TableInset);
                slots.root.min_height = Some(SpecMinHeight::RowSm);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::RowXs);
            }
        }
        match props.variant {
            Variant::Group => {
                slots.root.space_before = Some(SpecGap::Lg);
                slots.title.text = Some(SpecText::InkSubtle);
                slots.title.type_role = Some(SpecTypeRole::Eyebrow);
                slots.title.weight = Some(SpecWeight::Semibold);
            }
            Variant::List => {
                slots.root.border = Some(SpecBorder::Divider);
            }
            Variant::Nav => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.radius = Some(SpecRadius::Sm);
            }
        }
        slots
    }
}

pub mod node_badge {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub dot: SpecSlot,
        pub name: SpecSlot,
        pub root: SpecSlot,
        pub status: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Labelled {
        False,
        #[default]
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Status {
        Degraded,
        Offline,
        Online,
        #[default]
        Unknown,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub labelled: Labelled,
        pub status: Status,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.dot.shrink = Some(false);
        slots.dot.radius = Some(SpecRadius::Full);
        slots.name.text = Some(SpecText::Foreground);
        slots.name.family = Some(SpecFamily::Code);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.radius = Some(SpecRadius::Full);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        match props.labelled {
            Labelled::False => {
            }
            Labelled::True => {
                slots.status.text = Some(SpecText::InkMuted);
            }
        }
        match props.status {
            Status::Degraded => {
            }
            Status::Offline => {
            }
            Status::Online => {
            }
            Status::Unknown => {
                slots.dot.surface = Some(SpecSurface::Transparent);
                slots.dot.border = Some(SpecBorder::ControlEdge);
            }
        }
        slots
    }
}

pub mod page_frame {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub aside: SpecSlot,
        pub body: SpecSlot,
        pub header: SpecSlot,
        pub inner: SpecSlot,
        pub main: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Layout {
        Dashboard,
        Detail,
        List,
        #[default]
        Settings,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub layout: Layout,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.aside.direction = Some(SpecDirection::Column);
        slots.aside.gap = Some(SpecGap::LayoutMd);
        slots.aside.min_width = Some(SpecMinWidth::Zero);
        slots.body.direction = Some(SpecDirection::Column);
        slots.body.gap = Some(SpecGap::LayoutMd);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.header.padding_bottom = Some(SpecPadding::Md);
        slots.header.border = Some(SpecBorder::Muted);
        slots.header.border_side = Some(SpecBorderSide::Bottom);
        slots.inner.direction = Some(SpecDirection::Column);
        slots.inner.gap = Some(SpecGap::LayoutMd);
        slots.inner.min_width = Some(SpecMinWidth::Zero);
        slots.inner.width_full = Some(true);
        slots.main.direction = Some(SpecDirection::Column);
        slots.main.gap = Some(SpecGap::LayoutMd);
        slots.main.min_width = Some(SpecMinWidth::Zero);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.padding_x = Some(SpecPadding::Md);
        slots.root.padding_y = Some(SpecPadding::Lg);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        match props.layout {
            Layout::Dashboard => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.inner.gap = Some(SpecGap::LayoutSm);
                slots.body.gap = Some(SpecGap::LayoutSm);
                slots.main.gap = Some(SpecGap::LayoutSm);
            }
            Layout::Detail => {
                slots.inner.gap = Some(SpecGap::LayoutMd);
                slots.body.gap = Some(SpecGap::LayoutMd);
            }
            Layout::List => {
                slots.inner.gap = Some(SpecGap::LayoutMd);
                slots.body.gap = Some(SpecGap::LayoutMd);
            }
            Layout::Settings => {
                slots.inner.gap = Some(SpecGap::LayoutMd);
                slots.body.gap = Some(SpecGap::LayoutMd);
            }
        }
        slots
    }
}

pub mod page_heading {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub context: SpecSlot,
        pub description: SpecSlot,
        pub identity: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.context.text = Some(SpecText::InkMuted);
        slots.context.type_role = Some(SpecTypeRole::Body);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.identity.direction = Some(SpecDirection::Column);
        slots.identity.gap = Some(SpecGap::Sm);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.identity.grow = Some(true);
        slots.identity.basis = Some(SpecBasis::ContainerXs);
        slots.root.wrap = Some(true);
        slots.root.align = Some(SpecAlign::End);
        slots.root.justify = Some(SpecJustify::Between);
        slots.root.gap = Some(SpecGap::Lg);
        slots.root.padding_bottom = Some(SpecPadding::Md);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::SunkenEdge);
        slots.root.border_side = Some(SpecBorderSide::Bottom);
        slots.title.type_role = Some(SpecTypeRole::Title);
        slots
    }
}

pub mod sidebar_navigation {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub heading: SpecSlot,
        pub icon: SpecSlot,
        pub item: SpecSlot,
        pub list: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.heading.text = Some(SpecText::InkSubtle);
        slots.heading.type_role = Some(SpecTypeRole::Eyebrow);
        slots.icon.shrink = Some(false);
        slots.item.direction = Some(SpecDirection::Row);
        slots.item.align = Some(SpecAlign::Center);
        slots.list.direction = Some(SpecDirection::Column);
        slots.list.gap = Some(SpecGap::Sm);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.width_full = Some(true);
        slots.root.surface = Some(SpecSurface::Sunken);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.item.gap = Some(SpecGap::GlyphLabel);
                slots.item.padding_x = Some(SpecPadding::Md);
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
                slots.item.type_role = Some(SpecTypeRole::Body);
                slots.item.leading = Some(SpecLeading::Tight);
                slots.icon.square = Some(SpecBox::Glyph);
            }
            Size::Md => {
                slots.item.gap = Some(SpecGap::GlyphLabel);
                slots.item.padding_x = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
                slots.item.type_role = Some(SpecTypeRole::Body);
                slots.item.leading = Some(SpecLeading::Tight);
                slots.icon.square = Some(SpecBox::Glyph);
            }
            Size::Sm => {
                slots.item.gap = Some(SpecGap::GlyphLabel);
                slots.item.padding_x = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlSm);
                slots.item.type_role = Some(SpecTypeRole::Label);
                slots.item.leading = Some(SpecLeading::Tight);
                slots.icon.square = Some(SpecBox::Glyph);
            }
            Size::Xs => {
                slots.item.gap = Some(SpecGap::GlyphCaption);
                slots.item.padding_x = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlXs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.leading = Some(SpecLeading::Tight);
                slots.icon.square = Some(SpecBox::GlyphCaption);
            }
        }
        slots
    }
}

pub mod sidebar_panel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub body: SpecSlot,
        pub controls: SpecSlot,
        pub eyebrow: SpecSlot,
        pub footer: SpecSlot,
        pub header: SpecSlot,
        pub lead: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.body.grow = Some(true);
        slots.controls.direction = Some(SpecDirection::Column);
        slots.controls.gap = Some(SpecGap::Md);
        slots.controls.shrink = Some(false);
        slots.eyebrow.min_width = Some(SpecMinWidth::Zero);
        slots.eyebrow.text = Some(SpecText::InkSubtle);
        slots.eyebrow.type_role = Some(SpecTypeRole::Eyebrow);
        slots.eyebrow.leading = Some(SpecLeading::Snug);
        slots.footer.direction = Some(SpecDirection::Column);
        slots.footer.gap = Some(SpecGap::Md);
        slots.footer.shrink = Some(false);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Md);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.header.shrink = Some(false);
        slots.lead.direction = Some(SpecDirection::Column);
        slots.lead.min_width = Some(SpecMinWidth::Zero);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.min_width = Some(SpecMinWidth::Zero);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots.title.leading = Some(SpecLeading::Snug);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.justify = Some(SpecJustify::Between);
        slots.toolbar.gap = Some(SpecGap::Sm);
        slots.toolbar.padding_x = Some(SpecPadding::Sm);
        slots.toolbar.padding_y = Some(SpecPadding::GapSm);
        slots.toolbar.shrink = Some(false);
        match props.size {
            Size::Lg => {
                slots.header.padding_x = Some(SpecPadding::Lg);
                slots.header.padding_top = Some(SpecPadding::Lg);
                slots.header.padding_bottom = Some(SpecPadding::Sm);
                slots.controls.padding_x = Some(SpecPadding::Lg);
                slots.body.padding_x = Some(SpecPadding::Md);
                slots.body.padding_y = Some(SpecPadding::Md);
                slots.footer.padding = Some(SpecPadding::Md);
            }
            Size::Md => {
                slots.header.padding_x = Some(SpecPadding::Md);
                slots.header.padding_top = Some(SpecPadding::Md);
                slots.header.padding_bottom = Some(SpecPadding::GapMd);
                slots.controls.padding_x = Some(SpecPadding::Md);
                slots.body.padding_x = Some(SpecPadding::Sm);
                slots.body.padding_y = Some(SpecPadding::Sm);
                slots.footer.padding = Some(SpecPadding::Sm);
            }
            Size::Sm => {
                slots.header.gap = Some(SpecGap::Sm);
                slots.header.padding_x = Some(SpecPadding::Sm);
                slots.header.padding_top = Some(SpecPadding::Sm);
                slots.header.padding_bottom = Some(SpecPadding::GapSm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Semibold);
                slots.title.leading = Some(SpecLeading::Snug);
                slots.controls.gap = Some(SpecGap::Sm);
                slots.controls.padding_x = Some(SpecPadding::Sm);
                slots.body.padding_x = Some(SpecPadding::GapMd);
                slots.body.padding_y = Some(SpecPadding::GapMd);
                slots.footer.gap = Some(SpecGap::Sm);
                slots.footer.padding = Some(SpecPadding::GapMd);
            }
            Size::Xs => {
                slots.header.gap = Some(SpecGap::Sm);
                slots.header.padding_x = Some(SpecPadding::GapMd);
                slots.header.padding_top = Some(SpecPadding::GapMd);
                slots.header.padding_bottom = Some(SpecPadding::GapSm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Semibold);
                slots.title.leading = Some(SpecLeading::Snug);
                slots.controls.gap = Some(SpecGap::Sm);
                slots.controls.padding_x = Some(SpecPadding::GapMd);
                slots.body.padding_x = Some(SpecPadding::GapSm);
                slots.body.padding_y = Some(SpecPadding::GapSm);
                slots.footer.gap = Some(SpecGap::Sm);
                slots.footer.padding = Some(SpecPadding::GapSm);
            }
        }
        slots
    }
}

pub mod sidebar_rail {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub current: SpecSlot,
        pub current_glyph: SpecSlot,
        pub glyph: SpecSlot,
        pub item: SpecSlot,
        pub label: SpecSlot,
        pub list: SpecSlot,
        pub region: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Indicator {
        #[default]
        Bar,
        Tint,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Labelled {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub indicator: Indicator,
        pub labelled: Labelled,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.current.surface = Some(SpecSurface::Selected);
        slots.current.text = Some(SpecText::Foreground);
        slots.glyph.square = Some(SpecBox::IconXl);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.justify = Some(SpecJustify::Center);
        slots.item.shrink = Some(false);
        slots.item.radius = Some(SpecRadius::Md);
        slots.item.text = Some(SpecText::InkMuted);
        slots.item.type_role = Some(SpecTypeRole::Label);
        slots.item.motion = Some(SpecMotion::Tactile);
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.list.direction = Some(SpecDirection::Column);
        slots.list.align = Some(SpecAlign::Center);
        slots.list.gap = Some(SpecGap::Md);
        slots.list.width_full = Some(true);
        slots.region.direction = Some(SpecDirection::Column);
        slots.region.align = Some(SpecAlign::Center);
        slots.region.gap = Some(SpecGap::Md);
        slots.region.width_full = Some(true);
        slots.region.shrink = Some(false);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.padding_x = Some(SpecPadding::GapSm);
        slots.root.padding_y = Some(SpecPadding::Sm);
        slots.root.height_full = Some(true);
        slots.root.shrink = Some(false);
        slots.root.surface = Some(SpecSurface::Sunken);
        slots.root.text = Some(SpecText::Foreground);
        match props.indicator {
            Indicator::Bar => {
            }
            Indicator::Tint => {
                slots.current.surface = Some(SpecSurface::Raised);
                slots.current_glyph.text = Some(SpecText::Primary);
            }
        }
        match props.labelled {
            Labelled::False => {
            }
            Labelled::True => {
                slots.region.gap = Some(SpecGap::Lg);
                slots.list.gap = Some(SpecGap::Lg);
                slots.item.direction = Some(SpecDirection::Column);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_x = Some(SpecPadding::GapSm);
                slots.item.padding_y = Some(SpecPadding::GapSm);
                slots.item.width_full = Some(true);
            }
        }
        match props.size {
            Size::Lg => {
                slots.root.rail_width = Some(SpecRailWidth::Lg);
            }
            Size::Md => {
                slots.root.rail_width = Some(SpecRailWidth::Md);
            }
            Size::Sm => {
                slots.root.rail_width = Some(SpecRailWidth::Sm);
            }
            Size::Xs => {
                slots.root.rail_width = Some(SpecRailWidth::Xs);
            }
        }
        if props.labelled == Labelled::False && props.size == Size::Xs {
            slots.item.square = Some(SpecBox::ControlSm);
            slots.glyph.square = Some(SpecBox::IconMd);
        }
        if props.labelled == Labelled::False && props.size == Size::Sm {
            slots.item.square = Some(SpecBox::ControlMd);
            slots.glyph.square = Some(SpecBox::IconLg);
        }
        if props.labelled == Labelled::False && props.size == Size::Md {
            slots.item.square = Some(SpecBox::ControlLg);
        }
        if props.labelled == Labelled::False && props.size == Size::Lg {
            slots.item.square = Some(SpecBox::ControlXl);
        }
        if props.indicator == Indicator::Tint && props.labelled == Labelled::False && props.size == Size::Xs {
            slots.item.square = Some(SpecBox::RailTileXs);
        }
        if props.indicator == Indicator::Tint && props.labelled == Labelled::False && props.size == Size::Sm {
            slots.item.square = Some(SpecBox::RailTileSm);
        }
        if props.indicator == Indicator::Tint && props.labelled == Labelled::False && props.size == Size::Md {
            slots.item.square = Some(SpecBox::RailTileMd);
        }
        if props.indicator == Indicator::Tint && props.labelled == Labelled::False && props.size == Size::Lg {
            slots.item.square = Some(SpecBox::RailTileLg);
        }
        slots
    }
}

pub mod status_bar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub control: SpecSlot,
        pub group: SpecSlot,
        pub item: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.control.direction = Some(SpecDirection::Row);
        slots.control.align = Some(SpecAlign::Center);
        slots.control.gap = Some(SpecGap::Sm);
        slots.group.direction = Some(SpecDirection::Row);
        slots.group.align = Some(SpecAlign::Center);
        slots.group.gap = Some(SpecGap::Md);
        slots.group.min_width = Some(SpecMinWidth::Zero);
        slots.item.direction = Some(SpecDirection::Row);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.gap = Some(SpecGap::GlyphCaption);
        slots.item.padding_x = Some(SpecPadding::GapSm);
        slots.item.radius = Some(SpecRadius::Sm);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Between);
        slots.root.gap = Some(SpecGap::Lg);
        slots.root.padding_x = Some(SpecPadding::Sm);
        slots.root.width_full = Some(true);
        slots.root.surface = Some(SpecSurface::Sunken);
        slots.root.text = Some(SpecText::InkMuted);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.item.gap = Some(SpecGap::GlyphLabel);
                slots.item.padding_x = Some(SpecPadding::GapMd);
            }
            Size::Md => {
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.item.gap = Some(SpecGap::GlyphLabel);
            }
            Size::Sm => {
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xs => {
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod toolbar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub item: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Appearance {
        #[default]
        Outline,
        Plain,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Orientation {
        #[default]
        Horizontal,
        Vertical,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub appearance: Appearance,
        pub orientation: Orientation,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.item.align = Some(SpecAlign::Center);
        slots.item.shrink = Some(false);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Sm);
        match props.appearance {
            Appearance::Outline => {
                slots.root.padding = Some(SpecPadding::Sm);
                slots.root.radius = Some(SpecRadius::Md);
                slots.root.surface = Some(SpecSurface::Base);
                slots.root.border = Some(SpecBorder::Muted);
            }
            Appearance::Plain => {
                slots.root.padding = Some(SpecPadding::None);
                slots.root.surface = Some(SpecSurface::Transparent);
                slots.root.border = Some(SpecBorder::None);
            }
        }
        match props.orientation {
            Orientation::Horizontal => {
                slots.root.wrap = Some(true);
            }
            Orientation::Vertical => {
                slots.root.direction = Some(SpecDirection::Column);
                slots.root.align = Some(SpecAlign::Stretch);
            }
        }
        match props.size {
            Size::Lg => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
                slots.item.type_role = Some(SpecTypeRole::Label);
                slots.item.leading = Some(SpecLeading::Tight);
            }
            Size::Md => {
                slots.item.padding_x = Some(SpecPadding::Md);
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
                slots.item.type_role = Some(SpecTypeRole::Label);
                slots.item.leading = Some(SpecLeading::Tight);
            }
            Size::Sm => {
                slots.item.padding_x = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlSm);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.weight = Some(SpecWeight::Medium);
                slots.item.leading = Some(SpecLeading::Tight);
            }
        }
        slots
    }
}

pub mod workspace_tabs {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub empty: SpecSlot,
        pub header: SpecSlot,
        pub panel: SpecSlot,
        pub root: SpecSlot,
        pub status: SpecSlot,
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.empty.padding = Some(SpecPadding::Md);
        slots.empty.text = Some(SpecText::InkMuted);
        slots.empty.type_role = Some(SpecTypeRole::Body);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.header.shrink = Some(false);
        slots.header.surface = Some(SpecSurface::Sunken);
        slots.header.border = Some(SpecBorder::Edge);
        slots.header.border_side = Some(SpecBorderSide::Bottom);
        slots.panel.padding = Some(SpecPadding::Md);
        slots.panel.min_height = Some(SpecMinHeight::Zero);
        slots.panel.min_width = Some(SpecMinWidth::Zero);
        slots.panel.grow = Some(true);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.status.align = Some(SpecAlign::Center);
        slots.status.shrink = Some(false);
        slots.status.text = Some(SpecText::InkMuted);
        slots.status.type_role = Some(SpecTypeRole::Caption);
        slots.trigger.direction = Some(SpecDirection::Row);
        slots.trigger.align = Some(SpecAlign::Center);
        slots.trigger.justify = Some(SpecJustify::Start);
        slots.trigger.min_width = Some(SpecMinWidth::TargetMin);
        match props.size {
            Size::Lg => {
                slots.trigger.gap = Some(SpecGap::Sm);
                slots.trigger.padding_x = Some(SpecPadding::Md);
                slots.trigger.padding_y = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.trigger.gap = Some(SpecGap::Sm);
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.padding_y = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
                slots.trigger.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.trigger.gap = Some(SpecGap::GlyphCaption);
                slots.trigger.padding_x = Some(SpecPadding::GapMd);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod alert {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::Transparent);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod badge {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXl,
        #[default]
        TwoXs,
        ThreeXs,
        Lg,
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Filled,
        Neutral,
        Outline,
        Text,
        #[default]
        Tinted,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Center);
        slots.root.gap = Some(SpecGap::GlyphCaption);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::Transparent);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        slots.root.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::TwoXl => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::TwoXs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
            }
            Size::ThreeXs => {
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control3xs);
                slots.root.radius = Some(SpecRadius::Sm);
            }
            Size::Lg => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        match props.variant {
            Variant::Filled => {
            }
            Variant::Neutral => {
            }
            Variant::Outline => {
            }
            Variant::Text => {
                slots.root.padding_x = Some(SpecPadding::None);
                slots.root.border = Some(SpecBorder::None);
            }
            Variant::Tinted => {
            }
        }
        slots
    }
}

pub mod button {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXl,
        TwoXs,
        ThreeXs,
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Ghost,
        Primary,
        #[default]
        Secondary,
        Soft,
        Text,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Center);
        slots.root.gap = Some(SpecGap::GlyphLabel);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.type_role = Some(SpecTypeRole::Label);
        slots.root.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::TwoXl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::TwoXs => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
            Size::ThreeXs => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control3xs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
        }
        match props.variant {
            Variant::Ghost => {
                slots.root.surface = Some(SpecSurface::Transparent);
                slots.root.border = Some(SpecBorder::Transparent);
                slots.root.text = Some(SpecText::InkMuted);
            }
            Variant::Primary => {
                slots.root.surface = Some(SpecSurface::Primary);
                slots.root.border = Some(SpecBorder::Transparent);
                slots.root.text = Some(SpecText::OnPrimary);
            }
            Variant::Secondary => {
                slots.root.surface = Some(SpecSurface::Transparent);
                slots.root.border = Some(SpecBorder::ControlEdge);
                slots.root.text = Some(SpecText::Foreground);
            }
            Variant::Soft => {
                slots.root.surface = Some(SpecSurface::Subtle);
                slots.root.border = Some(SpecBorder::ControlEdgeSubtle);
                slots.root.text = Some(SpecText::Foreground);
            }
            Variant::Text => {
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.surface = Some(SpecSurface::Transparent);
                slots.root.border = Some(SpecBorder::Transparent);
                slots.root.text = Some(SpecText::InkMuted);
            }
        }
        slots
    }
}

pub mod card {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub body: SpecSlot,
        pub description: SpecSlot,
        pub footer: SpecSlot,
        pub header: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Padding {
        #[default]
        Md,
        None,
        Sm,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        #[default]
        Outline,
        Plain,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub padding: Padding,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.body.direction = Some(SpecDirection::Column);
        slots.body.gap = Some(SpecGap::LayoutSm);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.footer.direction = Some(SpecDirection::Row);
        slots.footer.wrap = Some(true);
        slots.footer.align = Some(SpecAlign::Center);
        slots.footer.gap = Some(SpecGap::Md);
        slots.header.direction = Some(SpecDirection::Column);
        slots.header.gap = Some(SpecGap::Sm);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots.title.leading = Some(SpecLeading::Tight);
        match props.padding {
            Padding::Md => {
                slots.header.padding = Some(SpecPadding::Md);
                slots.body.padding = Some(SpecPadding::Md);
                slots.footer.padding = Some(SpecPadding::Md);
            }
            Padding::None => {
                slots.header.padding = Some(SpecPadding::None);
                slots.body.padding = Some(SpecPadding::None);
                slots.footer.padding = Some(SpecPadding::None);
            }
            Padding::Sm => {
                slots.header.padding = Some(SpecPadding::Sm);
                slots.body.padding = Some(SpecPadding::Sm);
                slots.footer.padding = Some(SpecPadding::Sm);
            }
        }
        match props.variant {
            Variant::Outline => {
                slots.root.border = Some(SpecBorder::Muted);
            }
            Variant::Plain => {
                slots.root.border = Some(SpecBorder::Transparent);
            }
        }
        slots
    }
}

pub mod celebration {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub overlay: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.overlay.overflow = Some(SpecOverflow::Visible);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Center);
        slots
    }
}

pub mod checkbox {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub r#box: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.r#box.square = Some(SpecBox::IconMd);
        slots.r#box.radius = Some(SpecRadius::Sm);
        slots.r#box.surface = Some(SpecSurface::Base);
        slots.r#box.border = Some(SpecBorder::ControlEdge);
        slots.root.square = Some(SpecBox::ControlSm);
        slots.root.shrink = Some(false);
        slots
    }
}

pub mod code_block {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub code: SpecSlot,
        pub language: SpecSlot,
        pub pre: SpecSlot,
        pub root: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Flush {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub flush: Flush,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.code.text = Some(SpecText::Foreground);
        slots.code.type_role = Some(SpecTypeRole::Code);
        slots.code.family = Some(SpecFamily::Code);
        slots.language.text = Some(SpecText::InkMuted);
        slots.language.type_role = Some(SpecTypeRole::Body);
        slots.pre.padding = Some(SpecPadding::Md);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.justify = Some(SpecJustify::Between);
        slots.toolbar.gap = Some(SpecGap::Md);
        slots.toolbar.padding_x = Some(SpecPadding::Md);
        slots.toolbar.padding_y = Some(SpecPadding::Sm);
        slots.toolbar.border = Some(SpecBorder::Divider);
        match props.flush {
            Flush::False => {
            }
            Flush::True => {
                slots.root.radius = Some(SpecRadius::None);
                slots.root.border = Some(SpecBorder::None);
            }
        }
        slots
    }
}

pub mod control_group {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Orientation {
        #[default]
        Horizontal,
        Vertical,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub orientation: Orientation,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.orientation {
            Orientation::Horizontal => {
                slots.root.direction = Some(SpecDirection::Row);
                slots.root.wrap = Some(true);
                slots.root.align = Some(SpecAlign::Center);
            }
            Orientation::Vertical => {
                slots.root.direction = Some(SpecDirection::Column);
                slots.root.wrap = Some(false);
                slots.root.align = Some(SpecAlign::Stretch);
            }
        }
        slots
    }
}

pub mod description_list {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub detail: SpecSlot,
        pub item: SpecSlot,
        pub root: SpecSlot,
        pub term: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.detail.min_width = Some(SpecMinWidth::Zero);
        slots.detail.text = Some(SpecText::Foreground);
        slots.detail.type_role = Some(SpecTypeRole::Body);
        slots.item.align = Some(SpecAlign::Baseline);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.term.text = Some(SpecText::InkMuted);
        slots.term.type_role = Some(SpecTypeRole::Label);
        match props.size {
            Size::Lg => {
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.item.align = Some(SpecAlign::Center);
                slots.item.padding_y = Some(SpecPadding::None);
                slots.item.min_height = Some(SpecMinHeight::RowSm);
            }
            Size::Xs => {
                slots.item.align = Some(SpecAlign::Center);
                slots.item.padding_y = Some(SpecPadding::None);
                slots.item.min_height = Some(SpecMinHeight::RowXs);
                slots.term.type_role = Some(SpecTypeRole::Caption);
                slots.detail.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod dialog {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub description: SpecSlot,
        pub header: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.justify = Some(SpecJustify::End);
        slots.actions.gap = Some(SpecGap::Md);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.header.direction = Some(SpecDirection::Column);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Lg);
        slots.root.padding = Some(SpecPadding::Lg);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots
    }
}

pub mod disclosure {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub root: SpecSlot,
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Flush,
        #[default]
        Framed,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.padding = Some(SpecPadding::Md);
        slots.content.text = Some(SpecText::Foreground);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::Muted);
        slots.trigger.justify = Some(SpecJustify::Between);
        slots.trigger.width_full = Some(true);
        match props.variant {
            Variant::Flush => {
                slots.root.radius = Some(SpecRadius::None);
                slots.root.border = Some(SpecBorder::None);
                slots.trigger.padding_x = Some(SpecPadding::None);
                slots.trigger.min_height = Some(SpecMinHeight::RowSm);
                slots.trigger.border = Some(SpecBorder::None);
                slots.trigger.text = Some(SpecText::InkMuted);
                slots.trigger.type_role = Some(SpecTypeRole::Eyebrow);
                slots.content.padding = Some(SpecPadding::None);
            }
            Variant::Framed => {
            }
        }
        slots
    }
}

pub mod divider {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub rule: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Labelled {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Orientation {
        #[default]
        Horizontal,
        Vertical,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub labelled: Labelled,
        pub orientation: Orientation,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.shrink = Some(false);
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.root.shrink = Some(false);
        slots.rule.thickness = Some(SpecThickness::Hairline);
        slots.rule.grow = Some(true);
        slots.rule.surface = Some(SpecSurface::Muted);
        match props.labelled {
            Labelled::False => {
                slots.root.surface = Some(SpecSurface::Muted);
            }
            Labelled::True => {
                slots.root.direction = Some(SpecDirection::Row);
                slots.root.align = Some(SpecAlign::Center);
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        match props.orientation {
            Orientation::Horizontal => {
                slots.root.width_full = Some(true);
            }
            Orientation::Vertical => {
                slots.root.width_hairline = Some(true);
            }
        }
        if props.labelled == Labelled::False && props.orientation == Orientation::Horizontal {
            slots.root.thickness = Some(SpecThickness::Hairline);
        }
        slots
    }
}

pub mod dropdown_menu {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub item: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.padding = Some(SpecPadding::Sm);
        slots.item.direction = Some(SpecDirection::Row);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.width_full = Some(true);
        slots.item.radius = Some(SpecRadius::Md);
        slots.item.text = Some(SpecText::Foreground);
        slots.item.type_role = Some(SpecTypeRole::Label);
        slots.item.weight = Some(SpecWeight::Regular);
        match props.size {
            Size::Lg => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.item.padding_x = Some(SpecPadding::Md);
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.item.padding_x = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xs => {
                slots.item.padding_x = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlXs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod empty_state {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub description: SpecSlot,
        pub hint: SpecSlot,
        pub media: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Bordered {
        False,
        #[default]
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        #[default]
        Md,
        Sm,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub bordered: Bordered,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.justify = Some(SpecJustify::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.description.text = Some(SpecText::InkMuted);
        slots.hint.radius = Some(SpecRadius::Md);
        slots.hint.border = Some(SpecBorder::Muted);
        slots.hint.text = Some(SpecText::InkMuted);
        slots.hint.type_role = Some(SpecTypeRole::Caption);
        slots.hint.family = Some(SpecFamily::Code);
        slots.media.text = Some(SpecText::InkMuted);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Center);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.text_align = Some(SpecTextAlign::Center);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.bordered {
            Bordered::False => {
                slots.root.border = Some(SpecBorder::Transparent);
            }
            Bordered::True => {
                slots.root.border = Some(SpecBorder::Muted);
                slots.root.border_style = Some(SpecBorderStyle::Dashed);
            }
        }
        match props.size {
            Size::Md => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Region);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod field {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub error: SpecSlot,
        pub help: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Layout {
        Inline,
        #[default]
        Stacked,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub layout: Layout,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.error.text = Some(SpecText::Danger);
        slots.error.type_role = Some(SpecTypeRole::Label);
        slots.help.text = Some(SpecText::InkHint);
        slots.help.type_role = Some(SpecTypeRole::Label);
        slots.help.weight = Some(SpecWeight::Regular);
        slots.label.text = Some(SpecText::Foreground);
        slots.label.type_role = Some(SpecTypeRole::Label);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.layout {
            Layout::Inline => {
                slots.root.width_full = Some(false);
            }
            Layout::Stacked => {
                slots.root.width_full = Some(true);
            }
        }
        slots
    }
}

pub mod fieldset {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub legend: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.legend.text = Some(SpecText::Foreground);
        slots.legend.type_role = Some(SpecTypeRole::Label);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.padding = Some(SpecPadding::None);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.border = Some(SpecBorder::None);
        slots
    }
}

pub mod heading {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Role {
        Display,
        #[default]
        Heading,
        Title,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub role: Role,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.text = Some(SpecText::Foreground);
        match props.role {
            Role::Display => {
                slots.root.type_role = Some(SpecTypeRole::Display);
            }
            Role::Heading => {
                slots.root.type_role = Some(SpecTypeRole::Heading);
            }
            Role::Title => {
                slots.root.type_role = Some(SpecTypeRole::Title);
            }
        }
        slots
    }
}

pub mod icon {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Text,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        match props.size {
            Size::Lg => {
                slots.root.square = Some(SpecBox::IconLg);
            }
            Size::Md => {
                slots.root.square = Some(SpecBox::IconMd);
            }
            Size::Sm => {
                slots.root.square = Some(SpecBox::IconSm);
            }
            Size::Text => {
                slots.root.square = Some(SpecBox::Glyph);
            }
            Size::Xs => {
                slots.root.square = Some(SpecBox::GlyphCaption);
            }
        }
        slots
    }
}

pub mod input {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Flush {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXl,
        TwoXs,
        ThreeXs,
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Filled,
        #[default]
        Outline,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub flush: Flush,
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.align = Some(SpecAlign::Center);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::ControlEdge);
        match props.flush {
            Flush::False => {
            }
            Flush::True => {
            }
        }
        match props.size {
            Size::TwoXl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::TwoXs => {
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
            }
            Size::ThreeXs => {
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control3xs);
            }
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        match props.variant {
            Variant::Filled => {
                slots.root.surface = Some(SpecSurface::Muted);
                slots.root.border = Some(SpecBorder::ControlEdgeSubtle);
            }
            Variant::Outline => {
            }
        }
        if props.flush == Flush::True && props.variant == Variant::Outline {
            slots.root.padding_x = Some(SpecPadding::None);
            slots.root.surface = Some(SpecSurface::Transparent);
            slots.root.border = Some(SpecBorder::Transparent);
        }
        if props.flush == Flush::True && props.variant == Variant::Filled {
            slots.root.padding_x = Some(SpecPadding::None);
            slots.root.surface = Some(SpecSurface::Transparent);
            slots.root.border = Some(SpecBorder::Transparent);
        }
        slots
    }
}

pub mod input_group {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub addon: SpecSlot,
        pub field: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.field.min_width = Some(SpecMinWidth::Zero);
        slots.field.grow = Some(true);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xs => {
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod label {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Label);
        slots
    }
}

pub mod notification {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub copy: SpecSlot,
        pub description: SpecSlot,
        pub dismiss: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.copy.direction = Some(SpecDirection::Column);
        slots.copy.gap = Some(SpecGap::Sm);
        slots.copy.min_width = Some(SpecMinWidth::Zero);
        slots.copy.grow = Some(true);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.dismiss.shrink = Some(false);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Start);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.padding_x = Some(SpecPadding::Md);
        slots.root.padding_y = Some(SpecPadding::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::Transparent);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        slots
    }
}

pub mod number_field {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub input: SpecSlot,
        pub root: SpecSlot,
        pub step: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.input.min_width = Some(SpecMinWidth::Zero);
        slots.input.numeric = Some(SpecNumeric::Tabular);
        slots.input.text_align = Some(SpecTextAlign::Center);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.step.padding_x = Some(SpecPadding::None);
        slots.step.shrink = Some(false);
        slots
    }
}

pub mod number_ticker {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Family {
        #[default]
        Code,
        Inherit,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub family: Family,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.numeric = Some(SpecNumeric::Tabular);
        match props.family {
            Family::Code => {
                slots.root.family = Some(SpecFamily::Code);
            }
            Family::Inherit => {
            }
        }
        slots
    }
}

pub mod popover {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots
    }
}

pub mod progress {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub track: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.track.width_full = Some(true);
        slots.track.thickness = Some(SpecThickness::GapMd);
        slots.track.radius = Some(SpecRadius::Full);
        slots.track.surface = Some(SpecSurface::Muted);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        slots
    }
}

pub mod radio_group {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub r#box: SpecSlot,
        pub choice: SpecSlot,
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub label: SpecSlot,
        pub list: SpecSlot,
        pub option: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Cards,
        #[default]
        List,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.r#box.square = Some(SpecBox::IconMd);
        slots.r#box.radius = Some(SpecRadius::Full);
        slots.r#box.surface = Some(SpecSurface::Base);
        slots.r#box.border = Some(SpecBorder::ControlEdge);
        slots.choice.square = Some(SpecBox::ControlSm);
        slots.choice.shrink = Some(false);
        slots.content.gap = Some(SpecGap::Sm);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.list.gap = Some(SpecGap::Sm);
        slots.option.align = Some(SpecAlign::Center);
        slots.option.gap = Some(SpecGap::Sm);
        slots.option.text = Some(SpecText::Foreground);
        slots.option.type_role = Some(SpecTypeRole::Label);
        slots.option.weight = Some(SpecWeight::Regular);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.padding = Some(SpecPadding::None);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.border = Some(SpecBorder::None);
        match props.variant {
            Variant::Cards => {
                slots.option.align = Some(SpecAlign::Start);
                slots.option.padding = Some(SpecPadding::Md);
                slots.option.radius = Some(SpecRadius::Md);
                slots.option.border = Some(SpecBorder::ControlEdge);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.label.weight = Some(SpecWeight::Medium);
            }
            Variant::List => {
            }
        }
        slots
    }
}

pub mod select {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Emphasis {
        #[default]
        Default,
        Strong,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Series {
        #[default]
        None,
        Series1,
        Series2,
        Series3,
        Series4,
        Series5,
        Series6,
        SeriesHighlight,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXl,
        TwoXs,
        ThreeXs,
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub emphasis: Emphasis,
        pub series: Series,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.align = Some(SpecAlign::Center);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::ControlEdge);
        match props.emphasis {
            Emphasis::Default => {
                slots.root.weight = Some(SpecWeight::Medium);
            }
            Emphasis::Strong => {
                slots.root.weight = Some(SpecWeight::Bold);
            }
        }
        match props.series {
            Series::None => {
            }
            Series::Series1 => {
                slots.root.text = Some(SpecText::Series1Text);
            }
            Series::Series2 => {
                slots.root.text = Some(SpecText::Series2Text);
            }
            Series::Series3 => {
                slots.root.text = Some(SpecText::Series3Text);
            }
            Series::Series4 => {
                slots.root.text = Some(SpecText::Series4Text);
            }
            Series::Series5 => {
                slots.root.text = Some(SpecText::Series5Text);
            }
            Series::Series6 => {
                slots.root.text = Some(SpecText::Series6Text);
            }
            Series::SeriesHighlight => {
                slots.root.text = Some(SpecText::SeriesHighlightText);
            }
        }
        match props.size {
            Size::TwoXl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::TwoXs => {
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
            }
            Size::ThreeXs => {
                slots.root.padding_x = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control3xs);
            }
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod slider {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub fill: SpecSlot,
        pub output: SpecSlot,
        pub rail: SpecSlot,
        pub thumb: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.fill.height_full = Some(true);
        slots.fill.radius = Some(SpecRadius::Full);
        slots.fill.surface = Some(SpecSurface::Primary);
        slots.output.text = Some(SpecText::InkMuted);
        slots.output.type_role = Some(SpecTypeRole::Label);
        slots.output.weight = Some(SpecWeight::Regular);
        slots.output.numeric = Some(SpecNumeric::Tabular);
        slots.rail.width_full = Some(true);
        slots.rail.thickness = Some(SpecThickness::GapMd);
        slots.rail.radius = Some(SpecRadius::Full);
        slots.rail.surface = Some(SpecSurface::Muted);
        slots.thumb.square = Some(SpecBox::IconMd);
        slots.thumb.radius = Some(SpecRadius::Full);
        slots.thumb.surface = Some(SpecSurface::Primary);
        slots
    }
}

pub mod stack {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Align {
        Baseline,
        Center,
        End,
        Start,
        #[default]
        Stretch,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Direction {
        #[default]
        Column,
        Row,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Gap {
        LayoutLg,
        #[default]
        LayoutMd,
        LayoutSm,
        Lg,
        Md,
        None,
        Section,
        Sm,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Justify {
        Between,
        Center,
        End,
        #[default]
        Start,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Wrap {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub align: Align,
        pub direction: Direction,
        pub gap: Gap,
        pub justify: Justify,
        pub wrap: Wrap,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.align {
            Align::Baseline => {
                slots.root.align = Some(SpecAlign::Baseline);
            }
            Align::Center => {
                slots.root.align = Some(SpecAlign::Center);
            }
            Align::End => {
                slots.root.align = Some(SpecAlign::End);
            }
            Align::Start => {
                slots.root.align = Some(SpecAlign::Start);
            }
            Align::Stretch => {
            }
        }
        match props.direction {
            Direction::Column => {
                slots.root.direction = Some(SpecDirection::Column);
            }
            Direction::Row => {
                slots.root.direction = Some(SpecDirection::Row);
            }
        }
        match props.gap {
            Gap::LayoutLg => {
                slots.root.gap = Some(SpecGap::LayoutLg);
            }
            Gap::LayoutMd => {
                slots.root.gap = Some(SpecGap::LayoutMd);
            }
            Gap::LayoutSm => {
                slots.root.gap = Some(SpecGap::LayoutSm);
            }
            Gap::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
            }
            Gap::Md => {
                slots.root.gap = Some(SpecGap::Md);
            }
            Gap::None => {
                slots.root.gap = Some(SpecGap::None);
            }
            Gap::Section => {
                slots.root.gap = Some(SpecGap::Section);
            }
            Gap::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        match props.justify {
            Justify::Between => {
                slots.root.justify = Some(SpecJustify::Between);
            }
            Justify::Center => {
                slots.root.justify = Some(SpecJustify::Center);
            }
            Justify::End => {
                slots.root.justify = Some(SpecJustify::End);
            }
            Justify::Start => {
            }
        }
        match props.wrap {
            Wrap::False => {
                slots.root.wrap = Some(false);
            }
            Wrap::True => {
                slots.root.wrap = Some(true);
            }
        }
        slots
    }
}

pub mod switch {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.height = Some(SpecMinHeight::ControlSm);
        slots.root.shrink = Some(false);
        slots.root.radius = Some(SpecRadius::Full);
        slots
    }
}

pub mod tabs {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub group: SpecSlot,
        pub header: SpecSlot,
        pub inner: SpecSlot,
        pub list: SpecSlot,
        pub root: SpecSlot,
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Fill {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Orientation {
        #[default]
        Horizontal,
        Vertical,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXl,
        TwoXs,
        ThreeXs,
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Text,
        #[default]
        Underline,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub fill: Fill,
        pub orientation: Orientation,
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.padding_y = Some(SpecPadding::Md);
        slots.content.text = Some(SpecText::Foreground);
        slots.group.padding_y = Some(SpecPadding::GapSm);
        slots.group.text = Some(SpecText::InkSubtle);
        slots.group.type_role = Some(SpecTypeRole::Eyebrow);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.inner.direction = Some(SpecDirection::Column);
        slots.inner.min_width = Some(SpecMinWidth::Zero);
        slots.list.direction = Some(SpecDirection::Row);
        slots.list.wrap = Some(true);
        slots.list.gap = Some(SpecGap::Sm);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.trigger.justify = Some(SpecJustify::Center);
        match props.fill {
            Fill::False => {
            }
            Fill::True => {
                slots.root.min_height = Some(SpecMinHeight::Zero);
                slots.root.height_full = Some(true);
                slots.inner.min_height = Some(SpecMinHeight::Zero);
                slots.inner.grow = Some(true);
                slots.content.min_height = Some(SpecMinHeight::Zero);
                slots.content.grow = Some(true);
                slots.content.overflow = Some(SpecOverflow::Auto);
            }
        }
        match props.orientation {
            Orientation::Horizontal => {
            }
            Orientation::Vertical => {
                slots.inner.direction = Some(SpecDirection::Row);
                slots.inner.align = Some(SpecAlign::Stretch);
                slots.list.direction = Some(SpecDirection::Column);
                slots.list.wrap = Some(false);
                slots.list.align = Some(SpecAlign::Stretch);
                slots.list.gap = Some(SpecGap::None);
                slots.trigger.justify = Some(SpecJustify::Start);
                slots.content.padding_x = Some(SpecPadding::Md);
            }
        }
        match props.size {
            Size::TwoXl => {
                slots.list.min_height = Some(SpecMinHeight::Control2xl);
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.min_height = Some(SpecMinHeight::Control2xl);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.group.padding_x = Some(SpecPadding::Lg);
            }
            Size::TwoXs => {
                slots.list.min_height = Some(SpecMinHeight::Control2xs);
                slots.trigger.gap = Some(SpecGap::GlyphCaption);
                slots.trigger.padding_x = Some(SpecPadding::GapSm);
                slots.trigger.min_height = Some(SpecMinHeight::Control2xs);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.group.padding_x = Some(SpecPadding::GapSm);
            }
            Size::ThreeXs => {
                slots.list.min_height = Some(SpecMinHeight::Control3xs);
                slots.trigger.gap = Some(SpecGap::GlyphCaption);
                slots.trigger.padding_x = Some(SpecPadding::GapSm);
                slots.trigger.min_height = Some(SpecMinHeight::Control3xs);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.group.padding_x = Some(SpecPadding::GapSm);
            }
            Size::Lg => {
                slots.list.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.group.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
                slots.list.min_height = Some(SpecMinHeight::ControlMd);
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Md);
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.group.padding_x = Some(SpecPadding::Md);
            }
            Size::Sm => {
                slots.list.min_height = Some(SpecMinHeight::ControlSm);
                slots.trigger.gap = Some(SpecGap::GlyphCaption);
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.group.padding_x = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.list.min_height = Some(SpecMinHeight::ControlXl);
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXl);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.group.padding_x = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.list.min_height = Some(SpecMinHeight::ControlXs);
                slots.trigger.gap = Some(SpecGap::GlyphCaption);
                slots.trigger.padding_x = Some(SpecPadding::GapMd);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.group.padding_x = Some(SpecPadding::GapMd);
            }
        }
        match props.variant {
            Variant::Text => {
            }
            Variant::Underline => {
            }
        }
        if props.orientation == Orientation::Vertical && props.size == Size::ThreeXs {
            slots.trigger.padding_x = Some(SpecPadding::Md);
            slots.group.padding_x = Some(SpecPadding::Md);
        }
        if props.orientation == Orientation::Vertical && props.size == Size::TwoXs {
            slots.trigger.padding_x = Some(SpecPadding::Md);
            slots.trigger.min_height = Some(SpecMinHeight::Row2xs);
            slots.group.padding_x = Some(SpecPadding::Md);
        }
        if props.orientation == Orientation::Vertical && props.size == Size::Xs {
            slots.trigger.padding_x = Some(SpecPadding::Md);
            slots.trigger.min_height = Some(SpecMinHeight::RowXs);
            slots.group.padding_x = Some(SpecPadding::Md);
        }
        if props.orientation == Orientation::Vertical && props.size == Size::Sm {
            slots.trigger.padding_x = Some(SpecPadding::Md);
            slots.trigger.min_height = Some(SpecMinHeight::RowSm);
            slots.group.padding_x = Some(SpecPadding::Md);
        }
        if props.orientation == Orientation::Vertical && props.size == Size::Md {
            slots.trigger.min_height = Some(SpecMinHeight::RowMd);
        }
        slots
    }
}

pub mod text {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Ink {
        #[default]
        Default,
        Hint,
        Muted,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Role {
        #[default]
        Body,
        Caption,
        Code,
        Label,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub ink: Ink,
        pub role: Role,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        match props.ink {
            Ink::Default => {
                slots.root.text = Some(SpecText::Foreground);
            }
            Ink::Hint => {
                slots.root.text = Some(SpecText::InkHint);
            }
            Ink::Muted => {
                slots.root.text = Some(SpecText::InkMuted);
            }
        }
        match props.role {
            Role::Body => {
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Role::Caption => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
            Role::Code => {
                slots.root.type_role = Some(SpecTypeRole::Code);
            }
            Role::Label => {
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
        }
        slots
    }
}

pub mod textarea {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.padding_x = Some(SpecPadding::Md);
        slots.root.padding_y = Some(SpecPadding::Sm);
        slots.root.min_height = Some(SpecMinHeight::ControlLg);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::ControlEdge);
        slots.root.text = Some(SpecText::Foreground);
        slots
    }
}

pub mod toggle_group {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub list: SpecSlot,
        pub option: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXl,
        TwoXs,
        ThreeXs,
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Filled,
        #[default]
        Outline,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.list.direction = Some(SpecDirection::Row);
        slots.list.align = Some(SpecAlign::Stretch);
        slots.list.gap = Some(SpecGap::None);
        slots.list.radius = Some(SpecRadius::Md);
        slots.list.border = Some(SpecBorder::ControlEdge);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::TwoXl => {
                slots.list.min_height = Some(SpecMinHeight::Control2xl);
                slots.option.padding_x = Some(SpecPadding::Lg);
                slots.option.type_role = Some(SpecTypeRole::Label);
            }
            Size::TwoXs => {
                slots.list.min_height = Some(SpecMinHeight::Control2xs);
                slots.option.padding_x = Some(SpecPadding::GapSm);
                slots.option.type_role = Some(SpecTypeRole::Caption);
            }
            Size::ThreeXs => {
                slots.list.min_height = Some(SpecMinHeight::Control3xs);
                slots.option.padding_x = Some(SpecPadding::GapSm);
                slots.option.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Lg => {
                slots.list.min_height = Some(SpecMinHeight::ControlLg);
                slots.option.padding_x = Some(SpecPadding::Lg);
                slots.option.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
                slots.list.min_height = Some(SpecMinHeight::ControlMd);
                slots.option.padding_x = Some(SpecPadding::Md);
                slots.option.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
                slots.list.min_height = Some(SpecMinHeight::ControlSm);
                slots.option.padding_x = Some(SpecPadding::Sm);
                slots.option.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.list.min_height = Some(SpecMinHeight::ControlXl);
                slots.option.padding_x = Some(SpecPadding::Lg);
                slots.option.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.list.min_height = Some(SpecMinHeight::ControlXs);
                slots.option.padding_x = Some(SpecPadding::GapMd);
                slots.option.type_role = Some(SpecTypeRole::Caption);
            }
        }
        match props.variant {
            Variant::Filled => {
                slots.list.surface = Some(SpecSurface::Muted);
                slots.list.border = Some(SpecBorder::None);
            }
            Variant::Outline => {
            }
        }
        slots
    }
}

pub mod tooltip {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
    }

    pub fn resolve(_props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.align = Some(SpecAlign::Center);
        slots.root.padding_x = Some(SpecPadding::Sm);
        slots.root.min_height = Some(SpecMinHeight::ControlSm);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        slots
    }
}

pub mod breakdown_bar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub amount: SpecSlot,
        pub group: SpecSlot,
        pub legend: SpecSlot,
        pub root: SpecSlot,
        pub track: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.amount.text = Some(SpecText::InkMuted);
        slots.amount.numeric = Some(SpecNumeric::Tabular);
        slots.group.align = Some(SpecAlign::Center);
        slots.group.gap = Some(SpecGap::Sm);
        slots.group.min_height = Some(SpecMinHeight::ControlSm);
        slots.group.type_role = Some(SpecTypeRole::Caption);
        slots.legend.direction = Some(SpecDirection::Row);
        slots.legend.wrap = Some(true);
        slots.legend.gap = Some(SpecGap::Md);
        slots.legend.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.track.direction = Some(SpecDirection::Row);
        slots.track.min_height = Some(SpecMinHeight::ControlSm);
        slots.track.radius = Some(SpecRadius::Md);
        slots.track.surface = Some(SpecSurface::Muted);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.track.min_height = Some(SpecMinHeight::ControlLg);
                slots.group.min_height = Some(SpecMinHeight::ControlLg);
                slots.group.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.track.min_height = Some(SpecMinHeight::ControlMd);
                slots.group.min_height = Some(SpecMinHeight::ControlMd);
                slots.group.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
            }
            Size::Xs => {
                slots.track.min_height = Some(SpecMinHeight::ControlXs);
                slots.group.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod dashboard_grid {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutMd);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Lg);
            }
            Size::Sm => {
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod dashboard_toolbar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub actions: SpecSlot,
        pub facets: SpecSlot,
        pub group: SpecSlot,
        pub identity: SpecSlot,
        pub live: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.align = Some(SpecAlign::Center);
        slots.action.justify = Some(SpecJustify::Center);
        slots.action.padding_x = Some(SpecPadding::Sm);
        slots.action.min_height = Some(SpecMinHeight::ControlSm);
        slots.action.min_width = Some(SpecMinWidth::TargetMin);
        slots.action.radius = Some(SpecRadius::Sm);
        slots.action.family = Some(SpecFamily::Code);
        slots.action.numeric = Some(SpecNumeric::Tabular);
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.actions.min_width = Some(SpecMinWidth::Zero);
        slots.facets.direction = Some(SpecDirection::Row);
        slots.facets.wrap = Some(true);
        slots.facets.align = Some(SpecAlign::Center);
        slots.facets.gap = Some(SpecGap::Md);
        slots.facets.min_width = Some(SpecMinWidth::Zero);
        slots.group.wrap = Some(true);
        slots.group.align = Some(SpecAlign::Center);
        slots.group.padding = Some(SpecPadding::GapSm);
        slots.group.radius = Some(SpecRadius::Md);
        slots.group.surface = Some(SpecSurface::Sunken);
        slots.group.border = Some(SpecBorder::Muted);
        slots.group.family = Some(SpecFamily::Code);
        slots.identity.direction = Some(SpecDirection::Row);
        slots.identity.align = Some(SpecAlign::Center);
        slots.identity.gap = Some(SpecGap::Md);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.live.align = Some(SpecAlign::Center);
        slots.live.justify = Some(SpecJustify::Center);
        slots.live.gap = Some(SpecGap::Sm);
        slots.live.padding_x = Some(SpecPadding::Sm);
        slots.live.min_height = Some(SpecMinHeight::ControlSm);
        slots.live.min_width = Some(SpecMinWidth::TargetMin);
        slots.live.shrink = Some(false);
        slots.live.radius = Some(SpecRadius::Full);
        slots.live.weight = Some(SpecWeight::Medium);
        slots.live.family = Some(SpecFamily::Code);
        slots.live.numeric = Some(SpecNumeric::Tabular);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.wrap = Some(true);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Between);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.padding_x = Some(SpecPadding::Sm);
        slots.root.padding_y = Some(SpecPadding::GapSm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.live.min_height = Some(SpecMinHeight::ControlLg);
                slots.action.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.live.min_height = Some(SpecMinHeight::ControlMd);
                slots.action.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
            }
            Size::Xs => {
                slots.root.padding_y = Some(SpecPadding::None);
                slots.group.padding = Some(SpecPadding::None);
                slots.live.min_height = Some(SpecMinHeight::ControlXs);
                slots.action.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod data_table {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub caption: SpecSlot,
        pub cell: SpecSlot,
        pub frame: SpecSlot,
        pub head: SpecSlot,
        pub header: SpecSlot,
        pub row: SpecSlot,
        pub text: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Summary {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub summary: Summary,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.caption.padding_x = Some(SpecPadding::Md);
        slots.caption.padding_bottom = Some(SpecPadding::Sm);
        slots.caption.text = Some(SpecText::Foreground);
        slots.caption.type_role = Some(SpecTypeRole::Body);
        slots.caption.weight = Some(SpecWeight::Medium);
        slots.cell.padding_x = Some(SpecPadding::Md);
        slots.cell.padding_y = Some(SpecPadding::TableInset);
        slots.cell.height = Some(SpecMinHeight::TableRow);
        slots.cell.type_role = Some(SpecTypeRole::Body);
        slots.frame.min_width = Some(SpecMinWidth::Zero);
        slots.frame.radius = Some(SpecRadius::Lg);
        slots.frame.border = Some(SpecBorder::Edge);
        slots.frame.overflow = Some(SpecOverflow::Auto);
        slots.head.padding_x = Some(SpecPadding::Md);
        slots.head.padding_y = Some(SpecPadding::TableInset);
        slots.head.height = Some(SpecMinHeight::TableRow);
        slots.head.border = Some(SpecBorder::EdgeDivider);
        slots.head.text = Some(SpecText::InkMuted);
        slots.head.type_role = Some(SpecTypeRole::Caption);
        slots.head.weight = Some(SpecWeight::Medium);
        slots.head.tracking = Some(SpecTracking::Wide);
        slots.header.surface = Some(SpecSurface::Sunken);
        slots.header.text = Some(SpecText::InkMuted);
        slots.row.border = Some(SpecBorder::Divider);
        slots.text.truncate = Some(true);
        match props.size {
            Size::Lg => {
                slots.head.padding_x = Some(SpecPadding::Lg);
                slots.head.height = Some(SpecMinHeight::Control2xl);
                slots.cell.padding_x = Some(SpecPadding::Lg);
                slots.cell.height = Some(SpecMinHeight::Control2xl);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.head.padding_y = Some(SpecPadding::None);
                slots.head.height = Some(SpecMinHeight::RowSm);
                slots.cell.padding_y = Some(SpecPadding::None);
                slots.cell.height = Some(SpecMinHeight::RowSm);
            }
            Size::Xs => {
                slots.head.padding_x = Some(SpecPadding::Sm);
                slots.head.padding_y = Some(SpecPadding::None);
                slots.head.height = Some(SpecMinHeight::RowXs);
                slots.cell.padding_x = Some(SpecPadding::Sm);
                slots.cell.padding_y = Some(SpecPadding::None);
                slots.cell.height = Some(SpecMinHeight::RowXs);
            }
        }
        match props.summary {
            Summary::False => {
            }
            Summary::True => {
                slots.frame.radius = Some(SpecRadius::None);
                slots.frame.border = Some(SpecBorder::EdgeDivider);
                slots.header.surface = Some(SpecSurface::Transparent);
                slots.head.tracking = Some(SpecTracking::Normal);
            }
        }
        slots
    }
}

pub mod event_log {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub figure: SpecSlot,
        pub header: SpecSlot,
        pub line: SpecSlot,
        pub message: SpecSlot,
        pub meta: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub scroll: SpecSlot,
        pub summary: SpecSlot,
        pub tag: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Dividers {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Fill {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Framed {
        False,
        #[default]
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Last {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum TimePosition {
        Leading,
        #[default]
        Trailing,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub dividers: Dividers,
        pub fill: Fill,
        pub framed: Framed,
        pub last: Last,
        pub size: Size,
        pub time_position: TimePosition,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.figure.shrink = Some(false);
        slots.figure.text = Some(SpecText::InkMuted);
        slots.figure.family = Some(SpecFamily::Code);
        slots.figure.numeric = Some(SpecNumeric::Tabular);
        slots.figure.text_align = Some(SpecTextAlign::End);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Baseline);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Md);
        slots.line.direction = Some(SpecDirection::Row);
        slots.line.align = Some(SpecAlign::Center);
        slots.line.gap = Some(SpecGap::Md);
        slots.line.padding_x = Some(SpecPadding::GapMd);
        slots.line.min_height = Some(SpecMinHeight::ControlMd);
        slots.line.min_width = Some(SpecMinWidth::Zero);
        slots.line.width_full = Some(true);
        slots.line.type_role = Some(SpecTypeRole::Caption);
        slots.message.min_width = Some(SpecMinWidth::Zero);
        slots.message.text = Some(SpecText::Foreground);
        slots.message.truncate = Some(true);
        slots.meta.direction = Some(SpecDirection::Row);
        slots.meta.gap = Some(SpecGap::Md);
        slots.meta.min_width = Some(SpecMinWidth::Zero);
        slots.meta.text = Some(SpecText::InkMuted);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.row.direction = Some(SpecDirection::Column);
        slots.row.gap = Some(SpecGap::Sm);
        slots.row.min_height = Some(SpecMinHeight::ControlMd);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.row.width_full = Some(true);
        slots.row.type_role = Some(SpecTypeRole::Caption);
        slots.scroll.min_width = Some(SpecMinWidth::Zero);
        slots.scroll.width_full = Some(true);
        slots.scroll.radius = Some(SpecRadius::Md);
        slots.scroll.surface = Some(SpecSurface::Base);
        slots.scroll.border = Some(SpecBorder::Muted);
        slots.summary.min_width = Some(SpecMinWidth::Zero);
        slots.summary.grow = Some(true);
        slots.summary.text = Some(SpecText::Foreground);
        slots.summary.truncate = Some(true);
        slots.tag.shrink = Some(false);
        slots.tag.text = Some(SpecText::InkMuted);
        slots.tag.weight = Some(SpecWeight::Medium);
        slots.tag.truncate = Some(true);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.dividers {
            Dividers::False => {
            }
            Dividers::True => {
                slots.row.border = Some(SpecBorder::Divider);
                slots.line.border = Some(SpecBorder::Divider);
            }
        }
        match props.fill {
            Fill::False => {
            }
            Fill::True => {
                slots.root.min_height = Some(SpecMinHeight::Zero);
                slots.root.height_full = Some(true);
                slots.scroll.min_height = Some(SpecMinHeight::Zero);
                slots.scroll.grow = Some(true);
            }
        }
        match props.framed {
            Framed::False => {
                slots.scroll.radius = Some(SpecRadius::None);
                slots.scroll.surface = Some(SpecSurface::Transparent);
                slots.scroll.border = Some(SpecBorder::None);
            }
            Framed::True => {
            }
        }
        match props.last {
            Last::False => {
            }
            Last::True => {
            }
        }
        match props.size {
            Size::Lg => {
                slots.row.min_height = Some(SpecMinHeight::ControlLg);
                slots.line.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.row.min_height = Some(SpecMinHeight::ControlMd);
                slots.line.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.row.gap = Some(SpecGap::None);
                slots.row.min_height = Some(SpecMinHeight::RowXs);
                slots.line.min_height = Some(SpecMinHeight::RowXs);
            }
            Size::Xs => {
                slots.row.gap = Some(SpecGap::None);
                slots.row.min_height = Some(SpecMinHeight::Row2xs);
                slots.line.min_height = Some(SpecMinHeight::Row2xs);
            }
        }
        match props.time_position {
            TimePosition::Leading => {
            }
            TimePosition::Trailing => {
            }
        }
        if props.dividers == Dividers::True && props.last == Last::True {
            slots.row.border = Some(SpecBorder::None);
            slots.line.border = Some(SpecBorder::None);
        }
        slots
    }
}

pub mod gauge_chart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub header: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub subtitle: SpecSlot,
        pub tag: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.header.align = Some(SpecAlign::Center);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.header.width_full = Some(true);
        slots.label.min_width = Some(SpecMinWidth::Zero);
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.label.tracking = Some(SpecTracking::Wide);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.justify = Some(SpecJustify::Between);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.subtitle.text = Some(SpecText::InkMuted);
        slots.subtitle.type_role = Some(SpecTypeRole::Caption);
        slots.subtitle.text_align = Some(SpecTextAlign::Center);
        slots.tag.text = Some(SpecText::Foreground);
        slots.tag.type_role = Some(SpecTypeRole::Caption);
        slots.tag.weight = Some(SpecWeight::Medium);
        slots.tag.family = Some(SpecFamily::Code);
        slots.tag.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod key_value_table {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub field: SpecSlot,
        pub header: SpecSlot,
        pub name: SpecSlot,
        pub name_text: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Mono {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum MonoKeys {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum MutedKeys {
        False,
        #[default]
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub mono: Mono,
        pub mono_keys: MonoKeys,
        pub muted_keys: MutedKeys,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.field.surface = Some(SpecSurface::Raised);
        slots.field.border = Some(SpecBorder::Muted);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.gap = Some(SpecGap::Md);
        slots.header.padding_x = Some(SpecPadding::Sm);
        slots.header.min_height = Some(SpecMinHeight::TableRow);
        slots.header.surface = Some(SpecSurface::Sunken);
        slots.header.type_role = Some(SpecTypeRole::Caption);
        slots.header.weight = Some(SpecWeight::Medium);
        slots.name.min_width = Some(SpecMinWidth::Zero);
        slots.name_text.min_width = Some(SpecMinWidth::Zero);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.surface = Some(SpecSurface::Base);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.row.direction = Some(SpecDirection::Row);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Md);
        slots.row.padding_x = Some(SpecPadding::Sm);
        slots.row.min_height = Some(SpecMinHeight::TableRow);
        slots.row.type_role = Some(SpecTypeRole::Label);
        slots.value.min_width = Some(SpecMinWidth::Zero);
        slots.value.grow = Some(true);
        match props.mono {
            Mono::False => {
            }
            Mono::True => {
                slots.value.type_role = Some(SpecTypeRole::Code);
            }
        }
        match props.mono_keys {
            MonoKeys::False => {
            }
            MonoKeys::True => {
                slots.name.type_role = Some(SpecTypeRole::Code);
            }
        }
        match props.muted_keys {
            MutedKeys::False => {
            }
            MutedKeys::True => {
                slots.name_text.text = Some(SpecText::InkMuted);
            }
        }
        match props.size {
            Size::Lg => {
                slots.header.gap = Some(SpecGap::Lg);
                slots.header.padding_x = Some(SpecPadding::Md);
                slots.header.min_height = Some(SpecMinHeight::Control2xl);
                slots.row.gap = Some(SpecGap::Lg);
                slots.row.padding_x = Some(SpecPadding::Md);
                slots.row.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::Md => {
                slots.header.min_height = Some(SpecMinHeight::ControlXl);
                slots.row.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Sm => {
                slots.header.min_height = Some(SpecMinHeight::TableRow);
                slots.row.min_height = Some(SpecMinHeight::TableRow);
            }
            Size::Xs => {
                slots.header.min_height = Some(SpecMinHeight::RowXs);
                slots.row.min_height = Some(SpecMinHeight::RowXs);
            }
        }
        slots
    }
}

pub mod kpi_card {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub sparkline: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.motion = Some(SpecMotion::HoverLift);
        slots.sparkline.min_width = Some(SpecMinWidth::Zero);
        slots.value.type_role = Some(SpecTypeRole::Title);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
                slots.value.type_role = Some(SpecTypeRole::Heading);
            }
        }
        slots
    }
}

pub mod metric_chart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub description: SpecSlot,
        pub header: SpecSlot,
        pub identity: SpecSlot,
        pub label: SpecSlot,
        pub legend: SpecSlot,
        pub legend_item: SpecSlot,
        pub legend_value: SpecSlot,
        pub root: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.actions.shrink = Some(false);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.align = Some(SpecAlign::Start);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Md);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.identity.direction = Some(SpecDirection::Column);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.legend.gap = Some(SpecGap::Sm);
        slots.legend_item.direction = Some(SpecDirection::Row);
        slots.legend_item.align = Some(SpecAlign::Center);
        slots.legend_item.gap = Some(SpecGap::Md);
        slots.legend_item.min_height = Some(SpecMinHeight::ControlSm);
        slots.legend_item.min_width = Some(SpecMinWidth::Zero);
        slots.legend_item.radius = Some(SpecRadius::Md);
        slots.legend_item.type_role = Some(SpecTypeRole::Caption);
        slots.legend_value.shrink = Some(false);
        slots.legend_value.text = Some(SpecText::InkMuted);
        slots.legend_value.numeric = Some(SpecNumeric::Tabular);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.value.type_role = Some(SpecTypeRole::Title);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
                slots.value.type_role = Some(SpecTypeRole::Heading);
            }
        }
        slots
    }
}

pub mod metric_strip {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.gap = Some(SpecGap::LayoutMd);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
            }
        }
        slots
    }
}

pub mod status_breakdown {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub count: SpecSlot,
        pub empty: SpecSlot,
        pub heading: SpecSlot,
        pub item: SpecSlot,
        pub list: SpecSlot,
        pub root: SpecSlot,
        pub total: SpecSlot,
        pub track: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.count.shrink = Some(false);
        slots.count.family = Some(SpecFamily::Code);
        slots.count.numeric = Some(SpecNumeric::Tabular);
        slots.empty.text = Some(SpecText::InkMuted);
        slots.empty.type_role = Some(SpecTypeRole::Caption);
        slots.heading.direction = Some(SpecDirection::Row);
        slots.heading.wrap = Some(true);
        slots.heading.align = Some(SpecAlign::Baseline);
        slots.heading.justify = Some(SpecJustify::Between);
        slots.heading.gap = Some(SpecGap::Md);
        slots.heading.type_role = Some(SpecTypeRole::Body);
        slots.heading.weight = Some(SpecWeight::Medium);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.min_height = Some(SpecMinHeight::ControlSm);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.item.radius = Some(SpecRadius::Sm);
        slots.item.type_role = Some(SpecTypeRole::Caption);
        slots.list.direction = Some(SpecDirection::Row);
        slots.list.wrap = Some(true);
        slots.list.gap = Some(SpecGap::Md);
        slots.list.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.total.text = Some(SpecText::InkMuted);
        slots.total.type_role = Some(SpecTypeRole::Caption);
        slots.total.weight = Some(SpecWeight::Regular);
        slots.total.numeric = Some(SpecNumeric::Tabular);
        slots.track.direction = Some(SpecDirection::Row);
        slots.track.radius = Some(SpecRadius::Sm);
        slots.track.surface = Some(SpecSurface::Muted);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
                slots.item.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
                slots.item.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
            }
            Size::Xs => {
                slots.heading.type_role = Some(SpecTypeRole::Label);
                slots.item.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod summary_table {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod time_series {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub legend: SpecSlot,
        pub legend_item: SpecSlot,
        pub legend_label: SpecSlot,
        pub reading_value: SpecSlot,
        pub readout: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.legend.wrap = Some(true);
        slots.legend.gap = Some(SpecGap::Sm);
        slots.legend_item.align = Some(SpecAlign::Center);
        slots.legend_item.justify = Some(SpecJustify::Center);
        slots.legend_item.gap = Some(SpecGap::Sm);
        slots.legend_item.padding_x = Some(SpecPadding::GapSm);
        slots.legend_item.min_height = Some(SpecMinHeight::ControlSm);
        slots.legend_item.min_width = Some(SpecMinWidth::TargetMin);
        slots.legend_item.radius = Some(SpecRadius::Md);
        slots.legend_label.type_role = Some(SpecTypeRole::Caption);
        slots.reading_value.text = Some(SpecText::Foreground);
        slots.reading_value.weight = Some(SpecWeight::Medium);
        slots.readout.wrap = Some(true);
        slots.readout.align = Some(SpecAlign::Center);
        slots.readout.gap = Some(SpecGap::LayoutSm);
        slots.readout.min_height = Some(SpecMinHeight::ControlMd);
        slots.readout.shrink = Some(false);
        slots.readout.text = Some(SpecText::InkMuted);
        slots.readout.type_role = Some(SpecTypeRole::Caption);
        slots.readout.numeric = Some(SpecNumeric::Tabular);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xs => {
                slots.readout.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod tree_view {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
        pub row: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        TwoXs,
        #[default]
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Sm);
        slots.row.padding_x = Some(SpecPadding::Sm);
        slots.row.radius = Some(SpecRadius::Sm);
        slots.row.text = Some(SpecText::Foreground);
        slots.row.type_role = Some(SpecTypeRole::Body);
        match props.size {
            Size::TwoXs => {
                slots.row.min_height = Some(SpecMinHeight::Row2xs);
            }
            Size::Sm => {
                slots.row.min_height = Some(SpecMinHeight::RowSm);
            }
            Size::Xs => {
                slots.row.min_height = Some(SpecMinHeight::RowXs);
            }
        }
        slots
    }
}

pub mod viz_frame {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub footer: SpecSlot,
        pub header: SpecSlot,
        pub heading: SpecSlot,
        pub legend: SpecSlot,
        pub root: SpecSlot,
        pub stage: SpecSlot,
        pub state: SpecSlot,
        pub subtitle: SpecSlot,
        pub title: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Surface {
        Bare,
        #[default]
        Card,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub surface: Surface,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.footer.direction = Some(SpecDirection::Row);
        slots.footer.wrap = Some(true);
        slots.footer.align = Some(SpecAlign::Center);
        slots.footer.justify = Some(SpecJustify::Between);
        slots.footer.gap = Some(SpecGap::Sm);
        slots.footer.text = Some(SpecText::InkMuted);
        slots.footer.type_role = Some(SpecTypeRole::Caption);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Start);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Md);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.heading.direction = Some(SpecDirection::Column);
        slots.heading.gap = Some(SpecGap::Sm);
        slots.heading.min_width = Some(SpecMinWidth::Zero);
        slots.legend.direction = Some(SpecDirection::Row);
        slots.legend.wrap = Some(true);
        slots.legend.align = Some(SpecAlign::Center);
        slots.legend.gap = Some(SpecGap::Md);
        slots.legend.text = Some(SpecText::InkMuted);
        slots.legend.type_role = Some(SpecTypeRole::Caption);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.stage.direction = Some(SpecDirection::Column);
        slots.stage.min_width = Some(SpecMinWidth::Zero);
        slots.stage.width_full = Some(true);
        slots.stage.overflow = Some(SpecOverflow::Hidden);
        slots.state.direction = Some(SpecDirection::Column);
        slots.state.align = Some(SpecAlign::Center);
        slots.state.justify = Some(SpecJustify::Center);
        slots.state.gap = Some(SpecGap::Sm);
        slots.state.padding = Some(SpecPadding::Lg);
        slots.state.min_height = Some(SpecMinHeight::ControlLg);
        slots.state.radius = Some(SpecRadius::Md);
        slots.state.surface = Some(SpecSurface::Sunken);
        slots.state.text = Some(SpecText::InkMuted);
        slots.state.type_role = Some(SpecTypeRole::Body);
        slots.state.motion = Some(SpecMotion::SlideReveal);
        slots.subtitle.text = Some(SpecText::InkMuted);
        slots.subtitle.type_role = Some(SpecTypeRole::Caption);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots.title.weight = Some(SpecWeight::Medium);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.gap = Some(SpecGap::Sm);
        match props.surface {
            Surface::Bare => {
                slots.root.padding = Some(SpecPadding::None);
                slots.root.radius = Some(SpecRadius::None);
                slots.root.surface = Some(SpecSurface::Transparent);
                slots.root.border = Some(SpecBorder::None);
            }
            Surface::Card => {
                slots.root.padding = Some(SpecPadding::Md);
                slots.root.surface = Some(SpecSurface::Raised);
                slots.root.border = Some(SpecBorder::Muted);
                slots.root.motion = Some(SpecMotion::HoverLift);
            }
        }
        slots
    }
}

pub mod banner {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub content: SpecSlot,
        pub layout: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.body.direction = Some(SpecDirection::Column);
        slots.body.gap = Some(SpecGap::Sm);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.body.grow = Some(true);
        slots.content.text = Some(SpecText::InkMuted);
        slots.content.type_role = Some(SpecTypeRole::Caption);
        slots.layout.direction = Some(SpecDirection::Row);
        slots.layout.align = Some(SpecAlign::Start);
        slots.layout.gap = Some(SpecGap::Md);
        slots.layout.padding = Some(SpecPadding::Sm);
        slots.root.width_full = Some(true);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        match props.size {
            Size::Lg => {
                slots.layout.gap = Some(SpecGap::Lg);
                slots.layout.padding = Some(SpecPadding::Md);
                slots.body.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.content.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.layout.padding = Some(SpecPadding::GapMd);
            }
            Size::Xs => {
                slots.layout.gap = Some(SpecGap::Sm);
                slots.layout.padding = Some(SpecPadding::GapMd);
                slots.body.gap = Some(SpecGap::None);
                slots.title.type_role = Some(SpecTypeRole::Label);
            }
        }
        slots
    }
}

pub mod bento_grid {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub card: SpecSlot,
        pub content: SpecSlot,
        pub frame: SpecSlot,
        pub item: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.card.height_full = Some(true);
        slots.card.overflow = Some(SpecOverflow::Hidden);
        slots.content.padding = Some(SpecPadding::Md);
        slots.frame.min_width = Some(SpecMinWidth::Zero);
        slots.frame.width_full = Some(true);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Lg);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.content.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod content_section {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub container: SpecSlot,
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub heading: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.body.text = Some(SpecText::Foreground);
        slots.container.padding_y = Some(SpecPadding::Section);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.gap = Some(SpecGap::LayoutLg);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.heading.direction = Some(SpecDirection::Column);
        slots.heading.align = Some(SpecAlign::Start);
        slots.heading.gap = Some(SpecGap::LayoutSm);
        slots.heading.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Title);
        match props.size {
            Size::Lg => {
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::Section);
                slots.heading.gap = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Display);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.container.padding_y = Some(SpecPadding::Lg);
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.heading.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.container.padding_y = Some(SpecPadding::Md);
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.heading.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
            }
        }
        slots
    }
}

pub mod feature_grid {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub body: SpecSlot,
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub item: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        #[default]
        Cards,
        Compact,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.body.direction = Some(SpecDirection::Column);
        slots.body.gap = Some(SpecGap::Md);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.padding = Some(SpecPadding::Md);
        slots.content.height_full = Some(true);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Lg);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.content.padding = Some(SpecPadding::Lg);
                slots.body.gap = Some(SpecGap::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.body.gap = Some(SpecGap::Sm);
            }
        }
        match props.variant {
            Variant::Cards => {
            }
            Variant::Compact => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.content.direction = Some(SpecDirection::Row);
                slots.content.align = Some(SpecAlign::Center);
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.body.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Eyebrow);
            }
        }
        if props.size == Size::Xs && props.variant == Variant::Compact {
            slots.content.gap = Some(SpecGap::Sm);
            slots.content.padding = Some(SpecPadding::GapMd);
        }
        if props.size == Size::Sm && props.variant == Variant::Compact {
            slots.content.padding = Some(SpecPadding::GapMd);
        }
        if props.size == Size::Lg && props.variant == Variant::Compact {
            slots.content.gap = Some(SpecGap::Lg);
            slots.content.padding = Some(SpecPadding::Md);
            slots.body.gap = Some(SpecGap::Md);
            slots.title.type_role = Some(SpecTypeRole::Heading);
            slots.title.weight = Some(SpecWeight::Medium);
        }
        slots
    }
}

pub mod feature_section {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub content: SpecSlot,
        pub layout: SpecSlot,
        pub media: SpecSlot,
        pub root: SpecSlot,
        pub story: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum MediaSide {
        End,
        #[default]
        Start,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub media_side: MediaSide,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.body.text = Some(SpecText::Foreground);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.content.grow = Some(true);
        slots.layout.direction = Some(SpecDirection::Column);
        slots.layout.align = Some(SpecAlign::Center);
        slots.layout.gap = Some(SpecGap::LayoutLg);
        slots.layout.width_full = Some(true);
        slots.media.min_width = Some(SpecMinWidth::Zero);
        slots.media.grow = Some(true);
        slots.media.radius = Some(SpecRadius::Lg);
        slots.media.surface = Some(SpecSurface::Muted);
        slots.media.overflow = Some(SpecOverflow::Hidden);
        slots.root.width_full = Some(true);
        slots.story.direction = Some(SpecDirection::Column);
        slots.story.gap = Some(SpecGap::LayoutMd);
        match props.media_side {
            MediaSide::End => {
            }
            MediaSide::Start => {
            }
        }
        match props.size {
            Size::Lg => {
                slots.layout.gap = Some(SpecGap::Section);
                slots.story.gap = Some(SpecGap::LayoutLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.layout.gap = Some(SpecGap::LayoutMd);
                slots.story.gap = Some(SpecGap::LayoutSm);
            }
            Size::Xs => {
                slots.layout.gap = Some(SpecGap::LayoutSm);
                slots.story.gap = Some(SpecGap::Lg);
            }
        }
        slots
    }
}

pub mod hero {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub container: SpecSlot,
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub layout: SpecSlot,
        pub media: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum MediaFrame {
        Flush,
        #[default]
        Rounded,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Scale {
        Display,
        Headline,
        #[default]
        Standard,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub media_frame: MediaFrame,
        pub scale: Scale,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.container.padding_y = Some(SpecPadding::Section);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.gap = Some(SpecGap::LayoutSm);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.layout.align = Some(SpecAlign::Center);
        slots.layout.gap = Some(SpecGap::LayoutLg);
        slots.layout.width_full = Some(true);
        slots.media.min_width = Some(SpecMinWidth::Zero);
        slots.media.overflow = Some(SpecOverflow::Hidden);
        slots.root.width_full = Some(true);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Title);
        match props.media_frame {
            MediaFrame::Flush => {
                slots.media.radius = Some(SpecRadius::None);
            }
            MediaFrame::Rounded => {
                slots.media.radius = Some(SpecRadius::Lg);
            }
        }
        match props.scale {
            Scale::Display => {
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Display);
            }
            Scale::Headline => {
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Display);
            }
            Scale::Standard => {
            }
        }
        match props.size {
            Size::Lg => {
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.layout.gap = Some(SpecGap::Section);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.container.padding_y = Some(SpecPadding::Lg);
                slots.layout.gap = Some(SpecGap::LayoutMd);
            }
            Size::Xs => {
                slots.container.padding_y = Some(SpecPadding::Md);
                slots.layout.gap = Some(SpecGap::LayoutSm);
            }
        }
        slots
    }
}

pub mod hero_cta {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.min_height = Some(SpecMinHeight::ControlLg);
        match props.size {
            Size::Lg => {
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Xs => {
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
        }
        slots
    }
}

pub mod hero_section {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub content: SpecSlot,
        pub headline: SpecSlot,
        pub lede: SpecSlot,
        pub root: SpecSlot,
        pub trust: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.direction = Some(SpecDirection::Row);
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.justify = Some(SpecJustify::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.gap = Some(SpecGap::LayoutMd);
        slots.content.text_align = Some(SpecTextAlign::Center);
        slots.headline.text = Some(SpecText::Foreground);
        slots.headline.type_role = Some(SpecTypeRole::Display);
        slots.lede.text = Some(SpecText::InkMuted);
        slots.lede.type_role = Some(SpecTypeRole::Body);
        slots.root.padding_y = Some(SpecPadding::Section);
        slots.root.width_full = Some(true);
        slots.trust.type_role = Some(SpecTypeRole::Caption);
        match props.size {
            Size::Lg => {
                slots.root.padding_y = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::LayoutLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.content.gap = Some(SpecGap::LayoutSm);
            }
            Size::Xs => {
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.content.gap = Some(SpecGap::Lg);
                slots.headline.type_role = Some(SpecTypeRole::Title);
            }
        }
        slots
    }
}

pub mod logo_cloud {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub item: SpecSlot,
        pub mark: SpecSlot,
        pub root: SpecSlot,
        pub target: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.mark.align = Some(SpecAlign::Center);
        slots.mark.justify = Some(SpecJustify::Center);
        slots.root.gap = Some(SpecGap::Lg);
        slots.target.align = Some(SpecAlign::Center);
        slots.target.justify = Some(SpecJustify::Center);
        slots.target.padding_y = Some(SpecPadding::Md);
        slots.target.width_full = Some(true);
        slots.target.height_full = Some(true);
        slots.target.radius = Some(SpecRadius::Md);
        slots.target.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.target.padding_y = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.target.padding_y = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.target.padding_y = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod promotion {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub copy: SpecSlot,
        pub description: SpecSlot,
        pub heading: SpecSlot,
        pub layout: SpecSlot,
        pub media: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.copy.direction = Some(SpecDirection::Column);
        slots.copy.align = Some(SpecAlign::Start);
        slots.copy.gap = Some(SpecGap::LayoutMd);
        slots.copy.padding = Some(SpecPadding::Lg);
        slots.copy.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.heading.direction = Some(SpecDirection::Column);
        slots.heading.gap = Some(SpecGap::LayoutSm);
        slots.heading.min_width = Some(SpecMinWidth::Zero);
        slots.layout.align = Some(SpecAlign::Center);
        slots.layout.gap = Some(SpecGap::LayoutLg);
        slots.media.min_width = Some(SpecMinWidth::Zero);
        slots.media.radius = Some(SpecRadius::Lg);
        slots.media.overflow = Some(SpecOverflow::Hidden);
        slots.root.width_full = Some(true);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Title);
        match props.size {
            Size::Lg => {
                slots.copy.gap = Some(SpecGap::LayoutLg);
                slots.copy.padding = Some(SpecPadding::Section);
                slots.heading.gap = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Display);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.copy.padding = Some(SpecPadding::Md);
                slots.heading.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.copy.gap = Some(SpecGap::LayoutSm);
                slots.copy.padding = Some(SpecPadding::Md);
                slots.heading.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
            }
        }
        slots
    }
}

pub mod stat_band {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub claim: SpecSlot,
        pub item: SpecSlot,
        pub list: SpecSlot,
        pub metric: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Layout {
        #[default]
        Band,
        Grid,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub layout: Layout,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.claim.text = Some(SpecText::InkMuted);
        slots.claim.type_role = Some(SpecTypeRole::Caption);
        slots.item.direction = Some(SpecDirection::Column);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.metric.text = Some(SpecText::Foreground);
        slots.metric.type_role = Some(SpecTypeRole::Title);
        slots.metric.numeric = Some(SpecNumeric::Tabular);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        match props.layout {
            Layout::Band => {
                slots.root.padding_y = Some(SpecPadding::Section);
                slots.list.gap = Some(SpecGap::LayoutMd);
            }
            Layout::Grid => {
                slots.item.padding = Some(SpecPadding::Md);
                slots.metric.type_role = Some(SpecTypeRole::Heading);
            }
        }
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xs => {
            }
        }
        if props.layout == Layout::Band && props.size == Size::Xs {
            slots.root.padding_y = Some(SpecPadding::Md);
            slots.list.gap = Some(SpecGap::Lg);
            slots.metric.type_role = Some(SpecTypeRole::Heading);
        }
        if props.layout == Layout::Band && props.size == Size::Sm {
            slots.root.padding_y = Some(SpecPadding::Lg);
            slots.list.gap = Some(SpecGap::LayoutSm);
        }
        if props.layout == Layout::Band && props.size == Size::Lg {
            slots.root.padding_y = Some(SpecPadding::SectionGap);
            slots.list.gap = Some(SpecGap::LayoutLg);
            slots.metric.type_role = Some(SpecTypeRole::Display);
        }
        if props.layout == Layout::Grid && props.size == Size::Xs {
            slots.item.padding = Some(SpecPadding::Sm);
            slots.metric.type_role = Some(SpecTypeRole::Body);
        }
        if props.layout == Layout::Grid && props.size == Size::Sm {
            slots.item.padding = Some(SpecPadding::Sm);
        }
        if props.layout == Layout::Grid && props.size == Size::Lg {
            slots.item.padding = Some(SpecPadding::Lg);
            slots.metric.type_role = Some(SpecTypeRole::Title);
        }
        slots
    }
}

pub mod tier {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub eyebrow: SpecSlot,
        pub features: SpecSlot,
        pub footnote: SpecSlot,
        pub heading: SpecSlot,
        pub name: SpecSlot,
        pub price: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Featured {
        #[default]
        False,
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub featured: Featured,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.direction = Some(SpecDirection::Column);
        slots.eyebrow.type_role = Some(SpecTypeRole::Eyebrow);
        slots.features.direction = Some(SpecDirection::Column);
        slots.features.gap = Some(SpecGap::Sm);
        slots.features.grow = Some(true);
        slots.features.text = Some(SpecText::Foreground);
        slots.features.type_role = Some(SpecTypeRole::Body);
        slots.footnote.text = Some(SpecText::InkMuted);
        slots.footnote.type_role = Some(SpecTypeRole::Caption);
        slots.heading.direction = Some(SpecDirection::Column);
        slots.heading.gap = Some(SpecGap::Sm);
        slots.name.type_role = Some(SpecTypeRole::Heading);
        slots.price.text = Some(SpecText::Foreground);
        slots.price.type_role = Some(SpecTypeRole::Title);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.padding = Some(SpecPadding::Lg);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.height_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        match props.featured {
            Featured::False => {
            }
            Featured::True => {
                slots.root.border = Some(SpecBorder::Primary);
            }
        }
        slots
    }
}
