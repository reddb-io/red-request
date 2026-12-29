use super::{TreeNode, TreeView, TreeViewSize};
use crate::{Appearance, specs::json_tree as spec};
use gpui_kit::{
    App, AppContext, Context, ElementId, Entity, EventEmitter, InteractiveElement, IntoElement,
    ParentElement, SharedString, Styled, Subscription, Window, div,
};
use serde_json::Value;
use std::{collections::BTreeSet, error::Error, fmt, sync::Arc};

const MAX_DEPTH: usize = 128;
const MAX_NODES: usize = 10_000;
const PREVIEW_CHARS: usize = 160;

#[derive(Debug, PartialEq, Eq)]
pub enum JsonTreeError {
    DepthLimit,
    NodeLimit,
}

impl fmt::Display for JsonTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DepthLimit => write!(f, "JSON tree exceeds {MAX_DEPTH} levels"),
            Self::NodeLimit => write!(f, "JSON tree exceeds {MAX_NODES} nodes"),
        }
    }
}

impl Error for JsonTreeError {}

/// What a [`JsonTree`] reports as the reader moves through it, like Web
/// `onselectedchange` and `onexpandedchange`. Paths use the web's dotted form:
/// `nested.items.0`, or `$` for a scalar root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsonTreeEvent {
    /// The selected node's dotted path.
    SelectedChange(SharedString),
    /// The dotted paths of the nodes held open, in document order.
    ExpandedChange(Vec<SharedString>),
}

/// A JsonTree's five sizes, each relative to Density (`json-tree.spec.json`): the height of
/// its TreeView rows. `Xs` (default) is the dense `TwoXs` inspector row, `Sm` the `Xs` row,
/// `Md` the `Sm` row, `Lg` the `Md` row and `Xl` the `Lg` row, at the heading's size.
pub type JsonTreeSize = spec::Size;

/// The TreeView row each JsonTree size draws, as the web's `JSON_TREE_ROW_SIZE`.
pub(super) fn row_size(size: JsonTreeSize) -> TreeViewSize {
    match size {
        JsonTreeSize::Xs => TreeViewSize::TwoXs,
        JsonTreeSize::Sm => TreeViewSize::Xs,
        JsonTreeSize::Md => TreeViewSize::Sm,
        JsonTreeSize::Lg => TreeViewSize::Md,
        JsonTreeSize::Xl => TreeViewSize::Lg,
    }
}

/// A read-only JSON inspector built on the shared keyboard TreeView, drawn as the
/// web draws it: an object's or array's entries are the top-level rows, a value
/// reads `key: value` on its row, and the tree starts collapsed.
pub struct JsonTree {
    id: ElementId,
    appearance: Appearance,
    size: JsonTreeSize,
    tree: Entity<TreeView>,
    pointers: Vec<SharedString>,
    paths: Vec<SharedString>,
    selected: Option<usize>,
    expanded: BTreeSet<usize>,
    _observer: Subscription,
}

impl EventEmitter<JsonTreeEvent> for JsonTree {}

impl JsonTree {
    pub fn create(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        appearance: Appearance,
        value: &Value,
        cx: &mut App,
    ) -> Result<Entity<Self>, JsonTreeError> {
        let mut pointers = Vec::new();
        let roots = build_roots(value, &mut pointers)?;
        let paths = pointers.iter().map(|pointer| dotted_path(pointer)).collect();
        let id = id.into();
        let tree_id = ElementId::NamedChild(Arc::new(id.clone()), "nodes".into());
        Ok(cx.new(|cx| {
            let tree = cx.new(|cx| {
                TreeView::new(tree_id, label, "", appearance.clone(), roots, cx)
                    .size(row_size(JsonTreeSize::default()))
            });
            let observer = cx.observe(&tree, |this: &mut Self, tree, cx| {
                let (selected, expanded) = {
                    let tree = tree.read(cx);
                    (tree.selected(), tree.expanded().iter().copied().collect::<BTreeSet<_>>())
                };
                if selected != this.selected {
                    this.selected = selected;
                    if let Some(path) = selected.and_then(|id| this.paths.get(id)) {
                        cx.emit(JsonTreeEvent::SelectedChange(path.clone()));
                    }
                }
                if expanded != this.expanded {
                    this.expanded = expanded;
                    cx.emit(JsonTreeEvent::ExpandedChange(this.expanded()));
                }
                cx.notify();
            });
            Self {
                id,
                appearance,
                size: JsonTreeSize::default(),
                tree,
                pointers,
                paths,
                selected: None,
                expanded: BTreeSet::new(),
                _observer: observer,
            }
        }))
    }

    /// The rows' height, relative to Density. Defaults to `Xs`, the dense inspector row.
    pub fn size(&self) -> JsonTreeSize {
        self.size
    }

    /// Sets the rows' height: `Xs` (default), `Sm`, `Md`, `Lg` or `Xl`.
    pub fn set_size(&mut self, size: JsonTreeSize, cx: &mut Context<Self>) {
        self.size = size;
        self.tree.update(cx, |tree, cx| tree.set_size(row_size(size), cx));
        cx.notify();
    }

    /// The selected JSON Pointer. A scalar root is the empty pointer.
    pub fn selected_pointer(&self, cx: &App) -> Option<&str> {
        Some(self.pointers.get(self.tree.read(cx).selected()?)?.as_str())
    }

    /// The selected node's dotted path, as Web `selected` names it.
    pub fn selected(&self, cx: &App) -> Option<&str> {
        Some(self.paths.get(self.tree.read(cx).selected()?)?.as_str())
    }

    /// The dotted paths of the nodes held open, as Web `expanded` lists them.
    pub fn expanded(&self) -> Vec<SharedString> {
        self.expanded
            .iter()
            .filter_map(|&id| self.paths.get(id).cloned())
            .collect()
    }
}

impl gpui_kit::Render for JsonTree {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        spec::resolve(spec::Props { size: self.size })
            .root
            .apply(div(), &self.appearance)
            .id(self.id.clone())
            .size_full()
            .min_h_0()
            .overflow_hidden()
            .child(self.tree.clone())
    }
}

/// The tree's top-level rows, as the web's `buildJsonTree` makes them: an object's
/// or array's entries, or one `$` row for a scalar.
fn build_roots(value: &Value, pointers: &mut Vec<SharedString>) -> Result<Vec<TreeNode>, JsonTreeError> {
    match value {
        Value::Object(entries) => entries
            .iter()
            .map(|(key, value)| build_node(key.clone().into(), child_pointer("", key), value, 1, pointers))
            .collect(),
        Value::Array(entries) => entries
            .iter()
            .enumerate()
            .map(|(index, value)| build_node(index.to_string().into(), format!("/{index}"), value, 1, pointers))
            .collect(),
        _ => Ok(vec![build_node("$".into(), String::new(), value, 0, pointers)?]),
    }
}

/// A text as JSON writes it, cut where a row could not show more.
pub(super) fn preview(text: &str) -> String {
    let mut chars = text.chars();
    let start: String = chars.by_ref().take(PREVIEW_CHARS).collect();
    let mut display = Value::String(start).to_string();
    if chars.next().is_some() {
        display.insert(display.len() - 1, '…');
    }
    display
}

fn child_pointer(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}

fn build_node(
    key: SharedString,
    pointer: String,
    value: &Value,
    depth: usize,
    pointers: &mut Vec<SharedString>,
) -> Result<TreeNode, JsonTreeError> {
    if depth > MAX_DEPTH {
        return Err(JsonTreeError::DepthLimit);
    }
    let id = pointers.len();
    if id >= MAX_NODES {
        return Err(JsonTreeError::NodeLimit);
    }
    pointers.push(pointer.clone().into());
    Ok(match value {
        Value::Object(entries) => {
            let children = entries
                .iter()
                .map(|(key, value)| {
                    build_node(key.clone().into(), child_pointer(&pointer, key), value, depth + 1, pointers)
                })
                .collect::<Result<Vec<_>, _>>()?;
            TreeNode::new(id, key).children(children)
        }
        Value::Array(entries) => {
            let children = entries
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    build_node(index.to_string().into(), format!("{pointer}/{index}"), value, depth + 1, pointers)
                })
                .collect::<Result<Vec<_>, _>>()?;
            TreeNode::new(id, key).children(children)
        }
        // A value reads on its row as the web writes it: `key: <JSON>`.
        Value::String(text) => TreeNode::new(id, format!("{key}: {}", preview(text))),
        _ => TreeNode::new(id, format!("{key}: {value}")),
    })
}

/// The web's dotted path for a JSON Pointer: segments joined by `.`, `$` for the root.
fn dotted_path(pointer: &str) -> SharedString {
    if pointer.is_empty() {
        return "$".into();
    }
    pointer
        .split('/')
        .skip(1)
        .map(|segment| segment.replace("~1", "/").replace("~0", "~"))
        .collect::<Vec<_>>()
        .join(".")
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_read_as_the_web_writes_them_and_keep_their_pointers() {
        let value = serde_json::json!({ "a/~.b": [true, null] });
        let mut pointers = Vec::new();
        let roots = build_roots(&value, &mut pointers).unwrap();
        // The object's entries are the top-level rows; a value reads `key: value`.
        assert_eq!(roots[0].label.as_ref(), "a/~.b");
        assert_eq!(roots[0].children[1].label.as_ref(), "1: null");
        assert_eq!(
            pointers
                .iter()
                .map(SharedString::as_str)
                .collect::<Vec<_>>(),
            ["/a~1~0.b", "/a~1~0.b/0", "/a~1~0.b/1"]
        );
        // Events name nodes the way the web does: dotted, unescaped, `$` for a scalar root.
        assert_eq!(dotted_path("/a~1~0.b/1").as_ref(), "a/~.b.1");
        let scalar = build_roots(&serde_json::json!(3), &mut Vec::new()).unwrap();
        assert_eq!(scalar[0].label.as_ref(), "$: 3");
        assert_eq!(dotted_path("").as_ref(), "$");
    }
}
