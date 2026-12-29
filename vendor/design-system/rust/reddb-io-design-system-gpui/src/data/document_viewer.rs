//! DocumentViewer: the web's `document.ts`: a list of documents and the chosen one, as its
//! text, as its fields and as it is.
use super::explorer::{arriving, character, digit};
use crate::base::{Button, FieldSize, Input, TabItem, Tabs, motion, spec_sizes::field_step};
use crate::{Appearance, ContainerStep, TextRole, specs::document_viewer as spec};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    base::ElementExt as _, div, relative,
};
use serde_json::Value;
use std::{collections::HashSet, rc::Rc};

/// How a document reads: its place in the list, its text, its fields and its source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DocumentPresentation {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: SharedString,
    pub body: SharedString,
    pub fields: Vec<(SharedString, SharedString)>,
    pub raw: SharedString,
    /// What the filter looks in besides the title and the subtitle. Without it, the fields.
    pub search_text: Option<SharedString>,
}

impl DocumentPresentation {
    /// `presentDocument`: the common names of an id, a title, a subtitle and a body.
    pub fn of(document: &Value, index: usize) -> Self {
        let first = |names: &[&str]| names.iter().find_map(|name| scalar(document.get(name)?));
        let body = first(&["body", "content", "text", "markdown"]);
        let subtitle = first(&["subtitle", "description", "summary"]).or_else(|| body.clone()).unwrap_or_default();
        let raw = serde_json::to_string_pretty(document).unwrap_or_default();
        let fields = document.as_object().into_iter().flatten();
        Self {
            id: first(&["id", "_id", "key"]).unwrap_or_else(|| index.to_string()).into(),
            title: first(&["title", "name", "label", "subject"]).unwrap_or_else(|| format!("Document {}", index + 1)).into(),
            subtitle: preview(&subtitle).into(),
            body: body.unwrap_or_else(|| raw.clone()).into(),
            fields: fields.map(|(key, value)| (key.clone().into(), text(value).into())).collect(),
            raw: raw.into(),
            search_text: None,
        }
    }

    fn holds(&self, needle: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(needle);
        needle.is_empty()
            || has(&self.title)
            || has(&self.subtitle)
            || match &self.search_text {
                Some(text) => has(text),
                None => self.fields.iter().any(|(key, value)| has(&format!("{key} {value}"))),
            }
    }
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// `formatDocumentValue`: a string as it is, anything else as JSON on one line.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// The first 120 characters on one line.
fn preview(text: &str) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() <= 120 {
        return compact;
    }
    let cut: String = compact.chars().take(119).collect();
    format!("{}…", cut.trim_end())
}

/// The way the chosen document is shown.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DocumentMode {
    #[default]
    Body,
    Fields,
    Raw,
}

impl DocumentMode {
    const ALL: [Self; 3] = [Self::Body, Self::Fields, Self::Raw];

    fn name(self) -> &'static str {
        match self {
            Self::Body => "Body",
            Self::Fields => "Fields",
            Self::Raw => "Raw",
        }
    }
}

/// The document the application chooses.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum DocumentSelection {
    /// None of them, on purpose.
    #[default]
    Nothing,
    Index(usize),
    /// By the id of its presentation.
    Id(SharedString),
}

impl From<usize> for DocumentSelection {
    fn from(index: usize) -> Self {
        Self::Index(index)
    }
}

impl From<&'static str> for DocumentSelection {
    fn from(id: &'static str) -> Self {
        Self::Id(id.into())
    }
}

type Present = Rc<dyn Fn(&Value, usize) -> DocumentPresentation>;
type Clear = Rc<dyn Fn(&mut Window, &mut App)>;
type Empty = Box<dyn FnOnce(Clear) -> AnyElement>;

/// JSON-like documents to filter, choose and read.
#[derive(IntoElement)]
pub struct DocumentViewer {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    documents: Rc<[Value]>,
    size: FieldSize,
    present: Option<Present>,
    selected: Option<DocumentSelection>,
    mode: Option<DocumentMode>,
    empty: Option<Empty>,
    on_select: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
    on_mode_change: Option<Rc<dyn Fn(DocumentMode, &mut Window, &mut App)>>,
}

impl DocumentViewer {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        documents: impl Into<Rc<[Value]>>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            documents: documents.into(),
            size: FieldSize::default(),
            present: None,
            selected: None,
            mode: None,
            empty: None,
            on_select: None,
            on_mode_change: None,
        }
    }

    /// The list, the reader and the code together, relative to Density. Defaults to `Md`. The
    /// filter, the ways of reading and Clear stand one step below it, as in an explorer.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Reads a document the application's way. By default [`DocumentPresentation::of`].
    pub fn present(mut self, present: impl Fn(&Value, usize) -> DocumentPresentation + 'static) -> Self {
        self.present = Some(Rc::new(present));
        self
    }

    /// The document to show, by its index or its id. Without it the viewer keeps the choice.
    pub fn selected(mut self, selected: impl Into<DocumentSelection>) -> Self {
        self.selected = Some(selected.into());
        self
    }

    /// The way to show it. Without it the viewer keeps the choice.
    pub fn mode(mut self, mode: DocumentMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// What to show when no document matches. It receives an action that clears the filter.
    pub fn empty<E: IntoElement>(mut self, empty: impl FnOnce(Clear) -> E + 'static) -> Self {
        self.empty = Some(Box::new(move |clear| empty(clear).into_any_element()));
        self
    }

    /// Called with the index of the document the person chose.
    pub fn on_select(mut self, select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }

    /// Called with the way of reading the person chose.
    pub fn on_mode_change(mut self, change: impl Fn(DocumentMode, &mut Window, &mut App) + 'static) -> Self {
        self.on_mode_change = Some(Rc::new(change));
        self
    }
}

/// `documentKeys`: a key for each document that stays with it as the list changes, its id, and
/// its place too where another has the same one.
fn keys(all: &[(usize, DocumentPresentation)]) -> Vec<String> {
    let mut seen = HashSet::new();
    let key = |(index, document): &(usize, DocumentPresentation)| {
        let id = document.id.to_string();
        let key = if seen.contains(&id) { format!("{index}\n{id}") } else { id };
        seen.insert(key.clone());
        key
    };
    all.iter().map(key).collect()
}

/// The chosen document among those that match: itself, or the first of them.
fn visible(found: &[(usize, DocumentPresentation)], selected: Option<usize>) -> Option<usize> {
    let selected = selected?;
    found.iter().position(|(index, _)| *index == selected).or((!found.is_empty()).then_some(0))
}

impl RenderOnce for DocumentViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The controls stand one step below the viewer.
        let a = &self.appearance.with_control_size(self.size.header());
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let inset = slots.content.resolve_inset(a);
        let s = a.spatial();
        let p = a.palette();
        let id = self.id;
        let line = p.border_muted().gpui();
        let (ink, muted) = (p.ink.gpui(), p.muted.gpui());
        let kept = window.use_keyed_state((id.clone(), "kept"), cx, |_, _| (0, DocumentMode::default()));
        let query = window.use_keyed_state((id.clone(), "query"), cx, |window, cx| {
            InputState::new(window, cx).placeholder("Filter documents")
        });
        let typed = query.read(cx).value();
        let needle = typed.trim().to_lowercase();
        let present = self.present.unwrap_or_else(|| Rc::new(DocumentPresentation::of));
        let all: Vec<_> = self.documents.iter().enumerate().map(|(index, document)| (index, present(document, index))).collect();
        let selected = match &self.selected {
            None => Some(kept.read(cx).0),
            Some(DocumentSelection::Nothing) => None,
            Some(DocumentSelection::Index(index)) => Some(*index),
            Some(DocumentSelection::Id(id)) => all.iter().position(|(_, document)| document.id == *id),
        }
        .filter(|index| *index < all.len());
        // A document that joins the list while it is watched comes in as a new row does; one that
        // the filter brings back was here all along.
        let keys = keys(&all);
        let joining = motion::row_arrivals(id.clone(), keys.iter().cloned(), a, window, cx);
        let found: Vec<_> = all.into_iter().filter(|(_, document)| document.holds(&needle)).collect();
        let active = visible(&found, selected);
        let mode = self.mode.unwrap_or(kept.read(cx).1);

        let forget: Clear = {
            let query = query.clone();
            Rc::new(move |window, cx| super::explorer::clear(&query)(window, cx))
        };
        let list: AnyElement = if found.is_empty() {
            let none = slots.none.apply_text(div(), a);
            match self.empty {
                Some(empty) => none.child(empty(forget)),
                None => none.child("No documents match.").when(!typed.is_empty(), |none| {
                    none.child(
                        div().flex().child(
                            Button::new(a, (id.clone(), "clear"), "Clear filter")
                                .size(self.size.header())
                                .on_click(move |_, window, cx| forget(window, cx)),
                        ),
                    )
                }),
            }
            .into_any_element()
        } else {
            let options = found.iter().enumerate().map(|(place, (index, document))| {
                let (index, kept, select) = (*index, kept.clone(), self.on_select.clone());
                let on = active == Some(place);
                let joining = joining.get(&keys[index]).copied();
                let option = super::explorer::quiet(a, (id.clone(), format!("document-{index}")), document.title.clone(), None, move |window, cx| {
                    kept.update(cx, |kept, cx| {
                        kept.0 = index;
                        cx.notify();
                    });
                    if let Some(select) = &select {
                        select(index, window, cx);
                    }
                })
                .role(Role::ListBoxOption)
                .aria_selected(on)
                .text_color(ink)
                .when(on, |option| option.bg(p.selected.gpui()));
                arriving(slots.option.apply_styled(option, a).block(), joining)
                .child(div().font_weight(FontWeight::MEDIUM).child(document.title.clone()))
                .when(!document.subtitle.is_empty(), |option| {
                    option.child(div().truncate().text_color(muted).child(document.subtitle.clone()))
                })
            });
            slots
                .list
                .apply_text(div(), a)
                .id((id.clone(), "documents"))
                .test_support()
                .role(Role::ListBox)
                .aria_label(format!("{} list", self.label))
                .max_h_full()
                .overflow_y_scroll()
                .children(options)
                .into_any_element()
        };

        // Another document comes in once in the place of the last. The ways of reading keep still.
        let shown = active.map_or("", |place| keys[found[place].0].as_str());
        let turned = motion::text_arrival((id.clone(), "entry").into(), shown, a, window, cx);
        let active = active.map(|place| &found[place].1);
        let content: AnyElement = match (active, mode) {
            (None, _) => div().text_color(muted).child("Select a document to inspect it.").into_any_element(),
            (Some(document), DocumentMode::Body) => div().child(document.body.clone()).into_any_element(),
            (Some(document), DocumentMode::Fields) => {
                // The web's flex bases, twelve and twenty-four digits of each face.
                let text = slots.content.resolve_role(a).unwrap_or(TextRole::Body);
                let code = slots.code.resolve_role(a).unwrap_or(TextRole::Code);
                let (narrow, wide) =
                    (character(a, text, window) * 12., digit(a.mono_family(), a.text_size(code), window) * 24.);
                slots
                    .fields
                    .apply(div(), a)
                    .flex_col()
                    .children(document.fields.iter().map(|(key, value)| {
                        let grow = |cell: gpui_kit::Div, share: f32, basis: Pixels| {
                            let mut cell = cell.min_w_0().flex_shrink(1.).flex_basis(basis);
                            cell.style().flex_grow = Some(share);
                            cell
                        };
                        slots
                            .field
                            .apply(div(), a)
                            .flex_wrap()
                            .gap_x(s.gap_md())
                            .gap_y(s.gap_sm())
                            .child(grow(div().font_weight(FontWeight::MEDIUM).child(key.clone()), 1., narrow))
                            .child(grow(slots.code.apply_text(div(), a).child(value.clone()), 2., wide))
                    }))
                    .into_any_element()
            }
            (Some(document), DocumentMode::Raw) => div()
                .id((id.clone(), "raw"))
                .test_support()
                // A long line runs to the edge of the pane, over its inset.
                .mx(-inset)
                .px(inset)
                .overflow_x_scroll()
                .child(slots.code.apply_text(div(), a).whitespace_nowrap().child(document.raw.clone()))
                .into_any_element(),
        };
        // The panel around it has the inset.
        let content = slots.content.apply_text(div(), a).p_0().id((id.clone(), "reading")).test_support().child(content);
        let mut content = Some(arriving(content, turned));
        let tabs = DocumentMode::ALL.map(|each| match content.take_if(|_| each == mode) {
            Some(content) => TabItem::new(each.name(), each.name(), content),
            None => TabItem::tab(each.name(), each.name()),
        });
        let name = active.map_or("No document selected".into(), |document| document.title.clone());
        let title = slots.title.apply_text(div(), a).truncate().id((id.clone(), "title")).test_support();
        let title = title.role(Role::Heading).aria_level(2).child(name);
        let subtitle = active.map(|document| document.subtitle.clone()).filter(|subtitle| !subtitle.is_empty());
        let reader = div()
            .min_w_0()
            .flex_1()
            .flex()
            .flex_col()
            .child(
                slots.header.apply_text(div(), a).child(arriving(
                    div()
                        .id((id.clone(), "heading"))
                        .test_support()
                        .child(title)
                        .children(subtitle.map(|subtitle| div().truncate().text_color(muted).child(subtitle))),
                    turned,
                )),
            )
            .child({
                let (kept, change) = (kept.clone(), self.on_mode_change);
                Tabs::new(a, (id.clone(), "modes"), "Document detail mode", tabs)
                    .size(self.size.header().into())
                    .value(mode.name())
                    .inset(inset)
                    .on_change(move |name, window, cx| {
                        let Some(mode) = DocumentMode::ALL.into_iter().find(|mode| mode.name() == name.as_ref()) else { return };
                        kept.update(cx, |kept, cx| {
                            kept.1 = mode;
                            cx.notify();
                        });
                        if let Some(change) = &change {
                            change(mode, window, cx);
                        }
                    })
            });

        let limit = a.container(ContainerStep::TwoXl);
        let width = window.use_keyed_state((id.clone(), "width"), cx, |_, _| None::<Pixels>);
        let wide = width.read(cx).is_none_or(|width| width >= limit);
        let browser = div()
            .min_w_0()
            .border_b_1()
            .border_color(line)
            .map(|browser| if wide { browser.flex_none().w(relative(0.4)).border_r_1() } else { browser.w_full() })
            .child(
                slots
                    .search
                    .apply_text(div(), a)
                    .child(Input::new(a, (id.clone(), "filter"), &query, "Filter documents")),
            )
            .child(list);
        slots
            .root
            .apply_text(div(), a)
            .id(id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.label)
            .child(
                div()
                    .min_h_0()
                    .flex()
                    .when(!wide, |panes| panes.flex_col())
                    .child(browser)
                    .child(reader)
                    .on_prepaint(move |bounds, _, cx| {
                        let measured = Some(bounds.size.width);
                        if *width.read(cx) != measured {
                            width.update(cx, |width, cx| {
                                *width = measured;
                                cx.notify();
                            });
                        }
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_document_reads_by_its_common_fields() {
        let read = |document: Value| DocumentPresentation::of(&document, 2);
        let order = read(json!({ "_id": 42, "subject": " Order ", "text": "Paid\n  by card", "city": { "name": "Rio" } }));
        assert_eq!((order.id.as_ref(), order.title.as_ref(), order.subtitle.as_ref()), ("42", "Order", "Paid by card"));
        assert_eq!(order.body, "Paid\n  by card");
        assert!(order.fields.contains(&("city".into(), r#"{"name":"Rio"}"#.into())));
        let bare = read(json!({ "total": 360 }));
        assert_eq!((bare.id.as_ref(), bare.title.as_ref(), bare.subtitle.as_ref()), ("2", "Document 3", ""));
        assert_eq!(bare.body, "{\n  \"total\": 360\n}");
        assert_eq!(preview(&"a".repeat(200)).chars().count(), 120);
        assert!(order.holds("rio") && order.holds("order") && order.holds("city {") && !order.holds("paris"));
    }

    #[test]
    fn a_document_keeps_its_key_as_the_list_changes() {
        let all = |ids: &[&'static str]| -> Vec<_> {
            let read = |(index, id): (usize, &&'static str)| (index, DocumentPresentation { id: (*id).into(), ..Default::default() });
            ids.iter().enumerate().map(read).collect()
        };
        assert_eq!(keys(&all(&["a", "b"])), ["a", "b"]);
        assert_eq!(keys(&all(&["c", "a", "b", "a"])), ["c", "a", "b", "3\na"]);
    }

    #[test]
    fn a_choice_the_filter_hides_falls_to_the_first_that_matches() {
        let found = [(1, DocumentPresentation::default()), (3, DocumentPresentation::default())];
        assert_eq!([Some(3), Some(0), None].map(|selected| visible(&found, selected)), [Some(1), Some(0), None]);
        assert_eq!(visible(&[], Some(0)), None);
    }
}
