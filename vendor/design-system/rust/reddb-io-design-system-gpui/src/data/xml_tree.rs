//! XmlTree: the web's `buildXmlTree` (`viewer-tree.ts`) over the shared TreeView.
use super::json_tree::{preview, row_size};
use super::{TreeNode, TreeView, TreeViewSize};
use crate::base::{FieldSize, spec_sizes::field_step};
use crate::{
    Appearance,
    specs::{json_tree, xml_tree as spec},
};
use gpui_kit::{
    App, AppContext, Context, ElementId, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, Subscription, Window, div,
};
use std::{collections::BTreeSet, collections::HashMap, error::Error, fmt, sync::Arc};

const MAX_DEPTH: usize = 128;
const MAX_NODES: usize = 10_000;

/// Why an XML source has no tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XmlTreeError {
    /// The source is not well formed: what is wrong with it.
    Syntax(String),
    DepthLimit,
    NodeLimit,
}

impl fmt::Display for XmlTreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(reason) => f.write_str(reason),
            Self::DepthLimit => write!(f, "XML tree exceeds {MAX_DEPTH} levels"),
            Self::NodeLimit => write!(f, "XML tree exceeds {MAX_NODES} nodes"),
        }
    }
}

impl Error for XmlTreeError {}

/// What an [`XmlTree`] reports as the reader moves through it, like Web `onselectedchange`
/// and `onexpandedchange`. Paths use the web's dotted form: `order.item.0.@sku`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XmlTreeEvent {
    /// The selected node's dotted path.
    SelectedChange(SharedString),
    /// The dotted paths of the nodes held open, in document order.
    ExpandedChange(Vec<SharedString>),
}

/// The TreeView row each size draws: the one a JsonTree of that size does.
fn step(size: FieldSize) -> TreeViewSize {
    row_size(field_step!(json_tree, size))
}

/// A read-only XML inspector on the shared keyboard TreeView: an element's attributes, its
/// elements and its text are the rows under it. It starts collapsed and fills its parent.
pub struct XmlTree {
    id: ElementId,
    appearance: Appearance,
    size: FieldSize,
    tree: Entity<TreeView>,
    paths: Vec<SharedString>,
    selected: Option<usize>,
    expanded: BTreeSet<usize>,
    _observer: Subscription,
}

impl EventEmitter<XmlTreeEvent> for XmlTree {}

impl XmlTree {
    /// Reads `value`, which needs one root element, into a tree named `label`.
    pub fn create(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        appearance: Appearance,
        value: &str,
        cx: &mut App,
    ) -> Result<Entity<Self>, XmlTreeError> {
        let mut paths = Vec::new();
        let roots = nodes(std::slice::from_ref(&parse(value)?), "", 1, &mut paths)?;
        let id = id.into();
        let tree_id = ElementId::NamedChild(Arc::new(id.clone()), "nodes".into());
        Ok(cx.new(|cx| {
            let tree = cx.new(|cx| TreeView::new(tree_id, label, "", appearance.clone(), roots, cx).size(step(FieldSize::default())));
            let observer = cx.observe(&tree, |this: &mut Self, tree, cx| {
                let (selected, expanded) = {
                    let tree = tree.read(cx);
                    (tree.selected(), tree.expanded().iter().copied().collect::<BTreeSet<_>>())
                };
                if selected != this.selected {
                    this.selected = selected;
                    if let Some(path) = selected.and_then(|id| this.paths.get(id)) {
                        cx.emit(XmlTreeEvent::SelectedChange(path.clone()));
                    }
                }
                if expanded != this.expanded {
                    this.expanded = expanded;
                    cx.emit(XmlTreeEvent::ExpandedChange(this.expanded()));
                }
                cx.notify();
            });
            Self { id, appearance, size: FieldSize::default(), tree, paths, selected: None, expanded: BTreeSet::new(), _observer: observer }
        }))
    }

    /// The rows' height, relative to Density. Defaults to `Md`.
    pub fn size(&self) -> FieldSize {
        self.size
    }

    /// Sets the rows' height, from `Xs`, a dense inspector, to `Xl`, at the heading's size.
    pub fn set_size(&mut self, size: FieldSize, cx: &mut Context<Self>) {
        self.size = size;
        self.tree.update(cx, |tree, cx| tree.set_size(step(size), cx));
        cx.notify();
    }

    /// The selected node's dotted path.
    pub fn selected(&self) -> Option<&SharedString> {
        self.paths.get(self.selected?)
    }

    /// The dotted paths of the nodes held open.
    pub fn expanded(&self) -> Vec<SharedString> {
        self.expanded.iter().filter_map(|&id| self.paths.get(id).cloned()).collect()
    }

    fn at(&self, path: &str) -> Option<usize> {
        self.paths.iter().position(|known| known.as_ref() == path)
    }

    /// Selects the node at this dotted path, or none.
    pub fn set_selected(&mut self, path: Option<&str>, cx: &mut Context<Self>) {
        let id = path.and_then(|path| self.at(path));
        self.selected = id;
        self.tree.update(cx, |tree, cx| tree.set_selected(id, cx));
    }

    /// Opens the nodes at these dotted paths and closes the others.
    pub fn set_expanded(&mut self, paths: &[&str], cx: &mut Context<Self>) {
        let ids: BTreeSet<usize> = paths.iter().filter_map(|path| self.at(path)).collect();
        self.expanded = ids.clone();
        self.tree.update(cx, |tree, cx| tree.set_expanded(ids, cx));
    }
}

impl gpui_kit::Render for XmlTree {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        spec::resolve(spec::Props { size: field_step!(spec, self.size) })
            .root
            .apply(div(), &self.appearance)
            .id(self.id.clone())
            .size_full()
            .min_h_0()
            .overflow_hidden()
            .child(self.tree.clone())
    }
}

#[derive(Default)]
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<Element>,
    text: String,
}

fn syntax<T>(reason: impl Into<String>) -> Result<T, XmlTreeError> {
    Err(XmlTreeError::Syntax(reason.into()))
}

/// Reads one element and all it holds. Comments, instructions and the document type say
/// nothing about the data and are left out.
fn parse(source: &str) -> Result<Element, XmlTreeError> {
    let mut root = None;
    let mut open: Vec<Element> = Vec::new();
    let mut rest = source;
    let mut close = |element: Element, open: &mut Vec<Element>| match open.last_mut() {
        Some(parent) => {
            parent.children.push(element);
            Ok(())
        }
        None if root.is_none() => {
            root = Some(element);
            Ok(())
        }
        None => syntax("XML must contain exactly one root element."),
    };
    let until = |text: &str, end: &str| text.find(end).map(|at| (at, at + end.len()));
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix("<!--") {
            let Some((_, next)) = until(comment, "-->") else { return syntax("Unclosed XML comment.") };
            rest = &comment[next..];
        } else if let Some(data) = rest.strip_prefix("<![CDATA[") {
            let Some((end, next)) = until(data, "]]>") else { return syntax("Unclosed XML text.") };
            let Some(parent) = open.last_mut() else { return syntax("XML text must belong to an element.") };
            parent.text.push_str(&data[..end]);
            rest = &data[next..];
        } else if rest.starts_with('<') {
            let Some(end) = tag_end(rest) else { return syntax(format!("Invalid XML tag: {rest}")) };
            let tag = &rest[1..end];
            rest = &rest[end + 1..];
            if tag.starts_with(['?', '!']) {
                continue;
            }
            if let Some(name) = tag.strip_prefix('/') {
                let name = name.trim();
                match open.pop() {
                    Some(element) if element.name == name => close(element, &mut open)?,
                    _ => return syntax(format!("Unexpected closing XML tag: {name}")),
                }
                continue;
            }
            let (tag, empty) = tag.trim_end().strip_suffix('/').map_or((tag, false), |tag| (tag, true));
            let at = tag.find(char::is_whitespace).unwrap_or(tag.len());
            if at == 0 {
                return syntax(format!("Invalid XML tag: <{tag}>"));
            }
            let element = Element { name: tag[..at].into(), attributes: attributes(&tag[at..]), ..Default::default() };
            if empty {
                close(element, &mut open)?;
            } else {
                open.push(element);
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let text = &rest[..end];
            rest = &rest[end..];
            if !text.trim().is_empty() {
                let Some(parent) = open.last_mut() else { return syntax("XML text must belong to an element.") };
                parent.text.push_str(&decode(text));
            }
        }
    }
    if let Some(element) = open.last() {
        return syntax(format!("Unclosed XML tag: {}", element.name));
    }
    root.map_or_else(|| syntax("XML must contain exactly one root element."), Ok)
}

/// Where a tag ends: the first `>` outside a quoted value.
fn tag_end(tag: &str) -> Option<usize> {
    let mut quote = None;
    tag.char_indices().find_map(|(at, letter)| match (quote, letter) {
        (None, '>') => Some(at),
        (None, '"' | '\'') => {
            quote = Some(letter);
            None
        }
        (Some(open), _) if open == letter => {
            quote = None;
            None
        }
        _ => None,
    })
}

fn attributes(mut rest: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    while let Some(equals) = rest.find('=') {
        let name = rest[..equals].trim().rsplit(char::is_whitespace).next().unwrap_or_default();
        let value = rest[equals + 1..].trim_start();
        let Some(quote) = value.chars().next().filter(|letter| matches!(letter, '"' | '\'')) else {
            rest = value;
            continue;
        };
        let Some(end) = value[1..].find(quote) else { break };
        found.push((name.to_owned(), decode(&value[1..=end])));
        rest = &value[end + 2..];
    }
    found
}

/// The five entities XML names, and characters by their number. Any other stays as written.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let read = rest.find(';').and_then(|end| {
            let code = rest[1..end].to_ascii_lowercase();
            let letter = match code.as_str() {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                _ => {
                    let number = code.strip_prefix('#')?;
                    let number = match number.strip_prefix('x') {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => number.parse(),
                    };
                    char::from_u32(number.ok()?)?
                }
            };
            Some((letter, end))
        });
        match read {
            Some((letter, end)) => {
                out.push(letter);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn leaf(paths: &mut Vec<SharedString>, path: String, label: String) -> Result<TreeNode, XmlTreeError> {
    let id = paths.len();
    if id >= MAX_NODES {
        return Err(XmlTreeError::NodeLimit);
    }
    paths.push(path.into());
    Ok(TreeNode::new(id, label))
}

/// Elements that share a name in one parent are told apart by their place among them.
fn nodes(
    elements: &[Element],
    parent: &str,
    depth: usize,
    paths: &mut Vec<SharedString>,
) -> Result<Vec<TreeNode>, XmlTreeError> {
    if depth > MAX_DEPTH {
        return Err(XmlTreeError::DepthLimit);
    }
    let mut totals: HashMap<&str, usize> = HashMap::new();
    for element in elements {
        *totals.entry(&element.name).or_default() += 1;
    }
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let mut found = Vec::with_capacity(elements.len());
    for element in elements {
        let mut path = if parent.is_empty() { element.name.clone() } else { format!("{parent}.{}", element.name) };
        if totals[element.name.as_str()] > 1 {
            let at = seen.entry(&element.name).or_default();
            path = format!("{path}.{at}");
            *at += 1;
        }
        let text = element.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let bare = element.attributes.is_empty() && element.children.is_empty();
        let label = if bare && !text.is_empty() {
            format!("<{}>: {}", element.name, preview(&text))
        } else {
            format!("<{}>", element.name)
        };
        let node = leaf(paths, path.clone(), label)?;
        let mut children = Vec::new();
        for (name, value) in &element.attributes {
            children.push(leaf(paths, format!("{path}.@{name}"), format!("@{name}: {}", preview(value)))?);
        }
        children.extend(nodes(&element.children, &path, depth + 1, paths)?);
        if !bare && !text.is_empty() {
            children.push(leaf(paths, format!("{path}.$text"), format!("#text: {}", preview(&text)))?);
        }
        found.push(node.children(children));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_size_draws_the_row_a_json_tree_of_that_size_does() {
        let sizes = [FieldSize::Xs, FieldSize::Sm, FieldSize::Md, FieldSize::Lg, FieldSize::Xl];
        let rows = [TreeViewSize::TwoXs, TreeViewSize::Xs, TreeViewSize::Sm, TreeViewSize::Md, TreeViewSize::Lg];
        assert_eq!(sizes.map(step), rows);
    }

    fn read(source: &str) -> Vec<(String, String)> {
        let mut paths = Vec::new();
        let roots = nodes(&[parse(source).unwrap()], "", 1, &mut paths).unwrap();
        fn walk(node: &TreeNode, paths: &[SharedString], out: &mut Vec<(String, String)>) {
            out.push((paths[node.id].to_string(), node.label.to_string()));
            node.children.iter().for_each(|child| walk(child, paths, out));
        }
        let mut out = Vec::new();
        roots.iter().for_each(|root| walk(root, &paths, &mut out));
        out
    }

    #[test]
    fn attributes_elements_and_text_are_rows_with_the_webs_paths() {
        let source = r#"<?xml version="1.0"?><!-- one > two --><order id='4"2'>
            <item sku="a > b">Book</item><item/><note>Fragile &amp; <![CDATA[<urgent>]]> &#x41;&#66; &nope;</note></order>"#;
        let rows = read(source);
        let rows: Vec<_> = rows.iter().map(|(path, label)| (path.as_str(), label.as_str())).collect();
        assert_eq!(
            rows,
            [
                ("order", "<order>"),
                ("order.@id", r#"@id: "4\"2""#),
                ("order.item.0", "<item>"),
                ("order.item.0.@sku", r#"@sku: "a > b""#),
                ("order.item.0.$text", r#"#text: "Book""#),
                ("order.item.1", "<item>"),
                ("order.note", r#"<note>: "Fragile & <urgent> AB &nope;""#),
            ]
        );
    }

    #[test]
    fn a_source_that_is_not_well_formed_says_why() {
        let why = |source: &str| parse(source).err().map(|error| error.to_string()).unwrap_or_default();
        assert_eq!(why("<a><b></a>"), "Unexpected closing XML tag: a");
        assert_eq!(why("<a><b/>"), "Unclosed XML tag: a");
        assert_eq!(why("<a/><b/>"), "XML must contain exactly one root element.");
        assert_eq!(why("text"), "XML text must belong to an element.");
        assert_eq!(why("  "), "XML must contain exactly one root element.");
        let deep = "<a>".repeat(200) + &"</a>".repeat(200);
        assert_eq!(nodes(&[parse(&deep).unwrap()], "", 1, &mut Vec::new()).err(), Some(XmlTreeError::DepthLimit));
    }
}
