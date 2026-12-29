//! Reusable workspace compositions. Views own the records, filters and drafts.
use super::settings_row::PartSize;
use crate::base::spec_sizes::field_step;
use crate::{
    Appearance, ControlSize, TextRole, TypeRole as _,
    base::{Button, ButtonVariant, FieldSize, Measure, motion, parts::{Chevron, Turn}},
};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, component::{Icon, Sizable as _}, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type CollapsedChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// A settings group that opens and closes: its header, the settings inside (the children) and the
/// commands on them, as the web's `SettingsSection`. It is open unless told otherwise.
#[derive(IntoElement)]
pub struct SettingsSection {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    icon: Option<Icon>,
    count: Option<usize>,
    open: Option<bool>,
    size: Option<FieldSize>,
    children: crate::Children,
    actions: Option<AnyElement>,
    on_open_change: Option<OpenChange>,
}

impl SettingsSection {
    /// The button and the content use `(id, "trigger")` and `(id, "body")` as their identities.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            icon: None,
            count: None,
            open: None,
            size: None,
            children: crate::Children::new(),
            actions: None,
            on_open_change: None,
        }
    }

    /// Decorative glyph before the title, sized with it.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Supplies a controlled open value. Without it the header owns the open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// The size of the section, its header and the rows and controls inside, relative to Density.
    /// Defaults to the size of the overview around it, else to its group's. Set it before
    /// `child_with` and `actions_with`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    fn inside(&self) -> Appearance {
        PartSize::of(&self.appearance, self.size).inside(&self.appearance)
    }

    /// Builds settings with an appearance whose rows and controls stand at the section's size.
    pub fn child_with<E: IntoElement>(mut self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let child = build(&self.inside()).into_any_element();
        self.children.push(child);
        self
    }

    /// Commands on the settings, below them.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Builds the commands with an appearance whose controls stand at the section's size.
    pub fn actions_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let actions = build(&self.inside());
        self.actions(actions)
    }

    /// Reports the next open value when the header is pressed.
    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::specs::settings_section as spec;
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let PartSize { named, size } = PartSize::of(a, self.size);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let local = self.open.is_none().then(|| window.use_keyed_state(part("open"), cx, |_, _| true));
        let open = self.open.unwrap_or_else(|| local.as_ref().is_none_or(|state| *state.read(cx)));
        // Content opened after it was seen closed unfolds; what is open on first render appears as it is.
        let unfolded = motion::unfold_progress(part("body"), open, a, window, cx);

        // The header is the web's ghost Button at the section's step, on the section's own insets.
        let step = named.map_or(a.control_size(), FieldSize::controls);
        let (role, glyph) = match step {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm => (TextRole::Caption, a.caption_glyph()),
            ControlSize::Md | ControlSize::Lg | ControlSize::Xl | ControlSize::TwoXl => (a.label_role(), a.label_glyph()),
        };
        let edge = px(1.);
        let (focus, hover) = (a.workspace_colors().focus.gpui(), a.palette().hover.gpui());
        let chevron = Chevron::new(a, part("chevron"), open, Turn::Half, px(glyph.size));
        let change = self.on_open_change;
        let trigger = slots
            .trigger
            .apply_styled(
                gpui_kit::base::Button::new(part("trigger")).accessibility_label(self.title.clone()).aria_expanded(open),
                a,
            )
            .items_center()
            .min_h(a.control_height(Some(step)))
            .px(slots.trigger.resolve_padding_x(a) + edge)
            .py(slots.trigger.resolve_padding_y(a) + edge)
            .rounded(a.radius())
            .font_family(a.sans_family())
            .type_role_tight(a, role)
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| motion::focus_ring(style, focus))
            .children(self.icon.map(|icon| icon.with_size(px(glyph.size))))
            .child(div().min_w_0().child(self.title.clone()))
            .children(self.count.map(|count| {
                slots.count.apply_text(div(), a).id(part("count")).test_support().flex_none().child(count.to_string())
            }))
            .child(div().ml_auto().flex_none().text_color(a.palette().muted.gpui()).child(chevron))
            .on_click(move |_, window, cx| {
                if let Some(state) = &local {
                    state.update(cx, |state, cx| {
                        *state = !open;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(&!open, window, cx);
                }
            });
        let body = open.then(|| {
            let actions = self.actions.map(|actions| {
                slots
                    .actions
                    .apply(div(), a)
                    .id(part("actions"))
                    .test_support()
                    .role(Role::Group)
                    .aria_label(format!("{} actions", self.title))
                    .child(actions)
            });
            let body = div().id(part("body")).test_support().min_w_0().flex().flex_col().children(self.children).children(actions);
            motion::unfold(body, unfolded)
        });
        slots
            .root
            .apply(div(), a)
            .flex_col()
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.title.clone())
            .child(trigger)
            .children(body)
    }
}

/// A page of settings: a toolbar that stays, with the command that opens or closes every section,
/// over the sections, which scroll. Keep the keys a filter hides in the owner.
#[derive(IntoElement)]
pub struct SettingsOverview {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: Option<FieldSize>,
    collapsed: Option<Vec<SharedString>>,
    expand_label: SharedString,
    collapse_label: SharedString,
    toolbar: Option<AnyElement>,
    sections: Vec<(SharedString, AnyElement)>,
    on_collapsed_change: Option<CollapsedChange>,
}

impl SettingsOverview {
    /// `label` names the region that scrolls, at `(id, "sections")`.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            size: None,
            collapsed: None,
            expand_label: "Expand all".into(),
            collapse_label: "Collapse all".into(),
            toolbar: None,
            sections: vec![],
            on_collapsed_change: None,
        }
    }

    /// The size of the page: its toolbar, the space around the sections, and the sections and
    /// controls inside, relative to Density. Defaults to its group's. Set it before
    /// `section_with` and `toolbar_with`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    /// The keys of the closed sections, those filtered out included. Without it the page only
    /// keeps what its own command last asked for.
    pub fn collapsed(mut self, keys: impl IntoIterator<Item = SharedString>) -> Self {
        self.collapsed = Some(keys.into_iter().collect());
        self
    }

    /// Names the command that opens every section shown.
    pub fn expand_label(mut self, label: impl Into<SharedString>) -> Self {
        self.expand_label = label.into();
        self
    }

    /// Names the command that closes every section shown.
    pub fn collapse_label(mut self, label: impl Into<SharedString>) -> Self {
        self.collapse_label = label.into();
        self
    }

    fn inside(&self) -> Appearance {
        PartSize::of(&self.appearance, self.size).inside(&self.appearance)
    }

    /// Search, title or density controls beside the command.
    pub fn toolbar(mut self, toolbar: impl IntoElement) -> Self {
        self.toolbar = Some(toolbar.into_any_element());
        self
    }

    /// Builds the toolbar with an appearance whose controls stand at the page's size.
    pub fn toolbar_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let toolbar = build(&self.inside());
        self.toolbar(toolbar)
    }

    /// Adds a section that is shown, under a stable key.
    pub fn section(mut self, key: impl Into<SharedString>, section: impl IntoElement) -> Self {
        self.sections.push((key.into(), section.into_any_element()));
        self
    }

    /// Builds a section with an appearance that gives it the page's size.
    pub fn section_with<E: IntoElement>(self, key: impl Into<SharedString>, build: impl FnOnce(&Appearance) -> E) -> Self {
        let section = build(&self.inside());
        self.section(key, section)
    }

    /// Hears the closed keys the command asks for.
    pub fn on_collapsed_change(mut self, change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static) -> Self {
        self.on_collapsed_change = Some(Rc::new(change));
        self
    }

    pub fn matches(query: &str, values: &[&str]) -> bool {
        let term = query.trim().to_lowercase();
        term.is_empty() || values.iter().any(|v| v.to_lowercase().contains(&term))
    }
    pub fn toggle_sections(closed: &[SharedString], visible: &[SharedString]) -> Vec<SharedString> {
        let mut next: Vec<_> = closed
            .iter()
            .filter(|key| !visible.contains(key))
            .cloned()
            .collect();
        if !visible.iter().all(|key| closed.contains(key)) {
            next.extend_from_slice(visible);
        }
        next
    }
}

impl RenderOnce for SettingsOverview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::specs::settings_overview as spec;
        let a = &self.appearance.for_app(cx);
        let s = a.spatial();
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let size = PartSize::of(a, self.size).size;
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let local = self.collapsed.is_none().then(|| window.use_keyed_state(part("collapsed"), cx, |_, _| Vec::new()));
        let closed = self.collapsed.unwrap_or_else(|| local.as_ref().map_or_else(Vec::new, |state| state.read(cx).clone()));
        let (visible, sections): (Vec<_>, Vec<_>) = self.sections.into_iter().unzip();
        let all_closed = visible.iter().all(|key| closed.contains(key));
        let next = Self::toggle_sections(&closed, &visible);
        // The command says what it does next: the new word comes in as a new row does, in a
        // button that keeps its place.
        let word = if all_closed { self.expand_label } else { self.collapse_label };
        let arrival = motion::text_arrival(part("word"), &word, a, window, cx);
        let change = self.on_collapsed_change;
        let toggle = Button::new(a, part("toggle"), word)
            .variant(ButtonVariant::Ghost)
            .size(size.header())
            .disabled(visible.is_empty())
            .word_arrival(arrival)
            .on_click(move |_, window, cx| {
                if let Some(state) = &local {
                    state.update(cx, |state, cx| {
                        *state = next.clone();
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(&next, window, cx);
                }
            });
        let toolbar = slots
            .toolbar
            .apply(div(), a)
            // The web's `md` page keeps its toolbar clear of the button that folds a menu away.
            .when(size == FieldSize::Md, |bar| bar.pl(s.inset_md().max(s.icon_size_lg())))
            .id(part("toolbar"))
            .test_support()
            .children(self.toolbar.map(|toolbar| div().flex_1().min_w_0().child(toolbar)))
            .child(div().ml_auto().flex_none().child(toggle));
        let body = slots
            .body
            .apply(div(), a)
            .w_full()
            .flex_col()
            .when_some(Measure::Wide.max_width(), |body, width| body.max_w(width))
            .children(sections.into_iter().map(|section| div().flex_none().min_w_0().child(section)));
        slots
            .root
            .apply(div(), a)
            .size_full()
            .id(self.id.clone())
            .test_support()
            .child(toolbar)
            .child(
                div()
                    .id(part("sections"))
                    .test_support()
                    .role(Role::Region)
                    .aria_label(self.label)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            )
    }
}

/// InspectorPanel's size relative to Density, from its Component Spec: `Md` (the
/// default) is a desktop inspector, `Sm` and `Xs` a tool window's denser panel, `Lg`
/// a touch-first one, and `Xl` one that leads its page.
pub use crate::specs::inspector_panel::Size as InspectorPanelSize;

/// Bounded details with fixed identity, actions and optional view controls, as the
/// web's: the header (identity, actions, and the views on a line of their own) over
/// its rule, then the details, which scroll under it and start on its inset.
pub struct InspectorPanel {
    id: ElementId,
    label: SharedString,
    scroll_label: Option<SharedString>,
    size: InspectorPanelSize,
    heading: AnyElement,
    actions: Option<AnyElement>,
    views: Option<AnyElement>,
    body: AnyElement,
    /// The details' scroll handle and one row: the header casts the scroll
    /// shadow over them once that row has passed under it.
    scroll: Option<(ScrollHandle, Pixels)>,
}
impl InspectorPanel {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        heading: impl IntoElement,
        body: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            scroll_label: None,
            size: InspectorPanelSize::Md,
            heading: heading.into_any_element(),
            actions: None,
            views: None,
            body: body.into_any_element(),
            scroll: None,
        }
    }
    /// Names the region the details scroll in. Defaults to the panel's own name.
    pub fn scroll_label(mut self, label: impl Into<SharedString>) -> Self {
        self.scroll_label = Some(label.into());
        self
    }
    /// The view selector, on its own full-width line under the identity.
    pub fn views(mut self, controls: impl IntoElement) -> Self {
        self.views = Some(controls.into_any_element());
        self
    }
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }
    /// The panel's size: `Md` by default, as the web's `size`.
    pub fn size(mut self, size: InspectorPanelSize) -> Self {
        self.size = size;
        self
    }
    /// Keeps the details' scroll in `handle` between frames: once one detail
    /// row has passed under the header, it casts the scroll shadow, as the web's
    /// sticky header does. None at rest.
    pub fn track_scroll(mut self, a: &Appearance, handle: &ScrollHandle) -> Self {
        self.scroll = Some((handle.clone(), a.spatial().row_md()));
        self
    }
    pub fn render(self, a: &Appearance) -> AnyElement {
        use crate::specs::inspector_panel as spec;
        let slots = spec::resolve(spec::Props { size: self.size });
        // The Spec's header: identity, actions and the views' own line, over the
        // muted rule the scroll shadow falls from.
        let header = slots
            .header
            .apply(div(), a)
            .child(slots.identity.apply(div(), a).child(self.heading))
            .children(self.actions.map(|actions| slots.actions.apply(div(), a).child(actions)))
            .children(self.views.map(|views| slots.views.apply(div(), a).child(views)));
        let body = slots
            .body
            .apply_styled(div().id("inspector-body"), a)
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .role(Role::Group)
            .aria_label(self.scroll_label.unwrap_or_else(|| self.label.clone()))
            .when_some(self.scroll.as_ref(), |el, (handle, _)| el.track_scroll(handle))
            .child(self.body);
        let progress = self
            .scroll
            .as_ref()
            .map_or(0., |(handle, row)| crate::base::motion::scroll_handle_progress(handle, *row));
        let details = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(body)
            .children(crate::base::motion::scroll_shade(a, progress, px(0.)));
        let panel = slots
            .root
            .apply_styled(div().id(self.id), a)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .size_full()
            // Nothing paints past the panel, as the web's scrolling region clips it.
            .overflow_hidden()
            .child(header)
            .child(details);
        crate::on_plane(crate::Plane::Canvas, panel).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_search_and_hidden_sections() {
        let hidden = SharedString::from("hidden");
        let shown = SharedString::from("shown");
        let next = SettingsOverview::toggle_sections(
            std::slice::from_ref(&hidden),
            std::slice::from_ref(&shown),
        );
        assert_eq!(next.len(), 2);
        assert_eq!(
            SettingsOverview::toggle_sections(&next, &[shown]),
            vec![hidden]
        );
        assert!(SettingsOverview::matches(" WEST ", &["eu-west"]));
        assert!(SettingsOverview::matches("", &[]));
        assert!(!SettingsOverview::matches("east", &["eu-west"]));
    }
}

#[cfg(test)]
mod inspector_panel_tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions,
        open_window, platform, point, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    const SIZES: [InspectorPanelSize; 5] =
        [InspectorPanelSize::Xs, InspectorPanelSize::Sm, InspectorPanelSize::Md, InspectorPanelSize::Lg, InspectorPanelSize::Xl];

    struct Panels {
        a: Appearance,
    }

    impl Render for Panels {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            let tag = |id: (&'static str, usize)| div().id(id).test_support().w(px(40.)).h(px(20.));
            div().flex().flex_col().children(SIZES.iter().enumerate().map(|(i, size)| {
                div().h(px(160.)).child(
                    InspectorPanel::new(("inspector", i), "Host details", tag(("identity", i)), tag(("detail", i)))
                        .actions(tag(("actions", i)))
                        .views(tag(("views", i)))
                        .size(*size)
                        .render(a),
                )
            }))
        }
    }

    /// At every size the details start on the header's inset, the views take a
    /// line of their own under the identity, and the actions sit at the end.
    #[test]
    fn the_details_start_on_the_headers_inset_at_every_size() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(400.), px(900.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Panels { a: a.clone() }),
            )
            .unwrap();
            (handle, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let s = a.spatial();
            let insets = [s.gap_md(), s.inset_sm(), s.inset_md(), s.inset_lg(), s.inset_lg()];
            for (i, inset) in insets.into_iter().enumerate() {
                let find = |part: &'static str| window.find((part, i)).bounds();
                let (panel, identity, actions, views, detail) =
                    (window.find(("inspector", i)).bounds(), find("identity"), find("actions"), find("views"), find("detail"));
                assert_eq!(identity.left() - panel.left(), inset, "size {i}");
                assert_eq!(detail.left() - panel.left(), inset, "size {i}");
                assert_eq!(panel.right() - actions.right(), inset, "size {i}");
                assert_eq!(views.left(), identity.left(), "size {i}");
                assert!(views.top() > identity.bottom(), "size {i}");
                // The header's inset, its rule, then the details' inset.
                assert_eq!(detail.top() - views.bottom(), inset + px(1.) + inset, "size {i}");
            }
        })
        .unwrap();
    }
}
