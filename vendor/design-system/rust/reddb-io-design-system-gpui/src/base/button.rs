use super::{IconSize, Tone, a11y_state::A11yStateExt as _, content::icon_box, feedback};
use crate::{Appearance, ControlSize, IconName, TextRole, TypeRole as _};
use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, Refineable as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, TestSupportExt as _, Window,
    accesskit::Toggled,
    component::{Icon, Sizable, tooltip::Tooltip},
    div,
    prelude::FluentBuilder as _,
    px, transparent_black,
};
use std::rc::Rc;

/// Emphasis of a Base Button, matching Web `ButtonVariant`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    /// A compact command with a quiet body: the faintest fill and the subtle
    /// edge at rest, the control edge and the hover fill under a pointer. The
    /// quiet default at `Xs` and below.
    Soft,
    Ghost,
    /// A bare label for dense inline actions: no fill or edge in any state, a
    /// minimal inset, and hover or press strengthening only the ink.
    Text,
}

#[inline]
pub(crate) fn resolve_button_colors(
    a: &Appearance,
    variant: ButtonVariant,
    tone: Tone,
    selected: bool,
) -> (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla) {
    let p = a.palette();
    let transparent = transparent_black();
    match (variant, tone) {
        (ButtonVariant::Primary, Tone::Neutral) => {
            let bg = p.primary.gpui();
            let fg = p.on_primary.gpui();
            let hover_bg = p.primary_active.unwrap_or(p.primary).gpui();
            (bg, fg, bg, hover_bg, fg, hover_bg)
        }
        (ButtonVariant::Primary, tone) => {
            let c = feedback::colors(a, tone);
            let bg = c.fill.unwrap_or(c.foreground).gpui();
            let fg = c.on_fill
                .or_else(|| p.feedback.as_ref().map(|fb| fb.on_fill))
                .unwrap_or(p.on_primary)
                .gpui();
            let hover_bg = c.fill_active.unwrap_or(c.foreground).gpui();
            (bg, fg, bg, hover_bg, fg, hover_bg)
        }
        (ButtonVariant::Secondary, Tone::Neutral) => {
            let bg = if selected {
                p.selected.gpui()
            } else {
                transparent
            };
            let fg = p.ink.gpui();
            let border = a.workspace_colors().edge.gpui();
            (bg, fg, border, p.hover.gpui(), fg, fg)
        }
        (ButtonVariant::Secondary, tone) => {
            let c = feedback::colors(a, tone);
            let bg = if selected {
                c.surface.gpui()
            } else {
                transparent
            };
            let fg = c.foreground.gpui();
            (bg, fg, c.border.gpui(), c.surface.gpui(), fg, fg)
        }
        (ButtonVariant::Soft, Tone::Neutral) => {
            let bg = if selected {
                p.selected.gpui()
            } else {
                // state-subtle: the ink at 5%.
                p.ink.gpui().opacity(0.05)
            };
            let fg = p.ink.gpui();
            let colors = a.workspace_colors();
            (bg, fg, colors.edge_subtle().gpui(), p.hover.gpui(), fg, colors.edge.gpui())
        }
        (ButtonVariant::Soft, tone) => {
            let c = feedback::colors(a, tone);
            let fg = c.foreground.gpui();
            (c.surface.gpui(), fg, transparent, c.surface.gpui(), fg, c.border.gpui())
        }
        (ButtonVariant::Ghost, Tone::Neutral) => {
            let bg = if selected {
                p.selected.gpui()
            } else {
                transparent
            };
            let fg = if selected {
                p.ink.gpui()
            } else {
                p.muted.gpui()
            };
            (
                bg,
                fg,
                transparent,
                p.hover.gpui(),
                p.ink.gpui(),
                transparent,
            )
        }
        (ButtonVariant::Ghost, tone) => {
            let c = feedback::colors(a, tone);
            let bg = if selected {
                c.surface.gpui()
            } else {
                transparent
            };
            let fg = c.foreground.gpui();
            (bg, fg, transparent, c.surface.gpui(), fg, transparent)
        }
        (ButtonVariant::Text, Tone::Neutral) => {
            let fg = if selected { p.ink.gpui() } else { p.muted.gpui() };
            (transparent, fg, transparent, transparent, p.ink.gpui(), transparent)
        }
        (ButtonVariant::Text, tone) => {
            let fg = feedback::colors(a, tone).foreground.gpui();
            (transparent, fg, transparent, transparent, fg, transparent)
        }
    }
}

/// A dimmed fill shows its edge twice, once in the fill and once over it: an edge of the fill's
/// own colour goes, so the whole face dims as one, as the web's `opacity` does.
fn plain_edge(edge: Hsla, fill: Hsla, dimmed: bool) -> Hsla {
    if dimmed && edge == fill { transparent_black() } else { edge }
}

/// First-class canonical Base Button matching Web `kits/base/src/button.variants.ts` 1:1.
/// Rendered natively on GPUI `div()` with zero `KitButton` wrapper overhead, inheriting
/// `ControlSize` from `Appearance` and Density spatial roles directly.
#[derive(IntoElement)]
pub struct Button {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    variant: Option<ButtonVariant>,
    tone: Tone,
    size: Option<ControlSize>,
    block: bool,
    disabled: bool,
    loading: bool,
    done: bool,
    tooltip: Option<SharedString>,
    accessible_label: Option<SharedString>,
    icon: Option<Icon>,
    expanded: Option<bool>,
    pressed: Option<bool>,
    holding: bool,
    still: bool,
    strong: bool,
    word: Option<super::motion::ArrivalFrame>,
    contents: Vec<gpui_kit::AnyElement>,
    focus: Option<gpui_kit::FocusHandle>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    style: StyleRefinement,
}

/// Layout refinements from the caller (a flex share, a margin, a width) land on
/// the Button's root after the Design System's own geometry.
impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Button {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            variant: None,
            tone: Tone::Neutral,
            size: None,
            block: false,
            disabled: false,
            loading: false,
            done: false,
            tooltip: None,
            accessible_label: None,
            icon: None,
            expanded: None,
            pressed: None,
            holding: false,
            still: false,
            strong: false,
            word: None,
            contents: Vec::new(),
            focus: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Accessible name in place of the visible label, matching Web `aria-label`: for a
    /// control whose short label (`Dismiss`) needs its subject (`Dismiss Release notes`).
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Finished state, matching Web `<Button done>`: the spinner or icon becomes
    /// a check that pops in on the motion level's pop spring. Change the
    /// label too (`Copied`, `Saved`) and clear it after a moment. Ignored while loading.
    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    /// Takes `size` unless the caller named one.
    pub(crate) fn default_size(mut self, size: ControlSize) -> Self {
        self.size.get_or_insert(size);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Locks the button against duplicate clicks and renders the canonical loading indicator,
    /// matching Web `<Button loading={pending}>`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Attaches a hover/focus tooltip to the button.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Announces whether the region this button shows or hides is open, as the
    /// web's `aria-expanded` on a Popover or Disclosure trigger.
    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    /// As [`Self::expanded`], for a Button that opens a menu: a quiet one keeps a fill while
    /// its menu is open.
    pub(crate) fn holds_menu(mut self, open: bool) -> Self {
        self.holding = open;
        self.expanded(open)
    }

    /// Keeps the fill of an open or active control when it is quiet, without announcing it.
    pub(crate) fn held(mut self, held: bool) -> Self {
        self.holding = held;
        self
    }

    /// Focuses through `handle`, so the owner can return focus to the Button. The handle itself
    /// says whether Tab stops here.
    pub(crate) fn managed_focus(mut self, handle: &gpui_kit::FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// Leads the label with a glyph: an `IconName` or any GPUI Kit `Icon`.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Button {
    /// `aria-pressed`: a command that also shows whether what it names is selected.
    pub(crate) fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// A name in a bar gives under the press but does not rise under the pointer.
    pub(crate) fn still(mut self) -> Self {
        self.still = true;
        self
    }

    /// Its words rest in the ink they take under the pointer, where they are what is read: a
    /// quiet Button in a list of actions.
    pub(crate) fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    /// The visible word on its way in, for an action that has just become another in the same
    /// place (Send, then Stop). The button keeps still.
    pub(crate) fn word_arrival(mut self, word: Option<super::motion::ArrivalFrame>) -> Self {
        self.word = word;
        self
    }

    /// What it draws in place of its label, which stays its accessible name.
    pub(crate) fn contents(mut self, parts: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.contents = parts.into_iter().map(IntoElement::into_any_element).collect();
        self
    }
}

/// A button's own focus. Automation reads it, and it stays while the action is busy or
/// disabled, so Tab can still leave from there. `None` for a button that does nothing.
fn held_focus(id: &ElementId, acts: bool, window: &mut Window, cx: &mut App) -> Option<gpui_kit::FocusHandle> {
    let own = window
        .use_keyed_state((id.clone(), "button-focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    (acts || own.is_focused(window)).then(|| own.tab_index(0).tab_stop(acts))
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let height = a.control_height(self.size);
        // At `xs` and below, a Button with no emphasis is a soft command when the
        // region is quiet (Tiny in the Application Theme); explicit wins.
        let variant = self.variant.unwrap_or_else(|| {
            let small = matches!(self.size.unwrap_or(a.control_size()), ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs);
            if a.quiet_defaults() && small { ButtonVariant::Soft } else { ButtonVariant::Secondary }
        });
        let quiet = variant == ButtonVariant::Text;
        // The Spec's text emphasis keeps only a minimal inline inset.
        let inset = if quiet { s.gap_sm() } else { a.inset_for(self.size) };
        let (role, glyph) = match self.size.unwrap_or(a.control_size()) {
            // The Spec's caption role and glyph pairing runs up to `sm`.
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm => {
                (TextRole::Caption, a.caption_glyph())
            }
            ControlSize::Md | ControlSize::Lg | ControlSize::Xl | ControlSize::TwoXl => {
                (a.label_role(), a.label_glyph())
            }
        };
        let inactive = self.disabled || self.loading;
        let focus_color = a.workspace_colors().focus.gpui();
        let (bg, fg, border, hover_bg, hover_fg, hover_border) =
            resolve_button_colors(a, variant, self.tone, false);
        let fg = if self.strong { hover_fg } else { fg };
        let (bg, hover_bg) = if self.holding && matches!(variant, ButtonVariant::Soft | ButtonVariant::Ghost) {
            let open = a.palette().selected.gpui();
            (open, open)
        } else {
            (bg, hover_bg)
        };
        let border = plain_edge(border, bg, inactive);
        let acts = !inactive && self.on_click.is_some();
        let focus = self.focus.or_else(|| held_focus(&self.id, acts, window, cx));

        // Disabled and busy reach assistive technology as the web's `disabled`
        // and `aria-busy`: a loading Button is as inert as a disabled one.
        let mut el = div()
            .id(self.id.clone())
            .a11y_state(inactive, self.loading)
            .test_support()
            .role(Role::Button)
            .aria_label(self.accessible_label.clone().unwrap_or_else(|| self.label.clone()))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(glyph.gap))
            .h(height)
            .min_w(s.target_min())
            // The painted face owns the stroke. Reserve its inset without shrinking the face.
            .px(inset + px(1.))
            .rounded(a.radius())
            .text_color(fg)
            .font_family(a.sans_family())
            .type_role_tight(a, role)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when(self.block, |el| el.w_full())
            .when(inactive, |el| el.opacity(0.5))
            .when(!inactive, |el| {
                el.cursor_pointer()
                    .focus_visible(move |style| {
                        // Keep the focus border inside the existing horizontal space.
                        #[cfg(target_family = "wasm")]
                        let style = style.px(inset - px(1.));
                        super::motion::focus_ring(style, focus_color)
                    })
            })
            .when_some(self.tooltip, |el, tip| {
                el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            })
            .when_some(self.expanded, |el, open| el.aria_expanded(open))
            .when_some(self.pressed, |el, pressed| el.aria_toggled(if pressed { Toggled::True } else { Toggled::False }))
            .when_some(focus, |el, focus| el.track_focus(&focus));

        // The check pops in place from 60% size on the level's pop spring,
        // overshooting at expressive and playful; it starts at rest when the
        // Button is first drawn done.
        let done = self.done && !self.loading;
        let settled = super::motion::pop_progress(self.id.clone(), done, false, a, window, cx);
        // Flourish: turned done after it was drawn, a Button (and so a copy
        // confirmation) fires the spark burst at expressive and playful.
        let burst = super::celebration::success_burst(
            a,
            ElementId::from((self.id.clone(), "burst")),
            done,
            window,
            cx,
        );
        let (target, motion) = super::motion::control_motion(el, self.id, a, inactive, window, cx);
        let hot = motion.hovered || motion.pressed;
        let face = div()
            .rounded(a.radius())
            .border_1()
            .border_color(if hot { hover_border } else { border })
            .bg(if hot { hover_bg } else { bg });
        el = target.text_color(if hot { hover_fg } else { fg })
            .child(motion.face(a, face, !matches!(variant, ButtonVariant::Ghost | ButtonVariant::Text)));
        if !inactive && let Some(handler) = self.on_click {
            el = el
                .tab_index(0)
                .on_click(move |event, window, cx| handler(event, window, cx));
        }

        // A text action changes only its ink: the label does not lift.
        let lift = if quiet || self.still { px(0.) } else { motion.lift };
        let mut content = div().relative().top(-lift).flex().items_center().gap(px(glyph.gap));
        if self.loading {
            content = content.child(super::loading_indicator::spinner(a, px(glyph.size), fg));
        } else if done {
            let check = px(glyph.size) * motion.scale * (0.6 + 0.4 * settled);
            content = content.child(
                div()
                    .size(px(glyph.size))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .child(IconName::check(check)),
            );
        } else if let Some(icon) = self.icon {
            content = content.child(icon.with_size(px(glyph.size) * motion.scale));
        }

        el.style().refine(&self.style);
        let content = match self.word {
            _ if !self.contents.is_empty() => content.min_w_0().children(self.contents),
            Some(word) => content.child(div().relative().top(word.offset).opacity(word.opacity).child(self.label)),
            None => content.child(self.label),
        };
        el.child(content).children(burst)
    }
}

/// Canonical icon-only button for toolbars, titlebars, and compact chrome.
/// Enforces an accessible `label` (also used as default tooltip), inherits
/// `ControlSize` and Density geometry, and renders natively on GPUI `div()`
/// without `KitButton` wrapper overhead.
#[derive(IntoElement)]
pub struct IconButton {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    tooltip: Option<SharedString>,
    icon: Icon,
    glyph: Option<IconSize>,
    glyph_arrival: Option<super::motion::ArrivalFrame>,
    variant: ButtonVariant,
    tone: Tone,
    size: Option<ControlSize>,
    selected: Option<bool>,
    holding: bool,
    disabled: bool,
    loading: bool,
    badge: Option<usize>,
    managed_focus: Option<(gpui_kit::FocusHandle, bool)>,
    expanded: Option<bool>,
    joined_radii: Option<(gpui_kit::Pixels, gpui_kit::Pixels)>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    style: StyleRefinement,
}

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl IconButton {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            tooltip: None,
            icon: icon.into(),
            glyph: None,
            glyph_arrival: None,
            variant: ButtonVariant::Ghost,
            tone: Tone::Neutral,
            size: None,
            selected: None,
            holding: false,
            disabled: false,
            loading: false,
            badge: None,
            managed_focus: None,
            expanded: None,
            joined_radii: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Makes it a toggle that is on or off. Unset, it is announced as a plain action.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Keeps the fill of an open or active control, without announcing a toggle.
    pub(crate) fn held(mut self, held: bool) -> Self {
        self.holding = held;
        self
    }

    /// Draws the glyph at an Icon size instead of the one the control size pairs with,
    /// as the web's `<Icon size>` inside an icon-only Button.
    pub fn glyph_size(mut self, size: IconSize) -> Self {
        self.glyph = Some(size);
        self
    }

    /// The glyph on its way in, for a control that has just become another in the same place.
    pub(super) fn glyph_arrival(mut self, frame: Option<super::motion::ArrivalFrame>) -> Self {
        self.glyph_arrival = frame;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub(super) fn joined(mut self, radii: (gpui_kit::Pixels, gpui_kit::Pixels)) -> Self {
        self.joined_radii = Some(radii);
        self
    }

    /// Announces whether the region this button shows or hides is open.
    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    pub(crate) fn managed_focus(mut self, handle: &gpui_kit::FocusHandle, stop: bool) -> Self {
        self.managed_focus = Some((handle.clone(), stop));
        self
    }

    /// Shows a compact numeric badge in the top-right corner when count > 0.
    pub fn badge(mut self, count: usize) -> Self {
        self.badge = (count > 0).then_some(count);
        self
    }

    /// Overrides the tooltip text (defaults to the accessible `label`).
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// The glyph a button that shows only a glyph draws at each size, as the web's `TOOLBAR_GLYPHS`.
pub(super) fn glyph_extent(a: &Appearance, size: ControlSize) -> gpui_kit::Pixels {
    let s = a.spatial();
    match size {
        // Below `xs` the glyph is the caption's, so it fits the shorter face.
        ControlSize::ThreeXs | ControlSize::TwoXs => px(a.caption_glyph().size),
        ControlSize::Xs | ControlSize::Sm => s.icon_size_sm(),
        ControlSize::Md => s.icon_size_md(),
        ControlSize::Lg | ControlSize::Xl => s.icon_size_lg(),
        ControlSize::TwoXl => s.icon_size_xl(),
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let palette = a.palette();
        let extent = a.control_height(self.size).max(s.target_min());
        let (left, right) = self.joined_radii.unwrap_or_else(|| (a.radius(), a.radius()));
        let glyph_size = match self.glyph {
            Some(size) => icon_box(a, size),
            None => glyph_extent(a, self.size.unwrap_or(a.control_size())),
        };
        let inactive = self.disabled || self.loading;
        let focus_color = a.workspace_colors().focus.gpui();
        let tip = self.tooltip.unwrap_or_else(|| self.label.clone());
        let (bg, fg, border, hover_bg, hover_fg, hover_border) =
            resolve_button_colors(a, self.variant, self.tone, self.holding || self.selected == Some(true));
        let border = plain_edge(border, bg, inactive);

        let mut el = div()
            .id(self.id.clone())
            .a11y_state(inactive, self.loading)
            .test_support()
            .role(Role::Button)
            .aria_label(self.label)
            .when_some(self.selected, |el, on| el.aria_toggled(if on { Toggled::True } else { Toggled::False }))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(extent)
            .h(extent)
            .min_w(extent)
            .rounded_tl(left)
            .rounded_bl(left)
            .rounded_tr(right)
            .rounded_br(right)
            .text_color(fg)
            .when(inactive, |el| el.opacity(0.5))
            .when(!inactive, |el| {
                el.cursor_pointer()
                    .focus_visible(move |style| super::motion::focus_ring(style, focus_color))
            })
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx));

        let acts = !inactive && self.on_click.is_some();
        let focus = self.managed_focus.or_else(|| held_focus(&self.id, acts, window, cx).map(|own| (own, acts)));
        let (target, motion) = super::motion::control_motion(el, self.id, a, inactive, window, cx);
        let hot = motion.hovered || motion.pressed;
        let face = div()
            .rounded_tl(left)
            .rounded_bl(left)
            .rounded_tr(right)
            .rounded_br(right)
            .border_1()
            .border_color(if hot { hover_border } else { border })
            .bg(if hot { hover_bg } else { bg });
        el = target.text_color(if hot { hover_fg } else { fg })
            .child(motion.face(a, face, !matches!(self.variant, ButtonVariant::Ghost | ButtonVariant::Text)));
        if !inactive && let Some(handler) = self.on_click {
            el = el
                .tab_index(0)
                .on_click(move |event, window, cx| handler(event, window, cx));
        }

        if let Some(open) = self.expanded {
            el = el.aria_expanded(open);
        }
        if let Some((handle, stop)) = focus {
            // GPUI reads both from the handle, never from the element that tracks it.
            el = el.track_focus(&handle.tab_index(0).tab_stop(stop));
        }

        if self.loading {
            el = el.child(super::loading_indicator::spinner(a, glyph_size, fg));
        } else {
            let arriving = self.glyph_arrival;
            el = el.child(
                div()
                    .relative()
                    .top(arriving.map_or(px(0.), |frame| frame.offset) - motion.lift)
                    .when_some(arriving, |glyph, frame| glyph.opacity(frame.opacity))
                    .child(self.icon.with_size(glyph_size * motion.scale)),
            );
        }

        if let Some(count) = self.badge {
            let text: SharedString = if count > 99 {
                SharedString::new_static("99+")
            } else {
                count.to_string().into()
            };
            el = el.child(
                div()
                    .absolute()
                    .top(px(1.))
                    .right(px(1.))
                    .px(s.gap_sm())
                    .h(a.text_line_height(TextRole::Caption))
                    .min_w(a.text_line_height(TextRole::Caption))
                    .rounded_full()
                    .bg(palette.primary.gpui())
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_role_tight(a, TextRole::Caption)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.on_primary.gpui())
                    .child(text),
            );
        }

        el.style().refine(&self.style);
        el
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use crate::{ControlSize, Density, IconName, Scheme, specs::button};
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions,
        open_window, platform, point, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Actions {
        appearance: Appearance,
        activations: Vec<&'static str>,
    }

    /// A Button and an IconButton that `busy` makes wait, before one that stays available.
    struct Waiting(Appearance, std::rc::Rc<std::cell::Cell<bool>>);

    impl Render for Waiting {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (a, busy) = (&self.0, self.1.get());
            let glyph = || IconName::Play.render(a.spatial().icon_size_lg());
            div()
                .flex()
                .child(Button::new(a, "save", "Save").loading(busy).on_click(|_, _, _| {}))
                .child(IconButton::new(a, "play", "Play", glyph()).disabled(busy).on_click(|_, _, _| {}))
                .child(Button::new(a, "next", "Next").on_click(|_, _, _| {}))
        }
    }

    #[test]
    fn an_action_that_waits_keeps_the_focus_and_tab_leaves_from_there() {
        use super::super::status_size_tests::{headless, window};
        for first in ["save", "play"] {
            let mut app = headless();
            let busy = std::rc::Rc::new(std::cell::Cell::new(false));
            let shared = busy.clone();
            let (handle, _) = window(&mut app, |a| Waiting(a, shared), Density::Compact, crate::MotionLevel::Tactile);
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.focus_next(cx);
                if first == "play" {
                    window.focus_next(cx);
                }
                busy.set(true);
                window.refresh();
                window.render_frame(cx);
                assert_eq!(window.find(first).focused(), Some(true), "{first}");
                window.focus_next(cx);
                window.refresh();
                window.render_frame(cx);
                assert_eq!(window.find("next").focused(), Some(true), "from {first}");
            })
            .unwrap();
        }
    }

    impl Render for Actions {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let activate = |name| {
                cx.listener(move |view, _: &ClickEvent, _, cx| {
                    view.activations.push(name);
                    cx.notify();
                })
            };
            let glyph = || IconName::Play.render(a.spatial().icon_size_lg());
            a.canvas()
                .size_full()
                .flex()
                .items_center()
                .child(
                    Button::new(a, "save", "Save")
                        .icon(glyph())
                        .on_click(activate("save")),
                )
                .child(
                    Button::new(a, "busy", "Saving")
                        .loading(true)
                        .on_click(activate("busy")),
                )
                .child(
                    IconButton::new(a, "locked", "Locked", glyph())
                        .disabled(true)
                        .on_click(activate("locked")),
                )
                .child(IconButton::new(a, "play", "Play", glyph()).on_click(activate("play")))
        }
    }

    #[test]
    fn paired_glyphs_follow_text_and_only_available_actions_accept_keyboard_activation() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, view) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            for density in Density::ALL {
                let a = appearance.region(Some(density));
                // Tiny reads one type step smaller, to its 11px floor: 12px reads 11, 14px reads 12.
                let (small, body) = if density == Density::Tiny { (px(11.), px(12.)) } else { (px(12.), px(14.)) };
                let filters = a.filter_controls();
                assert_eq!(filters.control_height(None), a.spatial().control_height_sm());
                assert_eq!(filters.text_size(filters.field_role()), small);
                assert_eq!(filters.text_size(filters.label_role()), small);
                assert_eq!(filters.label_glyph().size, a.caption_glyph().size);
                assert_eq!(filters.label_glyph().gap, a.caption_glyph().gap);
                let form = filters.form_controls();
                assert_eq!(form.text_size(form.label_role()), body);
                assert_eq!(filters.form_controls().control_height(None), a.spatial().control_height_md());
                assert_eq!(a.text_size(a.field_role()), body);
                for (size, expected) in [
                    (button::Size::Sm, a.caption_glyph()),
                    (button::Size::Md, a.label_glyph()),
                    (button::Size::Lg, a.label_glyph()),
                ] {
                    let slots = button::resolve(button::Props {
                        size,
                        ..Default::default()
                    });
                    assert_eq!(slots.root.resolve_gap(&a), Some(px(expected.gap)));
                }
            }
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(640.), px(180.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Actions {
                        appearance: appearance.with_control_size(ControlSize::Sm),
                        activations: Vec::new(),
                    })
                },
            )
            .unwrap()
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            // A disabled or loading control reads as unavailable, as the web's
            // `disabled`; an available one carries no flag.
            assert_eq!(window.find("locked").disabled(), Some(true));
            assert_eq!(window.find("busy").disabled(), Some(true));
            assert_eq!(window.find("save").disabled(), None);
            assert_eq!(window.find("play").disabled(), None);
            window.focus_next(cx);
            window.render_frame(cx);
            // Verify the actual key target by its callback, including the disabled
            // and pending peers.
            let save = window.focused(cx).expect("Save must be focusable");
            window.press("enter", cx);
            assert_eq!(view.read(cx).activations, ["save"]);
            window.focus_next(cx);
            window.render_frame(cx);
            let play = window.focused(cx).expect("Play must be focusable");
            assert_ne!(save, play);
            assert_eq!(window.find("play").focused(), Some(true));
            window.press("space", cx);
            assert_eq!(view.read(cx).activations, ["save", "play"]);
        })
        .unwrap();
    }
}
