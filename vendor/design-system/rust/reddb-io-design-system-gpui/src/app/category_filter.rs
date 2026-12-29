//! A named group of counted choices, as the web's `CategoryFilter`.
use crate::base::spec_sizes::field_step;
use crate::base::{Checkbox, CheckboxState, ChoiceSize, FieldSize, Fieldset, motion, parts::{Chevron, Turn}};
use crate::{Appearance, TextRole, TypeRole as _, specs::category_filter as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
};
use std::rc::Rc;

type ValueChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// One choice in a [`CategoryFilter`].
#[derive(Clone, Debug)]
pub struct CategoryFilterOption {
    pub(super) value: SharedString,
    pub(super) label: SharedString,
    count: Option<usize>,
    pub(super) disabled: bool,
}

impl CategoryFilterOption {
    /// `value` is the choice's stable identity and `label` what it says.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { value: value.into(), label: label.into(), count: None, disabled: false }
    }

    /// Results that match it, zero included. Leave it out when unknown.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Shown, but it cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Independent choices under one name. No checked value leaves the results unrestricted.
#[derive(IntoElement)]
pub struct CategoryFilter {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    options: Vec<CategoryFilterOption>,
    value: Option<Vec<SharedString>>,
    collapsible: bool,
    default_collapsed: bool,
    closed: Option<Entity<bool>>,
    grouped: bool,
    disabled: bool,
    size: Option<FieldSize>,
    on_value_change: Option<ValueChange>,
}

impl CategoryFilter {
    /// The header, when there is one, and the list use `(id, "trigger")` and `(id, "list")` as
    /// their identities, and each choice `(id, value)`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, legend: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            options: Vec::new(),
            value: None,
            collapsible: false,
            default_collapsed: false,
            closed: None,
            grouped: false,
            disabled: false,
            size: None,
            on_value_change: None,
        }
    }

    /// The choices, in reading order.
    pub fn options(mut self, options: impl IntoIterator<Item = CategoryFilterOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// The checked values, owned by the application. Without them the filter keeps its own.
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Puts the choices under a header that opens and closes them.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Starts a collapsible group closed.
    pub fn default_collapsed(mut self, collapsed: bool) -> Self {
        self.default_collapsed = collapsed;
        self
    }

    /// Whether a collapsible group is closed, kept by the panel around it.
    pub(super) fn closed(mut self, closed: Entity<bool>) -> Self {
        self.closed = Some(closed);
        self
    }

    /// A compact uppercase heading, a rule beside the choices and their counts at the end.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = grouped;
        self
    }

    /// Dims the whole group and keeps every choice from changing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The header, the rows, the checkboxes and the counts together, relative to Density.
    /// Defaults to the enclosing group's.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Reports every checked value after each change, in the order they were checked.
    pub fn on_value_change(mut self, change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(change));
        self
    }
}

/// The checked values after one of them changes, each once and in order.
fn next_values(active: &[SharedString], value: &SharedString, checked: bool) -> Vec<SharedString> {
    let mut next: Vec<_> = active.iter().filter(|kept| *kept != value).cloned().collect();
    match (checked, active.iter().position(|kept| kept == value)) {
        (true, Some(at)) => next.insert(at, value.clone()),
        (true, None) => next.push(value.clone()),
        (false, _) => {}
    }
    next
}

impl RenderOnce for CategoryFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let size = self.size.unwrap_or_else(|| FieldSize::under(a.control_size()));
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        // Under a header the choices are a step quieter than it, as the content of a Card is.
        let choice = self.size.map(|size| ChoiceSize::under(if self.collapsible { size.header() } else { size.controls() }));
        let local = self.value.is_none().then(|| window.use_keyed_state(part("value"), cx, |_, _| Vec::new()));
        let active = self.value.unwrap_or_else(|| local.as_ref().map_or_else(Vec::new, |state| state.read(cx).clone()));
        let closed = self.closed.unwrap_or_else(|| window.use_keyed_state(part("collapsed"), cx, |_, _| self.default_collapsed));
        let open = !self.collapsible || !*closed.read(cx);
        let unfolded = motion::unfold_progress(part("list"), open, a, window, cx);
        // An `Xs` filter is a tool window's: its rows keep the control's own height.
        let floor = if self.collapsible && size != FieldSize::Xs { s.target_min() } else { px(0.) };
        let (total, checked) = (self.options.len(), self.options.iter().filter(|option| active.contains(&option.value)).count());

        let change = self.on_value_change;
        let rows = self.options.into_iter().map(|option| {
            let state = if active.contains(&option.value) { CheckboxState::Checked } else { CheckboxState::Unchecked };
            let (value, current, local, change) = (option.value.clone(), active.clone(), local.clone(), change.clone());
            let mark = Checkbox::new(a, (self.id.clone(), option.value), option.label, state)
                .disabled(self.disabled || option.disabled)
                .when_some(choice, |mark, size| mark.size(size))
                .when_some(option.count, |mark, count| mark.note(count.to_string()))
                .on_change(move |state, window, cx| {
                    let next = next_values(&current, &value, *state == CheckboxState::Checked);
                    if let Some(local) = &local {
                        local.update(cx, |values, cx| {
                            *values = next.clone();
                            cx.notify();
                        });
                    }
                    if let Some(change) = &change {
                        change(&next, window, cx);
                    }
                });
            let count = option.count.map(|count| {
                let count = if self.grouped { count.to_string() } else { format!("({count})") };
                slots.count.apply_text(div(), a).when(self.grouped, |text| text.ml_auto()).child(count)
            });
            let height = slots.row.resolve_min_height(a).unwrap_or_default().max(floor);
            slots.row.apply(div(), a).min_h(height).child(div().min_w_0().child(mark)).children(count).into_any_element()
        });
        let list = slots
            .list
            .apply(div(), a)
            .flex_col()
            .when(self.collapsible, |list| list.gap(px(0.)).px(s.gap_sm()))
            .when(self.grouped, |list| {
                list.w_auto().ml(s.gap_sm()).pl(s.inset_sm()).border_l_1().border_color(a.palette().border_muted().gpui())
            })
            .id(part("list"))
            .test_support()
            .children(rows);
        if !self.collapsible {
            let list = list.into_any_element();
            let group = Fieldset::new(a, self.id, self.legend).disabled(self.disabled);
            let group = if let Some(size) = self.size { group.size(size) } else { group };
            return group.controls(move |_| [list]).into_any_element();
        }

        let (focus, hover, muted) = (a.workspace_colors().focus.gpui(), a.palette().hover.gpui(), a.palette().muted.gpui());
        let height = slots.trigger.resolve_min_height(a).unwrap_or_default().max(floor);
        let title = if self.grouped { SharedString::from(self.legend.to_uppercase()) } else { self.legend.clone() };
        let chevron = Chevron::new(a, part("chevron"), open, Turn::Half, s.icon_size_sm());
        let trigger = slots
            .trigger
            .apply_styled(
                gpui_kit::base::Button::new(part("trigger")).accessibility_label(self.legend.clone()).aria_expanded(open),
                a,
            )
            .justify_start()
            .min_h(height)
            .text_color(a.palette().ink.gpui())
            .when(self.grouped, |trigger| trigger.type_role(a, TextRole::Eyebrow).text_color(muted))
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| motion::focus_ring(style, focus))
            .child(div().min_w_0().child(title))
            .children((checked > 0).then(|| {
                let count = slots.count.apply_text(div(), a).id(part("count")).test_support();
                count.when(self.grouped, |count| count.ml_auto()).child(format!("{checked}/{total}"))
            }))
            .child(
                slots
                    .indicator
                    .apply(div(), a)
                    .when(!self.grouped || checked == 0, |mark| mark.ml_auto())
                    .child(chevron),
            )
            .on_click(move |_, _, cx| {
                closed.update(cx, |closed, cx| {
                    *closed = !*closed;
                    cx.notify();
                });
            });
        let list: Option<AnyElement> = open.then(|| motion::unfold(list, unfolded));
        slots
            .root
            .apply(div(), a)
            .flex_col()
            .w_full()
            .py(s.gap_sm())
            .border_t_1()
            .border_color(a.palette().border_muted().gpui())
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.legend)
            .child(trigger)
            .children(list)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_keeps_the_order_the_others_were_checked_in() {
        let active = ["b", "a"].map(SharedString::from);
        assert_eq!(next_values(&active, &"c".into(), true), ["b", "a", "c"]);
        assert_eq!(next_values(&active, &"b".into(), true), ["b", "a"]);
        assert_eq!(next_values(&active, &"b".into(), false), ["a"]);
    }
}
