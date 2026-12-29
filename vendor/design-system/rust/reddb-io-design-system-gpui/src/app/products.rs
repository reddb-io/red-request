//! A catalogue's parts: a category, a list of products and a closer look at one, as the web's
//! `CategoryPreview`, `ProductList` and `ProductQuickview`.
use crate::base::parts::{Open, Request, linked_heading, measured, own_width, refusal, text_base};
use crate::base::spec_sizes::field_step;
use crate::base::{
    AspectRatio, Card, CardPadding, CardVariant, CollectionState, ContentStateKind, Dialog, DialogPanel, DialogSize,
    FieldSize, GridList, ListGap, motion,
};
use crate::specs::{SpecSlot, category_preview as category_spec, product_list as list_spec};
use crate::{Appearance, ContainerStep, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
};
use std::collections::HashSet;
use std::rc::Rc;

/// The muted ground a picture stands on while it loads, or where it does not fill its place.
fn ground(a: &Appearance) -> gpui_kit::Hsla {
    crate::base::feedback::colors(a, crate::base::Tone::Neutral).surface.gpui()
}

/// A category of a catalogue: its picture, its name and a line about it.
#[derive(IntoElement)]
pub struct CategoryPreview {
    appearance: Appearance,
    id: ElementId,
    name: SharedString,
    href: SharedString,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    ratio: f32,
    heading_level: u8,
    size: FieldSize,
    on_open: Option<Open>,
}

impl CategoryPreview {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        href: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            name: name.into(),
            href: href.into(),
            description: None,
            media: None,
            ratio: 4. / 3.,
            heading_level: 3,
            size: FieldSize::default(),
            on_open: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The category's picture, with a name of its own for assistive technology.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// The picture's width over its height; 4:3 by default.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }

    /// The name's level in the outline, one below the heading that introduces the categories.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level.clamp(2, 6);
        self
    }

    /// The size of the name, the line under it and the space around them, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Opens the category. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for CategoryPreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The Spec's type and space at this size, the same as the web's.
        let slots = category_spec::resolve(category_spec::Props { size: field_step!(category_spec, self.size) });
        let frame = div().size_full().overflow_hidden().rounded(a.panel_radius()).bg(ground(a)).p(a.spatial().inset_sm());
        let media = AspectRatio::new(self.ratio).child(frame.children(self.media));
        let title = linked_heading(a, slots.name, self.id.clone(), self.heading_level, self.name.clone(), Some(self.href), self.on_open);
        let content = slots
            .content
            .apply(div(), a)
            .child(title)
            .children(self.description.map(|text| slots.description.apply_text(div(), a).min_w_0().child(text)));
        let card = Card::new(a).variant(CardVariant::Plain).padding(CardPadding::None).child(media).child(content);
        div().id(self.id).test_support().role(Role::Article).aria_label(self.name).w_full().min_w_0().child(card)
    }
}

/// One product and what the application knows about it, already in words.
pub struct ProductListItem {
    pub id: SharedString,
    pub name: SharedString,
    href: Option<SharedString>,
    price: Option<SharedString>,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    actions: Option<AnyElement>,
}

impl ProductListItem {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self { id: id.into(), name: name.into(), href: None, price: None, description: None, media: None, actions: None }
    }

    /// Makes the name a link to the product.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// The price as it is read, currency included.
    pub fn price(mut self, price: impl Into<SharedString>) -> Self {
        self.price = Some(price.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The product's picture, with a name of its own for assistive technology.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// The application's controls at the foot of the product.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }
}

/// Products side by side, with the state of the request that loads them. The columns answer
/// to the width of the list.
#[derive(IntoElement)]
pub struct ProductList {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<ProductListItem>,
    columns: usize,
    heading_level: u8,
    size: FieldSize,
    request: Request,
    empty: Option<AnyElement>,
    on_open: Option<Open>,
}

impl ProductList {
    /// `label` names the products for assistive technology. Every product needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = ProductListItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            columns: 2,
            heading_level: 3,
            size: FieldSize::default(),
            request: Request::new("Could not load products."),
            empty: None,
            on_open: None,
        }
    }

    /// The most columns, 1 to 4; 2 by default. Fewer stand where they do not fit.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.clamp(1, 4);
        self
    }

    /// The names' level in the outline, one below the heading that introduces the products.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level.clamp(2, 6);
        self
    }

    /// The size of the Cards, the names, prices and lines, the space between the products and the
    /// state of a request, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self.request.size = size;
        self
    }

    /// Where the request that loads the products stands.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// What a failed request says when the state carries no message of its own.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    pub fn refreshing_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.refreshing = label.into();
        self
    }

    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows;
        self
    }

    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }

    /// Stands in place of "No products available."
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// Opens a product's `href`. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for ProductList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let mut seen = HashSet::new();
        if !self.items.iter().all(|item| !item.id.is_empty() && seen.insert(&item.id)) {
            return refusal(a, self.id, self.label, "Every product needs an id of its own.");
        }
        // The Spec's type and space at this size, the same as the web's, with its Card's inset and
        // the space between the products (`PRODUCT_LIST_CARD_PADDINGS`, `PRODUCT_LIST_GAPS`).
        let slots = list_spec::resolve(list_spec::Props { size: field_step!(list_spec, self.size) });
        let (padding, gap) = match self.size {
            FieldSize::Xs => (None, ListGap::Sm),
            FieldSize::Sm => (None, ListGap::Md),
            FieldSize::Md => (Some(CardPadding::Sm), ListGap::Md),
            FieldSize::Lg | FieldSize::Xl => (Some(CardPadding::Md), ListGap::Lg),
        };
        let count = self.items.len();
        let root = div().id(self.id.clone()).test_support().role(Role::List).aria_label(self.label.clone()).w_full().min_w_0();
        if self.request.state.view(count).placeholder == Some(ContentStateKind::Empty) {
            let empty = self.empty.unwrap_or_else(|| "No products available.".into_any_element());
            return root.child(slots.empty.apply_text(div(), a).child(empty)).into_any_element();
        }
        if let Some(placeholder) = self.request.placeholder(a, &self.id, "", count) {
            return root.child(placeholder.label(self.label)).into_any_element();
        }
        let over = self.request.over(a, &self.id, count);
        // The name and the price stand on one line of text.
        let base = |role| text_base(a, role, a.text_family(role), window);
        let of = |slot: SpecSlot| base(slot.resolve_role(a).unwrap_or(TextRole::Body));
        let (tall, small) = (of(slots.name), of(slots.price));
        let line = tall.max(small);
        // A product that joins the list while it is watched comes in as a new row does.
        let arriving = motion::row_arrivals(self.id.clone(), self.items.iter().map(|item| item.id.clone()), a, window, cx);
        let cards: Vec<_> = self
            .items
            .into_iter()
            .map(|item| {
                let frame = arriving.get(&item.id).copied();
                let id = ElementId::from((self.id.clone(), item.id));
                let called = item.name.clone();
                let title = linked_heading(a, slots.name, id.clone(), self.heading_level, item.name, item.href, self.on_open.clone());
                let price = item.price.map(|price| slots.price.apply_text(div(), a).flex_none().mt(line - small).child(price));
                let header = slots
                    .identity
                    .apply(div(), a)
                    .items_start()
                    .child(title.mt(line - tall))
                    .children(price);
                let card = Card::new(a)
                    .size(self.size.into())
                    .when_some(padding, Card::padding)
                    .header(header)
                    .children(item.media.map(|media| div().w_full().overflow_hidden().rounded(a.radius()).bg(ground(a)).child(media)))
                    .children(item.description.map(|text| slots.description.apply_text(div(), a).min_w_0().child(text)));
                let card = match item.actions {
                    Some(actions) => card.footer(actions),
                    None => card,
                };
                div().id(id).test_support().role(Role::Article).aria_label(called).w_full().h_full().min_w_0().flex()
                    .when_some(frame, |item, frame| item.relative().top(frame.offset).opacity(frame.opacity))
                    .child(card)
            })
            .collect();
        let grid = GridList::new(a).id((self.id, "grid")).list(false).columns(self.columns).gap(gap).children(cards);
        root.children(over).child(grid).into_any_element()
    }
}

type Actions = Box<dyn FnOnce(DialogPanel, &mut Window, &mut App) -> AnyElement>;
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A closer look at a product without leaving the page: a button that opens a dialog with its
/// picture beside its details, where the dialog is wide enough for both.
#[derive(IntoElement)]
pub struct ProductQuickview {
    appearance: Appearance,
    id: ElementId,
    trigger_label: SharedString,
    title: SharedString,
    trigger: Option<AnyElement>,
    description: Option<SharedString>,
    media: Option<AnyElement>,
    actions: Option<Actions>,
    size: DialogSize,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    children: crate::Children,
}

impl ProductQuickview {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        trigger_label: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            trigger_label: trigger_label.into(),
            title: title.into(),
            trigger: None,
            description: None,
            media: None,
            actions: None,
            size: DialogSize::Medium,
            open: None,
            on_open_change: None,
            children: crate::Children::new(),
        }
    }

    /// What the button shows in place of its label, which keeps naming it.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The product's picture, with a name of its own for assistive technology.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// The dialog's actions, which can close it.
    pub fn actions<E: IntoElement>(
        mut self,
        actions: impl FnOnce(DialogPanel, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.actions = Some(Box::new(move |panel, window, cx| actions(panel, window, cx).into_any_element()));
        self
    }

    /// How wide the dialog may be. The picture stands beside the details in a `Wide` one.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the dialog is open, when the application holds it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

impl ParentElement for ProductQuickview {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ProductQuickview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let width = own_width(&self.id, window, cx);
        let abreast = width.read(cx).is_some_and(|width| width >= a.container(ContainerStep::ThreeXl));
        let part = || if abreast { div().flex_1().flex_basis(px(0.)) } else { div().w_full() }.min_w_0();
        let pictured = self.media.is_some();
        let media = self.media.map(|media| part().overflow_hidden().rounded(a.panel_radius()).bg(ground(a)).child(media));
        let content = div()
            .id((self.id.clone(), "content"))
            .w_full()
            .min_w_0()
            .flex()
            .gap(s.layout_gap_md())
            .when(!abreast, |content| content.flex_col())
            .children(media)
            .child(part().flex().flex_col().gap(s.gap_md()).children(self.children))
            // The web keeps the second column free where there is no picture.
            .when(abreast && !pictured, |content| content.child(part()));
        let dialog = Dialog::new(a, self.id, self.title)
            .trigger(self.trigger_label)
            .size(self.size)
            .content(measured(content, width))
            .when_some(self.trigger, Dialog::trigger_content)
            .when_some(self.description, Dialog::description)
            .when_some(self.actions, |dialog, actions| dialog.actions(actions))
            .when_some(self.open, Dialog::open)
            .when_some(self.on_open_change, |dialog, change| {
                dialog.on_open_change(move |open, window, cx| change(open, window, cx))
            });
        // The button keeps its own width in the region that holds it.
        div().flex().child(dialog)
    }
}
