use super::explorer::{Request, arriving, quiet};
use crate::base::{
    CollectionState, FieldSize,
    motion::{self, ArrivalFrame, Arrivals},
    parts::{Block, Chevron, Turn},
};
use crate::{Appearance, Elevation, IconName, TextRole, specs::tree_view as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, Context, DragMoveEvent, ElementId, Entity, EntityId, FocusHandle,
    FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Point, Render, Role,
    ScrollStrategy, SharedString, StatefulInteractiveElement, Styled, Subscription, TestSupportExt,
    UniformListScrollHandle, Window,
    component::{
        Sizable as _, Size,
        input::{Input as KitInput, InputEvent, InputState},
    },
    div, point, px, relative, uniform_list,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Caller-owned tree content. IDs must be unique within a tree.
pub struct TreeNode {
    pub id: usize,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: usize, label: impl Into<SharedString>) -> Self {
        Self {
            id,
            label: label.into(),
            detail: None,
            children: Vec::new(),
        }
    }

    pub fn detail(mut self, label: impl Into<SharedString>) -> Self {
        self.detail = Some(label.into());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

/// Where a dropped node lands beside the one under it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TreeReorderPosition {
    Before,
    After,
    Inside,
}

impl TreeReorderPosition {
    /// The web's `treeDropPosition`: the middle third of a branch takes the node in, and either
    /// half of any other row puts it before or after.
    fn at(offset: Pixels, height: Pixels, branch: bool) -> Self {
        if branch && offset >= height / 3. && offset <= height * 2. / 3. {
            Self::Inside
        } else if offset < height / 2. {
            Self::Before
        } else {
            Self::After
        }
    }
}

/// A move a person proposes by dragging a node onto another. The application makes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TreeReorder {
    pub source: usize,
    pub target: usize,
    pub position: TreeReorderPosition,
}

/// Where a node stands in its tree.
#[derive(Clone, Copy)]
struct Place {
    parent: Option<usize>,
    level: usize,
    position: usize,
    siblings: usize,
}

impl Place {
    /// Each of `siblings` with its place.
    fn each(parent: Option<usize>, level: usize, siblings: &[TreeNode]) -> impl Iterator<Item = (Self, &TreeNode)> {
        let count = siblings.len();
        siblings
            .iter()
            .enumerate()
            .map(move |(index, node)| (Self { parent, level, position: index + 1, siblings: count }, node))
    }
}

struct VisibleNode {
    id: usize,
    place: Place,
    label: SharedString,
    detail: Option<SharedString>,
    expanded: Option<bool>,
}

type Allowed = Rc<dyn Fn(usize) -> bool>;
type Part = Rc<dyn Fn(usize, &Appearance, &mut Window, &mut App) -> AnyElement>;

/// The name under edit.
struct Rename {
    id: usize,
    label: SharedString,
    field: Entity<InputState>,
    _heard: Subscription,
}

/// A node held by the pointer: what a drop reads, and what follows the pointer.
#[derive(Clone)]
struct DraggedNode {
    tree: EntityId,
    id: usize,
    label: SharedString,
    appearance: Appearance,
    role: TextRole,
    grab: Point<Pixels>,
}

impl Render for DraggedNode {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let (p, s) = (a.palette(), a.spatial());
        let card = div()
            .px(s.inset_sm())
            .py(s.gap_sm())
            .rounded(a.radius())
            .border_1()
            .border_color(p.border.gpui())
            .bg(p.raised.gpui())
            .text_color(p.ink.gpui())
            .shadow(a.elevation_shadow(Elevation::Overlay))
            .child(a.text(self.role).child(self.label.clone()));
        // Beside the pointer, wherever the row was taken.
        div()
            .pl(self.grab.x + s.gap_md())
            .pt(self.grab.y + s.gap_md())
            .child(motion::surface_pop(card, "lift", a))
    }
}

/// A TreeView row height: `TwoXs` (a dense inspector such as JsonTree), `Xs` or `Sm`
/// (default) or `Md` on the row-height roles, or `Lg` or `Xl` at the heading's size. The shared
/// Spec owns the row's geometry.
pub type TreeViewSize = spec::Size;

/// The size of what stands where the rows would, as the web's `TREE_VIEW_PLACEHOLDER_SIZES`.
fn placeholder_size(size: TreeViewSize) -> FieldSize {
    match size {
        TreeViewSize::TwoXs | TreeViewSize::Xs => FieldSize::Xs,
        TreeViewSize::Sm => FieldSize::Sm,
        TreeViewSize::Md => FieldSize::Md,
        TreeViewSize::Lg => FieldSize::Lg,
        TreeViewSize::Xl => FieldSize::Xl,
    }
}

/// A virtualized tree with a single tab stop and keyboard navigation. The selection follows the
/// arrows, and a press on a branch opens or closes it.
///
/// What a branch shows as it opens, a node that joins and one that was dropped come in as new rows
/// do. A node that a filter gives back is simply there.
///
/// The callbacks run once the tree's own update is over, so they may change the tree.
pub struct TreeView {
    id: ElementId,
    label: SharedString,
    empty_label: SharedString,
    appearance: Appearance,
    nodes: Vec<TreeNode>,
    visible: Vec<VisibleNode>,
    expanded: HashSet<usize>,
    selected: Option<usize>,
    filter: String,
    search: (String, Option<Instant>),
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    size: TreeViewSize,
    request: Request,
    leading: Option<Part>,
    trailing: Option<Part>,
    renamable: Option<Allowed>,
    reorderable: Option<Allowed>,
    on_expanded_change: Option<Rc<dyn Fn(&HashSet<usize>, &mut Window, &mut App)>>,
    on_selected_change: Option<Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>>,
    on_rename: Option<Rc<dyn Fn(usize, SharedString, &mut Window, &mut App)>>,
    on_reorder: Option<Rc<dyn Fn(TreeReorder, &mut Window, &mut App)>>,
    rename: Option<Rename>,
    /// Where the node under the pointer would land.
    landing: Option<(usize, TreeReorderPosition)>,
    /// The node just dropped, and where it was.
    dropped: Option<(usize, Place)>,
    arrivals: Arrivals<usize>,
    /// Every node that was ever drawn. `None` until the first frame.
    known: Option<HashSet<usize>>,
}

impl TreeView {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        empty_label: impl Into<SharedString>,
        appearance: Appearance,
        nodes: Vec<TreeNode>,
        cx: &App,
    ) -> Self {
        let mut view = Self {
            id: id.into(),
            label: label.into(),
            empty_label: empty_label.into(),
            appearance,
            nodes,
            visible: Vec::new(),
            expanded: HashSet::new(),
            selected: None,
            filter: String::new(),
            search: Default::default(),
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            size: TreeViewSize::default(),
            request: Request::new("Could not load the tree."),
            leading: None,
            trailing: None,
            renamable: None,
            reorderable: None,
            on_expanded_change: None,
            on_selected_change: None,
            on_rename: None,
            on_reorder: None,
            rename: None,
            landing: None,
            dropped: None,
            arrivals: Arrivals::default(),
            known: None,
        };
        view.rebuild();
        view
    }

    pub fn initially_expand(mut self, ids: impl IntoIterator<Item = usize>) -> Self {
        self.expanded.extend(ids);
        self.rebuild();
        self
    }

    /// Sets the row height: `TwoXs`, `Xs`, `Sm` (default), `Md`, `Lg` or `Xl`.
    pub fn size(mut self, size: TreeViewSize) -> Self {
        self.size = size;
        self
    }

    /// The request behind the nodes: what stands in their place, or over the ones it keeps.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// The failure's words when the state names none. Defaults to "Could not load the tree.".
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    /// The retry control's words. Defaults to "Retry".
    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    /// Placeholder rows while the first load runs, one to twenty. Defaults to 5.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows.clamp(1, 20);
        self
    }

    /// Called when the person retries after a failed load.
    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }

    /// What stands before a node's name, such as the icon of its kind. It runs as the tree is
    /// drawn, so it must not read the tree.
    pub fn leading<E: IntoElement>(
        mut self,
        leading: impl Fn(usize, &Appearance, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.leading = Some(Rc::new(move |id, a, window, cx| leading(id, a, window, cx).into_any_element()));
        self
    }

    /// What stands after a node's name, such as a count. It runs as the tree is drawn, so it must
    /// not read the tree. Stop the mouse down of a control you put here, or its press is the
    /// row's too.
    pub fn trailing<E: IntoElement>(
        mut self,
        trailing: impl Fn(usize, &Appearance, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.trailing = Some(Rc::new(move |id, a, window, cx| trailing(id, a, window, cx).into_any_element()));
        self
    }

    /// Lets the person rename a node, with F2 or the control on its row. Enter or leaving the
    /// field keeps the name and Escape drops it. The application makes the change.
    pub fn on_rename(mut self, rename: impl Fn(usize, SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_rename = Some(Rc::new(rename));
        self
    }

    /// Narrows [`on_rename`](Self::on_rename) to some nodes.
    pub fn renamable(mut self, renamable: impl Fn(usize) -> bool + 'static) -> Self {
        self.renamable = Some(Rc::new(renamable));
        self
    }

    /// Lets the person drag a node before, after or into another. The application makes the move.
    pub fn on_reorder(mut self, reorder: impl Fn(TreeReorder, &mut Window, &mut App) + 'static) -> Self {
        self.on_reorder = Some(Rc::new(reorder));
        self
    }

    /// Narrows [`on_reorder`](Self::on_reorder) to some nodes: the ones that move and that take
    /// others beside them.
    pub fn reorderable(mut self, reorderable: impl Fn(usize) -> bool + 'static) -> Self {
        self.reorderable = Some(Rc::new(reorderable));
        self
    }

    /// Called with the open nodes after the person opens or closes one.
    pub fn on_expanded_change(mut self, change: impl Fn(&HashSet<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_expanded_change = Some(Rc::new(change));
        self
    }

    /// Called with the selected node after the person moves the selection.
    pub fn on_selected_change(mut self, change: impl Fn(Option<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }

    /// Changes the row height of a tree already on screen.
    pub fn set_size(&mut self, size: TreeViewSize, cx: &mut Context<Self>) {
        if self.size != size {
            self.size = size;
            cx.notify();
        }
    }

    /// Changes the request behind the nodes.
    pub fn set_state(&mut self, state: CollectionState, cx: &mut Context<Self>) {
        if self.request.state != state {
            self.request.state = state;
            cx.notify();
        }
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The ids of the nodes held open.
    pub fn expanded(&self) -> &HashSet<usize> {
        &self.expanded
    }

    /// Selects a node in an open branch and brings it into sight, or selects none.
    pub fn set_selected(&mut self, id: Option<usize>, cx: &mut Context<Self>) {
        if self.selected == id {
            return;
        }
        match id.and_then(|id| self.visible.iter().position(|row| row.id == id)) {
            Some(index) => self.select(index, cx),
            None => {
                self.selected = None;
                cx.notify();
            }
        }
    }

    /// Opens these nodes and closes the others.
    pub fn set_expanded(&mut self, ids: impl IntoIterator<Item = usize>, cx: &mut Context<Self>) {
        let ids: HashSet<usize> = ids.into_iter().collect();
        self.change(cx, |view| view.expanded = ids);
    }

    /// Follows the region the tree is drawn in.
    pub(super) fn set_appearance(&mut self, appearance: &Appearance) {
        self.appearance = appearance.clone();
    }

    /// The one height of every row.
    fn pitch(&self) -> Pixels {
        let row = spec::resolve(spec::Props { size: self.size }).row.resolve_min_height(&self.appearance);
        row.unwrap_or_default()
    }

    /// How tall every row is together, for a parent that fits the tree.
    pub(super) fn height(&self) -> Pixels {
        self.pitch() * self.visible.len() as f32
    }

    /// Changes the search terms, keeping paths to matching nodes visible.
    pub fn set_filter(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = text.trim().to_lowercase();
        if self.filter != text {
            self.filter = text;
            self.rebuild();
            self.remember();
            cx.notify();
        }
    }

    pub fn set_nodes(&mut self, nodes: Vec<TreeNode>, cx: &mut Context<Self>) {
        self.change(cx, |view| view.nodes = nodes);
    }

    /// Changes the nodes and the open branches at once, so a node that comes back open is still.
    pub(super) fn set_tree(&mut self, nodes: Vec<TreeNode>, expanded: HashSet<usize>, cx: &mut Context<Self>) {
        self.change(cx, |view| {
            view.nodes = nodes;
            view.expanded = expanded;
        });
    }

    fn rebuild(&mut self) {
        self.visible.clear();
        for (place, node) in Place::each(None, 0, &self.nodes) {
            collect(node, place, &self.expanded, &self.filter, !self.filter.is_empty(), &mut self.visible);
        }
        if self
            .selected
            .is_some_and(|id| !self.visible.iter().any(|row| row.id == id))
        {
            self.selected = None;
        }
    }

    /// Keeps the nodes now drawn among those that were.
    fn remember(&mut self) {
        if let Some(known) = &mut self.known {
            known.extend(self.visible.iter().map(|row| row.id));
        }
    }

    /// Changes the nodes or the open branches. In a tree that was drawn, what a branch shows as it
    /// opens, a node the tree never had and one dropped at a new place come in as new rows do. A
    /// node that a filter gives back is simply there: the web's `TreeArrivals`.
    fn change(&mut self, cx: &mut Context<Self>, act: impl FnOnce(&mut Self)) {
        // While a filter is on, every branch it shows is open.
        let filtered = !self.filter.is_empty();
        let before: HashMap<usize, bool> =
            self.visible.iter().map(|row| (row.id, filtered || self.expanded.contains(&row.id))).collect();
        act(self);
        self.rebuild();
        if let Some(known) = &self.known {
            let now = cx.background_executor().now();
            if !before.is_empty() {
                let mut here: HashSet<usize> = before.keys().copied().collect();
                for row in &self.visible {
                    if here.contains(&row.id) || !known.contains(&row.id) {
                        continue;
                    }
                    let opened = row
                        .place
                        .parent
                        .is_some_and(|parent| before.get(&parent).map_or(!here.contains(&parent), |open| !open));
                    if !opened {
                        here.insert(row.id);
                    }
                }
                self.arrivals.update_from(here, self.visible.iter().map(|row| row.id), now);
            }
            if let Some((id, from)) = self.dropped
                && self
                    .visible
                    .iter()
                    .any(|row| row.id == id && (row.place.parent, row.place.position) != (from.parent, from.position))
            {
                self.arrivals.land(id, now);
                self.dropped = None;
            }
        }
        self.remember();
        cx.notify();
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(row) = self.visible.get(index) {
            self.selected = Some(row.id);
            self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    /// [`Self::select`] by the person.
    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.selected;
        self.select(index, cx);
        if self.selected != before
            && let Some(change) = self.on_selected_change.clone()
        {
            let selected = self.selected;
            window.defer(cx, move |window, cx| change(selected, window, cx));
        }
    }

    fn toggle(&mut self, id: usize, expanded: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.filter.is_empty() {
            return;
        }
        self.change(cx, |view| {
            if expanded {
                view.expanded.remove(&id);
            } else {
                view.expanded.insert(id);
            }
        });
        if let Some(change) = self.on_expanded_change.clone() {
            let open = self.expanded.clone();
            window.defer(cx, move |window, cx| change(&open, window, cx));
        }
    }

    fn renames(&self, id: usize) -> bool {
        self.on_rename.is_some() && self.renamable.as_ref().is_none_or(|allowed| allowed(id))
    }

    fn moves(&self, id: usize) -> bool {
        self.on_reorder.is_some() && self.reorderable.as_ref().is_none_or(|allowed| allowed(id))
    }

    /// Puts a field with the name in the node's place.
    fn begin_rename(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.visible.iter().position(|row| row.id == id) else { return };
        if !self.renames(id) {
            return;
        }
        self.choose(index, window, cx);
        let label = self.visible[index].label.clone();
        let field = cx.new(|cx| InputState::new(window, cx));
        field.update(cx, |field, cx| {
            field.set_value(label.clone(), window, cx);
            field.focus(window, cx);
            field.select_all(window, cx);
        });
        let heard = cx.subscribe_in(&field, window, |view, _, event: &InputEvent, window, cx| match event {
            InputEvent::PressEnter { .. } => view.finish_rename(true, true, window, cx),
            InputEvent::Blur => view.finish_rename(true, false, window, cx),
            _ => {}
        });
        self.rename = Some(Rename { id, label, field, _heard: heard });
        cx.notify();
    }

    /// Ends a rename. The focus goes back to the tree only from a key: a press elsewhere has
    /// taken it.
    fn finish_rename(&mut self, keep: bool, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rename) = self.rename.take() else { return };
        let written = rename.field.read(cx).value();
        let name = written.trim();
        if back {
            self.focus.focus(window, cx);
        }
        if keep
            && !name.is_empty()
            && name != rename.label.as_str()
            && let Some(report) = self.on_rename.clone()
        {
            let (id, name) = (rename.id, SharedString::from(name.to_owned()));
            window.defer(cx, move |window, cx| report(id, name, window, cx));
        }
        cx.notify();
    }

    /// Whether `source` may land beside or in `target`: another node, outside its own branch.
    fn takes(&self, source: usize, target: usize) -> bool {
        let parent = |id: usize| self.visible.iter().find(|row| row.id == id).and_then(|row| row.place.parent);
        source != target
            && self.moves(target)
            && !std::iter::successors(parent(target), |&id| parent(id)).any(|above| above == source)
    }

    /// Follows a dragged node over the rows, which share one height.
    fn aim(&mut self, event: &DragMoveEvent<DraggedNode>, _: &mut Window, cx: &mut Context<Self>) {
        let (tree, source) = {
            let dragged = event.drag(cx);
            (dragged.tree, dragged.id)
        };
        if tree != cx.entity_id() {
            return;
        }
        let (at, pitch) = (event.event.position, self.pitch());
        let over = (event.bounds.contains(&at) && pitch > px(0.)).then(|| {
            let down = at.y - event.bounds.origin.y - self.scroll.0.borrow().base_handle.offset().y;
            let index = (down / pitch).floor().max(0.) as usize;
            (index, down - pitch * index as f32)
        });
        let landing = over.and_then(|(index, offset)| {
            let row = self.visible.get(index)?;
            self.takes(source, row.id)
                .then(|| (row.id, TreeReorderPosition::at(offset, pitch, row.expanded.is_some())))
        });
        if self.landing != landing {
            self.landing = landing;
            cx.notify();
        }
    }

    fn land(&mut self, dragged: &DraggedNode, window: &mut Window, cx: &mut Context<Self>) {
        let Some((target, position)) = self.landing.take() else { return };
        cx.notify();
        if dragged.tree != cx.entity_id() {
            return;
        }
        self.dropped = self.visible.iter().find(|row| row.id == dragged.id).map(|row| (row.id, row.place));
        if let Some(report) = self.on_reorder.clone() {
            let reorder = TreeReorder { source: dragged.id, target, position };
            window.defer(cx, move |window, cx| report(reorder, window, cx));
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // A field or a control in a row keeps its own keys.
        if self.visible.is_empty() || !self.focus.is_focused(window) {
            return;
        }
        let current = self
            .visible
            .iter()
            .position(|row| Some(row.id) == self.selected);
        let index = current.unwrap_or(0);
        let row = &self.visible[index];
        let (id, parent, expanded) = (row.id, row.place.parent, row.expanded);
        let last = self.visible.len() - 1;
        let target = match event.keystroke.key.as_str() {
            "down" => Some(current.map_or(0, |index| (index + 1).min(last))),
            "up" => Some(current.map_or(last, |index| index.saturating_sub(1))),
            "home" => Some(0),
            "end" => Some(last),
            "right" if expanded == Some(false) => {
                self.toggle(id, false, window, cx);
                Some(index)
            }
            "right" if expanded == Some(true) => Some((index + 1).min(last)),
            "left" if expanded == Some(true) && self.filter.is_empty() => {
                self.toggle(id, true, window, cx);
                Some(index)
            }
            "left" => parent.and_then(|parent| self.visible.iter().position(|row| row.id == parent)),
            "enter" | "space" => {
                if let Some(expanded) = expanded {
                    self.toggle(id, expanded, window, cx);
                }
                Some(index)
            }
            "right" => None,
            "f2" if current.is_some() && self.renames(id) => {
                self.begin_rename(id, window, cx);
                None
            }
            _ => {
                let Some(text) = &event.keystroke.key_char else {
                    return;
                };
                let mods = event.keystroke.modifiers;
                if mods.control || mods.alt || mods.platform || text.trim().is_empty() {
                    return;
                }
                let now = Instant::now();
                if self
                    .search
                    .1
                    .is_none_or(|then| now.duration_since(then) > Duration::from_millis(650))
                {
                    self.search.0.clear();
                }
                let first = self.search.0.is_empty();
                self.search.0.push_str(&text.to_lowercase());
                self.search.1 = Some(now);
                let start = current.map_or(0, |index| index + usize::from(first));
                (0..=last)
                    .map(|offset| (start + offset) % self.visible.len())
                    .find(|&index| {
                        self.visible[index]
                            .label
                            .to_lowercase()
                            .starts_with(&self.search.0)
                    })
            }
        };
        if let Some(target) = target {
            self.choose(target, window, cx);
        }
        cx.stop_propagation();
    }

    /// The field in the place of a name, in the row's own type and never taller than the row.
    fn editor(&self, rename: &Rename, role: TextRole, line: Pixels, cx: &mut Context<Self>) -> Block {
        let a = &self.appearance;
        let height = (line + px(2.)).min(self.pitch());
        let field = KitInput::new(&rename.field)
            .id("field")
            .aria_label(format!("Edit name for {}", rename.label))
            .appearance(false)
            .with_size(Size::Size(height - px(2.)))
            .text_size(a.text_size(role))
            .line_height(line)
            .px(a.spatial().inset_sm())
            .py_0();
        div()
            .id("editor")
            .test_support()
            .min_w_0()
            .flex_1()
            .h(height)
            .overflow_hidden()
            .rounded(a.radius())
            .border_1()
            .border_color(a.workspace_colors().focus.gpui())
            .bg(a.palette().canvas.gpui())
            // The field's own presses never reach the row.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    view.finish_rename(false, true, window, cx);
                }
            }))
            .child(field)
    }

    /// One row, or one still on its way in.
    fn row(
        &self,
        index: usize,
        focused: bool,
        arrived: Option<ArrivalFrame>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Block {
        let a = &self.appearance;
        let (p, s) = (a.palette(), a.spatial());
        let slots = spec::resolve(spec::Props { size: self.size });
        let role = slots.row.resolve_role(a).unwrap_or(TextRole::Body);
        let glyph = a.text_size(role);
        let line = slots.row.resolve_line_height(a).unwrap_or_else(|| a.text_line_height(role));
        // A line centred on a half pixel lands where Chrome draws it.
        let inset = slots.row.resolve_min_height(a).map(|height| a.centred_inset(height, line));
        let row = &self.visible[index];
        let (id, expanded, place) = (row.id, row.expanded, row.place);
        let active = self.selected == Some(id);
        let indent = s.inset_sm() + s.inset_md() * place.level as f32;
        let muted = p.muted.gpui();
        let rename = self.rename.as_ref().filter(|rename| rename.id == id);
        let chevron = expanded.map(|open| Chevron::new(a, ("twisty", id), open, Turn::Quarter, glyph));
        let part = |draw: &Option<Part>, window: &mut Window, cx: &mut Context<Self>| {
            let draw = draw.as_ref().filter(|_| rename.is_none())?;
            Some(div().flex().flex_none().items_center().child(draw(id, a, window, cx)))
        };
        let leading = part(&self.leading, window, cx);
        let trailing = part(&self.trailing, window, cx);
        let name = match rename {
            Some(rename) => self.editor(rename, role, line, cx).into_any_element(),
            // The label reads in the row's own role, as on the web.
            None => div().min_w_0().flex_1().truncate().child(row.label.clone()).into_any_element(),
        };
        let edit = (rename.is_none() && self.renames(id)).then(|| {
            let tree = cx.entity().downgrade();
            let control = quiet(a, ("rename", id), format!("Rename {}", row.label), None, move |window, cx| {
                tree.update(cx, |view, cx| view.begin_rename(id, window, cx)).ok();
            });
            // The press is the control's own, and Tab reaches only the selected row's.
            div()
                .flex_none()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(control.tab_stop(active).px(s.gap_sm()).rounded(a.radius()).child("Rename"))
        });
        let landing = self.landing.filter(|&(over, _)| over == id).map(|(_, position)| {
            let (mark, ink) = (div().id("drop").test_support().absolute().right_0(), p.primary.gpui());
            match position {
                TreeReorderPosition::Before => mark.top_0().left(indent).h(px(2.)).bg(ink),
                TreeReorderPosition::After => mark.bottom_0().left(indent).h(px(2.)).bg(ink),
                TreeReorderPosition::Inside => {
                    mark.top_0().bottom_0().left_0().rounded(a.radius()).border_2().border_color(ink)
                }
            }
        });
        let dragged = (rename.is_none() && self.moves(id)).then(|| DraggedNode {
            tree: cx.entity_id(),
            id,
            label: row.label.clone(),
            appearance: a.clone(),
            role,
            grab: point(px(0.), px(0.)),
        });
        // The Spec owns the row: flex, centred, on its row-height role, so uniform_list measures
        // that pitch.
        let drawn = slots
            .row
            .apply(div(), a)
            .id(("tree-node", id))
            .test_support()
            .role(Role::TreeItem)
            .aria_label(row.label.clone())
            .aria_level(place.level + 1)
            .aria_selected(active)
            .when(self.filter.is_empty(), |node| {
                node.aria_position_in_set(place.position).aria_size_of_set(place.siblings)
            })
            .when_some(row.detail.clone(), |node, detail| node.aria_description(detail))
            .when_some(expanded, |node, expanded| node.aria_expanded(expanded))
            .when(active, |node| {
                node.aria_active_descendant()
                    .bg(p.selected.gpui())
                    .font_weight(FontWeight::MEDIUM)
            })
            .when(active && focused, |node| {
                node.border_l_2()
                    .border_color(a.workspace_colors().focus.gpui())
            })
            .hover(|style| style.bg(p.hover.gpui()))
            .cursor_pointer()
            .relative()
            .overflow_hidden()
            .w_full()
            .pl(indent)
            .when_some(inset, |node, inset| node.pt(inset))
            .when_some(dragged, |node, dragged| {
                node.on_drag(dragged, |dragged, grab, _, cx| cx.new(|_| DraggedNode { grab, ..dragged.clone() }))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .cursor_grab()
                            .text_color(muted)
                            .child(IconName::GripVertical.render(glyph)),
                    )
            })
            // The web's twisty: a chevron one em of the row's type wide, in muted ink.
            .child(div().w(glyph).flex().flex_none().text_color(muted).children(chevron))
            .children(leading)
            .child(name)
            .when_some(row.detail.clone().filter(|_| rename.is_none()), |node, detail| {
                node.child(
                    a.text(TextRole::Caption)
                        .flex_none()
                        .max_w(relative(0.55))
                        .truncate()
                        .text_color(muted)
                        .child(detail),
                )
            })
            .children(trailing)
            .children(edit)
            .children(landing)
            .on_click(cx.listener(move |view, _, window, cx| {
                view.focus.focus(window, cx);
                view.choose(index, window, cx);
                if let Some(expanded) = expanded {
                    view.toggle(id, expanded, window, cx);
                }
            }));
        arriving(drawn, arrived)
    }
}

fn collect(
    node: &TreeNode,
    place: Place,
    expanded: &HashSet<usize>,
    filter: &str,
    searching: bool,
    rows: &mut Vec<VisibleNode>,
) {
    let index = rows.len();
    let matches = filter.is_empty()
        || node.label.to_lowercase().contains(filter)
        || node
            .detail
            .as_ref()
            .is_some_and(|detail| detail.to_lowercase().contains(filter));
    let open = searching || expanded.contains(&node.id);
    rows.push(VisibleNode {
        id: node.id,
        place,
        label: node.label.clone(),
        detail: node.detail.clone(),
        expanded: (!node.children.is_empty()).then_some(open),
    });
    if open {
        for (place, child) in Place::each(Some(node.id), place.level + 1, &node.children) {
            collect(child, place, expanded, if matches { "" } else { filter }, searching, rows);
        }
    }
    if rows.len() == index + 1 && !matches {
        rows.pop();
    } else if !filter.is_empty() && rows.len() == index + 1 && !node.children.is_empty() {
        rows[index].expanded = None;
    }
}

impl Render for TreeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The tree keeps its look between frames, and the platform's reduced motion may change.
        self.appearance = self.appearance.for_app(cx);
        if self.known.is_none() {
            self.known = Some(self.visible.iter().map(|row| row.id).collect());
        }
        // A drag that ended somewhere else leaves no mark.
        if !cx.has_active_drag() {
            self.landing = None;
        }
        self.request.size = placeholder_size(self.size);
        let a = &self.appearance;
        let count = self.nodes.len();
        let root = div().id(self.id.clone()).test_support().size_full().min_h_0();
        let empty: SharedString =
            if self.empty_label.is_empty() { "No items".into() } else { self.empty_label.clone() };
        if let Some(placeholder) = self.request.placeholder(a, &self.id, empty, count) {
            return root.child(placeholder).into_any_element();
        }
        let rows = self.visible.len();
        let focused = self.focus.is_focused(window);
        let coming = self.arrivals.frames(a, cx.background_executor().now());
        if !coming.is_empty() {
            window.request_animation_frame();
        }
        let failure = self.request.stale(a, &self.id, count);
        let refreshing = self.request.refreshing(count).then(|| div().flex().child(self.request.loading(a, &self.id)));
        let nothing = (rows == 0)
            .then(|| a.text(TextRole::Caption).p(a.spatial().inset_md()).child(self.empty_label.clone()));
        let draw = cx.processor(move |view: &mut Self, range: std::ops::Range<usize>, window, cx| {
            let rows = range.map(|index| {
                let arrived = coming.get(&view.visible[index].id).copied();
                view.row(index, focused, arrived, window, cx)
            });
            rows.collect::<Vec<_>>()
        });
        let list = (rows > 0).then(|| {
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .on_drag_move::<DraggedNode>(cx.listener(Self::aim))
                .on_drop::<DraggedNode>(cx.listener(Self::land))
                .child(uniform_list("nodes", rows, draw).size_full().track_scroll(&self.scroll))
        });
        root.role(Role::Tree)
            .aria_label(self.label.clone())
            .track_focus(&self.focus.clone().tab_index(0).tab_stop(true))
            .on_key_down(cx.listener(Self::key))
            .flex()
            .flex_col()
            .children(failure)
            .children(refreshing)
            .children(nothing)
            .children(list)
            .into_any_element()
    }
}
