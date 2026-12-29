//! One setting: its name, its field and the actions that stand on their own, as the web's
//! `SettingsRow`.
use crate::base::motion::{arriving, message_frames};
use crate::base::parts::{measured, own_width};
use crate::base::spec_sizes::field_step;
use crate::base::FieldSize;
use crate::{Appearance, ContainerStep, specs::settings_row as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};

/// A settings part's size, and the appearance of what it holds.
pub(super) struct PartSize {
    /// Its own size, else the one of the settings part around it. Unset, the controls inside
    /// keep the step they already had.
    pub named: Option<FieldSize>,
    /// `named`, else the size that sits with its group's controls.
    pub size: FieldSize,
}

impl PartSize {
    pub fn of(a: &Appearance, own: Option<FieldSize>) -> Self {
        let named = own.or(a.settings_size());
        Self { named, size: named.unwrap_or_else(|| FieldSize::under(a.control_size())) }
    }

    /// What the parts and the controls inside are built with.
    pub fn inside(&self, a: &Appearance) -> Appearance {
        self.named.map_or_else(|| a.clone(), |size| a.with_settings_size(size))
    }
}

/// A setting's name and description beside its field, and the independently named actions under
/// it. The two columns meet once the row is as wide as the `sm` container.
///
/// The field keeps its own accessible name: give it [`SettingsRow::control_label`].
#[derive(IntoElement)]
pub struct SettingsRow {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    hint: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    required: bool,
    wide: bool,
    divider: bool,
    size: Option<FieldSize>,
    focus: Option<FocusHandle>,
    control: Option<AnyElement>,
    actions: Option<AnyElement>,
}

impl SettingsRow {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            hint: None,
            description: None,
            error: None,
            required: false,
            wide: false,
            divider: true,
            size: None,
            focus: None,
            control: None,
            actions: None,
        }
    }

    /// A short identifier beside the name, such as a configuration key.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Supporting text under the name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What is wrong with the value, announced as an alert.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Puts the actions on a line of their own under the row.
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }

    /// Draws the line under the row. Leave it out on the last one, as the web does by itself.
    pub fn divider(mut self, divider: bool) -> Self {
        self.divider = divider;
        self
    }

    /// The size of the row, its text and the control and actions inside, relative to Density.
    /// Defaults to the size of the section around it, else to its group's. Set it before
    /// `control_with` and `actions_with`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    /// What the control should be called: the name with its requirement and its messages.
    pub fn control_label(&self) -> SharedString {
        let mut words = vec![self.label.to_string()];
        words.extend(self.required.then(|| "Required".to_owned()));
        words.extend(self.description.iter().chain(&self.error).map(ToString::to_string));
        words.join("\n").into()
    }

    /// A press on the name moves the focus here, as the web's label does.
    pub fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    /// The setting's field.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    /// Builds the field with an appearance whose controls stand at the row's size.
    pub fn control_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let control = build(&PartSize::of(&self.appearance, self.size).inside(&self.appearance));
        self.control(control)
    }

    /// Actions with their own names, such as "Configure HTTPS".
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Builds the actions with an appearance whose controls stand at the row's size.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let actions = build(&PartSize::of(&self.appearance, self.size).inside(&self.appearance));
        self.actions(actions)
    }
}

impl RenderOnce for SettingsRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let size = PartSize::of(a, self.size).size;
        // The Spec owns the insets, the space between the parts and the type roles.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let width = own_width(&self.id, window, cx);
        let columns = width.read(cx).is_some_and(|width| width >= a.container(ContainerStep::Sm));

        // A message that shows up after the first render comes out from under the name, as a
        // Field's does.
        let frames = message_frames(self.id.clone(), self.description.is_some(), self.error.is_some(), a, window, cx);
        let said = [&self.description, &self.error].into_iter().flatten().map(SharedString::as_str).collect::<Vec<_>>();
        let spoken = said.join("\n");

        let name = slots
            .label
            .apply_text(div(), a)
            .id(part("label"))
            .test_support()
            .when_some(self.focus, |name, focus| name.on_click(move |_, window, cx| focus.focus(window, cx)))
            .child(self.label.clone());
        let mark = self.required.then(|| slots.label.apply_text(div(), a).child("*"));
        let heading = slots
            .heading
            .apply(div(), a)
            .child(div().min_w_0().flex().flex_row().gap(a.spatial().gap_sm()).child(name).children(mark))
            .children(self.hint.map(|hint| slots.hint.apply_text(div(), a).font_family(a.mono_family()).child(hint)));
        let message = |name: &'static str, slot: &crate::specs::SpecSlot, text: SharedString, role, frame| {
            let text = slot.apply_text(div(), a).id(part(name)).test_support().role(role).aria_label(text.clone()).child(text);
            arriving(text.into_any_element(), frame)
        };
        let copy = slots
            .copy
            .apply(div(), a)
            .flex_col()
            .child(heading)
            .children(self.description.map(|text| message("description", &slots.description, text, Role::Label, frames.help)))
            .children(self.error.map(|text| message("error", &slots.error, text, Role::Alert, frames.error)));

        let (beside, below) = if self.wide { (None, self.actions) } else { (self.actions, None) };
        let has_end = self.control.is_some() || beside.is_some();
        let end = has_end.then(|| {
            slots
                .end
                .apply(div(), a)
                .flex_col()
                .children(self.control.map(|control| div().id(part("control")).test_support().min_w_0().flex().child(control)))
                .children(beside.map(|actions| {
                    slots
                        .actions
                        .apply(div(), a)
                        .when(columns, |row| row.justify_end())
                        .id(part("actions"))
                        .test_support()
                        .child(actions)
                }))
        });
        let row = slots.row.apply(div(), a);
        let row = if columns {
            // Two equal columns. A row of actions alone, under it, gives the name the whole width.
            row.flex_row()
                .items_center()
                .child(copy.flex_1())
                .children(end.map(|end| end.flex_1()))
                .when(!has_end && !self.wide, |row| row.child(div().flex_1()))
        } else {
            row.flex_col().child(copy).children(end)
        };
        let root = slots
            .root
            .apply(div(), a)
            .flex_col()
            .when(!self.divider, |root| root.border_b_0())
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .when(!spoken.is_empty(), |root| root.aria_description(spoken))
            .child(row)
            .children(below.map(|actions| {
                slots
                    .wide_actions
                    .apply(div(), a)
                    .mt(slots.wide_actions.resolve_space_before(a).unwrap_or_default())
                    .id(part("actions"))
                    .test_support()
                    .child(actions)
            }));
        measured(root, width)
    }
}
