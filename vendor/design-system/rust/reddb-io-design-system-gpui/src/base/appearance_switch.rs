//! One appearance axis the person chooses, as the web's: a label over a Select.

use super::{Field, FieldSize, Select, SelectOption};
use crate::Appearance;
use gpui_kit::{
    App, Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Subscription, TestSupportExt as _, Window, div,
};
use std::rc::Rc;

/// The independent axes of an appearance, as the web's `AppearanceAxis`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppearanceAxis {
    Theme,
    ColorScheme,
    Density,
}

type Change = Rc<dyn Fn(AppearanceAxis, &SharedString, &mut Window, &mut App)>;

/// The menu of one switch, what it offers, and whom it answers to in this frame.
struct Choice {
    select: Select,
    offered: Vec<Offer>,
    axis: AppearanceAxis,
    /// The person's choice, for a switch the application does not control.
    own: Option<SharedString>,
    on_change: Option<Change>,
    _chosen: Subscription,
}

/// An option's value, name and description, and whether it is unavailable.
type Offer = (SharedString, SharedString, Option<SharedString>, bool);

impl Choice {
    fn new(a: &Appearance, axis: AppearanceAxis, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let select = Select::new(a, [], window, cx);
        let chosen = select.selection().on_change(window, cx, |choice: &mut Self, value, window, cx| {
            let Some(value) = value.cloned() else { return };
            choice.own = Some(value.clone());
            if let Some(change) = choice.on_change.clone() {
                change(choice.axis, &value, window, cx);
            }
            cx.notify();
        });
        Self { select, offered: Vec::new(), axis, own: None, on_change: None, _chosen: chosen }
    }

    /// Offers `options` and shows `candidates`' first usable one, else the first usable option.
    fn follow(&mut self, options: Vec<SelectOption>, candidates: [Option<SharedString>; 3], window: &mut Window, cx: &mut Context<Self>) -> bool {
        let offered: Vec<Offer> = options.iter().map(SelectOption::offer).collect();
        if self.offered != offered {
            self.select.selection().set_options(options, window, cx);
            self.offered = offered;
        }
        let usable = |value: &SharedString| self.offered.iter().any(|offer| offer.0 == *value && !offer.3);
        let first = || self.offered.iter().find(|offer| !offer.3).map(|offer| offer.0.clone());
        let shown = candidates.into_iter().flatten().find(usable).or_else(first);
        if self.select.selection().value(cx) != shown.as_ref() {
            self.select.selection().set_value(shown.as_deref(), window, cx);
        }
        shown.is_some()
    }
}

/// A person's choice on one appearance axis, as the web's: a label over a Select of the options the
/// application offers. Without a `value`, a Color Scheme or Density switch starts at the appearance
/// around it. The application applies the choice and keeps it; the switch changes no window by itself.
#[derive(IntoElement)]
pub struct AppearanceSwitch {
    appearance: Appearance,
    id: ElementId,
    axis: AppearanceAxis,
    label: SharedString,
    options: Vec<SelectOption>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    size: Option<FieldSize>,
    disabled: bool,
    on_change: Option<Change>,
}

impl AppearanceSwitch {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        axis: AppearanceAxis,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = SelectOption>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            axis,
            label: label.into(),
            options: options.into_iter().collect(),
            value: None,
            default_value: None,
            size: None,
            disabled: false,
            on_change: None,
        }
    }

    /// The current value, for a switch the application controls.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value it starts at when the application does not control it.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// The size of the label and the Select together, relative to Density. Defaults to the group's.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the axis and the value a person chose.
    pub fn on_change(mut self, handler: impl Fn(AppearanceAxis, &SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AppearanceSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let around = match self.axis {
            AppearanceAxis::Theme => None,
            AppearanceAxis::ColorScheme => Some(a.scheme().key().into()),
            AppearanceAxis::Density => Some(a.density().key().into()),
        };
        let choice = window.use_keyed_state((self.id.clone(), "choice"), cx, |window, cx| Choice::new(a, self.axis, window, cx));
        let usable = choice.update(cx, |choice, cx| {
            choice.axis = self.axis;
            choice.on_change = self.on_change;
            // A controlled switch shows what it is given, whatever was chosen in it.
            let own = if self.value.is_some() { None } else { choice.own.clone().or(self.default_value) };
            choice.follow(self.options, [self.value, own, around], window, cx)
        });
        let mut field = Field::new(a, (self.id.clone(), "field"), self.label);
        if let Some(size) = self.size {
            field = field.size(size);
        }
        let select = choice.read(cx).select.selection().in_field(field).disabled(self.disabled || !usable);
        div().id(self.id).test_support().min_w_0().child(select)
    }
}
