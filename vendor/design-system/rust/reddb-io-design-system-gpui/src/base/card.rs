use super::parts::word_width;
use super::{LoadingIndicator, LoadingIndicatorSize, Tone, feedback};
use crate::Plane;
use crate::{Appearance, ControlSize, Surface, specs::card as spec};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, TestSupportExt, Window, div, px,
    prelude::FluentBuilder as _, transparent_black,
};

/// Edge treatment of a Card, matching Web `CardVariant`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardVariant {
    #[default]
    Outline,
    Plain,
}

/// Size of the whole Card relative to Density, matching Web `CardSize`: its insets, title,
/// text and rhythm, and the controls inside, one step below.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardSize {
    /// A dense panel beside a tool.
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    /// A card that leads its page.
    Xl,
}

impl From<super::FieldSize> for CardSize {
    fn from(size: super::FieldSize) -> Self {
        match size {
            super::FieldSize::Xs => Self::Xs,
            super::FieldSize::Sm => Self::Sm,
            super::FieldSize::Md => Self::Md,
            super::FieldSize::Lg => Self::Lg,
            super::FieldSize::Xl => Self::Xl,
        }
    }
}

impl CardSize {
    /// The step of the controls inside, `CARD_CONTROL_SIZES` on the web.
    fn controls(self) -> ControlSize {
        match self {
            Self::Xs => ControlSize::TwoXs,
            Self::Sm => ControlSize::Xs,
            Self::Md => ControlSize::Sm,
            Self::Lg => ControlSize::Md,
            Self::Xl => ControlSize::Lg,
        }
    }
}

/// Density-owned inset applied to every Card section, in place of the size's own, matching
/// Web `CardPadding`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardPadding {
    None,
    Sm,
    #[default]
    Md,
}

/// Corner radius of a Card. The web Card keeps the panel radius; a composition that squares
/// its tiles (a compact FeatureGrid) sets `rounded-none` on it, and `None` here.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardRadius {
    None,
    #[default]
    Panel,
}

/// Alignment of footer actions inside a Card, matching Web `CardActionsAlign`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardActionsAlign {
    Start,
    Center,
    #[default]
    End,
    Between,
}

/// A universal bounded surface whose section spacing follows local Density.
/// Mirrors Web `kits/base/src/Card.svelte` and `kits/base/react/src/Card.tsx`.
#[derive(IntoElement)]
pub struct Card {
    appearance: Appearance,
    id: Option<ElementId>,
    variant: CardVariant,
    tone: Tone,
    size: CardSize,
    padding: Option<CardPadding>,
    radius: CardRadius,
    actions_align: CardActionsAlign,
    raised: bool,
    lifts: bool,
    busy: bool,
    busy_label: SharedString,
    busy_label_hidden: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    header: Option<AnyElement>,
    header_actions: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: crate::Children,
}

impl Card {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance
                .with_surface(Surface::Raised)
                .with_control_size(CardSize::Md.controls()),
            id: None,
            variant: CardVariant::Outline,
            tone: Tone::Neutral,
            size: CardSize::Md,
            padding: None,
            radius: CardRadius::Panel,
            actions_align: CardActionsAlign::End,
            raised: false,
            lifts: false,
            busy: false,
            busy_label: "Loading card content".into(),
            busy_label_hidden: false,
            title: None,
            description: None,
            header: None,
            header_actions: None,
            footer: None,
            children: crate::Children::new(),
        }
    }

    /// Returns the Card's chrome-scoped `Appearance` (`Surface::Raised` and the size's control
    /// step), matching the web's `CONTROL_SIZE_CONTEXT` inside `<Card>`.
    pub fn chrome_appearance(&self) -> Appearance {
        self.appearance.clone()
    }

    pub fn actions_align(mut self, align: CardActionsAlign) -> Self {
        self.actions_align = align;
        self
    }

    pub fn raised(mut self, raised: bool) -> Self {
        self.raised = raised;
        self
    }

    /// Rises under the pointer and rests flat, for a card that is one link. It fills the
    /// height it is given, so the cards of a row stay level.
    #[allow(dead_code)] // Only the Marketing kit asks for it.
    pub(crate) fn lifts(mut self) -> Self {
        self.lifts = true;
        self
    }

    /// Marks the Card as busy while an async save/refresh is in flight.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Names the work announced while keeping the card content available.
    pub fn busy_label(mut self, label: impl Into<SharedString>) -> Self {
        self.busy_label = label.into();
        self
    }

    /// Hides the visible text but retains the status label for accessibility.
    pub fn busy_label_hidden(mut self, hidden: bool) -> Self {
        self.busy_label_hidden = hidden;
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the whole Card's size; `Md` by default. Set it before `child_with`,
    /// `header_actions_with` and `footer_with`, whose controls take its step.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self.appearance = self.appearance.with_control_size(size.controls());
        self
    }

    /// The inset of every section, in place of the size's own.
    pub fn padding(mut self, padding: CardPadding) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Corner radius; defaults to the panel radius, as the web Card.
    pub fn radius(mut self, radius: CardRadius) -> Self {
        self.radius = radius;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn header_actions(mut self, actions: impl IntoElement) -> Self {
        self.header_actions = Some(actions.into_any_element());
        self
    }

    /// Builds header actions with the Card's appearance, whose controls stand one step below its size.
    pub fn header_actions_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(&Appearance) -> E,
    ) -> Self {
        let chrome = self.appearance.clone();
        self.header_actions = Some(build(&chrome).into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Builds body content with the Card's appearance, whose controls stand one step below its
    /// size, as the web's controls do inside a `<Card>`. Content given through `child` keeps the
    /// appearance it was built with.
    pub fn child_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(&Appearance) -> E,
    ) -> Self {
        let chrome = self.appearance.clone();
        self.children.push(build(&chrome).into_any_element());
        self
    }

    /// Builds footer actions with the Card's appearance, whose controls stand one step below its size.
    pub fn footer_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(&Appearance) -> E,
    ) -> Self {
        let chrome = self.appearance.clone();
        self.footer = Some(build(&chrome).into_any_element());
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let palette = a.palette();
        let slots = spec::resolve(spec::Props {
            padding: match self.padding {
                None => spec::Padding::Auto,
                Some(CardPadding::None) => spec::Padding::None,
                Some(CardPadding::Sm) => spec::Padding::Sm,
                Some(CardPadding::Md) => spec::Padding::Md,
            },
            size: match self.size {
                CardSize::Xs => spec::Size::Xs,
                CardSize::Sm => spec::Size::Sm,
                CardSize::Md => spec::Size::Md,
                CardSize::Lg => spec::Size::Lg,
                CardSize::Xl => spec::Size::Xl,
            },
            variant: match self.variant {
                CardVariant::Outline => spec::Variant::Outline,
                CardVariant::Plain => spec::Variant::Plain,
            },
        });
        let (bg, fg, desc_fg, border) = match self.tone {
            // The web's outline edge is `border-muted`: the translucent `muted` role.
            Tone::Neutral => (
                palette.raised.gpui(),
                palette.ink.gpui(),
                palette.muted.gpui(),
                palette.border_muted().gpui(),
            ),
            tone => {
                let c = feedback::colors(a, tone);
                (
                    c.surface.gpui(),
                    c.foreground.gpui(),
                    c.foreground.gpui(),
                    c.border.gpui(),
                )
            }
        };
        let divider = match self.variant {
            CardVariant::Outline => border,
            CardVariant::Plain => transparent_black(),
        };

        let mut root = super::motion::with_hover_lift(
            slots
                .root
                .apply(div(), a)
                .border_color(divider)
                .bg(bg)
                .text_color(fg)
                .when(self.radius == CardRadius::None, |root| root.rounded(px(0.)))
                .when(self.lifts, |root| root.w_full()),
            a,
            !self.raised && !self.lifts,
        );
        if self.raised {
            // The web's `shadow-elevation-raised`.
            root = root.shadow(a.elevation_shadow(crate::Elevation::Raised));
        }

        // The web tints an outline Card's header and footer with the sunken surface at 65% and
        // 80% over the raised ground.
        let (header_bg, footer_bg) = match (self.variant, self.tone) {
            (CardVariant::Outline, Tone::Neutral) => {
                (palette.sunken.gpui().opacity(0.65), palette.sunken.gpui().opacity(0.8))
            }
            _ => (bg, bg),
        };

        if self.header.is_some()
            || self.header_actions.is_some()
            || self.title.is_some()
            || self.description.is_some()
        {
            let mut header_box = slots
                .header
                .apply(div(), a)
                .bg(header_bg)
                .border_b_1()
                .border_color(divider);
            if let Some(custom) = self.header {
                header_box = header_box.child(custom);
            } else if let Some(actions) = self.header_actions {
                // Actions that would cut a word of the title go under it.
                let words = |slot: &crate::specs::SpecSlot, text: &Option<SharedString>, weight| {
                    let role = slot.resolve_role(a).zip(text.as_ref());
                    role.map_or(px(0.), |(role, text)| word_width(a, role, weight, text, window))
                };
                let medium = (self.size == CardSize::Xs).then_some(FontWeight::MEDIUM);
                let widest = words(&slots.title, &self.title, medium).max(words(&slots.description, &self.description, None));
                let mut meta = div().flex_1().min_w(widest).flex().flex_col().gap(slots.header.resolve_gap(a).unwrap_or(s.gap_sm()));
                if let Some(title) = self.title {
                    meta = meta.child(slots.title.apply_text(div(), a).text_color(fg).child(title));
                }
                if let Some(description) = self.description {
                    meta = meta.child(slots.description.apply_text(div(), a).text_color(desc_fg).child(description));
                }
                header_box = header_box.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .justify_between()
                        .gap(s.gap_md())
                        .child(meta)
                        .child(div().flex_shrink_0().child(actions)),
                );
            } else {
                if let Some(title) = self.title {
                    header_box = header_box.child(slots.title.apply_text(div(), a).text_color(fg).child(title));
                }
                if let Some(description) = self.description {
                    header_box = header_box.child(slots.description.apply_text(div(), a).text_color(desc_fg).child(description));
                }
            }
            root = root.child(header_box);
        }

        let mut body = slots.body.apply(div(), a).flex_1();
        if self.busy {
            let id = self.id.clone().unwrap_or_else(|| "card".into());
            // A row, so the status keeps its own width at the start, as the
            // web's inline indicator does in the Card's block body.
            body = body.child(
                div().mb(a.spatial().gap_sm()).flex().child(
                    LoadingIndicator::new(a, (id, "busy"), self.busy_label)
                        .size(LoadingIndicatorSize::Small)
                        .label_hidden(self.busy_label_hidden),
                ),
            );
        }
        root = root.child(body.children(self.children));

        if let Some(footer) = self.footer {
            let mut footer_box = slots
                .footer
                .apply(div(), a)
                .bg(footer_bg)
                .border_t_1()
                .border_color(divider);
            footer_box = match self.actions_align {
                CardActionsAlign::Start => footer_box.justify_start(),
                CardActionsAlign::Center => footer_box.justify_center(),
                CardActionsAlign::End => footer_box.justify_end(),
                CardActionsAlign::Between => footer_box.justify_between(),
            };
            root = root.child(footer_box.child(footer));
        }

        let card = if let Some(id) = self.id {
            root.id(id).test_support().into_any_element()
        } else {
            root.into_any_element()
        };
        // A raised Card lifts on the hover of a box that stays put, so the strip it rises from stays its own.
        let card = if self.lifts {
            super::motion::hover_lift_shell(card).flex().into_any_element()
        } else if self.raised {
            super::motion::hover_lift_shell(card).into_any_element()
        } else {
            card
        };
        // A hint inside reads the Card's plane: raised, or tinted in a tone.
        let plane = if self.tone == Tone::Neutral { Plane::Raised } else { Plane::Tinted };
        crate::on_plane(plane, card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use crate::base::Button;
    use gpui_kit::{
        AppContext as _, Context, HeadlessAppContext, Pixels, Render, WindowOptions, open_window, platform, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    const SIZES: [CardSize; 5] = [CardSize::Xs, CardSize::Sm, CardSize::Md, CardSize::Lg, CardSize::Xl];

    struct Cards(Appearance);

    impl Render for Cards {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().items_start().children(SIZES.iter().enumerate().map(|(index, &size)| {
                div().flex_none().w(px(225.)).child(
                    Card::new(&self.0)
                        .size(size)
                        .id(("card", index))
                        .title("Deployment")
                        .header_actions_with(|a| Button::new(a, ("open", index), "Open"))
                        .child_with(|_| div().id(("body", index)).test_support().child("Healthy")),
                )
            }))
        }
    }

    /// The numbers the web's Card comes out at, at Compact.
    #[test]
    fn a_size_sets_the_inset_and_the_controls_and_a_title_is_never_cut_by_an_action() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let handle = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light).region(Some(crate::Density::Compact));
            open_window(WindowOptions { show: false, focus: false, ..Default::default() }, cx, |_, cx| cx.new(|_| Cards(a))).unwrap().0
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let edge = px(1.);
            let drawn: Vec<(Pixels, Pixels, bool)> = (0..SIZES.len())
                .map(|index| {
                    let card = window.find(("card", index)).bounds();
                    let open = window.within(("card", index)).find(("open", index)).bounds();
                    let body = window.within(("card", index)).find(("body", index)).bounds();
                    // An action beside the title starts at the header's inset; under it, a line lower.
                    (body.left() - card.left() - edge, open.size.height, open.top() - card.top() > body.left() - card.left() + edge)
                })
                .collect();
            let pixels = |inset: f32, control: f32, under: bool| (px(inset), px(control), under);
            assert_eq!(
                drawn,
                [pixels(6., 18., false), pixels(10., 20., false), pixels(14., 24., false), pixels(22., 28., false), pixels(22., 36., true)]
            );
        })
        .unwrap();
    }
}
