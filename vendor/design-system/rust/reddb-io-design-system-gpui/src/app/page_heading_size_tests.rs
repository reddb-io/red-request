//! PageHeading at every size, on the pixels the web's classes give
//! (`kits/app/test/page-heading.test.ts`), and a title that changes while its page is open.

use super::PageHeading;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, test::TestQueryExt as _,
    test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc, time::Duration};

struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let name = SharedString::from(format!("heading-{i}"));
            div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(900.)).child(
                PageHeading::new(&self.0, "Orders").eyebrow("Billing").description("Today").size(size),
            )
        }))
    }
}

#[test]
fn a_page_heading_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let line = |role: TextRole| a.text_line_height(role);
        let (caption, body, heading) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Heading));
        let (title, display) = (line(TextRole::Title), line(TextRole::Display));
        let web: [Pixels; 5] = [
            caption * 2. + heading + s.gap_sm() * 2. + s.inset_sm(),
            caption + heading + body + s.gap_sm() * 2. + s.inset_sm(),
            body * 2. + title + s.gap_sm() * 2. + s.inset_md(),
            body * 2. + title + s.gap_md() * 2. + s.inset_lg(),
            body * 2. + display + s.gap_md() * 2. + s.inset_lg(),
        ];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            for (i, web) in web.into_iter().enumerate() {
                let drawn = window.find_by_label(&format!("heading-{i}")).bounds().size.height;
                // The rule under the heading.
                if drawn != web + px(1.) {
                    wrong.push(format!("{density:?} {:?}: {drawn:?}, on the web {:?}", SIZES[i], web + px(1.)));
                }
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A page whose record `renamed` renames.
struct Page {
    a: Appearance,
    renamed: Rc<Cell<bool>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let title = if self.renamed.get() { "Invoices" } else { "Orders" };
        div().p(px(20.)).child(PageHeading::new(&self.a, title).id("heading"))
    }
}

#[test]
fn a_renamed_page_brings_in_its_title_once() {
    let mut app = headless();
    let renamed = Rc::new(Cell::new(false));
    let shared = renamed.clone();
    let (handle, a) = window(&mut app, |a| Page { a, renamed: shared }, Density::Compact, MotionLevel::Tactile);
    let top = |app: &mut gpui_kit::HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            let title = window.find((ElementId::from("heading"), "title"));
            assert_eq!(title.role(), Some(Role::Heading));
            title.bounds().origin.y.as_f32()
        })
        .unwrap()
    };
    let rest = top(&mut app);
    renamed.set(true);
    let (_, run) = a.settle().expect("tactile settles");
    let mut lowest = 0f32;
    for _ in 0..30 {
        lowest = lowest.max(top(&mut app));
        app.advance_clock(run.mul_f32(0.05));
    }
    assert!(lowest > rest + 1., "the title rises into its place: {lowest} to {rest}");
    app.advance_clock(Duration::from_secs(2));
    assert_eq!(top(&mut app), rest);
}
