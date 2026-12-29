//! ShortcutHelp: the web's `ShortcutHelp`, a keyboard reference inside a [`Dialog`].
use crate::base::{Dialog, DialogSize, FieldSize, Kbd, KbdSize, motion, spec_sizes::field_step};
use crate::{Appearance, specs::shortcut_help as spec};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, prelude::FluentBuilder as _,
};
use std::rc::Rc;

/// One command of a [`ShortcutGroup`]: what it does, and the keys of its one chord in order, as
/// they are named on the application's platform.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutCommand {
    pub id: SharedString,
    pub label: SharedString,
    pub keys: Vec<SharedString>,
}

impl ShortcutCommand {
    /// `id` is the command's own within its group.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), keys: keys.into_iter().map(Into::into).collect() }
    }
}

/// The commands that apply in one part of the application.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShortcutGroup {
    pub id: SharedString,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub items: Vec<ShortcutCommand>,
}

impl ShortcutGroup {
    /// `id` is the group's own within the reference.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = ShortcutCommand>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), description: None, items: items.into_iter().collect() }
    }

    /// Says when these commands apply.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A contextual keyboard reference. It shows commands and registers none: the application binds
/// its own keys. A group with no command is left out.
#[derive(IntoElement)]
pub struct ShortcutHelp {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    groups: Vec<ShortcutGroup>,
    trigger_label: Option<SharedString>,
    open: Option<bool>,
    empty_label: SharedString,
    size: FieldSize,
    on_open_change: Option<OpenChange>,
}

impl ShortcutHelp {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        groups: impl IntoIterator<Item = ShortcutGroup>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            groups: groups.into_iter().collect(),
            trigger_label: None,
            open: None,
            empty_label: "No shortcuts available".into(),
            size: FieldSize::default(),
            on_open_change: None,
        }
    }

    /// Draws a control that opens the reference. Without it, the application drives `open`.
    pub fn trigger_label(mut self, label: impl Into<SharedString>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    /// Whether the reference is open. Left out, it keeps its own state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Hears every request to open or close it, Escape and a press outside included.
    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// What it says with no command to show.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// The size of the dialog, the groups, the rows and the key caps together, relative to
    /// Density. `Md` by default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for ShortcutHelp {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        // The web's `SHORTCUT_HELP_STEPS`: the widest Dialog is a page, too wide for a short row.
        let width = match self.size {
            FieldSize::Xl => DialogSize::Large,
            size => size.into(),
        };
        let shortcuts = Shortcuts {
            appearance: a.clone(),
            id: self.id.clone(),
            groups: self.groups,
            empty_label: self.empty_label,
            size: self.size,
        };
        Dialog::new(a, self.id, self.title)
            .size(width)
            .content(shortcuts)
            .when_some(self.trigger_label, Dialog::trigger)
            .when_some(self.open, Dialog::open)
            .when_some(self.on_open_change, |dialog, change| {
                dialog.on_open_change(move |open, window, cx| change(open, window, cx))
            })
    }
}

/// The groups inside the Dialog. They are drawn only while it is open, so what joins is told from
/// what was there when it opened.
#[derive(IntoElement)]
struct Shortcuts {
    appearance: Appearance,
    id: ElementId,
    groups: Vec<ShortcutGroup>,
    empty_label: SharedString,
    size: FieldSize,
}

impl RenderOnce for Shortcuts {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let id = self.id;
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let cap = match self.size {
            FieldSize::Xs | FieldSize::Sm | FieldSize::Md => KbdSize::ExtraSmall,
            FieldSize::Lg => KbdSize::Small,
            FieldSize::Xl => KbdSize::Medium,
        };
        let groups: Vec<_> = self.groups.into_iter().filter(|group| !group.items.is_empty()).collect();
        let keys = groups.iter().flat_map(|group| group.items.iter().map(|item| (group.id.clone(), item.id.clone())));
        // A command that joins while the reference is open, as another part of the screen takes over.
        let arriving = motion::row_arrivals(id.clone(), keys, a, window, cx);
        let root = slots.root.apply(div(), a).id((id.clone(), "shortcuts")).test_support().flex_col();
        if groups.is_empty() {
            return root.child(slots.description.apply_text(div(), a).child(self.empty_label));
        }
        root.children(groups.into_iter().map(|group| {
            let rows = group.items.into_iter().map(|item| {
                let frame = arriving.get(&(group.id.clone(), item.id.clone())).copied();
                let caps = item.keys.into_iter().enumerate().map(|(index, key)| {
                    Kbd::text(a, (id.clone(), format!("key-{}-{}-{index}", group.id, item.id)), key).size(cap)
                });
                slots
                    .item
                    .apply(div(), a)
                    .id((id.clone(), format!("command-{}-{}", group.id, item.id)))
                    .test_support()
                    .role(Role::ListItem)
                    .aria_label(item.label.clone())
                    .when_some(frame, |row, frame| row.relative().top(frame.offset).opacity(frame.opacity))
                    .child(slots.name.apply_text(div(), a).child(item.label))
                    .child(slots.keys.apply(div(), a).flex_none().children(caps))
            });
            slots
                .group
                .apply(div(), a)
                .flex_col()
                .id((id.clone(), format!("group-{}", group.id)))
                .test_support()
                .role(Role::Group)
                .aria_label(group.label.clone())
                .child(slots.title.apply_text(div(), a).child(group.label.clone()))
                .children(group.description.clone().map(|text| slots.description.apply_text(div(), a).child(text)))
                .child(div().id((id.clone(), format!("list-{}", group.id))).role(Role::List).min_w_0().flex().flex_col().children(rows.collect::<Vec<_>>()))
        }).collect::<Vec<_>>())
    }
}
