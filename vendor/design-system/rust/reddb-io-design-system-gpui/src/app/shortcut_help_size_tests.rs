//! ShortcutHelp at every size, on the pixels the web's classes give
//! (`kits/app/test/shortcut-help-sizes.test.ts`), and the command that joins while it is open.

use super::{ShortcutCommand, ShortcutGroup, ShortcutHelp};
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::{FieldSize, status_size_tests::{SIZES, headless, window}},
};
use gpui_kit::{
    AnyWindowHandle, Bounds, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _, Pixels, Render,
    SharedString, Styled as _, Window, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

/// The reference, open on two groups, with one command more once `more` is set.
struct Reference {
    a: Appearance,
    size: FieldSize,
    more: Rc<Cell<bool>>,
}

impl Render for Reference {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut editing = vec![ShortcutCommand::new("save", "Save", ["Ctrl", "S"])];
        if self.more.get() {
            editing.push(ShortcutCommand::new("undo", "Undo", ["Ctrl", "Z"]));
        }
        let groups = [
            ShortcutGroup::new("going", "Going around", [ShortcutCommand::new("find", "Find", ["Ctrl", "F"])]),
            ShortcutGroup::new("none", "Nothing here", []),
            ShortcutGroup::new("editing", "Editing", editing).description("Inside a record"),
        ];
        self.a.canvas().size_full().child(ShortcutHelp::new(&self.a, "help", "Shortcuts", groups).open(true).size(self.size))
    }
}

fn part(name: impl Into<SharedString>) -> ElementId {
    ElementId::from((ElementId::from("help"), name.into()))
}

fn bounds(app: &mut HeadlessAppContext, handle: AnyWindowHandle, id: ElementId) -> Bounds<Pixels> {
    app.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx);
        window.find(id).bounds()
    })
    .unwrap()
}

fn settled(app: &mut HeadlessAppContext, handle: AnyWindowHandle) {
    for _ in 0..3 {
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    }
    app.advance_clock(Duration::from_secs(2));
}

#[test]
fn a_reference_steps_its_dialog_its_groups_and_its_rows() {
    let mut app = headless();
    let wrong = RefCell::new(Vec::new());
    for density in Density::ALL {
        for (i, size) in SIZES.into_iter().enumerate() {
            let view = move |a| Reference { a, size, more: Rc::default() };
            let (handle, a) = window(&mut app, view, density, MotionLevel::Calm);
            settled(&mut app, handle);
            let s = a.spatial();
            let check = |what: &str, drawn: Pixels, web: Pixels| {
                if (drawn - web).abs() > px(0.01) {
                    wrong.borrow_mut().push(format!("{density:?} {size:?} {what}: {drawn:?}, on the web {web:?}"));
                }
            };
            let mut at = |name: &str| bounds(&mut app, handle, part(name.to_owned()));
            check("dialog", at("panel").size.width, [320., 384., 512., 672., 672.].map(px)[i]);
            let line = |role| a.text_line_height(role);
            let (caption, body, title) = (line(TextRole::Caption), line(TextRole::Body), line(TextRole::Heading));
            let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
            let small = line(a.label_role());
            let name = [caption, body, body, body, large][i];
            let around = [s.gap_sm(), s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_md()][i];
            let row = at("command-editing-save");
            // The key caps are the shortest steps of the control scale, below a line of the name.
            let caps = a.control_height(Some([crate::ControlSize::ThreeXs, crate::ControlSize::TwoXs, crate::ControlSize::Xs][i.saturating_sub(2)]));
            check("row", row.size.height, name.max(caps) + around * 2. + px(1.));
            let group = at("group-editing");
            let heading = [small, small, title, title, line(TextRole::Title)][i];
            let context = [caption, caption, caption, body, body][i];
            let within = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg()][i];
            check("group", group.size.height, heading + context + within * 2. + row.size.height);
            let first = at("group-going");
            let between = [s.layout_gap_sm(), s.layout_gap_sm(), s.layout_gap_md(), s.layout_gap_lg(), s.layout_gap_lg()][i];
            check("between groups", group.origin.y - first.origin.y - first.size.height, between);
        }
    }
    let wrong = wrong.into_inner();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_command_that_joins_an_open_reference_rises_into_its_place() {
    let mut app = headless();
    let more = Rc::new(Cell::new(false));
    let shared = more.clone();
    let view = move |a| Reference { a, size: FieldSize::Md, more: shared };
    let (handle, a) = window(&mut app, view, Density::Compact, MotionLevel::Playful);
    settled(&mut app, handle);
    let (_, run) = a.settle().expect("playful settles");
    // How far below its place in its own group a row was drawn at most.
    let mut rise = |name: &'static str| {
        let top = |app: &mut HeadlessAppContext| {
            bounds(app, handle, part(name)).origin.y - bounds(app, handle, part("group-editing")).origin.y
        };
        let mut lowest = px(0.);
        for _ in 0..60 {
            lowest = lowest.max(top(&mut app));
            app.advance_clock(run.mul_f32(0.03));
        }
        app.advance_clock(Duration::from_secs(2));
        lowest - top(&mut app)
    };
    assert!(rise("command-editing-save") < px(0.01), "it opens on its commands");
    more.set(true);
    assert!(rise("command-editing-undo") > px(1.), "a command joins");
    more.set(false);
    assert!(rise("command-editing-save") < px(0.01));
    more.set(true);
    assert!(rise("command-editing-save") < px(0.01), "the one that was there keeps still");
}
