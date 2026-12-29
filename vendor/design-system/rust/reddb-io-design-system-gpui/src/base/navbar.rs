use super::{
    Button, ButtonVariant, FieldSize, Link, WindowControls,
    link::Destination,
    motion,
    navigation::{EdgeTrack, underline},
    spec_sizes::field_step,
};
use crate::{Appearance, ContainerStep, IconName, TextRole, TypeRole as _, specs::navbar as spec};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, WindowControlArea,
    base::{ElementExt as _, LogicalStyledExt as _},
    div,
    prelude::FluentBuilder as _,
    px, transparent_black,
};
use std::rc::Rc;

/// Where the destinations sit between the identity and the actions, as the web's `align`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NavbarAlign {
    /// Beside the identity.
    #[default]
    Start,
    /// In the middle: the identity and the actions share the room left.
    Center,
}

/// How the bar arranges itself, as the web's `collapse`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NavbarCollapse {
    /// Always the whole bar. The default here, where the web's is `Responsive`: a window's
    /// title bar keeps its actions in place at any width.
    #[default]
    Expanded,
    /// The whole bar from 768px of its own width, a menu button under it.
    Responsive,
    /// Always the menu button.
    Collapsed,
}

/// The symbol's height at each size, as the web's `NAVBAR_SYMBOLS`: the horizontal Mark, and the
/// symbol a product name stands beside. Never under the Brand's 16px minimum, so with its
/// clearspace, a quarter of the symbol on every side, a bar's Mark takes 24px at the smallest.
fn symbols(size: FieldSize) -> (f32, f32) {
    match size {
        FieldSize::Xs => (16., 16.),
        FieldSize::Sm => (18., 16.),
        FieldSize::Md => (20., 16.),
        FieldSize::Lg => (24., 20.),
        FieldSize::Xl => (28., 24.),
    }
}

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A desktop masthead with optional identity, destinations and actions, in one bar or folded
/// behind a menu button.
#[derive(IntoElement)]
pub struct Navbar {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: FieldSize,
    align: NavbarAlign,
    collapse: NavbarCollapse,
    show_logo: bool,
    product: Option<SharedString>,
    home: Option<Link>,
    brand: Option<AnyElement>,
    leading: Option<AnyElement>,
    links: Vec<Link>,
    actions: Option<AnyElement>,
    window_controls: Option<WindowControls>,
    menu_label: SharedString,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
}

impl Navbar {
    /// Creates a named navigation landmark. The Logo is omitted until requested.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            size: FieldSize::default(),
            align: NavbarAlign::default(),
            collapse: NavbarCollapse::default(),
            show_logo: false,
            product: None,
            home: None,
            brand: None,
            leading: None,
            links: Vec::new(),
            actions: None,
            window_controls: None,
            menu_label: "Menu".into(),
            open: None,
            on_open_change: None,
        }
    }

    /// The bar's size, from `Xs` to `Xl`, relative to Density. Its window buttons and its menu
    /// button take it too; build its actions from [`Navbar::controls`] so they do as well.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The Appearance to build the bar's actions with: a Button or an IconButton that names no
    /// size of its own then takes the bar's, as on the web.
    pub fn controls(&self) -> Appearance {
        self.appearance.with_control_size(self.size.controls())
    }

    /// Where the destinations sit between the identity and the actions.
    pub fn align(mut self, align: NavbarAlign) -> Self {
        self.align = align;
        self
    }

    /// Whether the destinations and the actions stand in the bar or fold behind a menu button.
    pub fn collapse(mut self, collapse: NavbarCollapse) -> Self {
        self.collapse = collapse;
        self
    }

    /// The text of the button that opens the folded menu. Defaults to "Menu".
    pub fn menu_label(mut self, label: impl Into<SharedString>) -> Self {
        self.menu_label = label.into();
        self
    }

    /// Whether the folded menu is open. Without it the bar keeps that itself, closed at first.
    /// The menu button is observed at `(id, "menu")` and what it opens at `(id, "panel")`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports the next open state of the folded menu: its button was pressed, a destination in
    /// it was chosen, or Escape closed it.
    pub fn on_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// Shows or hides the standard horizontal RedDB Logo.
    pub fn logo(mut self, show: bool) -> Self {
        self.show_logo = show;
        self
    }

    /// Makes the Logo a named link and passes the destination to the application's router.
    /// The Logo is observed at `(id, "logo")` in both forms.
    pub fn logo_link(
        mut self,
        label: impl Into<SharedString>,
        href: impl Into<SharedString>,
        open: impl Fn(&str, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.show_logo = true;
        self.home = Some(Link::new(
            &self.appearance,
            (self.id.clone(), "logo"),
            label,
            href,
            open,
        ));
        self
    }

    /// Names the product this bar belongs to, such as `Red Request`. With the Logo shown
    /// the identity becomes the compact brand: the RedDB symbol, then this name, never
    /// the RedDB wordmark beside a product name. Without the Logo it is the name alone.
    pub fn product(mut self, name: impl Into<SharedString>) -> Self {
        self.product = Some(name.into());
        self
    }

    /// Another identity, in place of the Logo and the product name.
    pub fn brand(mut self, content: impl IntoElement) -> Self {
        self.brand = Some(content.into_any_element());
        self
    }

    /// Places content beside the identity even when the Logo is hidden.
    pub fn leading(mut self, content: impl IntoElement) -> Self {
        self.leading = Some(content.into_any_element());
        self
    }

    /// Places the supplied destinations in the given order after the identity. The bar draws them
    /// as navigation; mark the one the person is at with [`Link::current`].
    pub fn links(mut self, links: impl IntoIterator<Item = Link>) -> Self {
        self.links = links.into_iter().collect();
        self
    }

    /// Places product-owned controls on the trailing side of the masthead, or under the
    /// destinations in the folded menu.
    pub fn actions(mut self, content: impl IntoElement) -> Self {
        self.actions = Some(content.into_any_element());
        self
    }

    /// Makes the bar a desktop title bar: it drags the window, a double click
    /// maximizes or restores it, and the window buttons sit flush with its trailing edge.
    pub fn window_controls(mut self, controls: WindowControls) -> Self {
        self.window_controls = Some(controls);
        self
    }
}

/// What the bar keeps between frames: whether it is too narrow for its destinations, and whether
/// its menu is open when the application does not say.
#[derive(Clone, Copy, Default)]
struct Fold {
    narrow: bool,
    open: bool,
}

/// A destination's look, on the bar and in the menu: muted ink, the pressed and hovered fill, the
/// focus ring, and the selected surface and full ink where the person is.
fn destination(
    control: gpui_kit::base::Button,
    link: &Destination,
    slot: &crate::specs::SpecSlot,
    face: gpui_kit::Div,
    a: &Appearance,
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::base::Button {
    let ink = a.palette().ink.gpui();
    let focus = a.workspace_colors().focus.gpui();
    let (control, frame) = motion::selection_motion(control, link.id.clone(), a, link.disabled, window, cx);
    slot.apply_styled(control, a)
        .relative()
        .flex_none()
        .rounded(px(0.))
        .font_family(a.sans_family())
        .when(link.current, |control| control.text_color(ink))
        .when(link.disabled, |control| control.opacity(0.5).cursor_not_allowed())
        .when(!link.disabled, |control| {
            control.cursor_pointer().focus_visible(move |style| motion::focus_ring(style, focus))
        })
        .child(frame.selection_face_shaped(a, link.current, face))
        .child(div().child(link.label.clone()))
}

impl RenderOnce for Navbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let tokens = &a.system.tokens;
        // The Spec's heights, insets, gaps and type at each size, as the web's.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let rule = tokens.measure_colors(a.scheme()).muted_surface.gpui();
        let (mark, beside) = symbols(self.size);
        let symbol = if self.product.is_some() { beside } else { mark };
        let branded = self.show_logo && self.brand.is_none();
        let mut height = slots.rail.resolve_min_height(a).unwrap_or(a.spatial().control_height_lg());
        if branded {
            height = height.max(px(symbol * 1.5));
        }

        let fold = window.use_keyed_state((self.id.clone(), "fold"), cx, |_, _| Fold::default());
        let compact = match self.collapse {
            NavbarCollapse::Expanded => false,
            NavbarCollapse::Collapsed => true,
            NavbarCollapse::Responsive => fold.read(cx).narrow,
        };
        let has_menu = !self.links.is_empty() || self.actions.is_some();
        let open = compact && has_menu && self.open.unwrap_or(fold.read(cx).open);
        // A menu opened after it was seen closed unfolds, as the web `data-unfold`.
        let unfolded = motion::unfold_progress((self.id.clone(), "panel"), open, a, window, cx);
        let set_open: OpenChange = {
            let (fold, change) = (fold.clone(), self.on_open_change.clone());
            Rc::new(move |next, window, cx| {
                fold.update(cx, |fold, cx| {
                    fold.open = next;
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(next, window, cx);
                }
            })
        };

        // The menu button's own focus, so Escape gives it back.
        let menu_focus = window
            .use_keyed_state((self.id.clone(), "menu-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
            .tab_index(0)
            .tab_stop(true);

        let logo = branded.then(|| {
            let mark = if self.product.is_some() {
                a.brand_symbol_at(px(symbol))
            } else {
                a.brand_mark_at(px(symbol)).into_any_element()
            };
            let box_with_clearspace = div().p(px(symbol / 4.)).child(mark);
            if let Some(home) = self.home {
                home.content(box_with_clearspace).into_any_element()
            } else {
                box_with_clearspace
                    .id((self.id.clone(), "logo"))
                    .test_support()
                    .role(Role::Image)
                    .aria_label("RedDB")
                    .into_any_element()
            }
        });
        let centred = self.align == NavbarAlign::Center && !compact;
        let led = self.leading.is_some();
        let named = self.product.filter(|_| self.brand.is_none());
        let identity = (led || self.brand.is_some() || logo.is_some() || named.is_some() || centred).then(|| {
            slots
                .brand
                .apply(div(), a)
                // Wide enough for what leads the bar, giving way before it leaves the line.
                .when(led && !centred, |brand| brand.flex_1().flex_basis(px(192.)).min_w_0())
                // The identity and the actions share the room left, so the destinations are centred.
                .when(centred, |brand| brand.flex_grow(1.).flex_shrink_0().flex_basis(px(0.)))
                .when(!led && !centred && !compact, |brand| brand.flex_none())
                .when(compact, |brand| brand.min_w_0())
                .children(self.brand)
                .children(logo)
                .children(named.map(|name| {
                    slots
                        .product
                        .apply_text(div(), a)
                        .font_family(a.text_family(slots.product.resolve_role(a).unwrap_or(TextRole::Label)))
                        .child(name)
                }))
                .children(self.leading)
        });

        let links: Vec<Destination> = self.links.into_iter().map(Link::destination).collect();
        let trailing = self.actions.map(|actions| slots.actions.apply(div(), a).child(actions));
        let mut panel = None;
        let row = if compact {
            if open {
                let list = (!links.is_empty()).then(|| {
                    let close = set_open.clone();
                    let close: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| close(false, window, cx));
                    slots.panel_links.apply(div(), a).children(links.iter().map(|link| {
                        let edge = if link.current { a.palette().ink.gpui() } else { transparent_black() };
                        let face = div().rounded_e(a.radius(), cx);
                        destination(link.control(Some(close.clone())), link, &slots.panel_link, face, a, window, cx)
                            .border_s(px(2.), cx)
                            .border_color(edge)
                            .into_any_element()
                    }).collect::<Vec<_>>())
                });
                panel = Some(motion::unfold(
                    slots
                        .panel
                        .apply(div(), a)
                        .id((self.id.clone(), "panel"))
                        .test_support()
                        .role(Role::Group)
                        .aria_label(self.menu_label.clone())
                        .border_t_1()
                        .border_color(rule)
                        .children(list)
                        .children(trailing),
                    unfolded,
                ));
            }
            let menu = has_menu.then(|| {
                let toggle = set_open.clone();
                div().flex_none().ml_auto().child(
                    Button::new(a, (self.id.clone(), "menu"), self.menu_label.clone())
                        .variant(ButtonVariant::Ghost)
                        .size(self.size.controls())
                        .icon(IconName::Menu)
                        .expanded(open)
                        .managed_focus(&menu_focus)
                        .on_click(move |_, window, cx| toggle(!open, window, cx)),
                )
            });
            slots.compact.apply(div(), a).min_h(height).children(identity).children(menu)
        } else {
            let current = links.iter().position(|link| link.current);
            let track = EdgeTrack::new(&self.id, current, a, window, cx);
            let list = (!links.is_empty()).then(|| {
                let list = links.iter().enumerate().map(|(index, link)| {
                    destination(link.control(None), link, &slots.link, div(), a, window, cx)
                        // As tall as the bar, so its underline sits on the bar's own edge.
                        .min_h(height)
                        .child(track.measure(index))
                        .when(link.current, |control| {
                            control.child(underline(a).when_some(track.insets, |edge, (left, _, right, _)| {
                                edge.left(left).right(right)
                            }))
                        })
                        .into_any_element()
                }).collect::<Vec<_>>();
                slots
                    .links
                    .apply(div(), a)
                    .self_stretch()
                    .when(!centred, |list| list.flex_grow(1.))
                    .when(centred, |list| list.justify_center())
                    .children(list)
            });
            slots
                .rail
                .apply(div(), a)
                // A title bar gives way inside its regions; it never becomes two lines.
                .flex_nowrap()
                .min_h(height)
                .children(identity)
                .children(list)
                .children(trailing.map(|actions| {
                    actions
                        .flex_shrink_0()
                        .when(!centred, |actions| actions.ml_auto())
                        .when(centred, |actions| actions.flex_grow(1.).flex_basis(px(0.)).justify_end())
                }))
        };
        let bar = match self.window_controls {
            Some(controls) => div()
                .flex()
                .items_stretch()
                .w_full()
                .child(
                    div()
                        .id((self.id.clone(), "title-bar"))
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .window_control_area(WindowControlArea::Drag)
                        .on_click(|event, window, _| {
                            if event.click_count() == 2 {
                                zoom_from_title_bar(window);
                            }
                        })
                        .child(row),
                )
                .child(controls.default_size(self.size))
                .into_any_element(),
            None => row.into_any_element(),
        };
        let breakpoint: Option<Pixels> =
            (self.collapse == NavbarCollapse::Responsive).then(|| a.container(ContainerStep::ThreeXl));
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Navigation)
            .aria_label(self.label)
            .w_full()
            .bg(a.palette().navigation.gpui())
            .text_color(a.palette().ink.gpui())
            .font_family(a.sans_family())
            .type_role(a, TextRole::Body)
            .border_b_1()
            .border_color(rule)
            .when_some(breakpoint, |root, breakpoint| {
                let fold = fold.clone();
                root.on_prepaint(move |bounds, _, cx| {
                    let narrow = bounds.size.width < breakpoint;
                    if fold.read(cx).narrow != narrow {
                        fold.update(cx, |fold, cx| {
                            fold.narrow = narrow;
                            cx.notify();
                        });
                    }
                })
            })
            .when(open, |root| {
                root.on_key_down(move |event, window, cx| {
                    if event.keystroke.key.as_str() == "escape" {
                        menu_focus.focus(window, cx);
                        set_open(false, window, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .child(bar)
            .children(panel)
    }
}

// Windows maximizes a caption on double click by itself; macOS follows the user's
// Dock preference; elsewhere the bar zooms the window.
#[cfg(target_os = "windows")]
fn zoom_from_title_bar(_: &mut Window) {}
#[cfg(target_os = "macos")]
fn zoom_from_title_bar(window: &mut Window) {
    window.titlebar_double_click();
}
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn zoom_from_title_bar(window: &mut Window) {
    window.zoom_window();
}
