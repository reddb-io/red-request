//! Pill at every size, on the heights the web's classes give (`kits/app/test/pill.test.ts`), and
//! its way out.

use super::{Pill, PillVariant};
use crate::{
    Appearance, Density, MotionLevel,
    base::{
        Tone,
        status_size_tests::{SIZES, headless, window},
    },
};
use gpui_kit::{
    Context, ElementId, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div,
    test::TestWindowExt as _,
};
use std::{cell::Cell, rc::Rc};

struct Sheet(Appearance, Rc<Cell<usize>>);

fn named(i: usize) -> SharedString {
    format!("pill-{i}").into()
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_wrap().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let gone = self.1.clone();
            Pill::new(&self.0, "svelte")
                .id(named(i))
                .tone(Tone::Warning)
                .variant(PillVariant::Outline)
                .size(size)
                .dismiss_label("Remove svelte")
                .on_dismiss(move |_, _| gone.set(gone.get() + 1))
        }))
    }
}

#[test]
fn a_pill_is_as_tall_as_the_control_of_its_size_and_its_way_out_stays_within_it() {
    let mut app = headless();
    for density in Density::ALL {
        let gone = Rc::new(Cell::new(0));
        let heard = gone.clone();
        let (handle, a) = window(&mut app, move |a| Sheet(a, heard), density, MotionLevel::Calm);
        let s = a.spatial();
        let controls =
            [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            for (i, control) in controls.into_iter().enumerate() {
                let pill = window.find(named(i)).bounds();
                assert_eq!(pill.size.height, control, "{density:?}, step {i}");
                let way_out = ElementId::from((ElementId::from(named(i)), "dismiss"));
                let out = window.find(way_out.clone()).bounds();
                assert!(out.top() >= pill.top() && out.bottom() <= pill.bottom(), "{density:?}, step {i}: {out:?} in {pill:?}");
                assert!(out.right() <= pill.right(), "{density:?}, step {i}: {out:?} in {pill:?}");
                window.click(way_out, cx);
                assert_eq!(gone.get(), i + 1, "{density:?}, step {i}");
            }
        })
        .unwrap();
    }
}
