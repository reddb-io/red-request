//! RecordDiff: the web's `diff.ts`: two values compared field by field, or two texts line by
//! line, under a count of what changed.
use crate::base::change_lines::{Change, Lines, numbered};
use crate::base::spec_sizes::field_step;
use crate::base::{FieldSize, motion};
use crate::{Appearance, TextRole, specs::record_diff as spec};
use gpui_kit::{
    App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;

/// How a RecordDiff reads its two values, matching Web `mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RecordDiffMode {
    /// Every field at any depth, by its dotted path (default).
    #[default]
    Fields,
    /// Two texts, line by line.
    Lines,
}

/// One compared field or line. A changed one holds both sides.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    path: SharedString,
    change: Change,
    before: Option<SharedString>,
    after: Option<SharedString>,
}

/// A value as `formatDiffValue` writes it: a text as it is, the rest as JSON.
fn written(value: &Value) -> SharedString {
    match value {
        Value::String(text) => text.clone().into(),
        value => value.to_string().into(),
    }
}

/// A value as a text to split into lines: nothing is an empty one.
fn text(value: &Value) -> SharedString {
    if value.is_null() { SharedString::default() } else { written(value) }
}

/// The values at the ends of the branches, each by its dotted path, in reading order.
fn leaves<'v>(value: &'v Value, path: String, found: &mut Vec<(String, &'v Value)>) {
    let under = |name: &str| if path.is_empty() { name.to_owned() } else { format!("{path}.{name}") };
    match value {
        Value::Array(items) if !items.is_empty() => {
            for (index, item) in items.iter().enumerate() {
                leaves(item, under(&index.to_string()), found);
            }
        }
        Value::Object(fields) if !fields.is_empty() => {
            for (name, field) in fields {
                leaves(field, under(name), found);
            }
        }
        value => found.push((if path.is_empty() { "$".into() } else { path }, value)),
    }
}

/// Whether two values are the same: a whole number is one however it was written.
fn same(before: &Value, after: &Value) -> bool {
    before == after || (before.is_f64() != after.is_f64() && before.is_number() && before.as_f64() == after.as_f64())
}

/// Every field of either value, those of the first in its order and then the new ones.
fn compare_fields(before: &Value, after: &Value) -> Vec<Entry> {
    let read = |value| {
        let mut found = Vec::new();
        leaves(value, String::new(), &mut found);
        found
    };
    let (before, after) = (read(before), read(after));
    let olds: HashMap<&str, &Value> = before.iter().map(|(path, value)| (path.as_str(), *value)).collect();
    let news: HashMap<&str, &Value> = after.iter().map(|(path, value)| (path.as_str(), *value)).collect();
    let added = after.iter().filter(|(path, _)| !olds.contains_key(path.as_str()));
    before
        .iter()
        .chain(added)
        .map(|(path, _)| {
            let (old, new) = (olds.get(path.as_str()).copied(), news.get(path.as_str()).copied());
            let change = match (old, new) {
                (Some(old), Some(new)) if same(old, new) => Change::Same,
                (Some(_), Some(_)) => Change::Changed,
                (Some(_), None) => Change::Removed,
                _ => Change::Added,
            };
            Entry { path: path.clone().into(), change, before: old.map(written), after: new.map(written) }
        })
        .collect()
}

/// The lines of both texts on their longest common run. Lines that left beside lines that came
/// are pairs that changed.
fn compare_lines(before: &str, after: &str) -> Vec<Entry> {
    let (old, new): (Vec<&str>, Vec<&str>) = (before.split('\n').collect(), after.split('\n').collect());
    let mut entries: Vec<Entry> = Vec::new();
    let mut push = |change, before: Option<&str>, after: Option<&str>| {
        let path = (entries.len() + 1).to_string().into();
        let own = |line: &str| SharedString::from(line.to_owned());
        entries.push(Entry { path, change, before: before.map(own), after: after.map(own) });
    };
    // What both texts start with needs no table.
    let start = old.iter().zip(&new).take_while(|(old, new)| old == new).count();
    for line in &old[..start] {
        push(Change::Same, Some(line), Some(line));
    }
    let (old, new) = (&old[start..], &new[start..]);
    let wide = new.len() + 1;
    let mut lengths = vec![0_u32; (old.len() + 1) * wide];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            lengths[i * wide + j] = if old[i] == new[j] {
                lengths[(i + 1) * wide + j + 1] + 1
            } else {
                lengths[(i + 1) * wide + j].max(lengths[i * wide + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            push(Change::Same, Some(old[i]), Some(new[j]));
            (i, j) = (i + 1, j + 1);
            continue;
        }
        // A run of lines that left and lines that came, up to the next one both have.
        let (from_old, from_new) = (i, j);
        while (i < old.len() || j < new.len()) && !(i < old.len() && j < new.len() && old[i] == new[j]) {
            let came = j < new.len() && (i == old.len() || lengths[i * wide + j + 1] >= lengths[(i + 1) * wide + j]);
            if came { j += 1 } else { i += 1 }
        }
        let (left, came) = (&old[from_old..i], &new[from_new..j]);
        let pairs = left.len().min(came.len());
        for (left, came) in left.iter().zip(came) {
            push(Change::Changed, Some(left), Some(came));
        }
        for line in &left[pairs..] {
            push(Change::Removed, Some(line), None);
        }
        for line in &came[pairs..] {
            push(Change::Added, None, Some(line));
        }
    }
    entries
}

/// The last comparison, kept between frames: the values it is of, and what it found.
struct Compared {
    before: Value,
    after: Value,
    mode: RecordDiffMode,
    entries: Rc<[Entry]>,
}

impl Compared {
    fn new(before: Value, after: Value, mode: RecordDiffMode) -> Self {
        let entries = match mode {
            RecordDiffMode::Fields => compare_fields(&before, &after),
            RecordDiffMode::Lines => compare_lines(&text(&before), &text(&after)),
        };
        Self { before, after, mode, entries: entries.into() }
    }
}

/// How many entries there are of each kind, as the web writes it.
fn summary(entries: &[Entry]) -> String {
    let count = |change| entries.iter().filter(|entry| entry.change == change).count();
    format!(
        "{} added · {} removed · {} changed · {} unchanged",
        count(Change::Added),
        count(Change::Removed),
        count(Change::Changed),
        count(Change::Same),
    )
}

/// Two values compared field by field or line by line, under a count of what changed.
#[derive(IntoElement)]
pub struct RecordDiff {
    appearance: Appearance,
    id: ElementId,
    before: Value,
    after: Value,
    mode: RecordDiffMode,
    label: SharedString,
    show_unchanged: bool,
    size: FieldSize,
}

impl RecordDiff {
    /// `Null` compares as a value of its own by field, and as an empty text by line.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, before: Value, after: Value) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            before,
            after,
            mode: RecordDiffMode::default(),
            label: "Changes".into(),
            show_unchanged: true,
            size: FieldSize::default(),
        }
    }

    pub fn mode(mut self, mode: RecordDiffMode) -> Self {
        self.mode = mode;
        self
    }

    /// The comparison's name for assistive technology. Defaults to `Changes`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Whether what is the same on both sides is listed. It is counted either way. Defaults to `true`.
    pub fn show_unchanged(mut self, show: bool) -> Self {
        self.show_unchanged = show;
        self
    }

    /// The size of the code, the count over it and their insets together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for RecordDiff {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let kept = window.use_keyed_state((self.id.clone(), "compared"), cx, |_, _| {
            Compared::new(self.before.clone(), self.after.clone(), self.mode)
        });
        let last = kept.read(cx);
        if last.mode != self.mode || last.before != self.before || last.after != self.after {
            let now = Compared::new(self.before, self.after, self.mode);
            kept.update(cx, |kept, _| *kept = now);
        }
        let all = kept.read(cx).entries.clone();
        let shown: Vec<&Entry> = all.iter().filter(|entry| self.show_unchanged || entry.change != Change::Same).collect();
        // Entries that join the comparison while it is watched come in one stagger step apart: a
        // field by what happened to it, a line by what it says, since its number moves with every
        // line above it. Another mode is another reading, so none of its entries are new.
        let keys: Vec<_> = numbered(shown.iter().map(|entry| match self.mode {
            RecordDiffMode::Fields => (self.mode, entry.change, Some(entry.path.clone()), None),
            RecordDiffMode::Lines => (self.mode, entry.change, entry.before.clone(), entry.after.clone()),
        }));
        let arriving = motion::row_arrivals(self.id.clone(), keys.iter().cloned(), a, window, cx);
        let lines = Lines::new(a, slots.entry, window);
        let drawn = shown
            .iter()
            .zip(&keys)
            .enumerate()
            .map(|(at, (entry, key))| {
                let kind = match entry.change {
                    Change::Same => "unchanged",
                    Change::Added => "added",
                    Change::Removed => "removed",
                    Change::Changed => "changed",
                };
                let name = format!("{kind}: {}", entry.path);
                let content = content(a, &slots, &lines, entry);
                lines.line(("entry", at), name, entry.change, content, arriving.get(key).copied())
            })
            .collect();
        let list = lines.list((self.id.clone(), "entries").into(), self.label.clone(), slots.entries, drawn, window, cx);
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .child(
                slots
                    .summary
                    .apply(div(), a)
                    .id((self.id, "summary"))
                    .test_support()
                    .role(Role::Status)
                    .child(summary(&all)),
            )
            .child(list)
    }
}

/// An entry's path and its value, or the value it had and the one it took.
fn content(a: &Appearance, slots: &spec::Slots, lines: &Lines, entry: &Entry) -> Div {
    let (before, after) = (entry.before.clone().unwrap_or_default(), entry.after.clone().unwrap_or_default());
    let line = div()
        .flex()
        .child(slots.path.apply(div(), a).child(entry.path.clone()))
        .child(div().child(": "));
    match entry.change {
        Change::Changed => line
            .child(div().line_through().child(before))
            .child(
                div()
                    .flex()
                    .items_center()
                    .px(lines.character)
                    .child(crate::text_arrow(a, slots.entry.resolve_role(a).unwrap_or(TextRole::Code))),
            )
            .child(div().underline().child(after)),
        Change::Removed => line.child(div().child(before)),
        Change::Added | Change::Same => line.child(div().child(after)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(entries: &[Entry]) -> Vec<(&str, Change, Option<&str>, Option<&str>)> {
        entries.iter().map(|entry| (entry.path.as_ref(), entry.change, entry.before.as_deref(), entry.after.as_deref())).collect()
    }

    /// The web's own cases (`kits/data/test/viewers.test.ts`).
    #[test]
    fn fields_are_added_removed_and_changed_by_their_path() {
        let entries = compare_fields(
            &json!({ "name": "before", "obsolete": true, "stable": 4 }),
            &json!({ "name": "after", "created": true, "stable": 4 }),
        );
        assert_eq!(
            read(&entries),
            [
                ("name", Change::Changed, Some("before"), Some("after")),
                ("obsolete", Change::Removed, Some("true"), None),
                ("stable", Change::Same, Some("4"), Some("4")),
                ("created", Change::Added, None, Some("true")),
            ]
        );
        assert_eq!(summary(&entries), "1 added · 1 removed · 1 changed · 1 unchanged");
        let nested = compare_fields(&json!({ "a": [{ "b": 1 }], "none": [] }), &json!({ "a": [{ "b": 1.0 }], "none": [] }));
        assert_eq!(read(&nested).iter().map(|entry| (entry.0, entry.1)).collect::<Vec<_>>(), [("a.0.b", Change::Same), ("none", Change::Same)]);
        assert_eq!(read(&compare_fields(&json!(1), &json!(2))), [("$", Change::Changed, Some("1"), Some("2"))]);
    }

    #[test]
    fn lines_keep_to_what_both_texts_have() {
        assert_eq!(
            read(&compare_lines("alpha\nbeta\ngamma", "alpha\ninserted\nbeta\nrevised")),
            [
                ("1", Change::Same, Some("alpha"), Some("alpha")),
                ("2", Change::Added, None, Some("inserted")),
                ("3", Change::Same, Some("beta"), Some("beta")),
                ("4", Change::Changed, Some("gamma"), Some("revised")),
            ]
        );
        assert_eq!(read(&compare_lines("a\nb", "a")), [("1", Change::Same, Some("a"), Some("a")), ("2", Change::Removed, Some("b"), None)]);
    }
}
