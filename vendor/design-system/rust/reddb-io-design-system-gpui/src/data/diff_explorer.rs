//! DiffExplorer: the web's `diff-explorer.ts`: changes to pick from, compared field by field.
use super::explorer::{Frame, clear, compare, input, value_text};
use crate::{Appearance, TextRole};
use crate::base::{Checkbox, CheckboxState, FieldSize, Input, motion};
use crate::table::ColumnWidth;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, TextRun, Window, div, font, px,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// A change to inspect, whatever it comes from.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffExplorerEntry {
    id: SharedString,
    change: SharedString,
    entity: Option<SharedString>,
    group: Option<SharedString>,
    note: Option<SharedString>,
    before: Value,
    after: Value,
    raw: Value,
}

impl DiffExplorerEntry {
    /// A change of the kind `change` (`added`, `modified`) from one value to another. `Null`
    /// is a side that was not there.
    pub fn new(id: impl Into<SharedString>, change: impl Into<SharedString>, before: Value, after: Value) -> Self {
        Self {
            id: id.into(),
            change: change.into(),
            entity: None,
            group: None,
            note: None,
            before,
            after,
            raw: Value::Null,
        }
    }

    /// The item that changed, instead of the change's id.
    pub fn entity_id(mut self, id: impl Into<SharedString>) -> Self {
        self.entity = Some(id.into());
        self
    }

    /// The collection the item is in.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// What happened, in words.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The original record, for the raw view.
    pub fn raw(mut self, raw: Value) -> Self {
        self.raw = raw;
        self
    }

    fn name(&self) -> &SharedString {
        self.entity.as_ref().unwrap_or(&self.id)
    }

    /// Whether any of its words or values holds `query`, in lower case.
    fn holds(&self, query: &str) -> bool {
        let words = [Some(&self.id), Some(&self.change), self.group.as_ref(), self.entity.as_ref()];
        words.into_iter().flatten().any(|word| word.to_lowercase().contains(query))
            || [&self.before, &self.after].into_iter().any(|value| value_text(value).to_lowercase().contains(query))
    }
}

#[derive(Debug, PartialEq)]
struct FieldChange<'a> {
    field: &'a str,
    before: &'a Value,
    after: &'a Value,
    status: &'static str,
}

/// The first level of two objects side by side. A field that is absent differs from one
/// that is null.
fn fields(entry: &DiffExplorerEntry) -> Vec<FieldChange<'_>> {
    static NONE: std::sync::LazyLock<Map<String, Value>> = std::sync::LazyLock::new(Map::new);
    let (before, after) = (entry.before.as_object().unwrap_or(&NONE), entry.after.as_object().unwrap_or(&NONE));
    let names: BTreeSet<&str> = before.keys().chain(after.keys()).map(String::as_str).collect();
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort_by(|a, b| compare(a, b));
    let read = |field| {
        let (old, new) = (before.get(field), after.get(field));
        let status = match (old, new) {
            (None, _) => "added",
            (_, None) => "removed",
            (old, new) if old == new => "unchanged",
            _ => "modified",
        };
        FieldChange { field, before: old.unwrap_or(&Value::Null), after: new.unwrap_or(&Value::Null), status }
    };
    names.into_iter().map(read).collect()
}

/// How many changes there are of each kind.
fn summary(entries: &[DiffExplorerEntry]) -> Vec<(&SharedString, usize)> {
    let mut counts: BTreeMap<&SharedString, usize> = BTreeMap::new();
    for entry in entries {
        *counts.entry(&entry.change).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by(|a, b| compare(a.0, b.0));
    counts
}

#[derive(Default)]
struct Reading {
    raw: bool,
    unchanged: bool,
    selected: Option<SharedString>,
}

/// The changes of a set, each with what it was and what it became.
#[derive(IntoElement)]
pub struct DiffExplorer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    entries: Rc<[DiffExplorerEntry]>,
    context: Option<SharedString>,
    empty_label: SharedString,
    size: FieldSize,
}

impl DiffExplorer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entries: impl Into<Rc<[DiffExplorerEntry]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            entries: entries.into(),
            context: None,
            empty_label: "No changes to inspect.".into(),
            size: FieldSize::default(),
        }
    }

    /// The bars, the rows, the detail and every control inside, together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Where the changes come from, beside their counts.
    pub fn context(mut self, context: impl Into<SharedString>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// What to say when there is no change.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }
}

/// The compared fields in the browser's automatic columns: each as wide as its longest
/// line, and the rest shared in proportion.
fn comparison(frame: &Frame, id: &ElementId, fields: &[&FieldChange], window: &Window) -> AnyElement {
    let a = &frame.a;
    let (beside, over) = frame.cell();
    let (words, code) = (frame.role(), frame.code_role());
    let (sans, mono) = (frame.face(), font(a.mono_family()));
    let bold = gpui_kit::Font { weight: FontWeight::BOLD, ..sans.clone() };
    let measure = |text: &str, face: &gpui_kit::Font, role: TextRole| {
        let longest = text.lines().map(|line| {
            let run = TextRun { len: line.len(), font: face.clone(), ..Default::default() };
            let line = SharedString::from(line.to_owned());
            window.text_system().shape_line(line, a.text_size(role), &[run], None).width
        });
        longest.fold(px(0.), gpui_kit::Pixels::max)
    };
    let rows: Vec<[String; 4]> = fields
        .iter()
        .map(|field| [field.status.into(), field.field.into(), value_text(field.before), value_text(field.after)])
        .collect();
    let heads = ["Status", "Field", "Before", "After"];
    let widths: Vec<ColumnWidth> = (0..4)
        .map(|column| {
            let (face, role) = match column {
                0 => (&sans, words),
                1 => (&bold, words),
                _ => (&mono, code),
            };
            let longest = rows.iter().map(|row| measure(&row[column], face, role)).fold(px(0.), gpui_kit::Pixels::max);
            let width = longest.max(measure(heads[column], &bold, words)).ceil() + beside * 2.;
            // The table is never narrower than its lines; its frame scrolls instead.
            ColumnWidth { min: width, max: width, inset: beside * 2. }
        })
        .collect();
    let line = || div().w_full().flex();
    let cell = |column: usize| widths[column].apply(div().px(beside).py(over));
    div()
        .id((id.clone(), "fields"))
        .test_support()
        .role(Role::Table)
        .aria_label("Field comparison")
        .flex_none()
        .w_full()
        .overflow_x_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_full()
                .child(
                    line()
                        .font_weight(FontWeight::BOLD)
                        .children(heads.iter().enumerate().map(|(column, head)| cell(column).child(*head))),
                )
                .children(rows.into_iter().map(|row| {
                    line().children(row.into_iter().enumerate().map(|(column, text)| match column {
                        0 => cell(column).child(text),
                        1 => cell(column).font_weight(FontWeight::BOLD).child(text),
                        _ => cell(column).child(frame.value(text)),
                    }))
                })),
        )
        .into_any_element()
}

impl RenderOnce for DiffExplorer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = Frame::new(&self.appearance.for_app(cx), self.size);
        let a = &frame.a;
        let muted = a.palette().muted.gpui();
        let id = self.id;
        let view = frame.root(id.clone(), self.label);
        if self.entries.is_empty() {
            return view.child(frame.message(self.empty_label));
        }
        let reading = window.use_keyed_state((id.clone(), "reading"), cx, |_, _| Reading::default());
        let query = input(&id, window, cx);
        let filter = query.read(cx).value().trim().to_lowercase();
        let change = |to: Rc<dyn Fn(&mut Reading)>| {
            let reading = reading.clone();
            move |_: &mut Window, cx: &mut App| {
                reading.update(cx, |reading, cx| {
                    to(reading);
                    cx.notify();
                })
            }
        };
        let (is_raw, unchanged) = (reading.read(cx).raw, reading.read(cx).unchanged);
        let bar = frame
            .toolbar()
            .child(frame.command((id.clone(), "diff"), "Diff", Some(!is_raw), change(Rc::new(|reading| reading.raw = false))))
            .child(frame.command((id.clone(), "as-raw"), "Raw", Some(is_raw), change(Rc::new(|reading| reading.raw = true))))
            .child(frame.labelled(
                "Filter",
                frame.input_width(),
                Input::new(a, (id.clone(), "filter"), &query, "Filter"),
            ))
            .when(!query.read(cx).value().is_empty(), |bar| {
                bar.child(frame.command((id.clone(), "clear"), "Clear filter", None, clear(&query)))
            })
            .children(summary(&self.entries).into_iter().map(|(change, count)| div().child(format!("{change} {count}"))))
            .children(self.context.map(|context| div().text_color(muted).child(context)));
        let view = view.child(bar);

        let found: Vec<&DiffExplorerEntry> =
            self.entries.iter().filter(|entry| filter.is_empty() || entry.holds(&filter)).collect();
        let selected = reading.read(cx).selected.clone();
        let active = found.iter().find(|entry| Some(&entry.id) == selected.as_ref()).or(found.first()).copied();
        let Some(active) = active else {
            return view.child(frame.message("No changes match the filter."));
        };
        if is_raw {
            let all = Value::Array(found.iter().map(|entry| entry.raw.clone()).collect());
            return view.child(frame.raw(&id, value_text(&all)));
        }

        // A change a filter brings back was here all along.
        let arriving = motion::row_arrivals(id.clone(), self.entries.iter().map(|entry| entry.id.clone()), a, window, cx);
        let turned = frame.turned(&id, &active.id, window, cx);
        let list = div().id((id.clone(), "changes")).test_support().role(Role::Region).aria_label("Changes").min_w_0().children(
            found.iter().map(|entry| {
                let chosen = entry.id.clone();
                let pick = change(Rc::new(move |reading| reading.selected = Some(chosen.clone())));
                let name = format!("{} {}", entry.change, entry.name());
                let arrival = arriving.get(&entry.id).copied();
                frame
                    .row((id.clone(), format!("change-{}", entry.id)), name, entry.id == active.id, arrival, pick)
                    .child(entry.change.clone())
                    .child(entry.name().clone())
                    .children(entry.group.clone().map(|group| div().text_color(muted).child(group)))
                    .children(entry.note.clone())
            }),
        );

        let title = match &active.group {
            Some(group) => format!("{} · {} · {group}", active.change, active.name()),
            None => format!("{} · {}", active.change, active.name()),
        };
        let all = fields(active);
        let shown: Vec<_> = all.iter().filter(|field| unchanged || field.status != "unchanged").collect();
        let body = frame
            .detail(&id, "Change details", turned)
            .child(title)
            .children(active.note.clone())
            .when(!all.is_empty(), |body| {
                let state = if unchanged { CheckboxState::Checked } else { CheckboxState::Unchecked };
                let reading = reading.clone();
                let toggle = Checkbox::new(a, (id.clone(), "unchanged"), "Show unchanged fields", state)
                    .on_change(move |state, _, cx| {
                        let on = *state == CheckboxState::Checked;
                        reading.update(cx, |reading, cx| {
                            reading.unchanged = on;
                            cx.notify();
                        })
                    });
                body.child(div().flex().child(toggle)).child(format!("{}/{} fields", shown.len(), all.len())).child(
                    if shown.is_empty() {
                        div().child("No changed fields in this row.").into_any_element()
                    } else {
                        comparison(&frame, &id, &shown, window)
                    },
                )
            })
            .child("Full before")
            .child(frame.value(value_text(&active.before)))
            .child("Full after")
            .child(frame.value(value_text(&active.after)));
        view.child(frame.split(&id, list, body, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(before: Value, after: Value) -> DiffExplorerEntry {
        DiffExplorerEntry::new("1", "modified", before, after).entity_id("Order-42").group("orders")
    }

    #[test]
    fn fields_tell_absent_from_null_and_read_in_order() {
        let entry = entry(json!({"b": 1, "a": null, "Z": {"x": 1, "y": 2}}), json!({"a": null, "Z": {"y": 2, "x": 1}, "c": null, "b": 2}));
        let read: Vec<_> = fields(&entry).iter().map(|field| (field.field, field.status)).collect();
        assert_eq!(read, [("a", "unchanged"), ("b", "modified"), ("c", "added"), ("Z", "unchanged")]);
        assert!(fields(&self::entry(json!("draft"), Value::Null)).is_empty());
    }

    #[test]
    fn the_filter_reads_names_and_values() {
        let entry = entry(json!({"city": "Rio"}), Value::Null);
        for query in ["order-42", "orders", "modif", "rio", "1"] {
            assert!(entry.holds(query), "{query}");
        }
        assert!(!entry.holds("paid"));
        let all = [entry.clone(), DiffExplorerEntry::new("2", "added", Value::Null, json!(1)), entry];
        assert_eq!(summary(&all), [(&"added".into(), 1), (&"modified".into(), 2)]);
    }
}
