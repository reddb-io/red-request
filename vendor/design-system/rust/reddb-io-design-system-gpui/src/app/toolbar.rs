use crate::{Appearance, specs::toolbar as spec};
use crate::base::{IconButton, focus::KitFocusRing as _, roving::RovingFocus};
use gpui_kit::component::{Disableable as _, button::Button};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, accesskit::Orientation, div, px,
};

enum Control {
    Button(Button),
    Icon(IconButton),
}

/// An action with a stable identifier inside its toolbar.
pub struct ToolbarItem {
    id: usize,
    control: Control,
    disabled: bool,
    separator: bool,
}

impl ToolbarItem {
    pub fn new(id: usize, button: Button) -> Self {
        Self {
            id,
            control: Control::Button(button),
            disabled: false,
            separator: false,
        }
    }

    /// A glyph whose label is its accessible name and tooltip.
    pub fn icon(id: usize, button: IconButton) -> Self {
        Self {
            id,
            control: Control::Icon(button),
            disabled: false,
            separator: false,
        }
    }

    /// Draws a divider before this item to separate groups. It adds no focus stop.
    pub fn separator_before(mut self) -> Self {
        self.separator = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Whether a toolbar draws its own box, as the web's `appearance`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolbarAppearance {
    /// Its own box: an `inset-sm` padding, `md` radius and the muted edge on the page ground.
    #[default]
    Outline,
    /// No box, for a toolbar inside a panel, header or footer bar that already has one.
    Plain,
}

/// A named group of buttons with one tab stop and wrapping arrow navigation.
pub struct Toolbar {
    id: ElementId,
    label: SharedString,
    axis: Axis,
    appearance: ToolbarAppearance,
    focus: RovingFocus,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            axis: Axis::Horizontal,
            appearance: ToolbarAppearance::Outline,
            focus: RovingFocus::default(),
        }
    }

    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// Draws its own box (`Outline`, the default) or none (`Plain`).
    pub fn appearance(mut self, appearance: ToolbarAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// No box: for a toolbar inside a panel, header or footer bar that already has one.
    pub fn plain(self) -> Self {
        self.appearance(ToolbarAppearance::Plain)
    }

    pub fn render(&self, a: &Appearance, items: Vec<ToolbarItem>, cx: &App) -> AnyElement {
        self.render_as(self.appearance, a, items, cx)
    }

    /// Renders without a box whatever the caller chose: the bars a component owns, as the web's.
    pub(crate) fn render_plain(&self, a: &Appearance, items: Vec<ToolbarItem>, cx: &App) -> AnyElement {
        self.render_as(ToolbarAppearance::Plain, a, items, cx)
    }

    fn render_as(
        &self,
        appearance: ToolbarAppearance,
        a: &Appearance,
        items: Vec<ToolbarItem>,
        cx: &App,
    ) -> AnyElement {
        let focus = self.focus.prepare(
            items
                .iter()
                .filter(|item| !item.disabled)
                .map(|item| item.id)
                .collect(),
            None,
            cx,
        );
        let axis = self.axis;
        let children: Vec<_> = items
            .into_iter()
            .enumerate()
            .flat_map(|(index, item)| {
                let target = focus.target(item.id);
                let control = match item.control {
                    Control::Button(button) => {
                        let button = button
                            .disabled(item.disabled)
                            .keyboard_focus_ring(a.workspace_colors().focus.gpui());
                        match target {
                            Some((handle, stop)) => button.track_focus(handle).tab_stop(stop),
                            None => button.tab_stop(false),
                        }
                        .into_any_element()
                    }
                    Control::Icon(button) => {
                        let button = button.disabled(item.disabled);
                        match target {
                            Some((handle, stop)) => button.managed_focus(handle, stop),
                            None => button,
                        }
                        .into_any_element()
                    }
                };
                let separator = (item.separator && index > 0).then(|| {
                    let line = div().flex_none().bg(a.palette().border.gpui());
                    let length = a.spatial().icon_size_md();
                    if axis == Axis::Horizontal {
                        line.w(px(1.)).h(length)
                    } else {
                        line.h(px(1.)).w(length)
                    }
                    .into_any_element()
                });
                separator.into_iter().chain([control])
            })
            .collect();
        let slots = spec::resolve(spec::Props {
            appearance: match appearance {
                ToolbarAppearance::Outline => spec::Appearance::Outline,
                ToolbarAppearance::Plain => spec::Appearance::Plain,
            },
            orientation: if axis == Axis::Horizontal {
                spec::Orientation::Horizontal
            } else {
                spec::Orientation::Vertical
            },
            size: spec::Size::Md,
        });
        slots
            .root
            .apply(div(), a)
            .id(self.id.clone())
            .test_support()
            .role(Role::Toolbar)
            .aria_label(self.label.clone())
            .aria_orientation(if axis == Axis::Horizontal {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            })
            .min_w_0()
            .on_key_down(move |event, window, cx| {
                focus.move_focus(axis, event, window, cx);
            })
            .children(children)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IconName, Scheme};
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, Window, WindowBounds,
        WindowOptions, open_window, platform, point, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Bars {
        a: Appearance,
        outline: Toolbar,
        plain: Toolbar,
    }

    impl Render for Bars {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            let item = |id: &'static str| {
                vec![ToolbarItem::icon(0, IconButton::new(a, id, "Refresh", IconName::Refresh))]
            };
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(self.outline.render(a, item("in-outline"), cx))
                .child(self.plain.render(a, item("in-plain"), cx))
        }
    }

    #[test]
    fn outline_is_the_default_box_and_plain_draws_none() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, inset) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let inset = a.spatial().inset_sm();
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(400.), px(200.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Bars {
                        a,
                        outline: Toolbar::new("outline", "Outline"),
                        plain: Toolbar::new("plain", "Plain").plain(),
                    })
                },
            )
            .unwrap();
            (handle, inset)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let offset = |bar: &'static str, item: &'static str| {
                let (bar, item) = (window.find(bar).bounds(), window.find(item).bounds());
                (item.left() - bar.left(), item.top() - bar.top())
            };
            // Inside the 1px muted edge and the `inset-sm` padding, as the web's outline.
            let boxed = inset + px(1.);
            assert_eq!(offset("outline", "in-outline"), (boxed, boxed));
            assert_eq!(offset("plain", "in-plain"), (px(0.), px(0.)));
        })
        .unwrap();
    }
}
