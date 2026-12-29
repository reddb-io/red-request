//! One destination in a navigation list, as the web's `NavItem`.
use crate::base::spec_sizes::field_step;
use crate::base::{Badge, BadgeVariant, FieldSize, motion};
use crate::{Appearance, IconName, specs::nav_item as spec};
use gpui_kit::base::LogicalStyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px, transparent_black,
};
use std::rc::Rc;

/// One entry in a sidebar, a bar or a drawer: a link when it goes somewhere, a button when it only
/// does something. The children replace the drawn label, which still names the entry.
#[derive(IntoElement)]
pub struct NavItem {
    appearance: Appearance,
    id: ElementId,
    size: FieldSize,
    row: NavRow,
    children: crate::Children,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl NavItem {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            size: FieldSize::Md,
            row: NavRow { label: label.into(), ..Default::default() },
            children: crate::Children::new(),
            on_click: None,
        }
    }

    /// The row's height, inset, glyph and text together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The page it opens, which makes it a link. Without it the entry is a button.
    pub fn href(mut self, _: impl Into<SharedString>) -> Self {
        self.row.link = true;
        self
    }

    /// Where the person is: the selected surface, full ink and an ink bar on the start edge.
    pub fn current(mut self, current: bool) -> Self {
        self.row.current = current;
        self
    }

    /// Dims the entry and keeps it out of the pointer's and the keyboard's reach.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.row.disabled = disabled;
        self
    }

    /// A decorative glyph before the label, sized with it.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.row.icon = Some(icon);
        self
    }

    /// Content at the end of the row, such as a key or a count.
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.row.trailing = Some(trailing.into_any_element());
        self
    }

    /// A count or a short marker at the end of the row.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.row.trailing = Some(count_badge(&self.appearance, &self.id, badge.into()));
        self
    }

    /// Hears a press, or Enter and Space with the focus on the row.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for NavItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for NavItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let mut row = self.row;
        if !self.children.is_empty() {
            row.content = Some(div().flex().items_center().min_w_0().children(self.children).into_any_element());
        }
        let press = self.on_click.filter(|_| !row.disabled);
        row.clickable = press.is_some();
        row.render(&self.appearance, &slots, self.id, cx)
            .when_some(press, |row, press| row.on_click(move |event, window, cx| press(event, window, cx)))
            .test_support()
    }
}

/// The web's `variant="filled"` neutral count.
pub(super) fn count_badge(a: &Appearance, id: &ElementId, badge: SharedString) -> AnyElement {
    Badge::new(a, (id.clone(), "badge"), badge).variant(BadgeVariant::Filled).into_any_element()
}

/// What a destination row draws.
#[derive(Default)]
pub(super) struct NavRow {
    pub label: SharedString,
    pub icon: Option<IconName>,
    /// Drawn in the label's place.
    pub content: Option<AnyElement>,
    pub trailing: Option<AnyElement>,
    pub current: bool,
    pub disabled: bool,
    pub link: bool,
    pub clickable: bool,
}

impl NavRow {
    /// The web NavItem's anatomy: the shared selection language when current (the selected
    /// surface, full-weight foreground ink and a 2px ink bar on the start edge), muted ink and a
    /// transparent edge elsewhere, so moving the current destination shifts nothing. The Spec's
    /// `root` and `glyph` set its height, inset, glyph pairing and type. Callers finish it with
    /// `test_support`.
    pub fn render(self, a: &Appearance, slots: &spec::Slots, id: ElementId, cx: &App) -> Stateful<gpui_kit::Div> {
        let p = a.palette();
        let (ink, focus, hover) = (p.ink.gpui(), a.workspace_colors().focus.gpui(), p.hover.gpui());
        // The size's glyph, as the web NavItem's `--reddb-glyph-size`.
        let glyph = slots.glyph.resolve_box(a).unwrap_or(px(a.label_glyph().size));
        let tone = if self.current { ink } else { p.muted.gpui() };
        slots
            .root
            .apply(div(), a)
            .id(id)
            .role(if self.link { Role::Link } else { Role::Button })
            .aria_label(self.label.clone())
            .aria_selected(self.current)
            .border_s(px(2.), cx)
            .rounded_e(a.radius(), cx)
            .border_color(if self.current { ink } else { transparent_black() })
            .text_color(tone)
            .when(self.current, |row| row.bg(p.selected.gpui()).font_weight(FontWeight::MEDIUM))
            .when(self.disabled, |row| row.opacity(0.5))
            .when(self.clickable && !self.disabled, |row| {
                row.tab_index(0)
                    .cursor_pointer()
                    .focus_visible(move |style| motion::focus_ring(style, focus))
                    .when(!self.current, |row| row.hover(move |style| style.bg(hover).text_color(ink)))
            })
            .children(self.icon.map(|icon| icon.render(glyph).flex_none().text_color(tone)))
            .child(div().flex_1().min_w_0().child(
                self.content.unwrap_or_else(|| div().truncate().child(self.label).into_any_element()),
            ))
            .children(self.trailing.map(|trailing| div().flex_none().child(trailing)))
    }
}
