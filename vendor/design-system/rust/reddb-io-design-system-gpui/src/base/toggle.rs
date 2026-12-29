use super::roving::RovingFocus;
use crate::{Appearance, ControlSize, TextRole, TypeRole as _, specs::toggle_group as toggle_group_spec};
use gpui_kit::{
    AnyElement, App, Axis, ClickEvent, ElementId, Entity, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window,
    base::{LayoutDirection, LogicalStyledExt as _, Toggle, ToggleGroup as KitToggleGroup},
    div,
    prelude::FluentBuilder as _,
    px, transparent_black,
};
use std::rc::Rc;

type Change<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// A button that represents a persistent pressed state. Children, where it has any, are drawn in
/// place of its label, which keeps naming it.
#[derive(IntoElement)]
pub struct ToggleButton {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    pressed: bool,
    // The application holds the state, or the button keeps its own here.
    controlled: bool,
    held: Option<Entity<bool>>,
    allow_unpress: bool,
    icon: Option<crate::IconName>,
    disabled: bool,
    size: Option<ControlSize>,
    on_change: Option<Change<bool>>,
    on_click: Option<Change<ClickEvent>>,
    children: crate::Children,
    // A Swap brings its new face in, in place of the blink.
    swap: bool,
    // A segment of a `Filled` group: its selected fill alone marks it pressed.
    filled: bool,
    // A group's segment rounds only the group's outer corners, (start, end),
    // so its pressed fill stays square against its neighbours.
    segment: Option<(bool, bool)>,
    // A wrapped group's segment stands alone, two pixels thick at its foot, pressed or not.
    chip: bool,
}

/// A ToggleGroup's emphasis: `Outline` (default), edged and split by
/// dividers, or the quiet `Filled`, a muted track with no outer edge where the
/// pressed option's fill alone marks it.
pub type ToggleGroupVariant = toggle_group_spec::Variant;

impl ToggleButton {
    /// Creates a toggle with a stable ID, visible label and current pressed state. With `None`
    /// it keeps its own state, starting from [`Self::default_pressed`].
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        pressed: impl Into<Option<bool>>,
    ) -> Self {
        let pressed = pressed.into();
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            icon: None,
            pressed: pressed.unwrap_or(false),
            controlled: pressed.is_some(),
            held: None,
            allow_unpress: true,
            disabled: false,
            size: None,
            on_change: None,
            on_click: None,
            children: crate::Children::new(),
            swap: false,
            filled: false,
            segment: None,
            chip: false,
        }
    }

    /// Overrides the inherited `Appearance::control_size()` for this toggle.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Prevents pointer, keyboard and assistive technology activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The state it starts in when the application does not hold it. A later change does not
    /// replace what a person chose.
    pub fn default_pressed(mut self, pressed: bool) -> Self {
        if !self.controlled {
            self.pressed = pressed;
        }
        self
    }

    /// Whether activating a pressed toggle releases it. `true` by default; `false` for the only
    /// selection of a group.
    pub fn allow_unpress(mut self, allow: bool) -> Self {
        self.allow_unpress = allow;
        self
    }

    /// Requests the next pressed state. Store it in the owning view and redraw, unless the toggle
    /// keeps its own.
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }

    /// Hears every activation, after [`Self::on_change`].
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(click));
        self
    }

    /// Reads the state the toggle keeps where the application holds none.
    pub(super) fn hold(mut self, window: &mut Window, cx: &mut App) -> Self {
        if !self.controlled && self.held.is_none() {
            let start = self.pressed;
            let held = window.use_keyed_state((self.id.clone(), "pressed"), cx, |_, _| start);
            self.pressed = *held.read(cx);
            self.held = Some(held);
        }
        self
    }

    /// Whether it is pressed now, once [`Self::hold`] has read it.
    pub(super) fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// Draws a Swap's `face`, which comes in by itself where a toggle would blink.
    pub(super) fn swap(mut self, face: AnyElement) -> Self {
        self.swap = true;
        self.children.push(face);
        self
    }

    fn native(self, window: &mut Window, cx: &mut App) -> Toggle {
        let appearance = &self.appearance.for_app(cx);
        let palette = appearance.palette();
        let focus = appearance.workspace_colors().focus.gpui();
        let ink = palette.ink.gpui();
        let effective_size = self.size.unwrap_or(appearance.control_size());
        let role = if matches!(effective_size, ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm) {
            TextRole::Caption
        } else {
            appearance.label_role()
        };
        // Flourish: pressed after it was drawn (a newly chosen segment), the
        // toggle blinks once.
        let blink = super::motion::blink(appearance, self.id.clone(), self.pressed, window, cx).filter(|_| !self.swap);
        let (button, motion) = super::motion::selection_motion(
            Toggle::new(self.id.clone()), self.id, appearance, self.disabled, window, cx,
        );
        let radius = appearance.radius();
        let face = match self.segment {
            Some((start, end)) => motion.selection_face_shaped(
                appearance,
                self.pressed,
                div()
                    .when(start, |face| face.rounded_s(radius, cx))
                    .when(end, |face| face.rounded_e(radius, cx)),
            ),
            None => motion.selection_face(appearance, self.pressed),
        };
        button
            .accessibility_label(self.label.clone())
            .pressed(self.pressed)
            .disabled(self.disabled)
            .h(appearance.control_height(self.size))
            .flex_shrink_0()
            .px(appearance.inset_for(self.size))
            .font_family(appearance.sans_family())
            .type_role_tight(appearance, role)
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .styles(|state| state.disabled(|style| style.opacity(0.5)))
            .when_some(blink, |button, opacity| button.opacity(opacity))
            .when(!self.disabled, |button| {
                button
                    .cursor_pointer()
                    .focus_visible(move |style| super::motion::focus_ring(style, focus))
            })
            .when(self.on_change.is_some() || self.on_click.is_some() || self.held.is_some(), |button| {
                let (allow, held, change, click) = (self.allow_unpress, self.held, self.on_change, self.on_click);
                button.on_change(move |pressed, event, window, cx| {
                    if pressed || allow {
                        if let Some(held) = &held {
                            held.update(cx, |held, cx| {
                                *held = pressed;
                                cx.notify();
                            });
                        }
                        if let Some(change) = &change {
                            change(&pressed, window, cx);
                        }
                    }
                    if let Some(click) = &click {
                        click(event, window, cx);
                    }
                })
            })
            .child(face)
            .children((self.pressed && !self.filled).then(|| match self.segment {
                // The web's list clips its segments to the contour, the pressed edge with them.
                Some((start, end)) => {
                    let inner = (radius - px(1.)).max(px(0.));
                    let edge = div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(inner * 2. + px(2.))
                        .when(start, |edge| edge.rounded_s(inner, cx))
                        .when(end, |edge| edge.rounded_e(inner, cx))
                        .bg(ink);
                    div().absolute().left_0().right_0().bottom_0().h(px(2.)).overflow_hidden().child(edge)
                }
                // The button's own edge with a foot two pixels thick, round its corners. An
                // element paints its border over its children, so the pressed one draws both.
                None => {
                    let foot = px(if self.chip { -2. } else { -1. });
                    let contour = |color: Hsla| div().absolute().inset_0().rounded(radius).border_color(color);
                    let edge = appearance.workspace_colors().edge.gpui();
                    let edges = div().absolute().inset(px(-1.)).bottom(foot);
                    edges.child(contour(edge).border_1()).child(contour(ink).border_b_2())
                }
            }))
            // Button's medium weight, pressed or not, as on the web: a press
            // changes the fill and the edge, never the label's width.
            .child(if self.children.is_empty() {
                div()
                    .when_some(self.icon, |face, icon| face.child(super::Icon::new(appearance, icon).size(super::IconSize::Text)))
                    .when(self.icon.is_none(), |face| face.child(self.label))
            } else {
                div().flex().items_center().justify_center().gap(appearance.spatial().gap_md()).children(self.children)
            })
            .relative()
    }
}

impl ToggleButton {
    /// The edge at rest. Pressed, `native` draws it with its foot.
    fn edge(&self) -> Hsla {
        if self.pressed { transparent_black() } else { self.appearance.workspace_colors().edge.gpui() }
    }

    /// One segment of a wrapped group: its own edge, or in a `Filled` group its own ground.
    fn chip(self, window: &mut Window, cx: &mut App) -> Toggle {
        let (radius, filled, edge) = (self.appearance.radius(), self.filled, self.edge());
        let ground = self.appearance.palette().border_muted().gpui();
        self.native(window, cx).rounded(radius).map(|chip| {
            if filled { chip.bg(ground) } else { chip.border_1().border_b_2().border_color(edge) }
        })
    }
}

impl ParentElement for ToggleButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let button = self.hold(window, cx);
        let (radius, edge) = (button.appearance.radius(), button.edge());
        let canvas = button.appearance.palette().canvas.gpui();
        button
            .native(window, cx)
            .rounded(radius)
            .border_1()
            .border_color(edge)
            .bg(canvas)
    }
}

/// One segment with a stable value unique within its group.
pub struct ToggleOption {
    value: SharedString,
    label: SharedString,
    icon: Option<crate::IconName>,
    disabled: bool,
}

impl ToggleOption {
    /// Creates a segment with an application-owned value and visible label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Replace the visible text with a glyph, retaining the accessible label.
    pub fn icon(mut self, icon: crate::IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Skips this segment during selection and keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A segmented control with single selection and one Tab stop.
#[derive(IntoElement)]
pub struct ToggleGroup {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    option_parent: Option<ElementId>,
    columns: Option<usize>,
    options: Vec<ToggleOption>,
    value: Option<SharedString>,
    disabled: bool,
    label_hidden: bool,
    wrap: bool,
    size: Option<ControlSize>,
    variant: Option<ToggleGroupVariant>,
    on_change: Option<Change<SharedString>>,
}

impl ToggleGroup {
    /// Creates a named group of segments. Their element IDs combine the group ID and option value.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
        options: impl IntoIterator<Item = ToggleOption>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            option_parent: None,
            columns: None,
            options: options.into_iter().collect(),
            value: None,
            disabled: false,
            label_hidden: false,
            wrap: false,
            size: None,
            variant: None,
            on_change: None,
        }
    }

    /// A composite can keep existing option IDs while separating its keyboard groups.
    pub(super) fn option_parent(mut self, id: ElementId) -> Self {
        self.option_parent = Some(id);
        self
    }

    /// Selects an enabled option. An unavailable value resolves to the first enabled option.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Disables all segment activation while keeping the selected state visible.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the emphasis: `Outline` (default) or the quiet `Filled`.
    pub fn variant(mut self, variant: ToggleGroupVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Lay out the segments in equal columns, wrapping them to fit a narrow panel.
    /// Omit for a single horizontally scrollable row.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    /// Adds lines instead of scrolling when the segments do not fit, as the web's
    /// `overflow="wrap"`. Each segment becomes a chip with its own edge.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Hides the visible legend while keeping the accessible group name.
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// Overrides the inherited `Appearance::control_size()` for this group.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Requests a different option value. Store it in the owning view and redraw.
    pub fn on_change(
        mut self,
        change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let enabled: Vec<_> = self
            .options
            .iter()
            .filter(|option| !option.disabled)
            .map(|option| option.value.clone())
            .collect();
        let selected = self
            .value
            .filter(|value| enabled.contains(value))
            .or_else(|| enabled.first().cloned());
        let focus = window
            .use_keyed_state((self.id.clone(), "toggle-focus"), cx, |_, _| {
                RovingFocus::default()
            })
            .read(cx)
            .prepare(
                if self.disabled { Vec::new() } else { enabled },
                selected.clone(),
                cx,
            );
        let edge = appearance.workspace_colors().edge.gpui();
        let variant = self.variant.unwrap_or(if appearance.quiet_defaults() { ToggleGroupVariant::Filled } else { ToggleGroupVariant::Outline });
        let radius = appearance.radius();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let scroll = window
            .use_keyed_state((self.id.clone(), "toggle-scroll"), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let keyboard_scroll = scroll.clone();
        let order: Vec<_> = self
            .options
            .iter()
            .map(|option| option.value.clone())
            .collect();
        let count = order.len();
        let columns = self.columns.unwrap_or(count).min(count).max(1);
        let rows = count.div_ceil(columns).max(1);
        let parent = self.option_parent.as_ref().unwrap_or(&self.id);
        let height = appearance.control_height(self.size);
        // The Spec owns the contour and the emphasis, the same as the web recipe.
        let slots = toggle_group_spec::resolve(toggle_group_spec::Props {
            size: match self.size.unwrap_or(appearance.control_size()) {
                ControlSize::ThreeXs => toggle_group_spec::Size::ThreeXs,
                ControlSize::TwoXs => toggle_group_spec::Size::TwoXs,
                ControlSize::Xs => toggle_group_spec::Size::Xs,
                ControlSize::Sm => toggle_group_spec::Size::Sm,
                ControlSize::Md => toggle_group_spec::Size::Md,
                ControlSize::Lg => toggle_group_spec::Size::Lg,
                ControlSize::Xl => toggle_group_spec::Size::Xl,
                ControlSize::TwoXl => toggle_group_spec::Size::TwoXl,
            },
            variant,
        });
        let filled = variant == ToggleGroupVariant::Filled;
        // An outline contour's 1px edge sits outside its segments; a filled track has none.
        let edge_width = if filled { px(0.) } else { px(1.) };
        let segment_height = height - edge_width * 2.;
        let segments = self
            .options
            .into_iter()
            .enumerate()
            .map(|(index, option)| {
                let value = option.value;
                let pressed = selected.as_ref() == Some(&value);
                let tab = focus.target(value.clone());
                let change = self.on_change.clone();
                let button = ToggleButton::new(
                    appearance,
                    (parent.clone(), value.to_string()),
                    option.label,
                    pressed,
                )
                .map(|mut button| {
                    button.icon = option.icon;
                    button.filled = filled;
                    button.chip = self.wrap;
                    button.segment = (!self.wrap).then_some((index == 0, index + 1 == count));
                    button
                })
                .disabled(self.disabled || option.disabled)
                .when_some(self.size, |button, size| button.size(size))
                .when_some(change, |button, change| {
                    button.on_change(move |pressed, window, cx| {
                        if *pressed {
                            change(&value, window, cx);
                        }
                    })
                })
                .map(|button| if self.wrap { button.chip(window, cx) } else { button.native(window, cx) });
                if self.wrap {
                    return button
                        .h(height)
                        .when_some(tab, |button, (handle, stop)| button.track_focus(handle).tab_stop(stop))
                        .into_any_element();
                }
                let button = button
                .h(segment_height)
                // Every segment reserves the 2px pressed edge, as the web's
                // transparent bottom border does, so its label centres above it.
                .pb(px(2.))
                .when(self.columns.is_some(), |el| el.w(gpui_kit::relative(1. / columns as f32)))
                .when(!filled && index / columns + 1 < rows, |el| el.border_b_1())
                .flex_shrink_0()
                .border_color(edge)
                .when(!filled && (index + 1) % columns != 0 && index + 1 < count, |button| button.border_e(px(1.), cx))
                .when(index == 0, |button| button.rounded_s(radius, cx))
                .when(index + 1 == count, |button| button.rounded_e(radius, cx))
                .when_some(tab, |button, (handle, stop)| {
                    button.track_focus(handle).tab_stop(stop)
                });
                button.into_any_element()
            })
            .collect::<Vec<_>>();
        let group = KitToggleGroup::new(self.id)
            .aria_label(self.legend.clone())
            .flex_row_dir(cx)
            .max_w_full();
        let group = if self.wrap {
            group.flex().flex_wrap().gap(appearance.spatial().gap_sm())
        } else {
            let group = group
                .when(self.columns.is_none(), |group| group.overflow_x_scroll().track_scroll(&scroll))
                .when(self.columns.is_some(), |group| group.flex_wrap().w_full())
                .h(segment_height * rows as f32 + edge_width * 2.);
            slots.list.apply_styled(group, appearance).rounded(radius)
        };
        let group = group
            .on_key_down(move |event, window, cx| {
                let axis = match event.keystroke.key.as_str() {
                    "up" | "down" => Axis::Vertical,
                    _ => Axis::Horizontal,
                };
                let mut event = event.clone();
                if rtl {
                    match event.keystroke.key.as_str() {
                        "left" => event.keystroke.key = "right".into(),
                        "right" => event.keystroke.key = "left".into(),
                        _ => {}
                    }
                }
                if let Some(value) = focus.move_focus(axis, &event, window, cx) {
                    if let Some(index) = order.iter().position(|item| item == &value) {
                        keyboard_scroll.scroll_to_item(index);
                    }
                    if selected.as_ref() != Some(&value)
                        && let Some(change) = &self.on_change
                    {
                        change(&value, window, cx);
                    }
                }
            })
            .children(segments);
        if self.label_hidden {
            return group.into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .items_start()
            .when(self.columns.is_some(), |el| el.w_full())
            .max_w_full()
            // Fieldset's rhythm, as the web group is one: the legend sits
            // `layout-gap-sm` above the segments.
            .gap(appearance.spatial().layout_gap_sm())
            .font_family(appearance.sans_family())
            .type_role(appearance, appearance.label_role())
            .text_color(appearance.palette().ink.gpui())
            .child(self.legend)
            .child(group)
            .into_any_element()
    }
}
