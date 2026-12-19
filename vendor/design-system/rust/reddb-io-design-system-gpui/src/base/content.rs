use super::{Button, ButtonVariant, EmptyState, LoadingIndicator, Tone, feedback, typography::Text};
use crate::{Appearance, ControlSize, IconName, TextRole, TypeRole as _, specs::{code_block as code_block_spec, icon as icon_spec}};
use gpui_kit::{
    AnyElement, App, ElementId, Font, FontWeight, HighlightStyle, Image as GpuiImage, InteractiveElement as _,
    IntoElement, ObjectFit, ParentElement, Pixels, RenderOnce, Role, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, StyledText, TestSupportExt as _,
    TextRun, UnderlineStyle, UniformListScrollHandle, Window, div, font, img, prelude::FluentBuilder as _, px,
};
use std::sync::Arc;

/// Canonical icon size vocabulary matching Web `Icon`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum IconSize {
    /// The caption glyph, the size an xs Badge or tag pairs with.
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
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

/// Anchors a status dot or counter marker on the corner of a child element.
#[derive(IntoElement)]
pub struct Indicator {
    appearance: Appearance,
    tone: Tone,
    label: Option<SharedString>,
    children: crate::Children,
}

impl Indicator {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            tone: Tone::Info,
            label: None,
            children: crate::Children::new(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl ParentElement for Indicator {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Indicator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let c = feedback::colors(a, self.tone);
        let marker = if let Some(label) = self.label {
            div()
                .absolute()
                .top(px(-4.))
                .right(px(-4.))
                .px(a.spatial().gap_sm())
                .rounded(px(9999.))
                .bg(c.foreground.gpui())
                .text_color(a.palette().on_primary.gpui())
                .type_role_tight(a, TextRole::Caption)
                .child(label)
        } else {
            div()
                .absolute()
                .top(px(-2.))
                .right(px(-2.))
                .w(px(8.))
                .h(px(8.))
                .rounded(px(9999.))
                .bg(c.foreground.gpui())
        };
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .children(self.children)
            .child(marker)
    }
}

/// Inline status dot paired with a readable label using Feedback Roles.
#[derive(IntoElement)]
pub struct StatusIndicator {
    appearance: Appearance,
    tone: Tone,
    label: SharedString,
}

impl StatusIndicator {
    pub fn new(appearance: &Appearance, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            tone: Tone::Neutral,
            label: label.into(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// The dot alone, for a composite that writes the label itself.
pub(crate) fn status_dot(appearance: &Appearance, tone: Tone) -> impl IntoElement + use<> {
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
        .w(px(8.))
        .h(px(8.))
        .rounded(px(9999.))
        .border_1()
        .border_color(edge.gpui())
        .bg(fill.gpui())
}

impl RenderOnce for StatusIndicator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The mark stands in for the label, so it pairs with it as a glyph does: the
        // label role's gap. The label is the web's: the label role, regular, in the
        // foreground ink, wrapping rather than overflowing.
        div()
            .flex()
            .flex_row()
            .items_center()
            .min_w_0()
            .max_w_full()
            .gap(px(a.label_glyph().gap))
            .child(status_dot(a, self.tone))
            .child(
                a.text(TextRole::Label)
                    .font_family(a.text_family(TextRole::Label))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(a.palette().ink.gpui())
                    .min_w_0()
                    .child(self.label),
            )
    }
}

/// Standalone metric readout: a muted label over a prominent mono figure, with an
/// optional supporting caption, as the web's Statistic.
#[derive(IntoElement)]
pub struct Statistic {
    appearance: Appearance,
    label: SharedString,
    value: SharedString,
    caption: Option<SharedString>,
    count: Option<(ElementId, f64, std::rc::Rc<dyn Fn(f64) -> SharedString>)>,
}

impl Statistic {
    pub fn new(
        appearance: &Appearance,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            label: label.into(),
            value: value.into(),
            caption: None,
            count: None,
        }
    }

    /// A number read as the web's default does: its digits grouped and its
    /// decimals kept ("1,200", "99.97").
    pub fn number(appearance: &Appearance, label: impl Into<SharedString>, value: f64) -> Self {
        Self::new(appearance, label, super::format_statistic_value(value))
    }

    /// Supporting text under the reading, such as a period or a comparison.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Counts toward `target` instead of jumping, keeping its speed when the
    /// target moves mid-count, as the web `count` does. `format` writes each
    /// frame's reading; the accessible value stays the final one. Calm and
    /// reduced motion show the target at once.
    pub fn count(
        mut self,
        id: impl Into<ElementId>,
        target: f64,
        format: impl Fn(f64) -> SharedString + 'static,
    ) -> Self {
        self.value = format(target);
        self.count = Some((id.into(), target, std::rc::Rc::new(format)));
        self
    }
}

impl RenderOnce for Statistic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let shown = match &self.count {
            Some((id, target, format)) => {
                let reading = super::motion::count_toward(id.clone(), *target, a, window, cx);
                // Hold the target's decimals so a count toward 12 reads 7, 8, 9.
                let digits = format!("{target}").split('.').nth(1).map_or(0, |d| d.len().min(4));
                let scale = 10f64.powi(digits as i32);
                format((reading * scale).round() / scale)
            }
            None => self.value.clone(),
        };
        // The web's DescriptionList pair, label over value at every width: the
        // term in the muted label role, the reading in the code family at the
        // title size, medium, with tabular figures, and the caption in muted body.
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(a.spatial().gap_sm())
            .child(Text::new(a, self.label).role(TextRole::Label).muted(true))
            .child(
                a.text(TextRole::Title)
                    .font_family(a.mono_family())
                    .font_weight(FontWeight::MEDIUM)
                    .font_features(crate::tabular_figures())
                    .text_color(a.palette().ink.gpui())
                    .child(shown),
            )
            .when_some(self.caption, |col, caption| {
                col.child(Text::new(a, caption).role(TextRole::Body).muted(true))
            })
    }
}

/// Centered label/value block inside a radial gauge or donut chart center.
#[derive(IntoElement)]
pub struct RadialContent {
    appearance: Appearance,
    value: SharedString,
    label: Option<SharedString>,
}

impl RadialContent {
    pub fn new(appearance: &Appearance, value: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            value: value.into(),
            label: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for RadialContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut center = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                a.text(TextRole::Heading)
                    .text_color(a.palette().ink.gpui())
                    .child(self.value),
            );
        if let Some(label) = self.label {
            center = center.child(Text::new(a, label).role(TextRole::Caption).muted(true));
        }
        center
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

/// Renders loading, empty, error, or ready content using canonical DS primitives.
#[derive(IntoElement)]
pub struct ContentState {
    appearance: Appearance,
    id: ElementId,
    state: ContentStateKind,
    empty_title: SharedString,
    loading_label: SharedString,
    children: crate::Children,
}

impl ContentState {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, state: ContentStateKind) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            state,
            empty_title: "No items".into(),
            loading_label: "Loading".into(),
            children: crate::Children::new(),
        }
    }

    pub fn empty_title(mut self, title: impl Into<SharedString>) -> Self {
        self.empty_title = title.into();
        self
    }

    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = label.into();
        self
    }
}

impl ParentElement for ContentState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContentState {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        match self.state {
            ContentStateKind::Loading => div()
                .w_full()
                .p(a.spatial().inset_md())
                .flex()
                .justify_center()
                .child(LoadingIndicator::new(a, self.id, self.loading_label))
                .into_any_element(),
            ContentStateKind::Empty => EmptyState::new(a, self.id, self.empty_title).into_any_element(),
            ContentStateKind::Error(message) => {
                super::Alert::new(a, self.id, message)
                    .tone(Tone::Danger)
                    .into_any_element()
            }
            ContentStateKind::Ready => div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .children(self.children)
                .into_any_element(),
        }
    }
}

/// Passive token-colored graphic for empty, error, search, or offline states.
#[derive(IntoElement)]
pub struct StateIllustration {
    appearance: Appearance,
    kind: SharedString,
}

impl StateIllustration {
    pub fn new(appearance: &Appearance, kind: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            kind: kind.into(),
        }
    }
}

impl RenderOnce for StateIllustration {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        div()
            .id(SharedString::from(format!("state-illustration:{}", self.kind)))
            .test_support()
            .w(px(64.))
            .h(px(64.))
            .rounded(a.panel_radius())
            .border_1()
            .border_color(p.border.gpui())
            .bg(p.sunken.gpui())
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(a, IconName::Database).size(IconSize::Lg))
            .aria_label(self.kind)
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
    flush: bool,
    toolbar: bool,
    copy_label: SharedString,
    copied_label: SharedString,
    query: SharedString,
    highlight: Option<Vec<std::ops::Range<usize>>>,
    current_match: Option<usize>,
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

/// One code line with its search marks: every match in the Highlight's mark fill,
/// the current one also bold over a warning underline, as the web's CodeBlock.
fn code_line(
    a: &Appearance,
    text: &str,
    line: std::ops::Range<usize>,
    matches: &[std::ops::Range<usize>],
    current: Option<usize>,
) -> StyledText {
    let mark = feedback::colors(a, Tone::Warning);
    let marks = matches
        .iter()
        .enumerate()
        .skip_while(|(_, m)| m.end <= line.start)
        .take_while(|(_, m)| m.start < line.end)
        .filter_map(|(index, m)| {
            let range = m.start.max(line.start) - line.start..m.end.min(line.end) - line.start;
            (!range.is_empty()).then(|| {
                let mut style = HighlightStyle {
                    background_color: Some(mark.surface.gpui()),
                    color: Some(a.palette().ink.gpui()),
                    ..Default::default()
                };
                if current == Some(index) {
                    style.font_weight = Some(FontWeight::BOLD);
                    style.underline = Some(UnderlineStyle {
                        color: Some(mark.foreground.gpui()),
                        thickness: px(2.),
                        wavy: false,
                    });
                }
                (range, style)
            })
        })
        .collect::<Vec<_>>();
    StyledText::new(SharedString::from(text.to_owned())).with_highlights(marks)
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
            flush: false,
            toolbar: true,
            copy_label: "Copy code".into(),
            copied_label: "Copied".into(),
            query: SharedString::default(),
            highlight: None,
            current_match: None,
        }
    }

    /// Numbers each line in a decorative gutter in the faint ink, as the web's `lineNumbers`.
    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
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
    /// Each line is one `row_code` row that does not wrap, and the lines scroll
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
                            .size(ControlSize::Sm)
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
        let marks = matches.clone();
        let draw = move |a: &Appearance, code: &str, ranges: &[std::ops::Range<usize>], index: usize| {
            let range = ranges[index].clone();
            let mut row = a
                .text(TextRole::Code)
                .flex()
                .min_h(a.text_line_height(TextRole::Code))
                .whitespace_nowrap()
                .text_color(a.palette().ink.gpui());
            if line_numbers {
                row = row.child(
                    div()
                        .flex_none()
                        .pr(a.spatial().gap_md())
                        .text_color(a.palette().ink_faint().gpui())
                        .child(format!("{:>digits$}", index + 1)),
                );
            }
            row.child(code_line(a, &code[range.clone()], range, &marks, current))
        };
        if !self.virtualized {
            let mut body = slots.pre.apply(div(), a).flex().flex_col();
            for index in 0..ranges.len() {
                body = body.child(draw(a, &self.code, &ranges, index));
            }
            return root.child(div().id((self.id, "code-scroll")).w_full().overflow_x_scroll().child(body)).into_any_element();
        }
        // Every line is exactly one `row_code` row, so the uniform list's pitch is the
        // code line's; it measures the longest line and scrolls sideways past the pane.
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
        root.size_full()
            .min_h_0()
            .child(
                slots.pre.apply(div(), a).flex_1().min_h_0().flex().flex_col().child(
                    gpui_kit::uniform_list((self.id, "code-lines"), ranges.len(), move |visible, _, _| {
                        let line = appearance.spatial().row_code();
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
}

impl TimelineItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            timestamp: None,
            description: None,
            tone: Tone::Neutral,
        }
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
}

/// Vertical sequence of timestamped events with semantic markers.
#[derive(IntoElement)]
pub struct Timeline {
    appearance: Appearance,
    items: Vec<TimelineItem>,
}

impl Timeline {
    pub fn new(appearance: &Appearance, items: Vec<TimelineItem>) -> Self {
        Self {
            appearance: appearance.clone(),
            items,
        }
    }
}

impl RenderOnce for Timeline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let border = a.palette().border.gpui();
        let total = self.items.len();
        // The web list: items `gap-md` apart, each a marker beside its content
        // `gap-sm` apart, the time first on the code role, then the title.
        let mut root = div().w_full().min_w_0().flex().flex_col().gap(s.gap_md());
        for (idx, item) in self.items.into_iter().enumerate() {
            let marker_color = feedback::colors(a, item.tone).foreground.gpui();
            let mut rail = div().flex().flex_col().items_center().child(
                div()
                    .mt(px(4.))
                    .size(px(12.))
                    .rounded(px(9999.))
                    .border_2()
                    .border_color(marker_color)
                    .bg(a.palette().canvas.gpui()),
            );
            if idx + 1 < total {
                // The connector runs on through the gap to the next marker.
                rail = rail.child(div().flex_1().w(px(1.)).mb(-s.gap_md()).bg(border));
            }
            let mut body = div().flex_1().min_w_0().flex().flex_col().gap(s.gap_sm());
            if let Some(ts) = item.timestamp {
                body = body.child(Text::new(a, ts).role(TextRole::Code).muted(true));
            }
            body = body.child(Text::new(a, item.title).medium(true));
            if let Some(desc) = item.description {
                body = body.child(Text::new(a, desc).muted(true));
            }
            root = root.child(div().flex().flex_row().gap(s.gap_sm()).child(rail).child(body));
        }
        root
    }
}

/// A Table row height on the row-height roles, matching Web `size`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableSize {
    /// Row-sm: a dense table beside a list or inspector.
    Sm,
    /// Row-md, one table row (default).
    #[default]
    Md,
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
}

impl TableEntry {
    /// An element cell whose content is `width` wide at its max-content.
    pub fn element(element: impl IntoElement, width: Pixels) -> Self {
        Self::Element { element: element.into_any_element(), width }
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

    /// Sets the row height: `Sm` (row-sm) or `Md` (row-md, the default).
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
        // Each row's floor is its row-height role; `Md` keeps the table inset, as
        // the web's `table-cell-rhythm` does, and `Sm` centres the line in row-sm.
        let (row_height, inset) = match self.size {
            TableSize::Sm => (s.row_sm(), px(0.)),
            TableSize::Md => (s.table_row(), s.table_inset()),
        };
        let pad = s.inset_md();
        let body_weight = a.text_weight(TextRole::Body).unwrap_or(FontWeight::NORMAL);
        // The web's row header is a `th`, bold by the user agent's sheet.
        let weight = |column: usize| if self.row_header == Some(column) { FontWeight::BOLD } else { body_weight };
        let heads: Vec<SharedString> = self.headers.iter().map(|head| head.to_uppercase().into()).collect();
        let head_family = a.wide_family();

        // The web's automatic table layout: each column takes its max-content
        // width and the rest of the table's width in proportion to it, so a flex
        // share equal to that width, from a zero basis, lands every column alike.
        // The padding sits inside the share: flex reserves a cell's own padding
        // before it shares the rest, which would widen the narrower columns.
        let measure = |text: &SharedString, family: SharedString, role: TextRole, weight: FontWeight| {
            let run = TextRun { len: text.len(), font: Font { weight, features: crate::kerned(), ..font(family) }, ..Default::default() };
            window.text_system().shape_line(text.clone(), a.text_size(role), &[run], None).width
        };
        let columns = self.rows.iter().map(Vec::len).chain([heads.len()]).max().unwrap_or(0);
        let mut widths = vec![px(0.); columns];
        for (column, head) in heads.iter().enumerate() {
            widths[column] = measure(head, head_family.clone(), TextRole::Caption, FontWeight::MEDIUM);
        }
        for row in &self.rows {
            for (column, cell) in row.iter().enumerate() {
                let width = match cell {
                    TableEntry::Text(text) => measure(text, a.text_family(TextRole::Body), TextRole::Body, weight(column)),
                    TableEntry::Element { width, .. } => *width,
                };
                widths[column] = widths[column].max(width);
            }
        }
        let last = columns.saturating_sub(1);
        let grid = self.dividers == TableDividers::Grid;
        // The muted colour is already a faint ink, so a rule takes it as it is.
        let column_edge = p.border_muted().gpui();
        let cell = |column: usize, content: AnyElement| {
            div()
                .when(grid && column < last, |cell| cell.border_r_1().border_color(column_edge))
                .flex_basis(px(0.))
                .flex_grow((widths[column] + pad * 2.).as_f32())
                .min_w_0()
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
                    TableEntry::Text(text) => text.into_any_element(),
                    TableEntry::Element { element, .. } => element,
                };
                row = row.child(cell(column, content).type_role(a, TextRole::Body).font_weight(weight(column)));
            }
            body = body.child(row);
        }
        root.child(body)
    }
}
