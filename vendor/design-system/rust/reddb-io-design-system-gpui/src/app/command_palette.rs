use crate::{
    Appearance,
    base::{CollectionQuery, Dialog, Kbd, KbdSize, MenuAction},
    specs::command_palette as spec,
};
use gpui_kit::{
    App, ElementId, IntoElement, KeyBinding, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, actions, div,
    component::{
        Disableable as _,
        command::{Command, CommandGroup, CommandItem, CommandState},
    },
    prelude::FluentBuilder as _,
};
use std::rc::Rc;

actions!(reddb_workspace, [OpenCommandPalette]);

/// A CommandPalette row's size, relative to Density: `Xs` for a dense tool
/// strip, then `Sm`, `Md` (default), `Lg` and `Xl`. The shared Spec owns each row's
/// height floor, inset, glyph gap and type role, as on the web.
pub type CommandPaletteSize = spec::Size;

/// One command the palette offers: a name, and optionally a group heading, a
/// description under the name and a shortcut drawn one key cap per key, the
/// same as the web's `CommandPaletteCommand`. A [`MenuAction`] converts into a
/// plain command.
#[derive(Clone)]
pub struct CommandPaletteCommand {
    label: SharedString,
    group: Option<SharedString>,
    description: Option<SharedString>,
    shortcut: Vec<SharedString>,
    keywords: Vec<SharedString>,
    disabled: bool,
    invoke: Rc<dyn Fn(&mut Window, &mut App)>,
}
impl CommandPaletteCommand {
    pub fn new(
        label: impl Into<SharedString>,
        invoke: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            group: None,
            description: None,
            shortcut: Vec::new(),
            keywords: Vec::new(),
            disabled: false,
            invoke: Rc::new(invoke),
        }
    }
    /// The heading the command is listed under. Groups keep the order their
    /// first match appears in; commands without one come under no heading.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }
    /// A searchable explanation or destination, under the name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// The shortcut's keys, such as `["Ctrl", "K"]`, each drawn as its own
    /// key cap at the row's end. Binding the keys stays the caller's.
    pub fn shortcut(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.shortcut = keys.into_iter().map(Into::into).collect();
        self
    }
    /// Extra search terms, never drawn.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }
    /// Fades the command to half and keeps it from being chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl From<MenuAction> for CommandPaletteCommand {
    fn from(action: MenuAction) -> Self {
        Self {
            label: action.label,
            group: None,
            description: None,
            shortcut: Vec::new(),
            keywords: action.keywords,
            disabled: action.disabled,
            invoke: action.invoke,
        }
    }
}

/// A controlled command dialog. Handle OpenCommandPalette on the owning workspace.
///
/// # Known gaps
///
/// Each row is the Spec's own, as on the web. GPUI Kit's Command draws the rest:
///
/// - A group heading takes GPUI Kit's fixed inset (8px, 6px above and below)
///   and type rather than the Spec's, so it sits a few pixels off the rows'
///   text and closer to them than the web's.
/// - Rows stand flush: GPUI Kit's list has no room for the Spec's `gap-sm`
///   between the rows of a group.
/// - The search field has no visible label.
/// - A highlighted row keeps its description's muted ink; the web's turns to
///   the foreground.
#[derive(IntoElement)]
pub struct CommandPalette {
    a: Appearance,
    id: ElementId,
    title: SharedString,
    placeholder: SharedString,
    open: bool,
    size: CommandPaletteSize,
    commands: Vec<CommandPaletteCommand>,
    change: Rc<dyn Fn(bool, &mut Window, &mut App)>,
}
impl CommandPalette {
    pub fn new(
        a: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        commands: impl IntoIterator<Item = impl Into<CommandPaletteCommand>>,
        open: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            a: a.clone(),
            id: id.into(),
            title: title.into(),
            placeholder: "Search…".into(),
            size: CommandPaletteSize::default(),
            commands: commands.into_iter().map(Into::into).collect(),
            open,
            change: Rc::new(change),
        }
    }
    pub fn placeholder(mut self, label: impl Into<SharedString>) -> Self {
        self.placeholder = label.into();
        self
    }
    /// The rows' size, relative to Density: `Md` by default.
    pub fn size(mut self, size: CommandPaletteSize) -> Self {
        self.size = size;
        self
    }
    /// Install once for the workspace key context that handles the opening action.
    pub fn bind_shortcuts(context: &str, cx: &mut App) {
        cx.bind_keys(
            ["ctrl-k", "ctrl-p"].map(|key| KeyBinding::new(key, OpenCommandPalette, Some(context))),
        );
    }
}
impl RenderOnce for CommandPalette {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let change = self.change.clone();
        let dialog = Dialog::new(&self.a, self.id.clone(), self.title)
            .open(self.open)
            .on_open_change(move |open, w, cx| change(*open, w, cx));
        if self.open {
            dialog.content(PaletteBody {
                a: self.a,
                id: self.id,
                size: self.size,
                commands: self.commands,
                placeholder: self.placeholder,
                change: self.change,
            })
        } else {
            dialog
        }
    }
}

/// Commands grouped under their headings, in the order each group's first
/// match appears, as the web's `commandGroups`.
fn grouped(
    matches: Vec<CommandPaletteCommand>,
) -> Vec<(Option<SharedString>, Vec<CommandPaletteCommand>)> {
    let mut groups: Vec<(Option<SharedString>, Vec<CommandPaletteCommand>)> = Vec::new();
    for command in matches {
        match groups.iter_mut().find(|(group, _)| *group == command.group) {
            Some((_, items)) => items.push(command),
            None => groups.push((command.group.clone(), vec![command])),
        }
    }
    groups
}

/// A command's row content on its Spec: the name over its description, and
/// the shortcut's key caps at the end.
///
/// GPUI Kit's Command frames every row with 0.5rem at each side and 0.375rem
/// above and below. The content pulls itself over that frame with negative
/// margins and grows to fill it, so the row is the Spec's own: its height
/// floor, its inset, and no block padding, as on the web.
fn row(
    a: &Appearance,
    slots: &spec::Slots,
    command: &CommandPaletteCommand,
    window: &Window,
) -> gpui_kit::Div {
    let rem = window.rem_size();
    let scale = window.scale_factor();
    let inset = |ratio: f32| (rem * ratio * scale - gpui_kit::px(0.5)).ceil() / scale;
    slots
        .item
        .apply(div(), a)
        .w_auto()
        .flex_1()
        .mx(-inset(0.5))
        .my(-inset(0.375))
        // The Spec's foreground ink overrides GPUI Kit's muted disabled ink,
        // so a disabled row fades to half, as the web's `aria-disabled`.
        .when(command.disabled, |row| row.opacity(0.5))
        .child(
            slots
                .identity
                .apply(div(), a)
                .child(command.label.clone())
                .when_some(command.description.clone(), |identity, description| {
                    identity.child(slots.description.apply_text(div(), a).child(description))
                }),
        )
        .when(!command.shortcut.is_empty(), |row| {
            row.child(slots.keys.apply(div(), a).children(
                command.shortcut.iter().enumerate().map(|(index, key)| {
                    Kbd::text(a, ElementId::NamedInteger("key".into(), index as u64), key.clone())
                        .size(KbdSize::ExtraSmall)
                }),
            ))
        })
}

#[derive(IntoElement)]
struct PaletteBody {
    a: Appearance,
    id: ElementId,
    size: CommandPaletteSize,
    commands: Vec<CommandPaletteCommand>,
    placeholder: SharedString,
    change: Rc<dyn Fn(bool, &mut Window, &mut App)>,
}
impl RenderOnce for PaletteBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id, "commands"), cx, |window, cx| {
            let weak: gpui_kit::WeakEntity<CommandState> = cx.entity().downgrade();
            window.defer(cx, move |window, cx| {
                if let Some(state) = weak.upgrade() {
                    state.update(cx, |state, cx| state.focus(window, cx));
                }
            });
            CommandState::new(window, cx)
        });
        let query = CollectionQuery::new(state.read(cx).query(cx).as_str());
        let mut matches: Vec<_> = self
            .commands
            .into_iter()
            .filter_map(|command| {
                let score = query.score(
                    std::iter::once(command.label.as_str())
                        .chain(command.description.iter().map(|text| text.as_str()))
                        .chain(command.keywords.iter().map(|word| word.as_str())),
                )?;
                Some((score, command))
            })
            .collect();
        matches.sort_by_key(|(score, _)| *score);
        let groups = Rc::new(grouped(matches.into_iter().map(|(_, command)| command).collect()));
        let slots = spec::resolve(spec::Props { size: self.size });
        let entries = groups.iter().map(|(heading, commands)| {
            let items = commands.iter().map(|command| {
                let a = self.a.clone();
                let content = command.clone();
                CommandItem::new()
                    .label(command.label.clone())
                    .disabled(command.disabled)
                    .child(move |window, _| row(&a, &slots, &content, window))
            });
            let group = CommandGroup::new().items(items);
            match heading.clone() {
                Some(heading) => group.label(heading),
                None => group,
            }
        });
        let chosen = groups.clone();
        entries
            .fold(Command::new(&state), |palette, group| palette.group(group))
            .filterable(false)
            .placeholder(self.placeholder)
            .on_query(|_, window, _| window.refresh())
            .on_confirm(move |path, window, cx| {
                let command = chosen
                    .get(path.section)
                    .and_then(|(_, commands)| commands.get(path.row))
                    .filter(|command| !command.disabled);
                if let Some(command) = command {
                    (self.change)(false, window, cx);
                    (command.invoke)(window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions,
        open_window, platform, point, px, size,
        test::{TestQueryExt as _, TestWindowExt as _},
    };
    use std::{cell::Cell, sync::Arc};

    struct Page {
        appearance: Appearance,
        size: CommandPaletteSize,
        chosen: Rc<Cell<Option<&'static str>>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let pick = |name: &'static str, chosen: &Rc<Cell<Option<&'static str>>>| {
                let chosen = chosen.clone();
                move |_: &mut Window, _: &mut App| chosen.set(Some(name))
            };
            self.appearance.canvas().size_full().child(
                CommandPalette::new(
                    &self.appearance,
                    "palette",
                    "Actions",
                    vec![
                        CommandPaletteCommand::new("Open settings", pick("settings", &self.chosen))
                            .group("Navigate")
                            .description("/settings")
                            .shortcut(["Ctrl", ","]),
                        CommandPaletteCommand::new("Deploy application", pick("deploy", &self.chosen))
                            .group("Actions"),
                        CommandPaletteCommand::new("Archive project", pick("archive", &self.chosen))
                            .group("Actions")
                            .disabled(true),
                    ],
                    true,
                    |_, _, _| {},
                )
                .size(self.size),
            )
        }
    }

    /// A plain row stands on its size's control height, with no block inset
    /// from GPUI Kit's frame, as the web's; and confirming a row in the second
    /// group runs that command, so the groups map back to their commands.
    #[test]
    fn each_size_lays_its_rows_on_its_control_height_and_confirms_across_groups() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        for (index, step) in [
            CommandPaletteSize::Xs,
            CommandPaletteSize::Sm,
            CommandPaletteSize::Md,
            CommandPaletteSize::Lg,
            CommandPaletteSize::Xl,
        ]
        .into_iter()
        .enumerate()
        {
            let chosen = Rc::new(Cell::new(None));
            let (handle, a) = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Light).for_app(cx);
                let page = Page { appearance: a.clone(), size: step, chosen: chosen.clone() };
                let (handle, _) = open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: point(px(0.), px(0.)),
                            size: size(px(640.), px(640.)),
                        })),
                        focus: true,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| page),
                )
                .unwrap();
                (handle, a)
            });
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.render_frame(cx);
                let s = a.spatial();
                let control = [
                    s.control_height_xs(),
                    s.control_height_sm(),
                    s.control_height_md(),
                    s.control_height_lg(),
                    s.control_height_xl(),
                ][index];
                let plain = window.find_by_label("Deploy application").bounds();
                assert_eq!(plain.size.height, control, "{step:?}");
                let described = window.find_by_label("Open settings").bounds();
                assert!(described.size.height >= control, "{step:?}: the description sits under the name");
                window.press("down", cx);
                window.press("enter", cx);
                window.render_frame(cx);
            })
            .unwrap();
            assert_eq!(chosen.get(), Some("deploy"), "{step:?}");
        }
    }
}
