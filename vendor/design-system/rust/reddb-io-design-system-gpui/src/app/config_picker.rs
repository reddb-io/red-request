//! A quiet trigger that reads the choice made, over a panel to search and choose in, as the web's
//! `ConfigPicker`: what a choice leads to opens beside it, and so does the usage under them.
use crate::base::motion::{self, ArrivalFrame, focus_ring};
use crate::base::overlays::overlay;
use crate::base::parts::{Block, Chevron, Turn};
use crate::base::spec_sizes::field_step;
use crate::base::{Badge, BadgeSize, BadgeVariant, FieldSize, Input, RadialProgress, Tone, Tooltip, layer};
use crate::specs::{SpecSlot, config_picker as spec};
use crate::{Appearance, IconName, Plane, SeriesRole};
use gpui_kit::component::input::{Enter, Escape, IndentInline, InputEvent, InputState, MoveDown, MoveLeft, MoveRight, MoveUp};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Bounds, Context, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, PathBuilder, Pixels, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, Subscription, TestSupportExt as _, Window,
    accesskit::Toggled,
    base::{Align, ElementExt as _, LayoutDirection, Placement, Positioner},
    canvas, deferred, div, point, px,
};
use std::rc::Rc;

/// The ink of a choice's leading glyph, as the web's `ConfigPickerAccent`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigPickerAccent {
    Primary,
    Series(SeriesRole),
    Muted,
}

impl Default for ConfigPickerAccent {
    fn default() -> Self {
        Self::Series(SeriesRole::One)
    }
}

impl ConfigPickerAccent {
    fn ink(self, a: &Appearance) -> Hsla {
        match self {
            Self::Primary => a.palette().primary.gpui(),
            Self::Series(role) => a.series_color(role).gpui(),
            Self::Muted => a.palette().muted.gpui(),
        }
    }
}

/// One choice inside what a choice opens beside it.
#[derive(Clone, Debug)]
pub struct ConfigPickerSubOption {
    pub id: SharedString,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub badge: Option<SharedString>,
    info: Option<SharedString>,
    disabled: bool,
    keywords: Vec<SharedString>,
}

impl ConfigPickerSubOption {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            badge: None,
            info: None,
            disabled: false,
            keywords: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// More about the choice, which the search reads.
    pub fn info(mut self, info: impl Into<SharedString>) -> Self {
        self.info = Some(info.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Other words the search finds it by.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    fn has(&self, query: &str) -> bool {
        let said = [Some(&self.label), self.description.as_ref(), self.badge.as_ref(), self.info.as_ref()];
        says(said.into_iter().flatten().chain(&self.keywords), query)
    }
}

/// One choice of a ConfigPicker, which may lead to more beside it.
#[derive(Clone, Debug)]
pub struct ConfigPickerItem {
    pub id: SharedString,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub badge: Option<SharedString>,
    pub icon: Option<IconName>,
    pub icon_text: Option<SharedString>,
    pub sub_heading: Option<SharedString>,
    pub sub_options: Vec<ConfigPickerSubOption>,
    group: Option<SharedString>,
    info: Option<SharedString>,
    accent: ConfigPickerAccent,
    disabled: bool,
    keywords: Vec<SharedString>,
    sub_info: Option<SharedString>,
    sub_value: Option<SharedString>,
}

impl ConfigPickerItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            badge: None,
            icon: None,
            icon_text: None,
            sub_heading: None,
            sub_options: Vec::new(),
            group: None,
            info: None,
            accent: ConfigPickerAccent::default(),
            disabled: false,
            keywords: Vec::new(),
            sub_info: None,
            sub_value: None,
        }
    }

    /// The heading it stands under with the neighbours that share it.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// More about the choice, behind a small `i` that says it under the pointer.
    pub fn info(mut self, info: impl Into<SharedString>) -> Self {
        self.info = Some(info.into());
        self
    }

    /// A glyph before the name, in the place of `icon_text`.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Initials or a short symbol before the name, where there is no glyph to give.
    pub fn icon_text(mut self, icon_text: impl Into<SharedString>) -> Self {
        self.icon_text = Some(icon_text.into());
        self
    }

    /// The ink of `icon` and `icon_text`. The first series by default.
    pub fn accent(mut self, accent: ConfigPickerAccent) -> Self {
        self.accent = accent;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Other words the search finds it by.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// What it leads to, in a panel of its own beside it.
    pub fn sub_options(mut self, heading: impl Into<SharedString>, options: Vec<ConfigPickerSubOption>) -> Self {
        self.sub_heading = Some(heading.into());
        self.sub_options = options;
        self
    }

    /// More about `sub_options`, behind a small `i` beside their heading.
    pub fn sub_info(mut self, info: impl Into<SharedString>) -> Self {
        self.sub_info = Some(info.into());
        self
    }

    /// The one of `sub_options` it takes while it is not the choice made.
    pub fn sub_value(mut self, id: impl Into<SharedString>) -> Self {
        self.sub_value = Some(id.into());
        self
    }

    fn has(&self, query: &str) -> bool {
        let said = [
            Some(&self.label),
            self.group.as_ref(),
            self.detail.as_ref(),
            self.badge.as_ref(),
            self.info.as_ref(),
            self.sub_heading.as_ref(),
        ];
        says(said.into_iter().flatten().chain(&self.keywords), query)
    }
}

fn says<'a>(mut words: impl Iterator<Item = &'a SharedString>, query: &str) -> bool {
    words.any(|word| word.to_lowercase().contains(query))
}

/// How much of one limit is used, as text and as a ring.
#[derive(Clone, Debug)]
pub struct ConfigPickerMetric {
    pub label: SharedString,
    pub subtitle: Option<SharedString>,
    pub value_text: SharedString,
    pub percent: f32,
    pub tone: Tone,
}

impl ConfigPickerMetric {
    /// `percent` goes from 0 to 100. The ring is in the success tone.
    pub fn new(label: impl Into<SharedString>, value_text: impl Into<SharedString>, percent: f32) -> Self {
        Self { label: label.into(), subtitle: None, value_text: value_text.into(), percent, tone: Tone::Success }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// The limits that go under one heading.
#[derive(Clone, Debug)]
pub struct ConfigPickerMetricGroup {
    pub heading: SharedString,
    pub metrics: Vec<ConfigPickerMetric>,
}

/// The row under the choices that opens their usage beside it.
#[derive(Clone, Debug)]
pub struct ConfigPickerFooterPanel {
    pub label: SharedString,
    pub heading: Option<SharedString>,
    pub groups: Vec<ConfigPickerMetricGroup>,
}

/// A choice the search left, and what it leads to.
struct Found {
    item: ConfigPickerItem,
    subs: Vec<ConfigPickerSubOption>,
    /// The search found these and not the choice itself.
    narrowed: bool,
}

impl Found {
    /// What choosing the row alone chooses beside it: the first one the search found.
    fn first(&self) -> Option<&ConfigPickerSubOption> {
        self.subs.first().filter(|_| self.narrowed)
    }
}

/// The web's `filterConfigPickerItems`.
fn search(items: &[ConfigPickerItem], query: &str) -> Vec<Found> {
    let query = query.trim().to_lowercase();
    let whole = |item: &ConfigPickerItem| Found { item: item.clone(), subs: item.sub_options.clone(), narrowed: false };
    let found = items.iter().filter_map(|item| {
        if query.is_empty() || item.has(&query) {
            return Some(whole(item));
        }
        let subs: Vec<_> = item.sub_options.iter().filter(|sub| sub.has(&query)).cloned().collect();
        (!subs.is_empty()).then(|| Found { item: item.clone(), subs, narrowed: true })
    });
    found.collect()
}

type Selected = Rc<dyn Fn(SharedString, Option<SharedString>, &mut Window, &mut App)>;
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type SetOpen = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Commit = Rc<dyn Fn(&ConfigPickerItem, Option<&ConfigPickerSubOption>, &mut Window, &mut App)>;
type Press = Rc<dyn Fn(Key, &mut Window, &mut App) -> bool>;

/// Compact trigger over a searchable panel of choices, such as a model and how hard it thinks.
#[derive(IntoElement)]
pub struct ConfigPicker {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    placeholder: SharedString,
    heading: Option<SharedString>,
    items: Vec<ConfigPickerItem>,
    value: Option<SharedString>,
    sub_value: Option<SharedString>,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    searchable: bool,
    search_placeholder: SharedString,
    empty_message: SharedString,
    side: Placement,
    size: FieldSize,
    footer_panel: Option<ConfigPickerFooterPanel>,
    on_open_change: Option<OpenChange>,
    on_select: Option<Selected>,
}

impl ConfigPicker {
    /// The trigger and the panel take the IDs `(id, "trigger")` and `(id, "panel")`, each choice
    /// `(id, "item-…")` and what opens beside them `(id, "beside")`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: Vec<ConfigPickerItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            placeholder: "Select…".into(),
            heading: None,
            items,
            value: None,
            sub_value: None,
            open: None,
            default_open: false,
            disabled: false,
            searchable: true,
            search_placeholder: "Search…".into(),
            empty_message: "No matching options".into(),
            side: Placement::Bottom,
            size: FieldSize::default(),
            footer_panel: None,
            on_open_change: None,
            on_select: None,
        }
    }

    /// The trigger's reading while nothing is chosen. Defaults to "Select…".
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn heading(mut self, heading: impl Into<SharedString>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn sub_value(mut self, sub_value: impl Into<SharedString>) -> Self {
        self.sub_value = Some(sub_value.into());
        self
    }

    /// Whether the panel is open, for the caller to hold. Without it the picker holds its own.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Starts open, while the picker holds its own state.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Keeps the trigger from opening the panel.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the search over the choices. `true` by default.
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// What the search reads while it is empty. Defaults to "Search…".
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// What stands in the place of the choices when the search finds none. Defaults to
    /// "No matching options".
    pub fn empty_message(mut self, message: impl Into<SharedString>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// The side it opens to, `Top` over a composer. `Bottom` by default; without the room it
    /// opens to the other.
    pub fn side(mut self, side: Placement) -> Self {
        self.side = side;
        self
    }

    /// The size of the trigger and of what it opens, relative to Density. The trigger is one step
    /// quieter, as a header's Button. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn footer_panel(mut self, panel: ConfigPickerFooterPanel) -> Self {
        self.footer_panel = Some(panel);
        self
    }

    /// Reports the panel opening and closing. Store the value when you hold `open`.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// The choice inside `item` that counts for it now: the one made, or the one it keeps.
    fn inside<'a>(&'a self, item: &'a ConfigPickerItem) -> Option<&'a SharedString> {
        let own = item.sub_value.as_ref();
        if self.value.as_ref() == Some(&item.id) { self.sub_value.as_ref().or(own) } else { own }
    }

    /// What stands beside a choice's name: the web's `resolveConfigPickerDetail`.
    fn detail(&self, item: &ConfigPickerItem) -> Option<SharedString> {
        let inside = self.inside(item).and_then(|id| item.sub_options.iter().find(|sub| sub.id == *id));
        inside.map(|sub| sub.label.clone()).or_else(|| item.detail.clone())
    }

    fn part(&self, name: impl Into<SharedString>) -> ElementId {
        (self.id.clone(), name.into()).into()
    }
}

/// The widths and heights the web sets by hand at each size, in pixels.
struct Room {
    panel: [f32; 2],
    list: f32,
    choices: f32,
    metrics: f32,
}

fn room(size: FieldSize) -> Room {
    let (panel, list, choices, metrics) = match size {
        FieldSize::Xs => ([224., 288.], 224., 176., 224.),
        FieldSize::Sm => ([256., 320.], 256., 192., 256.),
        FieldSize::Md => ([320., 384.], 288., 224., 288.),
        FieldSize::Lg => ([384., 448.], 320., 256., 320.),
        FieldSize::Xl => ([448., 544.], 384., 288., 384.),
    };
    Room { panel, list, choices, metrics }
}

/// What the picker keeps from one opening to the next.
struct Held {
    open: bool,
    trigger: FocusHandle,
    place: Option<Bounds<Pixels>>,
}

/// Where the arrows and the pointer are.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Spot {
    Row(usize),
    /// On a choice inside what a row leads to.
    Inside(usize, usize),
    /// On the usage under the choices.
    Usage,
}

impl Spot {
    /// The row that is lit, and leads to what is beside the panel.
    fn row(self) -> Option<usize> {
        match self {
            Self::Row(row) | Self::Inside(row, _) => Some(row),
            Self::Usage => None,
        }
    }
}

/// One opening. The next one starts from the choice made, with nothing searched.
struct Opening {
    query: Entity<InputState>,
    surface: FocusHandle,
    scroll: ScrollHandle,
    /// What the arrows and the pointer are on.
    at: Spot,
    panel: Option<Bounds<Pixels>>,
    beside: Option<Bounds<Pixels>>,
    _typed: Subscription,
}

impl Opening {
    fn new(made: usize, searchable: bool, placeholder: SharedString, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let surface = cx.focus_handle();
        let typed = cx.subscribe_in(&query, window, |opening, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                opening.at = Spot::Row(0);
                cx.notify();
            }
        });
        let (field, panel) = (query.downgrade(), surface.clone());
        window.defer(cx, move |window, cx| match field.upgrade().filter(|_| searchable) {
            Some(field) => field.update(cx, |field, cx| field.focus(window, cx)),
            None => panel.focus(window, cx),
        });
        Self {
            query,
            surface,
            scroll: ScrollHandle::new(),
            at: Spot::Row(made),
            panel: None,
            beside: None,
            _typed: typed,
        }
    }
}

/// Moves the arrows and the pointer to `spot`.
fn point_at(opening: &Entity<Opening>, spot: Spot, cx: &mut App) {
    if opening.read(cx).at != spot {
        opening.update(cx, |opening, cx| {
            opening.at = spot;
            cx.notify();
        });
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Key {
    Up,
    Down,
    /// Into what the row leads to.
    In,
    /// Back to the row.
    Out,
    Take,
    Leave,
}

impl Key {
    fn named(key: &str) -> Option<Self> {
        Some(match key {
            "up" => Self::Up,
            "down" => Self::Down,
            "right" => Self::In,
            "left" => Self::Out,
            "enter" => Self::Take,
            "escape" | "tab" => Self::Leave,
            _ => return None,
        })
    }
}

fn turn(at: usize, stops: usize, key: Key) -> usize {
    match key {
        Key::Down => (at + 1) % stops,
        _ => at.checked_sub(1).unwrap_or(stops - 1),
    }
}

fn arrived<E: Styled>(el: E, frame: Option<ArrivalFrame>) -> E {
    match frame {
        Some(frame) => el.relative().top(frame.offset).opacity(frame.opacity),
        None => el,
    }
}

/// The web's dial, an arc open at its foot and a needle, drawn on a square of 16.
fn gauge(side: Pixels, ink: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let unit = bounds.size.width / 16.;
            let at = |x: f32, y: f32| point(bounds.left() + unit * x, bounds.top() + unit * y);
            let mut path = PathBuilder::stroke(unit * 1.5);
            path.move_to(at(2.5, 11.5));
            path.arc_to(point(unit * 6.5, unit * 6.5), px(0.), true, true, at(13.5, 11.5));
            path.move_to(at(8., 9.));
            path.line_to(at(10.5, 6.));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .flex_none()
    .size(side)
}

/// What the parts of one opening are drawn with.
struct Drawing<'a> {
    a: &'a Appearance,
    slots: &'a spec::Slots,
    badge: BadgeSize,
    /// The check on the choice made.
    check: Pixels,
}

impl<'a> Drawing<'a> {
    fn new(a: &'a Appearance, slots: &'a spec::Slots, size: FieldSize) -> Self {
        let large = a.spatial().icon_size_md();
        let (badge, check) = match size {
            FieldSize::Xs => (BadgeSize::ThreeXs, px(a.caption_glyph().size)),
            FieldSize::Sm | FieldSize::Md => (BadgeSize::TwoXs, px(a.caption_glyph().size)),
            FieldSize::Lg => (BadgeSize::Xs, large),
            FieldSize::Xl => (BadgeSize::Sm, large),
        };
        Self { a, slots, badge, check }
    }

    /// A row the arrows and the pointer light, as the web's `quietControl`.
    fn row(&self, slot: &SpecSlot, id: ElementId, name: SharedString, (lit, on, disabled): (bool, bool, bool)) -> Block {
        let p = self.a.palette();
        let hover = p.hover.gpui();
        slot.apply(div(), self.a)
            .id(id)
            .test_support()
            .role(Role::MenuItem)
            .aria_label(name)
            .when(on, |row| row.aria_toggled(Toggled::True))
            .flex_none()
            .map(|row| if lit { row.bg(p.selected.gpui()) } else { row.hover(move |style| style.bg(hover)) })
            .map(|row| if disabled { row.opacity(0.5).cursor_default() } else { row.cursor_pointer() })
    }

    fn badge(&self, id: ElementId, text: SharedString) -> Badge {
        Badge::new(self.a, id, text).variant(BadgeVariant::Tinted).size(self.badge)
    }

    /// The small `i` that says more under the pointer.
    fn more(&self, id: ElementId, text: SharedString) -> Tooltip {
        Tooltip::new(self.a, id, text.clone(), text).child(square(&self.slots.item_info, self.a).child("i"))
    }

    /// The end of a row: the check of the choice made, or that it leads somewhere.
    fn end(&self, on: bool, leads: bool) -> gpui_kit::Div {
        let end = self.slots.item_trailing.apply(div(), self.a);
        if on {
            end.text_color(self.a.palette().ink.gpui()).child(IconName::check(self.check))
        } else {
            end.when(leads, |end| end.child("›"))
        }
    }

    fn heading(&self, text: SharedString, more: Option<Tooltip>) -> gpui_kit::Div {
        let words = self.slots.heading.apply_text(div(), self.a).min_w_0().child(text);
        self.slots.heading_row.apply(div(), self.a).flex_none().child(words).children(more)
    }
}

/// A choice's glyph, or what stands in for one, in its accent.
fn mark(item: &ConfigPickerItem, slot: &SpecSlot, glyph: Pixels, a: &Appearance) -> Option<gpui_kit::Div> {
    let face = match (item.icon, &item.icon_text) {
        (Some(icon), _) => icon.render(glyph).into_any_element(),
        (None, Some(text)) => text.clone().into_any_element(),
        (None, None) => return None,
    };
    Some(square(slot, a).text_color(item.accent.ink(a)).child(face))
}

/// A slot with a `box`, as a square that keeps its size.
fn square(slot: &SpecSlot, a: &Appearance) -> gpui_kit::Div {
    let side = slot.resolve_box(a).unwrap_or(a.spatial().icon_size_md());
    slot.apply(div(), a).flex_none().size(side)
}

impl RenderOnce for ConfigPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's heights, insets, type and inks, as on the web at each size.
        let slots = &spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let starts = self.default_open;
        let held = window.use_keyed_state(self.part("held"), cx, |_, cx| Held {
            open: starts,
            trigger: cx.focus_handle(),
            place: None,
        });
        let open = self.open.unwrap_or(held.read(cx).open);
        let set: SetOpen = {
            let (held, change, own) = (held.clone(), self.on_open_change.clone(), self.open.is_none());
            Rc::new(move |open, window, cx| {
                if own {
                    held.update(cx, |held, cx| {
                        held.open = open;
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(&open, window, cx);
                }
                window.refresh();
            })
        };
        let trigger = self.trigger(a, slots, &held, open, set.clone(), window, cx);
        let place = held.read(cx).place.filter(|_| open);
        let focus = held.read(cx).trigger.clone();
        let panels = place.map(|place| self.panels(a, slots, place, focus, set, window, cx)).unwrap_or_default();
        div().id(self.id.clone()).test_support().relative().flex_none().max_w_full().child(trigger).children(panels)
    }
}

impl ConfigPicker {
    #[allow(clippy::too_many_arguments)]
    fn trigger(
        &self,
        a: &Appearance,
        slots: &spec::Slots,
        held: &Entity<Held>,
        open: bool,
        set: SetOpen,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let (p, s) = (a.palette(), a.spatial());
        let chosen = self.value.as_ref().and_then(|value| self.items.iter().find(|item| item.id == *value));
        let said = chosen.filter(|item| item.icon.is_none()).and_then(|item| item.icon_text.as_ref());
        let reading = chosen.map_or_else(|| self.placeholder.clone(), |item| item.label.clone());
        let detail = chosen.and_then(|item| self.detail(item));
        let name = [Some(&self.label), said, Some(&reading), detail.as_ref()];
        let name = name.into_iter().flatten().map(|part| part.as_str()).collect::<Vec<_>>().join(" ");
        // A choice that takes another's place comes in as a new row does.
        let words = motion::text_arrival(self.part("reading"), &reading, a, window, cx);
        let aside = motion::text_arrival(self.part("detail"), detail.as_deref().unwrap_or_default(), a, window, cx);
        let floor = slots.trigger.resolve_min_height(a).unwrap_or(s.control_height_sm());
        // The pointer's floor, except at `Xs`, a painted size for a line of text.
        let floor = if self.size == FieldSize::Xs { floor } else { floor.max(s.target_min()) };
        let glyph = if matches!(self.size, FieldSize::Lg | FieldSize::Xl) { a.label_glyph() } else { a.caption_glyph() };
        let icon = chosen.and_then(|item| mark(item, &slots.icon_slot, px(glyph.size), a));
        let (hover, selected, ring) = (p.hover.gpui(), p.selected.gpui(), a.workspace_colors().focus.gpui());
        let tactile = a.motion_spec().press_scale < 0.999;
        let (focus, held) = (held.read(cx).trigger.clone(), held.clone());
        let stop = !self.disabled;
        slots
            .trigger
            .apply(div(), a)
            .id(self.part("trigger"))
            .test_support()
            .role(Role::Button)
            .aria_label(name)
            .aria_expanded(open)
            .track_focus(&focus.tab_index(0).tab_stop(stop))
            .flex_none()
            .max_w_full()
            .min_h(floor)
            .map(|trigger| if open { trigger.bg(selected) } else { trigger.hover(move |style| style.bg(hover)) })
            .focus_visible(move |style| focus_ring(style, ring))
            .when(self.disabled, |trigger| trigger.opacity(0.5))
            .when(!self.disabled, |trigger| {
                trigger
                    .cursor_pointer()
                    .when(tactile, |trigger| trigger.active(|style| style.top(px(1.))))
                    .on_click(move |_, window, cx| set(!open, window, cx))
            })
            .on_prepaint(move |bounds, _, cx| {
                if held.read(cx).place != Some(bounds) {
                    held.update(cx, |held, cx| {
                        held.place = Some(bounds);
                        cx.notify();
                    });
                }
            })
            .children(icon)
            .child(arrived(div().min_w_0().truncate(), words).id(self.part("reading")).test_support().child(reading))
            .children(detail.map(|detail| {
                let beside = arrived(slots.trigger_detail.apply_text(div(), a).min_w_0().truncate(), aside);
                beside.id(self.part("detail")).test_support().child(detail)
            }))
            .child(
                div()
                    .flex_none()
                    .text_color(p.muted.gpui())
                    .child(Chevron::new(a, self.part("chevron"), open, Turn::Half, px(glyph.size))),
            )
    }

    /// The panel under the trigger and, beside it, what the row the arrows are on leads to.
    #[allow(clippy::too_many_arguments)]
    fn panels(
        &self,
        a: &Appearance,
        slots: &spec::Slots,
        place: Bounds<Pixels>,
        trigger: FocusHandle,
        set: SetOpen,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let made = self.items.iter().position(|item| self.value.as_ref() == Some(&item.id)).unwrap_or(0);
        let (searchable, placeholder) = (self.searchable, self.search_placeholder.clone());
        let opening = window.use_keyed_state(self.part("opening"), cx, |window, cx| {
            Opening::new(made, searchable, placeholder, window, cx)
        });
        let now = opening.read(cx);
        let (spot, at) = (now.at, now.panel);
        let (query, surface, scroll) = (now.query.clone(), now.surface.clone(), now.scroll.clone());
        let found: Rc<[Found]> = search(&self.items, &query.read(cx).value()).into();
        let usage = self.footer_panel.as_ref().filter(|_| spot == Spot::Usage);
        let leads = spot.row().and_then(|row| found.get(row)).filter(|row| !row.subs.is_empty());
        let leave: Rc<dyn Fn(&mut Window, &mut App)> = {
            let (set, trigger) = (set.clone(), trigger.clone());
            Rc::new(move |window, cx| {
                set(false, window, cx);
                trigger.focus(window, cx);
            })
        };
        let commit = self.commit(leave.clone());
        let draw = Drawing::new(a, slots, self.size);
        let room = room(self.size);
        let view = window.viewport_size();
        let margin = px(8.);
        let widest = (view.width - margin * 2.).max(px(1.));

        // Where each row stands in the list, between the headings of its groups.
        let mut stands = Vec::with_capacity(found.len());
        let mut list = div()
            .id(self.part("list"))
            .test_support()
            .role(Role::Menu)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .gap(px(2.))
            .max_h(px(room.list))
            .overflow_y_scroll()
            .track_scroll(&scroll);
        let (mut drawn, mut group) = (0, None);
        for (index, row) in found.iter().enumerate() {
            if row.item.group.is_some() && row.item.group != group {
                let name = SharedString::from(row.item.group.clone().unwrap_or_default().to_uppercase());
                list = list.child(slots.group_heading.apply_text(div(), a).flex_none().pb(px(2.)).child(name));
                drawn += 1;
            }
            group = row.item.group.clone();
            stands.push(drawn);
            drawn += 1;
            list = list.child(self.choice(&draw, row, index, spot.row() == Some(index), &opening, commit.clone()));
        }
        if found.is_empty() {
            let empty = slots.empty.apply_text(div(), a).id(self.part("empty")).test_support();
            list = list.child(empty.role(Role::Status).aria_label(self.empty_message.clone()).child(self.empty_message.clone()));
        }

        let press = presses(found.clone(), stands, self.footer_panel.is_some(), &opening, self.starts(&found), commit.clone(), leave);
        let beside = usage.is_some() || leads.is_some();
        let search = searchable.then(|| {
            let field = Input::new(a, self.part("search"), &query, format!("Search {}", self.label)).size(self.size.header());
            slots.search_wrap.apply(div(), a).flex_none().child(div().flex_1().min_w_0().child(field))
        });
        let footer = self.footer_panel.as_ref().map(|panel| {
            let ink = a.palette().muted.gpui();
            let dial = slots.gauge.resolve_box(a).unwrap_or(a.spatial().icon_size_md());
            let (over, pressed) = (opening.clone(), opening.clone());
            let row = draw
                .row(&slots.item_row, self.part("usage"), panel.label.clone(), (usage.is_some(), false, false))
                .on_hover(move |over_it, _, cx| if *over_it { point_at(&over, Spot::Usage, cx) })
                .on_click(move |_, _, cx| point_at(&pressed, Spot::Usage, cx))
                .child(
                    slots
                        .item_leading
                        .apply(div(), a)
                        .child(gauge(dial, ink))
                        .child(div().min_w_0().truncate().child(panel.label.clone())),
                )
                .child(draw.end(false, true));
            slots.footer.apply(div(), a).flex_none().mt(a.spatial().gap_sm()).child(row)
        });
        let outside = {
            let (opening, surface) = (opening.clone(), surface.clone());
            move |event: &gpui_kit::MouseDownEvent, window: &mut Window, cx: &mut App| {
                // The trigger answers its own click, and what is beside the panel is part of it.
                let aside = opening.read(cx).beside.filter(|_| beside);
                if place.contains(&event.position) || aside.is_some_and(|aside| aside.contains(&event.position)) {
                    return;
                }
                if surface.contains_focused(window, cx) {
                    trigger.focus(window, cx);
                }
                set(false, window, cx);
            }
        };
        let panel = slots
            .panel
            .apply_styled(overlay(a, cx), a)
            .id(self.part("panel"))
            .test_support()
            .role(Role::Dialog)
            .aria_label(self.label.clone())
            .min_w(px(room.panel[0]).min(widest))
            .max_w(px(room.panel[1]).min(widest))
            .track_focus(&surface)
            .map(|panel| keyed(panel, press))
            .on_mouse_down_out(outside)
            .children(self.heading.clone().map(|heading| draw.heading(heading, None)))
            .children(search)
            .child(list)
            .children(footer);
        let mut panels = vec![{
            let opening = opening.clone();
            let panel = div().child(motion::surface_pop(div().child(panel), self.part("pop"), a)).on_prepaint(
                move |bounds, _, cx| {
                    if opening.read(cx).panel != Some(bounds) {
                        opening.update(cx, |opening, cx| {
                            opening.panel = Some(bounds);
                            cx.notify();
                        });
                    }
                },
            );
            floating(place, self.side, Align::Start, a.spatial().gap_sm(), margin, panel)
        }];
        let aside = match (usage, leads) {
            (Some(usage), _) => Some((self.usage(&draw, usage, room.metrics, widest, cx), "usage-pop".to_owned(), Align::End)),
            (_, Some(row)) => {
                let aside = self.leads(&draw, row, spot, room.choices, widest, &opening, commit, cx);
                Some((aside, format!("beside-pop-{}", row.item.id), Align::Start))
            }
            _ => None,
        };
        // It opens from the panel, so it waits for the frame that says where the panel is.
        if let Some(((aside, pop, align), at)) = aside.zip(at) {
            let side = if LayoutDirection::global(cx).is_rtl() { Placement::Left } else { Placement::Right };
            let aside = div().child(motion::surface_pop(div().child(aside), self.part(pop), a)).on_prepaint(
                // No new frame: only a press reads where it is.
                move |bounds, _, cx| opening.update(cx, |opening, _| opening.beside = Some(bounds)),
            );
            panels.push(floating(at, side, align, a.spatial().gap_sm(), margin, aside));
        }
        panels
    }

    /// Reports a choice, with the one inside it that counts, and closes the panel.
    fn commit(&self, leave: Rc<dyn Fn(&mut Window, &mut App)>) -> Commit {
        let (value, inside, select) = (self.value.clone(), self.sub_value.clone(), self.on_select.clone());
        Rc::new(move |item, sub, window, cx| {
            if item.disabled || sub.is_some_and(|sub| sub.disabled) {
                return;
            }
            let kept = if value.as_ref() == Some(&item.id) { inside.clone() } else { item.sub_value.clone() };
            let sub = sub.map(|sub| sub.id.clone()).or(kept).or_else(|| Some(item.sub_options.first()?.id.clone()));
            if let Some(select) = &select {
                select(item.id.clone(), sub, window, cx);
            }
            leave(window, cx);
        })
    }

    /// Where the arrows go in, for each row: the choice inside it that counts now.
    fn starts(&self, found: &[Found]) -> Vec<usize> {
        let at = |row: &Found| {
            let inside = self.inside(&row.item)?;
            row.subs.iter().position(|sub| sub.id == *inside)
        };
        found.iter().map(|row| at(row).unwrap_or(0)).collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn choice(
        &self,
        draw: &Drawing<'_>,
        row: &Found,
        index: usize,
        lit: bool,
        opening: &Entity<Opening>,
        commit: Commit,
    ) -> impl IntoElement + use<> {
        let (a, slots, item) = (draw.a, draw.slots, &row.item);
        let on = self.value.as_ref() == Some(&item.id);
        let leading = slots
            .item_leading
            .apply(div(), a)
            .children(mark(item, &slots.icon_slot, draw.check, a))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(if on { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                    .child(item.label.clone()),
            )
            .children(self.detail(item).map(|detail| slots.item_detail.apply_text(div(), a).flex_none().child(detail)))
            .children(item.badge.clone().map(|badge| draw.badge(self.part(format!("badge-{}", item.id)), badge)))
            .children(item.info.clone().map(|info| draw.more(self.part(format!("info-{}", item.id)), info)));
        let id = self.part(format!("item-{}", item.id));
        let over = opening.clone();
        let (chosen, first) = (item.clone(), row.first().cloned());
        draw.row(&slots.item_row, id, item.label.clone(), (lit, on, item.disabled))
            .on_hover(move |over_it, _, cx| if *over_it { point_at(&over, Spot::Row(index), cx) })
            .on_click(move |_, window, cx| commit(&chosen, first.as_ref(), window, cx))
            .child(leading)
            .child(draw.end(on, !row.subs.is_empty()))
    }

    #[allow(clippy::too_many_arguments)]
    fn leads(
        &self,
        draw: &Drawing<'_>,
        row: &Found,
        spot: Spot,
        width: f32,
        widest: Pixels,
        opening: &Entity<Opening>,
        commit: Commit,
        cx: &App,
    ) -> AnyElement {
        let (a, slots, item) = (draw.a, draw.slots, &row.item);
        let made = self.inside(item).filter(|_| self.value.as_ref() == Some(&item.id)).cloned();
        let name = item.sub_heading.clone().unwrap_or_else(|| format!("{} options", item.label).into());
        let more = item.sub_info.clone().map(|info| draw.more(self.part(format!("sub-info-{}", item.id)), info));
        let rows = row.subs.iter().enumerate().map(|(index, sub)| {
            let on = made.as_ref() == Some(&sub.id);
            let key = format!("{}-{}", item.id, sub.id);
            let (over, commit) = (opening.clone(), commit.clone());
            let (chosen, inside) = (item.clone(), sub.clone());
            let here = Spot::Inside(spot.row().unwrap_or_default(), index);
            let label = slots
                .sub_item_label
                .apply(div(), a)
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(if on { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                        .child(sub.label.clone()),
                )
                .children(sub.badge.clone().map(|badge| draw.badge(self.part(format!("sub-badge-{key}")), badge)));
            draw.row(
                &slots.sub_item_row,
                self.part(format!("sub-{key}")),
                sub.label.clone(),
                (on || spot == here, on, sub.disabled),
            )
            .on_hover(move |over_it, _, cx| if *over_it { point_at(&over, here, cx) })
            .on_click(move |_, window, cx| commit(&chosen, Some(&inside), window, cx))
            .child(slots.sub_item_meta.apply(div(), a).child(label).children(sub.description.clone().map(|text| {
                slots.sub_item_desc.apply_text(div(), a).truncate().child(text)
            })))
            .child(draw.end(on, false))
        });
        slots
            .flyout
            .apply_styled(overlay(a, cx), a)
            .id(self.part("beside"))
            .test_support()
            .role(Role::Menu)
            .aria_label(name)
            .gap(px(2.))
            .min_w(px(width).min(widest))
            .max_w(px(384.).min(widest))
            .children(item.sub_heading.clone().map(|heading| draw.heading(heading, more)))
            .children(rows)
            .into_any_element()
    }

    fn usage(&self, draw: &Drawing<'_>, panel: &ConfigPickerFooterPanel, width: f32, widest: Pixels, cx: &App) -> AnyElement {
        let (a, slots) = (draw.a, draw.slots);
        let ring = slots.metric_ring.resolve_box(a).unwrap_or(a.spatial().icon_size_lg());
        let groups = panel.groups.iter().enumerate().map(|(at, group)| {
            let rows = group.metrics.iter().enumerate().map(|(index, metric)| {
                let said = slots
                    .metric_meta
                    .apply(div(), a)
                    .child(slots.metric_label.apply_text(div(), a).child(metric.label.clone()))
                    .children(metric.subtitle.clone().map(|text| slots.metric_sub.apply_text(div(), a).child(text)));
                let name = format!("{}: {}", metric.label, metric.value_text);
                let ring = RadialProgress::new(a, self.part(format!("ring-{at}-{index}")), name, Some(metric.percent.into()))
                    .size(FieldSize::Xs)
                    .diameter(ring)
                    .tone(metric.tone);
                let value = slots
                    .metric_value_wrap
                    .apply(div(), a)
                    .flex_none()
                    .child(slots.metric_value.apply_text(div(), a).whitespace_nowrap().child(metric.value_text.clone()))
                    .child(ring);
                slots.metric_row.apply(div(), a).child(said).child(value)
            });
            slots
                .metric_group
                .apply(div(), a)
                .child(slots.metric_group_title.apply_text(div(), a).child(group.heading.clone()))
                .children(rows)
        });
        slots
            .metrics_flyout
            .apply_styled(overlay(a, cx), a)
            .id(self.part("beside"))
            .test_support()
            .role(Role::Group)
            .aria_label(panel.heading.clone().unwrap_or_else(|| panel.label.clone()))
            .min_w(px(width).min(widest))
            .max_w(px(480.).min(widest))
            .children(panel.heading.clone().map(|heading| slots.heading.apply_text(div(), a).child(heading)))
            .children(groups)
            .into_any_element()
    }
}

/// Draws `child` over the page on a side of `place`, turned to the other where there is no room.
fn floating(place: Bounds<Pixels>, side: Placement, align: Align, offset: Pixels, margin: Pixels, child: impl IntoElement) -> AnyElement {
    let over = layer::popup();
    let panel = deferred(
        Positioner::side(place)
            .placement(side)
            .align(align)
            .offset(offset)
            .margin(margin)
            .occlude()
            .child(layer::within(over, crate::on_plane(Plane::Overlay, child))),
    )
    .with_priority(over);
    // It takes no room beside the trigger.
    div().absolute().size_0().child(panel).into_any_element()
}

/// What each key does, and whether it did it: one that does nothing is left to the search field.
fn presses(
    found: Rc<[Found]>,
    stands: Vec<usize>,
    usage: bool,
    opening: &Entity<Opening>,
    starts: Vec<usize>,
    commit: Commit,
    leave: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Press {
    let opening = opening.clone();
    Rc::new(move |key, window, cx| {
        let spot = opening.read(cx).at;
        let row = spot.row().and_then(|row| found.get(row));
        let subs = row.map_or(0, |row| row.subs.len());
        match (key, spot) {
            (Key::Up | Key::Down, Spot::Inside(row, at)) if subs > 0 => {
                point_at(&opening, Spot::Inside(row, turn(at, subs, key)), cx);
            }
            (Key::Up | Key::Down, _) => {
                // The usage is the stop after the last choice.
                let stops = found.len() + usize::from(usage);
                if stops > 0 {
                    let next = turn(spot.row().unwrap_or(found.len()), stops, key);
                    let stand = stands.get(next);
                    point_at(&opening, stand.map_or(Spot::Usage, |_| Spot::Row(next)), cx);
                    if let Some(at) = stand {
                        opening.read(cx).scroll.scroll_to_item(*at);
                    }
                }
            }
            (Key::In, Spot::Row(row)) if subs > 0 => point_at(&opening, Spot::Inside(row, starts[row]), cx),
            (Key::Out, Spot::Inside(row, _)) => point_at(&opening, Spot::Row(row), cx),
            (Key::In | Key::Out, _) => return false,
            (Key::Take, _) => {
                if let Some(row) = row {
                    let sub = if let Spot::Inside(_, at) = spot { row.subs.get(at) } else { row.first() };
                    commit(&row.item, sub, window, cx);
                }
            }
            (Key::Leave, _) => leave(window, cx),
        }
        true
    })
}

/// The panel's keys. The search field binds some of them to its own actions, which run before any
/// key listener, so the panel takes those on their way down.
fn keyed(panel: Block, press: Press) -> Block {
    let on = |key: Key| {
        let press = press.clone();
        move |window: &mut Window, cx: &mut App| {
            if press(key, window, cx) {
                cx.stop_propagation();
            }
        }
    };
    let (up, down, into, out, take, leave, tab) =
        (on(Key::Up), on(Key::Down), on(Key::In), on(Key::Out), on(Key::Take), on(Key::Leave), on(Key::Leave));
    let press = press.clone();
    panel
        .capture_action(move |_: &MoveUp, window, cx| up(window, cx))
        .capture_action(move |_: &MoveDown, window, cx| down(window, cx))
        .capture_action(move |_: &MoveRight, window, cx| into(window, cx))
        .capture_action(move |_: &MoveLeft, window, cx| out(window, cx))
        .capture_action(move |_: &Enter, window, cx| take(window, cx))
        .capture_action(move |_: &Escape, window, cx| leave(window, cx))
        .capture_action(move |_: &IndentInline, window, cx| tab(window, cx))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if Key::named(&event.keystroke.key).is_some_and(|key| press(key, window, cx)) {
                cx.stop_propagation();
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<ConfigPickerItem> {
        vec![
            ConfigPickerItem::new("neon", "Neon").sub_options(
                "Effort",
                vec![ConfigPickerSubOption::new("low", "Low"), ConfigPickerSubOption::new("xhigh", "Extra High")],
            ),
            ConfigPickerItem::new("opus", "Opus").keywords(["largest"]),
        ]
    }

    #[test]
    fn the_search_reads_what_the_webs_reads() {
        let ids = |query: &str| search(&items(), query).iter().map(|row| row.item.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(" "), ["neon", "opus"]);
        assert_eq!(ids("LARGEST"), ["opus"]);
        assert_eq!(ids("effort"), ["neon"]);
        assert!(ids("nothing").is_empty());
        let inside = search(&items(), "extra high");
        assert_eq!(inside[0].subs.iter().map(|sub| sub.id.clone()).collect::<Vec<_>>(), ["xhigh"]);
        assert_eq!(inside[0].first().map(|sub| sub.id.clone()), Some("xhigh".into()));
        assert!(search(&items(), "effort")[0].first().is_none(), "the row was found, so it takes the one it keeps");
    }

    #[test]
    fn the_arrows_go_round() {
        assert_eq!([turn(0, 3, Key::Up), turn(2, 3, Key::Down), turn(0, 1, Key::Down)], [2, 0, 0]);
    }
}
