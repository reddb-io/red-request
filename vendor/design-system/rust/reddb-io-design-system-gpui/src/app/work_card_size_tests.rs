//! TaskCard, TaskList, ToolActivity, PhaseSummary and NodeBadge at every size, on the pixels the
//! web's classes give (`kits/app/test/work-card-sizes.test.ts`), what joins them while they are
//! watched, and an ActivityFeed's links.

use super::*;
use crate::{
    Appearance, Density, MotionLevel, TextRole,
    base::TimelineItem,
    base::status_size_tests::{SIZES, headless, marks, window},
};
use gpui_kit::{
    Context, ElementId, HeadlessAppContext, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn cell(name: impl Into<SharedString>, content: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(230.)).child(content)
}

fn compile() -> TaskListItem {
    TaskListItem::new("compile", "Sync", TaskState::Blocked)
}

/// Every component at every size, a column each.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let card = |name: &str, item: TaskListItem| TaskCard::new(a, id(&format!("{name}-card")), item).size(size);
            let full = compile().description("Builds").progress(40.).worker("sao-01").reason("Waiting");
            let gate = |name: &'static str| PhaseGate::new(name, "Tests", GateState::Passed);
            let phase = |name: &str| (id(&format!("{name}-phase")), "Release");
            let (one, two) = (phase("one"), phase("two"));
            let steps = ["a", "b"].map(|step| ToolStep::new(step, "test", ToolStepStatus::Succeeded).kind("Ran"));
            let tasks = [compile(), TaskListItem::new("deploy", "Ship", TaskState::Queued)];
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(cell(id("bare"), card("bare", compile()).surface(false)))
                .child(cell(id("raised"), card("raised", compile())))
                .child(cell(id("full"), card("full", full).surface(false)))
                .child(cell(id("list"), TaskList::new(a, id("tasks"), "Tasks", tasks).size(size)))
                .child(cell(id("one"), PhaseSummary::new(a, one.0, one.1, [gate("a")]).size(size)))
                .child(cell(id("two"), PhaseSummary::new(a, two.0, two.1, [gate("a"), gate("b")]).size(size)))
                .child(cell(id("turn"), ToolActivity::new(a, id("tool"), "Ran 2 steps", steps).open(true).size(size)))
                .child(NodeBadge::new(a, id("node"), "sao-01").status(NodeStatus::Online).size(size))
        }))
    }
}

#[test]
fn a_work_card_is_as_tall_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
        let s = a.spatial();
        let (caption, label, body, heading) = (TextRole::Caption, a.label_role(), TextRole::Body, TextRole::Heading);
        let line = |role: TextRole| a.text_line_height(role);
        let room = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg()];
        let inset = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
        let copy = [caption, caption, body, body, body];
        let small = [caption, caption, caption, label, body];
        let bar = [0.5, 0.75, 1., 1.5, 2.].map(|share| (s.gap_md() * share).round());
        let titles = [caption, caption, body, body, heading];
        let phase = [s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg(), s.gap_lg()];
        let checks = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_lg(), s.gap_lg()];
        let steps = [s.gap_sm(), s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_lg()];
        let controls = [s.control_height_2xs(), s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg()];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let mut check = |what: &str, i: usize, drawn: Pixels, web: Pixels| {
                if (drawn - web).abs() > px(0.01) {
                    wrong.push(format!("{density:?} {what} {:?}: {drawn:?}, on the web {web:?}", SIZES[i]));
                }
            };
            for i in 0..SIZES.len() {
                let tall = |name: &str| window.find_by_label(&format!("{name}-{i}")).bounds().size.height;
                let part = |name: &str, part: &'static str| {
                    window.find((ElementId::from(SharedString::from(format!("{name}-{i}"))), part)).bounds()
                };
                let bare = tall("bare");
                assert!(bare >= line(titles[i]), "{density:?} the card holds its title at {:?}: {bare:?}", SIZES[i]);
                check("TaskCard", i, tall("raised"), bare + inset[i] * 2. + px(2.));
                let lines = line(copy[i]) + line(small[i]).max(bar[i]) + line(small[i]) * 2.;
                check("a full TaskCard", i, tall("full"), bare + lines + room[i] * 4.);
                check("TaskList", i, tall("list"), bare * 2. + inset[i] * 2. + px(1.));
                let one = tall("one");
                check("PhaseSummary", i, tall("two"), one * 2. - line(titles[i]) - phase[i] + checks[i]);
                let (first, second) = (part("tool", "a"), part("tool", "b"));
                check("ToolActivity", i, second.origin.y - first.origin.y, first.size.height + steps[i]);
                let text = Appearance::whole_line(a.text_size(small[i]), a.tight_line_height()) + px(2.);
                let node = window.find(SharedString::from(format!("node-{i}"))).bounds().size.height;
                check("NodeBadge", i, node, controls[i].max(text));
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A list, a turn and a node that `changed` moves on.
struct Watched {
    a: Appearance,
    changed: Rc<Cell<bool>>,
}

impl Render for Watched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let changed = self.changed.get();
        let shown = if changed { 2 } else { 1 };
        let tasks = [compile(), TaskListItem::new("deploy", "Ship", TaskState::Queued)];
        let steps = ["test", "build"].map(|step| ToolStep::new(step, step, ToolStepStatus::Running));
        let status = if changed { NodeStatus::Offline } else { NodeStatus::Online };
        div()
            .p(px(20.))
            .child(cell("list", TaskList::new(a, "tasks", "Tasks", tasks.into_iter().take(shown))))
            .child(cell("turn", ToolActivity::new(a, "tool", "Working", steps.into_iter().take(shown)).open(true)))
            .child(cell("node", NodeBadge::new(a, "sao", "sao-01").status(status)))
    }
}

#[test]
fn what_joins_a_work_card_comes_in_and_a_changed_node_pops() {
    let mut app = headless();
    let changed = Rc::new(Cell::new(false));
    let shared = changed.clone();
    let (handle, a) = window(&mut app, |a| Watched { a, changed: shared }, Density::Compact, MotionLevel::Playful);
    // The badge's mark is the shortest thing it draws.
    let dot = |app: &mut HeadlessAppContext| marks(app, handle, "node").iter().map(|mark| mark.1).fold(f32::MAX, f32::min);
    let tops = |app: &mut HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            [("tasks", "deploy"), ("tool", "build")]
                .map(|(list, row)| window.find((ElementId::from(list), row)).bounds().origin.y.as_f32())
        })
        .unwrap()
    };
    assert_eq!(dot(&mut app), 8.);
    changed.set(true);
    let (_, run) = a.settle().expect("playful settles");
    let (mut lowest, mut widest) = ([0f32; 2], 0f32);
    for _ in 0..60 {
        let now = tops(&mut app);
        lowest = [lowest[0].max(now[0]), lowest[1].max(now[1])];
        widest = widest.max(dot(&mut app));
        app.advance_clock(run.mul_f32(0.03));
    }
    app.advance_clock(Duration::from_secs(2));
    let settled = tops(&mut app);
    for (what, (lowest, settled)) in ["task", "step"].into_iter().zip(lowest.into_iter().zip(settled)) {
        assert!(lowest > settled + 1., "the new {what} rises into its place: {lowest} to {settled}");
    }
    assert!(widest > 8.5, "the node's mark pops: {widest}");
    assert_eq!(dot(&mut app), 8.);
}

struct Feed {
    a: Appearance,
    opened: Rc<RefCell<Vec<String>>>,
}

impl Render for Feed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let opened = self.opened.clone();
        let entries = [
            TimelineItem::new("Queued").timestamp("19:00").key("queued"),
            TimelineItem::new("Deployed").timestamp("19:05").key("deployed").href("/deployments/1"),
        ];
        div().p(px(20.)).child(
            ActivityFeed::new(&self.a, "feed", entries)
                .label("Deployments")
                .on_open(move |href, _, _| opened.borrow_mut().push(href.to_owned())),
        )
    }
}

#[test]
fn a_feed_is_a_named_list_whose_linked_entries_open() {
    let mut app = headless();
    let opened = Rc::new(RefCell::new(Vec::new()));
    let shared = opened.clone();
    let (handle, _) = window(&mut app, |a| Feed { a, opened: shared }, Density::Compact, MotionLevel::Tactile);
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let entries = ElementId::from((ElementId::from("feed"), "entries"));
        let list = window.find(entries.clone());
        assert_eq!(list.role(), Some(Role::List));
        assert_eq!(window.find((entries.clone(), "queued")).role(), Some(Role::ListItem));
        window.click((entries, "open-deployed"), cx);
    })
    .unwrap();
    assert_eq!(*opened.borrow(), ["/deployments/1"]);
}
