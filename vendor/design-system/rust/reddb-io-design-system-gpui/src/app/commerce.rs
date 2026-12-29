//! A store's own parts: its bar, a product at length, what it does, what people say of it, why to
//! buy here, what an order comes to and the form that places it, as the web's `StoreNavigation`,
//! `ProductOverview`, `ProductFeature`, `Review`, `Incentive`, `OrderSummary` and `CheckoutForm`.
use crate::base::parts::{Enter, Open, Submit, measured, own_width, refusal, words};
use crate::base::spec_sizes::field_step;
use crate::base::{
    Avatar, Button, ButtonVariant, Card, DescriptionList, DescriptionListItem, Field, FieldSize, Fieldset, Form, Image,
    Input, Link, MediaObject, Navbar, NavbarCollapse, Rating, SectionHeading, motion,
};
use crate::specs::{
    checkout_form as checkout_spec, description_list as lines_spec, incentive as incentive_spec,
    order_summary as summary_spec, product_feature as feature_spec, product_overview as overview_spec,
    review as review_spec, store_navigation as store_spec,
};
use crate::{Appearance, ContainerStep, TextRole};
use gpui_kit::component::{Icon, Sizable as _, input::InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Focusable as _, ImageSource, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, px,
};
use std::rc::Rc;

/// The muted ground a picture stands on while it loads, or where it does not fill its place.
fn ground(a: &Appearance) -> gpui_kit::Hsla {
    crate::base::feedback::colors(a, crate::base::Tone::Neutral).surface.gpui()
}

/// A place in a store that its bar leads to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoreNavigationItem {
    pub id: SharedString,
    pub label: SharedString,
    pub href: SharedString,
    disabled: bool,
}

impl StoreNavigationItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), href: href.into(), disabled: false }
    }

    /// Present but unavailable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A store's bar: its brand, its places and its controls, under a line that announces something.
#[derive(IntoElement)]
pub struct StoreNavigation {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<StoreNavigationItem>,
    current_id: SharedString,
    collapse: NavbarCollapse,
    size: FieldSize,
    announcement: Option<AnyElement>,
    brand: Option<AnyElement>,
    actions: Option<AnyElement>,
    on_open: Option<Open>,
}

impl StoreNavigation {
    /// `label` names the landmark for assistive technology, and `current_id` is the item of the
    /// current page, which must be exactly one of them.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = StoreNavigationItem>,
        current_id: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            current_id: current_id.into(),
            collapse: NavbarCollapse::Responsive,
            size: FieldSize::default(),
            announcement: None,
            brand: None,
            actions: None,
            on_open: None,
        }
    }

    /// How the places fold into a menu: by the bar's own width unless told otherwise.
    pub fn collapse(mut self, collapse: NavbarCollapse) -> Self {
        self.collapse = collapse;
        self
    }

    /// The size of the announcement and of the bar with its links, relative to Density. Build the
    /// actions from [`StoreNavigation::controls`] so they take it too. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The Appearance to build the bar's actions with: a Button that names no size of its own then
    /// takes the bar's, as on the web.
    pub fn controls(&self) -> Appearance {
        self.appearance.with_control_size(self.size.controls())
    }

    /// Stands over the bar, such as an offer or a word about shipping.
    pub fn announcement(mut self, announcement: impl IntoElement) -> Self {
        self.announcement = Some(announcement.into_any_element());
        self
    }

    /// The store's logo or name, at the start of the bar.
    pub fn brand(mut self, brand: impl IntoElement) -> Self {
        self.brand = Some(brand.into_any_element());
        self
    }

    /// Search, account or cart, at the end of the bar.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Opens an item's `href`. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for StoreNavigation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let current = self.current_id;
        if self.items.iter().filter(|item| item.id == current).count() != 1 {
            let reason = format!("The current page \"{current}\" must be exactly one of the items.");
            return refusal(a, self.id, self.label, reason);
        }
        // The Spec's announcement at this size, the same as the web's; the bar is Navbar's.
        let slots = store_spec::resolve(store_spec::Props { size: field_step!(store_spec, self.size) });
        let links = self.items.into_iter().map(|item| {
            let open = self.on_open.clone();
            Link::new(a, (self.id.clone(), item.id.clone()), item.label, item.href, move |href, _, window, cx| match &open {
                Some(open) => open(href, window, cx),
                None => cx.open_url(href),
            })
            .current(item.id == current)
            .disabled(item.disabled)
        });
        let bar = Navbar::new(a, (self.id.clone(), "bar"), self.label)
            .collapse(self.collapse)
            .size(self.size)
            .links(links.collect::<Vec<_>>())
            .when_some(self.brand, Navbar::brand)
            .when_some(self.actions, Navbar::actions);
        let role = slots.announcement.resolve_role(a).unwrap_or(TextRole::Body);
        let announcement = self.announcement.map(|announcement| {
            slots
                .announcement
                .apply(div(), a)
                .font_family(a.text_family(role))
                .id((self.id.clone(), "announcement"))
                .test_support()
                .child(div().min_w_0().child(announcement))
        });
        slots
            .root
            .apply(div(), a)
            .bg(a.palette().canvas.gpui())
            .text_color(a.palette().ink.gpui())
            .children(announcement)
            .child(bar)
            .into_any_element()
    }
}

/// A product at length: its picture beside its name, its price, its details and its actions, one
/// over the other where they do not fit.
#[derive(IntoElement)]
pub struct ProductOverview {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    price: Option<SharedString>,
    level: u8,
    media: Option<AnyElement>,
    image: Option<Image>,
    size: FieldSize,
    actions: crate::Children,
    children: crate::Children,
}

impl ProductOverview {
    /// `title` also names the product for assistive technology. The children are its details.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            price: None,
            level: 2,
            media: None,
            image: None,
            size: FieldSize::default(),
            actions: crate::Children::new(),
            children: crate::Children::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The price as it is read, currency included. One that changes comes in as a new row does.
    pub fn price(mut self, price: impl Into<SharedString>) -> Self {
        self.price = Some(price.into());
        self
    }

    /// The title's level in the outline, 1 to 6.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// The product's picture, with a name of its own for assistive technology.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// The picture as an image that takes its column's width. `media` stands in its place.
    pub fn image(mut self, image: Image) -> Self {
        self.image = Some(image);
        self
    }

    /// The size of the heading, the price, the details and the space between the parts, relative
    /// to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The ways to buy it.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl ParentElement for ProductOverview {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Two regions in one line from the web's `3xl` container step up, each the whole width below it.
fn region(abreast: bool) -> Div {
    let region = div().min_w_0();
    if abreast { region.flex_1().flex_basis(px(0.)) } else { region.w_full() }
}

impl RenderOnce for ProductOverview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's type and space at this size, the same as the web's.
        let slots = overview_spec::resolve(overview_spec::Props { size: field_step!(overview_spec, self.size) });
        let width = own_width(&self.id, window, cx);
        let across = *width.read(cx);
        let abreast = across.is_some_and(|across| across >= a.container(ContainerStep::ThreeXl));
        let gap = slots.root.resolve_gap(a).unwrap_or_default();
        let column = across.map(|across| if abreast { (across - gap) / 2. } else { across });
        let image = self.image.map(|image| match column {
            Some(column) => image.across(column).into_any_element(),
            None => image.into_any_element(),
        });
        let media = self
            .media
            .or(image)
            .map(|media| region(abreast).overflow_hidden().rounded(a.panel_radius()).bg(ground(a)).child(media));
        // A price that changes comes in; the first one is simply there.
        let said = self.price.clone().unwrap_or_default();
        let arrival = motion::text_arrival(ElementId::from((self.id.clone(), "price-in")), &said, a, window, cx);
        let price = self.price.map(|price| {
            words(a, slots.price)
                .id((self.id.clone(), "price"))
                .test_support()
                .role(Role::Label)
                .aria_label(price.clone())
                .child(price)
                .when_some(arrival, |price, frame| price.relative().top(frame.offset).opacity(frame.opacity))
        });
        let heading = SectionHeading::new(a, self.title.clone())
            .id((self.id.clone(), "title"))
            .level(self.level)
            .size(self.size)
            .rule(false)
            .when_some(self.description, SectionHeading::description);
        let body = (!self.children.is_empty()).then(|| slots.body.apply(div(), a).w_full().min_w_0().children(self.children));
        let actions = (!self.actions.is_empty()).then(|| {
            slots.actions.apply(div(), a).id((self.id.clone(), "actions")).test_support().children(self.actions)
        });
        let content = region(abreast)
            .flex()
            .flex_col()
            .gap(slots.content.resolve_gap(a).unwrap_or_default())
            .child(heading)
            .children(price)
            .children(body)
            .children(actions);
        let root = slots
            .root
            .apply(div(), a)
            .w_full()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title)
            .when(!abreast, |root| root.flex_col())
            .children(media)
            .child(content);
        measured(root, width)
    }
}

/// Which side of the words a [`ProductFeature`]'s picture stands on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProductFeatureMediaSide {
    #[default]
    Start,
    /// After the words, and under them where the two do not fit in one line.
    End,
}

/// A picture beside what it shows: a heading, its details and its actions, one over the other
/// where they do not fit.
#[derive(IntoElement)]
pub struct ProductFeature {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    media: AnyElement,
    description: Option<SharedString>,
    level: u8,
    media_side: ProductFeatureMediaSide,
    size: FieldSize,
    actions: crate::Children,
    children: crate::Children,
}

impl ProductFeature {
    /// `title` also names the feature for assistive technology, and `media` is its picture, with a
    /// name of its own. The children are its details.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        media: impl IntoElement,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            media: media.into_any_element(),
            description: None,
            level: 2,
            media_side: ProductFeatureMediaSide::default(),
            size: FieldSize::default(),
            actions: crate::Children::new(),
            children: crate::Children::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The title's level in the outline, 1 to 6.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// Which side of the words the picture stands on; the start by default.
    pub fn media_side(mut self, side: ProductFeatureMediaSide) -> Self {
        self.media_side = side;
        self
    }

    /// The size of the heading, the details and the space between the parts, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Links or controls after the details.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl ParentElement for ProductFeature {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ProductFeature {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The Spec's type and space at this size, the same as the web's.
        let slots = feature_spec::resolve(feature_spec::Props { size: field_step!(feature_spec, self.size) });
        let width = own_width(&self.id, window, cx);
        let abreast = width.read(cx).is_some_and(|width| width >= a.container(ContainerStep::ThreeXl));
        let media = region(abreast).overflow_hidden().rounded(a.panel_radius()).bg(ground(a)).child(self.media);
        let heading = SectionHeading::new(a, self.title.clone())
            .id((self.id.clone(), "title"))
            .level(self.level)
            .size(self.size)
            .rule(false)
            .when_some(self.description, SectionHeading::description);
        let body = (!self.children.is_empty()).then(|| slots.body.apply(div(), a).w_full().min_w_0().children(self.children));
        let actions = (!self.actions.is_empty()).then(|| {
            slots.actions.apply(div(), a).id((self.id.clone(), "actions")).test_support().children(self.actions)
        });
        let copy = region(abreast)
            .flex()
            .flex_col()
            .gap(slots.copy.resolve_gap(a).unwrap_or_default())
            .child(heading)
            .children(body)
            .children(actions);
        let parts = match self.media_side {
            ProductFeatureMediaSide::Start => [media, copy],
            ProductFeatureMediaSide::End => [copy, media],
        };
        let root = slots
            .root
            .apply(div(), a)
            .w_full()
            .items_start()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title)
            .when(!abreast, |root| root.flex_col())
            .children(parts);
        measured(root, width)
    }
}

/// What a person said about something and the score they gave it, in a Card under their picture
/// and name.
#[derive(IntoElement)]
pub struct Review {
    appearance: Appearance,
    id: ElementId,
    author: SharedString,
    avatar_fallback: SharedString,
    avatar_src: Option<ImageSource>,
    rating: u8,
    max_rating: u8,
    time: Option<SharedString>,
    size: FieldSize,
    actions: crate::Children,
    children: crate::Children,
}

impl Review {
    /// `avatar_fallback` stands where the author has no picture, or it does not load. The children
    /// are what they said.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        author: impl Into<SharedString>,
        avatar_fallback: impl Into<SharedString>,
        rating: u8,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            author: author.into(),
            avatar_fallback: avatar_fallback.into(),
            avatar_src: None,
            rating,
            max_rating: 5,
            time: None,
            size: FieldSize::default(),
            actions: crate::Children::new(),
            children: crate::Children::new(),
        }
    }

    /// The author's picture.
    pub fn avatar_src(mut self, source: impl Into<ImageSource>) -> Self {
        self.avatar_src = Some(source.into());
        self
    }

    /// The highest score, one to ten; five by default.
    pub fn max_rating(mut self, max: u8) -> Self {
        self.max_rating = max.clamp(1, 10);
        self
    }

    /// When they said it, in words.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// The size of the Card, the picture, the name and the date, the score, the words and the
    /// space between them, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Where the review leads, or what can be done with it.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl ParentElement for Review {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Review {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The Spec's type and space at this size, the same as the web's.
        let slots = review_spec::resolve(review_spec::Props { size: field_step!(review_spec, self.size) });
        let picture = Avatar::new(a, (self.id.clone(), "avatar"), self.author.clone(), self.avatar_fallback)
            .size(self.size.into())
            .when_some(self.avatar_src, Avatar::source);
        let author = words(a, slots.author).id((self.id.clone(), "author")).test_support().child(self.author.clone());
        let time = self.time.map(|time| words(a, slots.time).child(time));
        let identity = slots.identity.apply(div(), a).flex_col().child(author).children(time);
        // The web's read-only score: a disabled Rating named for its author.
        let score = Rating::new(a, (self.id.clone(), "score"), format!("Rating by {}", self.author), self.rating)
            .max(self.max_rating)
            .size(self.size)
            .disabled(true);
        let body = slots.body.apply(div(), a).w_full().flex_col().id((self.id.clone(), "body")).test_support();
        let actions = (!self.actions.is_empty()).then(|| {
            slots.actions.apply(div(), a).id((self.id.clone(), "actions")).test_support().children(self.actions)
        });
        let content = slots.content.apply(div(), a).flex_col().child(score).child(body.children(self.children)).children(actions);
        let card = Card::new(a).size(self.size.into()).header(MediaObject::new(a).media(picture).child(identity)).child(content);
        div()
            .id(self.id)
            .test_support()
            .role(Role::Article)
            .aria_label(format!("Review by {}", self.author))
            .w_full()
            .min_w_0()
            .text_color(a.palette().ink.gpui())
            .child(card)
    }
}

/// One reason to choose something: a glyph in a circle beside its title and a line about it.
#[derive(IntoElement)]
pub struct Incentive {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    icon: Icon,
    description: Option<SharedString>,
    level: u8,
    size: FieldSize,
    actions: crate::Children,
}

impl Incentive {
    /// `title` also names the region for assistive technology, which hears nothing of the `icon`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        icon: impl Into<Icon>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            icon: icon.into(),
            description: None,
            level: 2,
            size: FieldSize::default(),
            actions: crate::Children::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The title's level in the outline, 1 to 6.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// The size of the glyph, the circle around it, the heading and the space between them,
    /// relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Links or controls at the end of the heading's line.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }
}

/// The heading beside the glyph stands one size under the whole from `Sm` up, as the web's
/// `INCENTIVE_HEADING_SIZES`.
fn incentive_heading(size: FieldSize) -> FieldSize {
    match size {
        FieldSize::Xs | FieldSize::Sm => FieldSize::Xs,
        FieldSize::Md => FieldSize::Sm,
        FieldSize::Lg => FieldSize::Md,
        FieldSize::Xl => FieldSize::Lg,
    }
}

impl RenderOnce for Incentive {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The Spec's glyph and the room around it at this size, the same as the web's.
        let slots = incentive_spec::resolve(incentive_spec::Props { size: field_step!(incentive_spec, self.size) });
        let glyph = slots.glyph.resolve_box(a).unwrap_or(a.spatial().icon_size_md());
        let icon = slots
            .icon
            .apply(div(), a)
            .id((self.id.clone(), "icon"))
            .test_support()
            .child(slots.glyph.apply(div(), a).flex_none().child(self.icon.with_size(glyph)));
        let heading = SectionHeading::new(a, self.title.clone())
            .id((self.id.clone(), "title"))
            .level(self.level)
            .size(incentive_heading(self.size))
            .rule(false)
            .when_some(self.description, SectionHeading::description)
            .actions(self.actions);
        slots
            .root
            .apply(div(), a)
            .w_full()
            .items_start()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title)
            .child(icon)
            .child(slots.content.apply(div(), a).flex_1().child(heading))
    }
}

/// One amount of an order, already in words.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderSummaryLine {
    pub label: SharedString,
    pub value: SharedString,
}

impl OrderSummaryLine {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self { label: label.into(), value: value.into() }
    }
}

/// What an order comes to: its amounts over the total, in a Card.
#[derive(IntoElement)]
pub struct OrderSummary {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    lines: Vec<OrderSummaryLine>,
    total_label: SharedString,
    total: SharedString,
    level: u8,
    size: FieldSize,
    actions: crate::Children,
}

impl OrderSummary {
    /// `title` also names the summary for assistive technology, which hears a total that changes.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        lines: impl IntoIterator<Item = OrderSummaryLine>,
        total_label: impl Into<SharedString>,
        total: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            lines: lines.into_iter().collect(),
            total_label: total_label.into(),
            total: total.into(),
            level: 2,
            size: FieldSize::default(),
            actions: crate::Children::new(),
        }
    }

    /// The title's level in the outline, 1 to 6.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// The size of the Card, the heading, the amounts, the total and the space between them,
    /// relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// What follows at the foot of the Card, such as a way to pay.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for OrderSummary {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's type and space at this size, the same as the web's.
        let slots = summary_spec::resolve(summary_spec::Props { size: field_step!(summary_spec, self.size) });
        let part = |part: &'static str| ElementId::from((self.id.clone(), part));
        let lines = self.lines.into_iter().enumerate().map(|(index, line)| {
            DescriptionListItem::new((part("line"), index.to_string()), line.label, line.value)
        });
        let lines = DescriptionList::new(a, part("lines"), self.title.clone(), lines.collect::<Vec<_>>())
            .size(field_step!(lines_spec, self.size));
        // A total that changes comes in; the first one is simply there.
        let arrival = motion::text_arrival(part("total-in"), &self.total, a, window, cx);
        let sum = div()
            .id(part("total"))
            .test_support()
            .role(Role::Status)
            .aria_label(self.total.clone())
            .child(self.total.clone())
            .when_some(arrival, |sum, frame| sum.relative().top(frame.offset).opacity(frame.opacity));
        let role = slots.total.resolve_role(a).unwrap_or(TextRole::Body);
        let total = slots.total.apply(div(), a).font_family(a.text_family(role)).child(self.total_label).child(sum);
        let heading = SectionHeading::new(a, self.title.clone()).id(part("title")).level(self.level).size(self.size).rule(false);
        let actions = (!self.actions.is_empty())
            .then(|| slots.actions.apply(div(), a).id(part("actions")).test_support().children(self.actions));
        let card = Card::new(a)
            .size(self.size.into())
            .header(heading)
            .child(slots.content.apply(div(), a).w_full().child(lines).child(total))
            .when_some(actions, Card::footer);
        div().id(self.id).test_support().role(Role::Region).aria_label(self.title).w_full().min_w_0().child(card)
    }
}

/// One field of a [`CheckoutSection`]. The application owns the [`InputState`], with its text and
/// its placeholder.
pub struct CheckoutField {
    label: SharedString,
    input: Entity<InputState>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
}

impl CheckoutField {
    pub fn new(label: impl Into<SharedString>, input: &Entity<InputState>) -> Self {
        Self { label: label.into(), input: input.clone(), help: None, error: None, required: None, disabled: false }
    }

    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// What is wrong with what was typed. A field with an error reads as invalid.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the label with an asterisk and supplies its spoken equivalent, such as "Required".
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Fields that belong together, under the legend that names them.
pub struct CheckoutSection {
    legend: SharedString,
    fields: Vec<CheckoutField>,
    disabled: bool,
}

impl CheckoutSection {
    pub fn new(legend: impl Into<SharedString>, fields: impl IntoIterator<Item = CheckoutField>) -> Self {
        Self { legend: legend.into(), fields: fields.into_iter().collect(), disabled: false }
    }

    /// Takes every field of the section out of use.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Groups of fields a person fills in to buy, over the button that sends them.
#[derive(IntoElement)]
pub struct CheckoutForm {
    appearance: Appearance,
    id: ElementId,
    label: Option<SharedString>,
    sections: Vec<CheckoutSection>,
    error: Option<SharedString>,
    submit_label: Option<SharedString>,
    size: FieldSize,
    actions: crate::Children,
    children: crate::Children,
    on_submit: Option<Submit>,
}

impl CheckoutForm {
    /// The children stand between the failure and the sections.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: None,
            sections: Vec::new(),
            error: None,
            submit_label: None,
            size: FieldSize::default(),
            actions: crate::Children::new(),
            children: crate::Children::new(),
            on_submit: None,
        }
    }

    /// Names the form for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The groups of fields, in order.
    pub fn sections(mut self, sections: impl IntoIterator<Item = CheckoutSection>) -> Self {
        self.sections = sections.into_iter().collect();
        self
    }

    /// Why the whole form failed, over everything else. One that comes later comes in.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        let error: SharedString = error.into();
        self.error = (!error.is_empty()).then_some(error);
        self
    }

    /// The text of the button that sends the form. Without it and without `actions` there is none.
    pub fn submit_label(mut self, label: impl Into<SharedString>) -> Self {
        self.submit_label = Some(label.into());
        self
    }

    /// The size of the fields, their groups, the failure, the button and the space between them,
    /// relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The form's own buttons, in place of the one `submit_label` names.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        self.actions.extend(actions.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Sends the form, from its button or from Enter in one of its fields.
    pub fn on_submit(mut self, submit: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(submit));
        self
    }
}

impl ParentElement for CheckoutForm {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CheckoutForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (size, controls) = (self.size, self.size.controls());
        let a = &self.appearance.for_app(cx).form_controls().with_control_size(controls);
        // The Spec's failure and actions at this size, the same as the web's.
        let slots = checkout_spec::resolve(checkout_spec::Props { size: field_step!(checkout_spec, size) });
        let part = |part: &'static str| ElementId::from((self.id.clone(), part));
        let inputs: Vec<_> = self.sections.iter().flat_map(|section| &section.fields).map(|field| field.input.clone()).collect();
        let enter = window.use_keyed_state(part("enter"), cx, |_, _| Enter::default());
        Enter::hear(&enter, self.on_submit.clone(), &inputs, window, cx);
        // A failure that comes while the form is watched comes in; the first one is simply there.
        let said = self.error.clone().unwrap_or_default();
        let arrival = motion::text_arrival(part("error-in"), &said, a, window, cx);
        let error = self.error.map(|error| {
            words(a, slots.error)
                .id(part("error"))
                .test_support()
                .role(Role::Alert)
                .aria_label(error.clone())
                .child(error)
                .when_some(arrival, |error, frame| error.relative().top(frame.offset).opacity(frame.opacity))
        });
        let mut sections = Vec::with_capacity(self.sections.len());
        for (index, section) in self.sections.into_iter().enumerate() {
            let id = ElementId::from((self.id.clone(), format!("section-{index}")));
            let fields: Vec<_> = section
                .fields
                .into_iter()
                .enumerate()
                .map(|(place, field)| {
                    let disabled = section.disabled || field.disabled;
                    let focus = (!disabled).then(|| field.input.focus_handle(cx));
                    (ElementId::from((id.clone(), place.to_string())), disabled, focus, field)
                })
                .collect();
            let group = Fieldset::new(a, id, section.legend).size(size).disabled(section.disabled).controls(move |context| {
                let a = context.appearance();
                let fields = fields.into_iter().map(|(id, disabled, focus, field)| {
                    let mut labelled = Field::new(a, id.clone(), field.label).size(size).disabled(disabled);
                    if let Some(required) = field.required {
                        labelled = labelled.required(required);
                    }
                    if let Some(help) = field.help {
                        labelled = labelled.help(help);
                    }
                    if let Some(error) = field.error {
                        labelled = labelled.error(error);
                    }
                    let input = Input::new(a, (id, "input"), &field.input, labelled.control_label())
                        .size(size.controls())
                        .invalid(labelled.is_invalid())
                        .disabled(disabled);
                    labelled.control(focus, input)
                });
                fields.collect::<Vec<_>>()
            });
            sections.push(group);
        }
        let submit = self.on_submit;
        let own = self.submit_label.filter(|_| self.actions.is_empty()).map(|label| {
            Button::new(a, part("submit"), label)
                .variant(ButtonVariant::Primary)
                .size(controls)
                .when_some(submit, |button, submit| button.on_click(move |_, window, cx| submit(window, cx)))
        });
        let actions = (own.is_some() || !self.actions.is_empty())
            .then(|| slots.actions.apply(div(), a).children(own).children(self.actions));
        Form::new(a)
            .size(size)
            .id(self.id.clone())
            .when_some(self.label, Form::label)
            .children(error)
            .children(self.children)
            .children(sections)
            .children(actions)
    }
}
