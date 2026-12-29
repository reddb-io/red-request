use super::{FieldSize, disclosure::header_glyph, parts::{Chevron, Turn}, roving::RovingFocus, spec_sizes::field_step};
use crate::{
    Appearance, TextRole, TypeRole as _,
    specs::{SpecSlot, accordion as accordion_spec},
};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    TestSupportExt as _, Window,
    base::{Accordion as KitAccordion, AccordionHeader, AccordionTrigger, Button},
    div,
    prelude::FluentBuilder,
    px,
};
use std::rc::Rc;

type Change = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// How a page's questions read: what a question and its answer look like, and how wide an answer
/// runs.
#[derive(Clone, Copy)]
struct Questions {
    measure: Pixels,
    question: SpecSlot,
    answer: SpecSlot,
}

/// An accordion section with application-owned panel content.
pub struct AccordionItem {
    value: SharedString,
    label: SharedString,
    panel: AnyElement,
    disabled: bool,
}

impl AccordionItem {
    /// Creates a section whose value must be unique within its accordion.
    pub fn new(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        panel: impl IntoElement,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            panel: panel.into_any_element(),
            disabled: false,
        }
    }

    /// Prevents changes from this header and skips it when moving focus.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// An accordion with controlled single or multiple expansion.
#[derive(IntoElement)]
pub struct Accordion {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<AccordionItem>,
    open: Vec<SharedString>,
    multiple: bool,
    disabled: bool,
    heading_level: u8,
    size: FieldSize,
    questions: Option<Questions>,
    on_change: Option<Change>,
}

impl Accordion {
    /// Creates a named accordion with every section initially collapsed.
    /// Header IDs combine the accordion ID and the section value.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = AccordionItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            open: Vec::new(),
            multiple: false,
            disabled: false,
            heading_level: 3,
            size: FieldSize::default(),
            questions: None,
            on_change: None,
        }
    }

    /// Allows more than one section to remain expanded.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Supplies the expanded values. Single expansion uses the last matching value.
    pub fn open(mut self, open: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.open = open.into_iter().map(Into::into).collect();
        self
    }

    /// Disables all headers and keeps expanded content visible.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The headers' level in the outline, one below the heading over them; 3 by default.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Sizes the headers and the answers together, relative to Density. `Md` by default, under
    /// headers as tall as an `Sm` control.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Reads as questions and answers, on the web Faq's Spec: headers that wrap, in the type and
    /// the room `question` gives them, and `answer`s no wider than `measure`.
    #[allow(dead_code)] // Only the Marketing kit asks for it.
    pub(crate) fn questions(mut self, measure: Pixels, question: SpecSlot, answer: SpecSlot) -> Self {
        self.questions = Some(Questions { measure, question, answer });
        self
    }

    /// Requests the next expanded values. Store them in the owning view and redraw.
    pub fn on_change(
        mut self,
        change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let palette = appearance.palette();
        let slots = accordion_spec::resolve(accordion_spec::Props { size: field_step!(accordion_spec, self.size) });
        let glyph = header_glyph(appearance, self.size, false);
        let rule = appearance
            .system
            .tokens
            .measure_colors(appearance.scheme())
            .muted_surface
            .gpui();
        let enabled = self
            .items
            .iter()
            .filter(|item| !self.disabled && !item.disabled)
            .map(|item| item.value.clone())
            .collect();
        let focus = window
            .use_keyed_state((self.id.clone(), "accordion-focus"), cx, |_, _| {
                RovingFocus::default()
            })
            .read(cx)
            .prepare(enabled, None, cx);
        let mut open: Vec<_> = self
            .open
            .into_iter()
            .filter(|value| self.items.iter().any(|item| &item.value == value))
            .collect();
        if !self.multiple && open.len() > 1 {
            open.drain(..open.len() - 1);
        }
        let count = self.items.len();
        let question = self.questions.map(|questions| questions.question);
        let beside = question.and_then(|question| question.resolve_gap(appearance)).unwrap_or(appearance.spatial().gap_md());
        let sections = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let expanded = open.contains(&item.value);
                let id = ElementId::from((self.id.clone(), item.value.to_string()));
                let disabled = self.disabled || item.disabled;
                // A section opened after it was seen closed unfolds, as the web `data-unfold`.
                let unfolded = super::motion::unfold_progress((id.clone(), "panel"), expanded, appearance, window, cx);
                let heading = ElementId::from((id.clone(), "heading"));
                let label = item.label.clone();
                let chevron = Chevron::new(appearance, (id.clone(), "chevron"), expanded, Turn::Half, glyph);
                let contents = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .gap(beside)
                    .child(match question {
                        Some(_) => div().min_w_0().child(item.label),
                        None => div().min_w_0().truncate().child(item.label),
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_color(palette.muted.gpui())
                            .child(chevron),
                    );
                let header = if disabled {
                    div()
                        .id(heading)
                        .role(Role::Heading)
                        .aria_level(self.heading_level as usize)
                        .child(
                            header_style(
                                Button::new(id.clone())
                                    .disabled(true)
                                    .accessibility_label(label.clone())
                                    .aria_expanded(expanded),
                                appearance,
                                &slots.trigger,
                                question,
                                expanded,
                            )
                            .opacity(0.5)
                            .cursor_not_allowed()
                            .child(contents),
                        )
                        .into_any_element()
                } else {
                    let change = self.on_change.clone();
                    let value = item.value;
                    let handles = focus.target(value.clone());
                    let trigger = AccordionTrigger::new(id.clone())
                        .open(expanded)
                        .aria_label(label.clone())
                        .when_some(handles, |trigger, (handle, _)| {
                            trigger.track_focus(&handle.clone().tab_stop(true))
                        })
                        .when_some(change, |trigger, change| {
                            let open = open.clone();
                            trigger.on_change(move |expand, _, window, cx| {
                                let mut next = if self.multiple {
                                    open.clone()
                                } else {
                                    Vec::new()
                                };
                                next.retain(|current| current != &value);
                                if expand {
                                    next.push(value.clone());
                                }
                                change(&next, window, cx);
                            })
                        });
                    let focus_color = appearance.workspace_colors().focus.gpui();
                    let (hover, ink) = (palette.hover.gpui(), palette.ink.gpui());
                    AccordionHeader::new(
                        header_style(trigger, appearance, &slots.trigger, question, expanded)
                            .cursor_pointer()
                            .hover(move |style| style.bg(hover).text_color(ink))
                            .focus_visible(move |style| super::motion::focus_ring(style, focus_color))
                            .child(contents),
                    )
                    .id(heading)
                    .level(self.heading_level as usize)
                    .into_any_element()
                };
                div()
                    .min_w_0()
                    .border_color(rule)
                    .when(index + 1 < count, |section| section.border_b_1())
                    .child(header)
                    .when(expanded, |section| {
                        let body = appearance.text(TextRole::Body);
                        let panel = match self.questions {
                            Some(Questions { measure, answer, .. }) => answer.apply_text(body, appearance).max_w(measure),
                            None => slots.content.apply_text(body, appearance),
                        };
                        let panel = panel
                            .id((id.clone(), "panel"))
                            .test_support()
                            .role(Role::Region)
                            .aria_label(label)
                            .child(item.panel);
                        section.child(super::motion::unfold(panel, unfolded))
                    })
            })
            .collect::<Vec<_>>();
        KitAccordion::new(self.id)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .min_w_0()
            .border_y_1()
            .border_color(rule)
            .on_key_down(move |event, window, cx| {
                if !event.keystroke.modifiers.modified() {
                    focus.move_focus(Axis::Vertical, event, window, cx);
                }
            })
            .children(sections)
    }
}

/// A header on its Spec's height and type, or on the ones a page gives its `question`s. As the
/// web's ghost Button, a closed header is muted until it opens or the pointer is over it.
fn header_style<T: Styled + FluentBuilder>(
    control: T,
    appearance: &Appearance,
    slot: &SpecSlot,
    question: Option<SpecSlot>,
    expanded: bool,
) -> T {
    let palette = appearance.palette();
    let own = question.as_ref().unwrap_or(slot);
    let role = own.resolve_role(appearance).unwrap_or(appearance.label_role());
    let floor = own.resolve_min_height(appearance).unwrap_or(appearance.spatial().control_height_sm());
    let line = own.resolve_line_height(appearance);
    let family = if question.is_some() { appearance.text_family(role) } else { appearance.sans_family() };
    control
        .flex()
        .items_center()
        .w_full()
        .min_h(floor)
        // The web trigger is a Button, whose clear 1px border stands around the words.
        .px(px(1.))
        .when_some(question, |control, question| control.py(question.resolve_padding_y(appearance) + px(1.)))
        .font_family(family)
        .type_role(appearance, role)
        .when_some(line, |control, line| control.line_height(line))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if question.is_some() || expanded { palette.ink.gpui() } else { palette.muted.gpui() })
}
