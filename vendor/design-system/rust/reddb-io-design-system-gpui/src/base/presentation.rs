use super::{
    Logo,
    typography::{Eyebrow, Heading, Text},
};
use crate::{Appearance, Density, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, BoxShadow, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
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
            .when(raised, |frame| {
                let shadow = p.scrim.unwrap_or(p.ink).gpui().opacity(0.14);
                frame.shadow(vec![BoxShadow::new(px(0.), px(2.), shadow).blur_radius(px(8.))])
            })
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

/// Ordered sequence of presentation slides spaced by page-layout Density.
#[derive(IntoElement)]
pub struct Deck {
    appearance: Appearance,
    id: ElementId,
    slides: crate::Children,
}

impl Deck {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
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
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(self.appearance.spatial().layout_gap_lg())
            .children(self.slides)
    }
}

/// Opening title slide composed inside `SlideFrame`.
#[derive(IntoElement)]
pub struct TitleSlide {
    appearance: Appearance,
    title: SharedString,
    subtitle: Option<SharedString>,
    eyebrow: Option<SharedString>,
    show_logo: bool,
}

impl TitleSlide {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            subtitle: None,
            eyebrow: None,
            show_logo: true,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    pub fn logo(mut self, show: bool) -> Self {
        self.show_logo = show;
        self
    }
}

impl RenderOnce for TitleSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut frame = SlideFrame::new(a);
        if self.show_logo {
            frame = frame.child(Logo::new(a));
        }
        if let Some(eyebrow) = self.eyebrow {
            frame = frame.child(Eyebrow::new(a, eyebrow));
        }
        frame = frame.child(Heading::new(a, self.title).level(1).role(TextRole::Title));
        if let Some(subtitle) = self.subtitle {
            frame = frame.child(Text::new(a, subtitle).muted(true));
        }
        frame
    }
}

/// Section divider slide composed inside `SlideFrame`.
#[derive(IntoElement)]
pub struct SectionSlide {
    appearance: Appearance,
    title: SharedString,
    eyebrow: Option<SharedString>,
}

impl SectionSlide {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            eyebrow: None,
        }
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }
}

impl RenderOnce for SectionSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let mut frame = SlideFrame::new(a);
        if let Some(eyebrow) = self.eyebrow {
            frame = frame.child(Eyebrow::new(a, eyebrow));
        }
        frame.child(Heading::new(a, self.title).role(TextRole::Title))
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
