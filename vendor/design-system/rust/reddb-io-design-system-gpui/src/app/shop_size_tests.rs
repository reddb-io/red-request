//! The shop's components at every size, on the pixels the web's classes give
//! (`kits/app/test/shop-sizes.test.ts`), what an amount that changes does, and what a checkout hears.

use super::{
    CategoryPreview, CheckoutField, CheckoutForm, CheckoutSection, Incentive, OrderSummary, OrderSummaryLine,
    ProductFeature, ProductFeatureMediaSide, ProductList, ProductListItem, ProductOverview, Review, ShoppingCart,
    ShoppingCartItem, StoreNavigation, StoreNavigationItem,
};
use crate::{
    Appearance, Density, IconName, MotionLevel, TextRole,
    base::{NavbarCollapse, status_size_tests::{SIZES, headless, window}},
};
use gpui_kit::{
    AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::input::InputState, div, px, test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn named(name: &str, step: usize) -> SharedString {
    format!("{name}-{step}").into()
}

fn part(name: &str, step: usize, part: &'static str) -> ElementId {
    ElementId::from((ElementId::from(named(name, step)), part))
}

fn block(name: SharedString) -> impl IntoElement {
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().size(px(8.))
}

/// Every part at every size, with the input of each checkout's one field, which the first render makes.
struct Sheet(Appearance, Vec<Entity<InputState>>);

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.1.is_empty() {
            self.1 = SIZES.iter().map(|_| cx.new(|cx| InputState::new(window, cx))).collect();
        }
        let (a, inputs) = (&self.0, &self.1);
        div().w(px(1000.)).flex().flex_col().gap(px(20.)).children(SIZES.iter().enumerate().map(|(i, &size)| {
            let lines = [OrderSummaryLine::new("Subtotal", "$48")];
            let field = CheckoutField::new("Full name", &inputs[i]);
            let place = StoreNavigationItem::new("new", "New", "/new");
            div()
                .child(
                    OrderSummary::new(a, named("summary", i), "Summary", lines, "Total", "$53")
                        .size(size)
                        .actions([block(named("credit", i)), block(named("pay", i))]),
                )
                .child(
                    CheckoutForm::new(a, named("checkout", i))
                        .size(size)
                        .error("Your card was declined.")
                        .sections([CheckoutSection::new("Delivery", [field])])
                        .submit_label("Buy"),
                )
                .child(
                    ProductOverview::new(a, named("notes", i), "Field notes")
                        .size(size)
                        .price("$12")
                        .media(block(named("picture", i)))
                        .actions([block(named("add", i))]),
                )
                .child(
                    ProductFeature::new(a, named("feature", i), "Built for the field", block(named("shot", i)))
                        .size(size)
                        .media_side(ProductFeatureMediaSide::End)
                        .child(block(named("detail", i)))
                        .actions([block(named("more", i))]),
                )
                .child(
                    Review::new(a, named("review", i), "Grace Hopper", "GH", 4)
                        .size(size)
                        .child("Fast and clear.")
                        .actions([block(named("helpful", i))]),
                )
                .child(Incentive::new(a, named("why", i), "Delivery", IconName::Send).size(size))
                .child(
                    StoreNavigation::new(a, named("store", i), "Store", [place], "new")
                        .collapse(NavbarCollapse::Expanded)
                        .size(size)
                        .announcement("Ships this week"),
                )
                .child(
                    ShoppingCart::new(
                        a,
                        named("cart", i),
                        "Cart",
                        [ShoppingCartItem::new("keyboard", "Keyboard", "$48", 1.)],
                        "Total",
                        "$48",
                    )
                    .size(size),
                )
                .child(
                    ProductList::new(a, named("goods", i), "Goods", [("a", "Desk"), ("b", "Lamp")].map(|(id, name)| ProductListItem::new(id, name)))
                        .size(size),
                )
                .child(CategoryPreview::new(a, named("shelf", i), "Desks", "/desks").size(size))
        }))
    }
}

#[test]
fn the_shop_steps_with_its_size_at_every_density() {
    let mut app = headless();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, |a| Sheet(a, Vec::new()), density, MotionLevel::Calm);
        let s = a.spatial();
        let label = a.label_role();
        let line = |role: TextRole| a.text_line_height(role);
        let controls =
            [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        // The total's role, the space over it, and between two actions.
        let sums = [
            (TextRole::Caption, s.gap_md(), s.gap_sm()),
            (label, s.gap_lg(), s.gap_sm()),
            (TextRole::Body, s.layout_gap_sm(), s.gap_md()),
            (TextRole::Body, s.layout_gap_sm(), s.gap_md()),
            (TextRole::Heading, s.layout_gap_md(), s.gap_lg()),
        ];
        // The price's role, and the space between the picture and the words.
        let prices = [
            (label, s.layout_gap_sm()),
            (TextRole::Body, s.layout_gap_sm()),
            (TextRole::Heading, s.layout_gap_md()),
            (TextRole::Heading, s.layout_gap_md()),
            (TextRole::Title, s.layout_gap_lg()),
        ];
        // The author's role, the space over a review's actions.
        let reviews = [
            (TextRole::Caption, s.gap_sm()),
            (label, s.gap_md()),
            (TextRole::Body, s.gap_md()),
            (TextRole::Body, s.gap_lg()),
            (TextRole::Heading, s.gap_lg()),
        ];
        // The room around an incentive's glyph, the glyph, and the space beside them.
        let circles = [
            (s.gap_sm(), s.icon_size_sm(), s.gap_md()),
            (s.gap_md(), s.icon_size_sm(), s.gap_md()),
            (s.inset_sm(), s.icon_size_md(), s.gap_md()),
            (s.inset_sm(), s.icon_size_lg(), s.gap_lg()),
            (s.inset_md(), s.icon_size_xl(), s.gap_lg()),
        ];
        let news = [
            (s.control_height_2xs(), TextRole::Caption),
            (s.control_height_xs(), TextRole::Caption),
            (s.control_height_sm(), TextRole::Body),
            (s.control_height_md(), TextRole::Body),
            (s.control_height_lg(), TextRole::Body),
        ];
        let between = [s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg(), s.gap_lg()];
        let close = |one: Pixels, other: Pixels, what: &str, step: usize| {
            assert!((one - other).abs() < px(0.6), "{density:?}, step {step}: {what} is {one:?}, not {other:?}");
        };
        app.update_window(handle, |_, window, cx| {
            for _ in 0..3 {
                window.refresh();
                window.render_frame(cx);
            }
            for i in 0..SIZES.len() {
                let block = |name: &str| window.find(named(name, i)).bounds();
                let of = |name: &str, piece: &'static str| window.find(part(name, i, piece)).bounds();

                let (role, over, apart) = sums[i];
                close(of("summary", "total").size.height, line(role), "a total's line", i);
                close(of("summary", "total").top() - of("summary", "lines").bottom(), over, "the space over a total", i);
                close(block("pay").left() - block("credit").right(), apart, "the space between actions", i);
                close(of("cart", "total").size.height, line(role), "a cart's total", i);

                let field = ElementId::from((ElementId::from((ElementId::from(named("checkout", i)), "section-0".to_owned())), "0".to_owned()));
                close(window.find(ElementId::from((field, "input"))).bounds().size.height, controls[i], "a checkout's input", i);
                close(of("checkout", "submit").size.height, controls[i], "a checkout's button", i);
                let said = [TextRole::Caption, label, TextRole::Body, TextRole::Body, TextRole::Body][i];
                close(of("checkout", "error").size.height, line(said), "a checkout's failure", i);

                let (role, beside) = prices[i];
                close(of("notes", "price").size.height, line(role), "a price", i);
                // The picture and the words share the width past the gutter, the words after it here
                // and before it where the picture stands at the end.
                let half = (px(1000.) - beside) / 2.;
                close(block("add").left() - block("picture").left(), half + beside, "the words beside a picture", i);
                close(block("shot").left() - block("detail").left(), half + beside, "a picture beside the words", i);
                let copy = [s.gap_md(), s.gap_lg(), s.layout_gap_sm(), s.layout_gap_sm(), s.layout_gap_md()][i];
                close(block("more").top() - block("detail").bottom(), copy, "the space over a feature's actions", i);

                let (role, over) = reviews[i];
                close(of("review", "author").size.height, line(role), "an author", i);
                close(of("review", "actions").top() - of("review", "body").bottom(), over, "the space over a review's actions", i);

                let (inset, glyph, beside) = circles[i];
                let circle = of("why", "icon");
                close(circle.size.width, glyph + inset * 2. + px(2.), "a glyph's circle", i);
                close(circle.size.height, circle.size.width, "a circle", i);
                close(of("why", "title").left() - circle.right(), beside, "the space beside a glyph", i);

                let (floor, role) = news[i];
                close(of("store", "announcement").size.height, floor.max(line(role)), "an announcement", i);

                let product = |id: &'static str| {
                    window.find(ElementId::from((ElementId::from(named("goods", i)), SharedString::from(id)))).bounds()
                };
                close(product("b").left() - product("a").right(), between[i], "the space between products", i);
            }
        })
        .unwrap();
    }
}

struct Changing(Appearance, Rc<Cell<bool>>);

impl Render for Changing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, changed) = (&self.0, self.1.get());
        let checkout = CheckoutForm::new(a, "checkout").submit_label("Buy").error("Your card was declined.");
        div()
            .p(px(40.))
            .child(OrderSummary::new(a, "summary", "Summary", [], "Total", if changed { "$40" } else { "$53" }))
            .child(ProductOverview::new(a, "notes", "Field notes").price(if changed { "$10" } else { "$12" }))
            .child(checkout)
    }
}

#[test]
fn an_amount_that_changes_comes_in_and_what_was_there_does_not() {
    for (motion, moves) in [(MotionLevel::Expressive, true), (MotionLevel::Calm, false)] {
        let mut app = headless();
        let changed = Rc::new(Cell::new(false));
        let sheet = { let changed = changed.clone(); move |a| Changing(a, changed) };
        let (handle, _) = window(&mut app, sheet, Density::Comfortable, motion);
        let mut draw = |wait: u64| {
            app.advance_clock(Duration::from_millis(wait));
            app.update_window(handle, |_, window, cx| {
                window.refresh();
                window.render_frame(cx);
                [("summary", "total"), ("notes", "price"), ("checkout", "error")].map(|(name, piece)| {
                    window.find(ElementId::from((ElementId::from(name), piece))).bounds().top()
                })
            })
            .unwrap()
        };
        draw(0);
        let rest = draw(16);
        changed.set(true);
        draw(16);
        let going = draw(16);
        assert_eq!([going[0] != rest[0], going[1] != rest[1]], [moves, moves], "{motion:?}");
        assert_eq!(going[2], rest[2], "a failure that was there stays, {motion:?}");
        draw(2000);
        assert_eq!(draw(16), rest, "{motion:?}");
    }
}

struct Paying(Appearance, Option<Entity<InputState>>, Rc<Cell<usize>>);

impl Render for Paying {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = self.1.get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx))).clone();
        let sent = self.2.clone();
        div().p(px(40.)).child(
            CheckoutForm::new(&self.0, "checkout")
                .sections([CheckoutSection::new("Delivery", [CheckoutField::new("Full name", &input)])])
                .submit_label("Buy")
                .on_submit(move |_, _| sent.set(sent.get() + 1)),
        )
    }
}

#[test]
fn a_checkout_is_sent_by_its_button_and_by_enter_in_a_field() {
    let mut app = headless();
    let sent = Rc::new(Cell::new(0));
    let sheet = { let sent = sent.clone(); move |a| Paying(a, None, sent) };
    let (handle, _) = window(&mut app, sheet, Density::Comfortable, MotionLevel::Calm);
    let part = |part: &'static str| ElementId::from((ElementId::from("checkout"), part));
    let field = ElementId::from((ElementId::from((ElementId::from("checkout"), "section-0".to_owned())), "0".to_owned()));
    let field = ElementId::from((field, "input"));
    let mut step = |act: &dyn Fn(&mut Window, &mut gpui_kit::App)| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        app.run_until_parked();
        sent.get()
    };
    assert_eq!(step(&|_, _| {}), 0);
    assert_eq!(step(&|window, cx| window.click(part("submit"), cx)), 1);
    step(&|window, cx| window.click(field.clone(), cx));
    assert_eq!(step(&|window, cx| window.press("enter", cx)), 2);
}
