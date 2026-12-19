use crate::base::{
    Button, ButtonVariant, Card, Meter, NumberTicker, NumberTickerFormat, Text, Tone, feedback,
    format_ticker_value, status_dot,
};
use crate::{
    Appearance, ControlSize, IconName, TextRole, TypeRole as _, specs::list_row as list_row_spec,
    specs::page_heading as page_heading_spec,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Pixels, Styled as _, TestSupportExt as _, Window, accesskit::Toggled, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// The one title at the top of an application page, the web's PageHeading:
/// an optional context line and the title (with an optional description) on
/// the left, the page's actions on the right, over the sunken plane's rule.
/// The row wraps the actions below the title once the title column would
/// drop under 20rem.
#[derive(IntoElement)]
pub struct PageHeading {
    appearance: Appearance,
    context: Option<AnyElement>,
    title: SharedString,
    description: Option<SharedString>,
    actions: crate::Children,
}

impl PageHeading {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            context: None,
            title: title.into(),
            description: None,
            actions: crate::Children::new(),
        }
    }

    /// Caller-owned context above the title, such as Breadcrumbs or the
    /// workspace's name: set in the body role, muted, as the web's `context`.
    pub fn context(mut self, context: impl IntoElement) -> Self {
        self.context = Some(context.into_any_element());
        self
    }

    /// A line of text as the context; see [`Self::context`].
    pub fn eyebrow(self, eyebrow: impl Into<SharedString>) -> Self {
        self.context(eyebrow.into())
    }

    /// Supporting line under the title, held to the prose measure.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Build commands at the standard page size even inside a compact shell.
    pub fn action_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let controls = self.appearance.form_controls();
        self.action(build(&controls))
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    /// The page's links and controls, in order, as the web's `actions`.
    pub fn actions<E: IntoElement>(mut self, actions: impl IntoIterator<Item = E>) -> Self {
        for action in actions {
            self.actions.push(action.into_any_element());
        }
        self
    }
}

impl RenderOnce for PageHeading {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        // The layout, the rule and the slots' roles and inks are the Spec's
        // (page-heading.spec.json), as the web's recipe extends it.
        let slots = page_heading_spec::resolve(page_heading_spec::Props {});
        // The text slots are blocks, as the web's, so a long line wraps to the
        // slot's width instead of running on (`SpecSlot::apply_text`).
        let mut identity = slots.identity.apply(div(), a);
        if let Some(context) = self.context {
            identity = identity.child(slots.context.apply_text(div(), a).child(context));
        }
        // The title role's own weight and tracking, as the Base Heading sets it.
        identity = identity.child(Text::new(a, self.title).role(TextRole::Title));
        if let Some(description) = self.description {
            identity = identity.child(
                slots
                    .description
                    .apply_text(div(), a)
                    // The web's `max-w-prose`, which the Spec does not carry.
                    .max_w(crate::base::prose_measure(a, window))
                    .child(description),
            );
        }

        // The web's root inherits the page's body text and ink; GPUI has no
        // inheritance past the component, so the root sets them for a plain
        // action or context.
        let mut row = slots
            .root
            .apply(div(), a)
            .w_full()
            .min_w_0()
            .type_role(a, TextRole::Body)
            .text_color(p.ink.gpui())
            .child(identity);
        if !self.actions.is_empty() {
            row = row.child(slots.actions.apply(div(), a).children(self.actions));
        }
        row
    }
}

/// Compact header strip inside cards and workspace panels.
#[derive(IntoElement)]
pub struct CardHeading {
    appearance: Appearance,
    title: SharedString,
    description: Option<SharedString>,
    trailing: Option<AnyElement>,
}

impl CardHeading {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            description: None,
            trailing: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for CardHeading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut copy = div().flex_1().min_w_0().flex().flex_col().gap(s.gap_sm());
        copy = copy.child(Text::new(a, self.title).role(TextRole::Heading).medium(true));
        if let Some(desc) = self.description {
            copy = copy.child(Text::new(a, desc).role(TextRole::Caption).muted(true));
        }
        let mut row = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(s.gap_md())
            .child(copy);
        if let Some(trailing) = self.trailing {
            row = row.child(div().flex_none().child(trailing));
        }
        row
    }
}

/// Compact rounded semantic pill tag for filters, statuses, and metadata.
#[derive(IntoElement)]
pub struct Pill {
    appearance: Appearance,
    label: SharedString,
    tone: Tone,
}

impl Pill {
    pub fn new(appearance: &Appearance, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            label: label.into(),
            tone: Tone::Neutral,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for Pill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let c = feedback::colors(a, self.tone);
        let bg = if matches!(self.tone, Tone::Neutral) {
            a.palette().sunken
        } else {
            c.surface
        };
        let border = if matches!(self.tone, Tone::Neutral) {
            a.palette().border
        } else {
            c.border
        };
        div()
            .px(s.inset_sm())
            .py(px(2.))
            .rounded_full()
            .border_1()
            .border_color(border.gpui())
            .bg(bg.gpui())
            .flex()
            .flex_row()
            .items_center()
            .child(
                a.text(TextRole::Caption)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.foreground.gpui())
                    .child(self.label),
            )
    }
}

/// A node's reachability, from NodeBadge's Component Spec: the word the cluster reports.
pub use crate::specs::node_badge::Status as NodeStatus;

/// A cluster node's name and reachability in a pill, as the web NodeBadge: a status mark,
/// the name in the code family, then the status word in muted ink.
#[derive(IntoElement)]
pub struct NodeBadge {
    appearance: Appearance,
    id: ElementId,
    name: SharedString,
    status: NodeStatus,
    show_status: bool,
}

impl NodeBadge {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            name: name.into(),
            // Until a reading arrives, the node's state is unknown: no reading is not a good one.
            status: NodeStatus::Unknown,
            show_status: true,
        }
    }

    /// The node's reachability, matching Web `status`. Defaults to `Unknown`.
    pub fn status(mut self, status: NodeStatus) -> Self {
        self.status = status;
        self
    }

    /// Draws the status word beside the name, matching Web `showStatus`. Defaults to true;
    /// hidden, the word is still announced.
    pub fn show_status(mut self, show: bool) -> Self {
        self.show_status = show;
        self
    }
}

impl RenderOnce for NodeBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        use crate::specs::node_badge::{Labelled, Props, resolve};
        let a = &self.appearance;
        let labelled = if self.show_status { Labelled::True } else { Labelled::False };
        let slots = resolve(Props { status: self.status, labelled });
        let (word, tone) = match self.status {
            NodeStatus::Online => ("online", Some(Tone::Success)),
            NodeStatus::Degraded => ("degraded", Some(Tone::Warning)),
            NodeStatus::Offline => ("offline", Some(Tone::Danger)),
            NodeStatus::Unknown => ("unknown", None),
        };
        // A reading fills its mark from its tone; no reading is the Spec's hollow ring.
        // The mark is 8px at every Density, as the web's `size-2`.
        let dot = match tone {
            Some(tone) => status_dot(a, tone).into_any_element(),
            None => slots.dot.apply(div(), a).size(px(8.)).into_any_element(),
        };
        // The Spec's pill, on the web's fixed inset (`px-2.5 py-1`) and tight line.
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .type_role_tight(a, TextRole::Caption)
            .px(px(10.))
            .py(px(4.))
            .whitespace_nowrap()
            .when(!self.show_status, |root| {
                root.role(Role::Group).aria_label(SharedString::from(format!("{} {word}", self.name)))
            })
            .child(dot)
            .child(slots.name.apply(div(), a).child(self.name.clone()))
            .when(self.show_status, |root| root.child(slots.status.apply(div(), a).child(word)))
    }
}

/// Size of a [`StatusBar`], from its Component Spec: xs–lg match the control heights.
pub use crate::specs::status_bar::Size as StatusBarSize;

/// One reading in a [`StatusBar`]: a short label, optionally toned, at the bar's start or end.
#[derive(Clone)]
pub struct StatusBarItem {
    id: SharedString,
    label: SharedString,
    value: Option<f64>,
    format: NumberTickerFormat,
    end: bool,
    tone: Option<Tone>,
    description: Option<SharedString>,
    interactive: bool,
    selected: Option<bool>,
}

impl StatusBarItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
            format: NumberTickerFormat::Count,
            end: false,
            tone: None,
            description: None,
            interactive: false,
            selected: None,
        }
    }

    /// A number the reading leads with, such as a query's row count or its time: the
    /// label follows it ("1,204 rows"). It counts toward each new value on the settle
    /// spring and keeps its speed when the value moves mid-count; calm and reduced
    /// motion show it at once. Assistive technology reads the final value. Like Web `value`.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// How the value is written. Defaults to [`NumberTickerFormat::Count`], like Web `format`.
    pub fn format(mut self, format: NumberTickerFormat) -> Self {
        self.format = format;
        self
    }

    /// The whole reading, value then label, as assistive technology reads it.
    fn text(&self) -> SharedString {
        match self.value {
            None => self.label.clone(),
            Some(value) => {
                let value = format_ticker_value(value, self.format);
                if self.label.is_empty() { value } else { format!("{value} {}", self.label).into() }
            }
        }
    }

    /// Places the reading in the bar's end group, like Web `side: "end"`.
    pub fn end(mut self) -> Self {
        self.end = true;
        self
    }

    /// Draws a feedback mark before the label; the label still carries the meaning.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Longer detail, read with the label by assistive technology.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Makes the reading pressable; pressing it calls the bar's `on_select`.
    pub fn interactive(mut self) -> Self {
        self.interactive = true;
        self
    }

    /// The reading is on: a pressed filter or an active mode. It wears the shared selection
    /// language, and a pressable reading announces it as pressed, like Web `selected`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }
}

/// The strip along the bottom of an application window, with start and end groups of readings.
#[derive(IntoElement)]
pub struct StatusBar {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: StatusBarSize,
    items: Vec<StatusBarItem>,
    on_select: Option<Rc<dyn Fn(&SharedString, &mut Window, &mut App)>>,
    control_start: Option<AnyElement>,
    control_end: Option<AnyElement>,
}

impl StatusBar {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Status".into(),
            size: StatusBarSize::default(),
            items: Vec::new(),
            on_select: None,
            control_start: None,
            control_end: None,
        }
    }

    /// The control step the bar gives its controls: one below its own height, so the
    /// default `Sm` bar holds `Xs` controls, as the web's `STATUS_BAR_CONTROL_SIZE`.
    pub fn control_size(&self) -> ControlSize {
        match self.size {
            StatusBarSize::Xs => ControlSize::TwoXs,
            StatusBarSize::Sm => ControlSize::Xs,
            StatusBarSize::Md => ControlSize::Sm,
            StatusBarSize::Lg => ControlSize::Md,
        }
    }

    /// The Appearance to build the bar's controls with: the bar's, at [`StatusBar::control_size`].
    /// A ToggleGroup or IconButton built from it is sized to the bar.
    pub fn controls(&self) -> Appearance {
        self.appearance.with_control_size(self.control_size())
    }

    /// A control at the bar's start edge, before the start readings: an xs ToggleGroup filter.
    pub fn control_start(mut self, control: impl IntoElement) -> Self {
        self.control_start = Some(control.into_any_element());
        self
    }

    /// A control at the bar's end edge, after the end readings: Clear, expand or collapse.
    pub fn control_end(mut self, control: impl IntoElement) -> Self {
        self.control_end = Some(control.into_any_element());
        self
    }

    /// The bar's accessible name. Defaults to "Status".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn size(mut self, size: StatusBarSize) -> Self {
        self.size = size;
        self
    }

    pub fn item(mut self, item: StatusBarItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = StatusBarItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Called with the id of an interactive reading when it is pressed.
    pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let spec = crate::specs::status_bar::resolve(crate::specs::status_bar::Props { size: self.size });
        let reading = |item: &StatusBarItem| {
            let selected = item.selected == Some(true);
            // The selection language: the selected surface and full-weight ink.
            let mut el = spec
                .item
                .apply(div(), a)
                .flex_none()
                .min_w_0()
                .whitespace_nowrap()
                .when(selected, |el| {
                    el.bg(p.selected.gpui()).text_color(p.ink.gpui()).font_weight(FontWeight::MEDIUM)
                });
            if let Some(tone) = item.tone {
                el = el.child(status_dot(a, tone));
            }
            // The number counts toward each new value and never truncates: the label gives way first.
            if let Some(value) = item.value {
                let id = SharedString::from(format!("{}-value", item.id));
                el = el.child(NumberTicker::new(a, ElementId::from((self.id.clone(), id)), value).format(item.format));
            }
            el.when(!item.label.is_empty(), |el| el.child(div().min_w_0().truncate().child(item.label.clone())))
        };
        // A control sits at the bar's outer edge: before the start readings, after the end ones.
        let control = |element: Option<AnyElement>| {
            element.map(|element| spec.control.apply(div(), a).flex_none().child(element))
        };
        let group = |end: bool, edge: Option<AnyElement>| {
            let mut el = spec.group.apply(div(), a);
            let edge = control(edge);
            let (lead, tail) = if end { (None, edge) } else { (edge, None) };
            el = el.children(lead);
            for item in self.items.iter().filter(|item| item.end == end) {
                let name: SharedString = match &item.description {
                    Some(detail) => format!("{}, {}", item.text(), detail).into(),
                    None => item.text(),
                };
                let id = ElementId::from((self.id.clone(), item.id.clone()));
                if let (true, Some(cb)) = (item.interactive, self.on_select.clone()) {
                    let key = item.id.clone();
                    let selected = item.selected == Some(true);
                    el = el.child(
                        reading(item)
                            .id(id)
                            .test_support()
                            .role(Role::Button)
                            .aria_label(name)
                            .when_some(item.selected, |el, on| {
                                el.aria_toggled(if on { Toggled::True } else { Toggled::False })
                            })
                            .cursor_pointer()
                            // A selected reading keeps its surface under the pointer.
                            .when(!selected, |el| el.hover(|st| st.bg(p.hover.gpui())))
                            .on_click(move |_, win, cx| cb(&key, win, cx)),
                    );
                } else {
                    el = el.child(reading(item).id(id).test_support().aria_label(name));
                }
            }
            el.children(tail)
        };
        let has_end = self.items.iter().any(|item| item.end) || self.control_end.is_some();
        let mut root = spec
            .root
            .apply(div(), a)
            .border_t_1()
            .border_color(p.border.gpui())
            .child(group(false, self.control_start));
        if has_end {
            root = root.child(group(true, self.control_end));
        }
        root.id(self.id.clone()).test_support().role(Role::Group).aria_label(self.label)
    }
}

/// A ListRow's size, relative to Density: `Xs` the row-xs role, `Sm` (default) the row-sm
/// role, `Md` the row-md role (exactly a one-line table row at every stop), `Lg` a roomy
/// row. The shared Spec owns their geometry.
pub type ListRowSize = list_row_spec::Size;

/// A ListRow's chrome: `List` (default) draws a divider under each row; `Nav`, for a
/// sidebar tree or navigation, has no divider and a rounded selected fill; `Group` is a
/// collection header with an eyebrow title, `Md` by default. The shared Spec owns all three.
pub type ListRowVariant = list_row_spec::Variant;

/// A row in a list: leading affordance, a title over an optional description, a trailing
/// rail and an action rail. Pressing the action never activates the row.
///
/// With [`ListRow::expanded`] or [`ListRow::on_toggle`] the row is a disclosure: pressing
/// it reports the next state, and a chevron at its end points down while expanded. A
/// `Group` header folds the rows under it that way, as "ORDERS API · 3 · + · ⌄".
#[derive(IntoElement)]
pub struct ListRow {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    size: Option<ListRowSize>,
    variant: ListRowVariant,
    selected: bool,
    disabled: bool,
    inert: bool,
    depth: usize,
    first: bool,
    count: Option<usize>,
    expanded: Option<bool>,
    leading_width: Option<Pixels>,
    on_toggle: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    action: Option<AnyElement>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ListRow {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            description: None,
            size: None,
            variant: ListRowVariant::List,
            selected: false,
            disabled: false,
            inert: false,
            depth: 0,
            first: false,
            count: None,
            expanded: None,
            leading_width: None,
            on_toggle: None,
            leading: None,
            trailing: None,
            action: None,
            on_click: None,
        }
    }

    /// The secondary line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The secondary line under the title; the same as [`ListRow::description`].
    pub fn subtitle(self, subtitle: impl Into<SharedString>) -> Self {
        self.description(subtitle)
    }

    /// Sets the size: `Xs`, `Sm` (default), `Md` (a table row, the `Group` default) or `Lg`.
    pub fn size(mut self, size: ListRowSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the chrome: `List` (default, a divider under each row), `Nav` (no divider,
    /// a rounded selected fill) for a sidebar tree or navigation, or `Group`, a
    /// collection header with an eyebrow title.
    pub fn variant(mut self, variant: ListRowVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Marks the row as the one the list is currently about.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The row cannot be activated: it keeps its place, half-strength.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The row is briefly locked, such as while its item is busy: no hover, press or
    /// selection, its action rail included, but drawn at full strength. Use `disabled`
    /// for a row that is unavailable.
    pub fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    /// The row leads its list: a `Group` header takes no space above it, as the web's
    /// `not-first:` header. Later groups stand off the rows above them by gap-lg, so set
    /// this on the first group when you place groups by hand.
    pub fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }

    /// A muted count at the row's end, such as how many items a `Group` holds.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Whether the rows this one heads are shown. Makes the row a disclosure with a
    /// chevron at its end; unset with an [`ListRow::on_toggle`], it reads as expanded.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Called with the next expanded state when the row, as a disclosure, is pressed.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// A fixed width for the leading rail, so titles align across rows whose leading
    /// tags differ (GET, PATCH, DELETE). A row without leading content keeps the rail.
    pub fn leading_width(mut self, width: Pixels) -> Self {
        self.leading_width = Some(width);
        self
    }

    /// Nesting level, from 0: each level indents the row by one inset, as in a tree.
    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// A control at the row's end that acts on its own: pressing it never activates the row.
    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.action = Some(element.into_any_element());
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

/// Hover group a `Group` row names, so its action rail brightens with the row.
const LIST_ROW_GROUP: &str = "list-row-group";

impl RenderOnce for ListRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let p = a.palette();
        let group = self.variant == ListRowVariant::Group;
        let size = self.size.unwrap_or(if group { ListRowSize::Md } else { ListRowSize::Sm });
        let slots = list_row_spec::resolve(list_row_spec::Props { size, variant: self.variant });
        let disclosure = self.expanded.is_some() || self.on_toggle.is_some();
        let open = self.expanded.unwrap_or(true);
        // The eyebrow's case, as the web's `uppercase`; its role and muted ink are the Spec's.
        let label: SharedString = if group { self.title.to_uppercase().into() } else { self.title.clone() };
        let title = slots
            .title
            .apply(div(), a)
            .block()
            .truncate()
            .when(self.selected, |title| title.font_weight(FontWeight::MEDIUM))
            .child(label);
        let mut copy = slots.text.apply(div(), a).flex_1().gap(px(2.)).child(title);
        if let Some(description) = self.description {
            copy = copy.child(slots.description.apply(div(), a).block().truncate().child(description));
        }

        let interactive = (self.on_click.is_some() || disclosure) && !self.disabled && !self.inert;
        let mut row = slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::ListItem)
            .aria_label(self.title)
            .min_w_0()
            .when(disclosure, |row| row.aria_expanded(open))
            .when(group, |row| row.group(LIST_ROW_GROUP))
            // The Spec's space above a later group; none when the row leads its list.
            .when_some(slots.root.resolve_space_before(a).filter(|_| !self.first), |row, space| row.mt(space))
            .when(self.selected, |row| row.bg(p.selected.gpui()))
            .when(self.disabled, |row| row.opacity(0.5));

        if self.depth > 0 {
            row = row.child(div().flex_none().w(a.spatial().inset_md() * self.depth as f32));
        }
        if disclosure {
            // At the start, before the title, as a tree's twisty: down while expanded,
            // toward the inline end when not, as the web's rotated chevron.
            let icon = if open { IconName::ChevronDown } else { IconName::ChevronRight };
            row = row.child(slots.indicator.apply(div(), a).flex_none().child(icon.render(a.spatial().icon_size_sm())));
        }
        if self.leading.is_some() || self.leading_width.is_some() {
            let rail = slots.leading.apply(div(), a).flex_none().when_some(self.leading_width, |rail, width| rail.w(width));
            row = row.child(rail.children(self.leading));
        }
        row = row.child(copy);
        if self.trailing.is_some() || self.count.is_some() {
            let count = self.count.map(|count| slots.count.apply(div(), a).flex_none().child(count.to_string()));
            row = row.child(slots.trailing.apply(div(), a).flex_none().children(count).children(self.trailing));
        }
        if let Some(action) = self.action {
            // The row arms its click on mouse down while bubbling; stopping it here keeps a
            // press on the action from ever reaching the row. A group header's actions stay
            // faint until the row is hovered, as the web's.
            row = row.child(
                slots
                    .action
                    .apply(div(), a)
                    .flex_none()
                    .when(group, |rail| rail.opacity(0.45).group_hover(LIST_ROW_GROUP, |style| style.opacity(1.)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(action),
            );
        }
        if interactive {
            let (selected, on_click, on_toggle) = (self.selected, self.on_click, self.on_toggle.filter(|_| disclosure));
            row = row
                .cursor_pointer()
                .when(!selected, |row| row.hover(|st| st.bg(p.hover.gpui())))
                .on_click(move |ev, win, cx| {
                    if let Some(toggle) = &on_toggle {
                        toggle(&!open, win, cx);
                    }
                    if let Some(cb) = &on_click {
                        cb(ev, win, cx);
                    }
                });
        }
        if self.inert {
            // A busy lock: a layer over the row takes the pointer, so neither the row nor its
            // action rail hovers or presses, and nothing fades.
            row = row.relative().child(div().absolute().inset_0().occlude());
        }
        row
    }
}

/// Two-column settings row pairing label/description on the left with a control on the right.
#[derive(IntoElement)]
pub struct SettingsRow {
    appearance: Appearance,
    label: SharedString,
    description: Option<SharedString>,
    control: Option<AnyElement>,
}

impl SettingsRow {
    pub fn new(appearance: &Appearance, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            label: label.into(),
            description: None,
            control: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn control(mut self, element: impl IntoElement) -> Self {
        self.control = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for SettingsRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut copy = div().flex_1().min_w_0().flex().flex_col().gap(px(2.));
        copy = copy.child(Text::new(a, self.label).role(TextRole::Body).medium(true));
        if let Some(desc) = self.description {
            copy = copy.child(Text::new(a, desc).role(TextRole::Caption).muted(true));
        }
        let mut row = div()
            .w_full()
            .min_w_0()
            .py(s.inset_sm())
            .border_b_1()
            .border_color(a.palette().border.gpui())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(s.gap_lg())
            .child(copy);
        if let Some(control) = self.control {
            row = row.child(div().flex_none().child(control));
        }
        row
    }
}

/// Dense tabular-nums telemetry readout row with label, value, and optional delta.
#[derive(IntoElement)]
pub struct TelemetryRow {
    appearance: Appearance,
    label: SharedString,
    value: SharedString,
    delta: Option<SharedString>,
    tone: Tone,
}

impl TelemetryRow {
    pub fn new(
        appearance: &Appearance,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            label: label.into(),
            value: value.into(),
            delta: None,
            tone: Tone::Neutral,
        }
    }

    pub fn delta(mut self, delta: impl Into<SharedString>, tone: Tone) -> Self {
        self.delta = Some(delta.into());
        self.tone = tone;
        self
    }
}

impl RenderOnce for TelemetryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let mut right = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .child(Text::new(a, self.value).role(TextRole::Code).medium(true));
        if let Some(delta) = self.delta {
            right = right.child(Pill::new(a, delta).tone(self.tone));
        }
        div()
            .w_full()
            .py(s.gap_sm())
            .border_b_1()
            .border_color(a.palette().border.gpui())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(s.gap_md())
            .child(Text::new(a, self.label).role(TextRole::Caption).muted(true))
            .child(right)
    }
}

/// Resource quota usage meter pairing label, used/limit readout, and semantic `Meter`.
#[derive(IntoElement)]
pub struct UsageMeter {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    used: f64,
    limit: f64,
    summary: Option<SharedString>,
}

impl UsageMeter {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        used: f64,
        limit: f64,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            used,
            limit,
            summary: None,
        }
    }

    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }
}

struct UsageReading {
    /// What the bar fills, from 0 to 100.
    filled: f64,
    /// What the readout says, which may pass 100%.
    summary: String,
    tone: Tone,
}

fn usage_reading(used: f64, limit: f64) -> UsageReading {
    if !used.is_finite() || !limit.is_finite() || limit <= 0.0 {
        return UsageReading { filled: 0.0, summary: "—".into(), tone: Tone::Neutral };
    }
    let percent = used / limit * 100.0;
    UsageReading {
        filled: percent.clamp(0.0, 100.0),
        summary: format!("{percent:.0}%"),
        tone: if percent >= 90.0 {
            Tone::Danger
        } else if percent >= 75.0 {
            Tone::Warning
        } else {
            Tone::Success
        },
    }
}

#[cfg(test)]
mod page_heading_tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{Bounds, Context, Render, TestAppContext};
    use std::{cell::RefCell, rc::Rc};

    /// Two headings 300px wide, one with a word of description and one with a
    /// long line, reporting their bounds.
    struct Host {
        appearance: Appearance,
        bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let bounds = self.bounds.clone();
            let long = "Every request this workspace received in the last day, newest first.";
            div()
                .w(px(300.))
                .flex()
                .flex_col()
                .on_children_prepainted(move |children, _, _| *bounds.borrow_mut() = children)
                .child(PageHeading::new(a, "Requests").description("Today"))
                .child(PageHeading::new(a, "Requests").description(long))
        }
    }

    /// A description longer than the heading wraps inside it, as the web's,
    /// instead of running on past the heading's edge on one line.
    #[gpui_kit::test]
    fn a_long_description_wraps_inside_the_heading(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let bounds = Rc::new(RefCell::new(Vec::new()));
        let spots = bounds.clone();
        let (_, cx) = cx.add_window_view(move |_, cx| Host {
            appearance: Appearance::initialize(cx, Scheme::Light),
            bounds: spots,
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let (short, long) = (bounds.borrow()[0], bounds.borrow()[1]);
        let line = cx.update(|_, cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            a.text_line_height(TextRole::Body)
        });
        assert_eq!(long.size.width, px(300.));
        assert!(long.size.height >= short.size.height + line, "{short:?} then {long:?}");
    }
}

#[cfg(test)]
mod usage_tests {
    use super::*;

    #[test]
    fn usage_past_the_limit_is_said_and_a_missing_limit_is_not_an_alarm() {
        let over = usage_reading(120.0, 100.0);
        assert_eq!((over.summary.as_str(), over.filled), ("120%", 100.0));
        assert!(matches!(over.tone, Tone::Danger));
        let none = usage_reading(5.0, 0.0);
        assert_eq!((none.summary.as_str(), none.filled), ("—", 0.0));
        assert!(matches!(none.tone, Tone::Neutral));
    }
}

#[cfg(test)]
mod status_value_tests {
    use super::*;

    #[test]
    fn a_reading_is_read_as_its_value_then_its_label() {
        assert_eq!(StatusBarItem::new("rows", "rows").value(1204.0).text().as_str(), "1,204 rows");
        let time = StatusBarItem::new("time", "").value(38.0).format(NumberTickerFormat::Duration);
        assert_eq!(time.text().as_str(), "38 ms");
        assert_eq!(StatusBarItem::new("conn", "Connected").text().as_str(), "Connected");
    }
}

impl RenderOnce for UsageMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let usage = usage_reading(self.used, self.limit);
        let summary = self.summary.unwrap_or_else(|| usage.summary.into());
        let summary_aria = summary.clone();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(Text::new(a, self.label.clone()).role(TextRole::Caption).medium(true))
                    .child(Text::new(a, summary).role(TextRole::Code).muted(true)),
            )
            .child(
                Meter::new(a, self.id, self.label, usage.filled)
                    .tone(usage.tone)
                    .label_hidden(true)
                    .value_hidden(true)
                    .format_value(move |_| summary_aria.clone()),
            )
    }
}

/// Workflow phase header summarizing stage title, status, and concise metric.
#[derive(IntoElement)]
pub struct PhaseSummary {
    appearance: Appearance,
    phase: SharedString,
    status: SharedString,
    tone: Tone,
    detail: Option<SharedString>,
}

impl PhaseSummary {
    pub fn new(
        appearance: &Appearance,
        phase: impl Into<SharedString>,
        status: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            phase: phase.into(),
            status: status.into(),
            tone: Tone::Info,
            detail: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

impl RenderOnce for PhaseSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(s.gap_sm())
            .child(Text::new(a, self.phase).role(TextRole::Heading).medium(true))
            .child(Pill::new(a, self.status).tone(self.tone));
        let mut body = div().w_full().flex().flex_col().gap(s.gap_sm()).child(header);
        if let Some(detail) = self.detail {
            body = body.child(Text::new(a, detail).role(TextRole::Caption).muted(true));
        }
        Card::new(a).child(body)
    }
}

/// Full-pane outcome screen for completion, failure, or blocked states.
#[derive(IntoElement)]
pub struct OutcomeScreen {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    summary: SharedString,
    tone: Tone,
    actions: crate::Children,
}

impl OutcomeScreen {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        summary: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: title.into(),
            summary: summary.into(),
            tone: Tone::Success,
            actions: crate::Children::new(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }
}

impl RenderOnce for OutcomeScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let icon = match self.tone {
            Tone::Success => IconName::Play,
            Tone::Danger => IconName::Plug,
            _ => IconName::Database,
        };
        let mut inner = div()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .aria_label(self.title.clone())
            .w_full()
            .p(s.inset_lg())
            .rounded(a.panel_radius())
            .border_1()
            .border_color(a.palette().border.gpui())
            .bg(a.palette().raised.gpui())
            .flex()
            .flex_col()
            .items_center()
            .gap(s.gap_md())
            .child(icon.render(s.icon_size_lg()))
            .child(Text::new(a, self.title).role(TextRole::Title).medium(true))
            .child(Text::new(a, self.summary).role(TextRole::Body).muted(true));

        if !self.actions.is_empty() {
            inner = inner.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(s.gap_sm())
                    .children(self.actions),
            );
        }
        inner
    }
}

/// Recoverable error boundary panel with diagnostic message and retry button.
#[derive(IntoElement)]
pub struct ErrorBoundary {
    appearance: Appearance,
    id: ElementId,
    title: SharedString,
    message: SharedString,
    on_retry: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ErrorBoundary {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        message: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            title: "Something went wrong".into(),
            message: message.into(),
            on_retry: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn on_retry(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ErrorBoundary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let c = feedback::colors(a, Tone::Danger);
        let mut box_el = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Alert)
            .aria_label(self.title.clone())
            .w_full()
            .p(s.inset_md())
            .rounded(a.panel_radius())
            .border_1()
            .border_color(c.border.gpui())
            .bg(c.surface.gpui())
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .child(
                a.text(TextRole::Heading)
                    .text_color(c.foreground.gpui())
                    .child(self.title),
            )
            .child(Text::new(a, self.message).role(TextRole::Code));

        if let Some(retry) = self.on_retry {
            box_el = box_el.child(
                Button::new(a, (self.id, "retry"), "Retry")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(move |ev, win, cx| retry(ev, win, cx)),
            );
        }
        box_el
    }
}

/// Framed action panel pairing heading, explanatory copy, and explicit action trigger(s).
///
/// Like Web `ActionPanel`: a raised Card whose heading is the title and
/// description, then the caller's content, then the actions aligned to the end.
#[derive(IntoElement)]
pub struct ActionPanel {
    appearance: Appearance,
    title: SharedString,
    description: SharedString,
    content: crate::Children,
    actions: crate::Children,
}

impl ActionPanel {
    pub fn new(
        appearance: &Appearance,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            description: description.into(),
            content: crate::Children::new(),
            actions: crate::Children::new(),
        }
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    /// The action triggers, in order, like Web `actions`.
    pub fn actions(mut self, elements: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions.extend(elements.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl ParentElement for ActionPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for ActionPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let spec = crate::specs::action_panel::resolve(crate::specs::action_panel::Props::default());
        let mut card = Card::new(a).raised(true).title(self.title);
        if !self.description.is_empty() {
            card = card.description(self.description);
        }
        if !self.content.is_empty() {
            card = card.child(spec.content.apply(div(), a).children(self.content));
        }
        if !self.actions.is_empty() {
            card = card.footer(spec.actions.apply(div(), a).children(self.actions));
        }
        card
    }
}
