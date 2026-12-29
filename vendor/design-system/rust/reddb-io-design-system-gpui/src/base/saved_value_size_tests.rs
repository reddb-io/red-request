//! InlineEdit and SecretValue at every size, on the roles and the control heights the web's
//! classes give (`kits/base/test/saved-value-sizes.test.ts`), and how a saved value answers.

use super::reading_size_tests::check;
use super::status_size_tests::{SIZES, headless, window};
use super::*;
use crate::{Appearance, Density, MotionLevel, TextRole};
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
            let label = |name: &str| SharedString::from(format!("cell-{name}-{i}"));
            let edit = |name: &str| InlineEdit::new(a, named(name, i), "Region", "us-east").size(size);
            let secret = SecretValue::new(a, named("secret", i), "API key").size(size);
            div()
                .flex()
                .flex_col()
                .child(cell(label("text")).child(edit("text")))
                .child(cell(label("input")).child(edit("input").presentation(InlineEditPresentation::Input)))
                .child(cell(label("field")).child(edit("field").presentation(InlineEditPresentation::Field)))
                .child(cell(label("open")).child(
                    edit("open").presentation(InlineEditPresentation::Field).action_style(InlineEditActionStyle::Icons).editing(true),
                ))
                // Wide enough for the largest value beside its action.
                .child(cell(label("secret")).w(px(480.)).child(secret.revealable(true).on_revealed_change(|_, _, _, _| {})))
        }))
    }
}

#[test]
fn a_saved_value_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in [Density::Tiny, Density::Compact, Density::Comfortable, Density::Spacious] {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let label = line(a.label_role());
        let (caption, body, heading) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Heading));
        let names = [caption, caption, caption, label, body];
        let gaps = [s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md()];
        // The control's 1px edges, and the room an `md` field and up keep over the words.
        let fields: [Pixels; 5] = [
            caption + px(2.),
            label + px(2.),
            body + s.gap_sm() * 2. + px(2.),
            body + s.gap_sm() * 2. + px(2.),
            heading + s.gap_sm() * 2. + px(2.),
        ];
        let secrets = [caption, line(TextRole::Code), line(TextRole::Code), body, heading];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let bounds = |id: ElementId| window.find(id).bounds();
            let labelled = |name: &str, i: usize| window.find_by_label(&format!("cell-{name}-{i}")).bounds().size.height;
            for i in 0..SIZES.len() {
                let size = SIZES[i];
                let (own, quiet) = (a.control_height(Some(size.controls())), a.control_height(Some(size.header())));
                let mut same = |what: &str, drawn: Pixels, web: Pixels| check(&mut wrong, format!("{density:?} {what} {size:?}"), drawn, web);
                let trigger = bounds((named("field", i), "trigger").into());
                same("field", trigger.size.height, own.max(fields[i]));
                // The closed field reaches its inset past the column on both sides.
                same("field's width", trigger.size.width, px(220.) + s.inset_sm() * 2.);
                same("stacked field", labelled("field", i), names[i] + gaps[i] + own.max(fields[i]));
                same("Edit", bounds((named("text", i), "edit").into()).size.height, quiet);
                same("wide Edit", bounds((named("input", i), "edit").into()).size.height, own);
                same("editor", bounds((named("open", i), "input").into()).size.height, own);
                for part in ["save", "cancel"] {
                    let action = bounds((named("open", i), part).into()).size;
                    same(part, action.height, own);
                    same(part, action.width, own);
                }
                same("Reveal", bounds((named("secret", i), "toggle").into()).size.height, quiet);
                same("SecretValue", labelled("secret", i), names[i] + gaps[i] + quiet.max(secrets[i]));
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A field the application opens and saves: 0 closed, 1 editing, 2 saved with a new value.
struct Edited {
    a: Appearance,
    step: Rc<Cell<u8>>,
}

impl Render for Edited {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let step = self.step.get();
        let edit = InlineEdit::new(&self.a, "region", "Region", if step == 2 { "eu-west" } else { "us-east" })
            .presentation(InlineEditPresentation::Field)
            .editing(step == 1)
            .on_edit(|_, _, _| {});
        div().p(px(20.)).child(if step == 1 { edit.error("Choose a region") } else { edit })
    }
}

#[test]
fn a_saved_value_arrives_with_a_receipt_that_leaves() {
    let mut app = headless();
    let step = Rc::new(Cell::new(0));
    let shared = step.clone();
    let (handle, _) = window(&mut app, |a| Edited { a, step: shared }, Density::Compact, MotionLevel::Tactile);
    let receipt = |app: &mut gpui_kit::HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            window.try_find((ElementId::from("region"), "saved")).map(|saved| saved.bounds().origin.y.as_f32())
        })
        .unwrap()
    };
    assert_eq!(receipt(&mut app), None);
    step.set(1);
    assert_eq!(receipt(&mut app), None);
    app.update_window(handle, |_, window, _| {
        assert_eq!(window.find((ElementId::from("region"), "error")).role(), Some(Role::Alert));
    })
    .unwrap();
    // Closed with the value it opened with: nothing was saved.
    step.set(0);
    assert_eq!(receipt(&mut app), None);
    step.set(1);
    receipt(&mut app);
    step.set(2);
    let first = receipt(&mut app).expect("the receipt stands beside the value");
    app.advance_clock(Duration::from_millis(1000));
    let settled = receipt(&mut app).expect("the receipt is still there");
    assert!(first > settled + 1., "it rises into its place: {first} to {settled}");
    app.advance_clock(Duration::from_millis(900));
    app.run_until_parked();
    assert_eq!(receipt(&mut app), None);
}
