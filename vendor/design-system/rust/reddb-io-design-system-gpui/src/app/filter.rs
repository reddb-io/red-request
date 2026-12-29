//! One choice among a few filters, as the web's `Filter`.
use crate::base::{ToggleGroup, ToggleOption};
use crate::{Appearance, ControlSize};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div};
use std::rc::Rc;

type Change = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Filters as chips under their name, one of them active. They wrap where they do not fit.
#[derive(IntoElement)]
pub struct Filter {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    options: Vec<ToggleOption>,
    value: Option<SharedString>,
    disabled: bool,
    size: Option<ControlSize>,
    on_value_change: Option<Change>,
}

impl Filter {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
        options: impl IntoIterator<Item = ToggleOption>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            options: options.into_iter().collect(),
            value: None,
            disabled: false,
            size: None,
            on_value_change: None,
        }
    }

    /// The active filter. Without it the first one that can be chosen is.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The height, level with a Button of the same size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Asks for another filter.
    pub fn on_value_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Filter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let group = ToggleGroup::new(&self.appearance, self.id, self.legend, self.options)
            .wrap(true)
            .disabled(self.disabled)
            .size(self.size.unwrap_or(ControlSize::Md))
            .when_some(self.value, ToggleGroup::value)
            .when_some(self.on_value_change, |group, change| group.on_change(move |value, window, cx| change(value, window, cx)));
        div().w_full().min_w_0().child(group)
    }
}
