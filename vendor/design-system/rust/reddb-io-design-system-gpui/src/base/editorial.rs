//! Editorial elements share the typography of the surrounding document.
use super::{Disclosure, DisclosureVariant, FieldSize, Tone, feedback::colors, motion, spec_sizes::field_step};
use crate::{
    Appearance, IconName, TextRole,
    specs::{blockquote as blockquote_spec, callout as callout_spec, disclosure as disclosure_spec},
};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, HighlightStyle, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, StyledText, UnderlineStyle, Window,
    base::LogicalStyledExt as _, div, prelude::FluentBuilder as _, px,
};
use std::{ops::Range, rc::Rc};

/// How an inline phrase stands out without changing its type size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HighlightVariant {
    #[default]
    Underline,
    Mark,
    Strong,
}

/// One shaped paragraph, with byte ranges derived from complete UTF-8 strings.
#[derive(IntoElement)]
pub struct Highlight {
    appearance: Appearance,
    text: String,
    ranges: Vec<(Range<usize>, HighlightVariant, Option<Tone>)>,
}

impl Highlight {
    /// Start with an emphasized phrase. Use paragraph() to start with plain copy.
    pub fn new(a: &Appearance, phrase: impl AsRef<str>) -> Self {
        Self::paragraph(a, "").highlight(phrase)
    }

    /// Start a paragraph with unstyled text.
    pub fn paragraph(a: &Appearance, text: impl AsRef<str>) -> Self {
        Self {
            appearance: a.clone(),
            text: text.as_ref().to_owned(),
            ranges: Vec::new(),
        }
    }

    /// Append another highlighted phrase.
    pub fn highlight(mut self, phrase: impl AsRef<str>) -> Self {
        let start = self.text.len();
        self.text.push_str(phrase.as_ref());
        self.ranges
            .push((start..self.text.len(), HighlightVariant::Underline, None));
        self
    }

    /// Append plain text to the same line flow.
    pub fn plain(mut self, text: impl AsRef<str>) -> Self {
        self.text.push_str(text.as_ref());
        self
    }

    /// Style the last highlighted phrase.
    pub fn variant(mut self, variant: HighlightVariant) -> Self {
        if let Some(last) = self.ranges.last_mut() {
            last.1 = variant;
        }
        self
    }

    /// Override the last highlighted phrase's semantic ink.
    pub fn tone(mut self, tone: Tone) -> Self {
        if let Some(last) = self.ranges.last_mut() {
            last.2 = Some(tone);
        }
        self
    }

    fn style(a: &Appearance, variant: HighlightVariant, tone: Option<Tone>) -> HighlightStyle {
        let tone = tone.unwrap_or(match variant {
            HighlightVariant::Underline => Tone::Info,
            HighlightVariant::Strong => Tone::Neutral,
            HighlightVariant::Mark => Tone::Warning,
        });
        let feedback = colors(a, tone);
        let mut style = HighlightStyle::default();
        match variant {
            HighlightVariant::Underline => {
                style.font_weight = Some(FontWeight::BOLD);
                style.underline = Some(UnderlineStyle {
                    color: Some(if tone == Tone::Neutral {
                        a.palette().muted.gpui()
                    } else {
                        feedback.foreground.gpui()
                    }),
                    thickness: px(2.),
                    wavy: false,
                });
            }
            HighlightVariant::Mark => {
                style.background_color = Some(feedback.surface.gpui());
                style.color = Some(a.palette().ink.gpui());
            }
            HighlightVariant::Strong => {
                style.font_weight = Some(FontWeight::BOLD);
                style.color = Some(feedback.foreground.gpui());
            }
        }
        style
    }
}

impl RenderOnce for Highlight {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        StyledText::new(self.text).with_highlights(
            self.ranges
                .into_iter()
                .filter(|(range, _, _)| !range.is_empty())
                .map(|(range, variant, tone)| {
                    (range, Self::style(&self.appearance, variant, tone))
                }),
        )
    }
}

/// Quoted content with a leading rule. Credit remains outside the quotation.
#[derive(IntoElement)]
pub struct Blockquote {
    id: ElementId,
    appearance: Appearance,
    content: AnyElement,
    attribution: Option<SharedString>,
    cite: Option<SharedString>,
    tone: Tone,
    size: FieldSize,
}

impl Blockquote {
    pub fn new(a: &Appearance, id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            appearance: a.clone(),
            content: content.into_any_element(),
            attribution: None,
            cite: None,
            tone: Tone::Neutral,
            size: FieldSize::default(),
        }
    }
    pub fn attribution(mut self, credit: impl Into<SharedString>) -> Self {
        self.attribution = Some(credit.into());
        self
    }
    /// Attach the source URL to the accessible group.
    pub fn cite(mut self, url: impl Into<SharedString>) -> Self {
        self.cite = Some(url.into());
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Sizes the words and the space around them, relative to Density. `Md` by default; `Xl` is a
    /// pull quote.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Blockquote {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::{InteractiveElement as _, StatefulInteractiveElement as _, Role, TestSupportExt as _};
        let a = &self.appearance;
        let palette = a.palette();
        let edge = if self.tone == Tone::Neutral {
            palette.muted
        } else {
            colors(a, self.tone).foreground
        };
        let slots = blockquote_spec::resolve(blockquote_spec::Props { size: field_step!(blockquote_spec, self.size) });
        slots
            .root
            .apply(a.text(TextRole::Body), a)
            .flex_col()
            .id(self.id).test_support().role(Role::Group)
            .when_some(self.cite, |el, source| el.aria_description(source))
            .child(
                slots
                    .quote
                    .apply_text(div(), a)
                    .border_s(px(2.), cx)
                    .border_color(edge.gpui())
                    .ps(slots.quote.resolve_padding_start(a), cx)
                    .child(self.content),
            )
            .when_some(self.attribution, |el, credit| {
                el.child(
                    slots
                        .credit
                        .apply_text(a.text(TextRole::Caption), a)
                        .ps(slots.credit.resolve_padding_start(a), cx)
                        .child(credit),
                )
            })
    }
}

type Change = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A document note. Static copy is never announced as a live status or an alert.
#[derive(IntoElement)]
pub struct Callout {
    appearance: Appearance,
    id: ElementId,
    body: AnyElement,
    title: Option<SharedString>,
    tone: Tone,
    size: FieldSize,
    icon: bool,
    filled: bool,
    rule: bool,
    collapsible: bool,
    open: Option<bool>,
    change: Option<Change>,
}

impl Callout {
    pub fn new(a: &Appearance, id: impl Into<ElementId>, body: impl IntoElement) -> Self {
        Self {
            appearance: a.clone(),
            id: id.into(),
            body: body.into_any_element(),
            title: None,
            tone: Tone::Neutral,
            size: FieldSize::default(),
            icon: true,
            filled: true,
            rule: true,
            collapsible: false,
            open: None,
            change: None,
        }
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Sizes the title, the content and the inset together, relative to Density. `Md` by default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
    pub fn icon(mut self, show: bool) -> Self {
        self.icon = show;
        self
    }
    pub fn filled(mut self, show: bool) -> Self {
        self.filled = show;
        self
    }
    pub fn rule(mut self, show: bool) -> Self {
        self.rule = show;
        self
    }
    pub fn collapsible(mut self, enabled: bool) -> Self {
        self.collapsible = enabled;
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
    /// Each tone's default title and its mark: a Base Icon, as on the web,
    /// where a text symbol (ⓘ, ⚠) fell back to whatever system face had it.
    fn label(tone: Tone) -> (&'static str, IconName) {
        match tone {
            Tone::Neutral => ("Note", IconName::Info),
            Tone::Success => ("Tip", IconName::Check),
            Tone::Info => ("Important", IconName::Info),
            Tone::Warning => ("Warning", IconName::TriangleAlert),
            Tone::Danger => ("Caution", IconName::CircleAlert),
        }
    }
}

impl RenderOnce for Callout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A hint inside reads this surface's plane.
        let plane = crate::Plane::Tinted;
        crate::on_plane(plane, self.render_on_plane(window, cx))
    }
}

impl Callout {
    fn render_on_plane(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let colors = colors(a, self.tone);
        let slots = callout_spec::resolve(callout_spec::Props { size: field_step!(callout_spec, self.size) });
        let role = slots.title.resolve_role(a).unwrap_or(TextRole::Body);
        // The mark is a glyph of the title's size, centred on the title's line, or beside a
        // collapsible title on its trigger. A note whose tone changes while it is read pops it.
        let glyph = a.glyph_beside(role);
        let line = if self.collapsible {
            let header = disclosure_spec::Props {
                size: field_step!(disclosure_spec, self.size),
                variant: DisclosureVariant::Framed,
            };
            disclosure_spec::resolve(header).trigger.resolve_min_height(a).unwrap_or(s.control_height_sm())
        } else {
            a.text_line_height(role)
        };
        let pop = motion::changed_scale(a, ElementId::from((self.id.clone(), "mark")), self.tone as u64, window, cx);
        let (label, icon) = Self::label(self.tone);
        let title = self
            .title
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| label.into());
        let fg = colors.foreground.gpui();
        let edge = if self.tone == Tone::Neutral {
            a.palette().muted.gpui()
        } else {
            fg
        };
        let content = if self.collapsible {
            Disclosure::new(a, self.id, title)
                .size(self.size)
                .variant(DisclosureVariant::Framed)
                .plain(fg, role)
                .when_some(self.open, |d, value| d.open(value))
                .when_some(self.change, |d, change| {
                    d.on_open_change(move |v, w, cx| change(v, w, cx))
                })
                .content(self.body)
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(s.gap_sm())
                .child(slots.title.apply_text(div(), a).text_color(fg).child(title))
                .child(self.body)
                .into_any_element()
        };
        slots
            .root
            .apply(a.text(TextRole::Body), a)
            .w_full()
            .flex_row_dir(cx)
            .items_start()
            .gap(slots.row.resolve_gap(a).unwrap_or(s.gap_md()))
            .when(self.filled, |el| el.bg(colors.surface.gpui()))
            .when(self.rule, |el| el.border_s(px(2.), cx).border_color(edge))
            .when(self.icon, |el| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(glyph)
                        .min_h(line)
                        .child(icon.render(glyph * pop).flex_shrink_0().text_color(fg)),
                )
            })
            .child(div().min_w_0().flex_1().child(content))
    }
}
