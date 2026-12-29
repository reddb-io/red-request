use super::{
    Avatar, AvatarSize, Button, ButtonVariant, EmptyState, FieldSize, Skeleton, SkeletonShape, Tone, feedback, motion,
    spec_sizes::field_step,
};
use crate::{
    Appearance, IconName, SeriesRole, TextRole, TypeRole as _,
    specs::{
        alert as alert_spec, code_block as code_block_spec, icon as icon_spec, radial_content as radial_content_spec, statistic as statistic_spec,
        status_indicator as status_indicator_spec, timeline as timeline_spec,
    },
};
use gpui_kit::{
    AnyElement, App, Div, ElementId, Font, FontStyle, FontWeight, HighlightStyle, Image as GpuiImage, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement, Pixels, RenderOnce, Role, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, StyledText, TestSupportExt as _,
    TextRun, UnderlineStyle, UniformListScrollHandle, Window, base::LayoutDirection, div, font, img,
    prelude::FluentBuilder as _, px, relative,
};
use std::{rc::Rc, sync::Arc};

/// Canonical icon size vocabulary matching Web `Icon`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum IconSize {
    /// The caption glyph, the size an xs Badge or tag pairs with.
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Text,
}

/// Semantic ink for an Icon, matching Web `ICON_COLORS`. `Current` inherits
/// the surrounding text colour, so a glyph follows its control's states.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum IconColor {
    #[default]
    Current,
    Foreground,
    InkMuted,
    Primary,
    OnPrimary,
    FeedbackDangerForeground,
    FeedbackSuccessForeground,
    FeedbackWarningForeground,
    FeedbackInfoForeground,
}

/// Canonical Design System Icon wrapper over bundled Lucide glyphs.
#[derive(IntoElement)]
pub struct Icon {
    appearance: Appearance,
    name: IconName,
    size: IconSize,
    color: IconColor,
}

impl Icon {
    pub fn new(appearance: &Appearance, name: IconName) -> Self {
        Self {
            appearance: appearance.clone(),
            name,
            size: IconSize::Md,
            color: IconColor::Current,
        }
    }

    /// Replaces the glyph, by its one Design System name.
    pub fn icon(mut self, name: IconName) -> Self {
        self.name = name;
        self
    }

    pub fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    /// Strokes the glyph in a semantic ink; `Current` (default) inherits the text colour.
    pub fn color(mut self, color: IconColor) -> Self {
        self.color = color;
        self
    }

    fn pixels(&self) -> Pixels {
        icon_box(&self.appearance, self.size)
    }
}

/// An Icon size's square from the Spec: a Density icon role, or the label's glyph size for `Text`.
pub(super) fn icon_box(a: &Appearance, size: IconSize) -> Pixels {
    let size = match size {
        IconSize::Xs => icon_spec::Size::Xs,
        IconSize::Sm => icon_spec::Size::Sm,
        IconSize::Md => icon_spec::Size::Md,
        IconSize::Lg => icon_spec::Size::Lg,
        IconSize::Xl => icon_spec::Size::Xl,
        IconSize::Text => icon_spec::Size::Text,
    };
    icon_spec::resolve(icon_spec::Props { size })
        .root
        .resolve_box(a)
        .unwrap_or_else(|| a.spatial().icon_size_md())
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let palette = a.palette();
        let tone = |tone| feedback::colors(a, tone).foreground;
        let ink = match self.color {
            IconColor::Current => None,
            IconColor::Foreground => Some(palette.ink),
            IconColor::InkMuted => Some(palette.muted),
            IconColor::Primary => Some(palette.primary),
            IconColor::OnPrimary => Some(palette.on_primary),
            IconColor::FeedbackDangerForeground => Some(tone(Tone::Danger)),
            IconColor::FeedbackSuccessForeground => Some(tone(Tone::Success)),
            IconColor::FeedbackWarningForeground => Some(tone(Tone::Warning)),
            IconColor::FeedbackInfoForeground => Some(tone(Tone::Info)),
        };
        let glyph = self.name.render(self.pixels());
        match ink {
            Some(ink) => glyph.text_color(ink.gpui()),
            None => glyph,
        }
    }
}

/// The symbol height a Logo takes when the caller does not say, as the web's
/// `DEFAULT_SYMBOL_PX`: comfortable, not minimal.
const LOGO_DEFAULT_SYMBOL: Pixels = px(32.);
/// The floor under the symbol, as the web's `MINIMUM_SYMBOL_PX`. Below it the
/// wordmark's counters close up.
const LOGO_MINIMUM_SYMBOL: Pixels = px(16.);
/// Clearspace on every side, as a share of the symbol's height (the web's
/// `CLEARSPACE_RATIO`). It is the Brand's margin, so no density stop changes it.
const LOGO_CLEARSPACE_RATIO: f32 = 0.25;

/// Brand Logo placement respecting unaltered Brand Marks: the horizontal lockup,
/// its clearspace inside the box, and a `gap-sm` margin outside it, as the web Logo.
#[derive(IntoElement)]
pub struct Logo {
    appearance: Appearance,
    height: Pixels,
}

impl Logo {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            height: LOGO_DEFAULT_SYMBOL,
        }
    }

    /// The symbol's height. Below [LOGO_MINIMUM_SYMBOL] is a dev error, as the web's
    /// `LogoTooSmallError`; a release build draws the minimum instead.
    pub fn height(mut self, height: Pixels) -> Self {
        debug_assert!(
            height >= LOGO_MINIMUM_SYMBOL,
            "Logo: a {height:?} symbol is below the 16px minimum"
        );
        self.height = height.max(LOGO_MINIMUM_SYMBOL);
        self
    }
}

impl RenderOnce for Logo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // The box is the Mark plus its clearspace, so nothing can sit inside the
        // clearspace; the margin is the web's `m-[gap-sm]`.
        div()
            .flex_none()
            .m(self.appearance.spatial().gap_sm())
            .p(self.height * LOGO_CLEARSPACE_RATIO)
            .child(self.appearance.brand_mark_at(self.height).into_any_element())
    }
}

/// Accessible image container with fit and explicit aspect-ratio reservation.
#[derive(IntoElement)]
pub struct Image {
    source: Arc<GpuiImage>,
    alt: SharedString,
    decorative: bool,
    fit: ObjectFit,
    width: Option<Pixels>,
    height: Option<Pixels>,
}

impl Image {
    pub fn new(source: Arc<GpuiImage>, alt: impl Into<SharedString>) -> Self {
        Self {
            source,
            alt: alt.into(),
            decorative: false,
            fit: ObjectFit::Cover,
            width: None,
            height: None,
        }
    }

    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    pub fn fit(mut self, fit: ObjectFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn size(mut self, width: Pixels, height: Pixels) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    /// As wide as the place it stands in, unless the caller sized it; its height keeps its shape.
    pub(crate) fn across(mut self, width: Pixels) -> Self {
        self.width.get_or_insert(width);
        self
    }
}

impl RenderOnce for Image {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut el = img(self.source).object_fit(self.fit);
        if let Some(w) = self.width {
            el = el.w(w);
        }
        if let Some(h) = self.height {
            el = el.h(h);
        }
        let box_el = div().overflow_hidden().child(el);
        if !self.decorative && !self.alt.is_empty() {
            box_el
                .id(SharedString::from(format!("image:{}", self.alt)))
                .test_support()
                .aria_label(self.alt)
                .into_any_element()
        } else {
            box_el.into_any_element()
        }
    }
}

/// The point of a box an [`Indicator`]'s mark is centred on, as the web's
/// `INDICATOR_POSITIONS`. The start is where the line of text starts from.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum IndicatorPosition {
    TopStart,
    TopCenter,
    #[default]
    TopEnd,
    MiddleStart,
    MiddleEnd,
    BottomStart,
    BottomCenter,
    BottomEnd,
}

impl IndicatorPosition {
    /// How far across and down the box the point is, as shares of its width and height.
    fn point(self, rtl: bool) -> (f32, f32) {
        let (across, down) = match self {
            Self::TopStart => (0., 0.),
            Self::TopCenter => (0.5, 0.),
            Self::TopEnd => (1., 0.),
            Self::MiddleStart => (0., 0.5),
            Self::MiddleEnd => (1., 0.5),
            Self::BottomStart => (0., 1.),
            Self::BottomCenter => (0.5, 1.),
            Self::BottomEnd => (1., 1.),
        };
        (if rtl { 1. - across } else { across }, down)
    }
}

/// Centres a mark on the edge of what it marks: a Badge, a StatusIndicator, or the dot or the
/// short count it draws itself.
#[derive(IntoElement)]
pub struct Indicator {
    appearance: Appearance,
    tone: Tone,
    label: Option<SharedString>,
    marker: Option<AnyElement>,
    position: IndicatorPosition,
    children: crate::Children,
}

impl Indicator {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            tone: Tone::Info,
            label: None,
            marker: None,
            position: IndicatorPosition::TopEnd,
            children: crate::Children::new(),
        }
    }

    /// The colour of the dot or the count it draws itself.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Draws a short count in place of the dot.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The application's own mark, usually a Badge or a StatusIndicator, in place of the dot.
    pub fn marker(mut self, marker: impl IntoElement) -> Self {
        self.marker = Some(marker.into_any_element());
        self
    }

    /// Where the mark is centred on the box of the children. Defaults to `TopEnd`.
    pub fn position(mut self, position: IndicatorPosition) -> Self {
        self.position = position;
        self
    }
}

impl ParentElement for Indicator {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Indicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let c = feedback::colors(a, self.tone);
        let marker = if let Some(marker) = self.marker {
            div().child(marker)
        } else if let Some(label) = self.label {
            div()
                .px(a.spatial().gap_sm())
                .rounded(px(9999.))
                .bg(c.foreground.gpui())
                .text_color(a.palette().on_primary.gpui())
                .type_role_tight(a, TextRole::Caption)
                .child(label)
        } else {
            div()
                .size(status_dot_size(a))
                .rounded(px(9999.))
                .bg(c.foreground.gpui())
        };
        // A box of no size at the point, whose one child is centred on it whatever its own size.
        let (across, down) = self.position.point(LayoutDirection::global(cx).is_rtl());
        let point = div().absolute().left(relative(across)).top(relative(down)).size_0().flex().items_center().justify_center();
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .children(self.children)
            .child(point.child(marker.flex_none()))
    }
}

/// Inline status dot paired with a readable label using Feedback Roles.
#[derive(IntoElement)]
pub struct StatusIndicator {
    appearance: Appearance,
    id: Option<ElementId>,
    tone: Tone,
    label: SharedString,
    show_label: bool,
    size: FieldSize,
}

impl StatusIndicator {
    pub fn new(appearance: &Appearance, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            tone: Tone::Neutral,
            label: label.into(),
            show_label: true,
            size: FieldSize::default(),
        }
    }

    /// Whether the label is drawn beside the mark. Give a hidden one an [`Self::id`], so assistive
    /// technology still reads it: the color alone says nothing to it.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Names the status across frames, so its mark pops when the tone changes, as the web's does.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The size of the mark and its label together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

/// The dot at its default size, half the medium icon at this Density, as the web's.
pub(crate) fn status_dot_size(appearance: &Appearance) -> Pixels {
    let spec = status_indicator_spec::resolve(status_indicator_spec::Props::default());
    spec.mark.resolve_box(appearance).unwrap_or(px(8.))
}

/// What a browser sets on the line beside other text: the foot of a [`StatusIndicator`]'s mark.
pub(crate) fn status_base(appearance: &Appearance, size: FieldSize) -> Pixels {
    let slots = status_indicator_spec::resolve(status_indicator_spec::Props { size: field_step!(status_indicator_spec, size) });
    (slots.root.resolve_line_height(appearance).unwrap_or_default() + slots.mark.resolve_box(appearance).unwrap_or(px(8.))) / 2.
}

/// The text role of a [`StatusIndicator`] at `size`, and the room its mark takes before the words.
pub(crate) fn status_type(appearance: &Appearance, size: FieldSize) -> (TextRole, Pixels) {
    let slots = status_indicator_spec::resolve(status_indicator_spec::Props { size: field_step!(status_indicator_spec, size) });
    let mark = slots.mark.resolve_box(appearance).unwrap_or(px(8.));
    (slots.root.resolve_role(appearance).unwrap_or(TextRole::Label), mark + slots.root.resolve_gap(appearance).unwrap_or_default())
}

/// The dot alone, for a composite that writes the label itself.
pub(crate) fn status_dot(appearance: &Appearance, tone: Tone) -> impl IntoElement + use<> {
    status_mark(appearance, tone, status_dot_size(appearance), 1.)
}

/// A dot `size` across drawn at `pop` of it; the space it takes stays `size`.
pub(crate) fn status_mark(appearance: &Appearance, tone: Tone, size: Pixels, pop: f32) -> Div {
    // The web mark: the tone's text-grade fill ringed by its edge stop; neutral is the
    // muted ink ringed by the control edge.
    let (fill, edge) = match tone {
        Tone::Neutral => (appearance.palette().muted, appearance.workspace_colors().edge),
        tone => {
            let colors = feedback::colors(appearance, tone);
            (colors.foreground, colors.border)
        }
    };
    div()
        .flex_none()
        .size(size * pop)
        .m(-size * ((pop - 1.) / 2.))
        .rounded(px(9999.))
        .border_1()
        .border_color(edge.gpui())
        .bg(fill.gpui())
}

impl RenderOnce for StatusIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's mark, text and the pairing between them, drawn the same on the web at each
        // size: the mark stands in for the label, so it pairs with it as a glyph does.
        let slots = status_indicator_spec::resolve(status_indicator_spec::Props {
            size: field_step!(status_indicator_spec, self.size),
        });
        let pop = self.id.clone().map_or(1., |id| {
            motion::changed_scale(a, ElementId::from((id, "mark")), self.tone as u64, window, cx)
        });
        let status = slots
            .root
            .apply(div(), a)
            .flex_row()
            .max_w_full()
            .child(status_mark(a, self.tone, slots.mark.resolve_box(a).unwrap_or(px(8.)), pop));
        match self.id {
            _ if self.show_label => status.child(slots.label.apply_text(div(), a).child(self.label)).into_any_element(),
            Some(id) => status.id(id).test_support().role(Role::Image).aria_label(self.label).into_any_element(),
            None => status.into_any_element(),
        }
    }
}

/// What a [`Statistic`] reads: a number it writes itself, or a text already written.
#[derive(Clone, Debug, PartialEq)]
pub enum StatisticValue {
    /// Its digits are grouped and its decimals kept ("1,200", "99.97"), or it is written by
    /// [`Statistic::format_value`].
    Number(f64),
    /// Shown as it is.
    Text(SharedString),
}

macro_rules! statistic_value {
    ($($number:ty),*; $($text:ty),*) => {
        $(impl From<$number> for StatisticValue {
            fn from(value: $number) -> Self {
                Self::Number(value as f64)
            }
        })*
        $(impl From<$text> for StatisticValue {
            fn from(value: $text) -> Self {
                Self::Text(value.into())
            }
        })*
    };
}

statistic_value!(f64, f32, i32, u32, i64, u64, usize; &'static str, String, SharedString);

/// Standalone metric readout: a muted label over a prominent mono figure, with an
/// optional supporting text, as the web's Statistic.
#[derive(IntoElement)]
pub struct Statistic {
    appearance: Appearance,
    id: Option<ElementId>,
    label: SharedString,
    value: StatisticValue,
    format: Option<Box<dyn Fn(f64) -> SharedString>>,
    description: Option<SharedString>,
    animate: bool,
    count: bool,
    size: FieldSize,
}

impl Statistic {
    /// `value` is a number, whose digits are grouped, or a text that is shown as it is.
    pub fn new(
        appearance: &Appearance,
        label: impl Into<SharedString>,
        value: impl Into<StatisticValue>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            label: label.into(),
            value: value.into(),
            format: None,
            description: None,
            animate: false,
            count: false,
            size: FieldSize::default(),
        }
    }

    /// Names the reading, which [`Self::count`] and [`Self::animate`] follow across frames and
    /// assistive technology reads as one. Unset, they follow the label.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Writes a number in place of grouping its digits. A text is shown as it is.
    pub fn format_value(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// The size of the label, the figure and the supporting text together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Supporting text under the reading, such as a period or a comparison.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Dims the figure for a moment each time it changes. Calm and reduced motion change it at
    /// once.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// Counts a number toward each new value instead of jumping, keeping its speed when the value
    /// moves mid-count. The accessible value stays the final one. Calm and reduced motion show it
    /// at once.
    pub fn count(mut self, count: bool) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for Statistic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let write = |value: f64| self.format.as_ref().map_or_else(|| super::format_statistic_value(value), |format| format(value));
        let written = match &self.value {
            StatisticValue::Number(value) => write(*value),
            StatisticValue::Text(text) => text.clone(),
        };
        let followed = self.id.clone().unwrap_or_else(|| self.label.clone().into());
        let shown = match self.value {
            StatisticValue::Number(target) if self.count && target.is_finite() => {
                let reading = motion::count_toward(followed.clone(), target, a, window, cx);
                // Hold the target's decimals so a count toward 12 reads 7, 8, 9.
                let digits = format!("{target}").split('.').nth(1).map_or(0, |d| d.len().min(4));
                let scale = 10f64.powi(digits as i32);
                write((reading * scale).round() / scale)
            }
            _ => written.clone(),
        };
        let dimmed = self.animate.then(|| motion::refreshed(a, followed, &written, window, cx)).flatten();
        // The web's DescriptionList pair, label over value at every width: the Spec's label,
        // figure and support, drawn the same on the web at each size.
        let slots = statistic_spec::resolve(statistic_spec::Props { size: field_step!(statistic_spec, self.size) });
        let reading = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(slots.root.resolve_gap(a).unwrap_or_default())
            .child(slots.label.apply_text(div(), a).child(self.label.clone()))
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(slots.detail.resolve_gap(a).unwrap_or_default())
                    .child(
                        slots
                            .value
                            .apply_text(div(), a)
                            .when_some(dimmed, |value, opacity| value.opacity(opacity))
                            .child(shown),
                    )
                    .when_some(self.description, |detail, description| {
                        detail.child(slots.description.apply_text(div(), a).child(description))
                    }),
            );
        match self.id {
            Some(id) => {
                reading.id(id).test_support().role(Role::Group).aria_label(self.label).aria_value(written).into_any_element()
            }
            None => reading.into_any_element(),
        }
    }
}

/// What a ring holds in its centre, as the web's: who or what it measures, the reading and its
/// unit, one under the other. Give a larger ring a larger `size`.
#[derive(IntoElement)]
pub struct RadialContent {
    appearance: Appearance,
    value: SharedString,
    title: Option<SharedString>,
    description: Option<SharedString>,
    avatar: Option<Avatar>,
    size: FieldSize,
}

impl RadialContent {
    /// `value` is the current reading, already formatted.
    pub fn new(appearance: &Appearance, value: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            value: value.into(),
            title: None,
            description: None,
            avatar: None,
            size: FieldSize::Md,
        }
    }

    /// A short name over the reading.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The supporting measurement or unit under the reading.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Who or what the ring represents, drawn at the content's own size.
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// The size of the Avatar, the reading and the lines around it, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for RadialContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = radial_content_spec::resolve(radial_content_spec::Props { size: field_step!(radial_content_spec, self.size) });
        // The web's `RADIAL_AVATAR_SIZES`.
        let portrait = match self.size {
            FieldSize::Xs | FieldSize::Sm => AvatarSize::ExtraSmall,
            FieldSize::Md => AvatarSize::Small,
            FieldSize::Lg => AvatarSize::Medium,
            FieldSize::Xl => AvatarSize::Large,
        };
        slots
            .root
            .apply(div(), a)
            .max_w_full()
            .font_family(a.sans_family())
            .children(self.avatar.map(|avatar| avatar.size(portrait)))
            .children(self.title.map(|title| slots.title.apply_text(div(), a).max_w_full().child(title)))
            .child(slots.value.apply_text(div(), a).max_w_full().child(self.value))
            .children(self.description.map(|line| slots.description.apply_text(div(), a).max_w_full().child(line)))
    }
}

/// Collection state machine shared across views.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ContentStateKind {
    Loading,
    Empty,
    Error(SharedString),
    #[default]
    Ready,
}

/// One region that is loading, empty, failed or ready, as the web's ContentState: a
/// Skeleton in the content's own shape while it loads, an unframed EmptyState, a danger
/// Alert with an optional retry, or the children.
#[derive(IntoElement)]
pub struct ContentState {
    appearance: Appearance,
    id: ElementId,
    state: ContentStateKind,
    label: Option<SharedString>,
    height: Option<Pixels>,
    shape: SkeletonShape,
    rows: Option<usize>,
    columns: Option<usize>,
    animated: bool,
    empty_title: SharedString,
    empty_description: Option<SharedString>,
    loading_label: Option<SharedString>,
    announcement: Option<SharedString>,
    retry_label: SharedString,
    on_retry: Option<std::rc::Rc<dyn Fn(&gpui_kit::ClickEvent, &mut Window, &mut App)>>,
    loading: Option<AnyElement>,
    empty: Option<AnyElement>,
    failure: Option<Box<dyn FnOnce(SharedString) -> AnyElement>>,
    size: FieldSize,
    children: crate::Children,
}

impl ContentState {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, state: ContentStateKind) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            state,
            label: None,
            height: None,
            shape: SkeletonShape::Rectangle,
            rows: None,
            columns: None,
            animated: true,
            empty_title: "No results".into(),
            empty_description: None,
            loading_label: None,
            announcement: None,
            retry_label: "Retry".into(),
            on_retry: None,
            loading: None,
            empty: None,
            failure: None,
            size: FieldSize::default(),
            children: crate::Children::new(),
        }
    }

    /// The size of the Skeleton, the empty state, the error and its retry action, relative to
    /// Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Names the region, as the web's `label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Keeps this height in every state, so the page does not move when content arrives.
    /// The Skeleton fills it and longer content scrolls inside it.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// The Skeleton's silhouette: the content's own shape. A rectangle by default.
    pub fn shape(mut self, shape: SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    /// The Skeleton's rows. Unset, it fills a [`Self::height`] or draws its own five.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// The Skeleton's columns, for a table or a heatmap.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns);
        self
    }

    /// Whether the Skeleton pulses. `true` by default.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// The empty state's title, "No results" by default.
    pub fn empty_title(mut self, title: impl Into<SharedString>) -> Self {
        self.empty_title = title.into();
        self
    }

    /// Text under the empty state's title.
    pub fn empty_description(mut self, description: impl Into<SharedString>) -> Self {
        self.empty_description = Some(description.into());
        self
    }

    /// What assistive technology hears while the region loads, after the region's name.
    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = Some(label.into());
        self
    }

    /// What assistive technology hears for the state now shown, in place of the region's name and
    /// its state. An empty text says nothing. An error speaks through its own alert.
    pub fn announcement(mut self, announcement: impl Into<SharedString>) -> Self {
        self.announcement = Some(announcement.into());
        self
    }

    /// What the live line says, as the web's `contentStateSemantics`.
    fn announced(&self) -> SharedString {
        if let Some(announcement) = &self.announcement {
            return announcement.clone();
        }
        let named = |state: &str| match &self.label {
            Some(label) => format!("{label}: {state}").into(),
            None => SharedString::from(state.to_owned()),
        };
        match self.state {
            ContentStateKind::Loading => match &self.loading_label {
                Some(loading) => named(loading),
                None if self.label.is_some() => named("loading"),
                None => "Loading".into(),
            },
            ContentStateKind::Empty => named(&self.empty_title),
            ContentStateKind::Ready if self.label.is_some() => named("loaded"),
            ContentStateKind::Ready | ContentStateKind::Error(_) => SharedString::default(),
        }
    }

    /// The retry button's text, "Retry" by default.
    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// Adds a retry button under the error.
    pub fn on_retry(
        mut self,
        handler: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(std::rc::Rc::new(handler));
        self
    }

    /// A loading composition in place of the Skeleton. Keep it decorative.
    pub fn loading(mut self, loading: impl IntoElement) -> Self {
        self.loading = Some(loading.into_any_element());
        self
    }

    /// An empty composition in place of the EmptyState.
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// An error composition in place of the Alert and its retry. It receives the message and says
    /// it itself.
    pub fn failure<E: IntoElement>(mut self, failure: impl FnOnce(SharedString) -> E + 'static) -> Self {
        self.failure = Some(Box::new(move |message| failure(message).into_any_element()));
        self
    }
}

impl ParentElement for ContentState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContentState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        // What a request brought comes in as a new row does. The loading drawing and a region
        // that was already settled when it was first drawn are simply there.
        let outcome = match self.state {
            ContentStateKind::Loading => "loading",
            ContentStateKind::Empty => "empty",
            ContentStateKind::Error(_) => "error",
            ContentStateKind::Ready => "ready",
        };
        let arrival = motion::text_arrival(part("outcome"), outcome, a, window, cx)
            .filter(|_| self.state != ContentStateKind::Loading);
        let said = super::parts::spoken(part("announcement"), self.announced());
        let region = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .when_some(self.label, |region, label| region.aria_label(label))
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .when_some(self.height, |region, height| region.h(height).overflow_y_scroll())
            .when_some(arrival, |region, frame| region.relative().top(frame.offset).opacity(frame.opacity))
            .child(said);
        match self.state {
            ContentStateKind::Loading => region
                .child(self.loading.unwrap_or_else(|| {
                    let mut skeleton = Skeleton::new(a, part("skeleton"))
                        .shape(self.shape)
                        .size(self.size)
                        .animated(self.animated);
                    if let Some(columns) = self.columns {
                        skeleton = skeleton.columns(columns);
                    }
                    match (self.rows, self.height) {
                        (Some(rows), _) => skeleton.rows(rows),
                        (None, Some(_)) => skeleton.fill(),
                        (None, None) => skeleton,
                    }
                    .into_any_element()
                }))
                .into_any_element(),
            ContentStateKind::Empty => region
                .child(self.empty.unwrap_or_else(|| {
                    EmptyState::new(a, part("empty"), self.empty_title)
                        .size(self.size)
                        .bordered(false)
                        .when_some(self.empty_description, |state, text| state.description(text))
                        .into_any_element()
                }))
                .into_any_element(),
            ContentStateKind::Error(message) if self.failure.is_some() => {
                region.children(self.failure.map(|failure| failure(message))).into_any_element()
            }
            ContentStateKind::Error(message) => region
                .child(
                    super::Alert::new(a, part("error"), message)
                        .tone(Tone::Danger)
                        .size(field_step!(alert_spec, self.size)),
                )
                .when_some(self.on_retry, |region, retry| {
                    region.child(
                        div().flex().mt(a.spatial().gap_sm()).child(
                            super::Button::new(a, part("retry"), self.retry_label)
                                .variant(super::ButtonVariant::Secondary)
                                .size(self.size.header())
                                .on_click(move |event, window, cx| retry(event, window, cx)),
                        ),
                    )
                })
                .into_any_element(),
            ContentStateKind::Ready => region.children(self.children).into_any_element(),
        }
    }
}

/// Clips overflowing content at a bounded max height.
#[derive(IntoElement)]
pub struct ContentMask {
    max_height: Pixels,
    children: crate::Children,
}

impl ContentMask {
    pub fn new(max_height: Pixels) -> Self {
        Self {
            max_height,
            children: crate::Children::new(),
        }
    }
}

impl ParentElement for ContentMask {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContentMask {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .min_w_0()
            .max_h(self.max_height)
            .overflow_hidden()
            .children(self.children)
    }
}

/// Monospaced code presentation block with optional language label and sunken elevation.
#[derive(IntoElement)]
pub struct CodeBlock {
    appearance: Appearance,
    id: ElementId,
    code: SharedString,
    language: Option<SharedString>,
    virtualized: bool,
    line_numbers: bool,
    size: FieldSize,
    flush: bool,
    toolbar: bool,
    copy_label: SharedString,
    copied_label: SharedString,
    query: SharedString,
    highlight: Option<Vec<std::ops::Range<usize>>>,
    current_match: Option<usize>,
    syntax: std::rc::Rc<[(std::ops::Range<usize>, SyntaxKind)]>,
}

/// A grammar's token kind with a Syntax Role, the web's `CODE_TOKEN_CLASSES`.
/// Each paints the same `--reddb-color-syntax-<role>`: a Series Role's copy,
/// held to 4.5:1 on every ground in every Theme, or muted ink for a comment.
/// The keyword is magenta and semibold, apart from the house red, which means
/// danger or the one accent mark a view keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxKind {
    Keyword,
    Type,
    Function,
    String,
    Number,
    Comment,
}

impl SyntaxKind {
    /// The kind a web grammar names (`keyword`, `type`, `function`, `string`,
    /// `number`, `comment`); `None` for a kind that reads as plain text.
    pub fn from_kind(kind: &str) -> Option<Self> {
        Some(match kind {
            "keyword" => Self::Keyword,
            "type" => Self::Type,
            "function" => Self::Function,
            "string" => Self::String,
            "number" => Self::Number,
            "comment" => Self::Comment,
            _ => return None,
        })
    }

    /// The Series Role whose copy the kind borrows, as `packages/theme/src/syntax.ts`.
    fn series(self) -> Option<SeriesRole> {
        match self {
            Self::Keyword => Some(SeriesRole::Six),
            Self::Type => Some(SeriesRole::One),
            Self::Function => Some(SeriesRole::Four),
            Self::String => Some(SeriesRole::Three),
            Self::Number => Some(SeriesRole::Two),
            Self::Comment => None,
        }
    }

    pub(crate) fn style(self, a: &Appearance) -> HighlightStyle {
        let color = match self.series() {
            // An export older than the series copy keeps the ink.
            Some(role) => a.series_text_color(role).unwrap_or(a.palette().ink),
            None => a.palette().muted,
        };
        HighlightStyle {
            color: Some(color.gpui()),
            font_weight: (self == Self::Keyword).then(|| a.semibold_weight()),
            font_style: (self == Self::Comment).then_some(FontStyle::Italic),
            ..Default::default()
        }
    }
}

/// Every match of `query` in `code`, in order and never overlapping, as byte ranges:
/// a literal search where ASCII letters ignore case, the same as the web's
/// `codeMatchRanges`. An empty query matches nothing. Use it for a "2 of 5" count.
pub fn code_matches(code: &str, query: &str) -> Vec<std::ops::Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    let (hay, needle) = (code.to_ascii_lowercase(), query.to_ascii_lowercase());
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = hay[from..].find(&needle) {
        let start = from + at;
        found.push(start..start + needle.len());
        from = start + needle.len();
    }
    found
}

/// One code line with its syntax and its search marks: each token in its Syntax
/// Role, every match in the Highlight's mark fill over it, the current one also
/// bold over a warning underline, as the web's CodeBlock.
fn code_line(
    a: &Appearance,
    text: &str,
    line: std::ops::Range<usize>,
    syntax: &[(std::ops::Range<usize>, SyntaxKind)],
    matches: &[std::ops::Range<usize>],
    current: Option<usize>,
) -> StyledText {
    // Both lists are in order and not overlapping; keep what touches this line, in its offsets.
    let local = |r: &std::ops::Range<usize>| r.start.max(line.start) - line.start..r.end.min(line.end) - line.start;
    let tokens = syntax
        .iter()
        .skip_while(|(r, _)| r.end <= line.start)
        .take_while(|(r, _)| r.start < line.end)
        .map(|(r, kind)| (local(r), *kind))
        .filter(|(r, _)| !r.is_empty())
        .collect::<Vec<_>>();
    let marks = matches
        .iter()
        .enumerate()
        .skip_while(|(_, m)| m.end <= line.start)
        .take_while(|(_, m)| m.start < line.end)
        .map(|(index, m)| (local(m), current == Some(index)))
        .filter(|(r, _)| !r.is_empty())
        .collect::<Vec<_>>();
    let source = SharedString::from(text.to_owned());
    if tokens.is_empty() && marks.is_empty() {
        return StyledText::new(source);
    }
    // Cut the line wherever a token or a mark starts or ends, and style each piece
    // by what covers it: the token's role, then the mark over it.
    let mut cuts = tokens
        .iter()
        .map(|(r, _)| r)
        .chain(marks.iter().map(|(r, _)| r))
        .flat_map(|r| [r.start, r.end])
        .collect::<Vec<_>>();
    cuts.sort_unstable();
    cuts.dedup();
    let covers = |r: &std::ops::Range<usize>, piece: &std::ops::Range<usize>| r.start <= piece.start && piece.end <= r.end;
    let mark = feedback::colors(a, Tone::Warning);
    let highlights = cuts
        .windows(2)
        .filter_map(|pair| {
            let piece = pair[0]..pair[1];
            let token = tokens.iter().find(|(r, _)| covers(r, &piece)).map(|(_, kind)| *kind);
            let matched = marks.iter().find(|(r, _)| covers(r, &piece)).map(|(_, current)| *current);
            if token.is_none() && matched.is_none() {
                return None;
            }
            let mut style = token.map(|kind| kind.style(a)).unwrap_or_default();
            if let Some(current) = matched {
                style.background_color = Some(mark.surface.gpui());
                style.color = Some(a.palette().ink.gpui());
                if current {
                    style.font_weight = Some(FontWeight::BOLD);
                    style.underline = Some(UnderlineStyle {
                        color: Some(mark.foreground.gpui()),
                        thickness: px(2.),
                        wavy: false,
                    });
                }
            }
            Some((piece, style))
        })
        .collect::<Vec<_>>();
    StyledText::new(source).with_highlights(highlights)
}

/// A virtualized CodeBlock's line index, kept per block and rebuilt only when
/// the body changes, so a block rebuilt every frame does not rescan it.
#[derive(Default)]
struct CodeLines {
    source: SharedString,
    ranges: std::rc::Rc<[std::ops::Range<usize>]>,
    longest: usize,
}

impl CodeLines {
    fn holds(&self, code: &SharedString) -> bool {
        self.source.as_ptr() == code.as_ptr() && self.source.len() == code.len()
    }

    fn index(code: SharedString) -> Self {
        let mut ranges = Vec::new();
        let mut start = 0;
        for (at, byte) in code.bytes().enumerate() {
            if byte == b'\n' {
                ranges.push(start..at);
                start = at + 1;
            }
        }
        if start < code.len() || ranges.is_empty() {
            ranges.push(start..code.len());
        }
        for range in &mut ranges {
            if range.end > range.start && code.as_bytes()[range.end - 1] == b'\r' {
                range.end -= 1;
            }
        }
        let longest = ranges
            .iter()
            .enumerate()
            .max_by_key(|(_, range)| code[(*range).clone()].chars().count())
            .map_or(0, |(index, _)| index);
        Self { source: code, ranges: ranges.into(), longest }
    }
}

impl CodeBlock {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        code: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            code: code.into(),
            language: None,
            virtualized: false,
            line_numbers: false,
            size: FieldSize::default(),
            flush: false,
            toolbar: true,
            copy_label: "Copy code".into(),
            copied_label: "Copied".into(),
            query: SharedString::default(),
            highlight: None,
            current_match: None,
            syntax: Vec::new().into(),
        }
    }

    /// Paints a grammar's tokens in their Syntax Roles, as the web's `grammar`:
    /// byte ranges into the code, in order and not overlapping. A web grammar's
    /// kinds map through [`SyntaxKind::from_kind`]; uncovered text keeps the ink.
    pub fn syntax(mut self, tokens: impl IntoIterator<Item = (std::ops::Range<usize>, SyntaxKind)>) -> Self {
        self.syntax = tokens.into_iter().collect::<Vec<_>>().into();
        self
    }

    /// Numbers each line in a decorative gutter in the faint ink, as the web's `lineNumbers`.
    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// The size of the code, the language, the insets and the copy Button, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Draws no frame or radius, for a block that fills a well whose ground and
    /// edges are already drawn (a response pane), as the web's `flush`.
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }

    /// Shows the toolbar (the language and the copy Button over a rule), as the
    /// web's `toolbar`. On by default; off for a pane that already offers copy.
    pub fn toolbar(mut self, toolbar: bool) -> Self {
        self.toolbar = toolbar;
        self
    }

    /// The copy Button's label, and the one it shows once the code is copied,
    /// as the web's `copyLabel` and `copiedLabel`.
    pub fn copy_labels(mut self, copy: impl Into<SharedString>, copied: impl Into<SharedString>) -> Self {
        self.copy_label = copy.into();
        self.copied_label = copied.into();
        self
    }

    /// Marks every match of a literal search (ASCII letters ignore case) in the
    /// Highlight's mark fill. [`code_matches`] gives the same matches for a count.
    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = query.into();
        self
    }

    /// Marks these byte ranges instead of a query's matches, in order and not overlapping.
    pub fn highlight(mut self, ranges: Vec<std::ops::Range<usize>>) -> Self {
        self.highlight = Some(ranges);
        self
    }

    /// Emphasises the match at this index (bold over a warning underline) and, in a
    /// virtualized block, scrolls its line into view when it changes.
    pub fn current_match(mut self, index: usize) -> Self {
        self.current_match = Some(index);
        self
    }

    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Draws only the lines in view, for a long body, as `HexViewer::virtualized`.
    /// Each line is one `row_code` row (its text's own line at `Xs` and `Xl`) that does not wrap, and the lines scroll
    /// sideways when the longest is wider than the pane. The block then fills
    /// its parent's height and scrolls, so give it a bounded parent such as a
    /// `flex_1().min_h_0()` pane. The body is shared, not copied: pass the same
    /// `SharedString` each frame and the line index is kept.
    pub fn virtualized(mut self, virtualized: bool) -> Self {
        self.virtualized = virtualized;
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let state = window.use_keyed_state((self.id.clone(), "lines"), cx, |_, _| CodeLines::default());
        if !state.read(cx).holds(&self.code) {
            let index = CodeLines::index(self.code.clone());
            state.update(cx, |lines, _| *lines = index);
        }
        let (ranges, longest) = {
            let lines = state.read(cx);
            (lines.ranges.clone(), lines.longest)
        };
        let matches: std::rc::Rc<[std::ops::Range<usize>]> = self
            .highlight
            .clone()
            .unwrap_or_else(|| code_matches(&self.code, &self.query))
            .into();
        let current = self.current_match.filter(|index| *index < matches.len());
        let digits = ranges.len().to_string().len();
        // The Spec owns the frame (radius, muted edge, no ground: code is data on
        // its own background), the toolbar and the insets, the same as the web.
        let slots = code_block_spec::resolve(code_block_spec::Props {
            size: field_step!(code_block_spec, self.size),
            flush: if self.flush { code_block_spec::Flush::True } else { code_block_spec::Flush::False },
        });
        let mut root = slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .min_w_0()
            .overflow_hidden();
        if self.toolbar {
            // The source last copied: the label reads "Copied" until the code changes, as the web's.
            let copied = window.use_keyed_state((self.id.clone(), "copied"), cx, |_, _| None::<SharedString>);
            let done = copied.read(cx).as_ref() == Some(&self.code);
            let label = if done { self.copied_label.clone() } else { self.copy_label.clone() };
            let source = self.code.clone();
            root = root.child(
                slots
                    .toolbar
                    .apply(div(), a)
                    .child(match self.language {
                        Some(lang) => slots.language.apply(div(), a).min_w_0().truncate().child(lang).into_any_element(),
                        None => div().into_any_element(),
                    })
                    .child(
                        Button::new(a, (self.id.clone(), "copy"), label)
                            .variant(ButtonVariant::Secondary)
                            .size(self.size.header())
                            // Copied: the Button's check pops in and draws itself, as every copy confirms.
                            .done(done)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(source.to_string()));
                                copied.update(cx, |copied, cx| {
                                    *copied = Some(source.clone());
                                    cx.notify();
                                });
                            }),
                    ),
            );
        }
        // One line: the faint, right-aligned number (the code family keeps every digit
        // one advance wide), then the code with its marks.
        let line_numbers = self.line_numbers;
        let text = slots.code;
        let marks = matches.clone();
        let syntax = self.syntax.clone();
        let draw = move |a: &Appearance, code: &str, ranges: &[std::ops::Range<usize>], index: usize| {
            let range = ranges[index].clone();
            let mut row = text
                .apply(div(), a)
                .min_h(text.resolve_line_height(a).unwrap_or_default())
                .whitespace_nowrap();
            if line_numbers {
                // The muted rule closes the gutter into its own column, gap-md
                // either side of it, as the web's `border-r`.
                row = row.child(
                    div()
                        .flex_none()
                        .pr(a.spatial().gap_md())
                        .mr(a.spatial().gap_md())
                        .border_r_1()
                        .border_color(a.palette().border_muted().gpui())
                        .text_color(a.palette().ink_faint().gpui())
                        .child(format!("{:>digits$}", index + 1)),
                );
            }
            row.child(code_line(a, &code[range.clone()], range, &syntax, &marks, current))
        };
        if !self.virtualized {
            let mut body = slots.pre.apply(div(), a).flex().flex_col();
            for index in 0..ranges.len() {
                body = body.child(draw(a, &self.code, &ranges, index));
            }
            return root.child(div().id((self.id, "code-scroll")).w_full().overflow_x_scroll().child(body)).into_any_element();
        }
        // Every line is exactly one row, so the uniform list's pitch is the code line's; it
        // measures the longest line and scrolls sideways past the pane.
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| (UniformListScrollHandle::new(), None::<usize>));
        let (handle, shown) = scroll.read(cx).clone();
        if let Some(index) = current.filter(|index| shown != Some(*index)) {
            let start = matches[index].start;
            let line = ranges.partition_point(|range| range.end < start);
            handle.scroll_to_item(line.min(ranges.len().saturating_sub(1)), ScrollStrategy::Center);
            scroll.update(cx, |state, _| state.1 = Some(index));
        }
        let code = self.code;
        let appearance = a.clone();
        let line = match self.size {
            FieldSize::Sm | FieldSize::Md | FieldSize::Lg => a.spatial().row_code(),
            FieldSize::Xs | FieldSize::Xl => text.resolve_line_height(a).unwrap_or_default(),
        };
        root.size_full()
            .min_h_0()
            .child(
                slots.pre.apply(div(), a).flex_1().min_h_0().flex().flex_col().child(
                    gpui_kit::uniform_list((self.id, "code-lines"), ranges.len(), move |visible, _, _| {
                        visible
                            .map(|index| draw(&appearance, &code, &ranges, index).h(line).line_height(line))
                            .collect::<Vec<_>>()
                    })
                    .track_scroll(&handle)
                    .with_width_from_item(Some(longest))
                    .with_horizontal_sizing_behavior(gpui_kit::ListHorizontalSizingBehavior::Unconstrained)
                    .flex_1()
                    .min_h_0(),
                ),
            )
            .into_any_element()
    }
}

/// Mathematical expression rendered in the canonical mono/formula style.
#[derive(IntoElement)]
pub struct MathExpression {
    appearance: Appearance,
    expression: SharedString,
    display: bool,
}

impl MathExpression {
    pub fn new(appearance: &Appearance, expression: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            expression: expression.into(),
            display: false,
        }
    }

    pub fn display(mut self, display: bool) -> Self {
        self.display = display;
        self
    }
}

impl RenderOnce for MathExpression {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let el = a
            .text(TextRole::Code)
            .text_color(a.palette().ink.gpui())
            .child(self.expression);
        if self.display {
            div()
                .w_full()
                .py(a.spatial().inset_sm())
                .flex()
                .justify_center()
                .child(el)
        } else {
            el
        }
    }
}

/// One event item in a Base `Timeline`.
pub struct TimelineItem {
    pub title: SharedString,
    pub timestamp: Option<SharedString>,
    pub description: Option<SharedString>,
    pub tone: Tone,
    key: Option<SharedString>,
    href: Option<SharedString>,
}

impl TimelineItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            timestamp: None,
            description: None,
            tone: Tone::Neutral,
            key: None,
            href: None,
        }
    }

    /// What tells this event from the others across frames. Its time and title when unset.
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Where the event's title leads, matching Web `href`.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn timestamp(mut self, ts: impl Into<SharedString>) -> Self {
        self.timestamp = Some(ts.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    fn identity(&self) -> SharedString {
        self.key
            .clone()
            .unwrap_or_else(|| format!("{} {}", self.timestamp.as_deref().unwrap_or_default(), self.title).into())
    }
}

/// Vertical sequence of timestamped events with semantic markers.
#[derive(IntoElement)]
pub struct Timeline {
    appearance: Appearance,
    id: Option<ElementId>,
    items: Vec<TimelineItem>,
    label: SharedString,
    on_open: Option<super::parts::Open>,
    size: FieldSize,
}

impl Timeline {
    pub fn new(appearance: &Appearance, items: Vec<TimelineItem>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            items,
            label: "Timeline".into(),
            on_open: None,
            size: FieldSize::default(),
        }
    }

    /// Names the line across frames, so an event that joins it comes in as the web's does, and
    /// announces it as a list of events.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The list's name for assistive technology, matching Web `label`. Defaults to `Timeline`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Opens an event's `href`. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }

    /// The size of the markers, the text and the space between events, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's markers, text and space between events, as on the web at each size.
        let slots = timeline_spec::resolve(timeline_spec::Props { size: field_step!(timeline_spec, self.size) });
        let gap = slots.root.resolve_gap(a).unwrap_or_default();
        let marker = slots.marker.resolve_box(a).unwrap_or(px(12.));
        // The marker sits in the middle of the event's first line, the time's.
        let first = slots.rail.resolve_line_height(a).unwrap_or(marker);
        let lowered = ((first - marker) / 2.).floor();
        let arriving = match &self.id {
            Some(id) => motion::row_arrivals(id.clone(), self.items.iter().map(TimelineItem::identity), a, window, cx),
            None => Default::default(),
        };
        let border = a.palette().border.gpui();
        let total = self.items.len();
        let mut root = div().w_full().min_w_0().flex().flex_col().gap(gap);
        for (idx, item) in self.items.into_iter().enumerate() {
            let key = item.identity();
            let frame = arriving.get(&key).copied();
            let marker_color = feedback::colors(a, item.tone).foreground.gpui();
            let mut rail = div().flex_none().flex().flex_col().items_center().child(
                div()
                    .mt(lowered)
                    .size(marker)
                    .rounded(px(9999.))
                    .border_2()
                    .border_color(marker_color)
                    .bg(a.palette().canvas.gpui()),
            );
            if idx + 1 < total {
                // The connector runs on through the gap to the next marker.
                rail = rail.child(div().flex_1().w(px(1.)).mb(-gap).bg(border));
            }
            let mut body = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(slots.content.resolve_gap(a).unwrap_or_default());
            if let Some(ts) = item.timestamp {
                body = body.child(slots.time.apply_text(div(), a).child(ts));
            }
            body = body.child(match item.href {
                Some(href) => {
                    let name = SharedString::from(format!("open-{key}"));
                    let id = self.id.clone().map_or_else(|| ElementId::from(name.clone()), |id| ElementId::from((id, name.clone())));
                    let open = self.on_open.clone();
                    let link = super::Link::new(a, id, item.title.clone(), href, move |href, _, window, cx| match &open {
                        Some(open) => open(href, window, cx),
                        None => cx.open_url(href),
                    });
                    let link = link.role(slots.title.resolve_role(a).unwrap_or(TextRole::Body)).weight(FontWeight::MEDIUM);
                    slots.title.apply(div(), a).child(link)
                }
                None => slots.title.apply_text(div(), a).child(item.title.clone()),
            });
            if let Some(desc) = item.description {
                body = body.child(slots.description.apply_text(div(), a).child(desc));
            }
            let row = div()
                .flex()
                .flex_row()
                .gap(slots.item.resolve_gap(a).unwrap_or_default())
                .when_some(frame, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity))
                .child(rail)
                .child(body);
            root = root.child(match &self.id {
                Some(id) => {
                    row.id((id.clone(), key)).test_support().role(Role::ListItem).aria_label(item.title).into_any_element()
                }
                None => row.into_any_element(),
            });
        }
        match self.id {
            Some(id) => root.id(id).test_support().role(Role::List).aria_label(self.label).into_any_element(),
            None => root.into_any_element(),
        }
    }
}

/// A Table row height on the row-height roles, matching Web `size`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableSize {
    /// Row-xs, on the sm inset.
    Xs,
    /// Row-sm: a dense table beside a list or inspector.
    Sm,
    /// Row-md, one table row (default).
    #[default]
    Md,
    /// The 2xl control height, on the lg inset: a roomy overview.
    Lg,
    /// Row-lg, on the lg inset: room for two lines.
    Xl,
}

impl From<FieldSize> for TableSize {
    fn from(size: FieldSize) -> Self {
        match size {
            FieldSize::Xs => Self::Xs,
            FieldSize::Sm => Self::Sm,
            FieldSize::Md => Self::Md,
            FieldSize::Lg => Self::Lg,
            FieldSize::Xl => Self::Xl,
        }
    }
}

/// A Table's dividers, matching Web `dividers`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableDividers {
    /// No lines: rows stand 2px apart, each with rounded ends.
    None,
    /// A muted line between rows (default).
    #[default]
    Horizontal,
    /// Lines between rows and between columns.
    Grid,
}

/// One Table cell: the caller's text, or an element (a Button, a Link) with the
/// width its content needs. GPUI shares the columns before it lays an element
/// out, so an element cell names its max-content width, as the web's automatic
/// table layout reads it.
pub enum TableEntry {
    Text(SharedString),
    Element { element: AnyElement, width: Pixels },
    /// A text on its way in, which takes the room the text does.
    #[doc(hidden)]
    Arriving { text: SharedString, offset: Pixels, opacity: f32 },
}

impl TableEntry {
    /// An element cell whose content is `width` wide at its max-content.
    pub fn element(element: impl IntoElement, width: Pixels) -> Self {
        Self::Element { element: element.into_any_element(), width }
    }

    /// A text that comes in where `arrival` has it, or is simply there without one.
    #[allow(dead_code)] // Only the Marketing kit asks for it.
    pub(crate) fn arriving(text: SharedString, arrival: Option<super::motion::ArrivalFrame>) -> Self {
        match arrival {
            Some(frame) => Self::Arriving { text, offset: frame.offset, opacity: frame.opacity },
            None => Self::Text(text),
        }
    }
}

impl From<SharedString> for TableEntry {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<&'static str> for TableEntry {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for TableEntry {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

/// Base semantic content table matching Web `kits/base/src/Table.svelte`: a caption
/// over the table, a sunken header strip of uppercase column heads, and body rows
/// with muted horizontal dividers, a row-header column, and the hover fill.
#[derive(IntoElement)]
pub struct Table {
    appearance: Appearance,
    caption: Option<SharedString>,
    headers: Vec<SharedString>,
    rows: Vec<Vec<TableEntry>>,
    row_header: Option<usize>,
    dividers: TableDividers,
    striped: bool,
    size: TableSize,
}

impl Table {
    pub fn new(
        appearance: &Appearance,
        headers: impl IntoIterator<Item = impl Into<SharedString>>,
        rows: Vec<Vec<SharedString>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            caption: None,
            headers: headers.into_iter().map(Into::into).collect(),
            rows: rows.into_iter().map(|row| row.into_iter().map(TableEntry::Text).collect()).collect(),
            row_header: Some(0),
            dividers: TableDividers::Horizontal,
            striped: false,
            size: TableSize::Md,
        }
    }

    /// The table's visible name, above it, matching Web `caption`.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Replaces the rows with cells that may hold elements, matching Web `cell`.
    pub fn cells(mut self, rows: Vec<Vec<TableEntry>>) -> Self {
        self.rows = rows;
        self
    }

    /// The column whose cells head their rows (bold), matching Web `rowHeader`:
    /// the first column by default, `None` for none.
    pub fn row_header(mut self, column: Option<usize>) -> Self {
        self.row_header = column;
        self
    }

    /// Sets the dividers: `None`, `Horizontal` (the default) or `Grid`.
    pub fn dividers(mut self, dividers: TableDividers) -> Self {
        self.dividers = dividers;
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Sets the row height, as a DataTable's. Defaults to `Md`, one table row.
    pub fn size(mut self, size: TableSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        // Each row's floor is its row-height role; `Md` and up keep the table inset, as
        // the web's `table-cell-rhythm` does, and a denser one centres the line in the row.
        let (row_height, inset, pad) = match self.size {
            TableSize::Xs => (s.row_xs(), px(0.), s.inset_sm()),
            TableSize::Sm => (s.row_sm(), px(0.), s.inset_md()),
            TableSize::Md => (s.table_row(), s.table_inset(), s.inset_md()),
            TableSize::Lg => (s.control_height_2xl(), s.table_inset(), s.inset_lg()),
            TableSize::Xl => (s.row_lg(), s.table_inset(), s.inset_lg()),
        };
        let body_weight = a.text_weight(TextRole::Body).unwrap_or(FontWeight::NORMAL);
        // The web's row header is a `th`, bold by the user agent's sheet.
        let weight = |column: usize| if self.row_header == Some(column) { FontWeight::BOLD } else { body_weight };
        let heads: Vec<SharedString> = self.headers.iter().map(|head| head.to_uppercase().into()).collect();
        let head_family = a.wide_family();

        // The web's automatic table layout: each column takes its max-content
        // width, and what the table has left is shared in proportion to it. Where
        // the table is too narrow the columns give way in proportion to what they
        // can: down to their longest word, and the lines wrap. The padding sits
        // inside the share: flex reserves a cell's own padding before it shares the
        // rest, which would widen the narrower columns.
        let measure = |text: &SharedString, family: SharedString, role: TextRole, weight: FontWeight| {
            let run = TextRun { len: text.len(), font: Font { weight, features: crate::kerned(), ..font(family) }, ..Default::default() };
            window.text_system().shape_line(text.clone(), a.text_size(role), &[run], None).width
        };
        let columns = self.rows.iter().map(Vec::len).chain([heads.len()]).max().unwrap_or(0);
        // As the renderer wraps: letter by letter, unkerned, and a word that more follow
        // keeps its space on the line.
        let longest = |text: &SharedString, family: SharedString, role: TextRole, weight: FontWeight| {
            let system = window.text_system();
            let id = system.resolve_font(&Font { weight, ..font(family) });
            let advance = |letter: char| system.advance(id, a.text_size(role), letter).map_or(px(0.), |size| size.width);
            let words = text.split_inclusive(char::is_whitespace);
            words.map(|word| word.chars().map(advance).fold(px(0.), |sum, letter| sum + letter)).fold(px(0.), |longest, word| longest.max(word))
        };
        let (mut widths, mut words) = (vec![px(0.); columns], vec![px(0.); columns]);
        for (column, head) in heads.iter().enumerate() {
            widths[column] = measure(head, head_family.clone(), TextRole::Caption, FontWeight::MEDIUM);
            words[column] = longest(head, head_family.clone(), TextRole::Caption, FontWeight::MEDIUM);
        }
        for row in &self.rows {
            for (column, cell) in row.iter().enumerate() {
                let (width, word) = match cell {
                    TableEntry::Text(text) | TableEntry::Arriving { text, .. } => {
                        let family = a.text_family(TextRole::Body);
                        let word = longest(text, family.clone(), TextRole::Body, weight(column));
                        (measure(text, family, TextRole::Body, weight(column)), word)
                    }
                    TableEntry::Element { width, .. } => (*width, *width),
                };
                widths[column] = widths[column].max(width);
                words[column] = words[column].max(word);
            }
        }
        let last = columns.saturating_sub(1);
        let grid = self.dividers == TableDividers::Grid;
        // The muted colour is already a faint ink, so a rule takes it as it is.
        let column_edge = p.border_muted().gpui();
        let cell = |column: usize, content: AnyElement| {
            let (most, least) = (widths[column] + pad * 2., words[column].ceil() + pad * 2.);
            div()
                .when(grid && column < last, |cell| cell.border_r_1().border_color(column_edge))
                .flex_basis(most)
                .flex_grow(most.as_f32())
                .flex_shrink((most - least).max(px(0.)) / most)
                .min_w(least)
                .flex()
                .items_center()
                .child(div().flex_1().min_w_0().flex().items_center().px(pad).py(inset).child(content))
        };

        let mut root = div().w_full().min_w_0().flex().flex_col();
        if let Some(caption) = self.caption {
            root = root.child(
                a.text(TextRole::Body)
                    .px(pad)
                    .pb(s.inset_sm())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink.gpui())
                    .child(caption),
            );
        }
        // The web collapses the borders: a divider paints on the top pixel of the
        // row below it, and each row's floor counts it. So each body row draws the
        // edge above it: the header's sunken edge, then the muted dividers. With no
        // dividers the table separates its rows instead, 2px apart and around.
        let lined = self.dividers != TableDividers::None;
        let mut body = div()
            .w_full()
            .flex()
            .flex_col()
            .when(!lined, |body| body.gap(px(2.)).py(px(2.)));
        let headed = !heads.is_empty();
        if headed {
            let mut header = div()
                .w_full()
                .min_h(row_height)
                .flex()
                .flex_row()
                .when(lined, |header| header.bg(p.sunken.gpui().opacity(0.8)));
            for (column, head) in heads.into_iter().enumerate() {
                let head = a
                    .text(TextRole::Caption)
                    .font_family(head_family.clone())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.muted.gpui())
                    .child(head);
                header = header.child(cell(column, head.into_any_element()));
            }
            body = body.child(header);
        }

        let divider = p.border_muted().gpui();
        for (idx, cells) in self.rows.into_iter().enumerate() {
            let mut row = div()
                .w_full()
                .min_h(row_height)
                .flex()
                .flex_row()
                .text_color(p.ink.gpui())
                .when(lined && idx == 0 && headed, |row| row.border_t_1().border_color(p.border.gpui()))
                .when(lined && idx > 0, |row| row.border_t_1().border_color(divider))
                .when(!lined, |row| row.rounded(a.radius()))
                .when(self.striped && idx % 2 == 1, |row| row.bg(p.state_subtle().gpui()))
                .hover(|style| style.bg(p.hover.gpui()));
            for (column, content) in cells.into_iter().enumerate() {
                // The role and weight sit on the cell, so an element inherits them as in a `th`.
                let content = match content {
                    TableEntry::Text(text) => div().min_w_0().child(text).into_any_element(),
                    TableEntry::Element { element, .. } => element,
                    TableEntry::Arriving { text, offset, opacity } => {
                        div().min_w_0().relative().top(offset).opacity(opacity).child(text).into_any_element()
                    }
                };
                row = row.child(cell(column, content).type_role(a, TextRole::Body).font_weight(weight(column)));
            }
            body = body.child(row);
        }
        root.child(body)
    }
}
