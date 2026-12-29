//! Panels about one thing: what can be done with it, what it is and how much of it is used, as
//! the web's `ActionPanel`, `PropertyPanel` and `TelemetryRow`.
use crate::base::spec_sizes::field_step;
use crate::base::{
    Card, CardPadding, CardSize, CardVariant, DescriptionList, DescriptionListGap, DescriptionListItem, DescriptionListSize,
    FieldSize, Meter, MeterLayout, StatusIndicator, Tone, motion,
};
use crate::{Appearance, specs::action_panel as action_spec, specs::telemetry_row as telemetry_spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, transparent_black,
};

/// A named region for one decision: a raised Card with its heading, the caller's content and the
/// actions at the end of its footer.
#[derive(IntoElement)]
pub struct ActionPanel {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    level: u8,
    variant: CardVariant,
    padding: Option<CardPadding>,
    size: CardSize,
    content: crate::Children,
    actions: crate::Children,
}

impl ActionPanel {
    /// The heading is at `(id, "title")`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            level: 2,
            variant: CardVariant::Outline,
            padding: None,
            size: CardSize::Md,
            content: crate::Children::new(),
            actions: crate::Children::new(),
        }
    }

    /// Supporting line under the heading.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The heading's level in the outline, 1 to 6. The size alone decides how it is drawn.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 6);
        self
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The inset of every section, in place of the size's own.
    pub fn padding(mut self, padding: CardPadding) -> Self {
        self.padding = Some(padding);
        self
    }

    /// The size of the whole panel relative to Density. The controls inside stand one step below.
    /// Defaults to `Md`. Set it before `child_with` and `actions_with`.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    fn inside(&self) -> Appearance {
        Card::new(&self.appearance).size(self.size).chrome_appearance()
    }

    /// Builds content with an appearance whose controls stand one step below the panel's size.
    pub fn child_with<E: IntoElement>(mut self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let content = build(&self.inside()).into_any_element();
        self.content.push(content);
        self
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    /// The panel's links and controls, in order.
    pub fn actions(mut self, elements: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions.extend(elements.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Builds the actions with an appearance whose controls stand one step below the panel's size.
    pub fn actions_with<E: IntoElement, I: IntoIterator<Item = E>>(self, build: impl FnOnce(&Appearance) -> I) -> Self {
        let actions = build(&self.inside());
        self.actions(actions)
    }
}

impl ParentElement for ActionPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for ActionPanel {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let slots = action_spec::resolve(action_spec::Props {
            size: match self.size {
                CardSize::Xs => action_spec::Size::Xs,
                CardSize::Sm => action_spec::Size::Sm,
                CardSize::Md => action_spec::Size::Md,
                CardSize::Lg => action_spec::Size::Lg,
                CardSize::Xl => action_spec::Size::Xl,
            },
        });
        let title = slots
            .title
            .apply_text(div(), a)
            .id((self.id.clone(), "title"))
            .test_support()
            .role(Role::Heading)
            .aria_level(self.level as usize)
            .child(self.title.clone());
        // The web's SectionHeading keeps a rule's place under its words even when it draws none.
        let heading = div()
            .id((self.id.clone(), "heading"))
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(a.spatial().gap_sm())
            .border_b_1()
            .border_color(transparent_black())
            .child(title)
            .children(self.description.map(|text| {
                slots.description.apply_text(div(), a).max_w(crate::base::prose_measure(a, window)).child(text)
            }));
        let card = Card::new(a)
            .size(self.size)
            .variant(self.variant)
            .raised(true)
            .when_some(self.padding, |card, padding| card.padding(padding))
            .header(heading)
            .child(slots.content.apply(div(), a).children(self.content))
            .when(!self.actions.is_empty(), |card| card.footer(slots.actions.apply(div(), a).children(self.actions)));
        slots
            .root
            .apply(div(), a)
            .flex_col()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title)
            .child(card)
    }
}

/// What a thing is, in read-only pairs: the name on one side and the value at the other.
#[derive(IntoElement)]
pub struct PropertyPanel {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    items: Vec<(SharedString, SharedString)>,
    actions: Option<AnyElement>,
    size: FieldSize,
}

impl PropertyPanel {
    /// Each property is at `((id, "properties"), index)`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            items: Vec::new(),
            actions: None,
            size: FieldSize::Md,
        }
    }

    /// Additional context below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The properties, each a name and its value in the application's words.
    pub fn items(mut self, items: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>) -> Self {
        self.items.extend(items.into_iter().map(|(name, value)| (name.into(), value.into())));
        self
    }

    pub fn property(self, name: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.items([(name, value)])
    }

    /// The size of the panel, its title and its rows, relative to Density. The controls inside
    /// stand one step below. Defaults to `Md`. Set it before `actions_with`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The caller's own actions, beside the title.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Builds the actions with an appearance whose controls stand one step below the panel's size.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let actions = build(&Card::new(&self.appearance).size(self.size.into()).chrome_appearance());
        self.actions(actions)
    }
}

impl RenderOnce for PropertyPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let list = ElementId::from((self.id.clone(), "properties"));
        let items = self.items.into_iter().enumerate().map(|(index, (name, value))| {
            DescriptionListItem::new((list.clone(), index.to_string()), name, value)
        });
        let size = match self.size {
            FieldSize::Xs => DescriptionListSize::Xs,
            FieldSize::Sm => DescriptionListSize::Sm,
            FieldSize::Md => DescriptionListSize::Md,
            FieldSize::Lg => DescriptionListSize::Lg,
            FieldSize::Xl => DescriptionListSize::Xl,
        };
        let items = items.collect::<Vec<_>>();
        let properties = DescriptionList::new(a, list, self.title.clone(), items)
            .gap(DescriptionListGap::Small)
            .size(size)
            .halves();
        let card = Card::new(a)
            .size(self.size.into())
            .title(self.title.clone())
            .when_some(self.description, |card, description| card.description(description))
            .when_some(self.actions, |card, actions| card.header_actions(actions))
            .child(properties);
        div()
            .id(self.id)
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .role(Role::Region)
            .aria_label(self.title)
            .child(card)
    }
}

/// A resource, the state it is in and how much of it is used.
#[derive(IntoElement)]
pub struct TelemetryRow {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    value: f64,
    max: f64,
    state_label: Option<SharedString>,
    condition: Option<SharedString>,
    description: Option<SharedString>,
    tone: Tone,
    size: FieldSize,
}

impl TelemetryRow {
    /// `value` is the reading, out of [`TelemetryRow::max`].
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            value,
            max: 100.,
            state_label: None,
            condition: None,
            description: None,
            tone: Tone::Neutral,
            size: FieldSize::Md,
        }
    }

    /// The resource's capacity. Defaults to 100.
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// The state it is in, in words.
    pub fn state_label(mut self, label: impl Into<SharedString>) -> Self {
        self.state_label = Some(label.into());
        self
    }

    /// What the state means.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// What else is true of it, such as locked or in maintenance.
    pub fn condition(mut self, condition: impl Into<SharedString>) -> Self {
        self.condition = Some(condition.into());
        self
    }

    /// Supporting context or a unit.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The size of the text, the state's mark and the bar together, relative to Density. Defaults
    /// to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for TelemetryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let slots = telemetry_spec::resolve(telemetry_spec::Props { size: field_step!(telemetry_spec, self.size) });
        // What else is true of the resource comes in as a new row does when it changes; the
        // reading itself only counts.
        let mut detail = |name: &'static str, text: Option<SharedString>| {
            let frame = motion::text_arrival(
                ElementId::from((part(name), "in")),
                text.as_deref().unwrap_or_default(),
                a,
                window,
                cx,
            );
            text.map(|text| {
                slots
                    .detail
                    .apply_text(div(), a)
                    .when_some(frame, |text, frame| text.relative().top(frame.offset).opacity(frame.opacity))
                    .id(part(name))
                    .test_support()
                    .child(text)
            })
        };
        let description = detail("description", self.description);
        let condition = detail("condition", self.condition);
        let status = self
            .state_label
            .map(|label| StatusIndicator::new(a, label).id(part("state")).tone(self.tone).size(self.size));
        let header = slots
            .header
            .apply(div(), a)
            .child(slots.label.apply_text(div(), a).id(part("label")).test_support().child(self.label.clone()))
            .children(status);
        let whole = if self.max.is_finite() { self.max.max(1.) } else { 1. };
        let meter = Meter::new(a, part("reading"), self.label, self.value)
            .range(0., self.max)
            .size(self.size)
            .layout(MeterLayout::Inline)
            .label_hidden(true)
            .format_value(move |value| format!("{value} / {whole}").into());
        let details = (description.is_some() || condition.is_some())
            .then(|| slots.details.apply(div(), a).children(description).children(condition));
        slots
            .root
            .apply(div(), a)
            .w_full()
            .flex_col()
            .id(self.id.clone())
            .test_support()
            .child(header)
            .child(meter)
            .children(details)
    }
}
