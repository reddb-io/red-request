use crate::{Appearance, ControlSize, TextRole, TypeRole as _, specs::pagination as pagination_spec, specs::tabs as tabs_spec};
use gpui_kit::{
    AnyElement, App, Axis, Bounds, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Pixels, TestSupportExt as _, Window,
    base::{
        Button, LogicalStyledExt as _, Pagination as KitPagination,
        PaginationItem, PaginationState, Tab, Tabs as KitTabs,
    },
    canvas, div,
    prelude::FluentBuilder,
    px,
};
use std::{cell::RefCell, rc::Rc};

type Change<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// A Tabs' size, relative to Density: the eight control steps, `ThreeXs` to
/// `TwoXl` (`Sm` by default), level with a Button or field of the same size.
/// The shared Spec owns each size's height, inset and type role.
pub type TabsSize = tabs_spec::Size;

/// The tabs level with a control of this size.
impl From<ControlSize> for TabsSize {
    fn from(size: ControlSize) -> Self {
        match size {
            ControlSize::ThreeXs => Self::ThreeXs,
            ControlSize::TwoXs => Self::TwoXs,
            ControlSize::Xs => Self::Xs,
            ControlSize::Sm => Self::Sm,
            ControlSize::Md => Self::Md,
            ControlSize::Lg => Self::Lg,
            ControlSize::Xl => Self::Xl,
            ControlSize::TwoXl => Self::TwoXl,
        }
    }
}

/// How a Tabs draws its selection: `Underline` (default) or the quiet `Text`.
pub type TabsVariant = tabs_spec::Variant;

/// One tab with a stable value, a visible label and application-owned panel content.
pub struct TabItem {
    value: SharedString,
    label: SharedString,
    panel: Option<AnyElement>,
    disabled: bool,
    group: Option<SharedString>,
}

impl TabItem {
    /// Creates a tab. Values must be unique within the tab list.
    pub fn new(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        panel: impl IntoElement,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            panel: Some(panel.into_any_element()),
            disabled: false,
            group: None,
        }
    }

    /// Creates a tab with no panel, for a list-only Tabs whose caller draws
    /// the selected section in its own region.
    pub fn tab(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            panel: None,
            disabled: false,
            group: None,
        }
    }

    /// Skips this tab when moving focus and choosing a selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Files this tab under a group, such as `Request` or `Response`. An eyebrow
    /// heads each run of tabs sharing a group; the tabs stay one list in order.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }
}

/// A controlled Base tab list and its active panel.
#[derive(IntoElement)]
pub struct Tabs {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<TabItem>,
    value: Option<SharedString>,
    axis: Axis,
    disabled: bool,
    size: TabsSize,
    variant: Option<TabsVariant>,
    list_only: bool,
    bare: bool,
    inset: Pixels,
    fill: bool,
    leading: Option<AnyElement>,
    actions: Option<AnyElement>,
    hover_panel: Option<crate::specs::SpecSlot>,
    on_change: Option<Change<SharedString>>,
}

impl Tabs {
    /// Creates named tabs. Trigger IDs combine the list ID and the item value.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = TabItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            value: None,
            axis: Axis::Horizontal,
            disabled: false,
            size: TabsSize::Sm,
            variant: None,
            list_only: false,
            bare: false,
            inset: px(0.),
            fill: false,
            leading: None,
            actions: None,
            hover_panel: None,
            on_change: None,
        }
    }

    /// Selects on hover and applies the gallery's slot to the padded tab panel,
    /// just as the web's contentClass does.
    #[allow(dead_code)] // Only the Marketing kit asks for it.
    pub(crate) fn hover_panel(mut self, slot: crate::specs::SpecSlot) -> Self {
        self.hover_panel = Some(slot);
        self
    }

    /// Sets the size: `Xs`, `Sm` (default), `Md` or `Lg`, each relative to Density.
    /// A pane's primary navigation takes `Md`: its Label role reads a step above
    /// the section eyebrows under it, where `Sm`'s caption would match them. `Sm`
    /// is a strip inside a section.
    pub fn size(mut self, size: TabsSize) -> Self {
        self.size = size;
        self
    }

    /// Draws only the tablist; the caller renders the selected section in its own region.
    pub fn list_only(mut self, list_only: bool) -> Self {
        self.list_only = list_only;
        self
    }

    /// Leaves the rule under the list to a caller that draws its own header around it.
    pub(crate) fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// Insets the tabs and, on every side, the panel, and not the rule between them, for a Tabs
    /// that fills a framed pane.
    pub(crate) fn inset(mut self, inset: Pixels) -> Self {
        self.inset = inset;
        self
    }

    /// Sets how the selection is drawn: `Underline` (default), a rule under the
    /// list with the active tab on a selected surface, or the quiet `Text`,
    /// where only the active label's ink and weight change.
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Fills the parent's height: the panel, or a vertical tablist, takes the height left.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Places content before the tablist, outside its keyboard navigation.
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// Places actions beside the tablist, outside its keyboard navigation.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Sets the tablist's axis by its web name: `Horizontal` or `Vertical`.
    pub fn orientation(self, orientation: Axis) -> Self {
        self.axis(orientation)
    }

    /// Selects an enabled tab. An unavailable value resolves to the first enabled one.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Selects a horizontal or vertical tab list and corresponding arrow keys.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Disables nav and preserves the selected panel.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Requests a different tab on pointer activation, Enter or Space. Store it in the view.
    pub fn on_change(
        mut self,
        change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

/// Whether the tab list pulls back by its trigger inset. The quiet horizontal
/// strip has no resting surface, so a list leading its row starts its first
/// label on the content line and the hover surfaces hang into the gutter, as
/// the web's. The underline strip draws its rule from its edge, a vertical nav
/// starts on the panel inset, and a `leading` element keeps the list in place.
fn pulls_back(variant: TabsVariant, horizontal: bool, led: bool) -> bool {
    variant == TabsVariant::Text && horizontal && !led
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let selected = self
            .value
            .filter(|value| {
                self.items
                    .iter()
                    .any(|item| !item.disabled && &item.value == value)
            })
            .or_else(|| {
                self.items
                    .iter()
                    .find(|item| !item.disabled)
                    .map(|item| item.value.clone())
            });
        let horizontal = self.axis == Axis::Horizontal;
        // The Spec owns the rows, the gap, the list and trigger heights, each
        // size's trigger inset and type role, the panel inset and how a filled
        // Tabs gives the panel the height left, the same as the web recipe.
        let variant = self.variant.unwrap_or(if appearance.quiet_defaults() { TabsVariant::Text } else { TabsVariant::Underline });
        let slots = tabs_spec::resolve(tabs_spec::Props {
            size: self.size,
            fill: if self.fill { tabs_spec::Fill::True } else { tabs_spec::Fill::False },
            variant,
            orientation: if horizontal {
                tabs_spec::Orientation::Horizontal
            } else {
                tabs_spec::Orientation::Vertical
            },
        });
        let quiet = variant == TabsVariant::Text;
        let pull_back = pulls_back(variant, horizontal, self.leading.is_some());
        let bleed = slots.trigger.resolve_padding_x(appearance);
        // In a quiet region the quiet strip's active label takes the red copy
        // role (`accent-copy`, 4.5:1 on every ground), as the web's
        // `accent`. Text only: no red fill, outline or edge.
        let accent = quiet && appearance.quiet_defaults();
        let spatial = appearance.spatial();
        // The web holds each trigger to its step's control height exactly. A
        // vertical nav runs at a list's pitch: from 2xs to md, its step's row height.
        let trigger_height = match (self.size, horizontal) {
            (TabsSize::TwoXs, false) => spatial.row_2xs(),
            (TabsSize::Xs, false) => spatial.row_xs(),
            (TabsSize::Sm, false) => spatial.row_sm(),
            (TabsSize::Md, false) => spatial.row_md(),
            (TabsSize::ThreeXs, _) => spatial.control_height_3xs(),
            (TabsSize::TwoXs, _) => spatial.control_height_2xs(),
            (TabsSize::Xs, _) => spatial.control_height_xs(),
            (TabsSize::Sm, _) => spatial.control_height_sm(),
            (TabsSize::Md, _) => spatial.control_height_md(),
            (TabsSize::Lg, _) => spatial.control_height_lg(),
            (TabsSize::Xl, _) => spatial.control_height_xl(),
            (TabsSize::TwoXl, _) => spatial.control_height_2xl(),
        };
        let rule = appearance
            .system
            .tokens
            .measure_colors(appearance.scheme())
            .muted_surface
            .gpui();
        let framed = self.leading.is_some() || self.actions.is_some();
        let total = self.items.len();
        // The active edge arrives from the tab it left, on the motion level's
        // settle spring, as the web indicator slides: the box it left carried to
        // the active tab's box by translate and scale, from each tab's box as laid
        // out last frame. Calm lands at once.
        let active_index = self
            .items
            .iter()
            .position(|item| selected.as_ref() == Some(&item.value))
            .unwrap_or(0);
        let track = EdgeTrack::new(&self.id, Some(active_index), appearance, window, cx);
        let (to, insets) = (track.to, track.insets);
        // The panel follows the edge: it enters from the side the edge moved toward
        // and settles in place, moving only its paint, never its layout box.
        let along = to.map(|to| if horizontal { f32::from(to.origin.x) } else { f32::from(to.origin.y) });
        let (panel_offset, panel_opacity) =
            super::motion::settle_panel(self.id.clone(), active_index, along, appearance, window, cx);
        let list = KitTabs::new(self.id.clone())
            .axis(self.axis)
            .aria_label(self.label);
        let mut list = slots
            .list
            .apply_styled(list, appearance)
            .min_w_0()
            .border_color(rule)
            .when(horizontal, |list| {
                list.flex_row_dir(cx)
                    .when(framed, |list| list.flex_1())
                    .when(!framed && !quiet && !self.bare, |list| list.border_b_1())
            })
            .when(pull_back, |list| list.ms(-bleed, cx))
            .when(self.inset > px(0.), |list| list.px(self.inset))
            .when(!horizontal, |list| list.flex_col())
            // A vertical nav is its own column beside the panel: it keeps the
            // rule on its inline end even when quiet, as the web's list does.
            .when(!horizontal, |list| list.border_e(px(1.), cx));
        let mut panel = None;
        let mut group: Option<SharedString> = None;
        for (index, item) in self.items.into_iter().enumerate() {
            // An eyebrow heads each run of tabs that share a group.
            if item.group.is_some() && item.group != group {
                if let Some(name) = item.group.as_ref() {
                    list = list.child(
                        slots
                            .group
                            .apply(div(), appearance)
                            .child(name.to_uppercase()),
                    );
                }
            }
            group = item.group.clone();
            let active = selected.as_ref() == Some(&item.value);
            let disabled = self.disabled || item.disabled;
            let id = ElementId::from((self.id.clone(), item.value.to_string()));
            let tab = Tab::new(id.clone())
                .set_position(index + 1, total)
                .accessibility_label(item.label.clone())
                .selected(active)
                .disabled(disabled)
                .when_some(self.on_change.clone().filter(|_| !active), |tab, change| {
                    let value = item.value;
                    let (over, under) = (change.clone(), value.clone());
                    tab.on_click(move |_, window, cx| change(&value, window, cx))
                        .when(self.hover_panel.is_some() && !disabled, |tab| {
                            tab.on_mouse_move(move |_, window, cx| over(&under, window, cx))
                        })
                });
            let (tab, motion) = super::motion::selection_motion(
                tab, id.clone(), appearance, disabled, window, cx,
            );
            // Flourish: selected after it was drawn, the tab blinks once.
            let blink = super::motion::blink(appearance, id.clone(), active, window, cx);
            let tab = nav_control_surface(tab, appearance, item.label.clone(), active, disabled, Some(motion), quiet, true, accent, None);
            list = list.child(
                slots
                    .trigger
                    .apply_styled(tab, appearance)
                    .h(trigger_height)
                    .when_some(blink, |tab, opacity| tab.opacity(opacity))
                    .when(horizontal && !quiet, |tab| tab.rounded_b(px(0.)).mb(px(-1.)))
                    .child(track.measure(index))
                    .when(active && !quiet, |tab| {
                        let edge = if horizontal {
                            underline(appearance).when_some(insets, |edge, (left, _, right, _)| {
                                edge.left(left).right(right)
                            })
                        } else {
                            div()
                                .absolute()
                                .inset_e(px(0.), cx)
                                .top_0()
                                .bottom_0()
                                .when_some(insets, |edge, (_, top, _, bottom)| edge.top(top).bottom(bottom))
                                .w(px(2.))
                                .bg(appearance.palette().ink.gpui())
                        };
                        tab.child(edge)
                    }),
            );
            if active && !self.list_only {
                if let Some(content) = item.panel {
                    panel = Some(
                        slots
                            .content
                            .apply(appearance.text(TextRole::Body), appearance)
                            .when_some(self.hover_panel, |panel, slot| slot.apply(panel, appearance))
                            .id((id.clone(), "panel"))
                            .test_support()
                            .role(Role::TabPanel)
                            .aria_label(item.label)
                            .min_w_0()
                            .flex_1()
                            .relative()
                            .when(horizontal, |panel| panel.left(panel_offset))
                            .when(!horizontal, |panel| panel.top(panel_offset))
                            .opacity(panel_opacity)
                            .when(self.inset > px(0.), |panel| panel.p(self.inset))
                            .child(content),
                    );
                }
            }
        }
        let head = if framed {
            slots
                .header
                .apply(div(), appearance)
                .when(horizontal && !quiet, |header| header.border_b_1().border_color(rule))
                .when(!horizontal, |header| header.flex_col().items_stretch())
                .children(self.leading)
                .child(list)
                .children(self.actions)
                .into_any_element()
        } else {
            list.into_any_element()
        };
        slots
            .root
            .apply(div(), appearance)
            // The Spec insets the panel from the list's rule.
            .when(!horizontal, |root| root.flex_row_dir(cx))
            .child(head)
            .children(panel)
    }
}

/// A named pager for one-based local page navigation with GPUI Kit's bounded page window.
#[derive(IntoElement)]
pub struct Pagination {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    state: PaginationState,
    pages: Option<Vec<usize>>,
    previous: Option<SharedString>,
    next: Option<SharedString>,
    status: Option<SharedString>,
    page_name: Option<Rc<dyn Fn(usize) -> SharedString>>,
    size: Option<ControlSize>,
}

/// A pager's size: its own, else its group's. It is quieter than the Buttons beside it, so an
/// `Md` group, the default, draws it at `Sm`, as the web's `resolvePagerSize`.
fn pager_size(own: Option<ControlSize>, group: ControlSize) -> ControlSize {
    own.unwrap_or(if group == ControlSize::Md { ControlSize::Sm } else { group })
}

fn pager_slots(size: ControlSize) -> pagination_spec::Slots {
    use pagination_spec::Size;
    pagination_spec::resolve(pagination_spec::Props {
        size: match size {
            ControlSize::ThreeXs => Size::ThreeXs,
            ControlSize::TwoXs => Size::TwoXs,
            ControlSize::Xs => Size::Xs,
            ControlSize::Sm => Size::Sm,
            ControlSize::Md => Size::Md,
            ControlSize::Lg => Size::Lg,
            ControlSize::Xl => Size::Xl,
            ControlSize::TwoXl => Size::TwoXl,
        },
    })
}

impl Pagination {
    /// Creates a pager with a one-based current page out of `total` (the web's
    /// `pageCount`). No navigation is drawn for a single page. Previous and Next
    /// appear once labelled, as on the web.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        page: usize,
        total: usize,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            state: PaginationState::new(page, total),
            pages: None,
            previous: None,
            next: None,
            status: None,
            page_name: None,
            size: None,
        }
    }

    /// The size of every page and step, relative to Density. Defaults to the group's, or `Sm`.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Lists these pages, in order, in place of GPUI Kit's bounded window: the
    /// web's `pages`. Pages outside `1..=total` are left out.
    pub fn pages(mut self, pages: impl IntoIterator<Item = usize>) -> Self {
        let total = self.state.total_pages();
        self.pages = Some(pages.into_iter().filter(|page| (1..=total).contains(page)).collect());
        self
    }

    /// Draws a Previous control before the pages, with this visible and accessible name.
    pub fn previous_label(mut self, label: impl Into<SharedString>) -> Self {
        self.previous = Some(label.into());
        self
    }

    /// Draws a Next control after the pages, with this visible and accessible name.
    pub fn next_label(mut self, label: impl Into<SharedString>) -> Self {
        self.next = Some(label.into());
        self
    }

    /// Draws both Previous and Next, with these visible and accessible names.
    pub fn step_labels(
        self,
        previous: impl Into<SharedString>,
        next: impl Into<SharedString>,
    ) -> Self {
        self.previous_label(previous).next_label(next)
    }

    /// Localizes the accessible name of a numbered page, for example "Page 3".
    pub fn page_name(mut self, name: impl Fn(usize) -> SharedString + 'static) -> Self {
        self.page_name = Some(Rc::new(name));
        self
    }

    /// Adds caller-localized status text, such as "Page 3 of 10".
    pub fn status(mut self, status: impl Into<SharedString>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Disables requests while retaining the currently selected page.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state = self.state.disabled(disabled);
        self
    }

    /// Requests a different page. Store it in the owning view and redraw.
    pub fn on_change(mut self, change: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.state = self.state.on_change(change);
        self
    }

    fn button(
        &self,
        id: &str,
        label: SharedString,
        name: SharedString,
        destination: Option<usize>,
        selected: bool,
        opacity: Option<f32>,
    ) -> Button {
        let state = &self.state;
        let size = pager_size(self.size, self.appearance.control_size());
        let page = pager_slots(size).page;
        let disabled = destination.is_none() || state.is_disabled() || !state.has_on_change();
        let button = Button::new((self.id.clone(), id))
            .disabled(disabled)
            .accessibility_label(name)
            .aria_selected(selected)
            .when_some(
                destination.filter(|_| !selected && !disabled),
                |button, page| {
                    let state = state.clone();
                    button.on_click(move |_, window, cx| state.request_page(page, window, cx))
                },
            );
        // The Spec's page control, square at least, as on the web.
        page.apply_styled(nav_control(button, &self.appearance, label, selected, disabled), &self.appearance)
            .when(selected, |button| button.child(underline(&self.appearance)))
            .min_w(self.appearance.control_height(Some(size)))
            .when_some(opacity, |button, opacity| button.opacity(opacity))
    }
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items = match &self.pages {
            Some(pages) => pages.iter().copied().map(PaginationItem::Page).collect(),
            None => self.state.items(),
        };
        if items.is_empty() {
            return gpui_kit::Empty.into_any_element();
        }
        let appearance = &self.appearance;
        // The page moved to blinks once at expressive and playful, as a tab does.
        let motion = appearance.for_app(cx);
        let depth = motion.motion_spec().blink_opacity;
        let blink = super::motion::flourish_time(
            ElementId::from((self.id.clone(), "blink")),
            self.state.current_page() as u64,
            super::motion::flourish_run(&motion, depth),
            window,
            cx,
        )
        .map(|t| super::motion::blink_opacity(t, depth));
        let pages = items.into_iter().map(|item| match item {
            PaginationItem::Page(page) => {
                let selected = page == self.state.current_page();
                let name = self
                    .page_name
                    .as_ref()
                    .map_or_else(|| format!("Page {page}").into(), |name| name(page));
                self.button(
                    &format!("page-{page}"),
                    page.to_string().into(),
                    name,
                    Some(page),
                    selected,
                    blink.filter(|_| selected),
                )
                .into_any_element()
            }
            PaginationItem::Ellipsis(_) => appearance
                .text(TextRole::Caption)
                .text_color(appearance.palette().muted.gpui())
                .px(appearance.spatial().gap_md())
                .child("…")
                .into_any_element(),
        });
        let slots = pager_slots(pager_size(self.size, appearance.control_size()));
        let root = KitPagination::new(self.id.clone(), self.state.clone())
            .accessibility_label(self.label.clone());
        slots
            .list
            .apply_styled(slots.root.apply_styled(root, appearance), appearance)
            .flex_row_dir(cx)
            .flex_wrap()
            .when_some(self.previous.clone(), |root, label| {
                root.child(self.button("previous", label.clone(), label, self.state.previous_page(), false, None))
            })
            .children(pages)
            .when_some(self.next.clone(), |root, label| {
                root.child(self.button("next", label.clone(), label, self.state.next_page(), false, None))
            })
            .when_some(self.status.clone(), |root, status| {
                root.child(
                    slots
                        .status
                        .apply_text(div(), appearance)
                        .font_family(appearance.sans_family())
                        .id((self.id, "status"))
                        .test_support()
                        .role(Role::Status)
                        .aria_label(status.clone())
                        .child(status),
                )
            })
            .into_any_element()
    }
}

pub(super) fn nav_control<
    T: Styled + StatefulInteractiveElement + ParentElement + FluentBuilder,
>(
    control: T,
    appearance: &Appearance,
    label: SharedString,
    selected: bool,
    disabled: bool,
) -> T {
    nav_control_surface(control, appearance, label, selected, disabled, None, false, false, false, None)
}

/// A navigation control whose label is set in `weight`, as a web Button's is.
pub(super) fn nav_control_weighted<
    T: Styled + StatefulInteractiveElement + ParentElement + FluentBuilder,
>(
    control: T,
    appearance: &Appearance,
    label: SharedString,
    disabled: bool,
    weight: FontWeight,
) -> T {
    nav_control_surface(control, appearance, label, false, disabled, None, false, false, false, Some(weight))
}

fn nav_control_surface<T: Styled + StatefulInteractiveElement + ParentElement + FluentBuilder>(
    control: T,
    appearance: &Appearance,
    label: SharedString,
    selected: bool,
    disabled: bool,
    motion: Option<super::motion::ControlFrame>,
    // The quiet `text` emphasis: no selected surface.
    quiet: bool,
    // A tab's label at rest takes the muted ink (`label_ink`).
    muted_rest: bool,
    // The active label in the red copy role (`Tabs` in a quiet region).
    accent: bool,
    // The label's weight when it is not the selected/unselected pair's.
    weight: Option<FontWeight>,
) -> T {
    let palette = appearance.palette();
    let active_ink = if accent {
        appearance
            .accent_copy_color()
            .map_or(palette.primary.gpui(), |color| color.gpui())
    } else {
        palette.ink.gpui()
    };
    let face_selected = selected && !quiet;
    let focus = appearance.workspace_colors().focus.gpui();
    let hover = palette.hover.gpui();
    control
        .h(appearance.spatial().control_height_md())
        .flex_shrink_0()
        .px(appearance.control_inset())
        .rounded(appearance.radius())
        .relative()
        .font_family(appearance.sans_family())
        .type_role(appearance, appearance.label_role())
        .text_color(label_ink(palette, selected, active_ink, muted_rest))
        .when(face_selected && motion.is_none(), |control| control.bg(palette.selected.gpui()))
        .when_some(motion, |control, frame| control.child(frame.selection_face(appearance, face_selected)))
        .when(disabled, |control| {
            control.opacity(0.5).cursor_not_allowed()
        })
        .when(!disabled, |control| {
            let tactile = motion.is_none() && appearance.motion_spec().press_scale < 0.999;
            control
                .cursor_pointer()
                .when(tactile, |control| control.active(|style| style.top(px(1.))))
                .when(!face_selected && motion.is_none(), |control| {
                    control.hover(move |style| style.bg(hover))
                })
                .focus_visible(move |style| super::motion::focus_ring(style, focus))
        })
        .child(
            div()
                .font_weight(weight.unwrap_or(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                }))
                .child(label),
        )
}

/// The ink of a navigation control's label: `active` when selected. A tab at
/// rest takes the muted ink in both variants, as the web's
/// `data-[state=inactive]:text-ink-muted`, so only the active label reads in
/// full; a dialog or disclosure trigger or a pagination link keeps the full ink.
fn label_ink(palette: &crate::Palette, selected: bool, active: gpui_kit::Hsla, muted_rest: bool) -> gpui_kit::Hsla {
    if selected {
        active
    } else if muted_rest {
        palette.muted.gpui()
    } else {
        palette.ink.gpui()
    }
}

/// The edge of a list's chosen entry on its way from the one it left, on the motion level's settle
/// spring, as the web `edgeIndicator`: it is carried by translate and scale between the entries'
/// boxes as laid out last frame. Calm lands at once.
pub(super) struct EdgeTrack {
    boxes: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
    /// The chosen entry's own box, once it has been laid out.
    pub(super) to: Option<Bounds<Pixels>>,
    /// The box the edge draws, as insets from the chosen entry's own: left, top, right, bottom.
    pub(super) insets: Option<(Pixels, Pixels, Pixels, Pixels)>,
}

impl EdgeTrack {
    pub(super) fn new(id: &ElementId, chosen: Option<usize>, appearance: &Appearance, window: &mut Window, cx: &mut App) -> Self {
        let boxes = window
            .use_keyed_state((id.clone(), "tab-boxes"), cx, |_, _| {
                Rc::new(RefCell::new(Vec::<Option<Bounds<Pixels>>>::new()))
            })
            .read(cx)
            .clone();
        let to = chosen.and_then(|chosen| boxes.borrow().get(chosen).copied().flatten());
        let drawn = chosen.and_then(|chosen| super::motion::settle_edge(id.clone(), chosen, to, appearance, window, cx));
        let insets = to.zip(drawn).map(|(to, at)| {
            let (left, top) = (at.origin.x - to.origin.x, at.origin.y - to.origin.y);
            (left, top, to.size.width - left - at.size.width, to.size.height - top - at.size.height)
        });
        Self { boxes, to, insets }
    }

    /// Records the box of entry `index` as it is laid out. Give it to that entry, over all of it.
    pub(super) fn measure(&self, index: usize) -> AnyElement {
        let boxes = self.boxes.clone();
        canvas(
            move |rect, _, _| {
                let mut boxes = boxes.borrow_mut();
                if boxes.len() <= index {
                    boxes.resize(index + 1, None);
                }
                boxes[index] = Some(rect);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
        .into_any_element()
    }
}

pub(super) fn underline(appearance: &Appearance) -> gpui_kit::Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(2.))
        .bg(appearance.palette().ink.gpui())
}

#[cfg(test)]
mod tests {
    use super::{TabsSize, TabsVariant, label_ink, tabs_spec};
    use crate::specs::SpecPadding;

    /// A tab at rest reads in the muted ink in light and dark, as the web's
    /// `text-ink-muted` (light rgb(74, 81, 98), dark rgb(147, 147, 155)); the
    /// active tab keeps its own ink, and other navigation controls the full ink.
    #[test]
    fn a_tab_at_rest_reads_in_the_muted_ink_as_the_web_in_both_schemes() {
        use crate::{Appearance, Scheme};
        use gpui_kit::{HeadlessAppContext, platform};
        use std::sync::Arc;
        let rgb = |c: gpui_kit::Hsla| {
            let c: gpui_kit::Rgba = c.into();
            [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8)
        };
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            for (scheme, muted) in [(Scheme::Light, [74, 81, 98]), (Scheme::Dark, [147, 147, 155])] {
                appearance.set_scheme(scheme, cx);
                let palette = *appearance.palette();
                let active = palette.ink.gpui();
                assert_eq!(rgb(label_ink(&palette, false, active, true)), muted, "{scheme:?}");
                assert_eq!(label_ink(&palette, true, active, true), active);
                assert_eq!(label_ink(&palette, false, active, false), palette.ink.gpui());
            }
        });
    }

    /// A vertical nav's labels and group eyebrows start on the panel inset
    /// (inset-md) up to md, so a nav set flush in a pane lines up with the
    /// content above it; a horizontal strip and lg keep their own insets.
    #[test]
    fn a_vertical_nav_starts_its_labels_on_the_panel_inset_up_to_md() {
        let resolve = |size, orientation| {
            tabs_spec::resolve(tabs_spec::Props { size, fill: tabs_spec::Fill::False, variant: TabsVariant::Text, orientation })
        };
        for size in [TabsSize::ThreeXs, TabsSize::TwoXs, TabsSize::Xs, TabsSize::Sm, TabsSize::Md] {
            let slots = resolve(size, tabs_spec::Orientation::Vertical);
            assert_eq!(slots.trigger.padding_x, Some(SpecPadding::Md), "{size:?}");
            assert_eq!(slots.group.padding_x, Some(SpecPadding::Md), "{size:?}");
        }
        assert_eq!(resolve(TabsSize::Sm, tabs_spec::Orientation::Horizontal).trigger.padding_x, Some(SpecPadding::Sm));
        assert_eq!(resolve(TabsSize::Lg, tabs_spec::Orientation::Vertical).trigger.padding_x, Some(SpecPadding::Lg));
    }

    #[test]
    fn a_quiet_strip_leading_its_row_pulls_back_by_its_trigger_inset() {
        use super::pulls_back;
        for size in [
            TabsSize::ThreeXs,
            TabsSize::TwoXs,
            TabsSize::Xs,
            TabsSize::Sm,
            TabsSize::Md,
            TabsSize::Lg,
            TabsSize::Xl,
            TabsSize::TwoXl,
        ] {
            let slots = tabs_spec::resolve(tabs_spec::Props {
                size,
                fill: tabs_spec::Fill::False,
                variant: TabsVariant::Text,
                orientation: tabs_spec::Orientation::Horizontal,
            });
            // The pull-back is the step's trigger inset, which is never zero.
            assert!(!matches!(slots.trigger.padding_x, None | Some(SpecPadding::None)), "{size:?}");
        }
        assert!(pulls_back(TabsVariant::Text, true, false));
        // A leading element, the underline strip and a vertical nav keep their place.
        assert!(!pulls_back(TabsVariant::Text, true, true));
        assert!(!pulls_back(TabsVariant::Underline, true, false));
        assert!(!pulls_back(TabsVariant::Text, false, false));
    }
}
