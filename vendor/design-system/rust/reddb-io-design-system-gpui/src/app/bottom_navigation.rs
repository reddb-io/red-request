//! The destinations at the foot of a narrow window, as the web's `BottomNavigation`.
use super::markers::Markers;
use crate::base::parts::{measured, own_width, refusal};
use crate::base::spec_sizes::field_step;
use crate::base::{Badge, BadgeVariant, FieldSize, Tone, motion, status_mark};
use crate::specs::{bottom_navigation as spec, status_indicator as status_spec};
use crate::{Appearance, ContainerStep, IconName, TextRole, TypeRole as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, transparent_black,
};
use std::rc::Rc;

/// One destination, with what waits there.
#[derive(Clone, Debug)]
pub struct BottomNavigationItem {
    pub id: SharedString,
    pub label: SharedString,
    href: Option<SharedString>,
    icon: Option<IconName>,
    fallback: Option<SharedString>,
    markers: Markers,
    expanded: Option<bool>,
    disabled: bool,
}

impl BottomNavigationItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            href: None,
            icon: None,
            fallback: None,
            markers: Markers::default(),
            expanded: None,
            disabled: false,
        }
    }

    /// The page it opens, which makes it a link. Without it the item is a button.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Initials where there is no glyph.
    pub fn fallback(mut self, initials: impl Into<SharedString>) -> Self {
        self.fallback = Some(initials.into());
        self
    }

    /// How many notifications wait there. Above 99 it shows "99+" and still announces the number.
    pub fn badge(mut self, count: usize) -> Self {
        self.markers.count(count);
        self
    }

    /// A short word in place of a count.
    pub fn badge_text(mut self, text: impl Into<SharedString>) -> Self {
        self.markers.word(text.into());
        self
    }

    /// The whole notice for assistive technology, such as "91 unread conversations".
    pub fn badge_label(mut self, label: impl Into<SharedString>) -> Self {
        self.markers.label = Some(label.into());
        self
    }

    pub fn badge_tone(mut self, tone: Tone) -> Self {
        self.markers.tone = tone;
        self
    }

    /// Presence or health, with the words that carry its meaning beyond the colour.
    pub fn status(mut self, label: impl Into<SharedString>, tone: Tone) -> Self {
        self.markers.status = Some((label.into(), tone));
        self
    }

    /// Every notice and status of another surface's item.
    pub(super) fn with_markers(mut self, markers: Markers) -> Self {
        self.markers = markers;
        self
    }

    /// Whether the menu this destination owns is open.
    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type Select = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Destinations side by side at the foot of a window, one of them the current page. They share
/// the width, and on a narrow window they take it by the length of their names.
#[derive(IntoElement)]
pub struct BottomNavigation {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<BottomNavigationItem>,
    current: Option<SharedString>,
    size: FieldSize,
    on_select: Option<Select>,
}

impl BottomNavigation {
    /// `label` names the landmark for assistive technology. Every destination needs an id of its own.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = BottomNavigationItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            current: None,
            size: FieldSize::default(),
            on_select: None,
        }
    }

    /// The destination of the current page. Leave it out on a page that is none of them.
    pub fn current_id(mut self, id: impl Into<SharedString>) -> Self {
        self.current = Some(id.into());
        self
    }

    /// The size of the glyphs, their counts and statuses, the names and the room around them,
    /// relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Asks for a destination. The page and the current one stay the application's.
    pub fn on_select(mut self, select: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }
}

impl RenderOnce for BottomNavigation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        if let Some(current) = &self.current
            && self.items.iter().filter(|item| item.id == *current).count() != 1
        {
            let reason = format!("The current page \"{current}\" must be exactly one of the destinations.");
            return refusal(a, self.id, self.label, reason);
        }
        let p = a.palette();
        // The Spec's parts at this size, the same as the web's.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let status = status_spec::resolve(status_spec::Props { size: field_step!(status_spec, self.size) });
        let width = own_width(&self.id, window, cx);
        let narrow = width.read(cx).is_some_and(|width| width < a.container(ContainerStep::Lg));
        let (ink, muted, hover, focus) = (p.ink.gpui(), p.muted.gpui(), p.hover.gpui(), a.workspace_colors().focus.gpui());
        let face = slots.face.resolve_box(a).unwrap_or_default();
        let (disc, dot) = (slots.badge.resolve_box(a).unwrap_or_default(), status.mark.resolve_box(a).unwrap_or_default());
        let (inset, sides) = (slots.item.resolve_padding_y(a), slots.list.resolve_padding_x(a));
        let role = slots.item.resolve_role(a).unwrap_or(TextRole::Caption);
        // The destination a person has just gone to answers: its glyph pops, as a changed Badge does.
        let went = {
            use std::hash::{Hash as _, Hasher as _};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            self.current.hash(&mut hasher);
            motion::jump(a, ElementId::from((self.id.clone(), "current")), hasher.finish(), window, cx).unwrap_or(1.)
        };
        let entries: Vec<Div> = self
            .items
            .into_iter()
            .map(|item| {
                let current = self.current.as_ref() == Some(&item.id);
                let (shown, announced) = (item.markers.shown(), item.markers.announced(&item.label));
                let mark = item.icon.map(|icon| {
                    icon.render(if current { face * went } else { face }).flex_none().text_color(if current { ink } else { muted }).into_any_element()
                });
                let mark = mark.or_else(|| item.fallback.map(IntoElement::into_any_element));
                let glyph = (mark.is_some() || !item.markers.is_empty()).then(|| {
                    div()
                        .relative()
                        .flex_none()
                        .size(face)
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(mark)
                        .children(item.markers.status.as_ref().map(|(_, tone)| {
                            // On the glyph's lower corner, half out of it.
                            div().absolute().right(-dot / 2.).bottom(-dot / 2.).child(status_mark(a, *tone, dot, 1.))
                        }))
                        .children(shown.map(|shown| {
                            // Beside the glyph, which is about as small as the count itself.
                            let badge = Badge::new(a, (self.id.clone(), SharedString::from(format!("{}-badge", item.id))), shown);
                            let badge = badge.tone(item.markers.tone).variant(BadgeVariant::Filled).round(disc);
                            div().absolute().left(face).top(-disc / 2.).child(badge)
                        }))
                });
                let select = self.on_select.clone().filter(|_| !item.disabled);
                let id = item.id.clone();
                let target = slots
                    .item
                    .apply(div(), a)
                    .id((self.id.clone(), item.id.clone()))
                    .test_support()
                    .role(if item.href.is_some() { Role::Link } else { Role::Button })
                    .aria_label(announced)
                    .aria_selected(current)
                    .when_some(item.expanded, |target, open| target.aria_expanded(open))
                    .flex_1()
                    .w_full()
                    // The selection's edge against the bar's own, there on every destination so
                    // that moving it shifts nothing.
                    .border_t_2()
                    .border_color(if current { ink } else { transparent_black() })
                    .font_family(a.sans_family())
                    .type_role(a, role)
                    .text_color(if current { ink } else { muted })
                    .when(current, |target| target.bg(p.selected.gpui()).font_weight(FontWeight::MEDIUM))
                    .when(item.disabled, |target| target.opacity(0.5))
                    .when_some(select, |target, select| {
                        target
                            .tab_index(0)
                            .cursor_pointer()
                            .when(!current, |target| target.hover(move |style| style.bg(hover).text_color(ink)))
                            // The ring's lower edge comes out of the padding, so the bar keeps its height.
                            .focus_visible(move |style| style.border_2().border_color(focus).pb(inset - px(2.)))
                            .on_click(move |_, window, cx| select(&id, window, cx))
                    })
                    .children(glyph)
                    .child(div().max_w_full().truncate().child(item.label));
                let entry = slots.entry.apply(div(), a).flex_col();
                if narrow { entry.flex_auto() } else { entry.flex_1() }.child(target)
            })
            .collect();
        let list = div()
            .id((self.id.clone(), "list"))
            .role(Role::List)
            .w_full()
            .flex()
            .items_stretch()
            .overflow_x_scroll()
            .when(!narrow, |list| list.gap(slots.list.resolve_gap(a).unwrap_or_default()).px(sides))
            .children(entries);
        let bar = div()
            .id(self.id)
            .test_support()
            .role(Role::Navigation)
            .aria_label(self.label)
            .w_full()
            .border_t_1()
            .border_color(p.border_muted().gpui())
            .bg(p.sunken.gpui())
            .text_color(ink)
            .child(list);
        measured(bar, width).into_any_element()
    }
}
