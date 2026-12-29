use super::{FieldSize, motion, roving::RovingFocus, spec_sizes::field_step};
use crate::{Appearance, ControlSize, IconName, TypeRole as _, specs::calendar as spec};
use gpui_kit::{
    AnyElement, App, AppContext as _, Div, ElementId, Entity, FontWeight, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window,
    base::{
        Button, CalendarState as KitState, Date as KitDate, LayoutDirection, LogicalStyledExt as _,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use jiff::Span;
use std::rc::Rc;

pub use jiff::civil::{Date, Weekday};

const EN_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const PT_MONTHS: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

type Change<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// A range may have a start and no end while the user is choosing dates.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DateRange {
    pub start: Option<Date>,
    pub end: Option<Date>,
}

impl DateRange {
    /// Creates a complete range, ordering the two dates.
    pub fn between(first: Date, last: Date) -> Self {
        Self {
            start: Some(first.min(last)),
            end: Some(first.max(last)),
        }
    }

    fn from_kit(value: KitDate) -> Self {
        Self {
            start: value.start(),
            end: value.end(),
        }
    }

    fn into_kit(self) -> KitDate {
        match (self.start, self.end) {
            (Some(start), Some(end)) => KitDate::Range(Some(start.min(end)), Some(start.max(end))),
            (start, end) => KitDate::Range(start.or(end), None),
        }
    }
}

/// Labels for a Gregorian calendar. Weekday strings are ordered Sunday to Saturday.
#[derive(Clone, Copy)]
pub struct CalendarLabels {
    pub weekdays: [&'static str; 7],
    pub previous_month: &'static str,
    pub next_month: &'static str,
    pub month_label: fn(Date) -> SharedString,
    pub day_label: fn(Date) -> SharedString,
}

impl Default for CalendarLabels {
    fn default() -> Self {
        Self {
            weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
            previous_month: "Previous month",
            next_month: "Next month",
            month_label: |date| {
                format!("{} {}", EN_MONTHS[date.month() as usize - 1], date.year()).into()
            },
            day_label: |date| {
                format!(
                    "{} {}, {}",
                    EN_MONTHS[date.month() as usize - 1],
                    date.day(),
                    date.year()
                )
                .into()
            },
        }
    }
}

impl CalendarLabels {
    /// Portuguese labels for month navigation, weekdays and accessible dates.
    pub fn portuguese() -> Self {
        Self {
            weekdays: ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"],
            previous_month: "Mês anterior",
            next_month: "Próximo mês",
            month_label: |date| {
                format!(
                    "{} de {}",
                    PT_MONTHS[date.month() as usize - 1],
                    date.year()
                )
                .into()
            },
            day_label: |date| {
                format!(
                    "{} de {} de {}",
                    date.day(),
                    PT_MONTHS[date.month() as usize - 1],
                    date.year()
                )
                .into()
            },
        }
    }
}

/// Locale, availability, the months on show and the initial view, shared by the date controls.
/// `labels` carry the web's `locale` with its `weekdayFormat`, `monthFormat` and `yearFormat`.
#[derive(Clone)]
pub struct CalendarOptions {
    pub labels: CalendarLabels,
    /// The web's `weekStartsOn`.
    pub first_weekday: Weekday,
    /// The month shown while nothing is chosen, as the web's `placeholder`.
    pub initial_month: Option<Date>,
    pub min: Option<Date>,
    pub max: Option<Date>,
    pub disabled: bool,
    /// Lets the user browse and focus the dates without choosing one.
    pub readonly: bool,
    /// Keeps a chosen date when it is pressed again. Off by default: a second press clears it.
    pub prevent_deselect: bool,
    /// Six weeks in every month, so the calendar keeps its height. On by default.
    pub fixed_weeks: bool,
    /// Months on show, one under the other. One by default.
    pub number_of_months: usize,
    /// The arrows move by the months on show instead of one.
    pub paged_navigation: bool,
    /// Keeps the days of the months around each grid's own out of reach.
    pub disable_days_outside_month: bool,
    /// Takes the keyboard's focus when it first appears: the chosen date, today or the first one enabled.
    pub initial_focus: bool,
    disabled_date: Option<Rc<dyn Fn(Date) -> bool>>,
    unavailable_date: Option<Rc<dyn Fn(Date) -> bool>>,
}

impl Default for CalendarOptions {
    fn default() -> Self {
        Self {
            labels: CalendarLabels::default(),
            first_weekday: Weekday::Sunday,
            initial_month: None,
            min: None,
            max: None,
            disabled: false,
            readonly: false,
            prevent_deselect: false,
            fixed_weeks: true,
            number_of_months: 1,
            paged_navigation: false,
            disable_days_outside_month: false,
            initial_focus: false,
            disabled_date: None,
            unavailable_date: None,
        }
    }
}

impl CalendarOptions {
    /// Excludes matching dates from selection and keyboard focus, as the web's `isDateDisabled`.
    pub fn disable_dates(mut self, disable: impl Fn(Date) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(disable));
        self
    }

    /// Shows matching dates struck through: the focus reaches them and a press chooses nothing,
    /// as the web's `isDateUnavailable`.
    pub fn unavailable_dates(mut self, unavailable: impl Fn(Date) -> bool + 'static) -> Self {
        self.unavailable_date = Some(Rc::new(unavailable));
        self
    }

    fn allows(&self, date: Date) -> bool {
        !self.disabled
            && self.min.is_none_or(|min| date >= min)
            && self.max.is_none_or(|max| date <= max)
            && !self
                .disabled_date
                .as_ref()
                .is_some_and(|disabled| disabled(date))
    }

    fn unavailable(&self, date: Date) -> bool {
        self.unavailable_date.as_ref().is_some_and(|unavailable| unavailable(date))
    }

    /// Whether a press on `date` chooses it.
    fn chooses(&self, date: Date) -> bool {
        !self.readonly && self.allows(date) && !self.unavailable(date)
    }

    fn admits_month(&self, month: Date) -> bool {
        !self.disabled
            && self.min.is_none_or(|min| month.last_of_month() >= min)
            && self.max.is_none_or(|max| month <= max)
            && !matches!((self.min, self.max), (Some(min), Some(max)) if min > max)
    }

    fn clamp(&self, date: Date) -> Date {
        date.max(self.min.unwrap_or(Date::MIN))
            .min(self.max.unwrap_or(Date::MAX))
    }
}

/// What a completed range has to be, beside its two dates being chosen.
#[derive(Clone, Copy, Default)]
struct RangeRules {
    min_days: Option<u32>,
    max_days: Option<u32>,
    exclude_disabled: bool,
}

impl RangeRules {
    /// The web's `calendarRangeValid`.
    fn admit(&self, first: Date, last: Date, options: &CalendarOptions) -> bool {
        let days = i64::from((last - first).get_days()) + 1;
        if days < i64::from(self.min_days.unwrap_or(1)) || self.max_days.is_some_and(|most| days > i64::from(most)) {
            return false;
        }
        !self.exclude_disabled
            || (0..days).all(|day| {
                first
                    .checked_add(Span::new().days(day))
                    .is_ok_and(|date| options.allows(date) && !options.unavailable(date))
            })
    }
}

/// What a press on `date` leaves chosen, as the web's Calendar and RangeCalendar.
fn choose(value: KitDate, date: Date, options: &CalendarOptions, rules: &RangeRules) -> KitDate {
    let clears = !options.prevent_deselect;
    match value {
        KitDate::Single(current) => KitDate::Single((!(clears && current == Some(date))).then_some(date)),
        KitDate::Range(Some(start), None) if clears && start == date => KitDate::Range(None, None),
        // The second endpoint may also be earlier than the first one.
        KitDate::Range(Some(start), None) if rules.admit(start.min(date), start.max(date), options) => {
            KitDate::Range(Some(start.min(date)), Some(start.max(date)))
        }
        KitDate::Range(_, Some(end)) if clears && end == date => KitDate::Range(None, None),
        KitDate::Range(..) => KitDate::Range(Some(date), None),
    }
}

/// The calendar a picker of each size opens, as the web's `pickerCalendarSize`: a dense picker
/// opens a dense one, and `Sm` and `Md` the same.
pub(super) fn picker_calendar(picker: ControlSize) -> FieldSize {
    match picker {
        ControlSize::ThreeXs | ControlSize::TwoXs => FieldSize::Xs,
        ControlSize::Xs => FieldSize::Sm,
        ControlSize::Sm | ControlSize::Md => FieldSize::Md,
        ControlSize::Lg => FieldSize::Lg,
        ControlSize::Xl | ControlSize::TwoXl => FieldSize::Xl,
    }
}

/// The seven day squares of a calendar of `size`, side by side.
pub(super) fn week_width(a: &Appearance, size: FieldSize) -> Pixels {
    let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
    slots.day.resolve_height(a).unwrap_or_default() * 7.
}

/// RedDB's calendar for choosing one civil date.
#[derive(IntoElement)]
pub struct Calendar {
    grid: CalendarGrid,
}

impl Calendar {
    /// Creates a calendar with local selection and the supplied accessible name.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            grid: CalendarGrid::new(appearance, id.into(), label.into(), KitDate::Single(None)),
        }
    }

    /// The days, the names and the arrows together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.grid.size = size;
        self
    }

    /// Supplies the controlled value. Pass `None` to keep the selection empty.
    pub fn value(mut self, value: Option<Date>) -> Self {
        self.grid.controlled = Some(KitDate::Single(value));
        self
    }

    /// Sets locale and disabled dates, and optionally the initial visible month.
    pub fn options(mut self, options: CalendarOptions) -> Self {
        self.grid.options = options;
        self
    }

    /// The month the calendar opens on while no date is chosen, as the web's `placeholder`.
    pub fn placeholder(mut self, month: Date) -> Self {
        self.grid.options.initial_month = Some(month);
        self
    }

    /// Reports date activation. Activating an already selected day clears it.
    pub fn on_change(
        mut self,
        change: impl Fn(&Option<Date>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.grid.hears.change = Some(Rc::new(move |value, window, cx| {
            change(&value.start(), window, cx)
        }));
        self
    }

    /// Hears the first day of the month on show each time the user moves to another.
    pub fn on_placeholder_change(
        mut self,
        change: impl Fn(&Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.grid.hears.month = Some(Rc::new(move |month, window, cx| change(&month, window, cx)));
        self
    }

    /// Inside a picker's panel, which draws the edge and the inset. The chosen day stays chosen.
    pub(super) fn in_picker(mut self) -> Self {
        self.grid.look = Look::Picker;
        self.grid.options.prevent_deselect = true;
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.grid.render(window, cx)
    }
}

/// RedDB's calendar for choosing the two bounds of an inclusive range.
#[derive(IntoElement)]
pub struct RangeCalendar {
    grid: CalendarGrid,
}

impl RangeCalendar {
    /// Creates a range calendar with local selection and the supplied accessible name.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            grid: CalendarGrid::new(
                appearance,
                id.into(),
                label.into(),
                KitDate::Range(None, None),
            ),
        }
    }

    /// The days, the names and the arrows together, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.grid.size = size;
        self
    }

    /// Inside a picker's panel, which draws the edge and the inset.
    pub(super) fn in_picker(mut self) -> Self {
        self.grid.look = Look::Picker;
        self
    }

    /// Inside the period filter's panel: the seven columns divide its width, a month hides the days
    /// around it, and its weeks share one height, so the shortcuts follow the last dates.
    pub(crate) fn in_period_picker(mut self, two_months: bool) -> Self {
        self.grid.look = Look::Period { two_months };
        self.grid.options.prevent_deselect = true;
        self
    }

    /// Supplies a controlled range, including an incomplete selection.
    pub fn value(mut self, value: DateRange) -> Self {
        self.grid.controlled = Some(value.into_kit());
        self
    }

    /// Sets locale and disabled dates, and optionally the initial visible month.
    pub fn options(mut self, options: CalendarOptions) -> Self {
        self.grid.options = options;
        self
    }

    /// The month the calendar opens on while no date is chosen, as the web's `placeholder`.
    pub fn placeholder(mut self, month: Date) -> Self {
        self.grid.options.initial_month = Some(month);
        self
    }

    /// Fewest days in a complete range, both ends included. A shorter one starts over at the day pressed.
    pub fn min_days(mut self, days: u32) -> Self {
        self.grid.rules.min_days = Some(days);
        self
    }

    /// Most days in a complete range, both ends included. A longer one starts over at the day pressed.
    pub fn max_days(mut self, days: u32) -> Self {
        self.grid.rules.max_days = Some(days);
        self
    }

    /// Starts over at the day pressed when the range would hold a disabled or unavailable date.
    pub fn exclude_disabled(mut self, exclude: bool) -> Self {
        self.grid.rules.exclude_disabled = exclude;
        self
    }

    /// Reports the first bound and the completed range as the user chooses dates.
    pub fn on_change(
        mut self,
        change: impl Fn(&DateRange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.grid.hears.change = Some(Rc::new(move |value, window, cx| {
            change(&DateRange::from_kit(value), window, cx)
        }));
        self
    }

    /// Hears the range's start as it changes, and `None` when it is cleared.
    pub fn on_start_value_change(
        mut self,
        change: impl Fn(&Option<Date>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.grid.hears.start = Some(Rc::new(move |start, window, cx| change(&start, window, cx)));
        self
    }

    /// Hears the range's end as it changes, and `None` when it is cleared.
    pub fn on_end_value_change(
        mut self,
        change: impl Fn(&Option<Date>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.grid.hears.end = Some(Rc::new(move |end, window, cx| change(&end, window, cx)));
        self
    }

    /// Hears the first day of the month on show each time the user moves to another.
    pub fn on_placeholder_change(
        mut self,
        change: impl Fn(&Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.grid.hears.month = Some(Rc::new(move |month, window, cx| change(&month, window, cx)));
        self
    }
}

impl RenderOnce for RangeCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.grid.render(window, cx)
    }
}

/// Where a calendar stands, which decides its edge and how its months share the space.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Look {
    Framed,
    Picker,
    Period { two_months: bool },
}

/// Who hears what the user does.
#[derive(Clone, Default)]
struct Hears {
    change: Option<Change<KitDate>>,
    month: Option<Change<Date>>,
    start: Option<Change<Option<Date>>>,
    end: Option<Change<Option<Date>>>,
}

struct CalendarGrid {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: FieldSize,
    options: CalendarOptions,
    rules: RangeRules,
    initial: KitDate,
    controlled: Option<KitDate>,
    hears: Hears,
    look: Look,
}

struct CalendarMemory {
    calendar: Entity<KitState>,
    cursor: Option<Date>,
    preview: Option<Date>,
    /// The day the user chose last and how many were chosen, so it can answer once.
    picked: (Option<Date>, u64),
    focused_once: bool,
    focus: RovingFocus<Date>,
}

/// What a press or a key on this calendar needs, shared by every day of one render.
struct Session {
    memory: Entity<CalendarMemory>,
    options: CalendarOptions,
    rules: RangeRules,
    hears: Hears,
    /// The months on show.
    months: Vec<Date>,
}

impl CalendarGrid {
    fn new(appearance: &Appearance, id: ElementId, label: SharedString, initial: KitDate) -> Self {
        Self {
            appearance: appearance.clone(),
            id,
            label,
            size: FieldSize::Md,
            initial,
            options: CalendarOptions::default(),
            rules: RangeRules::default(),
            controlled: None,
            hears: Hears::default(),
            look: Look::Framed,
        }
    }

    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = self.options.clone();
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let framed = self.look == Look::Framed;
        let period = matches!(self.look, Look::Period { .. });
        let initial = self.controlled.unwrap_or(self.initial);
        let memory = window.use_keyed_state((self.id.clone(), "dates"), cx, |window, cx| {
            let calendar = cx.new(|cx| {
                let mut calendar = KitState::new(window, cx);
                calendar.apply_date(initial);
                let month = initial
                    .start()
                    .or(options.initial_month)
                    .unwrap_or_else(|| calendar.today());
                go_to(&mut calendar, options.clamp(month));
                calendar
            });
            CalendarMemory {
                calendar,
                cursor: None,
                preview: None,
                picked: (None, 0),
                focused_once: false,
                focus: RovingFocus::default(),
            }
        });
        let calendar = memory.read(cx).calendar.clone();
        if let Some(value) = self.controlled
            && calendar.read(cx).date() != value
        {
            calendar.update(cx, |calendar, _| {
                let month = displayed_month(calendar);
                calendar.apply_date(value);
                // Updating the value should not reset an explicitly browsed month.
                go_to(calendar, month);
            });
        }

        let model = calendar.read(cx);
        let month = displayed_month(model);
        let today = model.today();
        let value = model.date();
        let pending = matches!(value, KitDate::Range(Some(_), None));
        let candidate = memory.read(cx).preview.filter(|_| pending);
        let preview = value
            .start()
            .zip(candidate)
            .map(|(first, last)| DateRange::between(first, last).into_kit());
        let count = match self.look {
            Look::Period { two_months } => 1 + usize::from(two_months),
            _ => options.number_of_months.max(1),
        };
        let months: Vec<_> = (0..count as i64)
            .filter_map(|next| month.checked_add(Span::new().months(next)).ok())
            // The period filter leaves a second month out when none of its days can be chosen.
            .filter(|page| !period || *page == month || options.admits_month(*page))
            .collect();
        let pages: Vec<_> = months
            .iter()
            .map(|&month| {
                let start = i64::from(month.weekday().since(options.first_weekday));
                let days: Vec<_> = (0..42)
                    .map(|day| month.checked_add(Span::new().days(day - start)).ok())
                    .collect();
                let weeks = days
                    .iter()
                    .rposition(|date| date.is_some_and(|date| date.month() == month.month()))
                    .map_or(6, |last| last / 7 + 1);
                (month, days, weeks)
            })
            .collect();
        let enabled = pages
            .iter()
            .flat_map(|(month, days, _)| {
                days.iter()
                    .flatten()
                    .copied()
                    .filter(|date| date.month() == month.month() && options.allows(*date))
            })
            .collect::<Vec<_>>();
        let preferred = memory
            .read(cx)
            .cursor
            .filter(|date| enabled.contains(date))
            .or_else(|| value.start().filter(|date| enabled.contains(date)))
            .or_else(|| enabled.contains(&today).then_some(today));
        let focus = memory.read(cx).focus.prepare(enabled, preferred, cx);
        if options.initial_focus && !memory.read(cx).focused_once {
            memory.update(cx, |memory, _| memory.focused_once = true);
            if let Some(handle) = focus.stop().cloned() {
                window.defer(cx, move |window, cx| handle.focus(window, cx));
            }
        }

        let appearance = &self.appearance;
        let spatial = appearance.spatial();
        // The day, the weekday's name and the arrow are one square, a control step below the size.
        let side = slots.day.resolve_height(appearance).unwrap_or(spatial.control_height_sm());
        let glyph = slots.glyph.resolve_box(appearance).unwrap_or(spatial.icon_size_md());
        let day_role = slots.day.resolve_role(appearance).unwrap_or(appearance.label_role());
        // The web's `size-1 bottom-1` dot, half of it under a caption figure.
        let dot = px(if matches!(self.size, FieldSize::Xs | FieldSize::Sm) { 2. } else { 4. });
        let palette = appearance.palette();
        let edge = appearance.workspace_colors().edge.gpui();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let step = if options.paged_navigation { months.len() as i64 } else { 1 };
        let neighbour = |from: Option<&Date>, by: i64, to: i64| {
            from.and_then(|from| from.checked_add(Span::new().months(by)).ok())
                .filter(|next| options.admits_month(*next))
                .and_then(|_| month.checked_add(Span::new().months(to)).ok())
        };
        let previous = neighbour(months.first(), -1, -step);
        let next = neighbour(months.last(), 1, step);
        let session = Rc::new(Session {
            memory: memory.clone(),
            options: options.clone(),
            rules: self.rules,
            hears: self.hears.clone(),
            months: months.clone(),
        });
        // Four-, five- and six-week periods share one height, given to the actual dates.
        let week_count = pages.iter().map(|(_, _, weeks)| *weeks).max().unwrap_or(6);
        let week_height = if period { side * 6. / week_count as f32 } else { side };

        // The next month comes in from its side with its title, and the day just chosen pops.
        let title = months
            .iter()
            .map(|month| (options.labels.month_label)(*month).to_string())
            .collect::<Vec<_>>()
            .join(" – ");
        let page = i64::from(month.year()) * 12 + i64::from(month.month());
        let turn = motion::page_turn((self.id.clone(), "pages").into(), page, rtl, appearance, window, cx);
        let named = motion::text_arrival((self.id.clone(), "title").into(), &title, appearance, window, cx);
        let (picked, picks) = memory.read(cx).picked;
        let pop = motion::changed_scale(appearance, (self.id.clone(), "picked").into(), picks, window, cx);

        let heading = |name: &'static str, text: SharedString| {
            let slot = if period { &slots.title } else { &slots.heading };
            slot.apply_text(div(), appearance)
                .h_auto()
                .min_w_0()
                .id((self.id.clone(), name))
                .test_support()
                .role(Role::Status)
                .aria_label(text.clone())
                .when_some(named, |title, frame| title.relative().top(frame.offset).opacity(frame.opacity))
                .child(text)
                .into_any_element()
        };
        let back = || {
            self.navigation("previous", options.labels.previous_month, previous, !rtl, side, glyph, &session)
                .into_any_element()
        };
        let forth = || {
            self.navigation("next", options.labels.next_month, next, rtl, side, glyph, &session)
                .into_any_element()
        };
        let bar = |start: AnyElement, title: AnyElement, end: AnyElement| {
            slots.header.apply(div(), appearance).flex_row_dir(cx).child(start).child(title).child(end)
        };
        let grids = pages
            .iter()
            .enumerate()
            .map(|(index, (month, days, weeks))| {
                let headings = div()
                    .id("weekdays")
                    .role(Role::Row)
                    .flex_row_dir(cx)
                    .children((0..7).map(|index| {
                        let index =
                            (options.first_weekday.to_sunday_zero_offset() as usize + index) % 7;
                        slots
                            .head_cell
                            .apply(div(), appearance)
                            .id(index)
                            .role(Role::ColumnHeader)
                            .min_w_0()
                            .flex_1()
                            .text_color(palette.muted.gpui())
                            .child(options.labels.weekdays[index])
                    }));
                let shown = if period { week_count } else if options.fixed_weeks { 6 } else { *weeks };
                let weeks: Vec<_> = days
                    .chunks(7)
                    .take(shown)
                    .enumerate()
                    .map(|(row, week)| {
                        let row_start = (week_height * row as f32).round();
                        let row_end = (week_height * (row + 1) as f32).round();
                        let row_height = row_end - row_start;
                        div()
                            .id(("week", row))
                            .role(Role::Row)
                            .flex_row_dir(cx)
                            .children(week.iter().enumerate().map(|(column, date)| {
                                let cell = div()
                                    .id(column)
                                    .role(Role::GridCell)
                                    .flex()
                                    .flex_1()
                                    .min_w_0()
                                    .h(row_height);
                                let Some(date) = *date else {
                                    return cell.into_any_element();
                                };
                                let outside = date.month() != month.month();
                                if outside && period {
                                    return cell.into_any_element();
                                }
                                let disabled = !options.allows(date)
                                    || (outside && options.disable_days_outside_month);
                                let unavailable = options.unavailable(date);
                                let chooses = !disabled && options.chooses(date);
                                let selected = value.is_active(&date);
                                let in_range = value.is_in_range(&date);
                                let ink = if selected {
                                    palette.on_primary.gpui()
                                } else if outside {
                                    palette.muted.gpui()
                                } else {
                                    palette.ink.gpui()
                                };
                                let focus_color = appearance.workspace_colors().focus.gpui();
                                // A day drawn beside its own month is not the one the keys move to.
                                let name = if outside { format!("{date}-outside") } else { date.to_string() };
                                let button = Button::new((self.id.clone(), name))
                                    .accessibility_label((options.labels.day_label)(date))
                                    .aria_selected(selected || in_range)
                                    .disabled(disabled)
                                    .when_some(
                                        focus.target(date).filter(|_| !outside),
                                        |button, (handle, stop)| button.track_focus(handle).tab_stop(stop),
                                    )
                                    // Its own month holds the one the keyboard reaches.
                                    .when(outside, |button| button.tab_stop(false))
                                    .when(!disabled, |button| {
                                        let session = session.clone();
                                        button
                                            .when(chooses, |button| button.cursor_pointer())
                                            .when(!selected, |button| {
                                                button.hover(|style| style.bg(palette.hover.gpui()))
                                            })
                                            .focus_visible(move |style| motion::focus_ring(style, focus_color))
                                            .on_click(move |_, window, cx| session.activate(date, window, cx))
                                    })
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .h(row_height)
                                    .type_role(appearance, day_role)
                                    .font_weight(FontWeight::NORMAL)
                                    .rounded(appearance.radius())
                                    .text_color(ink)
                                    .when(in_range && !selected, |button| {
                                        button
                                            .bg(if period {
                                                palette.primary.gpui().opacity(0.25)
                                            } else {
                                                palette.selected.gpui()
                                            })
                                            .rounded(px(0.))
                                    })
                                    .when(
                                        in_range
                                            && value.start() == Some(date)
                                            && value.end() != Some(date),
                                        |button| button.rounded_e(px(0.), cx),
                                    )
                                    .when(
                                        in_range
                                            && value.end() == Some(date)
                                            && value.start() != Some(date),
                                        |button| button.rounded_s(px(0.), cx),
                                    )
                                    .when(
                                        !selected
                                            && preview
                                                .is_some_and(|range| range.is_in_range(&date)),
                                        |button| {
                                            button
                                                .bg(if period {
                                                    palette.primary.gpui().opacity(0.14)
                                                } else {
                                                    palette.hover.gpui()
                                                })
                                                .rounded(px(0.))
                                        },
                                    )
                                    .when(!selected && candidate == Some(date), |button| {
                                        button
                                            .border_1()
                                            .border_color(edge)
                                            .rounded(appearance.radius())
                                    })
                                    .when(selected, |button| {
                                        button.bg(palette.primary.gpui()).font_weight(
                                            if matches!(value, KitDate::Range(..)) {
                                                FontWeight::BOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            },
                                        )
                                    })
                                    // The web's states: a disabled day fades most, whatever else it is.
                                    .when(outside, |button| button.opacity(0.5))
                                    .when(unavailable, |button| button.line_through().opacity(0.6))
                                    .when(disabled, |button| button.opacity(0.35))
                                    // The fill grows around the figure, which stays in its place.
                                    .when(pop > 1. && selected && !outside && picked == Some(date), |button| {
                                        let reach = -row_height * ((pop - 1.) / 2.);
                                        button.child(
                                            div()
                                                .absolute()
                                                .top(reach)
                                                .bottom(reach)
                                                .left(reach)
                                                .right(reach)
                                                .rounded(appearance.radius())
                                                .bg(palette.primary.gpui()),
                                        )
                                    })
                                    .child(div().relative().child(date.day().to_string()))
                                    .when(today == date, |button| {
                                        button.child(
                                            div()
                                                .absolute()
                                                .bottom(dot)
                                                .left(gpui_kit::relative(0.5))
                                                .ml(-dot / 2.)
                                                .size(dot)
                                                .rounded_full()
                                                .bg(ink),
                                        )
                                    });
                                cell.when(pending && chooses, |cell| {
                                    let memory = memory.clone();
                                    cell.on_hover(move |over, _, cx| {
                                        let current = memory.read(cx).preview;
                                        if (*over && current != Some(date))
                                            || (!over && current == Some(date))
                                        {
                                            memory.update(cx, |memory, cx| {
                                                memory.preview = over.then_some(date);
                                                cx.notify();
                                            });
                                        }
                                    })
                                })
                                .aria_selected(selected || in_range)
                                .child(button)
                                .into_any_element()
                            }))
                    })
                    .collect();
                let name = (options.labels.month_label)(*month);
                let grid_id = ElementId::from((
                    self.id.clone(),
                    match index {
                        0 => SharedString::from("grid"),
                        1 => "next-grid".into(),
                        later => format!("grid-{later}").into(),
                    },
                ));
                let grid = div()
                    .id(grid_id)
                    .test_support()
                    .role(Role::Grid)
                    .aria_label(format!("{}, {}", self.label, name))
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(headings)
                    .children(weeks);
                (name, grid)
            })
            .collect::<Vec<_>>();

        let turned = |grids: Div| match turn {
            Some(frame) => grids.relative().left(frame.shift).opacity(frame.opacity),
            None => grids,
        };
        let content = if period {
            let last = grids.len().saturating_sub(1);
            let space = || div().size(side).into_any_element();
            div()
                .flex_row_dir(cx)
                .gap(spatial.gap_md())
                .children(grids.into_iter().enumerate().map(|(index, (name, grid))| {
                    let title = heading(if index == 0 { "month" } else { "next-month" }, name);
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .flex_1()
                        .gap(spatial.gap_sm())
                        .child(bar(
                            if index == 0 { back() } else { space() },
                            title,
                            if index == last { forth() } else { space() },
                        ))
                        .child(turned(div().flex().flex_col().min_w_0().child(grid)))
                }))
        } else {
            div()
                .flex()
                .flex_col()
                .gap(spatial.gap_sm())
                .child(bar(back(), heading("month", title.into()), forth()))
                .child(turned(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(slots.months.resolve_gap(appearance).unwrap_or_default())
                        .children(grids.into_iter().map(|(_, grid)| grid)),
                ))
        };
        let inset = slots.root.resolve_inset(appearance);
        content
            .id(self.id.clone())
            .test_support()
            .w(side * 7. + if framed { inset * 2. + px(2.) } else { px(0.) })
            .when(period, |root| root.w_full())
            .max_w_full()
            .font_family(appearance.sans_family())
            .text_color(palette.ink.gpui())
            .when(framed, |root| {
                root.p(inset)
                    .rounded(appearance.panel_radius())
                    .border_1()
                    .border_color(palette.border_muted().gpui())
                    .bg(palette.canvas.gpui())
            })
            .on_key_down(move |event, window, cx| {
                let Some(from) = focus.focused_id(window) else {
                    return;
                };
                let Some(to) = key_target(from, event, &session.options, rtl) else {
                    return;
                };
                session.move_to(to, window, cx);
                cx.stop_propagation();
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn navigation(
        &self,
        id: &str,
        label: &str,
        month: Option<Date>,
        left: bool,
        side: Pixels,
        glyph: Pixels,
        session: &Rc<Session>,
    ) -> Button {
        let appearance = &self.appearance;
        let focus = appearance.workspace_colors().focus.gpui();
        let hover = appearance.palette().hover.gpui();
        let icon = if left {
            IconName::ChevronLeft
        } else {
            IconName::ChevronRight
        };
        Button::new((self.id.clone(), id))
            .accessibility_label(label.to_owned())
            .disabled(month.is_none())
            .size(side)
            .flex_none()
            .rounded(appearance.radius())
            .text_color(appearance.palette().muted.gpui())
            .when(month.is_none(), |button| button.opacity(0.5))
            .when_some(month, |button, month| {
                let session = session.clone();
                button
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| motion::focus_ring(style, focus))
                    .on_click(move |_, window, cx| {
                        session.memory.update(cx, |memory, _| {
                            memory.cursor = Some(month);
                            memory.preview = None;
                        });
                        session.show(month, window, cx);
                    })
            })
            .child(icon.render(glyph))
    }
}

impl Session {
    /// Puts `month` on show, first of the months drawn, and says so when it was not.
    fn show(&self, month: Date, window: &mut Window, cx: &mut App) {
        let month = month.first_of_month();
        self.memory.update(cx, |memory, cx| {
            memory.calendar.update(cx, |state, _| go_to(state, month));
            cx.notify();
        });
        if self.months.first() != Some(&month)
            && let Some(hear) = &self.hears.month
        {
            hear(month, window, cx);
        }
    }

    /// Takes the keyboard to `date`, turning to its month when it is not on show.
    fn move_to(&self, date: Date, window: &mut Window, cx: &mut App) {
        self.memory.update(cx, |memory, cx| {
            memory.cursor = Some(date);
            memory.preview = Some(date).filter(|date| self.options.chooses(*date));
            memory.focus.ensure_target(date, cx).focus(window, cx);
            cx.notify();
        });
        if !self.months.contains(&date.first_of_month()) {
            self.show(date, window, cx);
        }
    }

    /// A press on `date`: what it leaves chosen, and who hears it.
    fn activate(&self, date: Date, window: &mut Window, cx: &mut App) {
        if !self.options.chooses(date) {
            return;
        }
        let (before, value) = self.memory.update(cx, |memory, cx| {
            memory.cursor = Some(date);
            memory.preview = None;
            let (before, value) = memory.calendar.update(cx, |calendar, _| {
                let month = displayed_month(calendar);
                let before = calendar.date();
                let value = choose(before, date, &self.options, &self.rules);
                calendar.apply_date(value);
                go_to(calendar, month);
                (before, value)
            });
            if value.is_active(&date) {
                memory.picked = (Some(date), memory.picked.1 + 1);
            }
            // The day in its own month holds the focus, wherever it was pressed.
            memory.focus.ensure_target(date, cx).focus(window, cx);
            cx.notify();
            (before, value)
        });
        // A day of the month before or after takes the calendar there.
        if !self.months.contains(&date.first_of_month()) {
            self.show(date, window, cx);
        }
        if let Some(hear) = &self.hears.change {
            hear(value, window, cx);
        }
        if let Some(hear) = self.hears.start.as_ref().filter(|_| before.start() != value.start()) {
            hear(value.start(), window, cx);
        }
        if let Some(hear) = self.hears.end.as_ref().filter(|_| before.end() != value.end()) {
            hear(value.end(), window, cx);
        }
    }
}

fn displayed_month(state: &KitState) -> Date {
    jiff::civil::date(state.current_year() as i16, state.current_month() as i8, 1)
}

fn go_to(state: &mut KitState, date: Date) {
    state.select_year(date.year().into());
    state.select_month(date.month() as u8);
}

fn key_target(
    from: Date,
    event: &KeyDownEvent,
    options: &CalendarOptions,
    rtl: bool,
) -> Option<Date> {
    let modifiers = event.keystroke.modifiers;
    let key = event.keystroke.key.as_str();
    if modifiers.control
        || modifiers.alt
        || modifiers.platform
        || (modifiers.shift && !matches!(key, "pageup" | "pagedown"))
    {
        return None;
    }
    let edge = i64::from(from.weekday().since(options.first_weekday));
    let (span, direction) = match key {
        "left" => (
            Span::new().days(if rtl { 1 } else { -1 }),
            if rtl { 1 } else { -1 },
        ),
        "right" => (
            Span::new().days(if rtl { -1 } else { 1 }),
            if rtl { -1 } else { 1 },
        ),
        "up" => (Span::new().days(-7), -1),
        "down" => (Span::new().days(7), 1),
        "home" => (Span::new().days(-edge), 1),
        "end" => (Span::new().days(6 - edge), -1),
        "pageup" if modifiers.shift => (Span::new().years(-1), -1),
        "pagedown" if modifiers.shift => (Span::new().years(1), 1),
        "pageup" => (Span::new().months(-1), -1),
        "pagedown" => (Span::new().months(1), 1),
        _ => return None,
    };
    let first = from.saturating_add(Span::new().days(-edge));
    let last = first.saturating_add(Span::new().days(6));
    let mut next = options.clamp(from.saturating_add(span));
    for _ in 0..366 {
        if matches!(key, "home" | "end") && !(first..=last).contains(&next) {
            return None;
        }
        if options.allows(next) {
            return (next != from).then_some(next);
        }
        next = next.checked_add(Span::new().days(direction)).ok()?;
        if next != options.clamp(next) {
            return None;
        }
    }
    None
}
