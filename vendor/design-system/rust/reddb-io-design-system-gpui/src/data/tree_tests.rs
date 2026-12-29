//! TreeView while it is used: what comes in, a rename, a node carried to another place, and what
//! stands for the nodes while there are none. The web's are in `kits/data/test/tree-motion.test.ts`.

use super::viewer_size_tests::{frame, part, rise};
use super::*;
use crate::{
    Appearance, Density, MotionLevel,
    base::{CollectionState, status_size_tests::{headless, window}},
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Context, ElementId, Entity, HeadlessAppContext, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, PlatformInput,
    Render, Styled as _, TestSupportExt as _, Window, div, point, px, test::TestQueryExt as _, test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

type Said = Rc<RefCell<Vec<String>>>;
type Held = Rc<RefCell<Option<Entity<TreeView>>>>;
type Build = fn(TreeView, Said, Held) -> TreeView;

fn branch(children: impl IntoIterator<Item = TreeNode>) -> TreeNode {
    TreeNode::new(1, "Projects").children(children)
}

fn nodes() -> Vec<TreeNode> {
    vec![branch([TreeNode::new(2, "index"), TreeNode::new(3, "utils")]), TreeNode::new(4, "Readme")]
}

struct Files {
    a: Appearance,
    build: Build,
    said: Said,
    held: Held,
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let held = self.held.borrow().clone();
        let tree = held.unwrap_or_else(|| {
            let tree = cx.new(|cx| {
                let tree = TreeView::new("files", "Files", "Nothing here", self.a.clone(), nodes(), cx);
                (self.build)(tree, self.said.clone(), self.held.clone())
            });
            *self.held.borrow_mut() = Some(tree.clone());
            tree
        });
        div().w(px(400.)).h(px(400.)).child(tree)
    }
}

/// A tree on screen and at rest.
struct Watch {
    app: HeadlessAppContext,
    handle: AnyWindowHandle,
    a: Appearance,
    said: Said,
    held: Held,
}

impl Watch {
    fn new(build: Build) -> Self {
        let mut app = headless();
        let (said, held) = (Said::default(), Held::default());
        let (words, tree) = (said.clone(), held.clone());
        let (handle, a) =
            window(&mut app, move |a| Files { a, build, said: words, held: tree }, Density::Compact, MotionLevel::Playful);
        frame(&mut app, handle, |_, _| ());
        app.advance_clock(Duration::from_secs(2));
        frame(&mut app, handle, |_, _| ());
        Self { app, handle, a, said, held }
    }

    fn step<T>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> T) -> T {
        frame(&mut self.app, self.handle, act)
    }

    fn change(&mut self, act: impl FnOnce(&mut TreeView, &mut Context<TreeView>)) {
        let tree = self.held.borrow().clone().expect("the tree is on screen");
        self.step(|_, cx| tree.update(cx, act));
    }

    fn press(&mut self, key: &str) {
        self.step(|window, cx| window.press(key, cx));
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        self.step(|window, cx| window.click(id, cx));
    }

    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        self.step(|window, _| window.try_find(id).is_some())
    }

    fn rise(&mut self, id: usize) -> Pixels {
        rise(&mut self.app, self.handle, &self.a, node(id))
    }

    fn said(&self) -> String {
        std::mem::take(&mut *self.said.borrow_mut()).join(", ")
    }
}

fn node(id: usize) -> ElementId {
    ("tree-node", id).into()
}

const STILL: Pixels = px(0.01);

#[test]
fn a_branch_opens_from_the_pointer_and_what_it_shows_rises_into_place() {
    let build: Build = |tree, said, _| {
        tree.on_expanded_change(move |open, _, _| said.borrow_mut().push(format!("open {}", open.len())))
    };
    assert!(Watch::new(build).rise(4) < STILL, "a tree is simply there");
    for id in [2, 3] {
        let mut files = Watch::new(build);
        files.click(node(1));
        assert!(files.rise(id) > px(1.), "{id} comes in as its branch opens");
        assert_eq!(files.said(), "open 1");
    }
    for id in [1, 4] {
        let mut files = Watch::new(build);
        files.click(node(1));
        assert!(files.rise(id) < STILL, "{id} was there");
    }
    let mut files = Watch::new(build);
    files.click(node(1));
    files.click(node(1));
    assert!(!files.shows(node(2)), "a second press closes it");
}

#[test]
fn a_node_that_joins_rises_and_one_a_filter_gives_back_is_simply_there() {
    let open: Build = |tree, _, _| tree.initially_expand([1]);
    let mut files = Watch::new(open);
    files.change(|tree, cx| tree.set_nodes(nodes().into_iter().chain([TreeNode::new(5, "License")]).collect(), cx));
    assert!(files.rise(5) > px(1.));
    let mut files = Watch::new(open);
    files.change(|tree, cx| tree.set_filter("readme", cx));
    assert!(!files.shows(node(2)));
    files.change(|tree, cx| tree.set_filter("", cx));
    assert!(files.rise(2) < STILL);
}

#[test]
fn a_name_is_edited_in_its_row_and_only_a_key_gives_the_focus_back() {
    let build: Build = |tree, said, _| {
        let chosen = said.clone();
        tree.on_rename(move |id, name, _, _| said.borrow_mut().push(format!("{id} is {name}")))
            .renamable(|id| id != 1)
            .on_selected_change(move |id, _, _| chosen.borrow_mut().push(format!("on {}", id.unwrap_or_default())))
    };
    let mut files = Watch::new(build);
    assert!(!files.shows(("rename", 1usize)) && files.shows(("rename", 4usize)));
    files.click(node(4));
    files.press("f2");
    assert!(files.shows("editor"));
    // The old name is selected, so typing takes its place.
    files.step(|window, cx| window.input("Guide", cx));
    files.press("enter");
    assert!(!files.shows("editor"));
    assert_eq!(files.said(), "on 4, 4 is Guide");
    // The keyboard is the tree's again.
    files.press("up");
    assert_eq!(files.said(), "on 1");
    // Not this one, by the application's word.
    files.press("f2");
    assert!(!files.shows("editor"));

    // Its control starts one too, and Escape drops what was written.
    files.click(("rename", 4usize));
    assert!(files.shows("editor"));
    files.step(|window, cx| window.input("Notes", cx));
    files.press("escape");
    assert!(!files.shows("editor"));
    assert_eq!(files.said(), "on 4");
    files.press("up");
    assert_eq!(files.said(), "on 1");
}

#[test]
fn a_node_is_carried_to_another_place_and_comes_in_there() {
    let build: Build = |tree, said, held| {
        tree.initially_expand([1]).reorderable(|id| id != 3).on_reorder(move |to, _, cx| {
            said.borrow_mut().push(format!("{} {:?} {}", to.source, to.position, to.target));
            let tree = held.borrow().clone().expect("the tree is on screen");
            tree.update(cx, |tree, cx| {
                tree.set_nodes(vec![branch([TreeNode::new(2, "index"), TreeNode::new(4, "Readme"), TreeNode::new(3, "utils")])], cx);
            });
        })
    };
    let mut files = Watch::new(build);
    files.step(|window, cx| window.drag_to(node(4), node(2), cx));
    assert!(files.rise(4) > px(1.), "it comes in where it was put");
    assert_eq!(files.said(), "4 After 2");
    // The dropped row neither opens nor closes anything, and one that may not move stays.
    assert!(files.shows(node(3)));
    files.step(|window, cx| window.drag_to(node(3), node(2), cx));
    // A branch takes no part of itself.
    files.step(|window, cx| window.drag_to(node(1), node(2), cx));
    assert_eq!(files.said(), "");
}

#[test]
fn the_place_a_node_would_land_is_marked_while_it_is_carried() {
    let build: Build = |tree, _, _| tree.initially_expand([1]).on_reorder(|_, _, _| ());
    let mut files = Watch::new(build);
    let (held, over, leaf) =
        files.step(|window, _| (window.find(node(4)).bounds(), window.find(node(1)).bounds(), window.find(node(2)).bounds()));
    let mut send = |event: PlatformInput| files.step(|window, cx| window.dispatch_event(event, cx));
    let to = |x: Pixels, y: Pixels| {
        PlatformInput::MouseMove(MouseMoveEvent { position: point(x, y), pressed_button: Some(MouseButton::Left), ..Default::default() })
    };
    let from = held.center();
    send(PlatformInput::MouseMove(MouseMoveEvent { position: from, ..Default::default() }));
    send(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: from, click_count: 1, ..Default::default() }));
    send(to(from.x, from.y - px(8.)));
    // The middle of a branch takes the node in: the whole row is framed.
    send(to(from.x, over.center().y));
    let mark = files.step(|window, _| window.find("drop").bounds());
    assert_eq!((mark.origin.y, mark.size.height, mark.size.width), (over.origin.y, over.size.height, over.size.width));
    // The upper half of a leaf puts it before: a line at the row's top, from where its text starts.
    files.step(|window, cx| window.dispatch_event(to(from.x, leaf.origin.y + px(3.)), cx));
    let mark = files.step(|window, _| window.find("drop").bounds());
    assert_eq!((mark.origin.y, mark.size.height), (leaf.origin.y, px(2.)));
    assert!(mark.origin.x > leaf.origin.x && mark.right() == leaf.right());
    // Outside the tree there is none.
    files.step(|window, cx| window.dispatch_event(to(px(800.), px(800.)), cx));
    assert!(!files.shows("drop"));
    let up = MouseUpEvent { button: MouseButton::Left, position: point(px(800.), px(800.)), click_count: 1, ..Default::default() };
    files.step(|window, cx| window.dispatch_event(PlatformInput::MouseUp(up), cx));
    assert!(!files.shows("drop") && files.shows(node(2)));
}

#[test]
fn the_request_stands_where_the_nodes_would_or_over_the_ones_it_keeps() {
    let build: Build = |tree, said, _| {
        tree.error_message("Could not list the files.")
            .retry_label("Again")
            .loading_rows(3)
            .on_retry(move |_, _, _| said.borrow_mut().push("again".into()))
            .leading(|id, _, _, _| div().id(("kind", id)).test_support().size(px(8.)))
            .trailing(|id, _, _, _| div().id(("count", id)).test_support().size(px(8.)))
    };
    let mut files = Watch::new(build);
    assert!(files.shows(("kind", 1usize)) && files.shows(("count", 4usize)));
    let words = files.step(|window, _| (window.find(("kind", 4usize)).bounds(), window.find(("count", 4usize)).bounds()));
    assert!(words.0.right() < words.1.origin.x, "one before the name and one after it");
    assert!(!files.shows(part("files", "state")) && !files.shows(part("files", "stale")));

    files.change(|tree, cx| tree.set_state(CollectionState::Error("".into()), cx));
    assert!(files.shows(part("files", "stale")) && files.shows(node(4)), "the nodes stay under the failure");
    files.click(part("files", "retry"));
    assert_eq!(files.said(), "again");
    files.change(|tree, cx| tree.set_state(CollectionState::Refreshing, cx));
    assert!(files.shows(part("files", "refreshing")) && files.shows(node(4)));

    files.change(|tree, cx| {
        tree.set_nodes(Vec::new(), cx);
        tree.set_state(CollectionState::Loading, cx);
    });
    assert!(files.shows(part("files", "state")) && !files.shows(node(4)));
    // What the request brings is the tree's first rows, not new ones.
    files.change(|tree, cx| {
        tree.set_nodes(nodes(), cx);
        tree.set_state(CollectionState::Ready, cx);
    });
    assert!(files.rise(4) < STILL);
}
