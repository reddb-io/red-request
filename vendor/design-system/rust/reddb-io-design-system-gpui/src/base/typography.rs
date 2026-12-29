use super::{FieldSize, Tone, feedback, spec_sizes::field_step};
use crate::specs::{heading, label as label_spec, section_heading as section_heading_spec, text};
use crate::{Appearance, SeriesRole, TextRole};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    Refineable as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Hsla, StyleRefinement, Styled, TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
};

/// Semantic reading width matching Web `Prose` and `Container` measures.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Measure {
    #[default]
    Prose,
    Content,
    Wide,
    Full,
}

impl Measure {
    pub(crate) fn max_width(self) -> Option<gpui_kit::Pixels> {
        match self {
            Self::Prose => Some(px(624.)),
            Self::Content => Some(px(768.)),
            Self::Wide => Some(px(1280.)),
            Self::Full => None,
        }
    }
}

/// Document heading with independent outline `level` (1..=6) and visual `TextRole`.
#[derive(IntoElement)]
pub struct Heading {
    appearance: Appearance,
    id: Option<ElementId>,
    text: SharedString,
    level: u8,
    role: Option<TextRole>,
    muted: bool,
    tight: bool,
}

impl Heading {
    pub fn new(appearance: &Appearance, text: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            text: text.into(),
            level: 2,
            role: None,
            muted: false,
            tight: false,
        }
    }

    /// Sets its lines close, as the web's `leading-tight`.
    pub(crate) fn tight(mut self) -> Self {
        self.tight = true;
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    pub fn role(mut self, role: TextRole) -> Self {
        self.role = Some(role);
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    fn resolved_role(&self) -> TextRole {
        self.role.unwrap_or(if self.level == 1 {
            TextRole::Title
        } else {
            TextRole::Heading
        })
    }
}

impl RenderOnce for Heading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let role = self.resolved_role();
        let mut el = match role {
            TextRole::Display | TextRole::Title | TextRole::Heading => {
                let visual = match role {
                    TextRole::Display => heading::Role::Display,
                    TextRole::Title => heading::Role::Title,
                    _ => heading::Role::Heading,
                };
                heading::resolve(heading::Props { role: visual })
                    .root
                    .apply_text(a.text(role), a)
            }
            _ => a.text(role).text_color(a.palette().ink.gpui()),
        };
        if self.muted {
            el = el.text_color(a.palette().muted.gpui());
        }
        if self.tight {
            el = el.line_height(Appearance::whole_line(a.text_size(role), a.tight_line_height()));
        }
        let el = el.font_family(a.text_family(role)).child(self.text);
        if let Some(id) = self.id {
            el.id(id)
                .test_support()
                .role(Role::Heading)
                .aria_level(self.level as usize)
                .into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Body or caption text bound to Theme type roles.
#[derive(IntoElement)]
pub struct Text {
    appearance: Appearance,
    id: Option<ElementId>,
    content: SharedString,
    role: TextRole,
    ink: Option<TextInk>,
    tone: Option<TextTone>,
    medium: bool,
    style: StyleRefinement,
}

/// Text's ink, matching the web's `ink`: `Default`, `Muted`, or `Hint` for a
/// hint or a description, whose grey the [Plane](crate::Plane) picks.
pub type TextInk = text::Ink;

/// A status ink for copy, matching the web's Text `tone`: a [Tone], or
/// `Highlight`, the accent copy ink (the web's `accent-copy`). A [Tone] converts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextTone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
    Highlight,
}

impl From<Tone> for TextTone {
    fn from(tone: Tone) -> Self {
        match tone {
            Tone::Neutral => Self::Neutral,
            Tone::Info => Self::Info,
            Tone::Success => Self::Success,
            Tone::Warning => Self::Warning,
            Tone::Danger => Self::Danger,
        }
    }
}

impl Appearance {
    /// The text ink of a tone, for copy drawn outside [Text]: the colour a
    /// Badge or Alert sets its copy in (the feedback foreground, never the
    /// fill), the ink for `Neutral`, and the accent copy ink for `Highlight`. Each holds 4.5:1 on the canvas, base and sunken grounds.
    pub fn tone_ink(&self, tone: impl Into<TextTone>) -> Hsla {
        let tone = match tone.into() {
            TextTone::Highlight => {
                let palette = self.palette();
                return self.accent_copy_color().map_or_else(
                    || {
                        let hue = self.series_color(SeriesRole::Highlight).gpui();
                        feedback::readable(hue, palette.ink.gpui(), palette.canvas.gpui())
                    },
                    |ink| ink.gpui(),
                );
            }
            TextTone::Neutral => Tone::Neutral,
            TextTone::Info => Tone::Info,
            TextTone::Success => Tone::Success,
            TextTone::Warning => Tone::Warning,
            TextTone::Danger => Tone::Danger,
        };
        feedback::colors(self, tone).foreground.gpui()
    }
}

/// Layout refinements from the caller (a flex share, truncation, a margin)
/// land on the Text's root after its type role and ink.
impl Styled for Text {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Text {
    pub fn new(appearance: &Appearance, content: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            content: content.into(),
            role: TextRole::Body,
            ink: None,
            tone: None,
            medium: false,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the copy in a status ink, which wins over the ink: a [Tone]
    /// (`Success`, `Warning`, `Danger`, `Info`, `Neutral`) or
    /// [TextTone::Highlight]. See [Appearance::tone_ink].
    pub fn tone(mut self, tone: impl Into<TextTone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// Sets the ink by its web name: `Default`, `Muted` for secondary copy, or
    /// `Hint` for a hint or a description.
    pub fn ink(mut self, ink: TextInk) -> Self {
        self.ink = Some(ink);
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn role(mut self, role: TextRole) -> Self {
        self.role = role;
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.ink = Some(if muted { TextInk::Muted } else { TextInk::Default });
        self
    }

    pub fn medium(mut self, medium: bool) -> Self {
        self.medium = medium;
        self
    }

    fn resolved_ink(&self) -> text::Ink {
        self.ink.unwrap_or(if matches!(self.role, TextRole::Caption) {
            text::Ink::Muted
        } else {
            text::Ink::Default
        })
    }
}

impl RenderOnce for Text {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let ink = self.resolved_ink();
        let role = match self.role {
            TextRole::Body => Some(text::Role::Body),
            TextRole::Caption => Some(text::Role::Caption),
            TextRole::Code | TextRole::Tag => Some(text::Role::Code),
            // Existing native consumers can also request heading typography on body copy.
            TextRole::Label
            | TextRole::Heading
            | TextRole::Title
            | TextRole::Display
            | TextRole::Eyebrow => None,
        };
        let mut el = if let Some(role) = role {
            text::resolve(text::Props { ink, role })
                .root
                .apply_text(div(), a)
        } else {
            let palette = a.palette();
            a.text(self.role).text_color(match ink {
                text::Ink::Muted => palette.muted.gpui(),
                text::Ink::Hint => a.hint_ink(),
                text::Ink::Default => palette.ink.gpui(),
            })
        }
        .font_family(a.text_family(self.role))
        .child(self.content);
        if let Some(tone) = self.tone {
            el = el.text_color(a.tone_ink(tone));
        }
        if self.medium {
            el = el.font_weight(FontWeight::MEDIUM);
        }
        el.style().refine(&self.style);
        if let Some(id) = self.id {
            el.id(id).test_support().into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Uppercase micro-label above a section or title, in subtle ink.
#[derive(IntoElement)]
pub struct Eyebrow {
    appearance: Appearance,
    text: SharedString,
}

impl Eyebrow {
    pub fn new(appearance: &Appearance, text: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            text: text.into(),
        }
    }
}

impl RenderOnce for Eyebrow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        a.text(TextRole::Eyebrow)
            .text_color(a.palette().ink_subtle().gpui())
            .child(self.text.to_uppercase())
    }
}

/// Form control label rendered in the canonical `label` type role.
#[derive(IntoElement)]
pub struct Label {
    appearance: Appearance,
    text: SharedString,
    size: FieldSize,
    required: bool,
    disabled: bool,
}

impl Label {
    pub fn new(appearance: &Appearance, text: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            text: text.into(),
            size: FieldSize::Md,
            required: false,
            disabled: false,
        }
    }

    /// The size of the text, a Field's label's at each size, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The Spec owns each size's type role (its size, line, weight and tracking) and
        // the foreground ink, as the web's `text-label text-foreground` at `md`.
        let slots = label_spec::resolve(label_spec::Props { size: field_step!(label_spec, self.size) });
        let label = if self.required {
            format!("{} *", self.text)
        } else {
            self.text.to_string()
        };
        slots
            .root
            .apply_styled(div(), a)
            .when(self.disabled, |label| label.text_color(a.palette().muted.gpui()))
            .child(label)
    }
}

/// Document reading container with measure width and layout-tier vertical rhythm.
///
/// The rhythm is Web `Prose`'s: blocks sit `layout_gap_sm` apart, a heading opens
/// `layout_gap_lg` (levels 1 and 2) or `layout_gap_md` (3 to 6) above itself, and the
/// block it introduces follows at `gap_md`. Add headings with [`Prose::heading`] so
/// Prose knows where a section opens; a heading added with `child` reads as a block.
#[derive(IntoElement)]
pub struct Prose {
    appearance: Appearance,
    measure: Measure,
    /// Each block, with the level of the heading it is, if it is one.
    blocks: Vec<(Option<u8>, AnyElement)>,
}

impl Prose {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            measure: Measure::Prose,
            blocks: Vec::new(),
        }
    }

    pub fn measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    /// Opens a section: the larger step above the heading, the component step below it.
    pub fn heading(mut self, heading: Heading) -> Self {
        self.blocks
            .push((Some(heading.level), heading.into_any_element()));
        self
    }

    /// The space above a block, after the block before it.
    fn space(&self, previous: Option<u8>, level: Option<u8>) -> gpui_kit::Pixels {
        let s = self.appearance.spatial();
        match (previous, level) {
            (Some(_), _) => s.gap_md(),
            (None, Some(1 | 2)) => s.layout_gap_lg(),
            (None, Some(_)) => s.layout_gap_md(),
            (None, None) => s.layout_gap_sm(),
        }
    }
}

impl ParentElement for Prose {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.blocks
            .extend(elements.into_iter().map(|element| (None, element)));
    }
}

impl RenderOnce for Prose {
    fn render(mut self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = self.appearance.clone();
        let mut el = a
            .text(TextRole::Body)
            .text_color(a.palette().ink.gpui())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col();
        let mut previous = None;
        for (index, (level, block)) in std::mem::take(&mut self.blocks).into_iter().enumerate() {
            // Nothing above the first block.
            if index > 0 {
                el = el.child(div().flex_shrink_0().h(self.space(previous, level)));
            }
            el = el.child(block);
            previous = level;
        }
        // The web's `prose` measure is 65ch: 65 advances of the body face's zero at the
        // body size, so the reading width follows Density and the Theme's type.
        let max_w = match self.measure {
            Measure::Prose => Some(prose_measure(&a, window)),
            measure => measure.max_width(),
        };
        if let Some(max_w) = max_w {
            el = el.max_w(max_w);
        }
        el
    }
}

/// 65ch of the body role, as CSS measures `ch`: the advance of `0` in the body face.
pub(crate) fn prose_measure(a: &Appearance, window: &Window) -> gpui_kit::Pixels {
    characters(a, TextRole::Body, 65., window)
}

/// So many `ch` of a role's own face and size: 65 are the web's `max-w-prose` on its text.
pub(crate) fn characters(a: &Appearance, role: TextRole, count: f32, window: &Window) -> gpui_kit::Pixels {
    let size = a.text_size(role);
    let font = gpui_kit::Font {
        weight: a.text_weight(role).unwrap_or_default(),
        ..gpui_kit::font(a.text_family(role))
    };
    let text = window.text_system();
    let id = text.resolve_font(&font);
    text.advance(id, size, '0')
        .map_or(px(624. / 65. * count), |advance| advance.width * count)
}

/// The sizes of a [`SectionHeading`], relative to Density, then the Theme's `Display` role. A
/// [`FieldSize`] converts.
pub type SectionHeadingSize = section_heading_spec::Size;

impl From<FieldSize> for SectionHeadingSize {
    fn from(size: FieldSize) -> Self {
        field_step!(section_heading_spec, size)
    }
}

/// A section's title with a line about it and its actions, over a rule. Its outline level and
/// its size are separate choices.
#[derive(IntoElement)]
pub struct SectionHeading {
    appearance: Appearance,
    id: Option<ElementId>,
    title: SharedString,
    eyebrow: Option<SharedString>,
    description: Option<SharedString>,
    leading: Option<AnyElement>,
    level: u8,
    size: SectionHeadingSize,
    rule: bool,
    close: bool,
    actions: crate::Children,
}

impl SectionHeading {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            title: title.into(),
            eyebrow: None,
            description: None,
            leading: None,
            level: 2,
            size: SectionHeadingSize::Md,
            rule: true,
            close: false,
            actions: crate::Children::new(),
        }
    }

    /// Names the heading, whose title is then `(id, "title")` for assistive technology. A title
    /// that changes under the same id comes in as a new row does.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The title's level in the outline, 1 to 6; its size stays the section's.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// The size of the title, the line about it and the space between them, relative to Density,
    /// or the Theme's `Display` role. Defaults to `Md`.
    pub fn size(mut self, size: impl Into<SectionHeadingSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Draws the line under the heading and keeps its space. It does by default.
    pub fn rule(mut self, rule: bool) -> Self {
        self.rule = rule;
        self
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Stands before the words and says nothing to assistive technology.
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// The heading's controls, at the end of its line.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Sets the actions level with the top of the title, as a card's heading does.
    pub(crate) fn close(mut self) -> Self {
        self.close = true;
        self
    }
}

impl RenderOnce for SectionHeading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's roles and space at this size, the same as the web's.
        let slots = section_heading_spec::resolve(section_heading_spec::Props {
            size: self.size,
            rule: match self.rule {
                true => section_heading_spec::Rule::True,
                false => section_heading_spec::Rule::False,
            },
        });
        let role = slots.title.resolve_role(a).unwrap_or(TextRole::Heading);
        let arrival = self.id.clone().and_then(|id| {
            super::motion::text_arrival(ElementId::from((id, "title-in")), &self.title, a, window, cx)
        });
        let title = slots.title.apply_text(a.text(role), a).font_family(a.text_family(role)).child(self.title);
        let title = title.when_some(arrival, |title, frame| title.relative().top(frame.offset).opacity(frame.opacity));
        let title = match self.id.clone() {
            Some(id) => title
                .id((id, "title"))
                .test_support()
                .role(Role::Heading)
                .aria_level(self.level as usize)
                .into_any_element(),
            None => title.into_any_element(),
        };
        let line = slots.description.resolve_role(a).unwrap_or(TextRole::Body);
        let description = self.description.map(|text| {
            slots.description.apply_text(a.text(line), a).max_w(characters(a, line, 65., window)).child(text)
        });
        let words = slots
            .text
            .apply(div(), a)
            .flex_1()
            .min_w_0()
            .children(self.eyebrow.map(|eyebrow| Eyebrow::new(a, eyebrow)))
            .child(title)
            .children(description);
        let words = match self.leading {
            Some(leading) => {
                let leading = slots.leading.apply(div(), a).child(leading);
                slots.group.apply(div(), a).flex_1().child(leading).child(words)
            }
            None => words,
        };
        let actions = self.actions;
        let row = slots
            .root
            .apply(div(), a)
            .w_full()
            .min_w_0()
            .when(self.close, |row| row.items_start())
            .child(words)
            .when(!actions.is_empty(), |row| row.child(slots.actions.apply(div(), a).children(actions)));
        match self.id {
            Some(id) => row.id(id).test_support().into_any_element(),
            None => row.into_any_element(),
        }
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use gpui_kit::{HeadlessAppContext, platform};
    use std::sync::Arc;

    #[test]
    fn every_tone_ink_reads_on_canvas_raised_and_sunken_in_every_theme_and_scheme() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            let a = Appearance::initialize(cx, crate::Scheme::Light);
            for direction in [
                crate::ThemeDirection::Application,
                crate::ThemeDirection::Marketing,
                crate::ThemeDirection::Article,
            ] {
                a.set_theme(direction, cx).unwrap();
                for scheme in [crate::Scheme::Light, crate::Scheme::Dark] {
                    a.set_scheme(scheme, cx);
                    let p = a.palette();
                    for tone in [
                        TextTone::Neutral,
                        TextTone::Info,
                        TextTone::Success,
                        TextTone::Warning,
                        TextTone::Danger,
                        TextTone::Highlight,
                    ] {
                        for (ground, colour) in [("canvas", p.canvas), ("raised", p.raised), ("sunken", p.sunken)] {
                            let ratio = feedback::contrast(a.tone_ink(tone), colour.gpui());
                            assert!(ratio >= 4.5, "{direction:?} {scheme:?} {tone:?} on {ground}: {ratio:.2}");
                        }
                    }
                }
            }
            // A Tone converts, and reads the same ink a Badge sets its copy in.
            assert_eq!(a.tone_ink(Tone::Danger), feedback::colors(&a, Tone::Danger).foreground.gpui());
        });
    }

    #[test]
    fn every_role_sets_a_whole_pixel_line_a_half_rounding_up_as_the_web() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            let a = Appearance::initialize(cx, crate::Scheme::Light);
            // CSS `round(nearest)`: 11px snug is 14 (13.75), 13px at 1.5 is 20 (19.5).
            assert_eq!(Appearance::whole_line(gpui_kit::px(11.), 1.25), gpui_kit::px(14.));
            assert_eq!(Appearance::whole_line(gpui_kit::px(13.), 1.5), gpui_kit::px(20.));
            for density in crate::Density::ALL {
                let a = a.region(Some(density));
                for role in [TextRole::Body, TextRole::Caption, TextRole::Eyebrow, TextRole::Label, TextRole::Code,
                    TextRole::Heading, TextRole::Title, TextRole::Display, TextRole::Tag] {
                    let line = f32::from(a.text_line_height(role));
                    assert_eq!(line, line.round(), "{density:?} {role:?}: {line}");
                }
            }
        });
    }

    #[test]
    fn outline_and_caption_defaults_yield_to_explicit_overrides_in_either_order() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            let a = Appearance::initialize(cx, crate::Scheme::Light);
            for level in 1..=6 {
                let heading = Heading::new(&a, "Title").level(level);
                assert_eq!(
                    matches!(heading.resolved_role(), TextRole::Title),
                    level == 1
                );
            }
            for heading in [
                Heading::new(&a, "Title").role(TextRole::Heading).level(1),
                Heading::new(&a, "Title").level(1).role(TextRole::Heading),
            ] {
                assert!(matches!(heading.resolved_role(), TextRole::Heading));
            }
            let caption = || Text::new(&a, "Caption").role(TextRole::Caption);
            assert_eq!(caption().resolved_ink(), text::Ink::Muted);
            assert_eq!(caption().muted(false).resolved_ink(), text::Ink::Default);
            assert_eq!(
                Text::new(&a, "Caption")
                    .muted(false)
                    .role(TextRole::Caption)
                    .resolved_ink(),
                text::Ink::Default
            );
            assert_eq!(
                caption().role(TextRole::Body).resolved_ink(),
                text::Ink::Default
            );
        });
    }
}
