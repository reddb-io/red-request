//! One turn of a conversation, and the question an agent asks before it acts, as the web's
//! `ChatMessage` and `ApprovalPrompt`.
use crate::base::spec_sizes::field_step;
use crate::base::{
    Avatar, AvatarSize, Button, ButtonVariant, FieldSize, ListGap, MediaObject, Tone, a11y_state::A11yStateExt as _, feedback,
    motion, parts::spoken,
};
use crate::{Appearance, Plane, on_plane, specs::approval_prompt as approval_spec, specs::chat_message as chat_spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, ImageSource, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::rc::Rc;

/// The text to follow for a part that is there or not, so it comes in as a new row does when it
/// joins what is already drawn.
fn presence(there: bool) -> &'static str {
    if there { "there" } else { "" }
}

/// Who speaks in a turn, matching Web `ChatMessageSpeaker`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChatMessageSpeaker {
    #[default]
    User,
    /// A model or an agent, whose turn reads on a quiet surface.
    Assistant,
    System,
}

/// Where a turn stands, matching Web `ChatMessageStatus`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChatMessageStatus {
    #[default]
    Complete,
    /// The reply is coming in: the turn is busy, and its end is announced once.
    Streaming,
    /// The turn failed, and offers another try.
    Error,
    /// The person stopped it.
    Cancelled,
}

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// One authored turn: the author's Avatar beside who said it and when, what they said (the
/// children, which the caller renders) and what can be done with it.
#[derive(IntoElement)]
pub struct ChatMessage {
    appearance: Appearance,
    id: ElementId,
    author: SharedString,
    time: Option<SharedString>,
    avatar_src: Option<ImageSource>,
    avatar_fallback: Option<SharedString>,
    speaker: ChatMessageSpeaker,
    status: ChatMessageStatus,
    size: FieldSize,
    retry_label: SharedString,
    cancelled_label: SharedString,
    actions: Option<AnyElement>,
    children: crate::Children,
    on_retry: Option<Act>,
}

impl ChatMessage {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, author: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            author: author.into(),
            time: None,
            avatar_src: None,
            avatar_fallback: None,
            speaker: ChatMessageSpeaker::User,
            status: ChatMessageStatus::Complete,
            size: FieldSize::Md,
            retry_label: "Retry".into(),
            cancelled_label: "Stopped".into(),
            actions: None,
            children: crate::Children::new(),
            on_retry: None,
        }
    }

    /// When it was said, in the application's words.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// The author's portrait. Without one the Avatar shows its fallback.
    pub fn avatar_src(mut self, source: impl Into<ImageSource>) -> Self {
        self.avatar_src = Some(source.into());
        self
    }

    /// What the Avatar shows without a portrait, in place of the author's initials.
    pub fn avatar_fallback(mut self, fallback: impl Into<SharedString>) -> Self {
        self.avatar_fallback = Some(fallback.into());
        self
    }

    pub fn speaker(mut self, speaker: ChatMessageSpeaker) -> Self {
        self.speaker = speaker;
        self
    }

    pub fn status(mut self, status: ChatMessageStatus) -> Self {
        self.status = status;
        self
    }

    /// The size of the turn: its Avatar, its text, the space between its parts and, one step
    /// below, its actions, relative to Density. Defaults to `Md`. Set it before `actions_with`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    /// The note on a turn the person stopped.
    pub fn cancelled_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancelled_label = label.into();
        self
    }

    /// Destinations and controls after the body.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Builds the actions with an appearance whose controls stand one step below the turn's size,
    /// level with Retry.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let actions = build(&self.appearance.with_control_size(self.size.header()));
        self.actions(actions)
    }

    /// Offers another try on a turn that failed.
    pub fn on_retry(mut self, retry: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(retry));
        self
    }
}

/// What was said.
impl ParentElement for ChatMessage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatMessage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        // The Spec owns each size's type roles and the space between the parts, and the quiet
        // surface an assistant's turn reads on.
        let slots = chat_spec::resolve(chat_spec::Props {
            size: field_step!(chat_spec, self.size),
            speaker: match self.speaker {
                ChatMessageSpeaker::User => chat_spec::Speaker::User,
                ChatMessageSpeaker::Assistant => chat_spec::Speaker::Assistant,
                ChatMessageSpeaker::System => chat_spec::Speaker::System,
            },
        });

        // One announcement when a streamed turn completes, never token by token.
        let status = self.status;
        let told = window.use_keyed_state(part("told"), cx, |_, _| (status, SharedString::default()));
        let author = self.author.clone();
        let words = told.update(cx, |told, _| {
            if told.0 == ChatMessageStatus::Streaming && status == ChatMessageStatus::Complete {
                told.1 = format!("{author} finished replying.").into();
            }
            told.0 = status;
            told.1.clone()
        });

        // What the end of a turn brings (the note that it was stopped, the way to try again, its
        // actions) comes in as a new row does. A turn already over is simply there.
        let stopped = status == ChatMessageStatus::Cancelled;
        let retry = self.on_retry.filter(|_| status == ChatMessageStatus::Error);
        let offers = retry.is_some() || self.actions.is_some();
        let noted = motion::text_arrival(part("note-in"), presence(stopped), a, window, cx);
        let offered = motion::text_arrival(part("actions-in"), presence(offers), a, window, cx);

        let (avatar, gap) = match self.size {
            FieldSize::Xs => (AvatarSize::ExtraSmall, ListGap::Sm),
            FieldSize::Sm => (AvatarSize::Small, ListGap::Sm),
            FieldSize::Md => (AvatarSize::Medium, ListGap::Md),
            FieldSize::Lg => (AvatarSize::Large, ListGap::Lg),
            FieldSize::Xl => (AvatarSize::ExtraLarge, ListGap::Lg),
        };
        let initials = || {
            let letters: String = self.author.split_whitespace().filter_map(|word| word.chars().next()).take(2).collect();
            SharedString::from(if letters.is_empty() { "?".to_owned() } else { letters.to_uppercase() })
        };
        let fallback = self.avatar_fallback.clone().unwrap_or_else(initials);
        let portrait = Avatar::new(a, part("avatar"), self.author.clone(), fallback)
            .size(avatar)
            .when_some(self.avatar_src, |portrait, source| portrait.source(source));

        let header = slots
            .header
            .apply(div(), a)
            .child(slots.author.apply_text(div(), a).child(self.author.clone()))
            .children(self.time.map(|time| slots.time.apply_text(div(), a).child(time)));
        let body = slots.body.apply_text(div(), a).id(part("body")).test_support().children(self.children);
        let mut content = slots.content.apply(div(), a).flex_col().child(header).child(body);
        if stopped {
            content = content.child(
                slots
                    .note
                    .apply_text(div(), a)
                    .when_some(noted, |note, frame| note.relative().top(frame.offset).opacity(frame.opacity))
                    .id(part("note"))
                    .test_support()
                    .child(self.cancelled_label),
            );
        }
        if offers {
            let retry = retry.map(|retry| {
                Button::new(a, part("retry"), self.retry_label)
                    .variant(ButtonVariant::Secondary)
                    .size(self.size.header())
                    .on_click(move |_, window, cx| retry(window, cx))
            });
            content = content.child(
                slots
                    .actions
                    .apply(div(), a)
                    .when_some(offered, |actions, frame| actions.relative().top(frame.offset).opacity(frame.opacity))
                    .id(part("actions"))
                    .test_support()
                    .children(retry)
                    .children(self.actions),
            );
        }
        let turn = slots
            .root
            .apply(div(), a)
            .relative()
            .w_full()
            .flex_col()
            .id(self.id.clone())
            .role(Role::Article)
            .aria_label(format!("Message from {}", self.author))
            .child(MediaObject::new(a).gap(gap).media(portrait).child(content))
            .child(spoken(part("announcement"), words))
            .a11y_state(false, status == ChatMessageStatus::Streaming)
            .test_support()
            .into_any_element();
        // A hint inside reads the surface the turn is on.
        if self.speaker == ChatMessageSpeaker::Assistant { on_plane(Plane::Tinted, turn).into_any_element() } else { turn }
    }
}

/// One answer to an approval request.
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalDecision {
    value: SharedString,
    label: SharedString,
    tone: Tone,
    primary: bool,
}

impl ApprovalDecision {
    /// `value` is what the application hears, `label` what the person reads ("Allow once").
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { value: value.into(), label: label.into(), tone: Tone::Neutral, primary: false }
    }

    /// What the decision means: `Danger` for a destructive allowance.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The recommended answer, drawn as the primary action.
    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }
}

type Decide = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// An agent asks before it acts: a region that is announced when it arrives and never takes the
/// focus, so the person decides when to answer. Each answer's button has the ID `(id, value)`.
#[derive(IntoElement)]
pub struct ApprovalPrompt {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    decisions: Vec<ApprovalDecision>,
    pending: bool,
    size: FieldSize,
    request: Option<AnyElement>,
    on_decide: Option<Decide>,
}

impl ApprovalPrompt {
    /// `title` is what is being asked ("Run the build?").
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        decisions: impl IntoIterator<Item = ApprovalDecision>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            decisions: decisions.into_iter().collect(),
            pending: false,
            size: FieldSize::Md,
            request: None,
            on_decide: None,
        }
    }

    /// Why it is asked, or what follows.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What would run: a command, a diff.
    pub fn request(mut self, request: impl IntoElement) -> Self {
        self.request = Some(request.into_any_element());
        self
    }

    /// Whether an answer is being applied; the decisions are unavailable meanwhile.
    pub fn pending(mut self, pending: bool) -> Self {
        self.pending = pending;
        self
    }

    /// The size of the prompt, its text and, one step below, its answers, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Hears the value of the chosen decision.
    pub fn on_decide(mut self, decide: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_decide = Some(Rc::new(decide));
        self
    }
}

impl RenderOnce for ApprovalPrompt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let slots = approval_spec::resolve(approval_spec::Props { size: field_step!(approval_spec, self.size) });
        let warning = feedback::colors(a, Tone::Warning);
        // The next question in the same place comes in as a new row does; the frame keeps still.
        let why = self.description.as_deref().unwrap_or_default();
        let asked = motion::text_arrival(part("title-in"), &self.title, a, window, cx);
        let explained = motion::text_arrival(part("description-in"), why, a, window, cx);
        let answers = self.decisions.into_iter().map(|decision| {
            let value = decision.value;
            Button::new(a, (self.id.clone(), value.clone()), decision.label)
                .variant(if decision.primary { ButtonVariant::Primary } else { ButtonVariant::Secondary })
                .tone(decision.tone)
                .size(self.size.header())
                .disabled(self.pending)
                .when_some(self.on_decide.clone(), |button, decide| {
                    button.on_click(move |_, window, cx| decide(&value, window, cx))
                })
        });
        let decisions = slots.decisions.apply(div(), a).children(answers.collect::<Vec<_>>());
        let prompt = slots
            .root
            .apply(div(), a)
            .relative()
            .w_full()
            .flex_col()
            .border_1()
            .border_color(warning.border.gpui())
            .bg(warning.surface.gpui())
            .id(self.id.clone())
            .role(Role::Region)
            .aria_label(self.title.clone())
            .child(
                slots
                    .title
                    .apply_text(div(), a)
                    .when_some(asked, |title, frame| title.relative().top(frame.offset).opacity(frame.opacity))
                    .id(part("title"))
                    .test_support()
                    .child(self.title.clone()),
            )
            .children(self.description.map(|description| {
                slots
                    .description
                    .apply_text(div(), a)
                    .when_some(explained, |why, frame| why.relative().top(frame.offset).opacity(frame.opacity))
                    .id(part("description"))
                    .test_support()
                    .child(description)
            }))
            .children(self.request.map(|request| slots.request.apply(div(), a).flex_col().child(request)))
            .child(decisions)
            .child(spoken(part("announcement"), format!("Approval needed: {}", self.title).into()))
            .a11y_state(false, self.pending)
            .test_support();
        on_plane(Plane::Tinted, prompt)
    }
}
