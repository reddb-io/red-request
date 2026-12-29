//! What opens over a DataTable: the panels of its toolbar and the actions of a row.
use super::table::{TableActionItem, TableActionTone};
use crate::base::{overlays::overlay, roving::RovingFocus};
use crate::{Appearance, Plane, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    base::{Align, Placement, Positioner},
    deferred, div, px,
};
use std::rc::Rc;

pub(super) type Close = Rc<dyn Fn(&mut Window, &mut App)>;
pub(super) type Choose = Rc<dyn Fn(&TableActionItem, &mut Window, &mut App)>;

enum Content {
    /// Rows the arrows go along; choosing one closes the panel.
    Actions(Vec<TableActionItem>, Choose),
    Body(AnyElement),
}

/// A surface under the control that opened it, or at the pointer. It takes the focus while
/// it is open and gives it back.
#[derive(IntoElement)]
pub(super) struct TablePanel {
    a: Appearance,
    id: ElementId,
    name: SharedString,
    place: Bounds<Pixels>,
    align: Align,
    offset: Pixels,
    min_width: Pixels,
    padding: Pixels,
    radius: Pixels,
    on_close: Close,
    content: Content,
}

struct Open {
    surface: FocusHandle,
    place: Bounds<Pixels>,
    /// What had the focus before, once the panel has been drawn.
    before: Option<Option<FocusHandle>>,
    rows: RovingFocus<usize>,
}

impl TablePanel {
    fn new(a: &Appearance, id: impl Into<ElementId>, name: impl Into<SharedString>, place: Bounds<Pixels>, on_close: Close, content: Content) -> Self {
        Self {
            a: a.clone(),
            id: id.into(),
            name: name.into(),
            place,
            align: Align::Start,
            offset: px(4.),
            min_width: px(208.),
            padding: a.spatial().gap_sm(),
            radius: a.panel_radius(),
            on_close,
            content,
        }
    }

    pub fn actions(
        a: &Appearance,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        place: Bounds<Pixels>,
        items: Vec<TableActionItem>,
        on_close: Close,
        on_choose: Choose,
    ) -> Self {
        Self::new(a, id, name, place, on_close, Content::Actions(items, on_choose))
    }

    pub fn body(a: &Appearance, id: impl Into<ElementId>, name: impl Into<SharedString>, place: Bounds<Pixels>, on_close: Close, body: impl IntoElement) -> Self {
        Self::new(a, id, name, place, on_close, Content::Body(body.into_any_element()))
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn padding(mut self, padding: Pixels) -> Self {
        self.padding = padding;
        self
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }
}

impl RenderOnce for TablePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        let p = a.palette();
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, cx| Open {
            surface: cx.focus_handle(),
            place: self.place,
            before: None,
            rows: RovingFocus::default(),
        });
        let surface = open.read(cx).surface.clone();
        // The menu of another row takes the place of the one that was open.
        let moved = open.read(cx).place != self.place && !surface.contains_focused(window, cx);
        if moved || open.read(cx).before.is_none() {
            let (before, place) = (window.focused(cx), self.place);
            open.update(cx, |open, _| (open.before, open.place) = (Some(before), place));
            surface.focus(window, cx);
        }
        let close: Close = {
            let (open, surface, on_close) = (open.clone(), surface.clone(), self.on_close);
            Rc::new(move |window, cx| {
                // A press on another control takes the focus after this gives it back.
                if surface.contains_focused(window, cx)
                    && let Some(Some(before)) = open.read(cx).before.clone()
                {
                    before.focus(window, cx);
                }
                on_close(window, cx);
            })
        };
        let menu = matches!(self.content, Content::Actions(..));
        let mut keys: Vec<(FocusHandle, TableActionItem)> = Vec::new();
        let mut choose: Option<Choose> = None;
        let body: Vec<AnyElement> = match self.content {
            Content::Body(body) => vec![body],
            Content::Actions(items, on_choose) => {
                let mut body = Vec::new();
                let mut section = None;
                for (at, item) in items.into_iter().enumerate() {
                    if item.section.is_some() && item.section != section {
                        if at > 0 {
                            body.push(div().my(px(4.)).h(px(1.)).w_full().bg(p.border_muted().gpui()).into_any_element());
                        }
                        body.push(heading(a, item.section.clone().unwrap_or_default()).px(px(8.)).py(px(4.)).into_any_element());
                    }
                    section = item.section.clone();
                    let focus = open.read(cx).rows.ensure_target(at, cx);
                    let lit = focus.is_focused(window);
                    body.push(self::action(a, (self.id.clone(), item.id.clone()).into(), &item, lit, &focus, &surface, &close, &on_choose).into_any_element());
                    if !item.disabled {
                        keys.push((focus, item));
                    }
                }
                choose = Some(on_choose);
                body
            }
        };
        let on_key = {
            let close = close.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let key = event.keystroke.key.as_str();
                if key == "escape" {
                    cx.stop_propagation();
                    return close(window, cx);
                }
                let Some(choose) = choose.as_ref().filter(|_| !event.keystroke.modifiers.modified()) else { return };
                let marked = keys.iter().position(|(row, _)| row.is_focused(window));
                let next = match key {
                    "down" => Some(marked.map_or(0, |at| (at + 1) % keys.len().max(1))),
                    "up" => Some(marked.unwrap_or(0).checked_sub(1).unwrap_or(keys.len().saturating_sub(1))),
                    "home" => Some(0),
                    "end" => keys.len().checked_sub(1),
                    "tab" => {
                        cx.stop_propagation();
                        return close(window, cx);
                    }
                    "enter" | "space" => {
                        cx.stop_propagation();
                        if let Some((_, item)) = marked.and_then(|at| keys.get(at)) {
                            close(window, cx);
                            choose(item, window, cx);
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                if let Some((row, _)) = next.and_then(|at| keys.get(at)) {
                    row.focus(window, cx);
                    window.refresh();
                }
            }
        };
        let view = window.viewport_size();
        let margin = px(8.);
        let place = self.place;
        let panel = overlay(a, cx)
            .id(self.id.clone())
            .test_support()
            .role(if menu { Role::Menu } else { Role::Dialog })
            .aria_label(self.name)
            .bg(p.overlay().gpui())
            .border_color(p.overlay_border().gpui())
            .rounded(self.radius)
            .p(self.padding)
            .flex()
            .flex_col()
            .min_w(self.min_width.min(view.width - margin * 2.))
            .max_w(view.width - margin * 2.)
            .max_h(view.height - margin * 2.)
            .overflow_y_scroll()
            .track_focus(&surface)
            .when(!menu, |panel| panel.tab_group())
            .on_key_down(on_key)
            .on_mouse_down_out(move |event, window, cx| {
                // The control that opened it answers its own click.
                if !place.contains(&event.position) {
                    close(window, cx);
                }
            })
            .children(body);
        let panel = crate::base::motion::surface_pop(div().child(panel), (self.id, "pop"), a);
        let panel = deferred(
            Positioner::side(place)
                .placement(Placement::Bottom)
                .align(self.align)
                .offset(self.offset)
                .margin(margin)
                .occlude()
                .child(crate::on_plane(Plane::Overlay, panel)),
        )
        .with_priority(crate::base::layer::popup());
        // It takes no room beside the controls around it.
        div().absolute().size_0().child(panel)
    }
}

/// A section's name over its rows: the web's caption capitals.
pub(super) fn heading(a: &Appearance, text: SharedString) -> gpui_kit::Div {
    a.text(TextRole::Caption)
        .font_family(a.tracked_sans_family(crate::LetterSpacing::Wide))
        .font_weight(FontWeight::MEDIUM)
        .text_color(a.palette().muted.gpui())
        .whitespace_nowrap()
        .child(SharedString::from(text.to_uppercase()))
}

#[allow(clippy::too_many_arguments)]
fn action(
    a: &Appearance,
    id: ElementId,
    item: &TableActionItem,
    lit: bool,
    focus: &FocusHandle,
    surface: &FocusHandle,
    close: &Close,
    choose: &Choose,
) -> impl IntoElement + use<> {
    let (p, s) = (a.palette(), a.spatial());
    let ink = match item.tone {
        TableActionTone::Danger => crate::base::feedback::colors(a, crate::base::Tone::Danger).foreground,
        TableActionTone::Default => p.ink,
    };
    let row = a
        .text(TextRole::Caption)
        .id(id)
        .test_support()
        .role(Role::MenuItem)
        .aria_label(item.label.clone())
        .track_focus(focus)
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(s.gap_lg())
        .rounded(corner(a))
        .px(px(8.))
        .py(px(6.))
        .text_color(ink.gpui())
        .whitespace_nowrap()
        .cursor_pointer()
        .when(lit, |row| row.bg(p.hover.gpui()))
        .child(div().min_w_0().truncate().child(item.label.clone()))
        .children(item.shortcut.clone().map(|keys| {
            a.text(TextRole::Caption).flex_none().font_family(a.mono_family()).text_color(p.muted.gpui()).child(keys)
        }));
    if item.disabled {
        return row.opacity(0.5).cursor_default().into_any_element();
    }
    let (here, surface) = (focus.clone(), surface.clone());
    let (close, choose, item) = (close.clone(), choose.clone(), item.clone());
    row.on_hover(move |over, window, cx| {
        if *over {
            here.focus(window, cx);
        } else if here.is_focused(window) {
            surface.focus(window, cx);
        }
        window.refresh();
    })
    .on_click(move |_, window, cx| {
        close(window, cx);
        choose(&item, window, cx);
    })
    .into_any_element()
}

/// The web's `rounded-sm`.
pub(crate) fn corner(a: &Appearance) -> Pixels {
    a.choice_radius()
}
