use crate::base::{
    BadgeVariant, FieldSize, Heading, Meter, NumberTicker, NumberTickerFormat, SectionHeading, SectionHeadingSize,
    Tone, feedback,
    format_statistic_value, format_ticker_value, motion, parts::{Chevron, Turn}, spec_sizes::field_step, status_dot,
    status_mark,
};
use crate::{
    Appearance, ControlSize, IconName, TextRole, TypeRole as _, specs::list_row as list_row_spec,
    specs::node_badge as node_badge_spec, specs::page_heading as page_heading_spec, specs::pill as pill_spec, specs::usage_meter as usage_meter_spec,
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
    id: Option<ElementId>,
    size: FieldSize,
}

impl PageHeading {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            size: FieldSize::default(),
            context: None,
            title: title.into(),
            description: None,
            actions: crate::Children::new(),
        }
    }

    /// Names the heading: its title is announced as the page's level-1 heading, at `(id, "title")`,
    /// and one that changes while its page is open comes in, as the web's does.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The size of the title, the lines around it and the page's own controls, relative to
    /// Density. Defaults to `Md`. Set it before [`Self::action_with`], which builds at once.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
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

    /// Build commands at the heading's own size even inside a compact shell.
    pub fn action_with<E: IntoElement>(self, build: impl FnOnce(&Appearance) -> E) -> Self {
        let controls = self.appearance.form_controls().with_control_size(self.size.controls());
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        let p = a.palette();
        // The layout, the rule and the slots' roles and inks are the Spec's
        // (page-heading.spec.json), as the web's recipe extends it.
        let slots = page_heading_spec::resolve(page_heading_spec::Props {
            size: field_step!(page_heading_spec, self.size),
        });
        let title_id = self.id.map(|id| ElementId::from((id, "title")));
        let arrival = title_id
            .clone()
            .and_then(|id| motion::text_arrival(id, &self.title, a, window, cx));
        // The text slots are blocks, as the web's, so a long line wraps to the
        // slot's width instead of running on (`SpecSlot::apply_text`).
        let mut identity = slots.identity.apply(div(), a);
        if let Some(context) = self.context {
            identity = identity.child(slots.context.apply_text(div(), a).child(context));
        }
        // The title role's own weight and tracking, as the Base Heading sets it.
        let role = slots.title.resolve_role(a).unwrap_or(TextRole::Title);
        let title = Heading::new(a, self.title).level(1).role(role);
        identity = identity.child(
            div()
                .min_w_0()
                .when_some(arrival, |title, frame| title.relative().top(frame.offset).opacity(frame.opacity))
                .child(match title_id {
                    Some(id) => title.id(id),
                    None => title,
                }),
        );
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

/// A card's title with a line about it and its controls: a [`SectionHeading`] with no rule,
/// small by default, whose controls stand level with the title.
#[derive(IntoElement)]
pub struct CardHeading(SectionHeading);

impl CardHeading {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self(SectionHeading::new(appearance, title).rule(false).close().size(SectionHeadingSize::Sm))
    }

    /// Names the heading, whose title is then `(id, "title")` for assistive technology.
    pub fn id(self, id: impl Into<ElementId>) -> Self {
        Self(self.0.id(id))
    }

    pub fn description(self, description: impl Into<SharedString>) -> Self {
        Self(self.0.description(description))
    }

    /// The title's level in the outline, 1 to 6; 2 by default.
    pub fn level(self, level: u8) -> Self {
        Self(self.0.level(level))
    }

    /// The size of the title, the line about it and the space between them, relative to Density,
    /// or the Theme's `Display` role. Defaults to `Sm`.
    pub fn size(self, size: impl Into<SectionHeadingSize>) -> Self {
        Self(self.0.size(size))
    }

    pub fn trailing(self, element: impl IntoElement) -> Self {
        Self(self.0.action(element))
    }

    /// The card's controls, at the end of the title's line.
    pub fn actions<E: IntoElement>(self, actions: impl IntoIterator<Item = E>) -> Self {
        Self(self.0.actions(actions))
    }
}

impl RenderOnce for CardHeading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// How strongly a [`Pill`]'s tone is drawn, matching Web `variant`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PillVariant {
    /// Tone ink on a tinted surface.
    #[default]
    Tinted,
    /// Inverse text on the tone's fill.
    Filled,
    /// Tone ink and edge on the containing surface.
    Outline,
}

type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

/// A round-ended token, a filter that is on or a tag, with an optional way out.
#[derive(IntoElement)]
pub struct Pill {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    tone: Tone,
    variant: PillVariant,
    size: FieldSize,
    dismiss_label: SharedString,
    on_dismiss: Option<Dismiss>,
}

impl Pill {
    /// Its ID comes from the label. Give one with [`Pill::id`] when two pills say the same, or
    /// when what one says changes.
    pub fn new(appearance: &Appearance, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            appearance: appearance.clone(),
            id: SharedString::from(format!("pill-{label}")).into(),
            label,
            tone: Tone::Neutral,
            variant: PillVariant::default(),
            size: FieldSize::default(),
            dismiss_label: "Remove".into(),
            on_dismiss: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// How strongly the tone is drawn. Defaults to `Tinted`.
    pub fn variant(mut self, variant: PillVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The control height of its name, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The accessible name of the way out. Defaults to "Remove".
    pub fn dismiss_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dismiss_label = label.into();
        self
    }

    /// Shows a way out, at `(id, "dismiss")`, and calls this. Without it there is none.
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(dismiss));
        self
    }

    /// The `×` in the pill's own ink. Its target reaches past the glyph, within the pill.
    fn way_out(&self, dismiss: Dismiss, a: &Appearance, ink: gpui_kit::Hsla, height: Pixels) -> impl IntoElement + use<> {
        let glyph = match self.size {
            FieldSize::Xs | FieldSize::Sm => a.caption_glyph(),
            FieldSize::Md | FieldSize::Lg | FieldSize::Xl => a.body_glyph(),
        };
        let glyph = px(glyph.size);
        let side = (height - px(4.)).min(a.spatial().target_min()).max(glyph);
        let (hover, focus) = (ink.opacity(0.14), a.workspace_colors().focus.gpui());
        div()
            .id((self.id.clone(), "dismiss"))
            .test_support()
            .role(Role::Button)
            .aria_label(self.dismiss_label.clone())
            .tab_index(0)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .mx((glyph - side) / 2.)
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| motion::focus_ring(style, focus))
            .on_click(move |_, window, cx| dismiss(window, cx))
            .child(IconName::X.render(glyph))
    }
}

impl RenderOnce for Pill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's pill, as on the web at each size; what it says changing pops the box, as a
        // Badge's does.
        let slots = pill_spec::resolve(pill_spec::Props { size: field_step!(pill_spec, self.size) });
        let jump = motion::jump(a, (self.id.clone(), "pill").into(), feedback::label_key(&self.label), window, cx);
        let (ground, ink, edge) = feedback::toned(a, self.tone, match self.variant {
            PillVariant::Tinted => BadgeVariant::Tinted,
            PillVariant::Filled => BadgeVariant::Filled,
            PillVariant::Outline => BadgeVariant::Outline,
        });
        let height = slots.root.resolve_min_height(a).unwrap_or(a.spatial().control_height_md());
        let out = self.on_dismiss.clone().map(|dismiss| self.way_out(dismiss, a, ink, height));
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(if out.is_some() { Role::Group } else { Role::Label })
            .aria_label(self.label.clone())
            .flex_none()
            .whitespace_nowrap()
            .border_color(edge)
            .bg(ground)
            .text_color(ink)
            .when_some(jump, |pill, scale| feedback::swelled(pill, &slots.root, a, scale))
            .child(self.label)
            .children(out)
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
    size: FieldSize,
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
            size: FieldSize::default(),
        }
    }

    /// The size of the badge, its mark and its text, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::specs::node_badge::Labelled;
        let a = &self.appearance.for_app(cx);
        // The Spec's pill, mark and text, as on the web at each size.
        let slots = node_badge_spec::resolve(node_badge_spec::Props {
            size: field_step!(node_badge_spec, self.size),
            status: self.status,
            labelled: if self.show_status { Labelled::True } else { Labelled::False },
        });
        let (word, tone) = match self.status {
            NodeStatus::Online => ("online", Some(Tone::Success)),
            NodeStatus::Degraded => ("degraded", Some(Tone::Warning)),
            NodeStatus::Offline => ("offline", Some(Tone::Danger)),
            NodeStatus::Unknown => ("unknown", None),
        };
        // A reading fills its mark from its tone; no reading is the Spec's hollow ring.
        // One whose reading changes while it is watched pops, as a StatusIndicator's does.
        let mark = slots.dot.resolve_box(a).unwrap_or(px(8.));
        let pop = motion::changed_scale(a, ElementId::from((self.id.clone(), "mark")), self.status as u64, window, cx);
        let dot = match tone {
            Some(tone) => status_mark(a, tone, mark, pop),
            None => slots.dot.apply(div(), a).size(mark * pop).m(-mark * ((pop - 1.) / 2.)),
        };
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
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
            StatusBarSize::Xl => ControlSize::Lg,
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
/// row and `Xl` a roomier one with its title in the body role. The shared Spec owns their geometry.
pub type ListRowSize = list_row_spec::Size;

/// A ListRow's chrome: `List` (default) draws a divider under each row; `Nav`, for a
/// sidebar tree or navigation, has no divider and a rounded selected fill; `Group` is a
/// collection header with an eyebrow title, `Sm` like every row, so the gap-lg above a
/// later group alone sets the rhythm. The shared Spec owns all three.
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
    size: ListRowSize,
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
            size: ListRowSize::Sm,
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

    /// Sets the size: `Xs`, `Sm` (default, a `Group` header's too), `Md` (a table row), `Lg` or `Xl`.
    pub fn size(mut self, size: ListRowSize) -> Self {
        self.size = size;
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
        let slots = list_row_spec::resolve(list_row_spec::Props { size: self.size, variant: self.variant });
        let disclosure = self.expanded.is_some() || self.on_toggle.is_some();
        let open = self.expanded.unwrap_or(true);
        let chevron =
            disclosure.then(|| Chevron::new(a, (self.id.clone(), "chevron"), open, Turn::Quarter, a.spatial().icon_size_sm()));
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
        // At the start, before the title, as a tree's twisty: down while expanded, toward the
        // inline end when not.
        row = row.children(chevron.map(|chevron| slots.indicator.apply(div(), a).flex_none().child(chevron)));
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

/// A part of what a [`UsageMeter`] counts, such as input and output tokens.
#[derive(Clone)]
pub struct UsageSegment {
    pub label: SharedString,
    /// The amount, in the meter's unit.
    pub value: f64,
}

impl UsageSegment {
    pub fn new(label: impl Into<SharedString>, value: f64) -> Self {
        Self { label: label.into(), value }
    }
}

/// How much of a limit is used, as the web's UsageMeter: a [`Meter`] with the amounts above it,
/// toned as it passes the thresholds, and an optional breakdown under it.
#[derive(IntoElement)]
pub struct UsageMeter {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    used: f64,
    limit: f64,
    unit: Option<SharedString>,
    summary: Option<SharedString>,
    segments: Vec<UsageSegment>,
    thresholds: (f64, f64),
    format: Rc<dyn Fn(f64) -> SharedString>,
    size: FieldSize,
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
            unit: None,
            summary: None,
            segments: Vec::new(),
            thresholds: (0.75, 0.9),
            format: Rc::new(format_statistic_value),
            size: FieldSize::default(),
        }
    }

    /// The unit of the amounts, e.g. "tokens": the reading says both of them, "64 / 128 tokens",
    /// instead of the share used.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Says the reading in the application's own words.
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// Breaks what is used down under the bar.
    pub fn segments(mut self, segments: impl IntoIterator<Item = UsageSegment>) -> Self {
        self.segments = segments.into_iter().collect();
        self
    }

    /// The shares of the limit where the bar turns to the warning and the danger tones.
    /// Defaults to 0.75 and 0.9.
    pub fn thresholds(mut self, warning: f64, danger: f64) -> Self {
        self.thresholds = (warning, danger);
        self
    }

    /// Writes an amount. The default groups its digits.
    pub fn format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The size of the bar, its text and the breakdown together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }
}

struct UsageReading {
    /// What the bar fills, from 0 to 100.
    filled: f64,
    /// The share used, which may pass 100%.
    share: String,
    tone: Tone,
}

fn usage_reading(used: f64, limit: f64, (warning, danger): (f64, f64)) -> UsageReading {
    if !used.is_finite() || !limit.is_finite() || limit <= 0.0 {
        return UsageReading { filled: 0.0, share: "—".into(), tone: Tone::Neutral };
    }
    let share = used / limit;
    UsageReading {
        filled: (share * 100.0).clamp(0.0, 100.0),
        share: format!("{:.0}%", share * 100.0),
        tone: if share >= danger {
            Tone::Danger
        } else if share >= warning {
            Tone::Warning
        } else {
            Tone::Neutral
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
        let over = usage_reading(120.0, 100.0, (0.75, 0.9));
        assert_eq!((over.share.as_str(), over.filled), ("120%", 100.0));
        assert!(matches!(over.tone, Tone::Danger));
        let none = usage_reading(5.0, 0.0, (0.75, 0.9));
        assert_eq!((none.share.as_str(), none.filled), ("—", 0.0));
        assert!(matches!(none.tone, Tone::Neutral));
    }

    /// The tones of the web's `usageTone`.
    #[test]
    fn the_bar_turns_at_the_thresholds_and_is_ink_before_them() {
        let tone = |used, thresholds| usage_reading(used, 100.0, thresholds).tone;
        let tones = [74.0, 75.0, 90.0].map(|used| tone(used, (0.75, 0.9)));
        assert_eq!(tones, [Tone::Neutral, Tone::Warning, Tone::Danger]);
        assert_eq!(tone(60.0, (0.5, 0.95)), Tone::Warning);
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
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's spacing and breakdown, as on the web at each size; the Meter draws the rest.
        let slots = usage_meter_spec::resolve(usage_meter_spec::Props { size: field_step!(usage_meter_spec, self.size) });
        let usage = usage_reading(self.used, self.limit, self.thresholds);
        let amount = |value: f64| (self.format)(value);
        let unit = self.unit.clone().unwrap_or_default();
        let summary: SharedString = self.summary.clone().unwrap_or_else(|| match &self.unit {
            Some(unit) => format!("{} / {} {unit}", amount(self.used), amount(self.limit)).into(),
            None => usage.share.into(),
        });
        let parts = self.segments.len();
        let breakdown = (parts > 0).then(|| {
            div()
                .id((self.id.clone(), "breakdown"))
                .role(Role::List)
                .aria_label(format!("{} breakdown", self.label))
                .flex()
                .flex_col()
                .gap(slots.segments.resolve_gap(a).unwrap_or_default())
                .children(self.segments.iter().enumerate().map(|(index, segment)| {
                    let said = format!("{} {unit}", amount(segment.value));
                    slots
                        .segment
                        .apply(div(), a)
                        .id((self.id.clone(), format!("part-{index}")))
                        .role(Role::ListItem)
                        .aria_position_in_set(index + 1)
                        .aria_size_of_set(parts)
                        .flex_row()
                        .child(div().min_w_0().child(segment.label.clone()))
                        .child(slots.amount.apply_text(div(), a).flex_none().child(said.trim_end().to_owned()))
                }))
        });
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(slots.root.resolve_gap(a).unwrap_or_default())
            .child(
                Meter::new(a, self.id.clone(), self.label.clone(), usage.filled)
                    .tone(usage.tone)
                    .size(self.size)
                    .format_value(move |_| summary.clone()),
            )
            .children(breakdown)
    }
}
