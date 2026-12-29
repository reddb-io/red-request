//! Minimize, maximize or restore, and close for a window that draws its own title bar.

use super::button::{ButtonVariant, resolve_button_colors};
use super::{FieldSize, Tone, motion, spec_sizes::field_step};
use crate::{Appearance, specs::window_controls as spec};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    WindowControlArea,
    component::tooltip::Tooltip,
    component::{Icon, Sizable as _},
    div,
    prelude::FluentBuilder as _,
};
use std::rc::Rc;

/// Which window button was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowControlAction {
    Minimize,
    Maximize,
    Restore,
    Close,
}

type Handler = Rc<dyn Fn(WindowControlAction, &mut Window, &mut App)>;

/// The trailing buttons of a custom title bar. Each acts on the window by default:
/// minimize, zoom (maximize or restore) and remove. Pass [`WindowControls::on_action`]
/// to intercept one, for example to confirm before closing unsaved work.
#[derive(IntoElement)]
pub struct WindowControls {
    appearance: Appearance,
    id: ElementId,
    size: Option<FieldSize>,
    label: SharedString,
    maximized: Option<bool>,
    minimizable: bool,
    maximizable: bool,
    labels: [SharedString; 4],
    on_action: Option<Handler>,
}

impl WindowControls {
    /// Creates the group. It reads whether the window is maximized unless told.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            size: None,
            label: "Window".into(),
            maximized: None,
            minimizable: true,
            maximizable: true,
            labels: [
                "Minimize".into(),
                "Maximize".into(),
                "Restore".into(),
                "Close".into(),
            ],
            on_action: None,
        }
    }

    /// The buttons' size, from `Xs` to `Xl`, relative to Density. Defaults to its Navbar's, else
    /// `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Takes `size` unless the caller named one.
    pub(super) fn default_size(mut self, size: FieldSize) -> Self {
        self.size.get_or_insert(size);
        self
    }

    /// The accessible name of the group. Defaults to "Window".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Accessible name and tooltip of the minimize button. Defaults to "Minimize".
    pub fn minimize_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[0] = label.into();
        self
    }

    /// Accessible name and tooltip of the maximize button. Defaults to "Maximize".
    pub fn maximize_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[1] = label.into();
        self
    }

    /// Accessible name and tooltip of that button while the window is maximized. Defaults to
    /// "Restore".
    pub fn restore_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[2] = label.into();
        self
    }

    /// Accessible name and tooltip of the close button. Defaults to "Close".
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[3] = label.into();
        self
    }

    /// Says whether the window fills the screen; the middle button then restores it.
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = Some(maximized);
        self
    }

    /// Shows or hides the minimize button.
    pub fn minimizable(mut self, minimizable: bool) -> Self {
        self.minimizable = minimizable;
        self
    }

    /// Shows or hides the maximize and restore button.
    pub fn maximizable(mut self, maximizable: bool) -> Self {
        self.maximizable = maximizable;
        self
    }

    /// The four accessible names and tooltips at once: minimize, maximize, restore and close.
    pub fn labels(
        mut self,
        minimize: impl Into<SharedString>,
        maximize: impl Into<SharedString>,
        restore: impl Into<SharedString>,
        close: impl Into<SharedString>,
    ) -> Self {
        self.labels = [
            minimize.into(),
            maximize.into(),
            restore.into(),
            close.into(),
        ];
        self
    }

    /// Replaces the default window action of every button.
    pub fn on_action(
        mut self,
        handler: impl Fn(WindowControlAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

/// The window's own response to a button.
pub fn perform_window_action(action: WindowControlAction, window: &mut Window) {
    match action {
        WindowControlAction::Minimize => window.minimize_window(),
        WindowControlAction::Maximize | WindowControlAction::Restore => window.zoom_window(),
        WindowControlAction::Close => window.remove_window(),
    }
}

impl RenderOnce for WindowControls {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let p = a.palette();
        let size = self.size.unwrap_or_default();
        // The Spec's height and glyph at each size, as on the web.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let width = a.control_height(Some(size.above()));
        let glyph = slots.glyph.resolve_box(a).unwrap_or(a.spatial().icon_size_md());
        let maximized = self.maximized.unwrap_or_else(|| window.is_maximized());
        let (_, _, _, danger, on_danger, danger_active) =
            resolve_button_colors(a, ButtonVariant::Primary, Tone::Danger, false);
        let mut buttons = Vec::new();
        if self.minimizable {
            buttons.push((
                WindowControlAction::Minimize,
                "reddb/icons/window-minimize.svg",
                self.labels[0].clone(),
                WindowControlArea::Min,
            ));
        }
        if self.maximizable {
            buttons.push(if maximized {
                (
                    WindowControlAction::Restore,
                    "reddb/icons/window-restore.svg",
                    self.labels[2].clone(),
                    WindowControlArea::Max,
                )
            } else {
                (
                    WindowControlAction::Maximize,
                    "reddb/icons/window-maximize.svg",
                    self.labels[1].clone(),
                    WindowControlArea::Max,
                )
            });
        }
        buttons.push((
            WindowControlAction::Close,
            "reddb/icons/x.svg",
            self.labels[3].clone(),
            WindowControlArea::Close,
        ));
        // The glyph of the button that has just become the other comes in, as the web's.
        let turned = motion::text_arrival(
            (self.id.clone(), "glyph").into(),
            if maximized { "restore" } else { "maximize" },
            a,
            window,
            cx,
        );
        let hover = p.hover.gpui();
        let ink = p.ink.gpui();
        let muted = p.muted.gpui();
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_none()
            // A share of a bar's height is nothing while the bar has only a floor, so the buttons
            // are stretched to it instead.
            .self_stretch()
            .items_stretch()
            .children(buttons.into_iter().map(|(action, path, label, area)| {
                let handler = self.on_action.clone();
                let close = action == WindowControlAction::Close;
                let resizes = matches!(action, WindowControlAction::Maximize | WindowControlAction::Restore);
                let arriving = turned.filter(|_| resizes);
                let tip = label.clone();
                slots
                    .button
                    .apply(div(), a)
                    .id((self.id.clone(), path))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(label)
                    .window_control_area(area)
                    .w(width)
                    .text_color(muted)
                    .child(
                        div()
                            .when_some(arriving, |mark, frame| mark.relative().top(frame.offset).opacity(frame.opacity))
                            .child(Icon::default().path(path).with_size(glyph)),
                    )
                    .when(close, |el| {
                        el.hover(move |style| style.bg(danger).text_color(on_danger))
                            .active(move |style| style.bg(danger_active).text_color(on_danger))
                    })
                    .when(!close, |el| {
                        el.hover(move |style| style.bg(hover).text_color(ink))
                            .active(move |style| style.bg(hover).text_color(ink))
                    })
                    .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                    .on_click(move |_, window, cx| match &handler {
                        Some(handler) => handler(action, window, cx),
                        None => perform_window_action(action, window),
                    })
            }))
    }
}
