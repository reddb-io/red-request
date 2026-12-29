//! What the App and Data kits share under their own components.
use super::motion::{focus_ring, transition_progress};
use super::{
    Alert, Button, ButtonVariant, CollectionState, ContentState, ContentStateKind, FieldSize, Link, LoadingIndicator, LoadingIndicatorSize,
    SkeletonShape, StatusIndicator, Tone, spec_sizes::field_step, status_base,
};
use crate::{Appearance, ControlSize, IconName, TextRole, kerned, specs::{SpecSlot, alert as alert_spec}};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, Entity, EntityId, FontWeight, InteractiveElement as _, IntoElement,
    KeyboardButton, ParentElement as _, Pixels, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Subscription, TestSupportExt as _, TextRun, Transformation, Window, accesskit::Toggled, base::ObservedElement, div, font, px,
    radians,
};
use std::{f32::consts::PI, rc::Rc};

/// A part tests can find.
pub(crate) type Block = ObservedElement<Stateful<Div>>;

/// Words for assistive technology alone, spoken when they change.
pub(crate) fn spoken(id: ElementId, words: SharedString) -> impl IntoElement {
    div().id(id).absolute().size(px(0.)).role(Role::Status).aria_label(words).test_support()
}

/// A text in the role and the face its Spec gives it, in as many lines as it needs.
pub(crate) fn words(a: &Appearance, slot: SpecSlot) -> Div {
    let role = slot.resolve_role(a).unwrap_or(TextRole::Body);
    slot.apply_text(div(), a).font_family(a.text_family(role))
}

/// Sends a form.
pub(crate) type Submit = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a form does when Enter is pressed in one of its fields, as a browser's form.
#[derive(Default)]
pub(crate) struct Enter {
    submit: Option<Submit>,
    heard: Vec<(EntityId, Subscription)>,
}

impl Enter {
    /// Hears each of these inputs once, and none that left.
    pub(crate) fn hear(enter: &Entity<Self>, submit: Option<Submit>, inputs: &[Entity<InputState>], window: &mut Window, cx: &mut App) {
        enter.update(cx, |enter, cx| {
            enter.submit = submit;
            enter.heard.retain(|(heard, _)| inputs.iter().any(|input| input.entity_id() == *heard));
            for input in inputs {
                if enter.heard.iter().any(|(heard, _)| *heard == input.entity_id()) {
                    continue;
                }
                let heard = cx.subscribe_in(input, window, |enter: &mut Enter, _, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. })
                        && let Some(submit) = enter.submit.clone()
                    {
                        submit(window, cx);
                    }
                });
                enter.heard.push((input.entity_id(), heard));
            }
        });
    }
}

/// A title in the role its Spec gives it, a link where it leads somewhere.
pub(crate) fn linked_heading(
    a: &Appearance,
    slot: SpecSlot,
    id: ElementId,
    level: u8,
    name: SharedString,
    href: Option<SharedString>,
    open: Option<Open>,
) -> Div {
    let role = slot.resolve_role(a).unwrap_or(TextRole::Heading);
    let heading = div().id((id.clone(), "heading")).role(Role::Heading).aria_level(level as usize).aria_label(name.clone());
    let heading = match href {
        Some(href) => {
            let link = Link::new(a, (id, "open"), name, href, move |href, _, window, cx| match &open {
                Some(open) => open(href, window, cx),
                None => cx.open_url(href),
            });
            heading.flex().child(match slot.weight {
                Some(_) => link.role(role).weight(FontWeight::MEDIUM),
                None => link.role(role),
            })
        }
        None => heading.child(name),
    };
    slot.apply_text(a.text(role), a).min_w_0().child(heading)
}

/// The web's `quietControl` around the caller's own content: no ground at rest, the hover
/// fill, and the selected surface with medium weight.
pub(crate) fn quiet(
    a: &Appearance,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    selected: Option<bool>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Block {
    let p = a.palette();
    let on = selected == Some(true);
    let (ink, hover, focus) = (p.ink.gpui(), p.hover.gpui(), a.workspace_colors().focus.gpui());
    div()
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(name)
        .when_some(selected, |control, on| control.aria_toggled(if on { Toggled::True } else { Toggled::False }))
        .tab_index(0)
        .cursor_pointer()
        .map(|control| {
            if on {
                control.bg(p.selected.gpui()).text_color(ink).font_weight(FontWeight::MEDIUM)
            } else {
                control.text_color(p.muted.gpui()).hover(move |style| style.bg(hover).text_color(ink))
            }
        })
        .focus_visible(move |style| focus_ring(style, focus))
        .on_click(move |_, window, cx| on_click(window, cx))
}

/// How far a [`Chevron`] turns as what it stands for opens.
#[derive(Clone, Copy)]
pub(crate) enum Turn {
    /// Along the line while closed and down once open, as in a tree.
    Quarter,
    /// Down while closed and up once open, as on a header.
    Half,
}

impl Turn {
    /// The glyph `turned` of the way to open, and how far it is rotated. At rest it is the glyph
    /// that points there, with no rotation.
    fn at(self, turned: f32) -> (IconName, Option<f32>) {
        let (closed, open, angle) = match self {
            Self::Quarter => (IconName::ChevronRight, IconName::ChevronDown, PI / 2.),
            Self::Half => (IconName::ChevronDown, IconName::ChevronUp, PI),
        };
        if turned == 0. {
            (closed, None)
        } else if turned == 1. {
            (open, None)
        } else {
            (closed, Some(angle * turned))
        }
    }
}

/// The mark of what opens and closes. It turns as the web's rotated chevron does, on
/// `--reddb-easing-spring` over `--reddb-motion-press-duration`. It is simply there on the first
/// render, and turns at once at calm or with reduced motion.
#[derive(IntoElement)]
pub(crate) struct Chevron {
    appearance: Appearance,
    id: ElementId,
    open: bool,
    turn: Turn,
    size: Pixels,
}

impl Chevron {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, open: bool, turn: Turn, size: Pixels) -> Self {
        Self { appearance: appearance.clone(), id: id.into(), open, turn, size }
    }
}

impl RenderOnce for Chevron {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let turned = transition_progress(self.id, self.open, a.motion_spec().press_duration_ms, &a, window, cx);
        let (icon, angle) = self.turn.at(turned);
        let icon = icon.render(self.size);
        match angle {
            Some(angle) => icon.transform(Transformation::rotate(radians(angle))),
            None => icon,
        }
    }
}

/// Follows an address inside the application.
pub(crate) type Open = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// A link around the caller's own content, the web's `quietControl` on an anchor: no ground
/// at rest, the hover fill, in full ink. Without `open` the system opens the address.
pub(crate) fn destination(
    a: &Appearance,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    href: SharedString,
    open: Option<Open>,
) -> Block {
    destination_over(a, id, name, href, open, a.palette().hover.gpui())
}

/// [`destination`] with the fill it takes under the pointer, for a current one that keeps its own.
pub(crate) fn destination_over(
    a: &Appearance,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    href: SharedString,
    open: Option<Open>,
    hover: gpui_kit::Hsla,
) -> Block {
    let (ink, focus) = (a.palette().ink.gpui(), a.workspace_colors().focus.gpui());
    div()
        .id(id)
        .test_support()
        .role(Role::Link)
        .aria_label(name)
        .tab_index(0)
        .cursor_pointer()
        .text_color(ink)
        .hover(move |style| style.bg(hover))
        .focus_visible(move |style| focus_ring(style, focus))
        .on_click(move |event, window, cx| {
            // Space scrolls a page; only Enter follows a link.
            if matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Space) {
                return;
            }
            match &open {
                Some(open) => open(&href, window, cx),
                None => cx.open_url(&href),
            }
        })
}

/// The web throws for contradictory data. A window has no error page to fall back to, so
/// the chart keeps its place and says what is wrong.
pub(crate) fn refusal(a: &Appearance, id: ElementId, label: SharedString, reason: impl Into<SharedString>) -> AnyElement {
    a.text(TextRole::Caption)
        .id(id)
        .test_support()
        .role(Role::Group)
        .aria_label(label)
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .min_h(a.spatial().control_height_md() * 3.)
        .p(a.spatial().inset_sm())
        .text_color(a.palette().muted.gpui())
        .child(reason.into())
        .into_any_element()
}

/// How wide an element came out in the last frame, for a layout that answers to its own width.
pub(crate) fn own_width(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Option<Pixels>> {
    window.use_keyed_state((id.clone(), "own-width"), cx, |_, _| None)
}

/// Keeps the width this element comes out at in `width`.
pub(crate) fn measured<E: gpui_kit::base::ElementExt>(element: E, width: Entity<Option<Pixels>>) -> E {
    element.on_prepaint(move |bounds, _, cx| {
        let now = Some(bounds.size.width);
        if *width.read(cx) != now {
            width.update(cx, |width, cx| {
                *width = now;
                cx.notify();
            });
        }
    })
}

fn face(a: &Appearance, role: TextRole, weight: Option<FontWeight>) -> gpui_kit::Font {
    let mut face = font(a.text_family(role));
    face.features = kerned();
    if let Some(weight) = weight.or(a.text_weight(role)) {
        face.weight = weight;
    }
    face
}

/// How wide the widest word of this role is: the web's `min-content`, below which a text breaks
/// inside a word. A layout with a sibling to send to the next line keeps this much.
pub(crate) fn word_width(a: &Appearance, role: TextRole, weight: Option<FontWeight>, text: &str, window: &Window) -> Pixels {
    let words = text.split_whitespace().map(|word| {
        let run = TextRun { len: word.len(), font: face(a, role, weight), ..Default::default() };
        window.text_system().shape_line(word.to_owned().into(), a.text_size(role), &[run], None).width
    });
    px(words.fold(0., |widest, word| word.as_f32().max(widest)).ceil())
}

/// How tall a text of this role is once wrapped to `width`. Nothing has no height.
pub(crate) fn text_height(a: &Appearance, role: TextRole, weight: Option<FontWeight>, text: &SharedString, width: Pixels, window: &Window) -> Pixels {
    lines_height(a, role, weight, (a.text_size(role), a.text_line_height(role)), text, width, window)
}

/// [`text_height`] for a text whose size and line are not the role's own, such as a larger field's.
pub(crate) fn lines_height(
    a: &Appearance,
    role: TextRole,
    weight: Option<FontWeight>,
    (size, line): (Pixels, Pixels),
    text: &SharedString,
    width: Pixels,
    window: &Window,
) -> Pixels {
    if text.is_empty() {
        return px(0.);
    }
    let run = TextRun { len: text.len(), font: face(a, role, weight), ..Default::default() };
    let lines = window.text_system().shape_text(text.clone(), size, &[run], Some(width), None);
    lines.map_or(line, |lines| lines.iter().map(|text| text.size(line).height).fold(px(0.), |sum, line| sum + line))
}

/// Where a line of this role sets its letters, from the top of the line. The layout aligns
/// boxes and knows nothing of the text in them, so a row that a browser sets on one baseline
/// starts its texts at the top and lowers each by what it is short of the lowest.
pub(crate) fn text_base(a: &Appearance, role: TextRole, family: SharedString, window: &Window) -> Pixels {
    line_base(family, a.text_size(role), a.text_line_height(role), window)
}

/// [`text_base`] for a text on a line of its own, such as a tight one.
pub(crate) fn line_base(family: SharedString, size: Pixels, line: Pixels, window: &Window) -> Pixels {
    let text = window.text_system();
    text.baseline_offset(text.resolve_font(&font(family)), size, line)
}

/// [`text_base`] for a Button of this size, whose label stands in the middle of its height.
pub(crate) fn button_base(a: &Appearance, size: ControlSize, window: &Window) -> Pixels {
    let small = matches!(size, ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm);
    let role = if small { TextRole::Caption } else { a.label_role() };
    line_base(a.text_family(role), a.text_size(role), a.control_height(Some(size)), window)
}

/// A name set in `role` and its state at `size` on one baseline, apart where they fit and one
/// under the other where they do not.
pub(crate) fn named_state(
    a: &Appearance,
    name: Div,
    role: TextRole,
    state: StatusIndicator,
    size: FieldSize,
    gap: Pixels,
    window: &Window,
) -> Div {
    let (letters, mark) = (text_base(a, role, a.text_family(role), window), status_base(a, size));
    let line = letters.max(mark);
    div()
        .flex()
        .flex_wrap()
        .min_w_0()
        .items_start()
        .justify_between()
        .gap(gap)
        .child(name.mt(line - letters))
        .child(div().min_w_0().max_w_full().mt(line - mark).child(state.size(size)))
}

type Retry = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A collection's request and its words, as the web's `state`, `errorMessage`, `retryLabel`,
/// `loadingRows` and `onretry`, at the collection's size.
pub(crate) struct Request {
    pub size: FieldSize,
    pub state: CollectionState,
    pub error: SharedString,
    pub retry: SharedString,
    pub refreshing: SharedString,
    pub rows: usize,
    pub on_retry: Option<Retry>,
}

impl Request {
    pub fn new(error: &'static str) -> Self {
        Self {
            size: FieldSize::default(),
            state: CollectionState::Ready,
            error: error.into(),
            retry: "Retry".into(),
            refreshing: "Refreshing".into(),
            rows: 5,
            on_retry: None,
        }
    }

    fn message(&self) -> SharedString {
        match &self.state {
            CollectionState::Error(message) if !message.is_empty() => message.clone(),
            _ => self.error.clone(),
        }
    }

    /// The failure over what was loaded before it, with its retry inside the alert.
    fn failure(&self, a: &Appearance, id: &ElementId, items: usize) -> Option<Alert> {
        self.state.view(items).stale.then(|| {
            let retry = self.on_retry.clone().map(|retry| {
                Button::new(a, (id.clone(), "retry"), self.retry.clone())
                    .size(self.size.header())
                    .variant(ButtonVariant::Secondary)
                    .on_click(move |event, window, cx| retry(event, window, cx))
            });
            let failure = Alert::new(a, (id.clone(), "stale"), self.message()).tone(Tone::Danger).size(field_step!(alert_spec, self.size));
            retry.into_iter().fold(failure, Alert::action)
        })
    }

    /// What the Data kit says over the items it keeps: the failure, and its retry on the line.
    pub fn stale(&self, a: &Appearance, id: &ElementId, items: usize) -> Option<Div> {
        self.failure(a, id, items).map(|failure| div().w_full().child(failure.inline()))
    }

    /// What stands where the items would.
    pub fn placeholder(&self, a: &Appearance, id: &ElementId, empty: impl Into<SharedString>, items: usize) -> Option<ContentState> {
        let kind = match self.state.view(items).placeholder? {
            ContentStateKind::Error(_) => ContentStateKind::Error(self.message()),
            kind => kind,
        };
        let content = ContentState::new(a, (id.clone(), "state"), kind)
            .size(self.size)
            .shape(SkeletonShape::List)
            .rows(self.rows)
            .empty_title(empty)
            .retry_label(self.retry.clone());
        Some(match self.on_retry.clone() {
            Some(retry) => content.on_retry(move |event, window, cx| retry(event, window, cx)),
            None => content,
        })
    }

    /// What a list says over the items it keeps, the web's `ListFeedback`: the failure of the
    /// last request with its retry, or that another is under way.
    pub fn over(&self, a: &Appearance, id: &ElementId, items: usize) -> Option<Div> {
        let said = if let Some(failure) = self.failure(a, id, items) {
            div().w_full().child(failure)
        } else if self.refreshing(items) {
            div().flex().child(self.loading(a, id))
        } else {
            return None;
        };
        Some(said.mb(a.spatial().gap_md()))
    }

    /// The words and the mark of another load, at the web's `coreControlSize` of the step its
    /// controls take.
    pub fn loading(&self, a: &Appearance, id: &ElementId) -> LoadingIndicator {
        LoadingIndicator::new(a, (id.clone(), "refreshing"), self.refreshing.clone()).size(match self.size {
            FieldSize::Xs | FieldSize::Sm | FieldSize::Md => LoadingIndicatorSize::Small,
            FieldSize::Lg => LoadingIndicatorSize::Medium,
            FieldSize::Xl => LoadingIndicatorSize::Large,
        })
    }

    /// Loading again while the items stay.
    pub fn refreshing(&self, items: usize) -> bool {
        self.state == CollectionState::Refreshing && self.state.view(items).placeholder.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chevron_at_rest_is_the_glyph_that_points_there_and_turns_from_the_closed_one() {
        let half = Turn::Half;
        assert!(matches!(half.at(0.), (IconName::ChevronDown, None)));
        assert!(matches!(half.at(1.), (IconName::ChevronUp, None)));
        assert!(matches!(half.at(0.5), (IconName::ChevronDown, Some(angle)) if (angle - PI / 2.).abs() < 1e-6));
        let quarter = Turn::Quarter;
        assert!(matches!(quarter.at(0.), (IconName::ChevronRight, None)));
        assert!(matches!(quarter.at(1.), (IconName::ChevronDown, None)));
        // The press curve gives a little at its end, past the quarter turn.
        assert!(matches!(quarter.at(1.1), (IconName::ChevronRight, Some(angle)) if angle > PI / 2.));
    }
}
