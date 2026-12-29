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
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecPadding { None, GapSm, GapMd, TableInset, Sm, Md, Lg, LayoutLg, Section, SectionGap, Region }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecMinHeight { Zero, Control3xs, Control2xs, ControlXs, ControlSm, ControlMd, ControlLg, ControlXl, Control2xl, TableRow, RowCode, Row2xs, RowXs, RowSm, RowMd, RowLg, TargetMin }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecMinWidth { Zero, TargetMin }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecThickness { Hairline, GapSm, GapMd, GapLg, BarXs, BarSm, BarLg, BarXl }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecBox { IconSm, IconMd, IconLg, IconXl, Glyph, GlyphCaption, Control2xs, ControlXs, ControlSm, ControlMd, ControlLg, ControlXl, Control2xl, RailTileXs, RailTileSm, RailTileMd, RailTileLg, RailTileXl, DotXs, DotSm, DotMd, DotLg, DotXl }
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecRailWidth { Xs, Sm, Md, Lg, Xl }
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)] pub enum SpecLeading { Snug, Tight, Normal }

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
    /// The inline start edge's padding. `apply` leaves it to the component, which knows the
    /// text's direction: see `resolve_padding_start`.
    pub padding_start: Option<SpecPadding>,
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
            SpecMinHeight::RowLg => s.row_lg(),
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
            Some(SpecLeading::Normal) => Appearance::whole_line(a.text_size(role), 1.5),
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
    /// The slot's `padding` on each side, in pixels at this Density (zero when unset).
    pub fn resolve_inset(&self, a: &Appearance) -> Pixels {
        self.padding.map_or(px(0.), |pad| Self::resolve_padding(pad, a))
    }
    /// The slot's `paddingX` on one side, in pixels at this Density (zero when unset).
    pub fn resolve_padding_x(&self, a: &Appearance) -> Pixels {
        self.padding_x.map_or(px(0.), |pad| Self::resolve_padding(pad, a))
    }
    /// The slot's `paddingY` on one side, in pixels at this Density (zero when unset).
    pub fn resolve_padding_y(&self, a: &Appearance) -> Pixels {
        self.padding_y.map_or(px(0.), |pad| Self::resolve_padding(pad, a))
    }
    /// The slot's `paddingStart`, in pixels at this Density (zero when unset).
    pub fn resolve_padding_start(&self, a: &Appearance) -> Pixels {
        self.padding_start.map_or(px(0.), |pad| Self::resolve_padding(pad, a))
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
            SpecThickness::GapLg => s.gap_lg(),
            SpecThickness::BarXs => (s.gap_md() * 0.50).round(),
            SpecThickness::BarSm => (s.gap_md() * 0.75).round(),
            SpecThickness::BarLg => (s.gap_md() * 1.50).round(),
            SpecThickness::BarXl => (s.gap_md() * 2.00).round(),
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
            SpecBox::Control2xs => s.control_height_2xs(),
            SpecBox::ControlXs => s.control_height_xs(),
            SpecBox::ControlSm => s.control_height_sm(),
            SpecBox::ControlMd => s.control_height_md(),
            SpecBox::ControlLg => s.control_height_lg(),
            SpecBox::ControlXl => s.control_height_xl(),
            SpecBox::Control2xl => s.control_height_2xl(),
            // The rail's own width, without its edge, less a gap-md each side.
            SpecBox::RailTileXs => Self::rail_inner(s.control_height_xs(), a) - s.gap_md() * 2.,
            SpecBox::RailTileSm => Self::rail_inner(s.control_height_sm(), a) - s.gap_md() * 2.,
            SpecBox::RailTileMd => Self::rail_inner(s.control_height_md(), a) - s.gap_md() * 2.,
            SpecBox::RailTileLg => Self::rail_inner(s.control_height_lg(), a) - s.gap_md() * 2.,
            SpecBox::RailTileXl => Self::rail_inner(s.control_height_xl(), a) - s.gap_md() * 2.,
            SpecBox::DotXs => (s.icon_size_md() * 0.3125).round(),
            SpecBox::DotSm => (s.icon_size_md() * 0.4375).round(),
            SpecBox::DotMd => (s.icon_size_md() * 0.5).round(),
            SpecBox::DotLg => (s.icon_size_md() * 0.625).round(),
            SpecBox::DotXl => (s.icon_size_md() * 0.75).round(),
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
                SpecRailWidth::Xl => s.control_height_xl(),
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
            SpecPadding::LayoutLg => s.layout_gap_lg(),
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
        pub description: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::End);
        slots.actions.gap = Some(SpecGap::Md);
        slots.actions.width_full = Some(true);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.gap = Some(SpecGap::Md);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots.title.leading = Some(SpecLeading::Tight);
        match props.size {
            Size::Lg => {
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.content.gap = Some(SpecGap::Sm);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Lg);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.content.gap = Some(SpecGap::Sm);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod approval_prompt {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub decisions: SpecSlot,
        pub description: SpecSlot,
        pub request: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.decisions.wrap = Some(true);
        slots.decisions.align = Some(SpecAlign::Center);
        slots.decisions.gap = Some(SpecGap::Sm);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.request.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Label);
        match props.size {
            Size::Lg => {
                slots.root.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.decisions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding = Some(SpecPadding::Sm);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.decisions.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::GapMd);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod bottom_navigation {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub badge: SpecSlot,
        pub entry: SpecSlot,
        pub face: SpecSlot,
        pub item: SpecSlot,
        pub list: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.badge.justify = Some(SpecJustify::Center);
        slots.badge.radius = Some(SpecRadius::Full);
        slots.entry.min_height = Some(SpecMinHeight::TargetMin);
        slots.entry.min_width = Some(SpecMinWidth::TargetMin);
        slots.face.align = Some(SpecAlign::Center);
        slots.face.justify = Some(SpecJustify::Center);
        slots.face.shrink = Some(false);
        slots.item.direction = Some(SpecDirection::Column);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.justify = Some(SpecJustify::Center);
        slots.item.padding_x = Some(SpecPadding::None);
        slots.list.direction = Some(SpecDirection::Row);
        slots.list.align = Some(SpecAlign::Stretch);
        match props.size {
            Size::Lg => {
                slots.list.gap = Some(SpecGap::Md);
                slots.list.padding_x = Some(SpecPadding::Md);
                slots.face.square = Some(SpecBox::IconLg);
                slots.badge.square = Some(SpecBox::IconMd);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.item.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
                slots.list.gap = Some(SpecGap::Sm);
                slots.list.padding_x = Some(SpecPadding::Sm);
                slots.face.square = Some(SpecBox::IconMd);
                slots.badge.square = Some(SpecBox::IconMd);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
                slots.item.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.list.gap = Some(SpecGap::Sm);
                slots.list.padding_x = Some(SpecPadding::GapMd);
                slots.face.square = Some(SpecBox::IconMd);
                slots.badge.square = Some(SpecBox::IconMd);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
                slots.item.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.list.gap = Some(SpecGap::Md);
                slots.list.padding_x = Some(SpecPadding::Lg);
                slots.face.square = Some(SpecBox::IconXl);
                slots.badge.square = Some(SpecBox::IconLg);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::Md);
                slots.item.min_height = Some(SpecMinHeight::Control2xl);
                slots.item.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.list.gap = Some(SpecGap::Sm);
                slots.list.padding_x = Some(SpecPadding::GapMd);
                slots.face.square = Some(SpecBox::IconSm);
                slots.badge.square = Some(SpecBox::IconMd);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlSm);
                slots.item.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod category_filter {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub count: SpecSlot,
        pub indicator: SpecSlot,
        pub list: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.count.shrink = Some(false);
        slots.count.text = Some(SpecText::InkMuted);
        slots.count.type_role = Some(SpecTypeRole::Caption);
        slots.count.numeric = Some(SpecNumeric::Tabular);
        slots.indicator.shrink = Some(false);
        slots.indicator.text = Some(SpecText::InkMuted);
        slots.list.gap = Some(SpecGap::Sm);
        slots.list.width_full = Some(true);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Sm);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.trigger.align = Some(SpecAlign::Center);
        slots.trigger.gap = Some(SpecGap::Sm);
        slots.trigger.padding_x = Some(SpecPadding::GapSm);
        slots.trigger.width_full = Some(true);
        slots.trigger.radius = Some(SpecRadius::Sm);
        slots.trigger.type_role = Some(SpecTypeRole::Caption);
        slots.trigger.weight = Some(SpecWeight::Bold);
        match props.size {
            Size::Lg => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.trigger.weight = Some(SpecWeight::Bold);
                slots.row.min_height = Some(SpecMinHeight::ControlMd);
                slots.count.type_role = Some(SpecTypeRole::Label);
                slots.count.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
                slots.row.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Sm => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
                slots.row.min_height = Some(SpecMinHeight::ControlXs);
            }
            Size::Xl => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlXl);
                slots.trigger.type_role = Some(SpecTypeRole::Body);
                slots.trigger.weight = Some(SpecWeight::Bold);
                slots.row.min_height = Some(SpecMinHeight::ControlLg);
                slots.count.type_role = Some(SpecTypeRole::Body);
                slots.count.weight = Some(SpecWeight::Regular);
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
                slots.row.min_height = Some(SpecMinHeight::Control2xs);
            }
        }
        slots
    }
}

pub mod category_preview {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub name: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.name.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding_top = Some(SpecPadding::Md);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding_top = Some(SpecPadding::Sm);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding_top = Some(SpecPadding::GapMd);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding_top = Some(SpecPadding::Md);
                slots.name.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding_top = Some(SpecPadding::GapMd);
                slots.name.type_role = Some(SpecTypeRole::Label);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod change_review {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub comparison: SpecSlot,
        pub context: SpecSlot,
        pub error: SpecSlot,
        pub header: SpecSlot,
        pub item: SpecSlot,
        pub list: SpecSlot,
        pub name: SpecSlot,
        pub pair: SpecSlot,
        pub root: SpecSlot,
        pub term: SpecSlot,
        pub title: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::End);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.actions.padding_top = Some(SpecPadding::Md);
        slots.actions.border = Some(SpecBorder::Muted);
        slots.actions.border_side = Some(SpecBorderSide::Top);
        slots.comparison.gap = Some(SpecGap::Sm);
        slots.comparison.min_width = Some(SpecMinWidth::Zero);
        slots.context.text = Some(SpecText::InkMuted);
        slots.context.type_role = Some(SpecTypeRole::Caption);
        slots.error.text = Some(SpecText::Danger);
        slots.error.type_role = Some(SpecTypeRole::Body);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Baseline);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.item.gap = Some(SpecGap::Md);
        slots.item.padding_y = Some(SpecPadding::Md);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.list.min_width = Some(SpecMinWidth::Zero);
        slots.name.min_width = Some(SpecMinWidth::Zero);
        slots.name.grow = Some(true);
        slots.name.type_role = Some(SpecTypeRole::Body);
        slots.name.weight = Some(SpecWeight::Medium);
        slots.pair.gap = Some(SpecGap::Sm);
        slots.pair.min_width = Some(SpecMinWidth::Zero);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.term.text = Some(SpecText::InkMuted);
        slots.term.type_role = Some(SpecTypeRole::Caption);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots.value.padding = Some(SpecPadding::Sm);
        slots.value.radius = Some(SpecRadius::Sm);
        slots.value.surface = Some(SpecSurface::Sunken);
        slots.value.type_role = Some(SpecTypeRole::Code);
        match props.size {
            Size::Lg => {
                slots.item.padding_y = Some(SpecPadding::Lg);
                slots.header.gap = Some(SpecGap::Md);
                slots.context.type_role = Some(SpecTypeRole::Label);
                slots.context.weight = Some(SpecWeight::Regular);
                slots.comparison.gap = Some(SpecGap::Md);
                slots.term.type_role = Some(SpecTypeRole::Label);
                slots.term.weight = Some(SpecWeight::Regular);
                slots.value.padding = Some(SpecPadding::Md);
                slots.actions.gap = Some(SpecGap::Md);
                slots.actions.padding_top = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::Sm);
                slots.value.padding = Some(SpecPadding::GapMd);
                slots.error.type_role = Some(SpecTypeRole::Caption);
                slots.actions.padding_top = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.item.gap = Some(SpecGap::Lg);
                slots.item.padding_y = Some(SpecPadding::Lg);
                slots.header.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.context.type_role = Some(SpecTypeRole::Body);
                slots.comparison.gap = Some(SpecGap::Md);
                slots.term.type_role = Some(SpecTypeRole::Body);
                slots.value.padding = Some(SpecPadding::Md);
                slots.value.type_role = Some(SpecTypeRole::Body);
                slots.value.family = Some(SpecFamily::Code);
                slots.actions.gap = Some(SpecGap::Md);
                slots.actions.padding_top = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::GapMd);
                slots.name.type_role = Some(SpecTypeRole::Caption);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.value.padding = Some(SpecPadding::GapSm);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.value.family = Some(SpecFamily::Code);
                slots.error.type_role = Some(SpecTypeRole::Caption);
                slots.actions.padding_top = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod chat_message {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub author: SpecSlot,
        pub body: SpecSlot,
        pub content: SpecSlot,
        pub header: SpecSlot,
        pub note: SpecSlot,
        pub root: SpecSlot,
        pub time: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Speaker {
        Assistant,
        System,
        #[default]
        User,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub speaker: Speaker,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.author.text = Some(SpecText::Foreground);
        slots.author.type_role = Some(SpecTypeRole::Body);
        slots.author.weight = Some(SpecWeight::Medium);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.body.text = Some(SpecText::Foreground);
        slots.body.type_role = Some(SpecTypeRole::Body);
        slots.content.gap = Some(SpecGap::Md);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Baseline);
        slots.header.gap = Some(SpecGap::Sm);
        slots.note.text = Some(SpecText::InkMuted);
        slots.note.type_role = Some(SpecTypeRole::Caption);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.time.text = Some(SpecText::InkMuted);
        slots.time.type_role = Some(SpecTypeRole::Body);
        slots.time.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::Lg);
                slots.header.gap = Some(SpecGap::Md);
                slots.note.type_role = Some(SpecTypeRole::Label);
                slots.note.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.author.type_role = Some(SpecTypeRole::Caption);
                slots.time.type_role = Some(SpecTypeRole::Caption);
                slots.body.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.content.gap = Some(SpecGap::Lg);
                slots.header.gap = Some(SpecGap::Md);
                slots.author.type_role = Some(SpecTypeRole::Heading);
                slots.actions.gap = Some(SpecGap::Md);
                slots.note.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.author.type_role = Some(SpecTypeRole::Caption);
                slots.time.type_role = Some(SpecTypeRole::Caption);
                slots.body.type_role = Some(SpecTypeRole::Caption);
            }
        }
        match props.speaker {
            Speaker::Assistant => {
                slots.root.padding = Some(SpecPadding::Sm);
                slots.root.radius = Some(SpecRadius::Md);
                slots.root.surface = Some(SpecSurface::Muted);
            }
            Speaker::System => {
                slots.root.text = Some(SpecText::InkMuted);
                slots.body.text = Some(SpecText::InkMuted);
            }
            Speaker::User => {
            }
        }
        if props.size == Size::Xs && props.speaker == Speaker::Assistant {
            slots.root.padding = Some(SpecPadding::GapMd);
        }
        if props.size == Size::Sm && props.speaker == Speaker::Assistant {
            slots.root.padding = Some(SpecPadding::GapMd);
        }
        if props.size == Size::Lg && props.speaker == Speaker::Assistant {
            slots.root.padding = Some(SpecPadding::Md);
        }
        if props.size == Size::Xl && props.speaker == Speaker::Assistant {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        slots
    }
}

pub mod checkout_form {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub error: SpecSlot,
        pub section: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::End);
        slots.error.text = Some(SpecText::Danger);
        slots.error.weight = Some(SpecWeight::Medium);
        slots.section.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.error.type_role = Some(SpecTypeRole::Label);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.error.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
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
        Xl,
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
            Size::Xl => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.item.type_role = Some(SpecTypeRole::Body);
                slots.heading.padding_x = Some(SpecPadding::Lg);
                slots.heading.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Label);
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

pub mod config_picker {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub empty: SpecSlot,
        pub flyout: SpecSlot,
        pub footer: SpecSlot,
        pub gauge: SpecSlot,
        pub group_heading: SpecSlot,
        pub heading: SpecSlot,
        pub heading_row: SpecSlot,
        pub icon_slot: SpecSlot,
        pub item_detail: SpecSlot,
        pub item_info: SpecSlot,
        pub item_leading: SpecSlot,
        pub item_row: SpecSlot,
        pub item_trailing: SpecSlot,
        pub metric_group: SpecSlot,
        pub metric_group_title: SpecSlot,
        pub metric_label: SpecSlot,
        pub metric_meta: SpecSlot,
        pub metric_ring: SpecSlot,
        pub metric_row: SpecSlot,
        pub metric_sub: SpecSlot,
        pub metric_value: SpecSlot,
        pub metric_value_wrap: SpecSlot,
        pub metrics_flyout: SpecSlot,
        pub panel: SpecSlot,
        pub search_wrap: SpecSlot,
        pub sub_item_desc: SpecSlot,
        pub sub_item_label: SpecSlot,
        pub sub_item_meta: SpecSlot,
        pub sub_item_row: SpecSlot,
        pub trigger: SpecSlot,
        pub trigger_detail: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.empty.type_role = Some(SpecTypeRole::Caption);
        slots.empty.text_align = Some(SpecTextAlign::Center);
        slots.flyout.direction = Some(SpecDirection::Column);
        slots.flyout.padding = Some(SpecPadding::GapSm);
        slots.flyout.radius = Some(SpecRadius::Lg);
        slots.flyout.surface = Some(SpecSurface::Overlay);
        slots.flyout.border = Some(SpecBorder::OverlayEdge);
        slots.footer.padding_top = Some(SpecPadding::GapSm);
        slots.footer.border = Some(SpecBorder::Muted);
        slots.footer.border_side = Some(SpecBorderSide::Top);
        slots.gauge.square = Some(SpecBox::IconMd);
        slots.gauge.shrink = Some(false);
        slots.gauge.text = Some(SpecText::InkMuted);
        slots.group_heading.padding_x = Some(SpecPadding::Sm);
        slots.group_heading.padding_top = Some(SpecPadding::GapSm);
        slots.group_heading.text = Some(SpecText::InkMuted);
        slots.group_heading.type_role = Some(SpecTypeRole::Caption);
        slots.group_heading.weight = Some(SpecWeight::Medium);
        slots.group_heading.tracking = Some(SpecTracking::Wide);
        slots.heading.text = Some(SpecText::InkMuted);
        slots.heading.type_role = Some(SpecTypeRole::Caption);
        slots.heading.weight = Some(SpecWeight::Medium);
        slots.heading_row.direction = Some(SpecDirection::Row);
        slots.heading_row.align = Some(SpecAlign::Center);
        slots.heading_row.justify = Some(SpecJustify::Between);
        slots.heading_row.gap = Some(SpecGap::Sm);
        slots.heading_row.padding_x = Some(SpecPadding::Sm);
        slots.heading_row.padding_y = Some(SpecPadding::GapSm);
        slots.icon_slot.direction = Some(SpecDirection::Row);
        slots.icon_slot.align = Some(SpecAlign::Center);
        slots.icon_slot.justify = Some(SpecJustify::Center);
        slots.icon_slot.square = Some(SpecBox::IconMd);
        slots.icon_slot.shrink = Some(false);
        slots.icon_slot.type_role = Some(SpecTypeRole::Caption);
        slots.icon_slot.family = Some(SpecFamily::Code);
        slots.item_detail.text = Some(SpecText::InkMuted);
        slots.item_detail.weight = Some(SpecWeight::Regular);
        slots.item_info.direction = Some(SpecDirection::Row);
        slots.item_info.align = Some(SpecAlign::Center);
        slots.item_info.justify = Some(SpecJustify::Center);
        slots.item_info.square = Some(SpecBox::IconMd);
        slots.item_info.shrink = Some(false);
        slots.item_info.radius = Some(SpecRadius::Full);
        slots.item_info.border = Some(SpecBorder::Muted);
        slots.item_info.text = Some(SpecText::InkMuted);
        slots.item_info.type_role = Some(SpecTypeRole::Caption);
        slots.item_info.weight = Some(SpecWeight::Regular);
        slots.item_leading.direction = Some(SpecDirection::Row);
        slots.item_leading.align = Some(SpecAlign::Center);
        slots.item_leading.gap = Some(SpecGap::Sm);
        slots.item_leading.min_width = Some(SpecMinWidth::Zero);
        slots.item_leading.grow = Some(true);
        slots.item_row.direction = Some(SpecDirection::Row);
        slots.item_row.align = Some(SpecAlign::Center);
        slots.item_row.justify = Some(SpecJustify::Between);
        slots.item_row.gap = Some(SpecGap::Md);
        slots.item_row.padding_x = Some(SpecPadding::Sm);
        slots.item_row.padding_y = Some(SpecPadding::GapSm);
        slots.item_row.width_full = Some(true);
        slots.item_row.radius = Some(SpecRadius::Md);
        slots.item_row.text = Some(SpecText::Foreground);
        slots.item_row.type_role = Some(SpecTypeRole::Caption);
        slots.item_trailing.direction = Some(SpecDirection::Row);
        slots.item_trailing.align = Some(SpecAlign::Center);
        slots.item_trailing.gap = Some(SpecGap::Sm);
        slots.item_trailing.shrink = Some(false);
        slots.item_trailing.text = Some(SpecText::InkMuted);
        slots.metric_group.direction = Some(SpecDirection::Column);
        slots.metric_group.gap = Some(SpecGap::Sm);
        slots.metric_group_title.text = Some(SpecText::Foreground);
        slots.metric_group_title.type_role = Some(SpecTypeRole::Caption);
        slots.metric_group_title.weight = Some(SpecWeight::Medium);
        slots.metric_label.text = Some(SpecText::InkMuted);
        slots.metric_label.type_role = Some(SpecTypeRole::Caption);
        slots.metric_meta.direction = Some(SpecDirection::Column);
        slots.metric_meta.min_width = Some(SpecMinWidth::Zero);
        slots.metric_ring.square = Some(SpecBox::IconLg);
        slots.metric_row.direction = Some(SpecDirection::Row);
        slots.metric_row.align = Some(SpecAlign::Center);
        slots.metric_row.justify = Some(SpecJustify::Between);
        slots.metric_row.gap = Some(SpecGap::Md);
        slots.metric_sub.text = Some(SpecText::InkMuted);
        slots.metric_sub.type_role = Some(SpecTypeRole::Caption);
        slots.metric_value.text = Some(SpecText::Foreground);
        slots.metric_value.type_role = Some(SpecTypeRole::Caption);
        slots.metric_value.family = Some(SpecFamily::Code);
        slots.metric_value.numeric = Some(SpecNumeric::Tabular);
        slots.metric_value_wrap.direction = Some(SpecDirection::Row);
        slots.metric_value_wrap.align = Some(SpecAlign::Center);
        slots.metric_value_wrap.gap = Some(SpecGap::Sm);
        slots.metric_value_wrap.shrink = Some(false);
        slots.metrics_flyout.direction = Some(SpecDirection::Column);
        slots.metrics_flyout.gap = Some(SpecGap::Md);
        slots.metrics_flyout.padding = Some(SpecPadding::Md);
        slots.metrics_flyout.radius = Some(SpecRadius::Lg);
        slots.metrics_flyout.surface = Some(SpecSurface::Overlay);
        slots.metrics_flyout.border = Some(SpecBorder::OverlayEdge);
        slots.panel.direction = Some(SpecDirection::Column);
        slots.panel.padding = Some(SpecPadding::GapSm);
        slots.panel.radius = Some(SpecRadius::Lg);
        slots.panel.surface = Some(SpecSurface::Overlay);
        slots.panel.border = Some(SpecBorder::OverlayEdge);
        slots.search_wrap.padding_x = Some(SpecPadding::GapSm);
        slots.search_wrap.padding_bottom = Some(SpecPadding::GapSm);
        slots.sub_item_desc.text = Some(SpecText::InkMuted);
        slots.sub_item_desc.type_role = Some(SpecTypeRole::Caption);
        slots.sub_item_desc.weight = Some(SpecWeight::Regular);
        slots.sub_item_label.direction = Some(SpecDirection::Row);
        slots.sub_item_label.align = Some(SpecAlign::Center);
        slots.sub_item_label.gap = Some(SpecGap::Sm);
        slots.sub_item_label.min_width = Some(SpecMinWidth::Zero);
        slots.sub_item_meta.direction = Some(SpecDirection::Column);
        slots.sub_item_meta.min_width = Some(SpecMinWidth::Zero);
        slots.sub_item_row.direction = Some(SpecDirection::Row);
        slots.sub_item_row.align = Some(SpecAlign::Center);
        slots.sub_item_row.justify = Some(SpecJustify::Between);
        slots.sub_item_row.gap = Some(SpecGap::Md);
        slots.sub_item_row.padding_x = Some(SpecPadding::Sm);
        slots.sub_item_row.padding_y = Some(SpecPadding::GapSm);
        slots.sub_item_row.width_full = Some(true);
        slots.sub_item_row.radius = Some(SpecRadius::Md);
        slots.sub_item_row.text = Some(SpecText::Foreground);
        slots.sub_item_row.type_role = Some(SpecTypeRole::Caption);
        slots.trigger.direction = Some(SpecDirection::Row);
        slots.trigger.align = Some(SpecAlign::Center);
        slots.trigger.gap = Some(SpecGap::GlyphCaption);
        slots.trigger.padding_x = Some(SpecPadding::Sm);
        slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
        slots.trigger.radius = Some(SpecRadius::Md);
        slots.trigger.text = Some(SpecText::Foreground);
        slots.trigger.type_role = Some(SpecTypeRole::Caption);
        slots.trigger.weight = Some(SpecWeight::Medium);
        slots.trigger_detail.text = Some(SpecText::InkMuted);
        slots.trigger_detail.weight = Some(SpecWeight::Regular);
        match props.size {
            Size::Lg => {
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Md);
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.heading_row.padding_x = Some(SpecPadding::Md);
                slots.group_heading.padding_x = Some(SpecPadding::Md);
                slots.group_heading.type_role = Some(SpecTypeRole::Caption);
                slots.item_row.padding_x = Some(SpecPadding::Md);
                slots.item_row.padding_y = Some(SpecPadding::GapSm);
                slots.item_row.min_height = Some(SpecMinHeight::ControlMd);
                slots.item_row.type_role = Some(SpecTypeRole::Label);
                slots.sub_item_row.padding_x = Some(SpecPadding::Md);
                slots.sub_item_row.padding_y = Some(SpecPadding::GapSm);
                slots.sub_item_row.min_height = Some(SpecMinHeight::ControlMd);
                slots.sub_item_row.type_role = Some(SpecTypeRole::Label);
                slots.item_info.square = Some(SpecBox::IconLg);
                slots.item_info.type_role = Some(SpecTypeRole::Caption);
                slots.item_info.weight = Some(SpecWeight::Regular);
                slots.icon_slot.square = Some(SpecBox::IconLg);
                slots.icon_slot.type_role = Some(SpecTypeRole::Label);
                slots.gauge.square = Some(SpecBox::IconLg);
                slots.heading.type_role = Some(SpecTypeRole::Caption);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
                slots.sub_item_desc.type_role = Some(SpecTypeRole::Caption);
                slots.metric_sub.type_role = Some(SpecTypeRole::Caption);
                slots.metric_label.type_role = Some(SpecTypeRole::Label);
                slots.metric_group_title.type_role = Some(SpecTypeRole::Label);
                slots.metric_value.type_role = Some(SpecTypeRole::Label);
                slots.metric_ring.square = Some(SpecBox::IconXl);
                slots.metrics_flyout.gap = Some(SpecGap::Lg);
                slots.metrics_flyout.padding = Some(SpecPadding::Md);
                slots.item_leading.gap = Some(SpecGap::Md);
                slots.panel.padding = Some(SpecPadding::GapMd);
                slots.flyout.padding = Some(SpecPadding::GapMd);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.trigger.padding_x = Some(SpecPadding::GapMd);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
                slots.heading_row.padding_x = Some(SpecPadding::GapMd);
                slots.group_heading.padding_x = Some(SpecPadding::GapMd);
                slots.item_row.padding_x = Some(SpecPadding::GapMd);
                slots.item_row.padding_y = Some(SpecPadding::None);
                slots.item_row.min_height = Some(SpecMinHeight::ControlXs);
                slots.sub_item_row.padding_x = Some(SpecPadding::GapMd);
                slots.sub_item_row.padding_y = Some(SpecPadding::None);
                slots.sub_item_row.min_height = Some(SpecMinHeight::ControlXs);
                slots.metric_ring.square = Some(SpecBox::IconMd);
                slots.metrics_flyout.gap = Some(SpecGap::Md);
                slots.metrics_flyout.padding = Some(SpecPadding::Sm);
                slots.empty.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.trigger.gap = Some(SpecGap::GlyphLabel);
                slots.trigger.padding_x = Some(SpecPadding::Md);
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.type_role = Some(SpecTypeRole::Body);
                slots.heading_row.padding_x = Some(SpecPadding::Md);
                slots.group_heading.padding_x = Some(SpecPadding::Md);
                slots.group_heading.type_role = Some(SpecTypeRole::Label);
                slots.item_row.padding_x = Some(SpecPadding::Md);
                slots.item_row.padding_y = Some(SpecPadding::GapMd);
                slots.item_row.min_height = Some(SpecMinHeight::ControlLg);
                slots.item_row.type_role = Some(SpecTypeRole::Body);
                slots.sub_item_row.padding_x = Some(SpecPadding::Md);
                slots.sub_item_row.padding_y = Some(SpecPadding::GapMd);
                slots.sub_item_row.min_height = Some(SpecMinHeight::ControlLg);
                slots.sub_item_row.type_role = Some(SpecTypeRole::Body);
                slots.item_info.square = Some(SpecBox::IconLg);
                slots.item_info.type_role = Some(SpecTypeRole::Label);
                slots.item_info.weight = Some(SpecWeight::Regular);
                slots.icon_slot.square = Some(SpecBox::IconLg);
                slots.icon_slot.type_role = Some(SpecTypeRole::Body);
                slots.gauge.square = Some(SpecBox::IconLg);
                slots.heading.type_role = Some(SpecTypeRole::Label);
                slots.empty.type_role = Some(SpecTypeRole::Label);
                slots.sub_item_desc.type_role = Some(SpecTypeRole::Label);
                slots.metric_sub.type_role = Some(SpecTypeRole::Label);
                slots.metric_label.type_role = Some(SpecTypeRole::Body);
                slots.metric_group_title.type_role = Some(SpecTypeRole::Body);
                slots.metric_value.type_role = Some(SpecTypeRole::Body);
                slots.metric_ring.square = Some(SpecBox::IconXl);
                slots.metrics_flyout.gap = Some(SpecGap::Lg);
                slots.metrics_flyout.padding = Some(SpecPadding::Lg);
                slots.item_leading.gap = Some(SpecGap::Md);
                slots.panel.padding = Some(SpecPadding::GapMd);
                slots.flyout.padding = Some(SpecPadding::GapMd);
            }
            Size::Xs => {
                slots.trigger.padding_x = Some(SpecPadding::GapSm);
                slots.trigger.min_height = Some(SpecMinHeight::Control2xs);
                slots.heading_row.padding_x = Some(SpecPadding::GapSm);
                slots.group_heading.padding_x = Some(SpecPadding::GapSm);
                slots.item_row.padding_x = Some(SpecPadding::GapSm);
                slots.item_row.padding_y = Some(SpecPadding::None);
                slots.item_row.min_height = Some(SpecMinHeight::Control2xs);
                slots.sub_item_row.padding_x = Some(SpecPadding::GapSm);
                slots.sub_item_row.padding_y = Some(SpecPadding::None);
                slots.sub_item_row.min_height = Some(SpecMinHeight::Control2xs);
                slots.metric_ring.square = Some(SpecBox::IconMd);
                slots.metrics_flyout.gap = Some(SpecGap::Sm);
                slots.metrics_flyout.padding = Some(SpecPadding::GapMd);
                slots.search_wrap.padding_x = Some(SpecPadding::None);
                slots.empty.padding = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod diff {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub heading: SpecSlot,
        pub line: SpecSlot,
        pub lines: SpecSlot,
        pub marker: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.heading.padding_x = Some(SpecPadding::Md);
        slots.heading.padding_y = Some(SpecPadding::Sm);
        slots.heading.border = Some(SpecBorder::Divider);
        slots.heading.text = Some(SpecText::Foreground);
        slots.heading.type_role = Some(SpecTypeRole::Label);
        slots.line.direction = Some(SpecDirection::Row);
        slots.line.gap = Some(SpecGap::Sm);
        slots.line.padding_x = Some(SpecPadding::Md);
        slots.line.type_role = Some(SpecTypeRole::Code);
        slots.line.family = Some(SpecFamily::Code);
        slots.lines.padding_y = Some(SpecPadding::Sm);
        slots.marker.shrink = Some(false);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.heading.padding_x = Some(SpecPadding::Lg);
                slots.lines.padding_y = Some(SpecPadding::Md);
                slots.line.gap = Some(SpecGap::Md);
                slots.line.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.heading.padding_x = Some(SpecPadding::Sm);
                slots.heading.padding_y = Some(SpecPadding::GapMd);
                slots.lines.padding_y = Some(SpecPadding::GapMd);
                slots.line.padding_x = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.heading.padding_x = Some(SpecPadding::Lg);
                slots.heading.padding_y = Some(SpecPadding::Md);
                slots.heading.type_role = Some(SpecTypeRole::Heading);
                slots.lines.padding_y = Some(SpecPadding::Md);
                slots.line.gap = Some(SpecGap::Md);
                slots.line.padding_x = Some(SpecPadding::Lg);
                slots.line.type_role = Some(SpecTypeRole::Heading);
                slots.line.weight = Some(SpecWeight::Regular);
                slots.line.tracking = Some(SpecTracking::Normal);
                slots.line.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.heading.padding_x = Some(SpecPadding::Sm);
                slots.heading.padding_y = Some(SpecPadding::GapSm);
                slots.heading.type_role = Some(SpecTypeRole::Caption);
                slots.heading.weight = Some(SpecWeight::Medium);
                slots.lines.padding_y = Some(SpecPadding::GapSm);
                slots.line.padding_x = Some(SpecPadding::Sm);
                slots.line.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod entity_inspector {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub context: SpecSlot,
        pub navigation: SpecSlot,
        pub position: SpecSlot,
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
        Xl,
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
        slots.actions.gap = Some(SpecGap::Sm);
        slots.body.gap = Some(SpecGap::Md);
        slots.body.padding = Some(SpecPadding::Md);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.context.min_width = Some(SpecMinWidth::Zero);
        slots.context.text = Some(SpecText::InkMuted);
        slots.context.type_role = Some(SpecTypeRole::Caption);
        slots.navigation.direction = Some(SpecDirection::Row);
        slots.navigation.wrap = Some(true);
        slots.navigation.align = Some(SpecAlign::Center);
        slots.navigation.gap = Some(SpecGap::Sm);
        slots.position.text = Some(SpecText::InkMuted);
        slots.position.type_role = Some(SpecTypeRole::Caption);
        slots.position.numeric = Some(SpecNumeric::Tabular);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.title.min_width = Some(SpecMinWidth::Zero);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        slots.title.weight = Some(SpecWeight::Medium);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.justify = Some(SpecJustify::Between);
        slots.toolbar.gap = Some(SpecGap::Sm);
        slots.toolbar.padding = Some(SpecPadding::Sm);
        slots.toolbar.min_width = Some(SpecMinWidth::Zero);
        slots.toolbar.border = Some(SpecBorder::Divider);
        match props.size {
            Size::Lg => {
                slots.position.type_role = Some(SpecTypeRole::Label);
                slots.position.weight = Some(SpecWeight::Regular);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.padding = Some(SpecPadding::Lg);
                slots.context.type_role = Some(SpecTypeRole::Label);
                slots.context.weight = Some(SpecWeight::Regular);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.toolbar.padding = Some(SpecPadding::GapMd);
                slots.body.gap = Some(SpecGap::Sm);
                slots.body.padding = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
            }
            Size::Xl => {
                slots.toolbar.gap = Some(SpecGap::Md);
                slots.toolbar.padding = Some(SpecPadding::Md);
                slots.navigation.gap = Some(SpecGap::Md);
                slots.position.type_role = Some(SpecTypeRole::Body);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.context.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.toolbar.padding = Some(SpecPadding::GapSm);
                slots.body.gap = Some(SpecGap::Sm);
                slots.body.padding = Some(SpecPadding::GapMd);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
            }
        }
        slots
    }
}

pub mod entity_journey {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub body: SpecSlot,
        pub elapsed: SpecSlot,
        pub item: SpecSlot,
        pub label: SpecSlot,
        pub list: SpecSlot,
        pub marker: SpecSlot,
        pub note: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.body.gap = Some(SpecGap::Sm);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.body.grow = Some(true);
        slots.elapsed.text = Some(SpecText::InkMuted);
        slots.elapsed.type_role = Some(SpecTypeRole::Caption);
        slots.elapsed.numeric = Some(SpecNumeric::Tabular);
        slots.item.align = Some(SpecAlign::Start);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.padding = Some(SpecPadding::Sm);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.item.width_full = Some(true);
        slots.item.radius = Some(SpecRadius::Md);
        slots.label.type_role = Some(SpecTypeRole::Body);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.list.gap = Some(SpecGap::Sm);
        slots.list.min_width = Some(SpecMinWidth::Zero);
        slots.marker.align = Some(SpecAlign::Center);
        slots.marker.justify = Some(SpecJustify::Center);
        slots.marker.square = Some(SpecBox::ControlSm);
        slots.marker.shrink = Some(false);
        slots.marker.radius = Some(SpecRadius::Full);
        slots.marker.border = Some(SpecBorder::ControlEdge);
        slots.marker.type_role = Some(SpecTypeRole::Caption);
        slots.marker.numeric = Some(SpecNumeric::Tabular);
        slots.note.text = Some(SpecText::InkMuted);
        slots.note.type_role = Some(SpecTypeRole::Caption);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.list.gap = Some(SpecGap::Md);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding = Some(SpecPadding::Md);
                slots.marker.square = Some(SpecBox::ControlMd);
                slots.marker.type_role = Some(SpecTypeRole::Label);
                slots.marker.weight = Some(SpecWeight::Regular);
                slots.body.gap = Some(SpecGap::Md);
                slots.note.type_role = Some(SpecTypeRole::Label);
                slots.note.weight = Some(SpecWeight::Regular);
                slots.elapsed.type_role = Some(SpecTypeRole::Label);
                slots.elapsed.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.item.padding = Some(SpecPadding::GapMd);
                slots.marker.square = Some(SpecBox::ControlXs);
            }
            Size::Xl => {
                slots.list.gap = Some(SpecGap::Md);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding = Some(SpecPadding::Md);
                slots.marker.square = Some(SpecBox::ControlLg);
                slots.marker.type_role = Some(SpecTypeRole::Body);
                slots.body.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Heading);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.note.type_role = Some(SpecTypeRole::Body);
                slots.elapsed.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.item.padding = Some(SpecPadding::GapSm);
                slots.marker.square = Some(SpecBox::Control2xs);
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.label.weight = Some(SpecWeight::Medium);
            }
        }
        slots
    }
}

pub mod error_boundary {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.align = Some(SpecAlign::Start);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        match props.size {
            Size::Lg => {
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding = Some(SpecPadding::Sm);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.root.padding = Some(SpecPadding::Section);
                slots.title.type_role = Some(SpecTypeRole::Title);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod filter_panel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub controls: SpecSlot,
        pub count: SpecSlot,
        pub header: SpecSlot,
        pub label: SpecSlot,
        pub scope: SpecSlot,
        pub tags: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.controls.gap = Some(SpecGap::Md);
        slots.controls.min_width = Some(SpecMinWidth::Zero);
        slots.count.shrink = Some(false);
        slots.count.text = Some(SpecText::InkMuted);
        slots.count.type_role = Some(SpecTypeRole::Caption);
        slots.count.numeric = Some(SpecNumeric::Tabular);
        slots.header.gap = Some(SpecGap::Md);
        slots.label.align = Some(SpecAlign::Center);
        slots.label.justify = Some(SpecJustify::Between);
        slots.label.padding_x = Some(SpecPadding::GapSm);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.scope.type_role = Some(SpecTypeRole::Caption);
        slots.tags.wrap = Some(true);
        slots.tags.gap = Some(SpecGap::Sm);
        slots.tags.padding = Some(SpecPadding::GapSm);
        slots.tags.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.scope.type_role = Some(SpecTypeRole::Label);
                slots.scope.weight = Some(SpecWeight::Regular);
                slots.label.type_role = Some(SpecTypeRole::Label);
                slots.count.type_role = Some(SpecTypeRole::Label);
                slots.count.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.controls.gap = Some(SpecGap::Sm);
                slots.header.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.scope.type_role = Some(SpecTypeRole::Body);
                slots.controls.gap = Some(SpecGap::Lg);
                slots.header.gap = Some(SpecGap::Lg);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.count.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.controls.gap = Some(SpecGap::Sm);
                slots.header.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod incentive {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub glyph: SpecSlot,
        pub icon: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.glyph.align = Some(SpecAlign::Center);
        slots.glyph.justify = Some(SpecJustify::Center);
        slots.icon.align = Some(SpecAlign::Center);
        slots.icon.justify = Some(SpecJustify::Center);
        slots.icon.shrink = Some(false);
        slots.icon.radius = Some(SpecRadius::Full);
        slots.icon.border = Some(SpecBorder::Muted);
        slots.icon.text = Some(SpecText::Foreground);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.icon.padding = Some(SpecPadding::Sm);
                slots.glyph.square = Some(SpecBox::IconLg);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Md);
                slots.icon.padding = Some(SpecPadding::Sm);
                slots.glyph.square = Some(SpecBox::IconMd);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.icon.padding = Some(SpecPadding::GapMd);
                slots.glyph.square = Some(SpecBox::IconSm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.icon.padding = Some(SpecPadding::Md);
                slots.glyph.square = Some(SpecBox::IconXl);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.icon.padding = Some(SpecPadding::GapSm);
                slots.glyph.square = Some(SpecBox::IconSm);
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
        Xl,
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
            Size::Xl => {
                slots.header.gap = Some(SpecGap::Lg);
                slots.header.padding = Some(SpecPadding::Lg);
                slots.actions.gap = Some(SpecGap::Md);
                slots.body.padding = Some(SpecPadding::Lg);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
                slots.count.type_role = Some(SpecTypeRole::Label);
                slots.count.weight = Some(SpecWeight::Regular);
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

pub mod nav_item {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub glyph: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.glyph.shrink = Some(false);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.glyph.square = Some(SpecBox::Glyph);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.glyph.square = Some(SpecBox::Glyph);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.glyph.square = Some(SpecBox::Glyph);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::GlyphLabel);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
                slots.root.type_role = Some(SpecTypeRole::Heading);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.glyph.square = Some(SpecBox::Glyph);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.glyph.square = Some(SpecBox::GlyphCaption);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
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
        pub size: Size,
        pub status: Status,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.dot.square = Some(SpecBox::DotMd);
        slots.dot.shrink = Some(false);
        slots.dot.radius = Some(SpecRadius::Full);
        slots.name.text = Some(SpecText::Foreground);
        slots.name.family = Some(SpecFamily::Code);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.padding_x = Some(SpecPadding::Sm);
        slots.root.min_height = Some(SpecMinHeight::ControlSm);
        slots.root.radius = Some(SpecRadius::Full);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        slots.root.leading = Some(SpecLeading::Tight);
        match props.size {
            Size::Lg => {
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.dot.square = Some(SpecBox::DotLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
                slots.dot.square = Some(SpecBox::DotSm);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.root.leading = Some(SpecLeading::Tight);
                slots.dot.square = Some(SpecBox::DotXl);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
                slots.dot.square = Some(SpecBox::DotXs);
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
        match props.labelled {
            Labelled::False => {
            }
            Labelled::True => {
                slots.status.text = Some(SpecText::InkMuted);
            }
        }
        slots
    }
}

pub mod order_history {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub heading: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.heading.padding_bottom = Some(SpecPadding::None);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::LayoutSm);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Lg);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
            }
        }
        slots
    }
}

pub mod order_summary {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub content: SpecSlot,
        pub total: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::End);
        slots.content.direction = Some(SpecDirection::Column);
        slots.total.align = Some(SpecAlign::Center);
        slots.total.justify = Some(SpecJustify::Between);
        slots.total.text = Some(SpecText::Foreground);
        slots.total.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.total.gap = Some(SpecGap::Lg);
                slots.total.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.total.gap = Some(SpecGap::Md);
                slots.total.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.content.gap = Some(SpecGap::Lg);
                slots.total.gap = Some(SpecGap::Md);
                slots.total.type_role = Some(SpecTypeRole::Label);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.total.gap = Some(SpecGap::Lg);
                slots.total.type_role = Some(SpecTypeRole::Heading);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.content.gap = Some(SpecGap::Md);
                slots.total.gap = Some(SpecGap::Sm);
                slots.total.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod outcome_screen {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub identity: SpecSlot,
        pub note: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.align = Some(SpecAlign::Center);
        slots.content.gap = Some(SpecGap::Lg);
        slots.content.width_full = Some(true);
        slots.content.text_align = Some(SpecTextAlign::Center);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.identity.align = Some(SpecAlign::Center);
        slots.identity.justify = Some(SpecJustify::Center);
        slots.note.text = Some(SpecText::InkMuted);
        slots.note.type_role = Some(SpecTypeRole::Caption);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Center);
        slots.root.padding = Some(SpecPadding::Section);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Title);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.note.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding = Some(SpecPadding::Lg);
                slots.content.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xl => {
                slots.root.padding = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::LayoutLg);
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.note.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.padding = Some(SpecPadding::Md);
                slots.content.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        match props.size {
            Size::Lg => {
                slots.root.padding_bottom = Some(SpecPadding::Lg);
                slots.identity.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_bottom = Some(SpecPadding::Sm);
                slots.context.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.root.padding_bottom = Some(SpecPadding::Lg);
                slots.identity.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Display);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_bottom = Some(SpecPadding::Sm);
                slots.context.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod phase_summary {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub list: SpecSlot,
        pub name: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.list.gap = Some(SpecGap::Md);
        slots.name.min_width = Some(SpecMinWidth::Zero);
        slots.name.type_role = Some(SpecTypeRole::Body);
        slots.name.weight = Some(SpecWeight::Medium);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.row.wrap = Some(true);
        slots.row.align = Some(SpecAlign::Baseline);
        slots.row.justify = Some(SpecJustify::Between);
        slots.row.gap = Some(SpecGap::Md);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.title.min_width = Some(SpecMinWidth::Zero);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
                slots.list.gap = Some(SpecGap::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.list.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.list.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.list.gap = Some(SpecGap::Sm);
                slots.row.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod pill {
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
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.padding_x = Some(SpecPadding::Sm);
        slots.root.min_height = Some(SpecMinHeight::ControlMd);
        slots.root.radius = Some(SpecRadius::Full);
        slots.root.border = Some(SpecBorder::Transparent);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.root.weight = Some(SpecWeight::Regular);
        slots.root.leading = Some(SpecLeading::Tight);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.leading = Some(SpecLeading::Tight);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
                slots.root.type_role = Some(SpecTypeRole::Heading);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.leading = Some(SpecLeading::Tight);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.leading = Some(SpecLeading::Tight);
            }
        }
        slots
    }
}

pub mod playback_controls {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub root: SpecSlot,
        pub speed: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.speed.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Md);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod product_feature {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub copy: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.body.direction = Some(SpecDirection::Column);
        slots.body.text = Some(SpecText::Foreground);
        slots.copy.min_width = Some(SpecMinWidth::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.copy.gap = Some(SpecGap::LayoutSm);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.copy.gap = Some(SpecGap::LayoutSm);
                slots.body.gap = Some(SpecGap::Md);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.copy.gap = Some(SpecGap::Lg);
                slots.body.gap = Some(SpecGap::Md);
                slots.body.type_role = Some(SpecTypeRole::Label);
                slots.body.weight = Some(SpecWeight::Regular);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutLg);
                slots.copy.gap = Some(SpecGap::LayoutMd);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.copy.gap = Some(SpecGap::Md);
                slots.body.gap = Some(SpecGap::Sm);
                slots.body.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod product_list {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub description: SpecSlot,
        pub empty: SpecSlot,
        pub identity: SpecSlot,
        pub name: SpecSlot,
        pub price: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.description.text = Some(SpecText::InkMuted);
        slots.empty.text = Some(SpecText::InkMuted);
        slots.identity.align = Some(SpecAlign::Baseline);
        slots.identity.justify = Some(SpecJustify::Between);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.name.min_width = Some(SpecMinWidth::Zero);
        slots.name.text = Some(SpecText::Foreground);
        slots.price.shrink = Some(false);
        slots.price.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.identity.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.price.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
                slots.empty.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.identity.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.price.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.identity.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.price.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.identity.gap = Some(SpecGap::Lg);
                slots.name.type_role = Some(SpecTypeRole::Title);
                slots.price.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
                slots.empty.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.identity.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Label);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.price.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod product_overview {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub body: SpecSlot,
        pub content: SpecSlot,
        pub price: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.body.direction = Some(SpecDirection::Column);
        slots.body.text = Some(SpecText::Foreground);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.price.text = Some(SpecText::Foreground);
        slots.root.align = Some(SpecAlign::Start);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.price.type_role = Some(SpecTypeRole::Heading);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.price.type_role = Some(SpecTypeRole::Heading);
                slots.body.gap = Some(SpecGap::Md);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.content.gap = Some(SpecGap::Lg);
                slots.price.type_role = Some(SpecTypeRole::Body);
                slots.price.weight = Some(SpecWeight::Medium);
                slots.body.gap = Some(SpecGap::Md);
                slots.body.type_role = Some(SpecTypeRole::Label);
                slots.body.weight = Some(SpecWeight::Regular);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutLg);
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.price.type_role = Some(SpecTypeRole::Title);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.content.gap = Some(SpecGap::Md);
                slots.price.type_role = Some(SpecTypeRole::Label);
                slots.price.weight = Some(SpecWeight::Medium);
                slots.body.gap = Some(SpecGap::Sm);
                slots.body.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod prompt_composer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub field: SpecSlot,
        pub footer: SpecSlot,
        pub root: SpecSlot,
        pub selectors: SpecSlot,
        pub send: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.field.min_height = Some(SpecMinHeight::ControlLg);
        slots.field.width_full = Some(true);
        slots.footer.wrap = Some(true);
        slots.footer.align = Some(SpecAlign::Center);
        slots.footer.gap = Some(SpecGap::Sm);
        slots.footer.min_width = Some(SpecMinWidth::Zero);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.padding = Some(SpecPadding::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.border = Some(SpecBorder::ControlEdge);
        slots.selectors.wrap = Some(true);
        slots.selectors.align = Some(SpecAlign::Center);
        slots.selectors.gap = Some(SpecGap::Sm);
        slots.selectors.min_width = Some(SpecMinWidth::Zero);
        slots.send.shrink = Some(false);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding = Some(SpecPadding::Md);
                slots.field.min_height = Some(SpecMinHeight::ControlXl);
                slots.footer.gap = Some(SpecGap::Md);
                slots.selectors.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding = Some(SpecPadding::GapMd);
                slots.field.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Lg);
                slots.field.min_height = Some(SpecMinHeight::Control2xl);
                slots.footer.gap = Some(SpecGap::Md);
                slots.selectors.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.root.padding = Some(SpecPadding::GapSm);
                slots.field.min_height = Some(SpecMinHeight::ControlSm);
            }
        }
        slots
    }
}

pub mod review {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub author: SpecSlot,
        pub body: SpecSlot,
        pub content: SpecSlot,
        pub identity: SpecSlot,
        pub time: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.author.text = Some(SpecText::Foreground);
        slots.author.weight = Some(SpecWeight::Medium);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.body.text = Some(SpecText::Foreground);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.content.width_full = Some(true);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.time.text = Some(SpecText::InkMuted);
        slots.time.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.identity.gap = Some(SpecGap::Sm);
                slots.author.type_role = Some(SpecTypeRole::Body);
                slots.time.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Lg);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.identity.gap = Some(SpecGap::Sm);
                slots.author.type_role = Some(SpecTypeRole::Body);
                slots.time.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Md);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Sm => {
                slots.identity.gap = Some(SpecGap::None);
                slots.author.type_role = Some(SpecTypeRole::Label);
                slots.time.type_role = Some(SpecTypeRole::Caption);
                slots.content.gap = Some(SpecGap::Md);
                slots.body.type_role = Some(SpecTypeRole::Label);
                slots.body.weight = Some(SpecWeight::Regular);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.identity.gap = Some(SpecGap::Sm);
                slots.author.type_role = Some(SpecTypeRole::Heading);
                slots.time.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Lg);
                slots.body.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.identity.gap = Some(SpecGap::None);
                slots.author.type_role = Some(SpecTypeRole::Caption);
                slots.time.type_role = Some(SpecTypeRole::Caption);
                slots.content.gap = Some(SpecGap::Sm);
                slots.body.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod settings_overview {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub body: SpecSlot,
        pub root: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.body.gap = Some(SpecGap::LayoutSm);
        slots.body.padding = Some(SpecPadding::Md);
        slots.body.min_width = Some(SpecMinWidth::Zero);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.grow = Some(true);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.gap = Some(SpecGap::Md);
        slots.toolbar.padding = Some(SpecPadding::Md);
        slots.toolbar.shrink = Some(false);
        slots.toolbar.border = Some(SpecBorder::Divider);
        match props.size {
            Size::Lg => {
                slots.toolbar.padding = Some(SpecPadding::Lg);
                slots.body.gap = Some(SpecGap::LayoutMd);
                slots.body.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.toolbar.padding = Some(SpecPadding::Sm);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.toolbar.gap = Some(SpecGap::Lg);
                slots.toolbar.padding = Some(SpecPadding::Lg);
                slots.body.gap = Some(SpecGap::LayoutLg);
                slots.body.padding = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.toolbar.gap = Some(SpecGap::Sm);
                slots.toolbar.padding = Some(SpecPadding::GapMd);
                slots.body.gap = Some(SpecGap::Md);
                slots.body.padding = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod settings_row {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub copy: SpecSlot,
        pub description: SpecSlot,
        pub end: SpecSlot,
        pub error: SpecSlot,
        pub heading: SpecSlot,
        pub hint: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub wide_actions: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.min_width = Some(SpecMinWidth::Zero);
        slots.copy.gap = Some(SpecGap::Sm);
        slots.copy.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.end.gap = Some(SpecGap::Sm);
        slots.end.min_width = Some(SpecMinWidth::Zero);
        slots.error.text = Some(SpecText::Danger);
        slots.error.type_role = Some(SpecTypeRole::Caption);
        slots.heading.wrap = Some(true);
        slots.heading.align = Some(SpecAlign::Baseline);
        slots.heading.gap = Some(SpecGap::Md);
        slots.heading.min_width = Some(SpecMinWidth::Zero);
        slots.hint.text = Some(SpecText::InkMuted);
        slots.hint.type_role = Some(SpecTypeRole::Caption);
        slots.label.text = Some(SpecText::Foreground);
        slots.label.type_role = Some(SpecTypeRole::Body);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.root.padding_y = Some(SpecPadding::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.border = Some(SpecBorder::Divider);
        slots.row.gap = Some(SpecGap::LayoutSm);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.wide_actions.wrap = Some(true);
        slots.wide_actions.align = Some(SpecAlign::Center);
        slots.wide_actions.gap = Some(SpecGap::Sm);
        slots.wide_actions.space_before = Some(SpecGap::LayoutSm);
        slots.wide_actions.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.hint.type_role = Some(SpecTypeRole::Label);
                slots.hint.weight = Some(SpecWeight::Regular);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
                slots.error.type_role = Some(SpecTypeRole::Label);
                slots.actions.gap = Some(SpecGap::Md);
                slots.wide_actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.row.gap = Some(SpecGap::Lg);
                slots.wide_actions.space_before = Some(SpecGap::Lg);
            }
            Size::Xl => {
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.row.gap = Some(SpecGap::LayoutMd);
                slots.copy.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Heading);
                slots.hint.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.error.weight = Some(SpecWeight::Medium);
                slots.end.gap = Some(SpecGap::Md);
                slots.actions.gap = Some(SpecGap::Md);
                slots.wide_actions.gap = Some(SpecGap::Md);
                slots.wide_actions.space_before = Some(SpecGap::LayoutMd);
            }
            Size::Xs => {
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.row.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.wide_actions.space_before = Some(SpecGap::Md);
            }
        }
        slots
    }
}

pub mod settings_section {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub count: SpecSlot,
        pub root: SpecSlot,
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.gap = Some(SpecGap::Md);
        slots.actions.padding_x = Some(SpecPadding::Sm);
        slots.actions.padding_y = Some(SpecPadding::GapMd);
        slots.count.text = Some(SpecText::InkMuted);
        slots.count.type_role = Some(SpecTypeRole::Caption);
        slots.count.numeric = Some(SpecNumeric::Tabular);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.border = Some(SpecBorder::Muted);
        slots.trigger.justify = Some(SpecJustify::Start);
        slots.trigger.gap = Some(SpecGap::Md);
        slots.trigger.padding_x = Some(SpecPadding::Md);
        slots.trigger.padding_y = Some(SpecPadding::Sm);
        slots.trigger.width_full = Some(true);
        slots.trigger.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.padding_y = Some(SpecPadding::Md);
                slots.count.type_role = Some(SpecTypeRole::Label);
                slots.count.weight = Some(SpecWeight::Regular);
                slots.actions.padding_x = Some(SpecPadding::Md);
                slots.actions.padding_y = Some(SpecPadding::Sm);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.padding_y = Some(SpecPadding::GapMd);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.actions.padding_x = Some(SpecPadding::GapMd);
                slots.actions.padding_y = Some(SpecPadding::GapSm);
            }
            Size::Xl => {
                slots.trigger.gap = Some(SpecGap::Lg);
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.padding_y = Some(SpecPadding::Md);
                slots.count.type_role = Some(SpecTypeRole::Body);
                slots.actions.padding_x = Some(SpecPadding::Md);
                slots.actions.padding_y = Some(SpecPadding::Sm);
            }
            Size::Xs => {
                slots.trigger.gap = Some(SpecGap::Sm);
                slots.trigger.padding_x = Some(SpecPadding::GapMd);
                slots.trigger.padding_y = Some(SpecPadding::GapSm);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.actions.padding_x = Some(SpecPadding::GapSm);
                slots.actions.padding_y = Some(SpecPadding::GapSm);
            }
        }
        slots
    }
}

pub mod shopping_cart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub controls: SpecSlot,
        pub description: SpecSlot,
        pub details: SpecSlot,
        pub empty: SpecSlot,
        pub identity: SpecSlot,
        pub item: SpecSlot,
        pub item_actions: SpecSlot,
        pub list: SpecSlot,
        pub name: SpecSlot,
        pub price: SpecSlot,
        pub total: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::End);
        slots.controls.wrap = Some(true);
        slots.controls.align = Some(SpecAlign::End);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.weight = Some(SpecWeight::Regular);
        slots.details.min_width = Some(SpecMinWidth::Zero);
        slots.details.basis = Some(SpecBasis::Container3xs);
        slots.empty.min_width = Some(SpecMinWidth::Zero);
        slots.empty.text = Some(SpecText::Foreground);
        slots.empty.weight = Some(SpecWeight::Regular);
        slots.identity.min_width = Some(SpecMinWidth::Zero);
        slots.item.wrap = Some(true);
        slots.item.align = Some(SpecAlign::End);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.item_actions.wrap = Some(true);
        slots.item_actions.align = Some(SpecAlign::Center);
        slots.list.direction = Some(SpecDirection::Column);
        slots.name.text = Some(SpecText::Foreground);
        slots.name.weight = Some(SpecWeight::Medium);
        slots.price.text = Some(SpecText::Foreground);
        slots.price.weight = Some(SpecWeight::Regular);
        slots.total.align = Some(SpecAlign::Center);
        slots.total.justify = Some(SpecJustify::Between);
        slots.total.text = Some(SpecText::Foreground);
        slots.total.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.list.gap = Some(SpecGap::LayoutSm);
                slots.item.gap = Some(SpecGap::Lg);
                slots.details.gap = Some(SpecGap::Lg);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.price.type_role = Some(SpecTypeRole::Body);
                slots.controls.gap = Some(SpecGap::Md);
                slots.item_actions.gap = Some(SpecGap::Md);
                slots.empty.type_role = Some(SpecTypeRole::Body);
                slots.total.gap = Some(SpecGap::Lg);
                slots.total.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.list.gap = Some(SpecGap::Lg);
                slots.item.gap = Some(SpecGap::Md);
                slots.details.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.price.type_role = Some(SpecTypeRole::Body);
                slots.controls.gap = Some(SpecGap::Md);
                slots.item_actions.gap = Some(SpecGap::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Body);
                slots.total.gap = Some(SpecGap::Md);
                slots.total.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.list.gap = Some(SpecGap::Md);
                slots.item.gap = Some(SpecGap::Md);
                slots.details.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.price.type_role = Some(SpecTypeRole::Caption);
                slots.controls.gap = Some(SpecGap::Sm);
                slots.item_actions.gap = Some(SpecGap::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Label);
                slots.total.gap = Some(SpecGap::Md);
                slots.total.type_role = Some(SpecTypeRole::Label);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.list.gap = Some(SpecGap::LayoutMd);
                slots.item.gap = Some(SpecGap::Lg);
                slots.details.gap = Some(SpecGap::Lg);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.price.type_role = Some(SpecTypeRole::Body);
                slots.controls.gap = Some(SpecGap::Lg);
                slots.item_actions.gap = Some(SpecGap::Md);
                slots.empty.type_role = Some(SpecTypeRole::Body);
                slots.total.gap = Some(SpecGap::Lg);
                slots.total.type_role = Some(SpecTypeRole::Heading);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.list.gap = Some(SpecGap::Md);
                slots.item.gap = Some(SpecGap::Sm);
                slots.details.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.price.type_role = Some(SpecTypeRole::Caption);
                slots.controls.gap = Some(SpecGap::Sm);
                slots.item_actions.gap = Some(SpecGap::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
                slots.total.gap = Some(SpecGap::Sm);
                slots.total.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod shortcut_help {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub group: SpecSlot,
        pub item: SpecSlot,
        pub keys: SpecSlot,
        pub name: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.group.gap = Some(SpecGap::Md);
        slots.group.min_width = Some(SpecMinWidth::Zero);
        slots.item.direction = Some(SpecDirection::Row);
        slots.item.wrap = Some(true);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.justify = Some(SpecJustify::Between);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.padding_y = Some(SpecPadding::Sm);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.item.border = Some(SpecBorder::Divider);
        slots.keys.wrap = Some(true);
        slots.keys.align = Some(SpecAlign::Center);
        slots.keys.gap = Some(SpecGap::Sm);
        slots.name.min_width = Some(SpecMinWidth::Zero);
        slots.name.type_role = Some(SpecTypeRole::Body);
        slots.root.gap = Some(SpecGap::LayoutMd);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutLg);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.group.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.item.padding_y = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutLg);
                slots.group.gap = Some(SpecGap::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::Md);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.name.weight = Some(SpecWeight::Regular);
                slots.name.tracking = Some(SpecTracking::Normal);
                slots.name.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.group.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.item.padding_y = Some(SpecPadding::GapSm);
                slots.name.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod sidebar_navigation {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub heading: SpecSlot,
        pub list: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.list.direction = Some(SpecDirection::Column);
        slots.list.gap = Some(SpecGap::Sm);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.width_full = Some(true);
        slots.root.surface = Some(SpecSurface::Sunken);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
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
        Xl,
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
            Size::Xl => {
                slots.header.gap = Some(SpecGap::Lg);
                slots.header.padding_x = Some(SpecPadding::Lg);
                slots.header.padding_top = Some(SpecPadding::Lg);
                slots.header.padding_bottom = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.title.leading = Some(SpecLeading::Snug);
                slots.controls.gap = Some(SpecGap::Lg);
                slots.controls.padding_x = Some(SpecPadding::Lg);
                slots.body.padding_x = Some(SpecPadding::Lg);
                slots.body.padding_y = Some(SpecPadding::Lg);
                slots.footer.padding = Some(SpecPadding::Lg);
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
        Xl,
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
            Size::Xl => {
                slots.root.rail_width = Some(SpecRailWidth::Xl);
            }
            Size::Xs => {
                slots.root.rail_width = Some(SpecRailWidth::Xs);
            }
        }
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
        if props.labelled == Labelled::False && props.size == Size::Xl {
            slots.item.square = Some(SpecBox::Control2xl);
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
        if props.indicator == Indicator::Tint && props.labelled == Labelled::False && props.size == Size::Xl {
            slots.item.square = Some(SpecBox::RailTileXl);
        }
        slots
    }
}

pub mod speed_dial {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub content: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.justify = Some(SpecJustify::Start);
        slots.action.width_full = Some(true);
        slots.action.text = Some(SpecText::Foreground);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.width_full = Some(false);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Md);
            }
            Size::Md => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Sm);
            }
            Size::Sm => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Md);
            }
            Size::Xs => {
                slots.content.gap = Some(SpecGap::None);
                slots.content.padding = Some(SpecPadding::GapMd);
            }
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
        Xl,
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
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.item.gap = Some(SpecGap::GlyphLabel);
                slots.item.padding_x = Some(SpecPadding::GapMd);
            }
            Size::Xs => {
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod store_navigation {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub announcement: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.announcement.align = Some(SpecAlign::Center);
        slots.announcement.justify = Some(SpecJustify::Center);
        slots.announcement.surface = Some(SpecSurface::Primary);
        slots.announcement.text = Some(SpecText::OnPrimary);
        slots.announcement.text_align = Some(SpecTextAlign::Center);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.announcement.padding_x = Some(SpecPadding::Md);
                slots.announcement.min_height = Some(SpecMinHeight::ControlMd);
                slots.announcement.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.announcement.padding_x = Some(SpecPadding::Md);
                slots.announcement.min_height = Some(SpecMinHeight::ControlSm);
                slots.announcement.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.announcement.padding_x = Some(SpecPadding::Sm);
                slots.announcement.min_height = Some(SpecMinHeight::ControlXs);
                slots.announcement.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.announcement.padding_x = Some(SpecPadding::Lg);
                slots.announcement.min_height = Some(SpecMinHeight::ControlLg);
                slots.announcement.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.announcement.padding_x = Some(SpecPadding::Sm);
                slots.announcement.min_height = Some(SpecMinHeight::Control2xs);
                slots.announcement.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod task_card {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub context: SpecSlot,
        pub description: SpecSlot,
        pub header: SpecSlot,
        pub progress: SpecSlot,
        pub reading: SpecSlot,
        pub reason: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Surface {
        False,
        #[default]
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub surface: Surface,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Sm);
        slots.actions.min_width = Some(SpecMinWidth::Zero);
        slots.context.wrap = Some(true);
        slots.context.min_width = Some(SpecMinWidth::Zero);
        slots.context.text = Some(SpecText::InkMuted);
        slots.context.type_role = Some(SpecTypeRole::Caption);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Baseline);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.progress.align = Some(SpecAlign::Center);
        slots.progress.gap = Some(SpecGap::Md);
        slots.progress.min_width = Some(SpecMinWidth::Zero);
        slots.reading.shrink = Some(false);
        slots.reading.text = Some(SpecText::InkMuted);
        slots.reading.type_role = Some(SpecTypeRole::Caption);
        slots.reading.numeric = Some(SpecNumeric::Tabular);
        slots.reason.text = Some(SpecText::Foreground);
        slots.reason.type_role = Some(SpecTypeRole::Caption);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.min_width = Some(SpecMinWidth::Zero);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.header.gap = Some(SpecGap::Md);
                slots.reading.type_role = Some(SpecTypeRole::Label);
                slots.reading.weight = Some(SpecWeight::Regular);
                slots.context.type_role = Some(SpecTypeRole::Label);
                slots.context.weight = Some(SpecWeight::Regular);
                slots.reason.type_role = Some(SpecTypeRole::Label);
                slots.reason.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.header.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.progress.gap = Some(SpecGap::Lg);
                slots.reading.type_role = Some(SpecTypeRole::Body);
                slots.context.type_role = Some(SpecTypeRole::Body);
                slots.reason.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.progress.gap = Some(SpecGap::Sm);
            }
        }
        match props.surface {
            Surface::False => {
            }
            Surface::True => {
                slots.root.padding = Some(SpecPadding::Md);
                slots.root.radius = Some(SpecRadius::Lg);
                slots.root.surface = Some(SpecSurface::Raised);
                slots.root.border = Some(SpecBorder::Muted);
            }
        }
        if props.size == Size::Xs && props.surface == Surface::True {
            slots.root.padding = Some(SpecPadding::GapMd);
        }
        if props.size == Size::Sm && props.surface == Surface::True {
            slots.root.padding = Some(SpecPadding::Sm);
        }
        if props.size == Size::Lg && props.surface == Surface::True {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        if props.size == Size::Xl && props.surface == Surface::True {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        slots
    }
}

pub mod task_list {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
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
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.item.padding_y = Some(SpecPadding::Md);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.list.min_width = Some(SpecMinWidth::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.item.padding_y = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.item.padding_y = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.item.padding_y = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.item.padding_y = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod telemetry_row {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub detail: SpecSlot,
        pub details: SpecSlot,
        pub header: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.detail.text = Some(SpecText::InkMuted);
        slots.detail.type_role = Some(SpecTypeRole::Caption);
        slots.details.wrap = Some(true);
        slots.details.align = Some(SpecAlign::Baseline);
        slots.details.justify = Some(SpecJustify::Between);
        slots.details.gap = Some(SpecGap::Md);
        slots.details.min_width = Some(SpecMinWidth::Zero);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.min_width = Some(SpecMinWidth::Zero);
        slots.label.min_width = Some(SpecMinWidth::Zero);
        slots.label.type_role = Some(SpecTypeRole::Body);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.detail.type_role = Some(SpecTypeRole::Label);
                slots.detail.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.label.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.label.type_role = Some(SpecTypeRole::Heading);
                slots.detail.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.details.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod tool_activity {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub detail: SpecSlot,
        pub item: SpecSlot,
        pub kind: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub status: SpecSlot,
        pub step: SpecSlot,
        pub steps: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.detail.min_width = Some(SpecMinWidth::Zero);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.kind.shrink = Some(false);
        slots.kind.text = Some(SpecText::InkMuted);
        slots.kind.type_role = Some(SpecTypeRole::Caption);
        slots.label.min_width = Some(SpecMinWidth::Zero);
        slots.label.text = Some(SpecText::Foreground);
        slots.label.family = Some(SpecFamily::Code);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.status.shrink = Some(false);
        slots.status.type_role = Some(SpecTypeRole::Caption);
        slots.step.align = Some(SpecAlign::Baseline);
        slots.step.gap = Some(SpecGap::Sm);
        slots.step.min_width = Some(SpecMinWidth::Zero);
        slots.step.type_role = Some(SpecTypeRole::Body);
        slots.steps.gap = Some(SpecGap::Sm);
        match props.size {
            Size::Lg => {
                slots.steps.gap = Some(SpecGap::Md);
                slots.step.gap = Some(SpecGap::Md);
                slots.kind.type_role = Some(SpecTypeRole::Label);
                slots.kind.weight = Some(SpecWeight::Regular);
                slots.status.type_role = Some(SpecTypeRole::Label);
                slots.status.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.step.gap = Some(SpecGap::Md);
                slots.step.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.steps.gap = Some(SpecGap::Lg);
                slots.step.gap = Some(SpecGap::Lg);
                slots.kind.type_role = Some(SpecTypeRole::Body);
                slots.status.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.step.type_role = Some(SpecTypeRole::Caption);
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
            Size::TwoXl => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::Control2xl);
                slots.item.type_role = Some(SpecTypeRole::Label);
                slots.item.leading = Some(SpecLeading::Tight);
            }
            Size::TwoXs => {
                slots.item.padding_x = Some(SpecPadding::GapSm);
                slots.item.min_height = Some(SpecMinHeight::Control2xs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.weight = Some(SpecWeight::Medium);
                slots.item.leading = Some(SpecLeading::Tight);
            }
            Size::ThreeXs => {
                slots.item.padding_x = Some(SpecPadding::GapSm);
                slots.item.min_height = Some(SpecMinHeight::Control3xs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.weight = Some(SpecWeight::Medium);
                slots.item.leading = Some(SpecLeading::Tight);
            }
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
            Size::Xl => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.item.type_role = Some(SpecTypeRole::Label);
                slots.item.leading = Some(SpecLeading::Tight);
            }
            Size::Xs => {
                slots.item.padding_x = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlXs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.weight = Some(SpecWeight::Medium);
                slots.item.leading = Some(SpecLeading::Tight);
            }
        }
        slots
    }
}

pub mod usage_meter {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub amount: SpecSlot,
        pub root: SpecSlot,
        pub segment: SpecSlot,
        pub segments: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.amount.text = Some(SpecText::Foreground);
        slots.amount.numeric = Some(SpecNumeric::Tabular);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.segment.align = Some(SpecAlign::Baseline);
        slots.segment.justify = Some(SpecJustify::Between);
        slots.segment.gap = Some(SpecGap::Md);
        slots.segment.min_width = Some(SpecMinWidth::Zero);
        slots.segment.text = Some(SpecText::InkMuted);
        slots.segment.type_role = Some(SpecTypeRole::Caption);
        slots.segments.gap = Some(SpecGap::Sm);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.segment.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.segments.gap = Some(SpecGap::Md);
                slots.segment.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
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
        Xl,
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
            Size::Xl => {
                slots.trigger.gap = Some(SpecGap::Md);
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.padding_y = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXl);
                slots.trigger.type_role = Some(SpecTypeRole::Body);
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

pub mod accordion {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub item: SpecSlot,
        pub root: SpecSlot,
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.padding_bottom = Some(SpecPadding::Md);
        slots.content.text = Some(SpecText::Foreground);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.trigger.justify = Some(SpecJustify::Between);
        slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
        slots.trigger.width_full = Some(true);
        slots.trigger.type_role = Some(SpecTypeRole::Caption);
        slots.trigger.leading = Some(SpecLeading::Tight);
        match props.size {
            Size::Lg => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.trigger.leading = Some(SpecLeading::Tight);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
                slots.content.padding_bottom = Some(SpecPadding::Sm);
                slots.content.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.type_role = Some(SpecTypeRole::Heading);
                slots.trigger.leading = Some(SpecLeading::Tight);
                slots.content.padding_bottom = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.trigger.min_height = Some(SpecMinHeight::Control2xs);
                slots.content.padding_bottom = Some(SpecPadding::GapMd);
                slots.content.type_role = Some(SpecTypeRole::Caption);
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
        Xl,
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
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.root.type_role = Some(SpecTypeRole::Heading);
                slots.root.weight = Some(SpecWeight::Regular);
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

pub mod alert_dialog {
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
        slots.root.gap = Some(SpecGap::Lg);
        slots.root.padding = Some(SpecPadding::Lg);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots
    }
}

pub mod audio_meter {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
        pub segment: SpecSlot,
        pub summary: SpecSlot,
        pub track: SpecSlot,
        pub value: SpecSlot,
        pub waveform: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Compact {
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
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub compact: Compact,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.segment.min_width = Some(SpecMinWidth::Zero);
        slots.segment.thickness = Some(SpecThickness::GapMd);
        slots.segment.grow = Some(true);
        slots.segment.radius = Some(SpecRadius::Sm);
        slots.segment.surface = Some(SpecSurface::Muted);
        slots.summary.direction = Some(SpecDirection::Row);
        slots.summary.align = Some(SpecAlign::Baseline);
        slots.summary.justify = Some(SpecJustify::Between);
        slots.summary.gap = Some(SpecGap::Md);
        slots.summary.type_role = Some(SpecTypeRole::Body);
        slots.track.direction = Some(SpecDirection::Row);
        slots.track.align = Some(SpecAlign::Center);
        slots.value.text = Some(SpecText::InkMuted);
        slots.value.family = Some(SpecFamily::Code);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        slots.waveform.width_full = Some(true);
        slots.waveform.height = Some(SpecMinHeight::ControlLg);
        slots.waveform.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.segment.thickness = Some(SpecThickness::BarLg);
                slots.waveform.height = Some(SpecMinHeight::ControlXl);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.summary.type_role = Some(SpecTypeRole::Label);
                slots.segment.thickness = Some(SpecThickness::BarSm);
                slots.waveform.height = Some(SpecMinHeight::ControlMd);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.summary.type_role = Some(SpecTypeRole::Heading);
                slots.summary.weight = Some(SpecWeight::Regular);
                slots.summary.tracking = Some(SpecTracking::Normal);
                slots.summary.leading = Some(SpecLeading::Normal);
                slots.segment.thickness = Some(SpecThickness::BarXl);
                slots.waveform.height = Some(SpecMinHeight::Control2xl);
            }
            Size::Xs => {
                slots.summary.type_role = Some(SpecTypeRole::Caption);
                slots.segment.thickness = Some(SpecThickness::BarXs);
                slots.waveform.height = Some(SpecMinHeight::ControlSm);
            }
        }
        match props.compact {
            Compact::False => {
                slots.root.padding = Some(SpecPadding::Md);
                slots.root.width_full = Some(true);
                slots.root.radius = Some(SpecRadius::Md);
                slots.root.surface = Some(SpecSurface::Sunken);
                slots.root.border = Some(SpecBorder::ControlEdge);
                slots.track.gap = Some(SpecGap::Sm);
                slots.track.width_full = Some(true);
            }
            Compact::True => {
                slots.segment.thickness = Some(SpecThickness::GapSm);
            }
        }
        if props.compact == Compact::False && props.size == Size::Xs {
            slots.root.padding = Some(SpecPadding::GapMd);
        }
        if props.compact == Compact::False && props.size == Size::Sm {
            slots.root.padding = Some(SpecPadding::Sm);
        }
        if props.compact == Compact::False && props.size == Size::Lg {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        if props.compact == Compact::False && props.size == Size::Xl {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        if props.compact == Compact::True && props.size == Size::Lg {
            slots.segment.thickness = Some(SpecThickness::BarSm);
        }
        if props.compact == Compact::True && props.size == Size::Xl {
            slots.segment.thickness = Some(SpecThickness::GapMd);
        }
        slots
    }
}

pub mod avatar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub fallback: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.fallback.align = Some(SpecAlign::Center);
        slots.fallback.justify = Some(SpecJustify::Center);
        slots.fallback.weight = Some(SpecWeight::Medium);
        slots.root.radius = Some(SpecRadius::Full);
        slots.root.surface = Some(SpecSurface::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.root.square = Some(SpecBox::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.root.square = Some(SpecBox::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
                slots.root.square = Some(SpecBox::ControlSm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.square = Some(SpecBox::ControlXl);
                slots.root.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xs => {
                slots.root.square = Some(SpecBox::ControlXs);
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

pub mod blockquote {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub credit: SpecSlot,
        pub quote: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.credit.padding_start = Some(SpecPadding::Md);
        slots.credit.text = Some(SpecText::InkMuted);
        slots.credit.type_role = Some(SpecTypeRole::Caption);
        slots.quote.padding_start = Some(SpecPadding::Md);
        slots.quote.min_width = Some(SpecMinWidth::Zero);
        slots.quote.text = Some(SpecText::Foreground);
        slots.quote.type_role = Some(SpecTypeRole::Body);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        match props.size {
            Size::Lg => {
                slots.quote.padding_start = Some(SpecPadding::Lg);
                slots.credit.padding_start = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.quote.padding_start = Some(SpecPadding::Sm);
                slots.quote.type_role = Some(SpecTypeRole::Caption);
                slots.credit.padding_start = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.quote.padding_start = Some(SpecPadding::Lg);
                slots.quote.type_role = Some(SpecTypeRole::Heading);
                slots.credit.padding_start = Some(SpecPadding::Lg);
                slots.credit.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.quote.padding_start = Some(SpecPadding::GapMd);
                slots.quote.type_role = Some(SpecTypeRole::Caption);
                slots.credit.padding_start = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod breadcrumbs {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub current: SpecSlot,
        pub item: SpecSlot,
        pub link: SpecSlot,
        pub list: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.current.text = Some(SpecText::Foreground);
        slots.current.weight = Some(SpecWeight::Regular);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.gap = Some(SpecGap::Lg);
        slots.link.text = Some(SpecText::InkMuted);
        slots.link.weight = Some(SpecWeight::Regular);
        slots.list.align = Some(SpecAlign::Center);
        slots.list.gap = Some(SpecGap::Lg);
        slots.root.text = Some(SpecText::InkMuted);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        slots.root.weight = Some(SpecWeight::Regular);
        match props.size {
            Size::Lg => {
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.list.gap = Some(SpecGap::Md);
                slots.item.gap = Some(SpecGap::Md);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.list.gap = Some(SpecGap::Sm);
                slots.item.gap = Some(SpecGap::Sm);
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

pub mod calendar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub day: SpecSlot,
        pub glyph: SpecSlot,
        pub head_cell: SpecSlot,
        pub header: SpecSlot,
        pub heading: SpecSlot,
        pub months: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.day.align = Some(SpecAlign::Center);
        slots.day.justify = Some(SpecJustify::Center);
        slots.day.radius = Some(SpecRadius::Md);
        slots.day.numeric = Some(SpecNumeric::Tabular);
        slots.glyph.shrink = Some(false);
        slots.head_cell.align = Some(SpecAlign::Center);
        slots.head_cell.justify = Some(SpecJustify::Center);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Sm);
        slots.heading.text_align = Some(SpecTextAlign::Center);
        slots.months.gap = Some(SpecGap::Md);
        slots.root.padding = Some(SpecPadding::Md);
        slots.title.text_align = Some(SpecTextAlign::Center);
        match props.size {
            Size::Lg => {
                slots.root.padding = Some(SpecPadding::Lg);
                slots.heading.type_role = Some(SpecTypeRole::Body);
                slots.heading.weight = Some(SpecWeight::Medium);
                slots.title.height = Some(SpecMinHeight::ControlMd);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.head_cell.height = Some(SpecMinHeight::ControlMd);
                slots.head_cell.type_role = Some(SpecTypeRole::Label);
                slots.head_cell.weight = Some(SpecWeight::Regular);
                slots.day.height = Some(SpecMinHeight::ControlMd);
                slots.day.type_role = Some(SpecTypeRole::Body);
                slots.day.weight = Some(SpecWeight::Regular);
                slots.glyph.square = Some(SpecBox::IconMd);
            }
            Size::Md => {
                slots.root.padding = Some(SpecPadding::Md);
                slots.heading.type_role = Some(SpecTypeRole::Label);
                slots.heading.weight = Some(SpecWeight::Medium);
                slots.title.height = Some(SpecMinHeight::ControlSm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.head_cell.height = Some(SpecMinHeight::ControlSm);
                slots.head_cell.type_role = Some(SpecTypeRole::Caption);
                slots.head_cell.weight = Some(SpecWeight::Regular);
                slots.day.height = Some(SpecMinHeight::ControlSm);
                slots.day.type_role = Some(SpecTypeRole::Label);
                slots.day.weight = Some(SpecWeight::Regular);
                slots.glyph.square = Some(SpecBox::IconMd);
            }
            Size::Sm => {
                slots.root.padding = Some(SpecPadding::Sm);
                slots.heading.type_role = Some(SpecTypeRole::Label);
                slots.heading.weight = Some(SpecWeight::Medium);
                slots.title.height = Some(SpecMinHeight::ControlXs);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.head_cell.height = Some(SpecMinHeight::ControlXs);
                slots.head_cell.type_role = Some(SpecTypeRole::Caption);
                slots.head_cell.weight = Some(SpecWeight::Regular);
                slots.day.height = Some(SpecMinHeight::ControlXs);
                slots.day.type_role = Some(SpecTypeRole::Caption);
                slots.day.weight = Some(SpecWeight::Regular);
                slots.glyph.square = Some(SpecBox::IconSm);
            }
            Size::Xl => {
                slots.root.padding = Some(SpecPadding::Lg);
                slots.heading.type_role = Some(SpecTypeRole::Heading);
                slots.heading.weight = Some(SpecWeight::Bold);
                slots.title.height = Some(SpecMinHeight::ControlLg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.weight = Some(SpecWeight::Bold);
                slots.head_cell.height = Some(SpecMinHeight::ControlLg);
                slots.head_cell.type_role = Some(SpecTypeRole::Body);
                slots.head_cell.weight = Some(SpecWeight::Regular);
                slots.day.height = Some(SpecMinHeight::ControlLg);
                slots.day.type_role = Some(SpecTypeRole::Heading);
                slots.day.weight = Some(SpecWeight::Regular);
                slots.glyph.square = Some(SpecBox::IconLg);
            }
            Size::Xs => {
                slots.root.padding = Some(SpecPadding::Sm);
                slots.heading.type_role = Some(SpecTypeRole::Caption);
                slots.heading.weight = Some(SpecWeight::Medium);
                slots.title.height = Some(SpecMinHeight::Control2xs);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.head_cell.height = Some(SpecMinHeight::Control2xs);
                slots.head_cell.type_role = Some(SpecTypeRole::Caption);
                slots.head_cell.weight = Some(SpecWeight::Regular);
                slots.day.height = Some(SpecMinHeight::Control2xs);
                slots.day.type_role = Some(SpecTypeRole::Caption);
                slots.day.weight = Some(SpecWeight::Regular);
                slots.glyph.square = Some(SpecBox::IconSm);
            }
        }
        slots
    }
}

pub mod callout {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.gap = Some(SpecGap::Md);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.root.padding_x = Some(SpecPadding::Md);
        slots.root.padding_y = Some(SpecPadding::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.row.align = Some(SpecAlign::Start);
        slots.row.gap = Some(SpecGap::Md);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Bold);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.content.gap = Some(SpecGap::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.content.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.row.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.content.gap = Some(SpecGap::Sm);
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
        Auto,
        Md,
        None,
        Sm,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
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
        pub size: Size,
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
        match props.variant {
            Variant::Outline => {
                slots.root.border = Some(SpecBorder::Muted);
            }
            Variant::Plain => {
                slots.root.border = Some(SpecBorder::Transparent);
            }
        }
        match props.size {
            Size::Lg => {
                slots.header.padding = Some(SpecPadding::Lg);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.body.gap = Some(SpecGap::LayoutMd);
                slots.body.padding = Some(SpecPadding::Lg);
                slots.footer.gap = Some(SpecGap::Lg);
                slots.footer.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
                slots.header.padding = Some(SpecPadding::Md);
                slots.body.padding = Some(SpecPadding::Md);
                slots.footer.padding = Some(SpecPadding::Md);
            }
            Size::Sm => {
                slots.header.padding = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.body.gap = Some(SpecGap::Lg);
                slots.body.padding = Some(SpecPadding::Sm);
                slots.body.type_role = Some(SpecTypeRole::Label);
                slots.body.weight = Some(SpecWeight::Regular);
                slots.footer.gap = Some(SpecGap::Sm);
                slots.footer.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.header.gap = Some(SpecGap::Md);
                slots.header.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.body.gap = Some(SpecGap::LayoutLg);
                slots.body.padding = Some(SpecPadding::Lg);
                slots.footer.gap = Some(SpecGap::Lg);
                slots.footer.padding = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.header.padding = Some(SpecPadding::GapMd);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.body.gap = Some(SpecGap::Md);
                slots.body.padding = Some(SpecPadding::GapMd);
                slots.body.type_role = Some(SpecTypeRole::Caption);
                slots.footer.gap = Some(SpecGap::Sm);
                slots.footer.padding = Some(SpecPadding::GapMd);
            }
        }
        match props.padding {
            Padding::Auto => {
            }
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
        slots
    }
}

pub mod carousel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub controls: SpecSlot,
        pub position: SpecSlot,
        pub viewport: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.controls.wrap = Some(true);
        slots.controls.align = Some(SpecAlign::Center);
        slots.controls.justify = Some(SpecJustify::Between);
        slots.position.text = Some(SpecText::Foreground);
        slots.position.weight = Some(SpecWeight::Regular);
        slots.position.numeric = Some(SpecNumeric::Tabular);
        slots.viewport.radius = Some(SpecRadius::Md);
        slots.viewport.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.controls.gap = Some(SpecGap::Md);
                slots.controls.space_before = Some(SpecGap::Md);
                slots.position.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.controls.gap = Some(SpecGap::Sm);
                slots.controls.space_before = Some(SpecGap::Sm);
                slots.position.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.controls.gap = Some(SpecGap::Sm);
                slots.controls.space_before = Some(SpecGap::Sm);
                slots.position.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.controls.gap = Some(SpecGap::Lg);
                slots.controls.space_before = Some(SpecGap::Lg);
                slots.position.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xs => {
                slots.controls.gap = Some(SpecGap::Sm);
                slots.controls.space_before = Some(SpecGap::Sm);
                slots.position.type_role = Some(SpecTypeRole::Caption);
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
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.r#box.radius = Some(SpecRadius::Sm);
        slots.r#box.surface = Some(SpecSurface::Base);
        slots.r#box.border = Some(SpecBorder::ControlEdge);
        slots.root.shrink = Some(false);
        match props.size {
            Size::Lg => {
                slots.root.square = Some(SpecBox::ControlLg);
                slots.r#box.square = Some(SpecBox::ControlSm);
            }
            Size::Md => {
                slots.root.square = Some(SpecBox::ControlMd);
                slots.r#box.square = Some(SpecBox::IconLg);
            }
            Size::Sm => {
                slots.root.square = Some(SpecBox::ControlSm);
                slots.r#box.square = Some(SpecBox::IconMd);
            }
            Size::Xl => {
                slots.root.square = Some(SpecBox::ControlXl);
                slots.r#box.square = Some(SpecBox::ControlMd);
            }
            Size::Xs => {
                slots.root.square = Some(SpecBox::ControlXs);
                slots.r#box.square = Some(SpecBox::IconSm);
            }
        }
        slots
    }
}

pub mod code_block {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub code: SpecSlot,
        pub gutter: SpecSlot,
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub flush: Flush,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.code.text = Some(SpecText::Foreground);
        slots.code.type_role = Some(SpecTypeRole::Code);
        slots.code.family = Some(SpecFamily::Code);
        slots.gutter.type_role = Some(SpecTypeRole::Code);
        slots.gutter.family = Some(SpecFamily::Code);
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
        match props.size {
            Size::Lg => {
                slots.toolbar.padding_x = Some(SpecPadding::Lg);
                slots.pre.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.toolbar.padding_x = Some(SpecPadding::Sm);
                slots.toolbar.padding_y = Some(SpecPadding::GapMd);
                slots.language.type_role = Some(SpecTypeRole::Caption);
                slots.pre.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.toolbar.padding_x = Some(SpecPadding::Lg);
                slots.toolbar.padding_y = Some(SpecPadding::Md);
                slots.language.type_role = Some(SpecTypeRole::Heading);
                slots.language.weight = Some(SpecWeight::Regular);
                slots.pre.padding = Some(SpecPadding::Lg);
                slots.gutter.type_role = Some(SpecTypeRole::Heading);
                slots.gutter.weight = Some(SpecWeight::Regular);
                slots.gutter.tracking = Some(SpecTracking::Normal);
                slots.gutter.leading = Some(SpecLeading::Normal);
                slots.code.type_role = Some(SpecTypeRole::Heading);
                slots.code.weight = Some(SpecWeight::Regular);
                slots.code.tracking = Some(SpecTracking::Normal);
                slots.code.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.toolbar.gap = Some(SpecGap::Sm);
                slots.toolbar.padding_x = Some(SpecPadding::Sm);
                slots.toolbar.padding_y = Some(SpecPadding::GapSm);
                slots.language.type_role = Some(SpecTypeRole::Caption);
                slots.pre.padding = Some(SpecPadding::Sm);
                slots.gutter.type_role = Some(SpecTypeRole::Caption);
                slots.code.type_role = Some(SpecTypeRole::Caption);
            }
        }
        match props.flush {
            Flush::False => {
            }
            Flush::True => {
                slots.root.radius = Some(SpecRadius::None);
                slots.root.border = Some(SpecBorder::None);
                slots.pre.padding = Some(SpecPadding::None);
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

pub mod countdown {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Body);
        slots.root.align = Some(SpecAlign::Baseline);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.text = Some(SpecText::Foreground);
        slots.value.type_role = Some(SpecTypeRole::Title);
        slots.value.weight = Some(SpecWeight::Medium);
        slots.value.family = Some(SpecFamily::Code);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.value.type_role = Some(SpecTypeRole::Display);
            }
            Size::Xs => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Body);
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
        Xl,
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
            Size::Xl => {
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.term.type_role = Some(SpecTypeRole::Body);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Flush,
        #[default]
        Framed,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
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
        slots.trigger.border = Some(SpecBorder::None);
        match props.size {
            Size::Lg => {
                slots.trigger.padding_x = Some(SpecPadding::Md);
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
                slots.trigger.type_role = Some(SpecTypeRole::Label);
                slots.trigger.leading = Some(SpecLeading::Tight);
            }
            Size::Md => {
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.trigger.leading = Some(SpecLeading::Tight);
            }
            Size::Sm => {
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.trigger.leading = Some(SpecLeading::Tight);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.content.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
                slots.trigger.type_role = Some(SpecTypeRole::Heading);
                slots.trigger.leading = Some(SpecLeading::Tight);
                slots.content.padding = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.trigger.padding_x = Some(SpecPadding::GapMd);
                slots.trigger.min_height = Some(SpecMinHeight::Control2xs);
                slots.trigger.type_role = Some(SpecTypeRole::Caption);
                slots.trigger.leading = Some(SpecLeading::Tight);
                slots.content.padding = Some(SpecPadding::GapMd);
                slots.content.type_role = Some(SpecTypeRole::Caption);
            }
        }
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
        if props.size == Size::Xs && props.variant == Variant::Flush {
            slots.trigger.min_height = Some(SpecMinHeight::RowXs);
        }
        if props.size == Size::Lg && props.variant == Variant::Flush {
            slots.trigger.min_height = Some(SpecMinHeight::RowMd);
        }
        if props.size == Size::Xl && props.variant == Variant::Flush {
            slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub labelled: Labelled,
        pub orientation: Orientation,
        pub size: Size,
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
        match props.orientation {
            Orientation::Horizontal => {
                slots.root.width_full = Some(true);
            }
            Orientation::Vertical => {
                slots.root.width_hairline = Some(true);
            }
        }
        match props.labelled {
            Labelled::False => {
                slots.root.surface = Some(SpecSurface::Muted);
            }
            Labelled::True => {
                slots.root.direction = Some(SpecDirection::Row);
                slots.root.align = Some(SpecAlign::Center);
            }
        }
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Label);
                slots.label.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Sm);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.label.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        if props.labelled == Labelled::False && props.orientation == Orientation::Horizontal {
            slots.root.thickness = Some(SpecThickness::Hairline);
        }
        slots
    }
}

pub mod drawer {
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
        slots.root.gap = Some(SpecGap::Lg);
        slots.root.padding = Some(SpecPadding::Lg);
        slots.root.radius = Some(SpecRadius::None);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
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
        Xl,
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
            Size::Xl => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.item.type_role = Some(SpecTypeRole::Body);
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
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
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
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::SectionGap);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::SectionGap);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        match props.bordered {
            Bordered::False => {
                slots.root.border = Some(SpecBorder::Transparent);
            }
            Bordered::True => {
                slots.root.border = Some(SpecBorder::Muted);
                slots.root.border_style = Some(SpecBorderStyle::Dashed);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub layout: Layout,
        pub size: Size,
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
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.label.weight = Some(SpecWeight::Medium);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.help.type_role = Some(SpecTypeRole::Caption);
                slots.error.type_role = Some(SpecTypeRole::Caption);
                slots.error.weight = Some(SpecWeight::Medium);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.help.type_role = Some(SpecTypeRole::Body);
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.error.weight = Some(SpecWeight::Medium);
            }
            Size::Xs => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.help.type_role = Some(SpecTypeRole::Caption);
                slots.error.type_role = Some(SpecTypeRole::Caption);
                slots.error.weight = Some(SpecWeight::Medium);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.legend.text = Some(SpecText::Foreground);
        slots.legend.type_role = Some(SpecTypeRole::Label);
        slots.root.gap = Some(SpecGap::LayoutSm);
        slots.root.padding = Some(SpecPadding::None);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.border = Some(SpecBorder::None);
        match props.size {
            Size::Lg => {
                slots.legend.type_role = Some(SpecTypeRole::Body);
                slots.legend.weight = Some(SpecWeight::Medium);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Lg);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.legend.type_role = Some(SpecTypeRole::Body);
                slots.legend.weight = Some(SpecWeight::Medium);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.legend.type_role = Some(SpecTypeRole::Caption);
                slots.legend.weight = Some(SpecWeight::Medium);
            }
        }
        slots
    }
}

pub mod form {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub bar: SpecSlot,
        pub error: SpecSlot,
        pub root: SpecSlot,
        pub saved: SpecSlot,
        pub status: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.bar.wrap = Some(true);
        slots.bar.align = Some(SpecAlign::Center);
        slots.bar.justify = Some(SpecJustify::Between);
        slots.bar.gap = Some(SpecGap::Md);
        slots.bar.padding_x = Some(SpecPadding::Md);
        slots.bar.padding_y = Some(SpecPadding::Sm);
        slots.bar.radius = Some(SpecRadius::Md);
        slots.bar.surface = Some(SpecSurface::Sunken);
        slots.bar.border = Some(SpecBorder::Muted);
        slots.error.text = Some(SpecText::Danger);
        slots.error.type_role = Some(SpecTypeRole::Caption);
        slots.root.gap = Some(SpecGap::LayoutMd);
        slots.saved.align = Some(SpecAlign::Center);
        slots.saved.gap = Some(SpecGap::GlyphCaption);
        slots.saved.padding_x = Some(SpecPadding::Sm);
        slots.saved.radius = Some(SpecRadius::Sm);
        slots.saved.type_role = Some(SpecTypeRole::Caption);
        slots.saved.weight = Some(SpecWeight::Medium);
        slots.saved.family = Some(SpecFamily::Code);
        slots.status.text = Some(SpecText::InkMuted);
        slots.status.type_role = Some(SpecTypeRole::Caption);
        slots.status.family = Some(SpecFamily::Code);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutLg);
                slots.bar.padding_x = Some(SpecPadding::Lg);
                slots.bar.padding_y = Some(SpecPadding::Md);
                slots.status.type_role = Some(SpecTypeRole::Label);
                slots.saved.gap = Some(SpecGap::GlyphLabel);
                slots.saved.type_role = Some(SpecTypeRole::Label);
                slots.error.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.bar.padding_x = Some(SpecPadding::Sm);
                slots.bar.padding_y = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutLg);
                slots.bar.padding_x = Some(SpecPadding::Lg);
                slots.bar.padding_y = Some(SpecPadding::Md);
                slots.status.type_role = Some(SpecTypeRole::Body);
                slots.saved.gap = Some(SpecGap::GlyphLabel);
                slots.saved.type_role = Some(SpecTypeRole::Body);
                slots.error.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.bar.padding_x = Some(SpecPadding::Sm);
                slots.bar.padding_y = Some(SpecPadding::GapMd);
            }
        }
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
        Xl,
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
            Size::Xl => {
                slots.root.square = Some(SpecBox::IconXl);
            }
            Size::Xs => {
                slots.root.square = Some(SpecBox::GlyphCaption);
            }
        }
        slots
    }
}

pub mod inline_edit {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub error: SpecSlot,
        pub label: SpecSlot,
        pub readout: SpecSlot,
        pub root: SpecSlot,
        pub status: SpecSlot,
        pub suffix: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Layout {
        Row,
        #[default]
        Stacked,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Presentation {
        Field,
        Input,
        #[default]
        Text,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub layout: Layout,
        pub presentation: Presentation,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.error.text = Some(SpecText::Danger);
        slots.error.type_role = Some(SpecTypeRole::Caption);
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.readout.align = Some(SpecAlign::Center);
        slots.readout.justify = Some(SpecJustify::Between);
        slots.readout.gap = Some(SpecGap::Md);
        slots.readout.padding_y = Some(SpecPadding::GapSm);
        slots.readout.min_height = Some(SpecMinHeight::ControlMd);
        slots.readout.min_width = Some(SpecMinWidth::Zero);
        slots.readout.radius = Some(SpecRadius::Md);
        slots.readout.type_role = Some(SpecTypeRole::Body);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.status.text = Some(SpecText::InkMuted);
        slots.status.type_role = Some(SpecTypeRole::Caption);
        slots.suffix.text = Some(SpecText::InkMuted);
        slots.suffix.type_role = Some(SpecTypeRole::Caption);
        slots.suffix.family = Some(SpecFamily::Code);
        slots.value.min_width = Some(SpecMinWidth::Zero);
        slots.value.type_role = Some(SpecTypeRole::Body);
        match props.size {
            Size::Lg => {
                slots.label.type_role = Some(SpecTypeRole::Label);
                slots.label.weight = Some(SpecWeight::Regular);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
                slots.suffix.type_role = Some(SpecTypeRole::Label);
                slots.suffix.weight = Some(SpecWeight::Regular);
                slots.status.type_role = Some(SpecTypeRole::Label);
                slots.status.weight = Some(SpecWeight::Regular);
                slots.error.type_role = Some(SpecTypeRole::Label);
                slots.error.weight = Some(SpecWeight::Regular);
                slots.readout.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.value.type_role = Some(SpecTypeRole::Label);
                slots.value.weight = Some(SpecWeight::Regular);
                slots.readout.padding_y = Some(SpecPadding::None);
                slots.readout.min_height = Some(SpecMinHeight::ControlSm);
                slots.readout.type_role = Some(SpecTypeRole::Label);
                slots.readout.weight = Some(SpecWeight::Regular);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.suffix.type_role = Some(SpecTypeRole::Body);
                slots.status.type_role = Some(SpecTypeRole::Body);
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.value.type_role = Some(SpecTypeRole::Heading);
                slots.value.weight = Some(SpecWeight::Regular);
                slots.readout.min_height = Some(SpecMinHeight::ControlXl);
                slots.readout.type_role = Some(SpecTypeRole::Heading);
                slots.readout.weight = Some(SpecWeight::Regular);
            }
            Size::Xs => {
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.readout.padding_y = Some(SpecPadding::None);
                slots.readout.min_height = Some(SpecMinHeight::ControlXs);
                slots.readout.type_role = Some(SpecTypeRole::Caption);
            }
        }
        match props.presentation {
            Presentation::Field => {
                slots.label.weight = Some(SpecWeight::Medium);
            }
            Presentation::Input => {
            }
            Presentation::Text => {
                slots.value.weight = Some(SpecWeight::Medium);
            }
        }
        match props.layout {
            Layout::Row => {
            }
            Layout::Stacked => {
            }
        }
        if props.layout == Layout::Row && props.presentation == Presentation::Field {
            slots.label.text = Some(SpecText::Foreground);
            slots.label.type_role = Some(SpecTypeRole::Label);
            slots.label.weight = Some(SpecWeight::Medium);
        }
        if props.layout == Layout::Row && props.presentation == Presentation::Field && props.size == Size::Xs {
            slots.label.type_role = Some(SpecTypeRole::Caption);
            slots.label.weight = Some(SpecWeight::Medium);
        }
        if props.layout == Layout::Row && props.presentation == Presentation::Field && props.size == Size::Lg {
            slots.label.type_role = Some(SpecTypeRole::Body);
            slots.label.weight = Some(SpecWeight::Medium);
        }
        if props.layout == Layout::Row && props.presentation == Presentation::Field && props.size == Size::Xl {
            slots.label.type_role = Some(SpecTypeRole::Body);
            slots.label.weight = Some(SpecWeight::Medium);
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
        match props.flush {
            Flush::False => {
            }
            Flush::True => {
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
        Xl,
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
            Size::Xl => {
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod kbd {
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
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.align = Some(SpecAlign::Center);
        slots.root.justify = Some(SpecJustify::Center);
        slots.root.radius = Some(SpecRadius::Sm);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        slots.root.family = Some(SpecFamily::Code);
        match props.size {
            Size::Lg => {
                slots.root.height = Some(SpecMinHeight::ControlSm);
            }
            Size::Md => {
                slots.root.height = Some(SpecMinHeight::ControlXs);
            }
            Size::Sm => {
                slots.root.height = Some(SpecMinHeight::Control2xs);
            }
            Size::Xl => {
                slots.root.height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.root.height = Some(SpecMinHeight::Control3xs);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.root.weight = Some(SpecWeight::Medium);
            }
            Size::Md => {
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.root.weight = Some(SpecWeight::Medium);
            }
            Size::Xs => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.root.weight = Some(SpecWeight::Medium);
            }
        }
        slots
    }
}

pub mod link {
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
        slots
    }
}

pub mod meter {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub track: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.text = Some(SpecText::Foreground);
        slots.label.type_role = Some(SpecTypeRole::Label);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.track.width_full = Some(true);
        slots.track.thickness = Some(SpecThickness::GapMd);
        slots.track.radius = Some(SpecRadius::Full);
        slots.track.surface = Some(SpecSurface::Muted);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        slots.value.text = Some(SpecText::InkMuted);
        slots.value.type_role = Some(SpecTypeRole::Label);
        slots.value.weight = Some(SpecWeight::Regular);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.value.type_role = Some(SpecTypeRole::Body);
                slots.track.thickness = Some(SpecThickness::BarLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.track.thickness = Some(SpecThickness::BarSm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.value.type_role = Some(SpecTypeRole::Body);
                slots.track.thickness = Some(SpecThickness::BarXl);
            }
            Size::Xs => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.label.weight = Some(SpecWeight::Medium);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.track.thickness = Some(SpecThickness::BarXs);
            }
        }
        slots
    }
}

pub mod navbar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub brand: SpecSlot,
        pub compact: SpecSlot,
        pub link: SpecSlot,
        pub links: SpecSlot,
        pub panel: SpecSlot,
        pub panel_link: SpecSlot,
        pub panel_links: SpecSlot,
        pub product: SpecSlot,
        pub rail: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.brand.direction = Some(SpecDirection::Row);
        slots.brand.align = Some(SpecAlign::Center);
        slots.compact.align = Some(SpecAlign::Center);
        slots.compact.justify = Some(SpecJustify::Between);
        slots.compact.width_full = Some(true);
        slots.compact.grow = Some(true);
        slots.link.align = Some(SpecAlign::Center);
        slots.link.text = Some(SpecText::InkMuted);
        slots.link.weight = Some(SpecWeight::Medium);
        slots.links.direction = Some(SpecDirection::Row);
        slots.links.wrap = Some(true);
        slots.links.align = Some(SpecAlign::Stretch);
        slots.links.gap = Some(SpecGap::Sm);
        slots.links.min_width = Some(SpecMinWidth::Zero);
        slots.panel.direction = Some(SpecDirection::Column);
        slots.panel.width_full = Some(true);
        slots.panel_link.direction = Some(SpecDirection::Row);
        slots.panel_link.align = Some(SpecAlign::Center);
        slots.panel_link.justify = Some(SpecJustify::Start);
        slots.panel_link.width_full = Some(true);
        slots.panel_link.text = Some(SpecText::InkMuted);
        slots.panel_link.weight = Some(SpecWeight::Medium);
        slots.panel_links.direction = Some(SpecDirection::Column);
        slots.panel_links.gap = Some(SpecGap::Sm);
        slots.product.min_width = Some(SpecMinWidth::Zero);
        slots.product.text = Some(SpecText::Foreground);
        slots.product.weight = Some(SpecWeight::Medium);
        slots.product.truncate = Some(true);
        slots.rail.wrap = Some(true);
        slots.rail.align = Some(SpecAlign::Center);
        slots.rail.width_full = Some(true);
        slots.rail.grow = Some(true);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.rail.gap = Some(SpecGap::Lg);
                slots.rail.padding_x = Some(SpecPadding::Lg);
                slots.rail.min_height = Some(SpecMinHeight::ControlXl);
                slots.compact.gap = Some(SpecGap::Md);
                slots.compact.padding_x = Some(SpecPadding::Lg);
                slots.compact.min_height = Some(SpecMinHeight::ControlXl);
                slots.brand.gap = Some(SpecGap::Md);
                slots.product.type_role = Some(SpecTypeRole::Body);
                slots.link.padding_x = Some(SpecPadding::Lg);
                slots.link.min_height = Some(SpecMinHeight::ControlXl);
                slots.link.type_role = Some(SpecTypeRole::Body);
                slots.link.leading = Some(SpecLeading::Tight);
                slots.actions.gap = Some(SpecGap::Md);
                slots.panel.gap = Some(SpecGap::Md);
                slots.panel.padding_x = Some(SpecPadding::Md);
                slots.panel.padding_y = Some(SpecPadding::Md);
                slots.panel_link.padding_x = Some(SpecPadding::Lg);
                slots.panel_link.min_height = Some(SpecMinHeight::ControlLg);
                slots.panel_link.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.rail.gap = Some(SpecGap::Lg);
                slots.rail.padding_x = Some(SpecPadding::Md);
                slots.rail.min_height = Some(SpecMinHeight::ControlLg);
                slots.compact.gap = Some(SpecGap::Md);
                slots.compact.padding_x = Some(SpecPadding::Md);
                slots.compact.min_height = Some(SpecMinHeight::ControlLg);
                slots.brand.gap = Some(SpecGap::Md);
                slots.product.type_role = Some(SpecTypeRole::Label);
                slots.link.padding_x = Some(SpecPadding::Md);
                slots.link.min_height = Some(SpecMinHeight::ControlLg);
                slots.link.type_role = Some(SpecTypeRole::Body);
                slots.link.leading = Some(SpecLeading::Tight);
                slots.actions.gap = Some(SpecGap::Md);
                slots.panel.gap = Some(SpecGap::Md);
                slots.panel.padding_x = Some(SpecPadding::Md);
                slots.panel.padding_y = Some(SpecPadding::Md);
                slots.panel_link.padding_x = Some(SpecPadding::Md);
                slots.panel_link.min_height = Some(SpecMinHeight::ControlMd);
                slots.panel_link.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.rail.gap = Some(SpecGap::Md);
                slots.rail.padding_x = Some(SpecPadding::Sm);
                slots.rail.min_height = Some(SpecMinHeight::ControlMd);
                slots.compact.gap = Some(SpecGap::Sm);
                slots.compact.padding_x = Some(SpecPadding::Sm);
                slots.compact.min_height = Some(SpecMinHeight::ControlMd);
                slots.brand.gap = Some(SpecGap::Sm);
                slots.product.type_role = Some(SpecTypeRole::Caption);
                slots.link.padding_x = Some(SpecPadding::Sm);
                slots.link.min_height = Some(SpecMinHeight::ControlMd);
                slots.link.type_role = Some(SpecTypeRole::Label);
                slots.link.leading = Some(SpecLeading::Tight);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.panel.gap = Some(SpecGap::Sm);
                slots.panel.padding_x = Some(SpecPadding::Sm);
                slots.panel.padding_y = Some(SpecPadding::Sm);
                slots.panel_link.padding_x = Some(SpecPadding::Sm);
                slots.panel_link.min_height = Some(SpecMinHeight::ControlSm);
                slots.panel_link.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xl => {
                slots.rail.gap = Some(SpecGap::Lg);
                slots.rail.padding_x = Some(SpecPadding::Lg);
                slots.rail.min_height = Some(SpecMinHeight::Control2xl);
                slots.compact.gap = Some(SpecGap::Lg);
                slots.compact.padding_x = Some(SpecPadding::Lg);
                slots.compact.min_height = Some(SpecMinHeight::Control2xl);
                slots.brand.gap = Some(SpecGap::Lg);
                slots.product.type_role = Some(SpecTypeRole::Heading);
                slots.product.weight = Some(SpecWeight::Medium);
                slots.product.tracking = Some(SpecTracking::Normal);
                slots.product.leading = Some(SpecLeading::Normal);
                slots.link.padding_x = Some(SpecPadding::Lg);
                slots.link.min_height = Some(SpecMinHeight::Control2xl);
                slots.link.type_role = Some(SpecTypeRole::Heading);
                slots.link.weight = Some(SpecWeight::Medium);
                slots.link.tracking = Some(SpecTracking::Normal);
                slots.link.leading = Some(SpecLeading::Tight);
                slots.actions.gap = Some(SpecGap::Lg);
                slots.panel.gap = Some(SpecGap::Lg);
                slots.panel.padding_x = Some(SpecPadding::Lg);
                slots.panel.padding_y = Some(SpecPadding::Lg);
                slots.panel_link.padding_x = Some(SpecPadding::Lg);
                slots.panel_link.min_height = Some(SpecMinHeight::ControlXl);
                slots.panel_link.type_role = Some(SpecTypeRole::Heading);
                slots.panel_link.weight = Some(SpecWeight::Medium);
                slots.panel_link.tracking = Some(SpecTracking::Normal);
                slots.panel_link.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.rail.gap = Some(SpecGap::Md);
                slots.rail.padding_x = Some(SpecPadding::Sm);
                slots.rail.min_height = Some(SpecMinHeight::ControlSm);
                slots.compact.gap = Some(SpecGap::Sm);
                slots.compact.padding_x = Some(SpecPadding::Sm);
                slots.compact.min_height = Some(SpecMinHeight::ControlSm);
                slots.brand.gap = Some(SpecGap::Sm);
                slots.product.type_role = Some(SpecTypeRole::Caption);
                slots.link.padding_x = Some(SpecPadding::GapMd);
                slots.link.min_height = Some(SpecMinHeight::ControlSm);
                slots.link.type_role = Some(SpecTypeRole::Caption);
                slots.link.leading = Some(SpecLeading::Tight);
                slots.actions.gap = Some(SpecGap::Sm);
                slots.panel.gap = Some(SpecGap::Sm);
                slots.panel.padding_x = Some(SpecPadding::Sm);
                slots.panel.padding_y = Some(SpecPadding::Sm);
                slots.panel_link.padding_x = Some(SpecPadding::GapMd);
                slots.panel_link.min_height = Some(SpecMinHeight::ControlXs);
                slots.panel_link.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod navigation_menu {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub control: SpecSlot,
        pub description: SpecSlot,
        pub link: SpecSlot,
        pub links: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.control.align = Some(SpecAlign::Center);
        slots.control.padding_x = Some(SpecPadding::Md);
        slots.control.height = Some(SpecMinHeight::ControlMd);
        slots.control.text = Some(SpecText::Foreground);
        slots.control.type_role = Some(SpecTypeRole::Label);
        slots.control.leading = Some(SpecLeading::Tight);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.link.padding = Some(SpecPadding::Sm);
        slots.link.text = Some(SpecText::Foreground);
        slots.link.type_role = Some(SpecTypeRole::Body);
        slots.links.gap = Some(SpecGap::Sm);
        match props.size {
            Size::Lg => {
                slots.control.padding_x = Some(SpecPadding::Lg);
                slots.control.height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.control.padding_x = Some(SpecPadding::Sm);
                slots.control.height = Some(SpecMinHeight::ControlSm);
                slots.control.type_role = Some(SpecTypeRole::Caption);
                slots.control.weight = Some(SpecWeight::Medium);
                slots.control.leading = Some(SpecLeading::Tight);
                slots.link.padding = Some(SpecPadding::GapMd);
                slots.link.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.control.padding_x = Some(SpecPadding::Lg);
                slots.control.height = Some(SpecMinHeight::ControlXl);
                slots.link.padding = Some(SpecPadding::Md);
            }
            Size::Xs => {
                slots.control.padding_x = Some(SpecPadding::GapMd);
                slots.control.height = Some(SpecMinHeight::ControlXs);
                slots.control.type_role = Some(SpecTypeRole::Caption);
                slots.control.weight = Some(SpecWeight::Medium);
                slots.control.leading = Some(SpecLeading::Tight);
                slots.link.padding = Some(SpecPadding::GapMd);
                slots.link.type_role = Some(SpecTypeRole::Label);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.copy.direction = Some(SpecDirection::Column);
        slots.copy.gap = Some(SpecGap::Sm);
        slots.copy.min_width = Some(SpecMinWidth::Zero);
        slots.copy.grow = Some(true);
        slots.dismiss.shrink = Some(false);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Start);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::Transparent);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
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

pub mod pagination {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub list: SpecSlot,
        pub page: SpecSlot,
        pub root: SpecSlot,
        pub status: SpecSlot,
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
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.list.align = Some(SpecAlign::Center);
        slots.list.gap = Some(SpecGap::Sm);
        slots.page.align = Some(SpecAlign::Center);
        slots.page.justify = Some(SpecJustify::Center);
        slots.page.padding_x = Some(SpecPadding::Sm);
        slots.page.height = Some(SpecMinHeight::ControlSm);
        slots.page.radius = Some(SpecRadius::Md);
        slots.page.border = Some(SpecBorder::ControlEdge);
        slots.page.type_role = Some(SpecTypeRole::Label);
        slots.page.weight = Some(SpecWeight::Regular);
        slots.root.text = Some(SpecText::Foreground);
        slots.status.text = Some(SpecText::Foreground);
        slots.status.type_role = Some(SpecTypeRole::Body);
        match props.size {
            Size::TwoXl => {
                slots.page.padding_x = Some(SpecPadding::Md);
                slots.page.height = Some(SpecMinHeight::Control2xl);
                slots.page.type_role = Some(SpecTypeRole::Body);
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::TwoXs => {
                slots.page.padding_x = Some(SpecPadding::GapSm);
                slots.page.height = Some(SpecMinHeight::Control2xs);
                slots.page.type_role = Some(SpecTypeRole::Caption);
                slots.status.type_role = Some(SpecTypeRole::Caption);
            }
            Size::ThreeXs => {
                slots.page.padding_x = Some(SpecPadding::GapSm);
                slots.page.height = Some(SpecMinHeight::Control3xs);
                slots.page.type_role = Some(SpecTypeRole::Caption);
                slots.status.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Lg => {
                slots.page.padding_x = Some(SpecPadding::Md);
                slots.page.height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.page.padding_x = Some(SpecPadding::Sm);
                slots.page.height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
            }
            Size::Xl => {
                slots.page.padding_x = Some(SpecPadding::Md);
                slots.page.height = Some(SpecMinHeight::ControlXl);
                slots.page.type_role = Some(SpecTypeRole::Body);
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.page.padding_x = Some(SpecPadding::GapMd);
                slots.page.height = Some(SpecMinHeight::ControlXs);
                slots.page.type_role = Some(SpecTypeRole::Caption);
                slots.status.type_role = Some(SpecTypeRole::Caption);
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.padding = Some(SpecPadding::Md);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        match props.size {
            Size::Lg => {
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.root.padding = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod progress {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub track: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.text = Some(SpecText::Foreground);
        slots.label.type_role = Some(SpecTypeRole::Label);
        slots.label.weight = Some(SpecWeight::Regular);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.width_full = Some(true);
        slots.track.width_full = Some(true);
        slots.track.thickness = Some(SpecThickness::GapMd);
        slots.track.radius = Some(SpecRadius::Full);
        slots.track.surface = Some(SpecSurface::Muted);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        slots.value.text = Some(SpecText::Foreground);
        slots.value.type_role = Some(SpecTypeRole::Label);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.value.type_role = Some(SpecTypeRole::Body);
                slots.value.weight = Some(SpecWeight::Medium);
                slots.track.thickness = Some(SpecThickness::BarLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.value.weight = Some(SpecWeight::Medium);
                slots.track.thickness = Some(SpecThickness::BarSm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.value.type_role = Some(SpecTypeRole::Body);
                slots.value.weight = Some(SpecWeight::Medium);
                slots.track.thickness = Some(SpecThickness::BarXl);
            }
            Size::Xs => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.value.weight = Some(SpecWeight::Medium);
                slots.track.thickness = Some(SpecThickness::BarXs);
            }
        }
        slots
    }
}

pub mod radial_content {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.description.truncate = Some(true);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.text_align = Some(SpecTextAlign::Center);
        slots.title.text = Some(SpecText::InkMuted);
        slots.title.type_role = Some(SpecTypeRole::Caption);
        slots.title.truncate = Some(true);
        slots.value.type_role = Some(SpecTypeRole::Heading);
        slots.value.weight = Some(SpecWeight::Medium);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        slots.value.truncate = Some(true);
        match props.size {
            Size::Lg => {
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Regular);
                slots.value.type_role = Some(SpecTypeRole::Title);
                slots.value.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::None);
                slots.value.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.value.type_role = Some(SpecTypeRole::Display);
                slots.value.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::None);
                slots.value.type_role = Some(SpecTypeRole::Label);
            }
        }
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
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Variant {
        Cards,
        #[default]
        List,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
        pub variant: Variant,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.r#box.radius = Some(SpecRadius::Full);
        slots.r#box.surface = Some(SpecSurface::Base);
        slots.r#box.border = Some(SpecBorder::ControlEdge);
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
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.list.gap = Some(SpecGap::Md);
                slots.option.gap = Some(SpecGap::Md);
                slots.option.type_role = Some(SpecTypeRole::Body);
                slots.choice.square = Some(SpecBox::ControlLg);
                slots.r#box.square = Some(SpecBox::ControlSm);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.option.gap = Some(SpecGap::Md);
                slots.option.type_role = Some(SpecTypeRole::Body);
                slots.choice.square = Some(SpecBox::ControlMd);
                slots.r#box.square = Some(SpecBox::IconLg);
                slots.description.type_role = Some(SpecTypeRole::Label);
                slots.description.weight = Some(SpecWeight::Regular);
            }
            Size::Sm => {
                slots.choice.square = Some(SpecBox::ControlSm);
                slots.r#box.square = Some(SpecBox::IconMd);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.list.gap = Some(SpecGap::Lg);
                slots.option.gap = Some(SpecGap::Lg);
                slots.option.type_role = Some(SpecTypeRole::Body);
                slots.choice.square = Some(SpecBox::ControlXl);
                slots.r#box.square = Some(SpecBox::ControlMd);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.option.type_role = Some(SpecTypeRole::Caption);
                slots.choice.square = Some(SpecBox::ControlXs);
                slots.r#box.square = Some(SpecBox::IconSm);
            }
        }
        if props.size == Size::Xs && props.variant == Variant::Cards {
            slots.option.padding = Some(SpecPadding::Sm);
            slots.label.type_role = Some(SpecTypeRole::Label);
        }
        if props.size == Size::Lg && props.variant == Variant::Cards {
            slots.option.padding = Some(SpecPadding::Lg);
        }
        if props.size == Size::Xl && props.variant == Variant::Cards {
            slots.option.padding = Some(SpecPadding::Lg);
        }
        slots
    }
}

pub mod rating {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub icon: SpecSlot,
        pub list: SpecSlot,
        pub mark: SpecSlot,
        pub output: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.icon.square = Some(SpecBox::IconMd);
        slots.list.wrap = Some(true);
        slots.list.align = Some(SpecAlign::Center);
        slots.list.gap = Some(SpecGap::Sm);
        slots.mark.align = Some(SpecAlign::Center);
        slots.mark.justify = Some(SpecJustify::Center);
        slots.mark.square = Some(SpecBox::ControlSm);
        slots.output.text = Some(SpecText::InkMuted);
        slots.output.type_role = Some(SpecTypeRole::Label);
        slots.output.weight = Some(SpecWeight::Regular);
        slots.output.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.mark.square = Some(SpecBox::ControlMd);
                slots.icon.square = Some(SpecBox::IconLg);
                slots.output.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.mark.square = Some(SpecBox::ControlXs);
                slots.icon.square = Some(SpecBox::IconMd);
                slots.output.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.mark.square = Some(SpecBox::ControlLg);
                slots.icon.square = Some(SpecBox::IconXl);
                slots.output.type_role = Some(SpecTypeRole::Body);
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.mark.square = Some(SpecBox::Control2xs);
                slots.icon.square = Some(SpecBox::IconSm);
                slots.output.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod search_select {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub empty: SpecSlot,
        pub item: SpecSlot,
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
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.padding = Some(SpecPadding::Sm);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.description.weight = Some(SpecWeight::Regular);
        slots.description.leading = Some(SpecLeading::Snug);
        slots.empty.text = Some(SpecText::InkMuted);
        slots.empty.type_role = Some(SpecTypeRole::Label);
        slots.empty.weight = Some(SpecWeight::Regular);
        slots.empty.leading = Some(SpecLeading::Snug);
        slots.item.direction = Some(SpecDirection::Row);
        slots.item.align = Some(SpecAlign::Center);
        slots.item.justify = Some(SpecJustify::Between);
        slots.item.gap = Some(SpecGap::Md);
        slots.item.radius = Some(SpecRadius::Md);
        slots.item.text = Some(SpecText::Foreground);
        slots.item.type_role = Some(SpecTypeRole::Label);
        slots.item.weight = Some(SpecWeight::Regular);
        slots.item.leading = Some(SpecLeading::Snug);
        match props.size {
            Size::TwoXl => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::Control2xl);
                slots.empty.padding_x = Some(SpecPadding::Lg);
            }
            Size::TwoXs => {
                slots.content.padding = Some(SpecPadding::GapSm);
                slots.item.padding_x = Some(SpecPadding::GapSm);
                slots.item.min_height = Some(SpecMinHeight::Control2xs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.leading = Some(SpecLeading::Snug);
                slots.empty.padding_x = Some(SpecPadding::GapSm);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
                slots.empty.leading = Some(SpecLeading::Snug);
            }
            Size::ThreeXs => {
                slots.content.padding = Some(SpecPadding::GapSm);
                slots.item.padding_x = Some(SpecPadding::GapSm);
                slots.item.min_height = Some(SpecMinHeight::Control3xs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.leading = Some(SpecLeading::Snug);
                slots.empty.padding_x = Some(SpecPadding::GapSm);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
                slots.empty.leading = Some(SpecLeading::Snug);
            }
            Size::Lg => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlLg);
                slots.empty.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
                slots.item.padding_x = Some(SpecPadding::Md);
                slots.item.min_height = Some(SpecMinHeight::ControlMd);
                slots.empty.padding_x = Some(SpecPadding::Md);
            }
            Size::Sm => {
                slots.content.padding = Some(SpecPadding::GapSm);
                slots.item.padding_x = Some(SpecPadding::Sm);
                slots.item.min_height = Some(SpecMinHeight::ControlSm);
                slots.empty.padding_x = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.item.padding_x = Some(SpecPadding::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.empty.padding_x = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.content.padding = Some(SpecPadding::GapSm);
                slots.item.padding_x = Some(SpecPadding::GapMd);
                slots.item.min_height = Some(SpecMinHeight::ControlXs);
                slots.item.type_role = Some(SpecTypeRole::Caption);
                slots.item.leading = Some(SpecLeading::Snug);
                slots.empty.padding_x = Some(SpecPadding::GapMd);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
                slots.empty.leading = Some(SpecLeading::Snug);
            }
        }
        slots
    }
}

pub mod secret_value {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub error: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.error.text = Some(SpecText::Danger);
        slots.error.type_role = Some(SpecTypeRole::Caption);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.value.min_width = Some(SpecMinWidth::Zero);
        slots.value.type_role = Some(SpecTypeRole::Code);
        slots.value.family = Some(SpecFamily::Code);
        match props.size {
            Size::Lg => {
                slots.label.type_role = Some(SpecTypeRole::Label);
                slots.value.type_role = Some(SpecTypeRole::Body);
                slots.error.type_role = Some(SpecTypeRole::Label);
                slots.error.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.value.type_role = Some(SpecTypeRole::Heading);
                slots.value.weight = Some(SpecWeight::Regular);
                slots.error.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.value.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod section_heading {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub description: SpecSlot,
        pub group: SpecSlot,
        pub leading: SpecSlot,
        pub root: SpecSlot,
        pub text: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Rule {
        False,
        #[default]
        True,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Display,
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub rule: Rule,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.wrap = Some(true);
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.gap = Some(SpecGap::Md);
        slots.actions.shrink = Some(false);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.group.align = Some(SpecAlign::Start);
        slots.group.gap = Some(SpecGap::Md);
        slots.group.min_width = Some(SpecMinWidth::Zero);
        slots.leading.shrink = Some(false);
        slots.leading.text = Some(SpecText::InkMuted);
        slots.root.wrap = Some(true);
        slots.root.align = Some(SpecAlign::End);
        slots.root.justify = Some(SpecJustify::Between);
        slots.root.gap = Some(SpecGap::Lg);
        slots.text.direction = Some(SpecDirection::Column);
        slots.text.gap = Some(SpecGap::Sm);
        slots.title.text = Some(SpecText::Foreground);
        match props.size {
            Size::Display => {
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.description.type_role = Some(SpecTypeRole::Heading);
                slots.description.weight = Some(SpecWeight::Regular);
            }
            Size::Lg => {
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.title.leading = Some(SpecLeading::Tight);
            }
            Size::Md => {
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.leading = Some(SpecLeading::Tight);
            }
            Size::Sm => {
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.group.gap = Some(SpecGap::Lg);
                slots.text.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.description.type_role = Some(SpecTypeRole::Heading);
                slots.description.weight = Some(SpecWeight::Regular);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.group.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.title.leading = Some(SpecLeading::Tight);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        match props.rule {
            Rule::False => {
                slots.root.padding_bottom = Some(SpecPadding::None);
                slots.root.border = Some(SpecBorder::Transparent);
                slots.root.border_side = Some(SpecBorderSide::Bottom);
            }
            Rule::True => {
                slots.root.padding_bottom = Some(SpecPadding::Sm);
                slots.root.border = Some(SpecBorder::Muted);
                slots.root.border_side = Some(SpecBorderSide::Bottom);
            }
        }
        if props.rule == Rule::True && props.size == Size::Xs {
            slots.root.padding_bottom = Some(SpecPadding::GapMd);
        }
        if props.rule == Rule::True && props.size == Size::Xl {
            slots.root.padding_bottom = Some(SpecPadding::Md);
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
        slots
    }
}

pub mod skeleton {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Shape {
        Circle,
        Rectangle,
        #[default]
        Text,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub shape: Shape,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        match props.shape {
            Shape::Circle => {
                slots.root.radius = Some(SpecRadius::Full);
                slots.root.surface = Some(SpecSurface::Muted);
            }
            Shape::Rectangle => {
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.width_full = Some(true);
                slots.root.radius = Some(SpecRadius::Md);
                slots.root.surface = Some(SpecSurface::Muted);
            }
            Shape::Text => {
                slots.root.width_full = Some(true);
                slots.root.height = Some(SpecMinHeight::Control3xs);
                slots.root.radius = Some(SpecRadius::Md);
                slots.root.surface = Some(SpecSurface::Muted);
            }
        }
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        if props.shape == Shape::Rectangle && props.size == Size::Xs {
            slots.root.min_height = Some(SpecMinHeight::ControlSm);
        }
        if props.shape == Shape::Rectangle && props.size == Size::Sm {
            slots.root.min_height = Some(SpecMinHeight::ControlMd);
        }
        if props.shape == Shape::Rectangle && props.size == Size::Lg {
            slots.root.min_height = Some(SpecMinHeight::ControlXl);
        }
        if props.shape == Shape::Rectangle && props.size == Size::Xl {
            slots.root.min_height = Some(SpecMinHeight::Control2xl);
        }
        if props.shape == Shape::Circle && props.size == Size::Xs {
            slots.root.square = Some(SpecBox::ControlXs);
        }
        if props.shape == Shape::Circle && props.size == Size::Sm {
            slots.root.square = Some(SpecBox::ControlSm);
        }
        if props.shape == Shape::Circle && props.size == Size::Md {
            slots.root.square = Some(SpecBox::ControlMd);
        }
        if props.shape == Shape::Circle && props.size == Size::Lg {
            slots.root.square = Some(SpecBox::ControlLg);
        }
        if props.shape == Shape::Circle && props.size == Size::Xl {
            slots.root.square = Some(SpecBox::ControlXl);
        }
        slots
    }
}

pub mod slider {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub control: SpecSlot,
        pub fill: SpecSlot,
        pub output: SpecSlot,
        pub rail: SpecSlot,
        pub thumb: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.fill.height_full = Some(true);
        slots.fill.radius = Some(SpecRadius::Full);
        slots.fill.surface = Some(SpecSurface::Primary);
        slots.output.text = Some(SpecText::InkMuted);
        slots.output.type_role = Some(SpecTypeRole::Label);
        slots.output.weight = Some(SpecWeight::Regular);
        slots.output.numeric = Some(SpecNumeric::Tabular);
        slots.rail.width_full = Some(true);
        slots.rail.radius = Some(SpecRadius::Full);
        slots.rail.surface = Some(SpecSurface::Muted);
        slots.thumb.radius = Some(SpecRadius::Full);
        slots.thumb.surface = Some(SpecSurface::Primary);
        match props.size {
            Size::Lg => {
                slots.control.height = Some(SpecMinHeight::ControlLg);
                slots.rail.thickness = Some(SpecThickness::GapLg);
                slots.thumb.square = Some(SpecBox::ControlSm);
                slots.output.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.control.height = Some(SpecMinHeight::ControlMd);
                slots.rail.thickness = Some(SpecThickness::GapLg);
                slots.thumb.square = Some(SpecBox::IconLg);
            }
            Size::Sm => {
                slots.control.height = Some(SpecMinHeight::ControlSm);
                slots.rail.thickness = Some(SpecThickness::GapMd);
                slots.thumb.square = Some(SpecBox::IconMd);
            }
            Size::Xl => {
                slots.control.height = Some(SpecMinHeight::ControlXl);
                slots.rail.thickness = Some(SpecThickness::GapLg);
                slots.thumb.square = Some(SpecBox::ControlMd);
                slots.output.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.control.height = Some(SpecMinHeight::ControlXs);
                slots.rail.thickness = Some(SpecThickness::GapSm);
                slots.thumb.square = Some(SpecBox::IconSm);
                slots.output.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod snackbar {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub mark: SpecSlot,
        pub message: SpecSlot,
        pub root: SpecSlot,
        pub visual: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.mark.align = Some(SpecAlign::Center);
        slots.mark.shrink = Some(false);
        slots.message.min_width = Some(SpecMinWidth::Zero);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.radius = Some(SpecRadius::Full);
        slots.root.surface = Some(SpecSurface::Raised);
        slots.root.border = Some(SpecBorder::Edge);
        slots.root.text = Some(SpecText::Foreground);
        slots.visual.align = Some(SpecAlign::Center);
        slots.visual.justify = Some(SpecJustify::Center);
        slots.visual.shrink = Some(false);
        slots.visual.radius = Some(SpecRadius::Full);
        slots.visual.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.padding_start = Some(SpecPadding::Lg);
                slots.root.type_role = Some(SpecTypeRole::Label);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.visual.square = Some(SpecBox::ControlMd);
                slots.visual.type_role = Some(SpecTypeRole::Label);
                slots.visual.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.padding_start = Some(SpecPadding::Md);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.visual.square = Some(SpecBox::ControlSm);
                slots.visual.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.padding_start = Some(SpecPadding::Sm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.visual.square = Some(SpecBox::ControlXs);
                slots.visual.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.root.padding_start = Some(SpecPadding::Lg);
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.visual.square = Some(SpecBox::ControlLg);
                slots.visual.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.padding_start = Some(SpecPadding::Sm);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.visual.square = Some(SpecBox::Control2xs);
                slots.visual.type_role = Some(SpecTypeRole::Caption);
            }
        }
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

pub mod statistic {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub detail: SpecSlot,
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.detail.gap = Some(SpecGap::Sm);
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Label);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.value.text = Some(SpecText::Foreground);
        slots.value.type_role = Some(SpecTypeRole::Title);
        slots.value.weight = Some(SpecWeight::Medium);
        slots.value.family = Some(SpecFamily::Code);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.label.padding_bottom = Some(SpecPadding::GapSm);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.detail.gap = Some(SpecGap::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.label.padding_bottom = Some(SpecPadding::GapSm);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.detail.gap = Some(SpecGap::Md);
                slots.value.type_role = Some(SpecTypeRole::Display);
            }
            Size::Xs => {
                slots.label.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod status_indicator {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub mark: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.min_width = Some(SpecMinWidth::Zero);
        slots.mark.square = Some(SpecBox::DotMd);
        slots.mark.shrink = Some(false);
        slots.mark.radius = Some(SpecRadius::Full);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::GlyphLabel);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Label);
        slots.root.weight = Some(SpecWeight::Regular);
        match props.size {
            Size::Lg => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.mark.square = Some(SpecBox::DotLg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.mark.square = Some(SpecBox::DotSm);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.mark.square = Some(SpecBox::DotXl);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::GlyphCaption);
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.mark.square = Some(SpecBox::DotXs);
            }
        }
        slots
    }
}

pub mod steps {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub check: SpecSlot,
        pub content: SpecSlot,
        pub current: SpecSlot,
        pub list: SpecSlot,
        pub marker: SpecSlot,
        pub root: SpecSlot,
        pub status: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.check.square = Some(SpecBox::GlyphCaption);
        slots.content.align = Some(SpecAlign::Center);
        slots.content.gap = Some(SpecGap::Sm);
        slots.current.text = Some(SpecText::Foreground);
        slots.current.weight = Some(SpecWeight::Medium);
        slots.list.direction = Some(SpecDirection::Column);
        slots.list.gap = Some(SpecGap::Md);
        slots.marker.align = Some(SpecAlign::Center);
        slots.marker.justify = Some(SpecJustify::Center);
        slots.marker.square = Some(SpecBox::ControlSm);
        slots.marker.shrink = Some(false);
        slots.marker.radius = Some(SpecRadius::Full);
        slots.marker.border = Some(SpecBorder::Muted);
        slots.marker.type_role = Some(SpecTypeRole::Label);
        slots.marker.weight = Some(SpecWeight::Regular);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.status.text = Some(SpecText::InkMuted);
        slots.status.type_role = Some(SpecTypeRole::Body);
        match props.size {
            Size::Lg => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.list.gap = Some(SpecGap::Lg);
                slots.marker.square = Some(SpecBox::ControlMd);
                slots.marker.type_role = Some(SpecTypeRole::Label);
                slots.status.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Md);
                slots.check.square = Some(SpecBox::IconMd);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.list.gap = Some(SpecGap::Md);
                slots.marker.square = Some(SpecBox::ControlXs);
                slots.marker.type_role = Some(SpecTypeRole::Caption);
                slots.status.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.list.gap = Some(SpecGap::Lg);
                slots.marker.square = Some(SpecBox::ControlLg);
                slots.marker.type_role = Some(SpecTypeRole::Body);
                slots.status.type_role = Some(SpecTypeRole::Body);
                slots.content.gap = Some(SpecGap::Md);
                slots.check.square = Some(SpecBox::IconMd);
            }
            Size::Xs => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.list.gap = Some(SpecGap::Sm);
                slots.marker.square = Some(SpecBox::Control2xs);
                slots.marker.type_role = Some(SpecTypeRole::Caption);
                slots.status.type_role = Some(SpecTypeRole::Caption);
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
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.shrink = Some(false);
        slots.root.radius = Some(SpecRadius::Full);
        match props.size {
            Size::Lg => {
                slots.root.height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.root.height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.root.height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xl => {
                slots.root.height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.root.height = Some(SpecMinHeight::ControlXs);
            }
        }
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
        match props.variant {
            Variant::Text => {
            }
            Variant::Underline => {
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::ControlEdge);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Lg);
                slots.root.padding_y = Some(SpecPadding::Lg);
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
            }
        }
        slots
    }
}

pub mod timeline {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub item: SpecSlot,
        pub marker: SpecSlot,
        pub rail: SpecSlot,
        pub root: SpecSlot,
        pub time: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.gap = Some(SpecGap::Sm);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Body);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.min_width = Some(SpecMinWidth::Zero);
        slots.marker.square = Some(SpecBox::DotXl);
        slots.marker.shrink = Some(false);
        slots.marker.radius = Some(SpecRadius::Full);
        slots.rail.type_role = Some(SpecTypeRole::Code);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.text = Some(SpecText::Foreground);
        slots.time.text = Some(SpecText::InkMuted);
        slots.time.type_role = Some(SpecTypeRole::Code);
        slots.time.family = Some(SpecFamily::Code);
        slots.time.numeric = Some(SpecNumeric::Tabular);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.item.gap = Some(SpecGap::Md);
                slots.marker.square = Some(SpecBox::IconMd);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.rail.type_role = Some(SpecTypeRole::Caption);
                slots.marker.square = Some(SpecBox::DotLg);
                slots.time.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.item.gap = Some(SpecGap::Md);
                slots.rail.type_role = Some(SpecTypeRole::Body);
                slots.marker.square = Some(SpecBox::IconLg);
                slots.time.type_role = Some(SpecTypeRole::Body);
                slots.title.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.rail.type_role = Some(SpecTypeRole::Caption);
                slots.marker.square = Some(SpecBox::DotMd);
                slots.time.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.align = Some(SpecAlign::Center);
        slots.root.padding_x = Some(SpecPadding::Sm);
        slots.root.min_height = Some(SpecMinHeight::ControlSm);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.surface = Some(SpecSurface::Overlay);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        match props.size {
            Size::Lg => {
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
            }
        }
        slots
    }
}

pub mod window_controls {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub button: SpecSlot,
        pub glyph: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.button.direction = Some(SpecDirection::Row);
        slots.button.align = Some(SpecAlign::Center);
        slots.button.justify = Some(SpecJustify::Center);
        slots.button.text = Some(SpecText::InkMuted);
        slots.glyph.shrink = Some(false);
        slots.root.direction = Some(SpecDirection::Row);
        slots.root.align = Some(SpecAlign::Stretch);
        slots.root.height_full = Some(true);
        slots.root.shrink = Some(false);
        match props.size {
            Size::Lg => {
                slots.button.min_height = Some(SpecMinHeight::ControlLg);
                slots.glyph.square = Some(SpecBox::IconLg);
            }
            Size::Md => {
                slots.button.min_height = Some(SpecMinHeight::ControlMd);
                slots.glyph.square = Some(SpecBox::IconMd);
            }
            Size::Sm => {
                slots.button.min_height = Some(SpecMinHeight::ControlSm);
                slots.glyph.square = Some(SpecBox::IconSm);
            }
            Size::Xl => {
                slots.button.min_height = Some(SpecMinHeight::ControlXl);
                slots.glyph.square = Some(SpecBox::IconLg);
            }
            Size::Xs => {
                slots.button.min_height = Some(SpecMinHeight::ControlXs);
                slots.glyph.square = Some(SpecBox::IconSm);
            }
        }
        slots
    }
}

pub mod activity_timeline {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub bar: SpecSlot,
        pub lane: SpecSlot,
        pub meta: SpecSlot,
        pub root: SpecSlot,
        pub rows: SpecSlot,
        pub title: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.align = Some(SpecAlign::Center);
        slots.action.justify = Some(SpecJustify::End);
        slots.action.gap = Some(SpecGap::Sm);
        slots.bar.thickness = Some(SpecThickness::GapSm);
        slots.lane.thickness = Some(SpecThickness::GapMd);
        slots.meta.text = Some(SpecText::InkMuted);
        slots.meta.type_role = Some(SpecTypeRole::Caption);
        slots.meta.numeric = Some(SpecNumeric::Tabular);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.rows.gap = Some(SpecGap::LayoutMd);
        slots.title.min_width = Some(SpecMinWidth::Zero);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        slots.value.type_role = Some(SpecTypeRole::Body);
        slots.value.weight = Some(SpecWeight::Regular);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.rows.gap = Some(SpecGap::LayoutLg);
                slots.meta.type_role = Some(SpecTypeRole::Body);
                slots.lane.thickness = Some(SpecThickness::BarLg);
                slots.bar.thickness = Some(SpecThickness::GapMd);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.rows.gap = Some(SpecGap::LayoutSm);
            }
            Size::Xl => {
                slots.rows.gap = Some(SpecGap::LayoutLg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.value.type_role = Some(SpecTypeRole::Heading);
                slots.meta.type_role = Some(SpecTypeRole::Body);
                slots.lane.thickness = Some(SpecThickness::BarXl);
                slots.bar.thickness = Some(SpecThickness::BarLg);
            }
            Size::Xs => {
                slots.rows.gap = Some(SpecGap::Lg);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.lane.thickness = Some(SpecThickness::BarSm);
                slots.bar.thickness = Some(SpecThickness::BarXs);
            }
        }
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
        Xl,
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
            Size::Xl => {
                slots.track.min_height = Some(SpecMinHeight::Control2xl);
                slots.legend.gap = Some(SpecGap::Lg);
                slots.group.min_height = Some(SpecMinHeight::ControlXl);
                slots.group.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.track.min_height = Some(SpecMinHeight::ControlXs);
                slots.group.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod bullet_chart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub subtitle: SpecSlot,
        pub track: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.text = Some(SpecText::Foreground);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.label.truncate = Some(true);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.subtitle.text = Some(SpecText::InkMuted);
        slots.subtitle.type_role = Some(SpecTypeRole::Caption);
        slots.subtitle.truncate = Some(true);
        slots.track.min_height = Some(SpecMinHeight::ControlSm);
        slots.track.width_full = Some(true);
        slots.track.radius = Some(SpecRadius::Sm);
        slots.track.surface = Some(SpecSurface::Sunken);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        slots.value.text = Some(SpecText::Foreground);
        slots.value.type_role = Some(SpecTypeRole::Caption);
        slots.value.weight = Some(SpecWeight::Medium);
        slots.value.family = Some(SpecFamily::Code);
        slots.value.numeric = Some(SpecNumeric::Tabular);
        slots.value.text_align = Some(SpecTextAlign::End);
        match props.size {
            Size::Lg => {
                slots.track.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.track.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
            }
            Size::Xl => {
                slots.track.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.track.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod code_field {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub area: SpecSlot,
        pub code: SpecSlot,
        pub gutter: SpecSlot,
        pub list: SpecSlot,
        pub option: SpecSlot,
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
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.area.min_width = Some(SpecMinWidth::Zero);
        slots.area.radius = Some(SpecRadius::Md);
        slots.area.border = Some(SpecBorder::ControlEdge);
        slots.area.text = Some(SpecText::Foreground);
        slots.code.padding_x = Some(SpecPadding::Lg);
        slots.code.padding_y = Some(SpecPadding::Sm);
        slots.gutter.padding_y = Some(SpecPadding::Sm);
        slots.gutter.padding_start = Some(SpecPadding::Sm);
        slots.gutter.text = Some(SpecText::InkMuted);
        slots.list.padding = Some(SpecPadding::Sm);
        slots.list.width_full = Some(true);
        slots.list.radius = Some(SpecRadius::Md);
        slots.list.surface = Some(SpecSurface::Overlay);
        slots.list.border = Some(SpecBorder::OverlayEdge);
        slots.list.type_role = Some(SpecTypeRole::Body);
        slots.option.align = Some(SpecAlign::Center);
        slots.option.padding_x = Some(SpecPadding::Md);
        slots.option.radius = Some(SpecRadius::Md);
        match props.size {
            Size::TwoXl => {
                slots.area.min_height = Some(SpecMinHeight::Control2xl);
                slots.gutter.padding_y = Some(SpecPadding::Lg);
                slots.code.padding_y = Some(SpecPadding::Lg);
                slots.list.type_role = Some(SpecTypeRole::Heading);
                slots.list.weight = Some(SpecWeight::Regular);
                slots.list.tracking = Some(SpecTracking::Normal);
                slots.list.leading = Some(SpecLeading::Normal);
                slots.option.padding_x = Some(SpecPadding::Lg);
                slots.option.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::TwoXs => {
                slots.area.min_height = Some(SpecMinHeight::Control2xs);
                slots.gutter.padding_y = Some(SpecPadding::GapSm);
                slots.gutter.padding_start = Some(SpecPadding::GapSm);
                slots.code.padding_x = Some(SpecPadding::Md);
                slots.code.padding_y = Some(SpecPadding::GapSm);
                slots.list.padding = Some(SpecPadding::GapSm);
                slots.list.type_role = Some(SpecTypeRole::Caption);
                slots.option.padding_x = Some(SpecPadding::GapSm);
                slots.option.min_height = Some(SpecMinHeight::Control2xs);
            }
            Size::ThreeXs => {
                slots.area.min_height = Some(SpecMinHeight::Control3xs);
                slots.gutter.padding_y = Some(SpecPadding::GapSm);
                slots.gutter.padding_start = Some(SpecPadding::GapSm);
                slots.code.padding_x = Some(SpecPadding::Md);
                slots.code.padding_y = Some(SpecPadding::GapSm);
                slots.list.padding = Some(SpecPadding::GapSm);
                slots.list.type_role = Some(SpecTypeRole::Caption);
                slots.option.padding_x = Some(SpecPadding::GapSm);
                slots.option.min_height = Some(SpecMinHeight::Control3xs);
            }
            Size::Lg => {
                slots.area.min_height = Some(SpecMinHeight::ControlLg);
                slots.gutter.padding_y = Some(SpecPadding::Md);
                slots.code.padding_y = Some(SpecPadding::Md);
                slots.option.padding_x = Some(SpecPadding::Lg);
                slots.option.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.area.min_height = Some(SpecMinHeight::ControlMd);
                slots.option.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.area.min_height = Some(SpecMinHeight::ControlSm);
                slots.gutter.padding_y = Some(SpecPadding::GapMd);
                slots.gutter.padding_start = Some(SpecPadding::GapSm);
                slots.code.padding_x = Some(SpecPadding::Md);
                slots.code.padding_y = Some(SpecPadding::GapMd);
                slots.list.padding = Some(SpecPadding::GapSm);
                slots.option.padding_x = Some(SpecPadding::Sm);
                slots.option.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xl => {
                slots.area.min_height = Some(SpecMinHeight::ControlXl);
                slots.gutter.padding_y = Some(SpecPadding::Lg);
                slots.code.padding_y = Some(SpecPadding::Lg);
                slots.list.type_role = Some(SpecTypeRole::Heading);
                slots.list.weight = Some(SpecWeight::Regular);
                slots.list.tracking = Some(SpecTracking::Normal);
                slots.list.leading = Some(SpecLeading::Normal);
                slots.option.padding_x = Some(SpecPadding::Lg);
                slots.option.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.area.min_height = Some(SpecMinHeight::ControlXs);
                slots.gutter.padding_y = Some(SpecPadding::GapSm);
                slots.gutter.padding_start = Some(SpecPadding::GapSm);
                slots.code.padding_x = Some(SpecPadding::Md);
                slots.code.padding_y = Some(SpecPadding::GapSm);
                slots.list.padding = Some(SpecPadding::GapSm);
                slots.list.type_role = Some(SpecTypeRole::Caption);
                slots.option.padding_x = Some(SpecPadding::GapMd);
                slots.option.min_height = Some(SpecMinHeight::ControlXs);
            }
        }
        slots
    }
}

pub mod composite_chart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub axes: SpecSlot,
        pub header: SpecSlot,
        pub legend: SpecSlot,
        pub legend_item: SpecSlot,
        pub panel: SpecSlot,
        pub readout: SpecSlot,
        pub root: SpecSlot,
        pub swatch: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.axes.text = Some(SpecText::InkMuted);
        slots.axes.type_role = Some(SpecTypeRole::Caption);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Md);
        slots.header.padding_bottom = Some(SpecPadding::GapSm);
        slots.header.shrink = Some(false);
        slots.legend.direction = Some(SpecDirection::Row);
        slots.legend.wrap = Some(true);
        slots.legend.align = Some(SpecAlign::Center);
        slots.legend.gap = Some(SpecGap::Sm);
        slots.legend.min_width = Some(SpecMinWidth::Zero);
        slots.legend_item.align = Some(SpecAlign::Center);
        slots.legend_item.justify = Some(SpecJustify::Center);
        slots.legend_item.gap = Some(SpecGap::Sm);
        slots.legend_item.padding_x = Some(SpecPadding::GapSm);
        slots.legend_item.min_height = Some(SpecMinHeight::ControlSm);
        slots.legend_item.min_width = Some(SpecMinWidth::TargetMin);
        slots.legend_item.radius = Some(SpecRadius::Md);
        slots.legend_item.type_role = Some(SpecTypeRole::Caption);
        slots.panel.direction = Some(SpecDirection::Column);
        slots.panel.min_height = Some(SpecMinHeight::Zero);
        slots.panel.min_width = Some(SpecMinWidth::Zero);
        slots.readout.direction = Some(SpecDirection::Row);
        slots.readout.wrap = Some(true);
        slots.readout.align = Some(SpecAlign::Center);
        slots.readout.gap = Some(SpecGap::Md);
        slots.readout.padding_y = Some(SpecPadding::GapSm);
        slots.readout.shrink = Some(false);
        slots.readout.text = Some(SpecText::InkMuted);
        slots.readout.type_role = Some(SpecTypeRole::Caption);
        slots.readout.numeric = Some(SpecNumeric::Tabular);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.swatch.shrink = Some(false);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.justify = Some(SpecJustify::Between);
        slots.toolbar.gap = Some(SpecGap::Md);
        slots.toolbar.shrink = Some(false);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutLg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod dashboard_period_filter {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub trigger: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.trigger.align = Some(SpecAlign::Center);
        slots.trigger.width_full = Some(true);
        slots.trigger.radius = Some(SpecRadius::Md);
        slots.trigger.border = Some(SpecBorder::ControlEdge);
        match props.size {
            Size::Lg => {
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Md => {
                slots.trigger.padding_x = Some(SpecPadding::Md);
                slots.trigger.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Sm => {
                slots.trigger.padding_x = Some(SpecPadding::Sm);
                slots.trigger.min_height = Some(SpecMinHeight::ControlSm);
            }
            Size::Xl => {
                slots.trigger.padding_x = Some(SpecPadding::Lg);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Xs => {
                slots.trigger.padding_x = Some(SpecPadding::GapMd);
                slots.trigger.min_height = Some(SpecMinHeight::ControlXs);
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
        Xl,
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
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.live.padding_x = Some(SpecPadding::Md);
                slots.live.min_height = Some(SpecMinHeight::ControlXl);
                slots.action.padding_x = Some(SpecPadding::Md);
                slots.action.min_height = Some(SpecMinHeight::ControlXl);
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
        Xl,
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
        slots.caption.padding_y = Some(SpecPadding::Sm);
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
            Size::Xl => {
                slots.head.padding_x = Some(SpecPadding::Lg);
                slots.head.height = Some(SpecMinHeight::RowLg);
                slots.cell.padding_x = Some(SpecPadding::Lg);
                slots.cell.height = Some(SpecMinHeight::RowLg);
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

pub mod developer_panel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub bar: SpecSlot,
        pub body: SpecSlot,
        pub header: SpecSlot,
        pub label: SpecSlot,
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
        Xl,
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
        slots.actions.min_width = Some(SpecMinWidth::Zero);
        slots.actions.shrink = Some(false);
        slots.bar.direction = Some(SpecDirection::Row);
        slots.bar.align = Some(SpecAlign::Center);
        slots.bar.surface = Some(SpecSurface::Raised);
        slots.body.min_height = Some(SpecMinHeight::Zero);
        slots.body.grow = Some(true);
        slots.body.type_role = Some(SpecTypeRole::Caption);
        slots.body.overflow = Some(SpecOverflow::Auto);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.gap = Some(SpecGap::Sm);
        slots.header.padding_x = Some(SpecPadding::GapSm);
        slots.header.min_height = Some(SpecMinHeight::ControlMd);
        slots.header.shrink = Some(false);
        slots.header.surface = Some(SpecSurface::Raised);
        slots.header.border = Some(SpecBorder::Divider);
        slots.label.text = Some(SpecText::Foreground);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.label.weight = Some(SpecWeight::Medium);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.surface = Some(SpecSurface::Base);
        slots.root.border = Some(SpecBorder::OverlayEdge);
        slots.root.border_side = Some(SpecBorderSide::Top);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        slots.toolbar.padding_x = Some(SpecPadding::Sm);
        slots.toolbar.shrink = Some(false);
        slots.toolbar.surface = Some(SpecSurface::Raised);
        slots.toolbar.border = Some(SpecBorder::Divider);
        match props.size {
            Size::Lg => {
                slots.header.gap = Some(SpecGap::Md);
                slots.header.min_height = Some(SpecMinHeight::ControlLg);
                slots.label.type_role = Some(SpecTypeRole::Label);
                slots.actions.gap = Some(SpecGap::Md);
                slots.toolbar.padding_x = Some(SpecPadding::Md);
                slots.body.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.header.min_height = Some(SpecMinHeight::ControlSm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.toolbar.padding_x = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.header.gap = Some(SpecGap::Md);
                slots.header.min_height = Some(SpecMinHeight::ControlXl);
                slots.label.type_role = Some(SpecTypeRole::Body);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.title.tracking = Some(SpecTracking::Normal);
                slots.title.leading = Some(SpecLeading::Normal);
                slots.actions.gap = Some(SpecGap::Md);
                slots.toolbar.padding_x = Some(SpecPadding::Lg);
                slots.body.type_role = Some(SpecTypeRole::Heading);
                slots.body.weight = Some(SpecWeight::Regular);
                slots.body.tracking = Some(SpecTracking::Normal);
                slots.body.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.header.min_height = Some(SpecMinHeight::ControlXs);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.toolbar.padding_x = Some(SpecPadding::GapMd);
            }
        }
        slots
    }
}

pub mod developer_request_inspector {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub bar: SpecSlot,
        pub cell: SpecSlot,
        pub code: SpecSlot,
        pub detail: SpecSlot,
        pub header: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub run: SpecSlot,
        pub stack: SpecSlot,
        pub status: SpecSlot,
        pub summary: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.bar.direction = Some(SpecDirection::Row);
        slots.bar.align = Some(SpecAlign::Center);
        slots.bar.gap = Some(SpecGap::Sm);
        slots.bar.padding = Some(SpecPadding::Sm);
        slots.bar.border = Some(SpecBorder::Divider);
        slots.cell.padding_x = Some(SpecPadding::Sm);
        slots.cell.padding_y = Some(SpecPadding::Sm);
        slots.code.min_width = Some(SpecMinWidth::Zero);
        slots.code.family = Some(SpecFamily::Code);
        slots.detail.padding = Some(SpecPadding::Sm);
        slots.detail.min_width = Some(SpecMinWidth::Zero);
        slots.header.padding_x = Some(SpecPadding::Sm);
        slots.header.surface = Some(SpecSurface::Raised);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.height_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Caption);
        slots.row.direction = Some(SpecDirection::Row);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Sm);
        slots.row.padding_x = Some(SpecPadding::Sm);
        slots.row.min_height = Some(SpecMinHeight::ControlSm);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.row.width_full = Some(true);
        slots.row.border = Some(SpecBorder::Divider);
        slots.run.direction = Some(SpecDirection::Row);
        slots.run.align = Some(SpecAlign::Center);
        slots.run.gap = Some(SpecGap::Sm);
        slots.run.min_width = Some(SpecMinWidth::Zero);
        slots.stack.direction = Some(SpecDirection::Column);
        slots.stack.gap = Some(SpecGap::Md);
        slots.status.direction = Some(SpecDirection::Row);
        slots.status.align = Some(SpecAlign::Center);
        slots.status.gap = Some(SpecGap::Md);
        slots.status.shrink = Some(false);
        slots.summary.direction = Some(SpecDirection::Row);
        slots.summary.wrap = Some(true);
        slots.summary.align = Some(SpecAlign::Center);
        slots.summary.gap = Some(SpecGap::Sm);
        slots.summary.padding_x = Some(SpecPadding::Sm);
        slots.summary.min_height = Some(SpecMinHeight::ControlSm);
        slots.summary.min_width = Some(SpecMinWidth::Zero);
        slots.summary.shrink = Some(false);
        slots.summary.surface = Some(SpecSurface::Raised);
        slots.summary.border = Some(SpecBorder::Divider);
        match props.size {
            Size::Lg => {
                slots.root.type_role = Some(SpecTypeRole::Body);
                slots.bar.gap = Some(SpecGap::Md);
                slots.bar.padding = Some(SpecPadding::Md);
                slots.row.gap = Some(SpecGap::Md);
                slots.row.padding_x = Some(SpecPadding::Md);
                slots.row.min_height = Some(SpecMinHeight::ControlMd);
                slots.run.gap = Some(SpecGap::Md);
                slots.status.gap = Some(SpecGap::Lg);
                slots.summary.gap = Some(SpecGap::Md);
                slots.summary.padding_x = Some(SpecPadding::Md);
                slots.summary.min_height = Some(SpecMinHeight::ControlMd);
                slots.header.padding_x = Some(SpecPadding::Md);
                slots.detail.padding = Some(SpecPadding::Md);
                slots.stack.gap = Some(SpecGap::Lg);
                slots.cell.padding_x = Some(SpecPadding::Md);
                slots.cell.padding_y = Some(SpecPadding::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.bar.padding = Some(SpecPadding::GapMd);
                slots.row.padding_x = Some(SpecPadding::GapMd);
                slots.row.min_height = Some(SpecMinHeight::ControlXs);
                slots.summary.padding_x = Some(SpecPadding::GapMd);
                slots.summary.min_height = Some(SpecMinHeight::ControlXs);
                slots.header.padding_x = Some(SpecPadding::GapMd);
                slots.detail.padding = Some(SpecPadding::GapMd);
                slots.cell.padding_x = Some(SpecPadding::GapMd);
                slots.cell.padding_y = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Heading);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.tracking = Some(SpecTracking::Normal);
                slots.root.leading = Some(SpecLeading::Normal);
                slots.bar.gap = Some(SpecGap::Md);
                slots.bar.padding = Some(SpecPadding::Lg);
                slots.row.gap = Some(SpecGap::Md);
                slots.row.padding_x = Some(SpecPadding::Lg);
                slots.row.min_height = Some(SpecMinHeight::ControlLg);
                slots.run.gap = Some(SpecGap::Md);
                slots.status.gap = Some(SpecGap::Lg);
                slots.summary.gap = Some(SpecGap::Md);
                slots.summary.padding_x = Some(SpecPadding::Lg);
                slots.summary.min_height = Some(SpecMinHeight::ControlLg);
                slots.header.padding_x = Some(SpecPadding::Lg);
                slots.detail.padding = Some(SpecPadding::Lg);
                slots.stack.gap = Some(SpecGap::Lg);
                slots.cell.padding_x = Some(SpecPadding::Lg);
                slots.cell.padding_y = Some(SpecPadding::Md);
            }
            Size::Xs => {
                slots.bar.padding = Some(SpecPadding::GapMd);
                slots.row.padding_x = Some(SpecPadding::GapMd);
                slots.row.min_height = Some(SpecMinHeight::Control2xs);
                slots.status.gap = Some(SpecGap::Sm);
                slots.summary.padding_x = Some(SpecPadding::GapMd);
                slots.summary.min_height = Some(SpecMinHeight::Control2xs);
                slots.header.padding_x = Some(SpecPadding::GapMd);
                slots.detail.padding = Some(SpecPadding::GapMd);
                slots.stack.gap = Some(SpecGap::Sm);
                slots.cell.padding_x = Some(SpecPadding::GapMd);
                slots.cell.padding_y = Some(SpecPadding::GapSm);
            }
        }
        slots
    }
}

pub mod diff_explorer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub cell: SpecSlot,
        pub command: SpecSlot,
        pub detail: SpecSlot,
        pub raw: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub toolbar: SpecSlot,
        pub value: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.cell.padding_x = Some(SpecPadding::Sm);
        slots.cell.padding_y = Some(SpecPadding::Sm);
        slots.command.align = Some(SpecAlign::Center);
        slots.command.justify = Some(SpecJustify::Center);
        slots.command.padding_x = Some(SpecPadding::Sm);
        slots.command.min_height = Some(SpecMinHeight::ControlSm);
        slots.command.shrink = Some(false);
        slots.detail.direction = Some(SpecDirection::Column);
        slots.detail.gap = Some(SpecGap::Sm);
        slots.detail.padding = Some(SpecPadding::Md);
        slots.detail.min_width = Some(SpecMinWidth::Zero);
        slots.raw.padding = Some(SpecPadding::Md);
        slots.raw.min_width = Some(SpecMinWidth::Zero);
        slots.raw.type_role = Some(SpecTypeRole::Code);
        slots.raw.family = Some(SpecFamily::Code);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.row.direction = Some(SpecDirection::Row);
        slots.row.wrap = Some(true);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Md);
        slots.row.padding_x = Some(SpecPadding::Sm);
        slots.row.padding_y = Some(SpecPadding::Sm);
        slots.row.width_full = Some(true);
        slots.row.border = Some(SpecBorder::Divider);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.gap = Some(SpecGap::Md);
        slots.toolbar.padding = Some(SpecPadding::Sm);
        slots.toolbar.border = Some(SpecBorder::Divider);
        slots.toolbar.type_role = Some(SpecTypeRole::Caption);
        slots.value.min_width = Some(SpecMinWidth::Zero);
        slots.value.type_role = Some(SpecTypeRole::Code);
        slots.value.family = Some(SpecFamily::Code);
        match props.size {
            Size::Lg => {
                slots.toolbar.padding = Some(SpecPadding::Md);
                slots.toolbar.type_role = Some(SpecTypeRole::Label);
                slots.toolbar.weight = Some(SpecWeight::Regular);
                slots.command.padding_x = Some(SpecPadding::Md);
                slots.command.min_height = Some(SpecMinHeight::ControlMd);
                slots.row.gap = Some(SpecGap::Lg);
                slots.row.padding_x = Some(SpecPadding::Md);
                slots.row.padding_y = Some(SpecPadding::Md);
                slots.detail.gap = Some(SpecGap::Md);
                slots.detail.padding = Some(SpecPadding::Lg);
                slots.raw.padding = Some(SpecPadding::Lg);
                slots.cell.padding_x = Some(SpecPadding::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.toolbar.padding = Some(SpecPadding::GapMd);
                slots.command.padding_x = Some(SpecPadding::GapMd);
                slots.command.min_height = Some(SpecMinHeight::ControlXs);
                slots.row.padding_x = Some(SpecPadding::GapMd);
                slots.row.padding_y = Some(SpecPadding::GapMd);
                slots.detail.padding = Some(SpecPadding::Sm);
                slots.raw.padding = Some(SpecPadding::Sm);
                slots.cell.padding_x = Some(SpecPadding::GapMd);
                slots.cell.padding_y = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Heading);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.tracking = Some(SpecTracking::Normal);
                slots.root.leading = Some(SpecLeading::Normal);
                slots.toolbar.gap = Some(SpecGap::Lg);
                slots.toolbar.padding = Some(SpecPadding::Md);
                slots.toolbar.type_role = Some(SpecTypeRole::Label);
                slots.toolbar.weight = Some(SpecWeight::Regular);
                slots.command.padding_x = Some(SpecPadding::Lg);
                slots.command.min_height = Some(SpecMinHeight::ControlLg);
                slots.row.gap = Some(SpecGap::Lg);
                slots.row.padding_x = Some(SpecPadding::Md);
                slots.row.padding_y = Some(SpecPadding::Md);
                slots.detail.gap = Some(SpecGap::Lg);
                slots.detail.padding = Some(SpecPadding::Lg);
                slots.raw.padding = Some(SpecPadding::Lg);
                slots.raw.type_role = Some(SpecTypeRole::Heading);
                slots.raw.weight = Some(SpecWeight::Regular);
                slots.raw.tracking = Some(SpecTracking::Normal);
                slots.raw.leading = Some(SpecLeading::Normal);
                slots.value.type_role = Some(SpecTypeRole::Heading);
                slots.value.weight = Some(SpecWeight::Regular);
                slots.value.tracking = Some(SpecTracking::Normal);
                slots.value.leading = Some(SpecLeading::Normal);
                slots.cell.padding_x = Some(SpecPadding::Md);
                slots.cell.padding_y = Some(SpecPadding::Md);
            }
            Size::Xs => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.toolbar.gap = Some(SpecGap::Sm);
                slots.toolbar.padding = Some(SpecPadding::GapMd);
                slots.command.padding_x = Some(SpecPadding::GapSm);
                slots.command.min_height = Some(SpecMinHeight::Control2xs);
                slots.row.gap = Some(SpecGap::Sm);
                slots.row.padding_x = Some(SpecPadding::GapMd);
                slots.row.padding_y = Some(SpecPadding::GapSm);
                slots.detail.padding = Some(SpecPadding::Sm);
                slots.raw.padding = Some(SpecPadding::Sm);
                slots.raw.type_role = Some(SpecTypeRole::Caption);
                slots.value.type_role = Some(SpecTypeRole::Caption);
                slots.cell.padding_x = Some(SpecPadding::GapMd);
                slots.cell.padding_y = Some(SpecPadding::GapSm);
            }
        }
        slots
    }
}

pub mod document_viewer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub code: SpecSlot,
        pub content: SpecSlot,
        pub field: SpecSlot,
        pub fields: SpecSlot,
        pub header: SpecSlot,
        pub list: SpecSlot,
        pub none: SpecSlot,
        pub option: SpecSlot,
        pub root: SpecSlot,
        pub search: SpecSlot,
        pub tabs: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.code.min_width = Some(SpecMinWidth::Zero);
        slots.code.type_role = Some(SpecTypeRole::Code);
        slots.code.family = Some(SpecFamily::Code);
        slots.content.padding = Some(SpecPadding::Md);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.content.type_role = Some(SpecTypeRole::Body);
        slots.field.padding_y = Some(SpecPadding::Sm);
        slots.field.min_width = Some(SpecMinWidth::Zero);
        slots.field.border = Some(SpecBorder::Divider);
        slots.fields.gap = Some(SpecGap::Sm);
        slots.header.padding = Some(SpecPadding::Md);
        slots.header.border = Some(SpecBorder::Divider);
        slots.list.padding = Some(SpecPadding::Sm);
        slots.none.padding_x = Some(SpecPadding::Sm);
        slots.none.padding_y = Some(SpecPadding::Md);
        slots.none.text = Some(SpecText::InkMuted);
        slots.option.padding_x = Some(SpecPadding::Sm);
        slots.option.padding_y = Some(SpecPadding::Sm);
        slots.option.width_full = Some(true);
        slots.option.radius = Some(SpecRadius::Md);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.search.padding = Some(SpecPadding::Sm);
        slots.search.border = Some(SpecBorder::Divider);
        slots.tabs.padding_x = Some(SpecPadding::Md);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Heading);
        match props.size {
            Size::Lg => {
                slots.search.padding = Some(SpecPadding::Md);
                slots.option.padding_x = Some(SpecPadding::Md);
                slots.option.padding_y = Some(SpecPadding::Md);
                slots.none.padding_x = Some(SpecPadding::Md);
                slots.header.padding = Some(SpecPadding::Lg);
                slots.content.padding = Some(SpecPadding::Lg);
                slots.fields.gap = Some(SpecGap::Md);
                slots.field.padding_y = Some(SpecPadding::Md);
                slots.tabs.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.search.padding = Some(SpecPadding::GapMd);
                slots.list.padding = Some(SpecPadding::GapMd);
                slots.option.padding_x = Some(SpecPadding::GapMd);
                slots.option.padding_y = Some(SpecPadding::GapMd);
                slots.none.padding_x = Some(SpecPadding::GapMd);
                slots.header.padding = Some(SpecPadding::Sm);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.field.padding_y = Some(SpecPadding::GapMd);
                slots.tabs.padding_x = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.root.type_role = Some(SpecTypeRole::Heading);
                slots.root.weight = Some(SpecWeight::Regular);
                slots.root.tracking = Some(SpecTracking::Normal);
                slots.root.leading = Some(SpecLeading::Normal);
                slots.search.padding = Some(SpecPadding::Md);
                slots.option.padding_x = Some(SpecPadding::Md);
                slots.option.padding_y = Some(SpecPadding::Md);
                slots.none.padding_x = Some(SpecPadding::Md);
                slots.header.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.content.padding = Some(SpecPadding::Lg);
                slots.content.type_role = Some(SpecTypeRole::Heading);
                slots.content.weight = Some(SpecWeight::Regular);
                slots.content.tracking = Some(SpecTracking::Normal);
                slots.content.leading = Some(SpecLeading::Normal);
                slots.fields.gap = Some(SpecGap::Lg);
                slots.field.padding_y = Some(SpecPadding::Md);
                slots.code.type_role = Some(SpecTypeRole::Heading);
                slots.code.weight = Some(SpecWeight::Regular);
                slots.code.tracking = Some(SpecTracking::Normal);
                slots.code.leading = Some(SpecLeading::Normal);
                slots.tabs.padding_x = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.search.padding = Some(SpecPadding::GapMd);
                slots.list.padding = Some(SpecPadding::GapMd);
                slots.option.padding_x = Some(SpecPadding::GapMd);
                slots.option.padding_y = Some(SpecPadding::GapSm);
                slots.none.padding_x = Some(SpecPadding::GapMd);
                slots.none.padding_y = Some(SpecPadding::Sm);
                slots.header.padding = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.content.type_role = Some(SpecTypeRole::Caption);
                slots.field.padding_y = Some(SpecPadding::GapSm);
                slots.code.type_role = Some(SpecTypeRole::Caption);
                slots.tabs.padding_x = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod donut_chart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub item: SpecSlot,
        pub legend: SpecSlot,
        pub root: SpecSlot,
        pub swatch: SpecSlot,
        pub title: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.item.align = Some(SpecAlign::Center);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.min_height = Some(SpecMinHeight::ControlSm);
        slots.item.type_role = Some(SpecTypeRole::Caption);
        slots.item.family = Some(SpecFamily::Sans);
        slots.legend.wrap = Some(true);
        slots.legend.gap = Some(SpecGap::LayoutSm);
        slots.legend.min_width = Some(SpecMinWidth::Zero);
        slots.legend.type_role = Some(SpecTypeRole::Caption);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.swatch.square = Some(SpecBox::IconSm);
        slots.swatch.shrink = Some(false);
        slots.swatch.radius = Some(SpecRadius::Full);
        slots.title.type_role = Some(SpecTypeRole::Caption);
        slots.title.weight = Some(SpecWeight::Medium);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.justify = Some(SpecJustify::Between);
        slots.toolbar.gap = Some(SpecGap::Sm);
        slots.toolbar.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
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
        Xl,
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
            Size::Xl => {
                slots.row.min_height = Some(SpecMinHeight::ControlXl);
                slots.row.type_role = Some(SpecTypeRole::Label);
                slots.line.min_height = Some(SpecMinHeight::ControlXl);
                slots.line.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.row.gap = Some(SpecGap::None);
                slots.row.min_height = Some(SpecMinHeight::Row2xs);
                slots.line.min_height = Some(SpecMinHeight::Row2xs);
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
        match props.dividers {
            Dividers::False => {
            }
            Dividers::True => {
                slots.row.border = Some(SpecBorder::Divider);
                slots.line.border = Some(SpecBorder::Divider);
            }
        }
        match props.last {
            Last::False => {
            }
            Last::True => {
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.root.padding = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod heatmap {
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
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod hex_viewer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub ascii: SpecSlot,
        pub body: SpecSlot,
        pub empty: SpecSlot,
        pub header: SpecSlot,
        pub offset: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub table: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        Sm,
        Xl,
        #[default]
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.ascii.text = Some(SpecText::InkMuted);
        slots.body.padding_y = Some(SpecPadding::Sm);
        slots.empty.padding_x = Some(SpecPadding::Md);
        slots.empty.padding_y = Some(SpecPadding::Sm);
        slots.empty.text = Some(SpecText::InkMuted);
        slots.header.gap = Some(SpecGap::Lg);
        slots.header.padding_x = Some(SpecPadding::Md);
        slots.header.padding_y = Some(SpecPadding::Sm);
        slots.header.border = Some(SpecBorder::Divider);
        slots.header.text = Some(SpecText::InkMuted);
        slots.header.weight = Some(SpecWeight::Medium);
        slots.offset.text = Some(SpecText::InkMuted);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Auto);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Lg);
        slots.row.padding_x = Some(SpecPadding::Md);
        slots.row.min_height = Some(SpecMinHeight::RowCode);
        slots.table.type_role = Some(SpecTypeRole::Code);
        match props.size {
            Size::Lg => {
                slots.row.min_height = Some(SpecMinHeight::RowSm);
            }
            Size::Md => {
                slots.row.min_height = Some(SpecMinHeight::RowXs);
            }
            Size::Sm => {
                slots.row.min_height = Some(SpecMinHeight::Row2xs);
            }
            Size::Xl => {
                slots.row.min_height = Some(SpecMinHeight::RowMd);
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod histogram {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        #[default]
        Lg,
        Md,
        Sm,
        Xl,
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
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod json_tree {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        Sm,
        Xl,
        #[default]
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
            Size::Xl => {
            }
            Size::Xs => {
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
        Xl,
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
            Size::Xl => {
                slots.header.gap = Some(SpecGap::Lg);
                slots.header.padding_x = Some(SpecPadding::Lg);
                slots.header.min_height = Some(SpecMinHeight::RowLg);
                slots.row.gap = Some(SpecGap::Lg);
                slots.row.padding_x = Some(SpecPadding::Lg);
                slots.row.min_height = Some(SpecMinHeight::RowLg);
            }
            Size::Xs => {
                slots.header.min_height = Some(SpecMinHeight::RowXs);
                slots.row.min_height = Some(SpecMinHeight::RowXs);
            }
        }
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Lg);
                slots.value.type_role = Some(SpecTypeRole::Display);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.root.padding = Some(SpecPadding::Lg);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutLg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
            }
        }
        slots
    }
}

pub mod object_stack {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub caption: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.caption.text = Some(SpecText::InkMuted);
        slots.caption.type_role = Some(SpecTypeRole::Caption);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.caption.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.caption.type_role = Some(SpecTypeRole::Heading);
                slots.caption.weight = Some(SpecWeight::Regular);
                slots.caption.tracking = Some(SpecTracking::Normal);
                slots.caption.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod pie_chart {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub description: SpecSlot,
        pub item: SpecSlot,
        pub legend: SpecSlot,
        pub root: SpecSlot,
        pub swatch: SpecSlot,
        pub title: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.item.align = Some(SpecAlign::Center);
        slots.item.gap = Some(SpecGap::Sm);
        slots.item.min_height = Some(SpecMinHeight::ControlSm);
        slots.item.type_role = Some(SpecTypeRole::Caption);
        slots.item.family = Some(SpecFamily::Sans);
        slots.legend.wrap = Some(true);
        slots.legend.gap = Some(SpecGap::LayoutSm);
        slots.legend.min_width = Some(SpecMinWidth::Zero);
        slots.legend.type_role = Some(SpecTypeRole::Caption);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.gap = Some(SpecGap::Md);
        slots.root.min_height = Some(SpecMinHeight::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.swatch.square = Some(SpecBox::IconSm);
        slots.swatch.shrink = Some(false);
        slots.swatch.radius = Some(SpecRadius::Full);
        slots.title.type_role = Some(SpecTypeRole::Caption);
        slots.title.weight = Some(SpecWeight::Medium);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.justify = Some(SpecJustify::Between);
        slots.toolbar.gap = Some(SpecGap::Sm);
        slots.toolbar.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod queue_view {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub cell: SpecSlot,
        pub occupant: SpecSlot,
        pub position: SpecSlot,
        pub queue: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.cell.gap = Some(SpecGap::Sm);
        slots.cell.padding = Some(SpecPadding::Sm);
        slots.cell.min_width = Some(SpecMinWidth::Zero);
        slots.cell.height_full = Some(true);
        slots.cell.radius = Some(SpecRadius::Md);
        slots.cell.surface = Some(SpecSurface::Raised);
        slots.cell.border = Some(SpecBorder::ControlEdge);
        slots.cell.text = Some(SpecText::Foreground);
        slots.occupant.type_role = Some(SpecTypeRole::Body);
        slots.occupant.weight = Some(SpecWeight::Medium);
        slots.position.text = Some(SpecText::InkMuted);
        slots.position.type_role = Some(SpecTypeRole::Caption);
        slots.queue.gap = Some(SpecGap::Md);
        slots.queue.type_role = Some(SpecTypeRole::Body);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.queue.gap = Some(SpecGap::Lg);
                slots.cell.gap = Some(SpecGap::Md);
                slots.cell.padding = Some(SpecPadding::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.cell.padding = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.queue.gap = Some(SpecGap::Lg);
                slots.queue.type_role = Some(SpecTypeRole::Heading);
                slots.cell.gap = Some(SpecGap::Lg);
                slots.cell.padding = Some(SpecPadding::Lg);
                slots.position.type_role = Some(SpecTypeRole::Body);
                slots.occupant.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xs => {
                slots.queue.gap = Some(SpecGap::Sm);
                slots.cell.padding = Some(SpecPadding::GapSm);
            }
        }
        slots
    }
}

pub mod record_diff {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub entries: SpecSlot,
        pub entry: SpecSlot,
        pub marker: SpecSlot,
        pub path: SpecSlot,
        pub root: SpecSlot,
        pub summary: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.entries.padding_y = Some(SpecPadding::Sm);
        slots.entry.direction = Some(SpecDirection::Row);
        slots.entry.gap = Some(SpecGap::Sm);
        slots.entry.padding_x = Some(SpecPadding::Md);
        slots.entry.type_role = Some(SpecTypeRole::Code);
        slots.entry.family = Some(SpecFamily::Code);
        slots.marker.shrink = Some(false);
        slots.path.weight = Some(SpecWeight::Bold);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.surface = Some(SpecSurface::Transparent);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.summary.padding_x = Some(SpecPadding::Md);
        slots.summary.padding_y = Some(SpecPadding::Sm);
        slots.summary.border = Some(SpecBorder::Divider);
        slots.summary.text = Some(SpecText::Foreground);
        slots.summary.type_role = Some(SpecTypeRole::Label);
        match props.size {
            Size::Lg => {
                slots.summary.padding_x = Some(SpecPadding::Lg);
                slots.entries.padding_y = Some(SpecPadding::Md);
                slots.entry.gap = Some(SpecGap::Md);
                slots.entry.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.summary.padding_x = Some(SpecPadding::Sm);
                slots.summary.padding_y = Some(SpecPadding::GapMd);
                slots.entries.padding_y = Some(SpecPadding::GapMd);
                slots.entry.padding_x = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.summary.padding_x = Some(SpecPadding::Lg);
                slots.summary.padding_y = Some(SpecPadding::Md);
                slots.summary.type_role = Some(SpecTypeRole::Heading);
                slots.entries.padding_y = Some(SpecPadding::Md);
                slots.entry.gap = Some(SpecGap::Md);
                slots.entry.padding_x = Some(SpecPadding::Lg);
                slots.entry.type_role = Some(SpecTypeRole::Heading);
                slots.entry.weight = Some(SpecWeight::Regular);
                slots.entry.tracking = Some(SpecTracking::Normal);
                slots.entry.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.summary.padding_x = Some(SpecPadding::Sm);
                slots.summary.padding_y = Some(SpecPadding::GapSm);
                slots.summary.type_role = Some(SpecTypeRole::Caption);
                slots.summary.weight = Some(SpecWeight::Medium);
                slots.entries.padding_y = Some(SpecPadding::GapSm);
                slots.entry.padding_x = Some(SpecPadding::Sm);
                slots.entry.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod sparkline {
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
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.root.text = Some(SpecText::Foreground);
        slots.root.overflow = Some(SpecOverflow::Visible);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod state_grid {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub cell: SpecSlot,
        pub description: SpecSlot,
        pub grid: SpecSlot,
        pub root: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.cell.gap = Some(SpecGap::Sm);
        slots.cell.padding = Some(SpecPadding::Sm);
        slots.cell.min_width = Some(SpecMinWidth::Zero);
        slots.cell.height_full = Some(true);
        slots.cell.radius = Some(SpecRadius::Md);
        slots.cell.surface = Some(SpecSurface::Raised);
        slots.cell.border = Some(SpecBorder::ControlEdge);
        slots.cell.text = Some(SpecText::Foreground);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.grid.gap = Some(SpecGap::Sm);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Body);
        slots.title.weight = Some(SpecWeight::Medium);
        match props.size {
            Size::Lg => {
                slots.grid.gap = Some(SpecGap::Md);
                slots.cell.gap = Some(SpecGap::Md);
                slots.cell.padding = Some(SpecPadding::Md);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.cell.padding = Some(SpecPadding::GapMd);
            }
            Size::Xl => {
                slots.grid.gap = Some(SpecGap::Lg);
                slots.cell.gap = Some(SpecGap::Lg);
                slots.cell.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xs => {
                slots.cell.padding = Some(SpecPadding::GapSm);
            }
        }
        slots
    }
}

pub mod state_timeline {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub label: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
        pub segment: SpecSlot,
        pub track: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.label.text = Some(SpecText::InkMuted);
        slots.label.type_role = Some(SpecTypeRole::Caption);
        slots.label.family = Some(SpecFamily::Code);
        slots.label.truncate = Some(true);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.row.align = Some(SpecAlign::Center);
        slots.row.gap = Some(SpecGap::Md);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.segment.align = Some(SpecAlign::Center);
        slots.segment.radius = Some(SpecRadius::Sm);
        slots.segment.text = Some(SpecText::Foreground);
        slots.segment.type_role = Some(SpecTypeRole::Caption);
        slots.segment.weight = Some(SpecWeight::Medium);
        slots.segment.overflow = Some(SpecOverflow::Hidden);
        slots.track.width_full = Some(true);
        slots.track.radius = Some(SpecRadius::Sm);
        slots.track.surface = Some(SpecSurface::Sunken);
        slots.track.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod stats_explorer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub gauge: SpecSlot,
        pub grid: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.gauge.padding = Some(SpecPadding::Md);
        slots.gauge.min_width = Some(SpecMinWidth::Zero);
        slots.gauge.radius = Some(SpecRadius::Lg);
        slots.gauge.surface = Some(SpecSurface::Transparent);
        slots.gauge.border = Some(SpecBorder::Muted);
        slots.gauge.text_align = Some(SpecTextAlign::Center);
        slots.grid.gap = Some(SpecGap::Md);
        match props.size {
            Size::Lg => {
                slots.grid.gap = Some(SpecGap::Lg);
                slots.gauge.padding = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.gauge.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.grid.gap = Some(SpecGap::Lg);
                slots.gauge.padding = Some(SpecPadding::Lg);
            }
            Size::Xs => {
                slots.grid.gap = Some(SpecGap::Sm);
                slots.gauge.padding = Some(SpecPadding::Sm);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Md);
                slots.heading.type_role = Some(SpecTypeRole::Heading);
                slots.list.gap = Some(SpecGap::Lg);
                slots.item.min_height = Some(SpecMinHeight::ControlXl);
                slots.item.type_role = Some(SpecTypeRole::Body);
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
        Xl,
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
            Size::Xl => {
            }
            Size::Xs => {
            }
        }
        slots
    }
}

pub mod table_explorer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub filter: SpecSlot,
        pub filters: SpecSlot,
        pub footer: SpecSlot,
        pub grid: SpecSlot,
        pub root: SpecSlot,
        pub table: SpecSlot,
        pub toolbar: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.filter.gap = Some(SpecGap::Sm);
        slots.filter.min_width = Some(SpecMinWidth::Zero);
        slots.filter.text = Some(SpecText::InkMuted);
        slots.filter.type_role = Some(SpecTypeRole::Caption);
        slots.filters.gap = Some(SpecGap::Md);
        slots.filters.padding = Some(SpecPadding::Md);
        slots.filters.surface = Some(SpecSurface::Sunken);
        slots.filters.border = Some(SpecBorder::Edge);
        slots.filters.border_side = Some(SpecBorderSide::Bottom);
        slots.footer.padding_x = Some(SpecPadding::Md);
        slots.footer.padding_y = Some(SpecPadding::Sm);
        slots.footer.surface = Some(SpecSurface::Sunken);
        slots.footer.border = Some(SpecBorder::Edge);
        slots.footer.border_side = Some(SpecBorderSide::Top);
        slots.footer.text = Some(SpecText::InkMuted);
        slots.footer.type_role = Some(SpecTypeRole::Caption);
        slots.grid.padding = Some(SpecPadding::Sm);
        slots.grid.min_height = Some(SpecMinHeight::Zero);
        slots.grid.grow = Some(true);
        slots.grid.overflow = Some(SpecOverflow::Hidden);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        slots.root.text = Some(SpecText::Foreground);
        slots.table.family = Some(SpecFamily::Code);
        slots.toolbar.direction = Some(SpecDirection::Row);
        slots.toolbar.wrap = Some(true);
        slots.toolbar.align = Some(SpecAlign::Center);
        slots.toolbar.gap = Some(SpecGap::Md);
        slots.toolbar.padding_x = Some(SpecPadding::Md);
        slots.toolbar.padding_y = Some(SpecPadding::Sm);
        slots.toolbar.surface = Some(SpecSurface::Sunken);
        slots.toolbar.border = Some(SpecBorder::Edge);
        slots.toolbar.border_side = Some(SpecBorderSide::Bottom);
        slots.toolbar.type_role = Some(SpecTypeRole::Caption);
        match props.size {
            Size::Lg => {
                slots.toolbar.padding_x = Some(SpecPadding::Lg);
                slots.footer.padding_x = Some(SpecPadding::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
                slots.toolbar.padding_x = Some(SpecPadding::Lg);
                slots.toolbar.type_role = Some(SpecTypeRole::Label);
                slots.filters.gap = Some(SpecGap::Lg);
                slots.filters.padding = Some(SpecPadding::Lg);
                slots.filter.type_role = Some(SpecTypeRole::Label);
                slots.footer.padding_x = Some(SpecPadding::Lg);
                slots.footer.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xs => {
                slots.toolbar.padding_x = Some(SpecPadding::Sm);
                slots.footer.padding_x = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod terminal_session {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub footer: SpecSlot,
        pub header: SpecSlot,
        pub root: SpecSlot,
        pub screen: SpecSlot,
        pub summary: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.gap = Some(SpecGap::Sm);
        slots.footer.direction = Some(SpecDirection::Row);
        slots.footer.wrap = Some(true);
        slots.footer.align = Some(SpecAlign::Center);
        slots.footer.justify = Some(SpecJustify::Between);
        slots.footer.gap = Some(SpecGap::Md);
        slots.footer.padding_x = Some(SpecPadding::Md);
        slots.footer.padding_y = Some(SpecPadding::Sm);
        slots.footer.text = Some(SpecText::InkMuted);
        slots.footer.type_role = Some(SpecTypeRole::Caption);
        slots.header.direction = Some(SpecDirection::Row);
        slots.header.wrap = Some(true);
        slots.header.align = Some(SpecAlign::Center);
        slots.header.justify = Some(SpecJustify::Between);
        slots.header.gap = Some(SpecGap::Md);
        slots.header.padding_x = Some(SpecPadding::Md);
        slots.header.padding_y = Some(SpecPadding::Sm);
        slots.header.border = Some(SpecBorder::Divider);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.root.type_role = Some(SpecTypeRole::Body);
        slots.root.overflow = Some(SpecOverflow::Hidden);
        slots.screen.padding = Some(SpecPadding::Md);
        slots.screen.text = Some(SpecText::Foreground);
        slots.screen.type_role = Some(SpecTypeRole::Caption);
        slots.screen.family = Some(SpecFamily::Code);
        slots.summary.padding = Some(SpecPadding::Md);
        slots.summary.type_role = Some(SpecTypeRole::Caption);
        slots.title.text = Some(SpecText::Foreground);
        slots.title.type_role = Some(SpecTypeRole::Caption);
        slots.title.family = Some(SpecFamily::Code);
        match props.size {
            Size::Lg => {
                slots.header.padding_x = Some(SpecPadding::Lg);
                slots.header.padding_y = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Code);
                slots.screen.padding = Some(SpecPadding::Lg);
                slots.screen.type_role = Some(SpecTypeRole::Code);
                slots.footer.padding_x = Some(SpecPadding::Lg);
                slots.footer.padding_y = Some(SpecPadding::Md);
                slots.footer.type_role = Some(SpecTypeRole::Body);
                slots.summary.padding = Some(SpecPadding::Lg);
                slots.summary.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.header.padding_x = Some(SpecPadding::Sm);
                slots.header.padding_y = Some(SpecPadding::GapMd);
                slots.screen.padding = Some(SpecPadding::Sm);
                slots.footer.padding_x = Some(SpecPadding::Sm);
                slots.footer.padding_y = Some(SpecPadding::GapMd);
                slots.summary.padding = Some(SpecPadding::Sm);
            }
            Size::Xl => {
                slots.header.gap = Some(SpecGap::Lg);
                slots.header.padding_x = Some(SpecPadding::Lg);
                slots.header.padding_y = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.weight = Some(SpecWeight::Regular);
                slots.title.tracking = Some(SpecTracking::Normal);
                slots.title.leading = Some(SpecLeading::Normal);
                slots.actions.gap = Some(SpecGap::Md);
                slots.screen.padding = Some(SpecPadding::Lg);
                slots.screen.type_role = Some(SpecTypeRole::Heading);
                slots.screen.weight = Some(SpecWeight::Regular);
                slots.screen.tracking = Some(SpecTracking::Normal);
                slots.screen.leading = Some(SpecLeading::Normal);
                slots.footer.gap = Some(SpecGap::Lg);
                slots.footer.padding_x = Some(SpecPadding::Lg);
                slots.footer.padding_y = Some(SpecPadding::Md);
                slots.footer.type_role = Some(SpecTypeRole::Body);
                slots.summary.padding = Some(SpecPadding::Lg);
                slots.summary.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.type_role = Some(SpecTypeRole::Caption);
                slots.header.gap = Some(SpecGap::Sm);
                slots.header.padding_x = Some(SpecPadding::GapMd);
                slots.header.padding_y = Some(SpecPadding::GapSm);
                slots.screen.padding = Some(SpecPadding::GapMd);
                slots.footer.gap = Some(SpecGap::Sm);
                slots.footer.padding_x = Some(SpecPadding::GapMd);
                slots.footer.padding_y = Some(SpecPadding::GapSm);
                slots.summary.padding = Some(SpecPadding::GapMd);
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
        Xl,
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
            Size::Xl => {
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
        Lg,
        Md,
        #[default]
        Sm,
        Xl,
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
            Size::Lg => {
                slots.row.min_height = Some(SpecMinHeight::ControlXl);
                slots.row.type_role = Some(SpecTypeRole::Heading);
                slots.row.weight = Some(SpecWeight::Regular);
                slots.row.tracking = Some(SpecTracking::Normal);
                slots.row.leading = Some(SpecLeading::Normal);
            }
            Size::Md => {
                slots.row.min_height = Some(SpecMinHeight::RowMd);
            }
            Size::Sm => {
                slots.row.min_height = Some(SpecMinHeight::RowSm);
            }
            Size::Xl => {
                slots.row.min_height = Some(SpecMinHeight::Control2xl);
                slots.row.type_role = Some(SpecTypeRole::Heading);
                slots.row.weight = Some(SpecWeight::Regular);
                slots.row.tracking = Some(SpecTracking::Normal);
                slots.row.leading = Some(SpecLeading::Normal);
            }
            Size::Xs => {
                slots.row.min_height = Some(SpecMinHeight::RowXs);
            }
        }
        slots
    }
}

pub mod virtual_list {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub empty: SpecSlot,
        pub root: SpecSlot,
        pub row: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.radius = Some(SpecRadius::Md);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        slots.row.min_width = Some(SpecMinWidth::Zero);
        slots.row.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
            }
            Size::Sm => {
            }
            Size::Xl => {
            }
            Size::Xs => {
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Surface {
        Bare,
        #[default]
        Card,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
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
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.legend.gap = Some(SpecGap::Lg);
            }
            Size::Md => {
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.header.gap = Some(SpecGap::Sm);
                slots.state.padding = Some(SpecPadding::Md);
                slots.legend.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.heading.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.subtitle.type_role = Some(SpecTypeRole::Body);
                slots.legend.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.header.align = Some(SpecAlign::Center);
                slots.header.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.state.padding = Some(SpecPadding::Sm);
                slots.state.type_role = Some(SpecTypeRole::Caption);
                slots.legend.gap = Some(SpecGap::Sm);
            }
        }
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
        if props.size == Size::Xs && props.surface == Surface::Card {
            slots.root.padding = Some(SpecPadding::Sm);
        }
        if props.size == Size::Sm && props.surface == Surface::Card {
            slots.root.padding = Some(SpecPadding::Sm);
        }
        if props.size == Size::Lg && props.surface == Surface::Card {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        if props.size == Size::Xl && props.surface == Surface::Card {
            slots.root.padding = Some(SpecPadding::Lg);
        }
        slots
    }
}

pub mod xml_tree {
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
        Xl,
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
            Size::Xl => {
            }
            Size::Xs => {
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
        Xl,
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
            Size::Xl => {
                slots.layout.gap = Some(SpecGap::LayoutSm);
                slots.layout.padding = Some(SpecPadding::Lg);
                slots.body.gap = Some(SpecGap::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.content.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Lg);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.content.padding = Some(SpecPadding::LayoutLg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod blog_archive {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub about: SpecSlot,
        pub arrow: SpecSlot,
        pub excerpt: SpecSlot,
        pub month: SpecSlot,
        pub number: SpecSlot,
        pub post: SpecSlot,
        pub story: SpecSlot,
        pub title: SpecSlot,
        pub year: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.about.text = Some(SpecText::InkMuted);
        slots.about.numeric = Some(SpecNumeric::Tabular);
        slots.arrow.text = Some(SpecText::InkMuted);
        slots.excerpt.text = Some(SpecText::InkMuted);
        slots.month.text = Some(SpecText::InkMuted);
        slots.number.text = Some(SpecText::InkMuted);
        slots.post.min_width = Some(SpecMinWidth::Zero);
        slots.story.direction = Some(SpecDirection::Column);
        slots.story.min_width = Some(SpecMinWidth::Zero);
        slots.title.text = Some(SpecText::Foreground);
        slots.year.text = Some(SpecText::InkMuted);
        slots.year.numeric = Some(SpecNumeric::Tabular);
        match props.size {
            Size::Lg => {
                slots.post.gap = Some(SpecGap::LayoutSm);
                slots.post.padding_x = Some(SpecPadding::Md);
                slots.post.padding_y = Some(SpecPadding::Lg);
                slots.number.type_role = Some(SpecTypeRole::Display);
                slots.month.type_role = Some(SpecTypeRole::Heading);
                slots.year.type_role = Some(SpecTypeRole::Body);
                slots.story.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.arrow.type_role = Some(SpecTypeRole::Body);
                slots.about.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Md => {
                slots.post.gap = Some(SpecGap::Lg);
                slots.post.padding_x = Some(SpecPadding::Sm);
                slots.post.padding_y = Some(SpecPadding::Lg);
                slots.number.type_role = Some(SpecTypeRole::Display);
                slots.month.type_role = Some(SpecTypeRole::Heading);
                slots.year.type_role = Some(SpecTypeRole::Caption);
                slots.story.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.arrow.type_role = Some(SpecTypeRole::Caption);
                slots.about.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.post.gap = Some(SpecGap::Md);
                slots.post.padding_x = Some(SpecPadding::Sm);
                slots.post.padding_y = Some(SpecPadding::Md);
                slots.number.type_role = Some(SpecTypeRole::Title);
                slots.month.type_role = Some(SpecTypeRole::Body);
                slots.year.type_role = Some(SpecTypeRole::Caption);
                slots.story.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
                slots.arrow.type_role = Some(SpecTypeRole::Caption);
                slots.about.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.post.gap = Some(SpecGap::LayoutMd);
                slots.post.padding_x = Some(SpecPadding::Md);
                slots.post.padding_y = Some(SpecPadding::LayoutLg);
                slots.number.type_role = Some(SpecTypeRole::Display);
                slots.month.type_role = Some(SpecTypeRole::Heading);
                slots.year.type_role = Some(SpecTypeRole::Body);
                slots.story.gap = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.arrow.type_role = Some(SpecTypeRole::Heading);
                slots.about.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.post.gap = Some(SpecGap::Md);
                slots.post.padding_x = Some(SpecPadding::GapMd);
                slots.post.padding_y = Some(SpecPadding::Sm);
                slots.number.type_role = Some(SpecTypeRole::Heading);
                slots.month.type_role = Some(SpecTypeRole::Label);
                slots.year.type_role = Some(SpecTypeRole::Caption);
                slots.story.gap = Some(SpecGap::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
                slots.arrow.type_role = Some(SpecTypeRole::Caption);
                slots.about.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod blog_carousel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub category: SpecSlot,
        pub content: SpecSlot,
        pub excerpt: SpecSlot,
        pub title: SpecSlot,
        pub track: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.category.text = Some(SpecText::InkMuted);
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.excerpt.text = Some(SpecText::Foreground);
        slots.title.text = Some(SpecText::Foreground);
        slots.track.padding_bottom = Some(SpecPadding::Sm);
        match props.size {
            Size::Lg => {
                slots.track.gap = Some(SpecGap::LayoutSm);
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.category.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Md => {
                slots.track.gap = Some(SpecGap::Lg);
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
                slots.category.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.track.gap = Some(SpecGap::Md);
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
                slots.category.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.track.gap = Some(SpecGap::LayoutMd);
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.category.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.track.gap = Some(SpecGap::Md);
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::GapMd);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
                slots.category.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod blog_hero {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub excerpt: SpecSlot,
        pub eyebrow: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.justify = Some(SpecJustify::End);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.excerpt.text = Some(SpecText::Foreground);
        slots.eyebrow.text = Some(SpecText::InkMuted);
        slots.title.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::Lg);
                slots.content.padding = Some(SpecPadding::LayoutLg);
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.eyebrow.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.content.gap = Some(SpecGap::Md);
                slots.content.padding = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.eyebrow.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.eyebrow.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.content.padding = Some(SpecPadding::Section);
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
                slots.eyebrow.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.content.padding = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
                slots.eyebrow.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod blog_summary {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub content: SpecSlot,
        pub excerpt: SpecSlot,
        pub metadata: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.content.direction = Some(SpecDirection::Column);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.excerpt.text = Some(SpecText::Foreground);
        slots.metadata.wrap = Some(true);
        slots.metadata.text = Some(SpecText::InkMuted);
        slots.title.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.content.gap = Some(SpecGap::Lg);
                slots.metadata.gap = Some(SpecGap::Md);
                slots.metadata.type_role = Some(SpecTypeRole::Body);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.content.gap = Some(SpecGap::Md);
                slots.metadata.gap = Some(SpecGap::Sm);
                slots.metadata.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.content.gap = Some(SpecGap::Md);
                slots.metadata.gap = Some(SpecGap::Sm);
                slots.metadata.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.content.gap = Some(SpecGap::Lg);
                slots.metadata.gap = Some(SpecGap::Md);
                slots.metadata.type_role = Some(SpecTypeRole::Body);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.excerpt.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.content.gap = Some(SpecGap::Sm);
                slots.metadata.gap = Some(SpecGap::Sm);
                slots.metadata.type_role = Some(SpecTypeRole::Caption);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Medium);
                slots.excerpt.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod category_chip {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub count: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.count.text = Some(SpecText::InkMuted);
        slots.count.text_align = Some(SpecTextAlign::Center);
        slots.root.align = Some(SpecAlign::Center);
        slots.root.gap = Some(SpecGap::Sm);
        slots.root.radius = Some(SpecRadius::Full);
        slots.root.border = Some(SpecBorder::ControlEdge);
        match props.size {
            Size::Lg => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlMd);
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.root.padding_x = Some(SpecPadding::Sm);
                slots.root.padding_y = Some(SpecPadding::Sm);
                slots.root.min_height = Some(SpecMinHeight::ControlSm);
                slots.root.type_role = Some(SpecTypeRole::Label);
            }
            Size::Sm => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapMd);
                slots.root.min_height = Some(SpecMinHeight::ControlXs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.padding_x = Some(SpecPadding::Md);
                slots.root.padding_y = Some(SpecPadding::Md);
                slots.root.min_height = Some(SpecMinHeight::ControlLg);
                slots.root.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.padding_x = Some(SpecPadding::GapMd);
                slots.root.padding_y = Some(SpecPadding::GapSm);
                slots.root.min_height = Some(SpecMinHeight::Control2xs);
                slots.root.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod category_chip_nav {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub list: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.list.gap = Some(SpecGap::Sm);
            }
            Size::Sm => {
                slots.list.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.list.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.list.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod contact {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub error: SpecSlot,
        pub fields: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.actions.justify = Some(SpecJustify::End);
        slots.error.text = Some(SpecText::Danger);
        slots.error.weight = Some(SpecWeight::Medium);
        slots.fields.direction = Some(SpecDirection::Column);
        slots.fields.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.error.weight = Some(SpecWeight::Medium);
                slots.fields.gap = Some(SpecGap::LayoutLg);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.error.weight = Some(SpecWeight::Medium);
                slots.fields.gap = Some(SpecGap::LayoutMd);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.error.type_role = Some(SpecTypeRole::Label);
                slots.error.weight = Some(SpecWeight::Medium);
                slots.fields.gap = Some(SpecGap::LayoutSm);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.error.type_role = Some(SpecTypeRole::Body);
                slots.error.weight = Some(SpecWeight::Medium);
                slots.fields.gap = Some(SpecGap::LayoutLg);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.error.type_role = Some(SpecTypeRole::Caption);
                slots.error.weight = Some(SpecWeight::Medium);
                slots.fields.gap = Some(SpecGap::Lg);
                slots.actions.gap = Some(SpecGap::Sm);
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
        Xl,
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
            Size::Xl => {
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::Section);
                slots.content.padding_y = Some(SpecPadding::LayoutLg);
                slots.heading.gap = Some(SpecGap::LayoutLg);
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.actions.gap = Some(SpecGap::Lg);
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

pub mod editorial_article {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub container: SpecSlot,
        pub description: SpecSlot,
        pub engagement: SpecSlot,
        pub header: SpecSlot,
        pub heading: SpecSlot,
        pub meta: SpecSlot,
        pub prose: SpecSlot,
        pub related: SpecSlot,
        pub related_heading: SpecSlot,
        pub related_intro: SpecSlot,
        pub tags: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.container.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.engagement.min_width = Some(SpecMinWidth::Zero);
        slots.header.border = Some(SpecBorder::Muted);
        slots.header.border_side = Some(SpecBorderSide::Bottom);
        slots.heading.direction = Some(SpecDirection::Column);
        slots.meta.text = Some(SpecText::InkMuted);
        slots.meta.type_role = Some(SpecTypeRole::Eyebrow);
        slots.meta.family = Some(SpecFamily::Code);
        slots.prose.min_width = Some(SpecMinWidth::Zero);
        slots.related.direction = Some(SpecDirection::Column);
        slots.related.border = Some(SpecBorder::Muted);
        slots.related.border_side = Some(SpecBorderSide::Top);
        slots.related_heading.text = Some(SpecText::Foreground);
        slots.related_intro.direction = Some(SpecDirection::Column);
        slots.tags.wrap = Some(true);
        slots.tags.border = Some(SpecBorder::Muted);
        slots.tags.border_side = Some(SpecBorderSide::Top);
        slots.tags.type_role = Some(SpecTypeRole::Eyebrow);
        slots.tags.family = Some(SpecFamily::Code);
        slots.title.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.header.padding_bottom = Some(SpecPadding::LayoutLg);
                slots.heading.gap = Some(SpecGap::LayoutSm);
                slots.heading.space_before = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.prose.padding_y = Some(SpecPadding::LayoutLg);
                slots.tags.gap = Some(SpecGap::Md);
                slots.tags.padding_top = Some(SpecPadding::LayoutLg);
                slots.engagement.space_before = Some(SpecGap::LayoutLg);
                slots.related.gap = Some(SpecGap::LayoutMd);
                slots.related.padding_top = Some(SpecPadding::LayoutLg);
                slots.related.space_before = Some(SpecGap::Section);
                slots.related_intro.gap = Some(SpecGap::LayoutSm);
                slots.related_heading.type_role = Some(SpecTypeRole::Title);
            }
            Size::Md => {
                slots.container.padding_y = Some(SpecPadding::Section);
                slots.header.padding_bottom = Some(SpecPadding::LayoutLg);
                slots.heading.gap = Some(SpecGap::LayoutSm);
                slots.heading.space_before = Some(SpecGap::LayoutMd);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.prose.padding_y = Some(SpecPadding::LayoutLg);
                slots.tags.gap = Some(SpecGap::Md);
                slots.tags.padding_top = Some(SpecPadding::Lg);
                slots.engagement.space_before = Some(SpecGap::LayoutLg);
                slots.related.gap = Some(SpecGap::LayoutMd);
                slots.related.padding_top = Some(SpecPadding::LayoutLg);
                slots.related.space_before = Some(SpecGap::Section);
                slots.related_intro.gap = Some(SpecGap::LayoutSm);
                slots.related_heading.type_role = Some(SpecTypeRole::Title);
            }
            Size::Sm => {
                slots.container.padding_y = Some(SpecPadding::Lg);
                slots.header.padding_bottom = Some(SpecPadding::Lg);
                slots.heading.gap = Some(SpecGap::Md);
                slots.heading.space_before = Some(SpecGap::LayoutSm);
                slots.title.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.prose.padding_y = Some(SpecPadding::Lg);
                slots.tags.gap = Some(SpecGap::Md);
                slots.tags.padding_top = Some(SpecPadding::Lg);
                slots.engagement.space_before = Some(SpecGap::LayoutMd);
                slots.related.gap = Some(SpecGap::LayoutSm);
                slots.related.padding_top = Some(SpecPadding::Lg);
                slots.related.space_before = Some(SpecGap::LayoutLg);
                slots.related_intro.gap = Some(SpecGap::Md);
                slots.related_heading.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xl => {
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.header.padding_bottom = Some(SpecPadding::Section);
                slots.heading.gap = Some(SpecGap::LayoutMd);
                slots.heading.space_before = Some(SpecGap::LayoutLg);
                slots.title.type_role = Some(SpecTypeRole::Display);
                slots.description.type_role = Some(SpecTypeRole::Heading);
                slots.description.weight = Some(SpecWeight::Regular);
                slots.prose.padding_y = Some(SpecPadding::Section);
                slots.tags.gap = Some(SpecGap::Lg);
                slots.tags.padding_top = Some(SpecPadding::LayoutLg);
                slots.engagement.space_before = Some(SpecGap::Section);
                slots.related.gap = Some(SpecGap::LayoutLg);
                slots.related.padding_top = Some(SpecPadding::Section);
                slots.related.space_before = Some(SpecGap::Section);
                slots.related_intro.gap = Some(SpecGap::LayoutMd);
                slots.related_heading.type_role = Some(SpecTypeRole::Title);
            }
            Size::Xs => {
                slots.container.padding_y = Some(SpecPadding::Md);
                slots.header.padding_bottom = Some(SpecPadding::Md);
                slots.heading.gap = Some(SpecGap::Sm);
                slots.heading.space_before = Some(SpecGap::Md);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.prose.padding_y = Some(SpecPadding::Md);
                slots.tags.gap = Some(SpecGap::Sm);
                slots.tags.padding_top = Some(SpecPadding::Md);
                slots.engagement.space_before = Some(SpecGap::LayoutSm);
                slots.related.gap = Some(SpecGap::Lg);
                slots.related.padding_top = Some(SpecPadding::Md);
                slots.related.space_before = Some(SpecGap::LayoutLg);
                slots.related_intro.gap = Some(SpecGap::Sm);
                slots.related_heading.type_role = Some(SpecTypeRole::Heading);
            }
        }
        slots
    }
}

pub mod faq {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub answer: SpecSlot,
        pub question: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.answer.text = Some(SpecText::InkMuted);
        slots.question.align = Some(SpecAlign::Center);
        slots.question.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.question.gap = Some(SpecGap::Md);
                slots.question.padding_y = Some(SpecPadding::Lg);
                slots.question.min_height = Some(SpecMinHeight::ControlXl);
                slots.question.type_role = Some(SpecTypeRole::Heading);
                slots.question.weight = Some(SpecWeight::Medium);
                slots.answer.padding_bottom = Some(SpecPadding::Lg);
                slots.answer.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.question.gap = Some(SpecGap::Md);
                slots.question.padding_y = Some(SpecPadding::Md);
                slots.question.min_height = Some(SpecMinHeight::ControlLg);
                slots.question.type_role = Some(SpecTypeRole::Body);
                slots.question.weight = Some(SpecWeight::Medium);
                slots.answer.padding_bottom = Some(SpecPadding::Lg);
                slots.answer.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.question.gap = Some(SpecGap::Md);
                slots.question.padding_y = Some(SpecPadding::Sm);
                slots.question.min_height = Some(SpecMinHeight::ControlMd);
                slots.question.type_role = Some(SpecTypeRole::Label);
                slots.question.weight = Some(SpecWeight::Medium);
                slots.answer.padding_bottom = Some(SpecPadding::Md);
                slots.answer.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.question.gap = Some(SpecGap::Lg);
                slots.question.padding_y = Some(SpecPadding::Lg);
                slots.question.min_height = Some(SpecMinHeight::Control2xl);
                slots.question.type_role = Some(SpecTypeRole::Title);
                slots.question.weight = Some(SpecWeight::Medium);
                slots.answer.padding_bottom = Some(SpecPadding::LayoutLg);
                slots.answer.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.question.gap = Some(SpecGap::Sm);
                slots.question.padding_y = Some(SpecPadding::GapMd);
                slots.question.min_height = Some(SpecMinHeight::ControlSm);
                slots.question.type_role = Some(SpecTypeRole::Caption);
                slots.question.weight = Some(SpecWeight::Medium);
                slots.answer.padding_bottom = Some(SpecPadding::Sm);
                slots.answer.type_role = Some(SpecTypeRole::Caption);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.content.padding = Some(SpecPadding::LayoutLg);
                slots.body.gap = Some(SpecGap::LayoutSm);
                slots.title.type_role = Some(SpecTypeRole::Title);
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
        if props.size == Size::Xl && props.variant == Variant::Compact {
            slots.content.gap = Some(SpecGap::LayoutSm);
            slots.content.padding = Some(SpecPadding::Lg);
            slots.body.gap = Some(SpecGap::Md);
            slots.title.type_role = Some(SpecTypeRole::Heading);
            slots.title.weight = Some(SpecWeight::Medium);
            slots.description.type_role = Some(SpecTypeRole::Body);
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
        Xl,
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
            Size::Xl => {
                slots.layout.gap = Some(SpecGap::Section);
                slots.story.gap = Some(SpecGap::LayoutLg);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.layout.gap = Some(SpecGap::LayoutSm);
                slots.story.gap = Some(SpecGap::Lg);
            }
        }
        match props.media_side {
            MediaSide::End => {
            }
            MediaSide::Start => {
            }
        }
        slots
    }
}

pub mod flip_card {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub controls: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.controls.justify = Some(SpecJustify::End);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod footer {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub column: SpecSlot,
        pub column_label: SpecSlot,
        pub columns: SpecSlot,
        pub container: SpecSlot,
        pub content: SpecSlot,
        pub description: SpecSlot,
        pub legal: SpecSlot,
        pub link: SpecSlot,
        pub links: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.column.direction = Some(SpecDirection::Column);
        slots.column.min_width = Some(SpecMinWidth::Zero);
        slots.column_label.text = Some(SpecText::InkMuted);
        slots.column_label.type_role = Some(SpecTypeRole::Eyebrow);
        slots.content.min_width = Some(SpecMinWidth::Zero);
        slots.description.text = Some(SpecText::InkMuted);
        slots.legal.wrap = Some(true);
        slots.legal.align = Some(SpecAlign::Center);
        slots.legal.border = Some(SpecBorder::Muted);
        slots.legal.border_side = Some(SpecBorderSide::Top);
        slots.legal.text = Some(SpecText::InkMuted);
        slots.link.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.container.gap = Some(SpecGap::LayoutLg);
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::LayoutLg);
                slots.columns.gap = Some(SpecGap::LayoutLg);
                slots.column.gap = Some(SpecGap::LayoutSm);
                slots.links.gap = Some(SpecGap::Sm);
                slots.link.padding = Some(SpecPadding::Sm);
                slots.link.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.legal.gap = Some(SpecGap::Md);
                slots.legal.padding_top = Some(SpecPadding::Md);
                slots.legal.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Md => {
                slots.container.gap = Some(SpecGap::LayoutLg);
                slots.container.padding_y = Some(SpecPadding::Section);
                slots.content.gap = Some(SpecGap::LayoutLg);
                slots.columns.gap = Some(SpecGap::LayoutMd);
                slots.column.gap = Some(SpecGap::LayoutSm);
                slots.links.gap = Some(SpecGap::Sm);
                slots.link.padding = Some(SpecPadding::Sm);
                slots.link.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.legal.gap = Some(SpecGap::Md);
                slots.legal.padding_top = Some(SpecPadding::Sm);
                slots.legal.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.container.gap = Some(SpecGap::LayoutMd);
                slots.container.padding_y = Some(SpecPadding::Lg);
                slots.content.gap = Some(SpecGap::LayoutMd);
                slots.columns.gap = Some(SpecGap::LayoutSm);
                slots.column.gap = Some(SpecGap::Md);
                slots.links.gap = Some(SpecGap::None);
                slots.link.padding = Some(SpecPadding::GapMd);
                slots.link.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.legal.gap = Some(SpecGap::Md);
                slots.legal.padding_top = Some(SpecPadding::Sm);
                slots.legal.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.container.gap = Some(SpecGap::Section);
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::Section);
                slots.columns.gap = Some(SpecGap::LayoutLg);
                slots.column.gap = Some(SpecGap::LayoutMd);
                slots.links.gap = Some(SpecGap::Md);
                slots.link.padding = Some(SpecPadding::Md);
                slots.link.type_role = Some(SpecTypeRole::Body);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.legal.gap = Some(SpecGap::Lg);
                slots.legal.padding_top = Some(SpecPadding::Md);
                slots.legal.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.container.gap = Some(SpecGap::LayoutSm);
                slots.container.padding_y = Some(SpecPadding::Md);
                slots.content.gap = Some(SpecGap::LayoutSm);
                slots.columns.gap = Some(SpecGap::Lg);
                slots.column.gap = Some(SpecGap::Sm);
                slots.links.gap = Some(SpecGap::None);
                slots.link.padding = Some(SpecPadding::GapSm);
                slots.link.type_role = Some(SpecTypeRole::Caption);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.legal.gap = Some(SpecGap::Sm);
                slots.legal.padding_top = Some(SpecPadding::GapMd);
                slots.legal.type_role = Some(SpecTypeRole::Caption);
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
        Xl,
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
            Size::Xl => {
                slots.container.padding_y = Some(SpecPadding::SectionGap);
                slots.layout.gap = Some(SpecGap::Section);
                slots.layout.padding_y = Some(SpecPadding::LayoutLg);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.container.padding_y = Some(SpecPadding::Md);
                slots.layout.gap = Some(SpecGap::LayoutSm);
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
        match props.media_frame {
            MediaFrame::Flush => {
                slots.media.radius = Some(SpecRadius::None);
            }
            MediaFrame::Rounded => {
                slots.media.radius = Some(SpecRadius::Lg);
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
        Xl,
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
            Size::Xl => {
                slots.root.min_height = Some(SpecMinHeight::Control2xl);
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
        Xl,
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
            Size::Xl => {
                slots.root.padding_y = Some(SpecPadding::SectionGap);
                slots.content.gap = Some(SpecGap::LayoutLg);
                slots.content.padding_y = Some(SpecPadding::LayoutLg);
                slots.actions.gap = Some(SpecGap::Lg);
                slots.trust.type_role = Some(SpecTypeRole::Label);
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

pub mod hover_gallery {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub panel: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.panel.min_width = Some(SpecMinWidth::Zero);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.panel.min_height = Some(SpecMinHeight::ControlXl);
            }
            Size::Md => {
                slots.panel.min_height = Some(SpecMinHeight::ControlLg);
            }
            Size::Sm => {
                slots.panel.min_height = Some(SpecMinHeight::ControlMd);
            }
            Size::Xl => {
                slots.panel.min_height = Some(SpecMinHeight::Control2xl);
            }
            Size::Xs => {
                slots.panel.min_height = Some(SpecMinHeight::ControlSm);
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
        Xl,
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
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.target.padding_y = Some(SpecPadding::LayoutLg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.target.padding_y = Some(SpecPadding::Sm);
            }
        }
        slots
    }
}

pub mod megamenu {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub action: SpecSlot,
        pub description: SpecSlot,
        pub group: SpecSlot,
        pub group_label: SpecSlot,
        pub groups: SpecSlot,
        pub link: SpecSlot,
        pub links: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        #[default]
        Lg,
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.padding_top = Some(SpecPadding::Md);
        slots.action.space_before = Some(SpecGap::LayoutMd);
        slots.description.text = Some(SpecText::InkMuted);
        slots.description.type_role = Some(SpecTypeRole::Caption);
        slots.group.min_width = Some(SpecMinWidth::Zero);
        slots.group_label.text = Some(SpecText::InkMuted);
        slots.group_label.type_role = Some(SpecTypeRole::Eyebrow);
        slots.groups.gap = Some(SpecGap::LayoutMd);
        slots.link.padding = Some(SpecPadding::Sm);
        slots.link.text = Some(SpecText::Foreground);
        slots.link.type_role = Some(SpecTypeRole::Body);
        slots.links.gap = Some(SpecGap::Sm);
        slots.links.space_before = Some(SpecGap::LayoutSm);
        match props.size {
            Size::Lg => {
            }
            Size::Md => {
                slots.links.space_before = Some(SpecGap::Lg);
            }
            Size::Sm => {
                slots.groups.gap = Some(SpecGap::LayoutSm);
                slots.links.space_before = Some(SpecGap::Md);
                slots.link.padding = Some(SpecPadding::GapMd);
                slots.link.type_role = Some(SpecTypeRole::Label);
                slots.action.padding_top = Some(SpecPadding::Sm);
                slots.action.space_before = Some(SpecGap::LayoutSm);
            }
            Size::Xl => {
                slots.groups.gap = Some(SpecGap::LayoutLg);
                slots.link.padding = Some(SpecPadding::Md);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.action.padding_top = Some(SpecPadding::Lg);
                slots.action.space_before = Some(SpecGap::LayoutLg);
            }
            Size::Xs => {
                slots.groups.gap = Some(SpecGap::Lg);
                slots.links.gap = Some(SpecGap::None);
                slots.links.space_before = Some(SpecGap::Sm);
                slots.link.padding = Some(SpecPadding::GapMd);
                slots.link.type_role = Some(SpecTypeRole::Label);
                slots.action.padding_top = Some(SpecPadding::Sm);
                slots.action.space_before = Some(SpecGap::Lg);
            }
        }
        slots
    }
}

pub mod newsletter_signup {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub description: SpecSlot,
        pub frame: SpecSlot,
        pub headline: SpecSlot,
        pub intro: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.shrink = Some(false);
        slots.description.text = Some(SpecText::InkMuted);
        slots.frame.radius = Some(SpecRadius::Lg);
        slots.frame.border = Some(SpecBorder::Muted);
        slots.headline.text = Some(SpecText::Foreground);
        slots.intro.direction = Some(SpecDirection::Column);
        slots.intro.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.intro.gap = Some(SpecGap::LayoutSm);
                slots.headline.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.frame.padding = Some(SpecPadding::Lg);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.intro.gap = Some(SpecGap::LayoutSm);
                slots.headline.type_role = Some(SpecTypeRole::Heading);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.frame.padding = Some(SpecPadding::Lg);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Sm => {
                slots.intro.gap = Some(SpecGap::Md);
                slots.headline.type_role = Some(SpecTypeRole::Body);
                slots.headline.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.frame.padding = Some(SpecPadding::Md);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.intro.gap = Some(SpecGap::LayoutMd);
                slots.headline.type_role = Some(SpecTypeRole::Title);
                slots.description.type_role = Some(SpecTypeRole::Body);
                slots.frame.padding = Some(SpecPadding::LayoutLg);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Xs => {
                slots.intro.gap = Some(SpecGap::Sm);
                slots.headline.type_role = Some(SpecTypeRole::Label);
                slots.headline.weight = Some(SpecWeight::Medium);
                slots.description.type_role = Some(SpecTypeRole::Caption);
                slots.frame.padding = Some(SpecPadding::Sm);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod perspective_carousel {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub empty: SpecSlot,
        pub viewport: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.empty.text = Some(SpecText::InkMuted);
        slots.empty.weight = Some(SpecWeight::Regular);
        slots.viewport.overflow = Some(SpecOverflow::Hidden);
        match props.size {
            Size::Lg => {
                slots.viewport.padding = Some(SpecPadding::Lg);
                slots.empty.padding = Some(SpecPadding::Lg);
                slots.empty.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.viewport.padding = Some(SpecPadding::Md);
                slots.empty.padding = Some(SpecPadding::Md);
                slots.empty.type_role = Some(SpecTypeRole::Body);
            }
            Size::Sm => {
                slots.viewport.padding = Some(SpecPadding::Sm);
                slots.empty.padding = Some(SpecPadding::Sm);
                slots.empty.type_role = Some(SpecTypeRole::Label);
            }
            Size::Xl => {
                slots.viewport.padding = Some(SpecPadding::LayoutLg);
                slots.empty.padding = Some(SpecPadding::LayoutLg);
                slots.empty.type_role = Some(SpecTypeRole::Heading);
            }
            Size::Xs => {
                slots.viewport.padding = Some(SpecPadding::GapMd);
                slots.empty.padding = Some(SpecPadding::GapMd);
                slots.empty.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod pricing {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub hint: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.hint.text = Some(SpecText::InkMuted);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.hint.type_role = Some(SpecTypeRole::Label);
                slots.hint.weight = Some(SpecWeight::Regular);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.hint.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.hint.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.hint.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.hint.type_role = Some(SpecTypeRole::Caption);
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
        Xl,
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
            Size::Xl => {
                slots.layout.gap = Some(SpecGap::Section);
                slots.copy.gap = Some(SpecGap::LayoutLg);
                slots.copy.padding = Some(SpecPadding::SectionGap);
                slots.heading.gap = Some(SpecGap::LayoutLg);
                slots.title.type_role = Some(SpecTypeRole::Display);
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

pub mod site_header {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub brand: SpecSlot,
        pub container: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.actions.align = Some(SpecAlign::Center);
        slots.actions.shrink = Some(false);
        slots.brand.align = Some(SpecAlign::Center);
        slots.brand.shrink = Some(false);
        slots.container.align = Some(SpecAlign::Center);
        slots.container.justify = Some(SpecJustify::Between);
        match props.size {
            Size::Lg => {
                slots.container.gap = Some(SpecGap::Md);
                slots.container.padding_y = Some(SpecPadding::Md);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.container.gap = Some(SpecGap::Md);
                slots.container.padding_y = Some(SpecPadding::Sm);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.container.gap = Some(SpecGap::Sm);
                slots.container.padding_y = Some(SpecPadding::GapMd);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.container.gap = Some(SpecGap::Lg);
                slots.container.padding_y = Some(SpecPadding::Lg);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.container.gap = Some(SpecGap::Sm);
                slots.container.padding_y = Some(SpecPadding::GapSm);
                slots.actions.gap = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod stack_compare {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub connector: SpecSlot,
        pub detail: SpecSlot,
        pub item: SpecSlot,
        pub layout: SpecSlot,
        pub name: SpecSlot,
        pub panel: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.connector.surface = Some(SpecSurface::Primary);
        slots.connector.border = Some(SpecBorder::Muted);
        slots.connector.text = Some(SpecText::OnPrimary);
        slots.detail.min_width = Some(SpecMinWidth::Zero);
        slots.item.justify = Some(SpecJustify::Between);
        slots.layout.min_width = Some(SpecMinWidth::Zero);
        slots.name.weight = Some(SpecWeight::Medium);
        slots.panel.direction = Some(SpecDirection::Column);
        slots.panel.min_width = Some(SpecMinWidth::Zero);
        slots.title.type_role = Some(SpecTypeRole::Eyebrow);
        match props.size {
            Size::Lg => {
                slots.layout.gap = Some(SpecGap::Lg);
                slots.panel.gap = Some(SpecGap::Lg);
                slots.panel.padding = Some(SpecPadding::Lg);
                slots.item.gap = Some(SpecGap::Lg);
                slots.item.padding_y = Some(SpecPadding::Md);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.detail.type_role = Some(SpecTypeRole::Body);
                slots.connector.square = Some(SpecBox::Control2xl);
            }
            Size::Md => {
                slots.layout.gap = Some(SpecGap::Md);
                slots.panel.gap = Some(SpecGap::Md);
                slots.panel.padding = Some(SpecPadding::Md);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::Sm);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.detail.type_role = Some(SpecTypeRole::Caption);
                slots.connector.square = Some(SpecBox::Control2xl);
            }
            Size::Sm => {
                slots.layout.gap = Some(SpecGap::Md);
                slots.panel.gap = Some(SpecGap::Md);
                slots.panel.padding = Some(SpecPadding::Sm);
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::GapMd);
                slots.name.type_role = Some(SpecTypeRole::Label);
                slots.detail.type_role = Some(SpecTypeRole::Caption);
                slots.connector.square = Some(SpecBox::ControlXl);
            }
            Size::Xl => {
                slots.layout.gap = Some(SpecGap::Lg);
                slots.panel.gap = Some(SpecGap::Lg);
                slots.panel.padding = Some(SpecPadding::LayoutLg);
                slots.item.gap = Some(SpecGap::Lg);
                slots.item.padding_y = Some(SpecPadding::Md);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.detail.type_role = Some(SpecTypeRole::Body);
                slots.connector.square = Some(SpecBox::Control2xl);
            }
            Size::Xs => {
                slots.layout.gap = Some(SpecGap::Md);
                slots.panel.gap = Some(SpecGap::Sm);
                slots.panel.padding = Some(SpecPadding::Sm);
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::GapSm);
                slots.name.type_role = Some(SpecTypeRole::Caption);
                slots.detail.type_role = Some(SpecTypeRole::Caption);
                slots.connector.square = Some(SpecBox::ControlLg);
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
        Xl,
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
            Size::Xl => {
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
        if props.layout == Layout::Band && props.size == Size::Xl {
            slots.root.padding_y = Some(SpecPadding::SectionGap);
            slots.list.gap = Some(SpecGap::Section);
            slots.list.padding_y = Some(SpecPadding::LayoutLg);
            slots.item.gap = Some(SpecGap::Md);
            slots.metric.type_role = Some(SpecTypeRole::Display);
            slots.claim.type_role = Some(SpecTypeRole::Body);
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
        if props.layout == Layout::Grid && props.size == Size::Xl {
            slots.item.gap = Some(SpecGap::Md);
            slots.item.padding = Some(SpecPadding::LayoutLg);
            slots.metric.type_role = Some(SpecTypeRole::Display);
            slots.claim.type_role = Some(SpecTypeRole::Body);
        }
        slots
    }
}

pub mod team {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub bio: SpecSlot,
        pub details: SpecSlot,
        pub name: SpecSlot,
        pub role: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.bio.text = Some(SpecText::Foreground);
        slots.details.direction = Some(SpecDirection::Column);
        slots.details.min_width = Some(SpecMinWidth::Zero);
        slots.name.text = Some(SpecText::Foreground);
        slots.role.text = Some(SpecText::InkMuted);
        match props.size {
            Size::Lg => {
                slots.details.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.role.type_role = Some(SpecTypeRole::Body);
                slots.bio.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.details.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.role.type_role = Some(SpecTypeRole::Caption);
                slots.bio.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.details.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.role.type_role = Some(SpecTypeRole::Caption);
                slots.bio.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.details.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Title);
                slots.role.type_role = Some(SpecTypeRole::Body);
                slots.bio.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.details.gap = Some(SpecGap::None);
                slots.name.type_role = Some(SpecTypeRole::Label);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.role.type_role = Some(SpecTypeRole::Caption);
                slots.bio.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod technical_list {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub code: SpecSlot,
        pub description: SpecSlot,
        pub detail: SpecSlot,
        pub item: SpecSlot,
        pub meta: SpecSlot,
        pub title: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.code.min_width = Some(SpecMinWidth::Zero);
        slots.description.min_width = Some(SpecMinWidth::Zero);
        slots.detail.direction = Some(SpecDirection::Column);
        slots.detail.min_width = Some(SpecMinWidth::Zero);
        slots.meta.min_width = Some(SpecMinWidth::Zero);
        slots.meta.type_role = Some(SpecTypeRole::Eyebrow);
        slots.title.min_width = Some(SpecMinWidth::Zero);
        match props.size {
            Size::Lg => {
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Bold);
                slots.detail.gap = Some(SpecGap::Sm);
                slots.code.type_role = Some(SpecTypeRole::Body);
                slots.code.family = Some(SpecFamily::Code);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::Md);
                slots.title.type_role = Some(SpecTypeRole::Body);
                slots.title.weight = Some(SpecWeight::Bold);
                slots.detail.gap = Some(SpecGap::Sm);
                slots.code.type_role = Some(SpecTypeRole::Caption);
                slots.code.family = Some(SpecFamily::Code);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::Sm);
                slots.title.type_role = Some(SpecTypeRole::Label);
                slots.title.weight = Some(SpecWeight::Bold);
                slots.detail.gap = Some(SpecGap::Sm);
                slots.code.type_role = Some(SpecTypeRole::Caption);
                slots.code.family = Some(SpecFamily::Code);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.item.gap = Some(SpecGap::Md);
                slots.item.padding_y = Some(SpecPadding::Lg);
                slots.title.type_role = Some(SpecTypeRole::Heading);
                slots.title.weight = Some(SpecWeight::Bold);
                slots.detail.gap = Some(SpecGap::Md);
                slots.code.type_role = Some(SpecTypeRole::Body);
                slots.code.family = Some(SpecFamily::Code);
                slots.description.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.item.gap = Some(SpecGap::Sm);
                slots.item.padding_y = Some(SpecPadding::GapMd);
                slots.title.type_role = Some(SpecTypeRole::Caption);
                slots.title.weight = Some(SpecWeight::Bold);
                slots.detail.gap = Some(SpecGap::None);
                slots.code.type_role = Some(SpecTypeRole::Caption);
                slots.code.family = Some(SpecFamily::Code);
                slots.description.type_role = Some(SpecTypeRole::Caption);
            }
        }
        slots
    }
}

pub mod terminal_demo {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub answer: SpecSlot,
        pub answer_body: SpecSlot,
        pub answer_title: SpecSlot,
        pub ask: SpecSlot,
        pub bar: SpecSlot,
        pub lines: SpecSlot,
        pub screen: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.answer.direction = Some(SpecDirection::Column);
        slots.answer.surface = Some(SpecSurface::Subtle);
        slots.answer.border = Some(SpecBorder::Muted);
        slots.answer_body.text = Some(SpecText::InkMuted);
        slots.answer_title.text = Some(SpecText::Foreground);
        slots.answer_title.weight = Some(SpecWeight::Medium);
        slots.ask.surface = Some(SpecSurface::Subtle);
        slots.bar.align = Some(SpecAlign::Center);
        slots.bar.border = Some(SpecBorder::Divider);
        slots.bar.text = Some(SpecText::InkMuted);
        slots.bar.type_role = Some(SpecTypeRole::Eyebrow);
        slots.bar.family = Some(SpecFamily::Code);
        slots.lines.direction = Some(SpecDirection::Column);
        slots.screen.family = Some(SpecFamily::Code);
        match props.size {
            Size::Lg => {
                slots.bar.gap = Some(SpecGap::Md);
                slots.bar.padding = Some(SpecPadding::Md);
                slots.screen.padding = Some(SpecPadding::Lg);
                slots.screen.type_role = Some(SpecTypeRole::Code);
                slots.lines.gap = Some(SpecGap::Sm);
                slots.ask.padding = Some(SpecPadding::Sm);
                slots.answer.gap = Some(SpecGap::Sm);
                slots.answer.padding = Some(SpecPadding::Lg);
                slots.answer.space_before = Some(SpecGap::Lg);
            }
            Size::Md => {
                slots.bar.gap = Some(SpecGap::Sm);
                slots.bar.padding = Some(SpecPadding::Sm);
                slots.screen.padding = Some(SpecPadding::Md);
                slots.screen.type_role = Some(SpecTypeRole::Caption);
                slots.lines.gap = Some(SpecGap::Sm);
                slots.ask.padding = Some(SpecPadding::Sm);
                slots.answer.gap = Some(SpecGap::Sm);
                slots.answer.padding = Some(SpecPadding::Md);
                slots.answer.space_before = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.bar.gap = Some(SpecGap::Sm);
                slots.bar.padding = Some(SpecPadding::GapMd);
                slots.screen.padding = Some(SpecPadding::Sm);
                slots.screen.type_role = Some(SpecTypeRole::Caption);
                slots.lines.gap = Some(SpecGap::Sm);
                slots.ask.padding = Some(SpecPadding::GapMd);
                slots.answer.gap = Some(SpecGap::Sm);
                slots.answer.padding = Some(SpecPadding::Sm);
                slots.answer.space_before = Some(SpecGap::Md);
            }
            Size::Xl => {
                slots.bar.gap = Some(SpecGap::Md);
                slots.bar.padding = Some(SpecPadding::Md);
                slots.screen.padding = Some(SpecPadding::Lg);
                slots.screen.type_role = Some(SpecTypeRole::Heading);
                slots.screen.weight = Some(SpecWeight::Regular);
                slots.screen.tracking = Some(SpecTracking::Normal);
                slots.screen.leading = Some(SpecLeading::Normal);
                slots.lines.gap = Some(SpecGap::Md);
                slots.ask.padding = Some(SpecPadding::Md);
                slots.answer.gap = Some(SpecGap::Md);
                slots.answer.padding = Some(SpecPadding::Lg);
                slots.answer.space_before = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.bar.gap = Some(SpecGap::Sm);
                slots.bar.padding = Some(SpecPadding::GapSm);
                slots.screen.padding = Some(SpecPadding::Sm);
                slots.screen.type_role = Some(SpecTypeRole::Caption);
                slots.lines.gap = Some(SpecGap::None);
                slots.ask.padding = Some(SpecPadding::GapSm);
                slots.answer.gap = Some(SpecGap::None);
                slots.answer.padding = Some(SpecPadding::Sm);
                slots.answer.space_before = Some(SpecGap::Sm);
            }
        }
        slots
    }
}

pub mod testimonial {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Slots {
        pub actions: SpecSlot,
        pub attribution: SpecSlot,
        pub author: SpecSlot,
        pub person: SpecSlot,
        pub quote: SpecSlot,
        pub role: SpecSlot,
        pub root: SpecSlot,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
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
        slots.attribution.direction = Some(SpecDirection::Column);
        slots.attribution.min_width = Some(SpecMinWidth::Zero);
        slots.author.text = Some(SpecText::Foreground);
        slots.person.min_width = Some(SpecMinWidth::Zero);
        slots.quote.text = Some(SpecText::Foreground);
        slots.role.text = Some(SpecText::InkMuted);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.width_full = Some(true);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.quote.type_role = Some(SpecTypeRole::Title);
                slots.attribution.gap = Some(SpecGap::Lg);
                slots.author.type_role = Some(SpecTypeRole::Body);
                slots.author.weight = Some(SpecWeight::Medium);
                slots.role.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.quote.type_role = Some(SpecTypeRole::Heading);
                slots.attribution.gap = Some(SpecGap::Md);
                slots.author.type_role = Some(SpecTypeRole::Body);
                slots.author.weight = Some(SpecWeight::Medium);
                slots.role.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Md);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Md);
                slots.quote.type_role = Some(SpecTypeRole::Body);
                slots.attribution.gap = Some(SpecGap::Md);
                slots.author.type_role = Some(SpecTypeRole::Label);
                slots.author.weight = Some(SpecWeight::Medium);
                slots.role.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.quote.type_role = Some(SpecTypeRole::Title);
                slots.attribution.gap = Some(SpecGap::Lg);
                slots.author.type_role = Some(SpecTypeRole::Heading);
                slots.role.type_role = Some(SpecTypeRole::Body);
                slots.actions.gap = Some(SpecGap::Lg);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.quote.type_role = Some(SpecTypeRole::Label);
                slots.quote.weight = Some(SpecWeight::Regular);
                slots.attribution.gap = Some(SpecGap::Sm);
                slots.author.type_role = Some(SpecTypeRole::Caption);
                slots.author.weight = Some(SpecWeight::Medium);
                slots.role.type_role = Some(SpecTypeRole::Caption);
                slots.actions.gap = Some(SpecGap::Sm);
            }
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
    pub enum Size {
        Lg,
        #[default]
        Md,
        Sm,
        Xl,
        Xs,
    }

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct Props {
        pub featured: Featured,
        pub size: Size,
    }

    pub fn resolve(props: Props) -> Slots {
        let mut slots = Slots::default();
        slots.action.direction = Some(SpecDirection::Column);
        slots.eyebrow.type_role = Some(SpecTypeRole::Eyebrow);
        slots.features.direction = Some(SpecDirection::Column);
        slots.features.grow = Some(true);
        slots.features.text = Some(SpecText::Foreground);
        slots.footnote.text = Some(SpecText::InkMuted);
        slots.heading.direction = Some(SpecDirection::Column);
        slots.price.text = Some(SpecText::Foreground);
        slots.root.direction = Some(SpecDirection::Column);
        slots.root.min_width = Some(SpecMinWidth::Zero);
        slots.root.height_full = Some(true);
        slots.root.radius = Some(SpecRadius::Lg);
        slots.root.border = Some(SpecBorder::Muted);
        slots.root.text = Some(SpecText::Foreground);
        match props.size {
            Size::Lg => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.root.padding = Some(SpecPadding::Lg);
                slots.heading.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.price.type_role = Some(SpecTypeRole::Title);
                slots.features.gap = Some(SpecGap::Md);
                slots.features.type_role = Some(SpecTypeRole::Body);
                slots.footnote.type_role = Some(SpecTypeRole::Body);
            }
            Size::Md => {
                slots.root.gap = Some(SpecGap::LayoutSm);
                slots.root.padding = Some(SpecPadding::Lg);
                slots.heading.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Heading);
                slots.price.type_role = Some(SpecTypeRole::Title);
                slots.features.gap = Some(SpecGap::Sm);
                slots.features.type_role = Some(SpecTypeRole::Body);
                slots.footnote.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Sm => {
                slots.root.gap = Some(SpecGap::Lg);
                slots.root.padding = Some(SpecPadding::Md);
                slots.heading.gap = Some(SpecGap::Sm);
                slots.name.type_role = Some(SpecTypeRole::Body);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.price.type_role = Some(SpecTypeRole::Heading);
                slots.features.gap = Some(SpecGap::Sm);
                slots.features.type_role = Some(SpecTypeRole::Caption);
                slots.footnote.type_role = Some(SpecTypeRole::Caption);
            }
            Size::Xl => {
                slots.root.gap = Some(SpecGap::LayoutMd);
                slots.root.padding = Some(SpecPadding::LayoutLg);
                slots.heading.gap = Some(SpecGap::Md);
                slots.name.type_role = Some(SpecTypeRole::Title);
                slots.price.type_role = Some(SpecTypeRole::Display);
                slots.features.gap = Some(SpecGap::Md);
                slots.features.type_role = Some(SpecTypeRole::Body);
                slots.footnote.type_role = Some(SpecTypeRole::Body);
            }
            Size::Xs => {
                slots.root.gap = Some(SpecGap::Md);
                slots.root.padding = Some(SpecPadding::Sm);
                slots.heading.gap = Some(SpecGap::None);
                slots.name.type_role = Some(SpecTypeRole::Label);
                slots.name.weight = Some(SpecWeight::Medium);
                slots.price.type_role = Some(SpecTypeRole::Heading);
                slots.features.gap = Some(SpecGap::Sm);
                slots.features.type_role = Some(SpecTypeRole::Caption);
                slots.footnote.type_role = Some(SpecTypeRole::Caption);
            }
        }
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
