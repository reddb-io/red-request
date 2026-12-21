use crate::{Appearance, ButtonStyle, ControlSize, specs::dropdown_menu as menu_spec};
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    component::{
        Disableable as _, Side,
        menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use std::rc::Rc;

/// A menu or palette command. The app owns its behavior and availability.
#[derive(Clone)]
pub struct MenuAction {
    pub(crate) label: SharedString,
    pub(crate) keywords: Vec<SharedString>,
    pub(crate) disabled: bool,
    pub(crate) checked: Option<bool>,
    pub(crate) invoke: Rc<dyn Fn(&mut Window, &mut App)>,
}
impl MenuAction {
    pub fn new(
        label: impl Into<SharedString>,
        invoke: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            invoke: Rc::new(invoke),
            disabled: false,
            checked: None,
            keywords: Vec::new(),
        }
    }
    /// Makes the row a checkable option and marks it when `true`, for a menu
    /// that picks a value or toggles a setting. Unset rows are plain actions.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }
}
pub(crate) fn populate(mut menu: PopupMenu, actions: &[MenuAction]) -> PopupMenu {
    for action in actions {
        let invoke = action.invoke.clone();
        menu = menu.item(
            PopupMenuItem::new(action.label.clone())
                .disabled(action.disabled)
                .when_some(action.checked, |item, checked| item.checked(checked))
                .on_click(move |_, w, cx| invoke(w, cx)),
        );
    }
    menu
}

/// A DropdownMenu's size, relative to Density: `Xs` for a dense tool strip,
/// then `Sm`, `Md` (default) and `Lg`. The shared Spec owns each row's height,
/// inset and type role; the trigger is a Button of the matching step.
pub type DropdownMenuSize = menu_spec::Size;

/// An action menu anchored to a named, keyboard-operable DS button.
///
/// Rows follow the web's states: a disabled row fades to half and cannot be
/// chosen, and a checked row carries its mark at the row's end.
///
/// # Known gaps
///
/// - An unchecked option (`MenuAction::checked(false)`) reads as a plain action,
///   where the web's is a `menuitemcheckbox` with `aria-checked="false"`. GPUI Kit
///   marks a row checkable only through `menu_with_check` /
///   `menu_element_with_check`, which take an `Action` and leave the row without
///   the click closure a `MenuAction` carries. Closing it needs a GPUI Kit API that
///   keeps the closure.
/// - The check mark is GPUI Kit's `xsmall` icon, a little smaller than the web's,
///   which follows the row's glyph size.
#[derive(IntoElement)]
pub struct DropdownMenu {
    a: Appearance,
    id: ElementId,
    label: SharedString,
    actions: Vec<MenuAction>,
    size: DropdownMenuSize,
    variant: ButtonStyle,
    disabled: bool,
}
impl DropdownMenu {
    pub fn new(
        a: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        actions: Vec<MenuAction>,
    ) -> Self {
        Self {
            a: a.clone(),
            id: id.into(),
            label: label.into(),
            actions,
            size: DropdownMenuSize::Md,
            variant: ButtonStyle::Outline,
            disabled: false,
        }
    }

    /// Sets the trigger's and the rows' size: `Xs`, `Sm`, `Md` (default) or `Lg`.
    pub fn size(mut self, size: DropdownMenuSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the trigger Button's emphasis; `Outline` (the web's `secondary`) by default.
    pub fn variant(mut self, variant: ButtonStyle) -> Self {
        self.variant = variant;
        self
    }

    /// Disables the trigger, so the menu cannot open.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for DropdownMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let step = match self.size {
            DropdownMenuSize::Xs | DropdownMenuSize::Sm => ControlSize::Sm,
            DropdownMenuSize::Md => ControlSize::Md,
            DropdownMenuSize::Lg => ControlSize::Lg,
        };
        let a = self.a.with_control_size(step);
        // The Spec owns each row's line, radius, type role and height floor,
        // the same as the web recipe. GPUI Kit's menu row adds 4px above and
        // below and 8px at each side, so the floor is the control height less
        // its block padding.
        let slots = menu_spec::resolve(menu_spec::Props { size: self.size });
        let spatial = a.spatial();
        let floor = match self.size {
            DropdownMenuSize::Xs => spatial.control_height_xs(),
            DropdownMenuSize::Sm => spatial.control_height_sm(),
            DropdownMenuSize::Md => spatial.control_height_md(),
            DropdownMenuSize::Lg => spatial.control_height_lg(),
        } - px(8.);
        let actions = self.actions;
        let rows = a.clone();
        a.button(self.id, self.label, self.variant, None)
            .disabled(self.disabled)
            .dropdown_menu(move |menu, _, _| {
                actions.iter().fold(menu.check_side(Side::Right), |menu, action| {
                    let invoke = action.invoke.clone();
                    let label = action.label.clone();
                    let rows = rows.clone();
                    let disabled = action.disabled;
                    menu.item(
                        PopupMenuItem::element(move |_, _| {
                            // The Spec's foreground ink overrides GPUI Kit's muted
                            // disabled ink, so a disabled row fades to half, as the
                            // web's `data-[disabled]:opacity-50`.
                            slots
                                .item
                                .apply(div(), &rows)
                                .px(px(0.))
                                .min_h(floor.max(px(0.)))
                                .when(disabled, |row| row.opacity(0.5))
                                .child(label.clone())
                        })
                        .disabled(action.disabled)
                        .when_some(action.checked, |item, checked| item.checked(checked))
                        .on_click(move |_, w, cx| invoke(w, cx)),
                    )
                })
            })
    }
}
