use super::{
    Logo,
    typography::{Eyebrow, Heading, Text},
};
use crate::{Appearance, Density, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _,
};

/// The ground a slide is set on, as the web's `surface`: the page `Background`
/// (default) or the `Raised` elevation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SlideSurface {
    #[default]
    Background,
    Raised,
}

/// A 16:9 presentation slide, as the web's: the frame keeps its aspect at every
/// width and clips, the content sits in the safe title area inside the
/// `section-inset` margin, and the slide number sits in the bottom margin.
///
/// The web composes a slide on a 60rem canvas and zooms it to the frame, so
/// type and rhythm shrink with a narrow frame. GPUI sizes are absolute, so here
/// the content keeps its size and the frame clips what no longer fits.
#[derive(IntoElement)]
pub struct SlideFrame {
    appearance: Appearance,
    children: crate::Children,
    label: Option<SharedString>,
    number: Option<u32>,
    total: Option<u32>,
    surface: SlideSurface,
}

impl SlideFrame {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.region(Some(Density::Comfortable)),
            children: crate::Children::new(),
            label: None,
            number: None,
            total: None,
            surface: SlideSurface::Background,
        }
    }

    /// The slide's accessible name, announced as a group, as the web's `label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The slide's position in its deck, shown in the bottom margin.
    pub fn number(mut self, number: u32) -> Self {
        self.number = Some(number);
        self
    }

    /// How many slides the deck has, shown after the number ("1 / 7").
    pub fn total(mut self, total: u32) -> Self {
        self.total = Some(total);
        self
    }

    /// The ground the slide is set on.
    pub fn surface(mut self, surface: SlideSurface) -> Self {
        self.surface = surface;
        self
    }
}

impl ParentElement for SlideFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SlideFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let inset = a.spatial().section_inset();
        let raised = self.surface == SlideSurface::Raised;
        // The web's hairline: `border-muted` on the page ground, the raised edge
        // and shadow on the raised elevation.
        let (ground, edge) = if raised {
            (p.raised.gpui(), p.border.gpui())
        } else {
            (p.canvas.gpui(), p.border_muted().gpui())
        };
        let glyphs: Option<SharedString> = self.number.map(|number| match self.total {
            Some(total) => format!("{number} / {total}").into(),
            None => number.to_string().into(),
        });
        let position: Option<SharedString> = self.number.map(|number| match self.total {
            Some(total) => format!("Slide {number} of {total}").into(),
            None => format!("Slide {number}").into(),
        });
        let frame = div()
            .relative()
            .w_full()
            .min_w_0()
            .aspect_ratio(16. / 9.)
            .overflow_hidden()
            .rounded(a.panel_radius())
            .border_1()
            .border_color(edge)
            .bg(ground)
            .text_color(p.ink.gpui())
            .when(raised, |frame| frame.shadow(a.elevation_shadow(crate::Elevation::Raised)))
            .child(
                div()
                    .size_full()
                    .min_h_0()
                    .p(inset)
                    .flex()
                    .flex_col()
                    .gap(a.spatial().layout_gap_md())
                    .children(self.children),
            )
            .when_some(glyphs, |frame, glyphs| {
                frame.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(inset)
                        .px(inset)
                        .flex()
                        .items_center()
                        .justify_end()
                        .font_family(a.sans_family())
                        .type_role_tight(a, TextRole::Caption)
                        .font_features(crate::tabular_figures())
                        .text_color(p.muted.gpui())
                        .child(glyphs),
                )
            });
        match self.label {
            Some(label) => {
                let name: SharedString = match &position {
                    Some(position) => format!("{label}, {position}").into(),
                    None => label,
                };
                div()
                    .id(SharedString::from(format!("slide-{name}")))
                    .test_support()
                    .role(Role::Group)
                    .aria_label(name)
                    .w_full()
                    .min_w_0()
                    .child(frame)
                    .into_any_element()
            }
            None => frame.into_any_element(),
        }
    }
}

/// Slides in reading order, one under the other, with the page layout's space between them.
#[derive(IntoElement)]
pub struct Deck {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    slides: crate::Children,
}

impl Deck {
    /// `label` names the deck, a region of the page.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            slides: crate::Children::new(),
        }
    }
}

impl ParentElement for Deck {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.slides.extend(elements);
    }
}

impl RenderOnce for Deck {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(self.appearance.spatial().layout_gap_lg())
            .children(self.slides)
    }
}

/// The web's `slideLayout` body: it fills the safe title area, its parts never
/// past it. Layout rhythm is pinned to the frame, as the web's stage pins the
/// layout tier, so a slide keeps its proportions at every Density.
fn slide_body(appearance: &Appearance) -> gpui_kit::Div {
    let pinned = appearance.region(Some(Density::Comfortable));
    div()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(pinned.spatial().layout_gap_lg())
}

/// The web's centred header group: an eyebrow, the title in the display role,
/// and a lede in the heading role and secondary ink, centred in the safe area.
fn centred_header(
    appearance: &Appearance,
    eyebrow: Option<SharedString>,
    title: SharedString,
    level: u8,
    lede: Option<SharedString>,
) -> gpui_kit::Div {
    let a = appearance;
    let pinned = a.region(Some(Density::Comfortable));
    div()
        .my_auto()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(pinned.spatial().layout_gap_sm())
        .when_some(eyebrow, |header, eyebrow| header.child(Eyebrow::new(a, eyebrow)))
        .child(Heading::new(a, title).id("slide-title").level(level).role(TextRole::Display))
        .when_some(lede, |header, lede| {
            header.child(Text::new(a, lede).id("slide-lede").role(TextRole::Heading).muted(true))
        })
}

/// A deck's opening slide, as the web's TitleSlide: an eyebrow, the title in the
/// display role and a subtitle, centred in the safe area, and the presenter at
/// the foot.
#[derive(IntoElement)]
pub struct TitleSlide {
    appearance: Appearance,
    title: SharedString,
    subtitle: Option<SharedString>,
    eyebrow: Option<SharedString>,
    presenter: Option<SharedString>,
    level: u8,
    label: Option<SharedString>,
    number: Option<u32>,
    total: Option<u32>,
    surface: SlideSurface,
    show_logo: bool,
}

impl TitleSlide {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            subtitle: None,
            eyebrow: None,
            presenter: None,
            level: 2,
            label: None,
            number: None,
            total: None,
            surface: SlideSurface::Background,
            show_logo: false,
        }
    }

    /// One line under the title, in the heading role and secondary ink, as the web's `subtitle`.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// A micro-label above the title, such as the event or the series, as the web's `eyebrow`.
    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// Who presents and when, at the foot of the slide, as the web's `presenter`.
    pub fn presenter(mut self, presenter: impl Into<SharedString>) -> Self {
        self.presenter = Some(presenter.into());
        self
    }

    /// The title's outline level, as the web's `level`. Defaults to 2, so a page
    /// heading can sit above the deck.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level;
        self
    }

    /// The slide's accessible name, as the web's `label`. Defaults to the title.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The slide's position in its deck, shown in the bottom margin.
    pub fn number(mut self, number: u32) -> Self {
        self.number = Some(number);
        self
    }

    /// How many slides the deck has, shown after the number.
    pub fn total(mut self, total: u32) -> Self {
        self.total = Some(total);
        self
    }

    /// The ground the slide is set on: the page `Background` (default) or `Raised`.
    pub fn surface(mut self, surface: SlideSurface) -> Self {
        self.surface = surface;
        self
    }

    /// Sets the RedDB logo above the header. Off by default: the web's TitleSlide draws none.
    pub fn logo(mut self, show: bool) -> Self {
        self.show_logo = show;
        self
    }
}

impl RenderOnce for TitleSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut frame = SlideFrame::new(a)
            .label(self.label.unwrap_or_else(|| self.title.clone()))
            .surface(self.surface);
        if let Some(number) = self.number {
            frame = frame.number(number);
        }
        if let Some(total) = self.total {
            frame = frame.total(total);
        }
        frame.child(
            slide_body(a)
                .when(self.show_logo, |body| body.child(Logo::new(a)))
                .child(centred_header(a, self.eyebrow, self.title, self.level, self.subtitle))
                .when_some(self.presenter, |body, presenter| {
                    body.child(div().mt_auto().child(Text::new(a, presenter).id("slide-presenter").muted(true)))
                }),
        )
    }
}

/// A section divider, as the web's SectionSlide: an eyebrow, the section's title
/// in the display role and a summary, centred in the safe area.
#[derive(IntoElement)]
pub struct SectionSlide {
    appearance: Appearance,
    title: SharedString,
    eyebrow: Option<SharedString>,
    summary: Option<SharedString>,
    level: u8,
    label: Option<SharedString>,
    number: Option<u32>,
    total: Option<u32>,
    surface: SlideSurface,
}

impl SectionSlide {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            eyebrow: None,
            summary: None,
            level: 2,
            label: None,
            number: None,
            total: None,
            surface: SlideSurface::Background,
        }
    }

    /// A micro-label above the title, such as "Part 2", as the web's `eyebrow`.
    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// One line on what the section covers, in the heading role and secondary ink,
    /// as the web's `summary`.
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// The title's outline level, as the web's `level`. Defaults to 2.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level;
        self
    }

    /// The slide's accessible name, as the web's `label`. Defaults to the title.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The slide's position in its deck, shown in the bottom margin.
    pub fn number(mut self, number: u32) -> Self {
        self.number = Some(number);
        self
    }

    /// How many slides the deck has, shown after the number.
    pub fn total(mut self, total: u32) -> Self {
        self.total = Some(total);
        self
    }

    /// The ground the slide is set on: the page `Background` (default) or `Raised`.
    pub fn surface(mut self, surface: SlideSurface) -> Self {
        self.surface = surface;
        self
    }
}

impl RenderOnce for SectionSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut frame = SlideFrame::new(a)
            .label(self.label.unwrap_or_else(|| self.title.clone()))
            .surface(self.surface);
        if let Some(number) = self.number {
            frame = frame.number(number);
        }
        if let Some(total) = self.total {
            frame = frame.total(total);
        }
        frame.child(slide_body(a).child(centred_header(a, self.eyebrow, self.title, self.level, self.summary)))
    }
}

/// Two-column comparative slide composed inside `SlideFrame`.
#[derive(IntoElement)]
pub struct TwoColumnSlide {
    appearance: Appearance,
    title: SharedString,
    left: AnyElement,
    right: AnyElement,
}

impl TwoColumnSlide {
    pub fn new(
        appearance: &Appearance,
        title: impl Into<SharedString>,
        left: impl IntoElement,
        right: impl IntoElement,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            left: left.into_any_element(),
            right: right.into_any_element(),
        }
    }
}

impl RenderOnce for TwoColumnSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        SlideFrame::new(a)
            .child(Heading::new(a, self.title).role(TextRole::Heading))
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .gap(a.spatial().layout_gap_md())
                    .child(div().flex_1().min_w_0().child(self.left))
                    .child(div().flex_1().min_w_0().child(self.right)),
            )
    }
}

/// Focal figure/chart slide with heading and optional caption inside `SlideFrame`.
#[derive(IntoElement)]
pub struct FigureSlide {
    appearance: Appearance,
    title: SharedString,
    figure: AnyElement,
    caption: Option<SharedString>,
}

impl FigureSlide {
    pub fn new(
        appearance: &Appearance,
        title: impl Into<SharedString>,
        figure: impl IntoElement,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            figure: figure.into_any_element(),
            caption: None,
        }
    }

    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

impl RenderOnce for FigureSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut frame = SlideFrame::new(a)
            .child(Heading::new(a, self.title).role(TextRole::Heading))
            .child(div().flex_1().min_w_0().child(self.figure));
        if let Some(caption) = self.caption {
            frame = frame.child(Text::new(a, caption).role(TextRole::Caption).muted(true));
        }
        frame
    }
}

/// Editorial quotation slide with attribution inside `SlideFrame`.
#[derive(IntoElement)]
pub struct QuoteSlide {
    appearance: Appearance,
    quote: SharedString,
    attribution: Option<SharedString>,
}

impl QuoteSlide {
    pub fn new(appearance: &Appearance, quote: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            quote: quote.into(),
            attribution: None,
        }
    }

    pub fn attribution(mut self, attribution: impl Into<SharedString>) -> Self {
        self.attribution = Some(attribution.into());
        self
    }
}

impl RenderOnce for QuoteSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut frame = SlideFrame::new(a)
            .child(Heading::new(a, format!("“{}”", self.quote)).role(TextRole::Title));
        if let Some(attr) = self.attribution {
            frame = frame.child(Text::new(a, format!("— {attr}")).muted(true));
        }
        frame
    }
}

/// Structured bulleted list slide inside `SlideFrame`.
#[derive(IntoElement)]
pub struct BulletsSlide {
    appearance: Appearance,
    title: SharedString,
    items: Vec<SharedString>,
}

impl BulletsSlide {
    pub fn new(
        appearance: &Appearance,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            items: items.into_iter().map(Into::into).collect(),
        }
    }
}

impl RenderOnce for BulletsSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut list = div()
            .flex()
            .flex_col()
            .gap(a.spatial().layout_gap_sm());
        for item in self.items {
            list = list.child(Text::new(a, format!("• {item}")));
        }
        SlideFrame::new(a)
            .child(Heading::new(a, self.title).role(TextRole::Heading))
            .child(list)
    }
}
