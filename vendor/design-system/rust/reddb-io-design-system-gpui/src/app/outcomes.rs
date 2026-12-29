//! What stands where something ended or failed, as the web's OutcomeScreen and ErrorBoundary.

use crate::base::{
    Button, FieldSize, Heading, IllustrationAsset, StateIllustration, StateIllustrationSize, illustrations, motion,
    prose_measure, spec_sizes::field_step,
};
use crate::{
    Appearance, TextRole, TypeRole as _, specs::error_boundary as error_boundary_spec,
    specs::outcome_screen as outcome_screen_spec,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _,
};
use std::rc::Rc;

/// How something ended: done, or in a failure to explain or recover from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Success,
    Error,
}

/// The result of something that ended, alone on its region: the artwork, the title, what
/// happened and the way on, centred in one column, as the web's OutcomeScreen.
///
/// An outcome that takes another's place (a retry that worked) comes in as a new row does.
#[derive(IntoElement)]
pub struct OutcomeScreen {
    appearance: Appearance,
    id: ElementId,
    outcome: Outcome,
    title: SharedString,
    description: Option<SharedString>,
    note: Option<SharedString>,
    full_page: bool,
    heading_level: u8,
    size: FieldSize,
    illustration: Option<&'static IllustrationAsset>,
    identity: Option<AnyElement>,
    actions: crate::Children,
}

impl OutcomeScreen {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        outcome: Outcome,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            outcome,
            title: title.into(),
            description: None,
            note: None,
            full_page: true,
            heading_level: 1,
            size: FieldSize::default(),
            illustration: None,
            identity: None,
            actions: crate::Children::new(),
        }
    }

    /// What happened and, when it helps, what to do next.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Extra guidance under the actions, such as whether the window can be closed.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Fills the window, for a screen that stands alone (the default). `false` fills its parent.
    pub fn full_page(mut self, full_page: bool) -> Self {
        self.full_page = full_page;
        self
    }

    /// Outline depth of the title, 1 by default.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level;
        self
    }

    /// The size of the artwork, the text, the space and the screen's own controls, relative to
    /// Density. Defaults to `Md`. Set it before [`Self::action_with`], which builds at once.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The artwork, in place of the one the outcome brings.
    pub fn illustration(mut self, illustration: &'static IllustrationAsset) -> Self {
        self.illustration = Some(illustration);
        self
    }

    /// The product's own mark, above the artwork.
    pub fn identity(mut self, identity: impl IntoElement) -> Self {
        self.identity = Some(identity.into_any_element());
        self
    }

    /// Builds a control at the screen's own size.
    pub fn action_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let controls = self.appearance.form_controls().with_control_size(self.size.controls());
        self.action(build(&controls))
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    /// The ways on, in order.
    pub fn actions(mut self, elements: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions.extend(elements.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for OutcomeScreen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = outcome_screen_spec::resolve(outcome_screen_spec::Props {
            size: field_step!(outcome_screen_spec, self.size),
        });
        let measure = prose_measure(a, window);
        let art = self.illustration.unwrap_or(match self.outcome {
            Outcome::Success => &illustrations::OPERATION_COMPLETE,
            Outcome::Error => &illustrations::OPERATION_FAILED,
        });
        let art_size = match self.size {
            FieldSize::Xs => StateIllustrationSize::Sm,
            FieldSize::Sm => StateIllustrationSize::Md,
            FieldSize::Md | FieldSize::Lg => StateIllustrationSize::Lg,
            FieldSize::Xl => StateIllustrationSize::Xl,
        };
        let arrival = motion::text_arrival(
            ElementId::from((self.id.clone(), "content")),
            &format!("{:?} {}", self.outcome, self.title),
            a,
            window,
            cx,
        );
        let content = slots
            .content
            .apply(div(), a)
            .max_w(measure)
            .when_some(arrival, |content, frame| content.relative().top(frame.offset).opacity(frame.opacity))
            .children(self.identity.map(|identity| slots.identity.apply(div(), a).child(identity)))
            .child(StateIllustration::new(a, art).size(art_size))
            .child(
                Heading::new(a, self.title.clone())
                    .id((self.id.clone(), "title"))
                    .level(self.heading_level)
                    .role(slots.title.resolve_role(a).unwrap_or(TextRole::Title)),
            )
            .children(
                self.description
                    .map(|description| slots.description.apply_text(div(), a).max_w_full().child(description)),
            )
            .when(!self.actions.is_empty(), |content| {
                content.child(slots.actions.apply(div(), a).children(self.actions))
            })
            .children(self.note.map(|note| slots.note.apply_text(div(), a).max_w_full().child(note)));
        let height = window.viewport_size().height;
        slots
            .root
            .apply(div(), a)
            .map(|root| if self.full_page { root.min_h(height) } else { root.min_h_full() })
            .bg(a.palette().canvas.gpui())
            .type_role(a, TextRole::Body)
            .text_color(a.palette().ink.gpui())
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title)
            .child(content)
    }
}

/// What stands where a failed region was: a title, what to do and the control that tries again,
/// as the web's ErrorBoundary. The application decides when a region failed and draws this in
/// its place.
///
/// A retry that fails again puts the same words in the same place: they come in anew when the
/// control is pressed, so the person sees that it was tried.
#[derive(IntoElement)]
pub struct ErrorBoundary {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: SharedString,
    retry_label: SharedString,
    size: FieldSize,
    on_retry: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ErrorBoundary {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: "This section could not be displayed".into(),
            description: "Try again to recover this section.".into(),
            retry_label: "Try again".into(),
            size: FieldSize::default(),
            on_retry: None,
        }
    }

    /// A safe title; never the text of the failure itself.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// A safe line that says what the person can do.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// The words on the control that tries again.
    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// The size of the text, the space and the control, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_retry(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ErrorBoundary {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let slots = error_boundary_spec::resolve(error_boundary_spec::Props {
            size: field_step!(error_boundary_spec, self.size),
        });
        let tries = window.use_keyed_state((self.id.clone(), "tries"), cx, |_, _| 0usize);
        let tried = tries.read(cx).to_string();
        let arrival =
            motion::text_arrival(ElementId::from((self.id.clone(), "notice")), &tried, a, window, cx);
        slots
            .root
            .apply(div(), a)
            .when_some(arrival, |root, frame| root.relative().top(frame.offset).opacity(frame.opacity))
            .type_role(a, TextRole::Body)
            .text_color(a.palette().ink.gpui())
            .id(self.id.clone())
            .test_support()
            .role(Role::Alert)
            .aria_label(self.title.clone())
            .child(slots.title.apply_text(div(), a).max_w_full().child(self.title))
            .child(slots.description.apply_text(div(), a).max_w_full().child(self.description))
            .when_some(self.on_retry, |root, retry| {
                root.child(
                    Button::new(a, (self.id, "retry"), self.retry_label).size(self.size.controls()).on_click(
                        move |event, window, cx| {
                            tries.update(cx, |tries, cx| {
                                *tries += 1;
                                cx.notify();
                            });
                            retry(event, window, cx);
                        },
                    ),
                )
            })
    }
}
