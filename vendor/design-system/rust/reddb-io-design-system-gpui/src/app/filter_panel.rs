//! The filters of a set of results, beside it, as the web's `FilterPanel`.
use super::category_filter::{CategoryFilter, CategoryFilterOption};
use super::sidebar_panel::SidebarPanel;
use super::{SidebarNavigation, SidebarNavigationItem};
use super::toolbar::{Toolbar, ToolbarItem};
use crate::base::spec_sizes::field_step;
use crate::base::{Button, FieldSize, Icon, IconButton, IconSize, Input, motion};
use crate::specs::{filter_panel as spec, sidebar_panel as panel_spec};
use crate::{Appearance, IconName};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    TestSupportExt as _, Window,
    component::input::{InputEvent, InputState},
    div,
};
use std::{collections::BTreeMap, rc::Rc};

/// The checked values of each group, by its key. A group with none leaves the results
/// unrestricted.
pub type FilterValues = BTreeMap<SharedString, Vec<SharedString>>;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;
type Select = Rc<dyn Fn(FilterValues, &mut Window, &mut App)>;
type ValueChange = Rc<dyn Fn(&FilterValues, &mut Window, &mut App)>;
type TextChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Where the filters show when links share the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterPlacement {
    /// Under the links, a short menu.
    #[default]
    Below,
    /// In place of the links.
    Replace,
    /// Keep search and actions fixed while links and filters scroll together.
    Menu,
}

/// A named set of independent choices.
#[derive(Clone, Debug)]
pub struct FilterGroup {
    key: SharedString,
    legend: SharedString,
    default_collapsed: bool,
    options: Vec<CategoryFilterOption>,
}

impl FilterGroup {
    /// `key` is its place in [`FilterValues`] and `legend` its heading.
    pub fn new(
        key: impl Into<SharedString>,
        legend: impl Into<SharedString>,
        options: impl IntoIterator<Item = CategoryFilterOption>,
    ) -> Self {
        Self { key: key.into(), legend: legend.into(), default_collapsed: false, options: options.into_iter().collect() }
    }

    /// Starts it closed, unless something in it is checked.
    pub fn default_collapsed(mut self, collapsed: bool) -> Self {
        self.default_collapsed = collapsed;
        self
    }
}

/// What is chosen in a field of the application's, such as a range of dates.
#[derive(Clone, Debug)]
pub struct FilterCriterion {
    id: SharedString,
    label: SharedString,
}

impl FilterCriterion {
    /// `id` is what a removal reports, and `label` what the tag says.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into() }
    }
}

/// A search over groups of counted choices, and the commands on them, which stay while the
/// groups scroll.
///
/// It keeps the checked values, the search and whether the filters show, or takes them from the
/// application with [`Self::value`], [`Self::query`] and [`Self::open`]. Links can share it, with
/// [`Self::navigation`]. Build the fields you hand it with [`Appearance::filter_controls_at`] its
/// size, so they read as its own.
#[derive(IntoElement)]
pub struct FilterPanel {
    a: Appearance,
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    memory: Option<PanelMemory>,
    groups: Vec<FilterGroup>,
    size: FieldSize,
    value: Option<FilterValues>,
    on_value_change: Option<ValueChange>,
    search_label: Option<SharedString>,
    placeholder: Option<SharedString>,
    query: Option<SharedString>,
    on_query_change: Option<TextChange>,
    search_items: Vec<ToolbarItem>,
    search: Option<AnyElement>,
    show_active: bool,
    criteria: Vec<FilterCriterion>,
    on_remove_criterion: Option<TextChange>,
    remove_label: SharedString,
    clearable: bool,
    clear_label: SharedString,
    on_clear: Option<Act>,
    navigation: Option<AnyElement>,
    placement: FilterPlacement,
    open: Option<bool>,
    default_open: Option<bool>,
    on_open_change: Option<OpenChange>,
    trigger: Option<IconName>,
    show_label: SharedString,
    hide_label: SharedString,
    filter_label: SharedString,
    active_count: Option<usize>,
    grouped: Option<bool>,
    after_group: Vec<(SharedString, AnyElement)>,
    actions: Option<AnyElement>,
    header_items: Vec<ToolbarItem>,
    footer_items: Vec<ToolbarItem>,
    footer: Option<AnyElement>,
    result_label: Option<SharedString>,
    more_label: SharedString,
    resizable: bool,
}

impl FilterPanel {
    /// Secondary context below the heading.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// `title` names the region. Every group needs a key of its own.
    ///
    /// The search is `(id, "search")`, the tag of a choice `((id, "tag"), "key: value")` and of a
    /// criterion `((id, "criterion"), its id)`, and a group `((id, "group"), its key)`, which is a
    /// [`CategoryFilter`]. The commands at the foot are in the Toolbar `(id, "tools")`:
    /// `toggle-filters`, `clear-filters` and yours.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        groups: impl IntoIterator<Item = FilterGroup>,
    ) -> Self {
        Self {
            a: appearance.clone(),
            id: id.into(),
            title: title.into(),
            subtitle: None,
            memory: None,
            groups: groups.into_iter().collect(),
            size: FieldSize::Md,
            value: None,
            on_value_change: None,
            search_label: None,
            placeholder: None,
            query: None,
            on_query_change: None,
            search_items: Vec::new(),
            search: None,
            show_active: false,
            criteria: Vec::new(),
            on_remove_criterion: None,
            remove_label: "Remove".into(),
            clearable: false,
            clear_label: "Clear filters".into(),
            on_clear: None,
            navigation: None,
            placement: FilterPlacement::default(),
            open: None,
            default_open: None,
            on_open_change: None,
            trigger: None,
            show_label: "Show".into(),
            hide_label: "Hide".into(),
            filter_label: "Filters".into(),
            active_count: None,
            grouped: None,
            after_group: Vec::new(),
            actions: None,
            header_items: Vec::new(),
            footer_items: Vec::new(),
            footer: None,
            result_label: None,
            more_label: "More".into(),
            resizable: false,
        }
    }

    /// The whole panel relative to Density: its insets, the headings, the choices and their
    /// counts. The search, the tags and the commands stand one step below. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The checked values, owned by the application. Without them the panel keeps its own.
    pub fn value(mut self, value: FilterValues) -> Self {
        self.value = Some(value);
        self
    }

    /// Reports the values of every group after each change.
    pub fn on_value_change(mut self, change: impl Fn(&FilterValues, &mut Window, &mut App) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(change));
        self
    }

    /// Puts a search over the choices, with this accessible name.
    pub fn search_label(mut self, label: impl Into<SharedString>) -> Self {
        self.search_label = Some(label.into());
        self
    }

    /// The hint in an empty search. Defaults to its name.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The text of the search, owned by the application. Without it the panel keeps its own.
    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// Reports each edit of the search.
    pub fn on_query_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_query_change = Some(Rc::new(change));
        self
    }

    /// Commands on the search's line, such as Saved views.
    pub fn search_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.search_items = items.into_iter().collect();
        self
    }

    /// A search field of yours over the choices, or other fields that stay there.
    pub fn search(mut self, search: impl IntoElement) -> Self {
        self.search = Some(search.into_any_element());
        self
    }

    /// Shows what is checked as tags that can be removed.
    pub fn show_active(mut self, show: bool) -> Self {
        self.show_active = show;
        self
    }

    /// Tags for what is chosen outside the groups.
    pub fn criteria(mut self, criteria: impl IntoIterator<Item = FilterCriterion>) -> Self {
        self.criteria = criteria.into_iter().collect();
        self
    }

    /// Takes a criterion out, by its id. Without it their tags cannot be pressed.
    pub fn on_remove_criterion(mut self, remove: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove_criterion = Some(Rc::new(remove));
        self
    }

    /// The accessible verb of a tag; "Remove" by default.
    pub fn remove_label(mut self, label: impl Into<SharedString>) -> Self {
        self.remove_label = label.into();
        self
    }

    /// Offers a command at the foot that clears the search and every choice.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// What that command says; "Clear filters" by default.
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_label = label.into();
        self
    }

    /// Clears everything at once, in place of the changes the search and the choices report.
    pub fn on_clear(mut self, clear: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(clear));
        self
    }

    /// Links that share the panel, whose filters can then be hidden.
    pub fn navigation(mut self, navigation: impl IntoElement) -> Self {
        self.navigation = Some(navigation.into_any_element());
        self
    }

    /// Whether the filters show under the links ([`FilterPlacement::Below`], the default) or in
    /// their place.
    pub fn placement(mut self, placement: FilterPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Whether the filters show beside links, owned by the application.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether they show at first. Unless told otherwise they do under the links, and do not in
    /// their place.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = Some(open);
        self
    }

    /// Asks to show or hide the filters.
    pub fn on_open_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// Puts what shows and hides the filters beside the title, with this glyph. Without it, it is
    /// the first command at the foot.
    pub fn trigger(mut self, glyph: IconName) -> Self {
        self.trigger = Some(glyph);
        self
    }

    /// The verb over hidden filters; "Show" by default.
    pub fn show_label(mut self, label: impl Into<SharedString>) -> Self {
        self.show_label = label.into();
        self
    }

    /// The verb over filters that show; "Hide" by default.
    pub fn hide_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hide_label = label.into();
        self
    }

    /// The name of the filters, over them and in their toggle; "Filters" by default.
    pub fn filter_label(mut self, label: impl Into<SharedString>) -> Self {
        self.filter_label = label.into();
        self
    }

    /// How many filters are on, where the panel cannot count them itself.
    pub fn active_count(mut self, count: usize) -> Self {
        self.active_count = Some(count);
        self
    }

    /// Uppercase headings with a rule beside the choices. On by default with links.
    pub fn grouped(mut self, grouped: bool) -> Self {
        self.grouped = Some(grouped);
        self
    }

    /// Fields of yours after the group `key`. Call it once for each group that has some.
    pub fn after_group(mut self, key: impl Into<SharedString>, content: impl IntoElement) -> Self {
        self.after_group.push((key.into(), content.into_any_element()));
        self
    }

    /// Commands of yours beside the title.
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Commands beside the title that the panel draws, such as New or Hide menu.
    pub fn header_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.header_items = items.into_iter().collect();
        self
    }

    /// Commands at the foot, after the ones that show, hide and clear the filters.
    pub fn footer_items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.footer_items = items.into_iter().collect();
        self
    }

    /// What stays under the groups.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// How many results there are, in the application's words, beside the commands at the foot.
    pub fn result_label(mut self, label: impl Into<SharedString>) -> Self {
        self.result_label = Some(label.into());
        self
    }

    /// The name of the menu that holds the commands that do not fit; "More" by default.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// Makes it a dock that a person can resize and hide, as [`SidebarPanel::resizable`].
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }
}

#[derive(Default)]
pub struct SidebarMenu {
    pub(super) title: Option<SharedString>,
    subtitle: Option<SharedString>,
    links: Vec<SidebarNavigationItem>,
    current: Option<SharedString>,
    select: Option<TextChange>,
    search: Option<SharedString>,
    placeholder: Option<SharedString>,
    query: Option<SharedString>,
    on_query: Option<TextChange>,
    groups: Vec<FilterGroup>,
    value: Option<FilterValues>,
    on_value: Option<ValueChange>,
    open: Option<bool>,
    default_open: Option<bool>,
    on_open: Option<OpenChange>,
    clearable: bool,
    on_clear: Option<Act>,
    show_active: bool,
    grouped: Option<bool>,
    actions: Vec<ToolbarItem>,
    footer_actions: Vec<ToolbarItem>,
    footer_status: Option<SharedString>,
    filter_label: Option<SharedString>,
    clear_label: Option<SharedString>,
    show_label: Option<SharedString>,
    hide_label: Option<SharedString>,
}

impl SidebarMenu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, value: impl Into<SharedString>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn subtitle(mut self, value: impl Into<SharedString>) -> Self {
        self.subtitle = Some(value.into());
        self
    }

    pub fn links(mut self, value: impl IntoIterator<Item = SidebarNavigationItem>) -> Self {
        self.links = value.into_iter().collect();
        self
    }

    pub fn current_id(mut self, value: impl Into<SharedString>) -> Self {
        self.current = Some(value.into());
        self
    }

    pub fn on_select(mut self, value: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(value));
        self
    }

    pub fn search(mut self, value: impl Into<SharedString>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn placeholder(mut self, value: impl Into<SharedString>) -> Self {
        self.placeholder = Some(value.into());
        self
    }

    pub fn query(mut self, value: impl Into<SharedString>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn on_query_change(mut self, value: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_query = Some(Rc::new(value));
        self
    }

    pub fn filters(mut self, value: impl IntoIterator<Item = FilterGroup>) -> Self {
        self.groups = value.into_iter().collect();
        self
    }

    pub fn value(mut self, value: FilterValues) -> Self {
        self.value = Some(value);
        self
    }

    pub fn on_value_change(mut self, value: impl Fn(&FilterValues, &mut Window, &mut App) + 'static) -> Self {
        self.on_value = Some(Rc::new(value));
        self
    }

    pub fn open(mut self, value: bool) -> Self {
        self.open = Some(value);
        self
    }

    pub fn default_open(mut self, value: bool) -> Self {
        self.default_open = Some(value);
        self
    }

    pub fn on_open_change(mut self, value: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(value));
        self
    }

    pub fn clearable(mut self, value: bool) -> Self {
        self.clearable = value;
        self
    }

    pub fn on_clear(mut self, value: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(value));
        self
    }

    pub fn show_active(mut self, value: bool) -> Self {
        self.show_active = value;
        self
    }

    pub fn grouped(mut self, value: bool) -> Self {
        self.grouped = Some(value);
        self
    }

    pub fn filter_label(mut self, value: impl Into<SharedString>) -> Self {
        self.filter_label = Some(value.into());
        self
    }

    pub fn clear_label(mut self, value: impl Into<SharedString>) -> Self {
        self.clear_label = Some(value.into());
        self
    }

    pub fn show_label(mut self, value: impl Into<SharedString>) -> Self {
        self.show_label = Some(value.into());
        self
    }

    pub fn hide_label(mut self, value: impl Into<SharedString>) -> Self {
        self.hide_label = Some(value.into());
        self
    }

    pub fn actions(mut self, value: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.actions = value.into_iter().collect();
        self
    }

    pub fn footer_actions(mut self, value: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.footer_actions = value.into_iter().collect();
        self
    }

    pub fn footer_status(mut self, value: impl Into<SharedString>) -> Self {
        self.footer_status = Some(value.into());
        self
    }

    pub(super) fn panel(self, a: &Appearance, id: ElementId, title: SharedString, close: Option<Act>) -> FilterPanel {
        let mut panel = FilterPanel::new(a, id.clone(), title.clone(), self.groups).placement(FilterPlacement::Menu);
        if !self.links.is_empty() {
            let links = SidebarNavigation::new(a, (id, "links"))
                .label(format!("{title} pages"))
                .items(self.links)
                .when_some(self.current, |nav, current| nav.current(current))
                .when_some(self.select, |nav, select| nav.on_select(move |id, window, cx| select(id, window, cx)));
            panel = panel.navigation(links);
        }
        panel.subtitle = self.subtitle;
        panel.search_label = self.search;
        panel.placeholder = self.placeholder;
        panel.query = self.query;
        panel.on_query_change = self.on_query;
        panel.value = self.value;
        panel.on_value_change = self.on_value;
        panel.open = self.open;
        panel.default_open = self.default_open;
        panel.on_open_change = self.on_open;
        panel.on_clear = self.on_clear;
        panel.clearable = self.clearable;
        panel.show_active = self.show_active;
        panel.grouped = self.grouped;
        panel.filter_label = self.filter_label.unwrap_or(panel.filter_label);
        panel.clear_label = self.clear_label.unwrap_or(panel.clear_label);
        panel.show_label = self.show_label.unwrap_or(panel.show_label);
        panel.hide_label = self.hide_label.unwrap_or(panel.hide_label);
        if let Some(close) = close {
            panel.header_items.push(ToolbarItem::new("close-menu", format!("Close {title}"))
                .icon(IconName::X)
                .on_select(move |window, cx| close(window, cx)));
        }
        panel.header_items.extend(self.actions);
        panel.footer_items = self.footer_actions;
        panel.result_label = self.footer_status;
        panel
    }
}

/// What the panel keeps for an application that does not.
struct Own {
    values: FilterValues,
    open: bool,
}

/// The field of the search, and whom its edits go to, renewed in each frame.
struct Search {
    field: Entity<InputState>,
    text: SharedString,
    change: Option<TextChange>,
    _heard: Subscription,
}

impl Search {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx));
        let heard = cx.subscribe_in(&field, window, |search: &mut Self, field, event: &InputEvent, window, cx| {
            let text = field.read(cx).value();
            if !matches!(event, InputEvent::Change) || search.text == text {
                return;
            }
            search.text = text.clone();
            cx.notify();
            if let Some(change) = search.change.clone() {
                change(&text, window, cx);
            }
        });
        Self { field, text: SharedString::default(), change: None, _heard: heard }
    }

    fn write(&mut self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if self.text != text {
            self.text = text.clone();
            self.field.update(cx, |field, cx| field.set_value(text, window, cx));
            cx.notify();
        }
    }

    fn hint(&mut self, hint: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if *self.field.read(cx).presentation().placeholder() != hint {
            self.field.update(cx, |field, cx| field.set_placeholder(hint, window, cx));
        }
    }
}

/// A choice or a criterion that is on, as a tag that takes it out.
struct Tag {
    id: ElementId,
    label: SharedString,
    remove: Option<Act>,
}

/// One tag for each checked value, in the order of the groups. A value whose option went away,
/// as one can when the results change, is still there to be removed.
fn checked(id: &ElementId, groups: &[FilterGroup], values: &FilterValues, select: &Select) -> Vec<Tag> {
    let place = |key: &SharedString| groups.iter().position(|group| group.key == *key);
    let mut chosen: Vec<_> = values.iter().collect();
    chosen.sort_by_key(|(key, _)| place(key).unwrap_or(usize::MAX));
    let mut tags = Vec::new();
    for (key, values_of_key) in chosen {
        let group = place(key).map(|at| &groups[at]);
        for value in values_of_key {
            let option = group.and_then(|group| group.options.iter().find(|option| option.value == *value));
            let legend = group.map_or(key, |group| &group.legend);
            let label = option.map_or(value, |option| &option.label);
            let mut next = values.clone();
            if let Some(kept) = next.get_mut(key) {
                kept.retain(|kept| kept != value);
            }
            let select = select.clone();
            let remove: Act = Rc::new(move |window, cx| select(next.clone(), window, cx));
            tags.push(Tag {
                id: ElementId::from((ElementId::from((id.clone(), "tag")), SharedString::from(format!("{key}: {value}")))),
                label: format!("{legend} · {label}").into(),
                remove: Some(remove).filter(|_| !option.is_some_and(|option| option.disabled)),
            });
        }
    }
    tags
}

struct PanelMemory {
    own: Entity<Own>,
    search: Option<Entity<Search>>,
    closed: Vec<Entity<bool>>,
}

impl FilterPanel {
    pub(super) fn remember(mut self, window: &mut Window, cx: &mut App) -> Self {
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));
        let first_open = self.default_open.unwrap_or(self.placement != FilterPlacement::Replace);
        let own = window.use_keyed_state(part("own"), cx, |_, _| Own { values: FilterValues::new(), open: first_open });
        let closed = self.groups.iter().map(|group| {
            let values = self.value.as_ref().unwrap_or(&own.read(cx).values);
            let closes = group.default_collapsed && values.get(&group.key).is_none_or(Vec::is_empty);
            window.use_keyed_state((part("closed"), group.key.clone()), cx, |_, _| closes)
        }).collect();
        let search = self.search_label.as_ref().map(|_| window.use_keyed_state(part("query"), cx, Search::new));
        self.memory = Some(PanelMemory { own, search, closed });
        self
    }
}

impl RenderOnce for FilterPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut panel = if self.memory.is_some() { self } else { self.remember(window, cx) };
        let memory = panel.memory.take().unwrap();
        panel.render_panel(memory, window, cx)
    }
}

impl FilterPanel {
    fn render_panel(self, memory: PanelMemory, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.a.for_app(cx);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let s = a.spatial();
        // What the fields inside follow: one step below the panel, in the caption role up to `Md`.
        let fields = a.filter_controls_at(self.size);
        let part = |name: &'static str| ElementId::from((self.id.clone(), name));

        let navigates = self.navigation.is_some();
        let contained = navigates && self.placement == FilterPlacement::Below;
        let menu = self.placement == FilterPlacement::Menu;
        let has_groups = !self.groups.is_empty();
        let PanelMemory { own, search, closed } = memory;
        let shown = !navigates || self.open.unwrap_or(own.read(cx).open);
        let values = self.value.unwrap_or_else(|| own.read(cx).values.clone());
        let search = self.search_label.clone().zip(search).map(|(label, search)| {
            let (change, query) = (self.on_query_change.clone(), self.query.clone());
            let hint = self.placeholder.clone().unwrap_or_else(|| label.clone());
            search.update(cx, |search, cx| {
                search.change = change;
                search.hint(hint, window, cx);
                if let Some(query) = query {
                    search.write(query, window, cx);
                }
            });
            (search, label)
        });
        let query = search.as_ref().map(|(search, _)| search.read(cx).text.clone()).or(self.query).unwrap_or_default();
        let count = self.active_count.unwrap_or_else(|| {
            values.values().map(Vec::len).sum::<usize>() + self.criteria.len() + usize::from(!query.trim().is_empty())
        });

        let select: Select = {
            let (own, change) = (own.clone(), self.on_value_change);
            Rc::new(move |next, window, cx| {
                own.update(cx, |own, cx| {
                    own.values = next.clone();
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(&next, window, cx);
                }
            })
        };
        let toggle: Act = {
            let (own, change) = (own.clone(), self.on_open_change);
            Rc::new(move |window, cx| {
                own.update(cx, |own, cx| {
                    own.open = !shown;
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(!shown, window, cx);
                }
            })
        };
        let clear = {
            let (search, select, clear) = (search.as_ref().map(|(search, _)| search.clone()), select.clone(), self.on_clear);
            let heard = self.on_query_change.filter(|_| !query.is_empty());
            move |window: &mut Window, cx: &mut App| {
                if let Some(search) = &search {
                    search.update(cx, |search, cx| search.write(SharedString::default(), window, cx));
                }
                if let Some(clear) = &clear {
                    own.update(cx, |own, cx| {
                        own.values.clear();
                        cx.notify();
                    });
                    clear(window, cx);
                    return;
                }
                if let Some(heard) = &heard {
                    heard(&SharedString::default(), window, cx);
                }
                select(FilterValues::new(), window, cx);
            }
        };

        let mut tags = if self.show_active { checked(&self.id, &self.groups, &values, &select) } else { Vec::new() };
        for criterion in self.criteria {
            let remove = self.on_remove_criterion.clone().map(|remove| {
                let id = criterion.id.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| remove(&id, window, cx)) as Act
            });
            tags.push(Tag { id: ElementId::from((part("criterion"), criterion.id)), label: criterion.label, remove });
        }
        // A tag that joins the others while they are watched comes in as a new row does, and
        // filters shown again unfold. What is there at first is simply there.
        let arriving = motion::row_arrivals(part("tags"), tags.iter().map(|tag| tag.id.clone()), a, window, cx);
        let unfolded = motion::unfold_progress(part("filters"), shown, a, window, cx);
        let view = window.viewport_size().height;
        let tags = (!tags.is_empty()).then(|| {
            let tags = tags.into_iter().map(|tag| {
                let arrival = arriving.get(&tag.id).copied();
                let face = [
                    div().min_w_0().truncate().child(tag.label.clone()).into_any_element(),
                    Icon::new(&fields, IconName::X).size(IconSize::Text).into_any_element(),
                ];
                let button = Button::new(&fields, tag.id, tag.label.clone())
                    .accessible_label(format!("{} {}", self.remove_label, tag.label))
                    .contents(face)
                    .max_w_full()
                    .disabled(tag.remove.is_none())
                    .when_some(tag.remove, |button, remove| button.on_click(move |_, window, cx| remove(window, cx)));
                div()
                    .flex()
                    .min_w_0()
                    .max_w_full()
                    .when_some(arrival, |tag, frame| tag.relative().top(frame.offset).opacity(frame.opacity))
                    .child(button)
            });
            slots.tags.apply(div(), a).id(part("tags")).max_h(view * 0.25).overflow_y_scroll().children(tags)
        });

        let line = search.map(|(search, label)| {
            let tools = (!self.search_items.is_empty()).then(|| {
                Toolbar::new(&fields, part("search-tools"), format!("{label}: {}", self.more_label), self.search_items)
                    .plain()
                    .more_label(self.more_label.clone())
            });
            let input = Input::new(&fields, part("search"), &search.read(cx).field, label);
            let input = input.leading(IconName::Search.into()).quiet();
            div().flex().min_w_0().items_center().gap(s.gap_sm()).child(div().flex_1().min_w_0().child(input)).children(tools)
        });
        let inputs = [line.map(IntoElement::into_any_element), self.search, tags.map(IntoElement::into_any_element)];
        let inputs: Vec<AnyElement> = inputs.into_iter().flatten().collect();
        let inputs = (!inputs.is_empty()).then(|| slots.controls.apply(div(), &fields).flex_col().children(inputs));

        let grouped = self.grouped.unwrap_or(navigates);
        let mut after = self.after_group;
        let mut groups = Vec::with_capacity(self.groups.len());
        for (group, closed) in self.groups.into_iter().zip(closed) {
            let active = values.get(&group.key).cloned().unwrap_or_default();
            if !shown {
                continue;
            }
            let (select, values, key) = (select.clone(), values.clone(), group.key.clone());
            let filter = CategoryFilter::new(&fields, (part("group"), group.key.clone()), group.legend)
                .collapsible(true)
                .closed(closed)
                .size(self.size)
                .grouped(grouped)
                .options(group.options)
                .value(active)
                .on_value_change(move |next, window, cx| {
                    let mut values = values.clone();
                    values.insert(key.clone(), next.to_vec());
                    select(values, window, cx);
                });
            groups.push(filter.into_any_element());
            while let Some(at) = after.iter().position(|(key, _)| *key == group.key) {
                groups.push(slots.scope.apply_text(div(), a).child(after.remove(at).1).into_any_element());
            }
        }

        let (links, nav) = if menu { (self.navigation, None) } else { (None, self.navigation) };
        let nav = nav.filter(|_| !shown || contained).map(|nav| {
            div().id(part("navigation")).max_h(view * 0.34).overflow_y_scroll().child(nav).into_any_element()
        });
        // Under the links the search and the tags open the filters, and stay as their groups
        // scroll. Everywhere else they are the panel's own controls.
        let (over, within) = if menu {
            (inputs.map(IntoElement::into_any_element), None)
        } else if contained {
            (nav, inputs)
        } else {
            (nav.or(inputs.filter(|_| shown).map(IntoElement::into_any_element)), None)
        };
        let filters = (shown && (!menu || has_groups)).then(|| {
            let filters = div()
                .id(part("filters"))
                .test_support()
                .role(Role::Group)
                .aria_label(self.filter_label.clone())
                .min_w_0()
                .flex()
                .flex_col();
            if !contained && !(menu && navigates) {
                return motion::unfold(filters.flex_none().children(groups), unfolded);
            }
            let label = slots
                .label
                .apply(div(), a)
                .child(self.filter_label.clone())
                .children((count > 0).then(|| slots.count.apply_text(div(), a).child(count.to_string())));
            let header = slots.header.apply(div(), a).flex_col().flex_none().py(s.inset_sm()).child(label).children(within);
            let list = div().id(part("groups")).when(!menu, |list| list.flex_1().min_h_0().overflow_y_scroll()).children(groups);
            let filters = filters.when(!menu, |el| el.flex_1().min_h_0()).when(menu, |el| el.flex_none()).border_t_1().border_color(a.palette().border_muted().gpui());
            motion::unfold(filters.child(header).child(list), unfolded)
        });

        let mut tools = Vec::new();
        let on = if count > 0 { format!(" ({count})") } else { String::new() };
        if navigates && self.trigger.is_none() && (!menu || has_groups) {
            let verb = if shown { &self.hide_label } else { &self.show_label };
            let toggle = toggle.clone();
            let label = format!("{verb} {}{on}", self.filter_label.to_lowercase());
            let shows = ToolbarItem::new("toggle-filters", label).icon(IconName::Funnel).expanded(shown);
            tools.push(shows.on_select(move |window, cx| toggle(window, cx)));
        }
        if self.clearable {
            let clears = ToolbarItem::new("clear-filters", self.clear_label).icon(IconName::FunnelX).disabled(count == 0);
            tools.push(clears.on_select(clear));
        }
        tools.extend(self.footer_items);
        let trigger = self.trigger.filter(|_| navigates).map(|glyph| {
            IconButton::new(a, part("toggle"), format!("{}{on}", self.filter_label), glyph)
                .size(self.size.header())
                .held(shown)
                .expanded(shown)
                .badge(count)
                .on_click(move |_, window, cx| toggle(window, cx))
        });
        let actions = (trigger.is_some() || self.actions.is_some())
            .then(|| div().flex().items_center().gap(s.gap_sm()).children(trigger).children(self.actions));
        let results = self.result_label.map(|label| {
            let results = slots.count.apply_text(div(), a).id(part("results")).test_support();
            results.role(Role::Status).aria_label(label.clone()).child(label)
        });

        let title = if navigates && shown && !contained && !menu { self.filter_label } else { self.title };
        let bare = !menu && self.subtitle.is_none() && !navigates && actions.is_none() && self.header_items.is_empty();
        SidebarPanel::new(&self.a, self.id, title)
            .size(field_step!(panel_spec, self.size))
            .title_hidden(bare)
            .when_some(self.subtitle, |panel, subtitle| panel.subtitle(subtitle))
            .header_items(self.header_items)
            .footer_items(tools)
            .more_label(self.more_label)
            .resizable(self.resizable)
            .virtualized(contained && shown)
            .when_some(actions, |panel, actions| panel.actions(actions))
            .when_some(over, |panel, controls| panel.controls(controls))
            .when_some(results, |panel, results| panel.footer_status(results))
            .when_some(self.footer, |panel, footer| panel.footer(slots.scope.apply_text(div(), a).child(footer)))
            .children(links)
            .children(filters)
    }
}
