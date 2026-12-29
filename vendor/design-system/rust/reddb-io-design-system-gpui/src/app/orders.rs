//! What a customer has chosen and what they have bought, as the web's `ShoppingCart` and
//! `OrderHistory`.
use crate::Appearance;
use crate::base::parts::refusal;
use crate::base::spec_sizes::field_step;
use crate::base::{
    Button, ButtonVariant, Field, FieldSize, Form, Input, NumberFieldOptions, NumberFieldState, SectionHeading, Table,
    motion,
};
use crate::specs::{order_history as history_spec, shopping_cart as cart_spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
};
use std::collections::HashSet;
use std::rc::Rc;

/// One thing in the cart, with its price already in words.
pub struct ShoppingCartItem {
    pub id: SharedString,
    pub name: SharedString,
    pub price: SharedString,
    pub quantity: f64,
    description: Option<SharedString>,
    details: Option<AnyElement>,
    media: Option<AnyElement>,
    actions: Option<AnyElement>,
    disabled: bool,
}

impl ShoppingCartItem {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        price: impl Into<SharedString>,
        quantity: impl Into<f64>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            price: price.into(),
            quantity: quantity.into(),
            description: None,
            details: None,
            media: None,
            actions: None,
            disabled: false,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Stands under the name in place of the description and the price.
    pub fn details(mut self, details: impl IntoElement) -> Self {
        self.details = Some(details.into_any_element());
        self
    }

    /// The item's picture, with a name of its own for assistive technology.
    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    /// The application's controls beside the quantity.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Holds the item while the application works on it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type Quantity = Rc<dyn Fn(&SharedString, Option<f64>, &mut Window, &mut App)>;
type Remove = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// What a customer has chosen, with how many of each and what it comes to. The application
/// owns the items, the total and what each request does.
#[derive(IntoElement)]
pub struct ShoppingCart {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    items: Vec<ShoppingCartItem>,
    total_label: SharedString,
    total: SharedString,
    level: u8,
    size: FieldSize,
    empty: Option<AnyElement>,
    actions: Option<AnyElement>,
    on_quantity_change: Option<Quantity>,
    on_remove: Option<Remove>,
}

impl ShoppingCart {
    /// `title` also names the form for assistive technology. Every item needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = ShoppingCartItem>,
        total_label: impl Into<SharedString>,
        total: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            items: items.into_iter().collect(),
            total_label: total_label.into(),
            total: total.into(),
            level: 2,
            size: FieldSize::default(),
            empty: None,
            actions: None,
            on_quantity_change: None,
            on_remove: None,
        }
    }

    /// The title's level in the outline, 1 to 6. The items' names are one below it.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// The size of the heading, the products' names and lines, their pictures, fields and buttons,
    /// the total and the space between them, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Stands in place of "Your cart is empty."
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// What follows the total, such as a way to pay. An empty cart has none.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Asks for another quantity of an item; `None` while the field is empty.
    pub fn on_quantity_change(
        mut self,
        change: impl Fn(&SharedString, Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_quantity_change = Some(Rc::new(change));
        self
    }

    /// Asks to take an item out. Without it no item offers that.
    pub fn on_remove(mut self, remove: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(remove));
        self
    }
}

/// How wide a quantity's field is, the web's `w-20` to `w-32`.
fn quantity_width(size: FieldSize) -> Pixels {
    px(match size {
        FieldSize::Xs | FieldSize::Sm => 80.,
        FieldSize::Md => 96.,
        FieldSize::Lg => 112.,
        FieldSize::Xl => 128.,
    })
}

impl RenderOnce for ShoppingCart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let controls = self.size.controls();
        let a = &self.appearance.for_app(cx).form_controls().with_control_size(controls);
        let mut seen = HashSet::new();
        if !self.items.iter().all(|item| !item.id.is_empty() && seen.insert(&item.id)) {
            return refusal(a, self.id, self.title, "Every item needs an id of its own.");
        }
        // The Spec's type and space at this size, the same as the web's.
        let slots = cart_spec::resolve(cart_spec::Props { size: field_step!(cart_spec, self.size) });
        let ground = crate::base::feedback::colors(a, crate::base::Tone::Neutral).surface.gpui();
        let filled = !self.items.is_empty();
        let below = (self.level + 1).min(6) as usize;
        // A product that joins the cart while it is watched comes in as a new row does.
        let arriving = motion::row_arrivals(self.id.clone(), self.items.iter().map(|item| item.id.clone()), a, window, cx);
        let mut rows: Vec<Div> = Vec::with_capacity(self.items.len());
        for item in self.items {
            let id = ElementId::from((self.id.clone(), item.id.clone()));
            let part = |part: &'static str| ElementId::from((id.clone(), part));
            let mut facts = Vec::new();
            match item.details {
                Some(details) => facts.push(details),
                None => {
                    let description = item.description.map(|text| slots.description.apply_text(div(), a).child(text));
                    facts.extend(description.map(IntoElement::into_any_element));
                    facts.push(slots.price.apply_text(div(), a).child(item.price).into_any_element());
                }
            }
            let heading = div()
                .id(part("name"))
                .role(Role::Heading)
                .aria_level(below)
                .aria_label(item.name.clone())
                .child(item.name.clone());
            let identity = slots
                .identity
                .apply(div(), a)
                .flex_1()
                .flex_col()
                .child(slots.name.apply_text(div(), a).min_w_0().child(heading))
                .children(facts);
            let picture = item.media.map(|media| {
                let place = div().flex_none().w(a.control_height(Some(controls)) * 2.);
                place.overflow_hidden().rounded(a.radius()).bg(ground).child(media)
            });
            let details = slots.details.apply(div(), a).flex_grow(1.).children(picture).child(identity);
            let editor = window.use_keyed_state(part("quantity-state"), cx, |window, cx| {
                let options = NumberFieldOptions { min: Some(0.), ..Default::default() };
                NumberFieldState::new(window, cx, options).expect("no value and a lower bound are always accepted")
            });
            let editor = editor.read(cx).clone();
            let (change, asked) = (self.on_quantity_change.clone(), item.id.clone());
            let heard = change.map(|change| {
                Rc::new(move |quantity: Option<f64>, window: &mut Window, cx: &mut App| {
                    change(&asked, quantity, window, cx)
                }) as Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>
            });
            editor.follow(part("quantity-sync"), Some(Some(item.quantity)), None, heard, window, cx);
            let field = Field::new(a, part("quantity"), format!("Quantity for {}", item.name)).size(self.size).disabled(item.disabled);
            let input = Input::new(a, part("quantity-input"), editor.input(), field.control_label());
            let input = input.size(self.size.controls()).stepped().disabled(item.disabled);
            let focus = (!item.disabled).then(|| editor.input().focus_handle(cx));
            let remove = self.on_remove.clone().map(|remove| {
                let asked = item.id.clone();
                Button::new(a, part("remove"), format!("Remove {}", item.name))
                    .variant(ButtonVariant::Secondary)
                    .size(controls)
                    .disabled(item.disabled)
                    .on_click(move |_, window, cx| remove(&asked, window, cx))
            });
            let own = item.actions.map(|actions| slots.item_actions.apply(div(), a).child(actions));
            let quantity = div().w(quantity_width(self.size)).child(input);
            let answers = slots
                .controls
                .apply(div(), a)
                .child(div().flex_none().child(field.control(focus, quantity)))
                .children(remove)
                .children(own);
            let frame = arriving.get(&item.id).copied();
            let row = slots.item.apply(div(), a).child(details).child(answers);
            rows.push(row.when_some(frame, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity)));
        }
        let list = slots.list.apply(div(), a).w_full().min_w_0().id((self.id.clone(), "items")).test_support();
        let list = if filled {
            list.children(rows)
        } else {
            let empty = self.empty.unwrap_or_else(|| "Your cart is empty.".into_any_element());
            list.child(slots.empty.apply_text(div(), a).child(empty))
        };
        // A total that changes comes in too; the first one is simply there.
        let counted = motion::text_arrival(ElementId::from((self.id.clone(), "total-in")), &self.total, a, window, cx);
        let total = filled.then(|| {
            let sum = div()
                .id((self.id.clone(), "total"))
                .test_support()
                .role(Role::Status)
                .aria_label(self.total.clone())
                .child(self.total.clone())
                .when_some(counted, |sum, frame| sum.relative().top(frame.offset).opacity(frame.opacity));
            slots.total.apply(div(), a).child(self.total_label.clone()).child(sum)
        });
        let actions = self.actions.filter(|_| filled).map(|actions| slots.actions.apply(div(), a).child(actions));
        let heading = SectionHeading::new(a, self.title.clone())
            .id((self.id.clone(), "title"))
            .level(self.level)
            .size(self.size)
            .rule(false);
        Form::new(a)
            .size(self.size)
            .id(self.id)
            .label(self.title)
            .child(heading)
            .child(list)
            .children(total)
            .children(actions)
            .into_any_element()
    }
}

/// One order, already in words.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderHistoryEntry {
    pub id: SharedString,
    pub placed: SharedString,
    pub status: SharedString,
    pub total: SharedString,
}

impl OrderHistoryEntry {
    pub fn new(
        id: impl Into<SharedString>,
        placed: impl Into<SharedString>,
        status: impl Into<SharedString>,
        total: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), placed: placed.into(), status: status.into(), total: total.into() }
    }
}

/// The columns' names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderHistoryLabels {
    pub order: SharedString,
    pub placed: SharedString,
    pub status: SharedString,
    pub total: SharedString,
}

impl Default for OrderHistoryLabels {
    fn default() -> Self {
        Self { order: "Order".into(), placed: "Placed".into(), status: "Status".into(), total: "Total".into() }
    }
}

/// The orders of a customer as a table under its title.
#[derive(IntoElement)]
pub struct OrderHistory {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    caption: SharedString,
    orders: Vec<OrderHistoryEntry>,
    level: u8,
    size: FieldSize,
    labels: OrderHistoryLabels,
}

impl OrderHistory {
    /// `caption` stands over the table and names it.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        caption: impl Into<SharedString>,
        orders: impl IntoIterator<Item = OrderHistoryEntry>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            caption: caption.into(),
            orders: orders.into_iter().collect(),
            level: 2,
            size: FieldSize::default(),
            labels: OrderHistoryLabels::default(),
        }
    }

    /// The title's level in the outline, 1 to 6.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    /// The size of the heading, the table and the space between them, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The columns' names in another language.
    pub fn labels(mut self, labels: OrderHistoryLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl RenderOnce for OrderHistory {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let slots = history_spec::resolve(history_spec::Props { size: field_step!(history_spec, self.size) });
        let OrderHistoryLabels { order, placed, status, total } = self.labels;
        let rows = self.orders.into_iter().map(|entry| vec![entry.id, entry.placed, entry.status, entry.total]).collect();
        let heading = SectionHeading::new(a, self.title.clone())
            .id((self.id.clone(), "title"))
            .level(self.level)
            .size(self.size)
            .rule(false);
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title)
            .child(heading)
            .child(Table::new(a, [order, placed, status, total], rows).caption(self.caption).size(self.size.into()))
    }
}
