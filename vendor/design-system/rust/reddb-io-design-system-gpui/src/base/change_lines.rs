//! What Diff and RecordDiff draw alike: lines filled by what happened to them, behind a sign one
//! character wide, in a body as wide as its longest line.
use super::motion::ArrivalFrame;
use super::scroll_area::{ScrollAreaOrientation, scroll_key};
use super::{Tone, feedback};
use crate::{Appearance, TextRole, specs::SpecSlot};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, TextRun, Window, div, font,
};
use std::collections::HashMap;
use std::hash::Hash;

/// What happened to a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Change {
    Same,
    Added,
    Removed,
    Changed,
}

impl Change {
    /// The sign a line starts with, so its change never rests on colour alone.
    fn sign(self) -> &'static str {
        match self {
            Self::Same => "",
            Self::Added => "+",
            Self::Removed => "\u{2212}",
            Self::Changed => "~",
        }
    }

    fn tone(self) -> Option<Tone> {
        match self {
            Self::Same => None,
            Self::Added => Some(Tone::Success),
            Self::Removed => Some(Tone::Danger),
            Self::Changed => Some(Tone::Warning),
        }
    }
}

/// Each line with which of the equal ones it is, so a line keeps its identity while others join
/// or leave around it, as the web's `diffRowKeys`.
pub(crate) fn numbered<K: Clone + Eq + Hash>(lines: impl IntoIterator<Item = K>) -> Vec<(K, usize)> {
    let mut seen = HashMap::<K, usize>::new();
    lines
        .into_iter()
        .map(|line| {
            let next = seen.entry(line.clone()).or_default();
            let nth = *next;
            *next += 1;
            (line, nth)
        })
        .collect()
}

/// How the lines of one comparison are drawn.
pub(crate) struct Lines<'a> {
    a: &'a Appearance,
    slot: SpecSlot,
    /// The width of one character, the web's `ch`.
    pub character: Pixels,
    /// How tall a line is, with or without a text.
    height: Pixels,
}

impl<'a> Lines<'a> {
    /// `slot` is the Spec's line: its inset, the gap after the sign and the code's type.
    pub fn new(a: &'a Appearance, slot: SpecSlot, window: &Window) -> Self {
        let role = slot.resolve_role(a).unwrap_or(TextRole::Code);
        let run = TextRun { len: 1, font: font(a.mono_family()), ..Default::default() };
        let character = window.text_system().shape_line("0".into(), a.text_size(role), &[run], None).width;
        let height = slot.resolve_line_height(a).unwrap_or_else(|| a.text_line_height(role));
        Self { a, slot, character, height }
    }

    fn row(&self) -> Div {
        self.slot.apply(div(), self.a).min_h(self.height).whitespace_nowrap()
    }

    /// One line, named `name` for assistive technology, `frame` on its way in.
    pub fn line(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        change: Change,
        text: impl IntoElement,
        frame: Option<ArrivalFrame>,
    ) -> AnyElement {
        let row = match change.tone() {
            Some(tone) => {
                let colors = feedback::colors(self.a, tone);
                self.row().bg(colors.surface.gpui()).text_color(colors.foreground.gpui())
            }
            None => self.row().text_color(self.a.palette().ink.gpui()),
        };
        row.id(id)
            .test_support()
            .role(Role::ListItem)
            .aria_label(name)
            .when_some(frame, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity))
            .child(div().flex_none().w(self.character).child(change.sign()))
            .child(text)
            .into_any_element()
    }

    /// The place opposite a line that only the other side has.
    pub fn gap(&self) -> AnyElement {
        self.row().into_any_element()
    }

    /// The lines under `label`, all as wide as the longest and never narrower than the space they
    /// are given. They scroll sideways, by the arrow keys too.
    pub fn list(
        &self,
        id: ElementId,
        label: SharedString,
        body: SpecSlot,
        lines: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (scroll, focus) = window
            .use_keyed_state((id.clone(), "scroll"), cx, |_, cx| (ScrollHandle::new(), cx.focus_handle().tab_stop(true)))
            .read(cx)
            .clone();
        let ring = (focus.is_focused(window) && window.last_input_was_keyboard()).then(|| self.a.workspace_colors().focus.gpui());
        let (handle, step) = (scroll.clone(), self.a.spatial().control_height_md());
        div()
            .id(id.clone())
            .test_support()
            .role(Role::List)
            .aria_label(label)
            .track_focus(&focus)
            .relative()
            .w_full()
            .min_w_0()
            .on_key_down(move |event, window, cx| {
                if scroll_key(&handle, ScrollAreaOrientation::Horizontal, step, event) {
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .child(
                div()
                    .id((id, "lines"))
                    .w_full()
                    .flex()
                    .overflow_x_scroll()
                    .track_scroll(&scroll)
                    .child(body.apply(div(), self.a).flex_none().min_w_full().flex().flex_col().children(lines)),
            )
            .when_some(ring, |list, ring| list.child(div().absolute().inset_0().border_2().border_color(ring)))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_lines_are_told_apart_and_keep_their_number_as_others_join() {
        assert_eq!(numbered(["a", "b", "a"]), [("a", 0), ("b", 0), ("a", 1)]);
        assert_eq!(numbered(["new", "a", "b", "a"])[1..], [("a", 0), ("b", 0), ("a", 1)]);
    }
}
