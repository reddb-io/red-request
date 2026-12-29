//! The "Explore data" list under WorkflowDiagram and GeoMap: each mark again, as a row wide
//! enough to touch and with its data in words.
use super::visualization::{SelectedChange, summary};
use crate::base::{Button, ButtonVariant};
use crate::{Appearance, ControlSize, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement as _, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

/// One mark: its name, which selects it, and its data.
pub(super) struct Listed {
    pub id: SharedString,
    pub label: SharedString,
    pub detail: AnyElement,
}

/// What selecting a row does. `Fixed` rows are text.
pub(super) enum Choice {
    Fixed,
    Interactive { selected: Option<SharedString>, select: Option<SelectedChange> },
}

/// A list's frame: a gap under what precedes it, and between its rows.
pub(super) fn list(a: &Appearance, id: ElementId, label: String) -> gpui_kit::Stateful<Div> {
    let s = a.spatial();
    div().id(id).role(Role::List).aria_label(label).mt(s.gap_sm()).flex().flex_col().gap(s.gap_sm())
}

/// The marks as rows: the name at the start, the data at the end.
pub(super) fn rows(a: &Appearance, id: &ElementId, label: String, marks: Vec<Listed>, choice: &Choice) -> AnyElement {
    let s = a.spatial();
    let line = a.palette().border_muted().gpui();
    list(a, (id.clone(), label.clone()).into(), label)
        .children(marks.into_iter().map(|mark| {
            let name = match choice {
                Choice::Fixed => div().child(mark.label).into_any_element(),
                Choice::Interactive { selected, select } => {
                    Button::new(a, (id.clone(), format!("row-{}", mark.id)), mark.label)
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .pressed(selected.as_ref() == Some(&mark.id))
                        .when_some(select.clone(), |button, select| {
                            let id = mark.id.clone();
                            button.on_click(move |_, window, cx| select(id.clone(), window, cx))
                        })
                        .into_any_element()
                }
            };
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(s.gap_sm())
                .border_b_1()
                .border_color(line)
                .pb(s.inset_sm())
                .child(name)
                .child(mark.detail)
        }))
        .into_any_element()
}

/// The disclosure the lists open under. `lists` is only asked for them when it is open.
pub(super) fn disclosure(
    a: &Appearance,
    id: &ElementId,
    title: String,
    lists: impl FnOnce() -> Vec<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let muted = a.palette().muted.gpui();
    let open = window.use_keyed_state((id.clone(), "explored"), cx, |_, _| false);
    let explored = *open.read(cx);
    let toggle = move |_: &mut Window, cx: &mut App| {
        open.update(cx, |open, cx| {
            *open = !*open;
            cx.notify();
        })
    };
    a.text(TextRole::Caption)
        .text_color(muted)
        .child(div().flex().child(summary(a, (id.clone(), "explore"), title, muted, explored, toggle)))
        .when(explored, |details| details.children(lists()))
}
