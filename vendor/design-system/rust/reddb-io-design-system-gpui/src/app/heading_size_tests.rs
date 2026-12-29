//! SectionHeading and CardHeading at every size, on the pixels the web's classes give
//! (`kits/app/test/heading-sizes.test.ts`), and what a title that changes does.

use super::CardHeading;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::{SectionHeading, SectionHeadingSize, status_size_tests::{headless, window}},
};
use gpui_kit::{
    Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

type Size = SectionHeadingSize;
const SIZES: [Size; 6] = [Size::Xs, Size::Sm, Size::Md, Size::Lg, Size::Xl, Size::Display];

fn named(name: &str, step: usize) -> SharedString {
    format!("{name}-{step}").into()
}

struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let control = |name: SharedString| {
            div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().size(px(8.))
        };
        div().flex().flex_col().gap(px(20.)).children(SIZES.into_iter().enumerate().map(|(i, size)| {
            let section = SectionHeading::new(a, "Deployments")
                .id(named("section", i))
                .description("Recent activity")
                .size(size)
                .actions([control(named("filter", i)), control(named("add", i))]);
            let card = CardHeading::new(a, "Environment").id(named("card", i)).size(size).actions([control(named("edit", i))]);
            div().child(section).child(card)
        }))
    }
}

#[test]
fn a_heading_steps_its_words_its_room_and_its_actions_with_its_size_at_every_density() {
    let mut app = headless();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Calm);
        let s = a.spatial();
        let tight = |role: TextRole| Appearance::whole_line(a.text_size(role), a.tight_line_height());
        let (title, heading) = (tight(TextRole::Title), tight(TextRole::Heading));
        let line = |role: TextRole| a.text_line_height(role);
        // The title's line, the line about it, the space between, the space over the rule, and
        // the space between two actions.
        let steps = [
            (tight(TextRole::Body), line(TextRole::Caption), s.gap_sm(), s.gap_md(), s.gap_sm()),
            (heading, line(TextRole::Caption), s.gap_sm(), s.inset_sm(), s.gap_md()),
            (heading, line(TextRole::Body), s.gap_sm(), s.inset_sm(), s.gap_md()),
            (title, line(TextRole::Body), s.gap_sm(), s.inset_sm(), s.gap_md()),
            (title, line(TextRole::Heading), s.gap_md(), s.inset_md(), s.gap_md()),
            (line(TextRole::Display), line(TextRole::Heading), s.gap_sm(), s.inset_sm(), s.gap_md()),
        ];
        let close = |one: Pixels, other: Pixels, what: &str, step: usize| {
            assert!((one - other).abs() < px(0.6), "{density:?}, step {step}: {what} is {one:?}, not {other:?}");
        };
        app.update_window(handle, |_, window, cx| {
            for _ in 0..2 {
                window.refresh();
                window.render_frame(cx);
            }
            for (i, (words, about, between, under, apart)) in steps.into_iter().enumerate() {
                let bounds = |name: &str| window.find(named(name, i)).bounds();
                let (section, card) = (bounds("section"), bounds("card"));
                close(section.size.height, words + between + about + under + px(1.), "a section's heading", i);
                close(card.size.height, words + px(1.), "a card's heading", i);
                close(bounds("add").left() - bounds("filter").right(), apart, "the space between actions", i);
                // A section's actions stand at the foot of its words, a card's at their top.
                close(bounds("add").bottom(), section.bottom() - under - px(1.), "the foot of a section's actions", i);
                close(bounds("edit").top(), card.top(), "the top of a card's actions", i);
            }
        })
        .unwrap();
    }
}

struct Renamed(Appearance, Rc<Cell<bool>>);

impl Render for Renamed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let title = if self.1.get() { "Staging" } else { "Production" };
        div().p(px(40.)).child(SectionHeading::new(&self.0, title).id("place"))
    }
}

#[test]
fn a_title_that_changes_comes_in_and_the_first_one_does_not() {
    for (motion, moves) in [(MotionLevel::Expressive, true), (MotionLevel::Calm, false)] {
        let mut app = headless();
        let renamed = Rc::new(Cell::new(false));
        let sheet = { let renamed = renamed.clone(); move |a| Renamed(a, renamed) };
        let (handle, _) = window(&mut app, sheet, Density::Comfortable, motion);
        let title = || ElementId::from((ElementId::from("place"), "title"));
        let mut draw = |wait: u64| {
            app.advance_clock(Duration::from_millis(wait));
            app.update_window(handle, |_, window, cx| {
                window.refresh();
                window.render_frame(cx);
                window.find(title()).bounds().top()
            })
            .unwrap()
        };
        draw(0);
        let rest = draw(16);
        renamed.set(true);
        draw(16);
        assert_eq!(draw(16) != rest, moves, "{motion:?}");
        draw(2000);
        assert_eq!(draw(16), rest, "{motion:?}");
    }
}
