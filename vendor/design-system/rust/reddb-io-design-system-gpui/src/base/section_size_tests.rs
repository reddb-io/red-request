//! Accordion, Disclosure, Callout and Blockquote at every size, on the pixels the web's classes
//! give (`kits/base/test/section-sizes.test.ts`), and how a Callout and a Swap answer a change.

use super::reading_size_tests::check;
use super::status_size_tests::{SIZES, headless, window};
use super::*;
use crate::{Appearance, ControlSize, Density, MotionLevel, TextRole};
use gpui_kit::{
    Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, test::TestQueryExt as _,
    test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn cell(name: impl Into<SharedString>) -> super::parts::Block {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(220.))
}

fn named(name: &str, i: usize) -> ElementId {
    ElementId::from(SharedString::from(format!("{name}-{i}")))
}

/// Every component at every size.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let label = |name: &str| SharedString::from(format!("{name}-{i}"));
            let faq = [AccordionItem::new("why", "Why", "Because")];
            div()
                .flex()
                .flex_col()
                .child(Accordion::new(a, named("faq", i), "Questions", faq).open(["why"]).size(size))
                .child(Disclosure::new(a, named("framed", i), "Details").variant(DisclosureVariant::Framed).content("Twelve rows").open(true).size(size))
                .child(Disclosure::new(a, named("flush", i), "Rows").variant(DisclosureVariant::Flush).size(size))
                .child(cell(label("note")).child(Callout::new(a, named("callout", i), "Back up first").size(size)))
                .child(cell(label("fold")).child(Callout::new(a, named("folded", i), "Later").collapsible(true).size(size)))
                .child(cell(label("words")).child(
                    Blockquote::new(a, named("quote", i), "Fewer words").attribution("An editor").size(size),
                ))
        }))
    }
}

#[test]
fn a_section_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    // A header stands on the 2xs, xs, sm, md and lg control heights: the pixels of the web's classes.
    for (density, headers) in [
        (Density::Tiny, [16., 20., 22., 24., 28.]),
        (Density::Compact, [18., 20., 24., 28., 36.]),
        (Density::Comfortable, [18., 20., 24., 32., 40.]),
        (Density::Spacious, [22., 24., 32., 40., 48.]),
    ] {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let (caption, body, heading) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Heading));
        let rows = [s.row_xs(), s.row_sm(), s.row_sm(), s.row_md(), s.control_height_sm()];
        let answers = [caption + s.gap_md(), caption + s.inset_sm(), body + s.inset_md(), body + s.inset_md(), body + s.inset_lg()];
        let notes: [Pixels; 5] = [
            caption * 2. + s.gap_sm() * 3.,
            caption * 2. + s.gap_sm() + s.inset_sm() * 2.,
            body * 2. + s.gap_sm() + s.inset_sm() * 2.,
            body * 2. + s.gap_sm() + s.inset_md() * 2.,
            heading + body + s.gap_sm() + s.inset_lg() * 2.,
        ];
        let quotes: [Pixels; 5] = [
            caption * 2. + s.gap_sm(),
            caption * 2. + s.gap_sm(),
            body + caption + s.gap_md(),
            body + caption + s.gap_md(),
            heading + body + s.gap_lg(),
        ];
        let folds: [Pixels; 5] = [s.gap_sm(), s.inset_sm(), s.inset_sm(), s.inset_md(), s.inset_lg()];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let height = |id: ElementId| window.find(id).bounds().size.height;
            let labelled = |name: &str, i: usize| window.find_by_label(&format!("{name}-{i}")).bounds().size.height;
            for i in 0..SIZES.len() {
                let (size, header) = (SIZES[i], px(headers[i]));
                let section = ElementId::from((named("faq", i), "why"));
                let mut same = |what: &str, drawn: Pixels, web: Pixels| check(&mut wrong, format!("{density:?} {what} {size:?}"), drawn, web);
                same("Accordion", height(section.clone()), header);
                same("answer", height((section, "panel").into()), answers[i]);
                same("Disclosure", height((named("framed", i), "trigger").into()), header);
                same("flush Disclosure", height((named("flush", i), "trigger").into()), rows[i]);
                same("Callout", labelled("note", i), notes[i]);
                same("folded Callout", labelled("fold", i), header + folds[i] * 2.);
                same("Blockquote", labelled("words", i), quotes[i]);
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A Swap at `size` that `on` turns over.
struct Turned {
    a: Appearance,
    on: Rc<Cell<bool>>,
}

impl Render for Turned {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let face = |name: &'static str| div().id(name).test_support().role(Role::Group).aria_label(name).child(name);
        div().p(px(20.)).flex().items_start().child(
            Swap::new(&self.a, "view", "List or grid", self.on.get()).off(face("List")).on(face("Grid")).size(ControlSize::Lg),
        )
    }
}

#[test]
fn a_swap_takes_its_size_and_its_new_face_arrives() {
    let mut app = headless();
    let on = Rc::new(Cell::new(false));
    let shared = on.clone();
    let (handle, a) = window(&mut app, |a| Turned { a, on: shared }, Density::Compact, MotionLevel::Tactile);
    let top = |app: &mut gpui_kit::HeadlessAppContext, face: &str| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            assert_eq!(window.find(ElementId::from("view")).bounds().size.height, px(36.));
            window.find_by_label(face).bounds().origin.y.as_f32()
        })
        .unwrap()
    };
    let rest = top(&mut app, "List");
    on.set(true);
    let (_, run) = a.settle().expect("tactile settles");
    let mut lowest = 0f32;
    for _ in 0..30 {
        lowest = lowest.max(top(&mut app, "Grid"));
        app.advance_clock(run.mul_f32(0.05));
    }
    assert!(lowest > rest + 1., "the new face rises into its place: {lowest} to {rest}");
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(top(&mut app, "Grid"), rest);
}
