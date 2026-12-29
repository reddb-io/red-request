//! KeyValueExplorer: the web's `key-value-explorer.ts`: slash-separated keys as a tree, and
//! the value of the one that is selected.
use super::explorer::{Frame, clear, input};
use super::{TreeNode, TreeView};
use crate::Appearance;
use crate::base::{Button, FieldSize, Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

/// A key, whose parts are separated by `/`, and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct KvEntry {
    key: SharedString,
    value: Value,
}

impl KvEntry {
    pub fn new(key: impl Into<SharedString>, value: impl Into<Value>) -> Self {
        Self { key: key.into(), value: value.into() }
    }

    fn parts(&self) -> impl Iterator<Item = &str> {
        self.key.split('/').filter(|part| !part.is_empty())
    }

    /// The key's place in the tree, whatever extra slashes it is written with.
    fn path(&self) -> String {
        self.parts().fold(String::new(), |path, part| format!("{path}/{part}"))
    }
}

/// A value on one line, or a text as it is.
fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

#[derive(Default)]
struct Branch<'a>(BTreeMap<&'a str, Branch<'a>>);

/// The keys kept as a tree between frames. A node keeps its number while the keys change,
/// so the selection and the open branches outlive a new prefix.
struct Keys {
    tree: Entity<TreeView>,
    paths: Vec<String>,
    ids: HashMap<String, usize>,
    shown: Vec<SharedString>,
    /// The branches this opened. Different from the tree's, the person has chosen.
    opened: HashSet<usize>,
}

impl Keys {
    fn nodes(&mut self, branch: &Branch, parent: &str, open: &mut HashSet<usize>) -> Vec<TreeNode> {
        let nodes = branch.0.iter().map(|(name, branch)| {
            let path = format!("{parent}/{name}");
            let id = *self.ids.entry(path.clone()).or_insert_with(|| {
                self.paths.push(path.clone());
                self.paths.len() - 1
            });
            open.insert(id);
            TreeNode::new(id, name.to_string()).children(self.nodes(branch, &path, open))
        });
        nodes.collect()
    }

    fn show(&mut self, entries: &[&KvEntry], cx: &mut App) {
        if self.shown.iter().eq(entries.iter().map(|entry| &entry.key)) {
            return;
        }
        self.shown = entries.iter().map(|entry| entry.key.clone()).collect();
        let mut top = Branch::default();
        for entry in entries {
            entry.parts().fold(&mut top, |branch, part| branch.0.entry(part).or_default());
        }
        let mut open = HashSet::new();
        let nodes = self.nodes(&top, "", &mut open);
        let follows = *self.tree.read(cx).expanded() == self.opened;
        self.tree.update(cx, |tree, cx| {
            let expanded = if follows { open.clone() } else { tree.expanded().clone() };
            tree.set_tree(nodes, expanded, cx);
        });
        self.opened = open;
    }
}

/// The keys under `prefix` as nested objects. A key that holds a value and has keys under
/// it keeps the value as `$value`.
fn nested(entries: &[&KvEntry], prefix: &str) -> Value {
    #[derive(Default)]
    struct Node<'a> {
        order: Vec<&'a str>,
        children: HashMap<&'a str, Node<'a>>,
        value: Option<&'a Value>,
    }
    fn emit(node: &Node, top: bool) -> Value {
        if let (Some(value), true, false) = (node.value, node.order.is_empty(), top) {
            return value.clone();
        }
        let mut out: Map<String, Value> =
            node.order.iter().map(|name| ((*name).to_owned(), emit(&node.children[name], false))).collect();
        if let Some(value) = node.value {
            let mut key = String::from("$value");
            while out.contains_key(&key) {
                key.insert(0, '$');
            }
            out.insert(key, value.clone());
        }
        Value::Object(out)
    }
    let mut top = Node::default();
    for entry in entries {
        let mut node = &mut top;
        for part in entry.key[prefix.len()..].split('/').filter(|part| !part.is_empty()) {
            if !node.children.contains_key(part) {
                node.order.push(part);
            }
            node = node.children.entry(part).or_default();
        }
        node.value = Some(&entry.value);
    }
    emit(&top, true)
}

/// Keys and their values: a tree to pick from, or everything as JSON.
#[derive(IntoElement)]
pub struct KeyValueExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    entries: Rc<[KvEntry]>,
    context: Option<SharedString>,
    empty_label: SharedString,
    size: FieldSize,
}

impl KeyValueExplorer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entries: impl Into<Rc<[KvEntry]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            entries: entries.into(),
            context: None,
            empty_label: "No keys to inspect.".into(),
            size: FieldSize::default(),
        }
    }

    /// The bars, the rows, the detail and every control inside, together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Where the keys come from, beside their count.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// What to say when there is no key.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }
}

impl RenderOnce for KeyValueExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = Frame::new(&self.appearance.for_app(cx), self.size);
        let a = &frame.a;
        let id = self.id;
        let json = window.use_keyed_state((id.clone(), "json"), cx, |_, _| false);
        let is_json = *json.read(cx);
        let query = input(&id, window, cx);
        let typed = query.read(cx).value();
        let prefix = typed.trim().to_owned();
        let found: Vec<&KvEntry> = self.entries.iter().filter(|entry| entry.key.starts_with(&prefix)).collect();
        let modes = [("Tree", false), ("JSON", true)].map(|(label, choice)| {
            let json = json.clone();
            frame.command((id.clone(), label), label, Some(is_json == choice), move |_, cx| {
                json.update(cx, |json, cx| {
                    *json = choice;
                    cx.notify();
                })
            })
        });
        let count = format!("{} of {} keys", found.len(), self.entries.len());
        let bar = frame
            .toolbar()
            .children(modes)
            .child(frame.labelled(
                "Key prefix",
                frame.input_width(),
                Input::new(a, (id.clone(), "prefix"), &query, "Key prefix"),
            ))
            .when(!typed.is_empty(), |bar| {
                let clear = clear(&query);
                bar.child(Button::new(a, (id.clone(), "clear"), "Clear prefix").on_click(move |_, window, cx| clear(window, cx)))
            })
            .child(match &self.context {
                Some(context) => format!("{count} · {context}"),
                None => count,
            });
        let view = frame.root(id.clone(), self.label).child(bar);
        if self.entries.is_empty() {
            return view.child(frame.message(self.empty_label));
        }
        if found.is_empty() {
            return view.child(frame.message("No keys match prefix."));
        }
        if is_json {
            let text = serde_json::to_string_pretty(&nested(&found, &prefix)).unwrap_or_default();
            return view.child(frame.raw(&id, text));
        }

        let keys = window.use_keyed_state((id.clone(), "keys"), cx, |_, cx| {
            let tree = cx.new(|cx| TreeView::new((id.clone(), "tree"), "Keys", "", a.clone(), Vec::new(), cx));
            Keys { tree, paths: Vec::new(), ids: HashMap::new(), shown: Vec::new(), opened: HashSet::new() }
        });
        let tree = keys.update(cx, |keys, cx| {
            keys.show(&found, cx);
            keys.tree.clone()
        });
        tree.update(cx, |tree, cx| {
            tree.set_appearance(a);
            tree.set_size(frame.tree(), cx);
        });
        let height = tree.read(cx).height();
        let path = tree.read(cx).selected().and_then(|id| keys.read(cx).paths.get(id).cloned());
        // Two keys that differ only in their slashes share a place; the later one stays.
        let active = path.and_then(|path| found.iter().rev().find(|entry| entry.path() == path));
        let list = div()
            .id((id.clone(), "keys"))
            .test_support()
            .role(Role::Region)
            .aria_label("Keys")
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().w_full().h(height).min_h_0().child(tree));
        let turned = frame.turned(&id, active.map_or("", |entry| entry.key.as_str()), window, cx);
        let body = frame.detail(&id, "Value", turned).map(|body| match active {
            Some(entry) => body.child(entry.key.clone()).child(frame.value(value_text(&entry.value))),
            None => body.child("Select a key to inspect its value."),
        });
        view.child(frame.split(&id, list, body, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keys_nest_and_a_key_with_keys_under_it_keeps_its_value() {
        let entries = [
            KvEntry::new("app/theme", "dark"),
            KvEntry::new("app/theme/density", "compact"),
            KvEntry::new("//app//$value/", 1),
            KvEntry::new("limits", json!({"rows": 500})),
        ];
        let all: Vec<&KvEntry> = entries.iter().collect();
        assert_eq!(
            nested(&all, ""),
            json!({"app": {"theme": {"density": "compact", "$value": "dark"}, "$value": 1}, "limits": {"rows": 500}})
        );
        assert_eq!(nested(&all[..2], "app/theme"), json!({"density": "compact", "$value": "dark"}));
        assert_eq!(entries[2].path(), "/app/$value");
        assert_eq!(value_text(&json!({"rows": 500})), r#"{"rows":500}"#);
        assert_eq!(value_text(&Value::Null), "null");
    }
}
