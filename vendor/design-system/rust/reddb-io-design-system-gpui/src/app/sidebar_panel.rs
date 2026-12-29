//! The panel of a menu beside the page, as the web's `SidebarPanel`.
use super::markers::Markers;
use super::split_view::InvisibleDrag;
use super::toolbar::{Toolbar, ToolbarItem, ToolbarOverflow};
pub use crate::specs::sidebar_panel::Size as SidebarPanelSize;
use crate::base::{Badge, BadgeVariant, Button, ButtonVariant, Tone, layer, motion, status_dot};
use crate::specs::sidebar_panel as spec;
use crate::{Appearance, ControlSize, Density, IconName, TextRole, ThemeDirection};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, AppContext as _, ElementId, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, accesskit::Orientation,
    base::LayoutDirection, deferred, div, px,
};
use std::{rc::Rc, time::Duration};

/// How wide a resizable panel can be, how wide it starts, and what an arrow key moves its edge by:
/// the web's `panelWidth`.
const NARROWEST: f32 = 208.;
const FIRST: f32 = 272.;
const WIDEST: f32 = 400.;
const STEP: f32 = 8.;

type Press = Rc<dyn Fn(&mut Window, &mut App)>;

/// The ground a [`SidebarPanel`] sits on, the web's `surface`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SidebarSurface {
    /// A working pane on the page, beside the editor.
    Base,
    /// Chrome, on the sunken step with the rail.
    Sunken,
}

/// A titled panel with commands, controls, a body that scrolls and a footer that stays.
///
/// It fills its container, or with [`Self::resizable`] is a dock as wide as the person makes it.
/// Its children are the body. The controls in its bars stand one step below its size, `Sm` in an
/// `Md` one: build them with the `_with` methods, after [`Self::size`].
#[derive(IntoElement)]
pub struct SidebarPanel {
    a: Appearance,
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    title_hidden: bool,
    heading_level: u8,
    size: SidebarPanelSize,
    surface: Option<SidebarSurface>,
    eyebrow: Option<SharedString>,
    markers: Markers,
    back: Option<Press>,
    back_label: SharedString,
    dismiss: Option<Press>,
    toolbar: Option<AnyElement>,
    actions: Option<AnyElement>,
    header_items: Vec<ToolbarItem>,
    controls: Option<AnyElement>,
    children: crate::Children,
    virtualized: bool,
    footer_items: Vec<ToolbarItem>,
    footer_status: Option<AnyElement>,
    footer: Option<AnyElement>,
    more_label: SharedString,
    resizable: bool,
}

impl SidebarPanel {
    /// `title` is its heading and the name of the region. The body is `(id, "body")`, the title
    /// `(id, "title")`, and Back and Close `(id, "back")` and `(id, "close")`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            a: appearance.clone(),
            id: id.into(),
            title: title.into(),
            subtitle: None,
            title_hidden: false,
            heading_level: 2,
            size: SidebarPanelSize::Md,
            surface: None,
            eyebrow: None,
            markers: Markers::default(),
            back: None,
            back_label: "Back".into(),
            dismiss: None,
            toolbar: None,
            actions: None,
            header_items: Vec::new(),
            controls: None,
            children: crate::Children::new(),
            virtualized: false,
            footer_items: Vec::new(),
            footer_status: None,
            footer: None,
            more_label: "More".into(),
            resizable: false,
        }
    }

    /// Secondary context below the heading, hidden with the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Insets and the heading's type, relative to Density: `Xs`, `Sm`, `Md` (the default), `Lg`
    /// or `Xl`, as on the web.
    pub fn size(mut self, size: SidebarPanelSize) -> Self {
        self.size = size;
        self
    }

    /// The panel's ground. Unset, it is [`SidebarSurface::Base`] in the Application Theme, where
    /// only the rail is chrome, and [`SidebarSurface::Sunken`] elsewhere.
    pub fn surface(mut self, surface: SidebarSurface) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Leaves the title out of the drawing when the controls lead the panel. The region keeps its
    /// name.
    pub fn title_hidden(mut self, hidden: bool) -> Self {
        self.title_hidden = hidden;
        self
    }

    /// The title's depth in the page's outline, 2 to 6. It changes nothing in how it looks.
    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level;
        self
    }

    /// A short line under the title in the eyebrow role, uppercase and tracked wide, such as the
    /// section the panel lists.
    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// How many notifications wait here, beside the title. Above 99 it reads "99+" and still
    /// announces the number.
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

    /// Presence or health beside the title, with the words that carry its meaning beyond the color.
    pub fn status(mut self, label: impl Into<SharedString>, tone: Tone) -> Self {
        self.markers.status = Some((label.into(), tone));
        self
    }

    /// Goes to the place this panel was opened from, over the title. No Back is drawn without it.
    pub fn on_back(mut self, back: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.back = Some(Rc::new(back));
        self
    }

    /// What Back says; "Back" by default.
    pub fn back_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back_label = label.into();
        self
    }

    /// Closes the panel. No Close is drawn without it.
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(dismiss));
        self
    }

    /// Replaces the whole bar over the title, Back and Close with it.
    pub fn toolbar(mut self, toolbar: impl IntoElement) -> Self {
        self.toolbar = Some(toolbar.into_any_element());
        self
    }

    /// Commands at the end of the title's row, such as New.
    pub fn actions(mut self, content: impl IntoElement) -> Self {
        self.actions = Some(content.into_any_element());
        self
    }

    /// [`Self::actions`], built one step below the panel.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let actions = build(&self.chrome());
        self.actions(actions)
    }

    /// Commands beside the title that the panel draws, such as New or Hide menu.
    pub fn header_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.header_items = items.into_iter().collect();
        self
    }

    /// Search, filters or other controls below the title. They stay while the body scrolls.
    pub fn controls(mut self, content: impl IntoElement) -> Self {
        self.controls = Some(content.into_any_element());
        self
    }

    /// [`Self::controls`], built one step below the panel.
    pub fn controls_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let controls = build(&self.chrome());
        self.controls(controls)
    }

    /// Marks the body as one that scrolls by itself (`uniform_list` or `list`): the panel then
    /// bounds it, and what is out of sight is not drawn.
    pub fn virtualized(mut self, virtualized: bool) -> Self {
        self.virtualized = virtualized;
        self
    }

    /// Commands at the foot of the panel. They stay while the body scrolls, and what does not fit
    /// moves into More.
    pub fn footer_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.footer_items = items.into_iter().collect();
        self
    }

    /// A short reading beside the footer's commands, such as a count of results.
    pub fn footer_status(mut self, status: impl IntoElement) -> Self {
        self.footer_status = Some(status.into_any_element());
        self
    }

    /// What stays below the body, such as an account.
    pub fn footer(mut self, content: impl IntoElement) -> Self {
        self.footer = Some(content.into_any_element());
        self
    }

    /// [`Self::footer`], built one step below the panel.
    pub fn footer_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let footer = build(&self.chrome());
        self.footer(footer)
    }

    /// The name of the menu that holds the commands that do not fit; "More" by default.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// Makes it a dock in a row beside the page: its end edge resizes it, and a tab there hides
    /// and shows it. It keeps its width by its `id`.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The scope of the controls in the panel's bars, as the web's `HEADER_CONTROL_SIZES`.
    fn chrome(&self) -> Appearance {
        self.a.with_control_size(match self.size {
            SidebarPanelSize::Xs => ControlSize::TwoXs,
            SidebarPanelSize::Sm => ControlSize::Xs,
            SidebarPanelSize::Md => ControlSize::Sm,
            SidebarPanelSize::Lg => ControlSize::Md,
            SidebarPanelSize::Xl => ControlSize::Lg,
        })
    }

    fn ground(&self, a: &Appearance) -> Hsla {
        let own = if a.theme() == ThemeDirection::Application { SidebarSurface::Base } else { SidebarSurface::Sunken };
        match self.surface.unwrap_or(own) {
            SidebarSurface::Base => a.palette().canvas.gpui(),
            SidebarSurface::Sunken => a.palette().sunken.gpui(),
        }
    }

    fn panel(self, a: &Appearance) -> AnyElement {
        let slots = spec::resolve(spec::Props { size: self.size });
        let (s, rule) = (a.spatial(), a.palette().border_muted().gpui());
        let (chrome, ground) = (self.chrome(), self.ground(a));
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        // At Tiny the default size's title reads as the smaller sizes draw it, in the label role,
        // as the web's theme sets it.
        let title = if a.density() == Density::Tiny && self.size == SidebarPanelSize::Md {
            spec::resolve(spec::Props { size: SidebarPanelSize::Sm }).title
        } else {
            slots.title
        };

        let quiet = |name, label: SharedString, press: Press| {
            Button::new(&chrome, part(name), label).variant(ButtonVariant::Ghost).on_click(move |_, window, cx| press(window, cx))
        };
        let bar = self.toolbar.or_else(|| {
            (self.back.is_some() || self.dismiss.is_some()).then(|| {
                // Close stays at the end when there is nothing to go back to.
                let back = match self.back {
                    Some(back) => quiet("back", self.back_label, back).into_any_element(),
                    None => div().into_any_element(),
                };
                let close = self.dismiss.map(|close| {
                    quiet("close", "Close".into(), close).accessible_label(format!("Close {}", self.title))
                });
                slots.toolbar.apply(div(), a).border_b_1().border_color(rule).child(back).children(close).into_any_element()
            })
        });

        let tools = (!self.header_items.is_empty()).then(|| {
            Toolbar::new(&chrome, part("commands"), format!("{} commands", self.title), self.header_items)
                .plain()
                .more_label(self.more_label.clone())
        });
        let acts = self.actions.is_some() || tools.is_some();
        // The controls lead a panel that has nothing to show over them.
        let bare = self.title_hidden && !acts && self.markers.is_empty();
        let badge = self.markers.shown().map(|shown| {
            let said = self.markers.said().unwrap_or_else(|| shown.clone());
            Badge::new(a, part("badge"), shown).tone(self.markers.tone).variant(BadgeVariant::Filled).announced(said)
        });
        let status = self.markers.status.as_ref().map(|(label, tone)| {
            div().id(part("status")).test_support().role(Role::Image).aria_label(label.clone()).flex_none().child(status_dot(a, *tone))
        });
        let announced = self.markers.announced(&self.title);
        let header = (!bare).then(|| {
            let heading = (!self.title_hidden).then(|| {
                title
                    .apply(div(), a)
                    .block()
                    .id(part("title"))
                    .test_support()
                    .role(Role::Heading)
                    .aria_level(self.heading_level.into())
                    .child(self.title.clone())
            });
            let eyebrow = self.eyebrow.filter(|_| !self.title_hidden).map(|eyebrow| {
                slots.eyebrow.apply(div(), a).truncate().child(SharedString::from(eyebrow.to_uppercase()))
            });
            let lead = slots
                .lead
                .apply(div(), a)
                .child(
                    div().flex().flex_wrap().min_w_0().items_center().gap(s.gap_sm()).children(heading).children(badge).children(status),
                )
                .children(eyebrow)
                .children(self.subtitle.filter(|_| !self.title_hidden).map(|subtitle| {
                    a.text(TextRole::Caption)
                        .id(part("subtitle"))
                        .test_support()
                        .min_w_0()
                        .text_color(a.palette().muted.gpui())
                        .child(subtitle)
                }));
            let actions = acts.then(|| {
                div().ml_auto().flex().flex_shrink_0().items_center().gap(s.gap_sm()).children(self.actions).children(tools)
            });
            slots.header.apply(div(), a).child(lead).children(actions)
        });
        let controls = self
            .controls
            .map(|controls| slots.controls.apply(div(), a).when(bare, |el| el.pt(s.inset_sm())).child(controls));
        let body = slots
            .body
            .apply_styled(div().id(part("body")), a)
            .test_support()
            .role(Role::Group)
            .aria_label(format!("{} items", self.title))
            .flex_col()
            .min_h_0()
            .map(|body| if self.virtualized { body.overflow_hidden() } else { body.overflow_y_scroll() })
            .children(self.children);
        let commands = (!self.footer_items.is_empty()).then(|| {
            Toolbar::new(&chrome, part("tools"), format!("{} tools", self.title), self.footer_items)
                .plain()
                .overflow(ToolbarOverflow::Collapse)
                .more_label(self.more_label)
        });
        let line = (commands.is_some() || self.footer_status.is_some()).then(|| {
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap(s.gap_md())
                .children(commands.map(|commands| div().flex_1().min_w_0().child(commands)))
                .children(self.footer_status)
        });
        let footer = (line.is_some() || self.footer.is_some())
            .then(|| slots.footer.apply(div(), a).border_t_1().border_color(rule).children(line).children(self.footer));
        let panel = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(announced)
            .size_full()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_color(a.palette().ink.gpui())
            .bg(ground)
            .children(bar)
            .children(header)
            .children(controls)
            .child(body)
            .children(footer);
        let slide = u64::from(a.motion_spec().slide_duration_ms);
        let panel = if slide == 0 {
            panel.into_any_element()
        } else {
            panel
                .with_animation((self.id, "panel-slide"), Animation::new(Duration::from_millis(slide)), |el, progress| {
                    let remaining = (1.0 - progress).powi(3);
                    el.relative().left(px(-24.) * remaining).opacity((1.0 - remaining * 0.6).clamp(0.0, 1.0))
                })
                .into_any_element()
        };
        // A hint inside reads the navigation plane.
        crate::on_plane(crate::Plane::Navigation, panel).into_any_element()
    }
}

impl ParentElement for SidebarPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// What a resizable panel keeps: whether it is hidden, and how wide it is when it is not.
struct Dock {
    hidden: bool,
    width: Pixels,
}

struct DockDrag(ElementId);

/// Expanded widths in logical pixels. The default range is 208 to 400, starting at 272.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelSizing {
    pub min: Pixels,
    pub initial: Pixels,
    pub max: Pixels,
}

impl Default for PanelSizing {
    fn default() -> Self {
        Self { min: px(NARROWEST), initial: px(FIRST), max: px(WIDEST) }
    }
}

impl PanelSizing {
    pub(super) fn valid(self) -> bool {
        [self.min, self.initial, self.max].into_iter().all(|n| n.as_f32().is_finite())
            && self.min > px(0.) && self.min <= self.initial && self.initial <= self.max
    }

    pub(super) fn constrain(self, width: Pixels) -> Pixels {
        let width = if width.as_f32().is_finite() { width } else { self.initial };
        px(width.as_f32().round()).max(self.min).min(self.max)
    }

    fn keyed(self, key: &str, width: Pixels, mirrored: bool) -> Option<Pixels> {
        let step = if mirrored { -px(STEP) } else { px(STEP) };
        Some(match key {
            "enter" | "space" => self.initial,
            "home" => self.min,
            "end" => self.max,
            "left" => self.constrain(width - step),
            "right" => self.constrain(width + step),
            _ => return None,
        })
    }
}

pub(super) type WidthChange = Rc<dyn Fn(Pixels, &mut Window, &mut App)>;

pub(super) struct SidebarEdge {
    pub id: ElementId,
    pub title: SharedString,
    pub hidden: bool,
    pub mirrored: bool,
    pub flush: bool,
    pub toggle: Press,
    pub resize: Option<(Pixels, PanelSizing, WidthChange)>,
}

impl RenderOnce for SidebarPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        if !self.resizable {
            return self.panel(a);
        }
        let dock = window.use_keyed_state((self.id.clone(), "dock"), cx, |_, _| Dock { hidden: false, width: px(FIRST) });
        let (hidden, width) = (dock.read(cx).hidden, dock.read(cx).width);
        let pressed = dock.clone();
        let edge = SidebarEdge {
            id: self.id.clone(),
            title: self.title.clone(),
            hidden,
            mirrored: LayoutDirection::global(cx).is_rtl(),
            flush: false,
            toggle: Rc::new(move |_, cx| pressed.update(cx, |dock, cx| {
                dock.hidden = !dock.hidden;
                cx.notify();
            })),
            resize: Some((width, PanelSizing::default(), Rc::new(move |next, _, cx| {
                dock.update(cx, |dock, cx| {
                    dock.width = next;
                    cx.notify();
                });
            }))),
        }.render(a, window, cx);
        div()
            .id((self.id.clone(), "dock"))
            .test_support()
            .relative()
            .flex()
            .flex_none()
            .h_full()
            .min_h_0()
            .max_w_full()
            .w(if hidden { px(0.) } else { width })
            .bg(self.ground(a))
            .when(!hidden, |dock| dock.child(div().flex_1().min_w_0().h_full().child(self.panel(a))))
            .child(edge)
            .into_any_element()
    }
}

impl SidebarEdge {
    pub(super) fn render(self, a: &Appearance, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self { id, title, hidden, mirrored: rtl, flush, toggle: pressed, resize } = self;
        let rail = resize.is_none();
        let (s, p) = (a.spatial(), a.palette());
        let (line, focus) = (a.workspace_colors().edge.gpui(), a.workspace_colors().focus.gpui());
        let handles = window.use_keyed_state((id.clone(), "edge-focus"), cx, |_, cx| (cx.focus_handle(), cx.focus_handle()));
        let (toggle, grip) = handles.read(cx).clone();
        // The glyph points toward what the tab does next.
        let glyph = if hidden == rtl { IconName::ArrowLeftFromLine } else { IconName::ArrowRightFromLine };
        let tab = s.icon_size_sm() * 1.5;
        let raised = p.raised.gpui();
        let tab = div()
            .w(tab)
            .h(tab * (16. / 9.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(a.choice_radius())
            .border_1()
            .border_color(p.border_muted().gpui())
            .bg(p.canvas.gpui())
            .shadow_sm()
            .group_hover("dock-toggle", move |tab| tab.border_color(line).bg(raised))
            .child(glyph.render(s.icon_size_sm()));
        let toggle = div()
            .id((id.clone(), "toggle"))
            .test_support()
            .role(Role::Button)
            .aria_label(format!("{} {title}", if hidden { "Show" } else { "Hide" }))
            .aria_expanded(!hidden)
            .track_focus(&toggle.tab_index(0).tab_stop(true))
            .group("dock-toggle")
            .occlude()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .w(s.target_min())
            .min_h(s.target_min())
            .rounded(a.choice_radius())
            .text_color(p.muted.gpui())
            .cursor_pointer()
            .focus_visible(move |style| motion::focus_ring(style, focus))
            .child(tab)
            .on_click(move |_, window, cx| pressed(window, cx));

        let grip = resize.filter(|_| !hidden).map(|(width, sizing, change)| {
            let told = grip.is_focused(window) && window.last_input_was_keyboard();
            let band = s.gap_lg();
            let (dragged, keys, reset) = (change.clone(), change.clone(), change);
            let (own, held) = (id.clone(), grip.clone());
            div()
                .id((id.clone(), "grip"))
                .test_support()
                .role(Role::Splitter)
                .aria_label(format!("Resize {title}"))
                .aria_orientation(Orientation::Vertical)
                .aria_min_numeric_value(f64::from(sizing.min.as_f32()))
                .aria_max_numeric_value(f64::from(sizing.max.as_f32()))
                .aria_numeric_value(f64::from(width.as_f32()))
                .track_focus(&grip.tab_index(0).tab_stop(true))
                .group("dock-grip")
                .occlude()
                .relative()
                .flex_1()
                .min_h_0()
                .w(band)
                .cursor_col_resize()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(band * 0.5)
                        .w(px(1.))
                        .when(told, |rule| rule.bg(focus))
                        .when(!told, |rule| rule.group_hover("dock-grip", move |rule| rule.bg(line))),
                )
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    held.focus(window, cx);
                    if event.click_count == 2 {
                        reset(sizing.initial, window, cx);
                    }
                })
                .on_drag(DockDrag(id.clone()), |_, _, _, cx| cx.new(|_| InvisibleDrag))
                .on_drag_move::<DockDrag>(move |event, window, cx| {
                    if event.drag(cx).0 == own {
                        // The band is centred on the edge, so the edge follows the pointer.
                        let delta = event.event.position.x - event.bounds.center().x;
                        let target = width + if rtl { -delta } else { delta };
                        dragged(sizing.constrain(target), window, cx);
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if let Some(width) = sizing.keyed(event.keystroke.key.as_str(), width, rtl) {
                        cx.stop_propagation();
                        keys(width, window, cx);
                    }
                })
        });

        // Centred on the end edge, as wide as the least a pointer needs.
        let reach = s.target_min();
        let seam = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(reach)
            .when(!rail, |seam| seam.pt(s.inset_sm()))
            .when(rail, |seam| seam.justify_center())
            .flex()
            .flex_col()
            .items_center();
        let offset = if hidden && flush { -reach } else { -reach * 0.5 };
        let edge = if rtl { seam.left(offset) } else { seam.right(offset) }.child(toggle).children(grip);
        let over = layer::above(layer::LIST);
        deferred(layer::within(over, edge)).with_priority(over).into_any_element()
    }
}
