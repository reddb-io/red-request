use super::{ButtonVariant, FieldSize, Link, Popover, link::Navigate, motion, spec_sizes::field_step};
use crate::specs::{SpecText, breadcrumbs as spec};
use crate::{Appearance, ControlSize, TextRole, TypeRole as _};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Font, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, TextRun, Window,
    base::{ElementExt as _, LogicalStyledExt as _},
    div, font,
    prelude::FluentBuilder as _,
    px,
};
use std::{ops::Range, rc::Rc};

/// A destination or a plain-text crumb in a navigation trail.
#[derive(Clone)]
pub struct BreadcrumbItem {
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    current: bool,
}

impl BreadcrumbItem {
    /// Creates a plain-text crumb with a stable identity.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: one_line(label),
            href: None,
            current: false,
        }
    }

    /// Links this crumb when the trail has a navigation handler.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Marks the current page. It stays visible and cannot activate a destination.
    pub fn current(mut self) -> Self {
        self.current = true;
        self
    }

    fn linked(&self, navigate: bool) -> bool {
        !self.current && navigate && self.href.is_some()
    }
}

/// Layout policy when a breadcrumb trail exceeds its container.
#[derive(Clone, Copy, Default)]
pub enum BreadcrumbOverflow {
    /// Keeps the first and current crumbs and groups earlier middle items under More.
    #[default]
    Collapse,
    /// Keeps every crumb visible on as many rows as needed.
    Wrap,
}

/// An ordered navigation trail with optional destinations and container-aware overflow.
#[derive(IntoElement)]
pub struct Breadcrumbs {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<BreadcrumbItem>,
    overflow: BreadcrumbOverflow,
    more_label: SharedString,
    current_label: SharedString,
    size: FieldSize,
    navigate: Option<Navigate>,
}

impl Breadcrumbs {
    /// Creates a named trail. The collapsible More trigger has the ID `((id, "more"), "trigger")`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = BreadcrumbItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            overflow: BreadcrumbOverflow::Collapse,
            more_label: "More".into(),
            current_label: "Current page".into(),
            size: FieldSize::default(),
            navigate: None,
        }
    }

    /// Receives the destination when a non-current link is activated.
    pub fn on_navigate(
        mut self,
        navigate: impl Fn(&str, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.navigate = Some(Rc::new(navigate));
        self
    }

    /// Chooses what the trail does when there is insufficient room.
    pub fn overflow(mut self, overflow: BreadcrumbOverflow) -> Self {
        self.overflow = overflow;
        self
    }

    /// The size of the text, of the space between crumbs and of the More menu, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Localizes More and the announcement of the current page.
    pub fn labels(
        mut self,
        more: impl Into<SharedString>,
        current: impl Into<SharedString>,
    ) -> Self {
        self.more_label = one_line(more);
        self.current_label = current.into();
        self
    }
}

impl RenderOnce for Breadcrumbs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        // The Spec's text and space between crumbs, as on the web at each size.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let gap = slots.list.resolve_gap(appearance).unwrap_or_default();
        let role = slots.root.resolve_role(appearance).unwrap_or(TextRole::Caption);
        // A crumb that joins the trail while it is watched comes in as a new row does; one that
        // only leaves or returns from More was there all along.
        let crumbs = self.items.iter().map(|item| item.id.clone());
        let arriving = motion::row_arrivals(self.id.clone(), crumbs, appearance, window, cx);
        let mut hidden = 1..1;
        let mut root = slots
            .root
            .apply_styled(div(), appearance)
            .flex_col()
            .font_family(appearance.sans_family())
            .id(self.id.clone())
            .test_support()
            .role(Role::Navigation)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0();

        if matches!(self.overflow, BreadcrumbOverflow::Collapse) && self.items.len() > 2 {
            let width =
                window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| None::<Pixels>);
            if let Some(available) = width.read(cx).filter(|available| *available > px(0.)) {
                let target = appearance.spatial().target_min();
                let crumb = Font { weight: FontWeight::NORMAL, ..font(appearance.text_family(role)) };
                let widths = self
                    .items
                    .iter()
                    .map(|item| {
                        let text = text_width(window, appearance, &item.label, role, &crumb);
                        if item.linked(self.navigate.is_some()) {
                            text.max(target)
                        } else {
                            text
                        }
                    })
                    .collect::<Vec<_>>();
                // The More Button's own text, inset and edge.
                let step = self.size.header();
                let button = match step {
                    ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm => TextRole::Caption,
                    _ => appearance.label_role(),
                };
                let medium = Font { weight: FontWeight::MEDIUM, ..font(appearance.text_family(button)) };
                let more = (text_width(window, appearance, &self.more_label, button, &medium)
                    + 2. * (appearance.inset_for(Some(step)) + px(1.)))
                .max(target);
                let separator = text_width(window, appearance, &"/".into(), role, &crumb) + 2. * gap;
                let current = self
                    .items
                    .iter()
                    .position(|item| item.current)
                    .unwrap_or(self.items.len() - 1);
                hidden = collapse_middle(&widths, available, more, separator, current);
            }
            root = root.on_prepaint(move |bounds, _, cx| {
                if *width.read(cx) != Some(bounds.size.width) {
                    width.update(cx, |width, cx| {
                        *width = Some(bounds.size.width);
                        cx.notify();
                    });
                }
            });
        }

        let mut items = self.items.into_iter().enumerate();
        let mut children = Vec::new();
        while let Some((index, item)) = items.next() {
            let mut frame = arriving.get(&item.id).copied();
            let item = if !hidden.is_empty() && index == hidden.start {
                let hidden_items = std::iter::once(item)
                    .chain(items.by_ref().take(hidden.len() - 1).map(|(_, item)| item))
                    .collect::<Vec<_>>();
                let appearance = appearance.clone();
                let navigate = self.navigate.clone();
                let current = self.current_label.clone();
                frame = None;
                Popover::new(
                    &appearance,
                    (self.id.clone(), "more"),
                    self.more_label.clone(),
                    format!("{}: {}", self.label, self.more_label),
                )
                // The web's quiet More, one step under the trail.
                .variant(ButtonVariant::Ghost)
                .size(self.size.header())
                .content({
                    let appearance = appearance.clone();
                    move |panel, _, _| {
                        let navigate: Option<Navigate> = navigate.map(|navigate| {
                            Rc::new(
                                move |href: &str,
                                      event: &ClickEvent,
                                      window: &mut Window,
                                      cx: &mut App| {
                                    panel.dismiss(window, cx);
                                    navigate(href, event, window, cx);
                                },
                            ) as Navigate
                        });
                        div()
                            .id("crumbs")
                            .role(Role::List)
                            .flex()
                            .flex_col()
                            .gap(appearance.spatial().gap_md())
                            .children(hidden_items.into_iter().enumerate().map(|(index, item)| {
                                render_crumb(
                                    &appearance,
                                    &slots,
                                    item,
                                    &current,
                                    navigate.as_ref(),
                                    index + 1,
                                )
                            }))
                    }
                })
                .into_any_element()
            } else {
                render_crumb(
                    appearance,
                    &slots,
                    item,
                    &self.current_label,
                    self.navigate.as_ref(),
                    index + 1,
                )
            };
            // The web's separator: the muted ink at 70%.
            let with_separator = slots
                .item
                .apply_styled(div(), appearance)
                .min_w_0()
                .max_w_full()
                .flex_row_dir(cx)
                .when_some(frame, |part, frame| part.relative().top(frame.offset).opacity(frame.opacity))
                .when(index != 0, |part| {
                    part.child(
                        div()
                            .flex_none()
                            .text_color(SpecText::InkMuted.color(appearance).opacity(0.7))
                            .child("/"),
                    )
                })
                .child(item);
            children.push(with_separator);
        }

        root.child(
            slots
                .list
                .apply_styled(div(), appearance)
                .id("trail")
                .role(Role::List)
                .min_w_0()
                .flex_row_dir(cx)
                .when(matches!(self.overflow, BreadcrumbOverflow::Wrap), |row| {
                    row.flex_wrap()
                })
                .children(children),
        )
    }
}

fn render_crumb(
    appearance: &Appearance,
    slots: &spec::Slots,
    item: BreadcrumbItem,
    current: &SharedString,
    navigate: Option<&Navigate>,
    position: usize,
) -> AnyElement {
    let role = slots.root.resolve_role(appearance).unwrap_or(TextRole::Caption);
    let caption = div()
        .min_w_0()
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .type_role(appearance, role)
        .font_weight(FontWeight::NORMAL)
        .child(item.label.clone());
    let row = div().min_w_0().max_w_full();
    if let (false, Some(href), Some(navigate)) = (item.current, item.href, navigate) {
        let navigate = Rc::clone(navigate);
        row.id((item.id.clone(), "item"))
            .role(Role::ListItem)
            .aria_position_in_set(position)
            .child(
                Link::new(
                    appearance,
                    item.id,
                    item.label,
                    href,
                    move |href, event, window, cx| navigate(href, event, window, cx),
                )
                .caption()
                .role(role)
                .content(caption),
            )
            .into_any_element()
    } else {
        row.id(item.id)
            .test_support()
            .role(Role::ListItem)
            .aria_position_in_set(position)
            .aria_label(if item.current {
                format!("{}, {}", item.label, current).into()
            } else {
                item.label
            })
            .text_color(
                if item.current { slots.current.text } else { slots.root.text }
                    .map_or(appearance.palette().ink.gpui(), |text| text.color(appearance)),
            )
            .child(caption)
            .into_any_element()
    }
}

fn one_line(text: impl Into<SharedString>) -> SharedString {
    let text = text.into();
    if text.contains(['\r', '\n']) {
        text.replace(['\r', '\n'], " ").into()
    } else {
        text
    }
}

fn text_width(window: &Window, appearance: &Appearance, text: &SharedString, role: TextRole, face: &Font) -> Pixels {
    let run = TextRun {
        len: text.len(),
        font: face.clone(),
        ..Default::default()
    };
    let line = window.text_system().shape_line(
        text.clone(),
        appearance.text_size(role),
        &[run],
        None,
    );
    px(line.width.as_f32().ceil())
}

fn collapse_middle(
    widths: &[Pixels],
    available: Pixels,
    more: Pixels,
    separator: Pixels,
    current: usize,
) -> Range<usize> {
    let mut width = widths.iter().copied().fold(px(0.), |sum, item| sum + item)
        + separator * (widths.len().saturating_sub(1) as f32);
    if width <= available || current < 2 {
        return 1..1;
    }
    // Replacing the first middle item keeps the number of separators the same.
    width += more - widths[1];
    let mut end = 2;
    while width > available && end < current {
        width -= widths[end] + separator;
        end += 1;
    }
    1..end
}
