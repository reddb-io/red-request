use super::{
    Align, Calendar, CalendarOptions, Date, DateField, DateRange, DateRangeField, FieldSize, InputSize, Placement, Popover,
    RangeCalendar,
};
use super::calendar::{picker_calendar, week_width};
use super::inputs::RangeFeedback;
use crate::Appearance;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce,
    SharedString, Styled as _, TestSupportExt as _, Window, base::LogicalStyledExt as _, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

type Change<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// The panel around one month of `size`: seven day squares in the Popover's inset and edge, the
/// web's `w-fit` content.
fn panel_width(a: &Appearance, size: FieldSize) -> Pixels {
    week_width(a, size) + a.spatial().inset_md() * 2. + px(2.)
}

/// Where the calendar's panel opens, passed on to the Popover.
#[derive(Clone, Copy, Default)]
struct PanelPlace {
    side: Option<Placement>,
    align: Option<Align>,
    side_offset: Option<Pixels>,
    collision_padding: Option<Pixels>,
}

impl PanelPlace {
    fn apply(self, popup: Popover) -> Popover {
        popup
            .when_some(self.side, Popover::side)
            .when_some(self.align, Popover::align)
            .when_some(self.side_offset, Popover::side_offset)
            .when_some(self.collision_padding, Popover::collision_padding)
    }
}

/// The web's picker row: the typed field takes the width and the trigger sits at its
/// end, on the field's last line, or under it where the row cannot hold both.
fn picker_row(
    a: &Appearance,
    id: ElementId,
    field: impl IntoElement,
    basis: Option<Pixels>,
    trigger: impl IntoElement,
    cx: &App,
) -> AnyElement {
    div()
        .id(id)
        .test_support()
        .w_full()
        .min_w_0()
        .flex_row_dir(cx)
        .flex_wrap()
        .items_end()
        .gap(a.spatial().gap_sm())
        .font_family(a.sans_family())
        .child(
            div()
                .flex_1()
                .when_some(basis, |field, basis| field.flex_basis(basis).min_w_0())
                .child(field),
        )
        .child(div().flex_none().child(trigger))
        .into_any_element()
}

/// A date typed in a [`DateField`] or picked in a named calendar popover, as the web's
/// DatePicker.
#[derive(IntoElement)]
pub struct DatePicker {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    calendar_label: SharedString,
    trigger_label: SharedString,
    value: Option<Option<Date>>,
    open: Option<bool>,
    on_open_change: Option<Change<bool>>,
    options: CalendarOptions,
    place: PanelPlace,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
    on_change: Option<Change<Option<Date>>>,
}

impl DatePicker {
    /// Creates a picker with a visible field label, an open button and a named calendar.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        trigger_label: impl Into<SharedString>,
        calendar_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            trigger_label: trigger_label.into(),
            calendar_label: calendar_label.into(),
            value: None,
            open: None,
            on_open_change: None,
            options: CalendarOptions::default(),
            place: PanelPlace::default(),
            help: None,
            error: None,
            required: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Size of the segments and the trigger, `ThreeXs` to `TwoXl`, matching Input's; the label, the help, the error and the
    /// calendar step with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
    }

    /// Supplies the current civil date. The application owns persistence.
    pub fn value(mut self, value: Option<Date>) -> Self {
        self.value = Some(value);
        self
    }

    /// Controls whether the calendar is visible. Omitting this uses local open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports opening and dismissal, including dismissal after a date is picked.
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// The month the calendar opens on while no date is chosen, as the web's `placeholder`.
    pub fn placeholder(mut self, month: Date) -> Self {
        self.options.initial_month = Some(month);
        self
    }

    /// Sets localization, bounds and other date availability.
    pub fn options(mut self, options: CalendarOptions) -> Self {
        self.options = options;
        self
    }

    /// The side of the trigger the calendar opens on; collision handling may flip it. `Bottom` by default.
    pub fn side(mut self, side: Placement) -> Self {
        self.place.side = Some(side);
        self
    }

    /// Aligns the calendar along its side. `Start` by default.
    pub fn align(mut self, align: Align) -> Self {
        self.place.align = Some(align);
        self
    }

    /// The calendar's distance from the trigger. The region's `gap-md` by default.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.place.side_offset = Some(offset);
        self
    }

    /// The calendar's safe distance from the window's edges. The region's `gap-md` by default.
    pub fn collision_padding(mut self, padding: Pixels) -> Self {
        self.place.collision_padding = Some(padding);
        self
    }

    /// Supporting text under the field, as the web's `help`.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The current validation error, marking every segment invalid, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the field required, with the announcement the Field reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Disables the field and its calendar, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hears each date typed or picked, and `None` while the segments make none. A picked
    /// date also closes the calendar. Store it in the owning view.
    pub fn on_change(mut self, change: impl Fn(&Option<Date>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.clone();
        let stored =
            window.use_keyed_state((self.id.clone(), "selected-date"), cx, |_, _| None::<Date>);
        let current = self.value.unwrap_or(*stored.read(cx));
        let uncontrolled = self.value.is_none();
        let change = self.on_change;
        let choose: Rc<dyn Fn(Option<Date>, &mut Window, &mut App)> = Rc::new(move |value, window, cx| {
            if uncontrolled {
                stored.update(cx, |stored, cx| {
                    *stored = value;
                    cx.notify();
                });
            }
            if let Some(change) = &change {
                change(&value, window, cx);
            }
        });
        let typed = choose.clone();
        let mut field = DateField::new(&a, (self.id.clone(), "field"), current)
            .label(self.label)
            .disabled(self.disabled)
            .on_change(move |value, window, cx| typed(value, window, cx));
        if let Some(help) = self.help {
            field = field.help(help);
        }
        if let Some(error) = self.error {
            field = field.error(error);
        }
        if let Some(required) = self.required {
            field = field.required(required);
        }
        let calendar_id = ElementId::from((self.id.clone(), "calendar"));
        let (popup, options) = (a.clone(), self.options);
        let size = picker_calendar(a.control_size());
        let trigger = Popover::new(
            &a,
            (self.id.clone(), "picker"),
            self.trigger_label,
            self.calendar_label.clone(),
        )
        .panel_width(panel_width(&a, size))
        .disabled(self.disabled || options.disabled)
        .when_some(self.open, |popup, open| popup.open(open))
        .when_some(self.on_open_change, |popup, change| {
            popup.on_open_change(move |open, window, cx| change(open, window, cx))
        })
        .content(move |panel, _, _| {
            Calendar::new(&popup, calendar_id, self.calendar_label)
                .size(size)
                .value(current)
                .options(options)
                .in_picker()
                .on_change(move |value, window, cx| {
                    if value.is_some() {
                        choose(*value, window, cx);
                        panel.dismiss(window, cx);
                    }
                })
        });
        picker_row(&a, self.id, field, None, self.place.apply(trigger), cx)
    }
}

/// A date range typed in a [`DateRangeField`] or picked in a calendar popover, as the
/// web's DateRangePicker. The caller can control the range or let the picker retain it.
/// Completing both ends in the calendar dismisses it.
#[derive(IntoElement)]
pub struct DateRangePicker {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    start_label: SharedString,
    end_label: SharedString,
    trigger_label: Option<SharedString>,
    calendar_label: Option<SharedString>,
    value: Option<DateRange>,
    open: Option<bool>,
    on_open_change: Option<Change<bool>>,
    options: CalendarOptions,
    place: PanelPlace,
    days: (Option<u32>, Option<u32>),
    feedback: RangeFeedback,
    on_change: Option<Change<DateRange>>,
}

impl DateRangePicker {
    /// Creates a picker whose visible `label` names the pair of fields and its calendar.
    pub fn new(a: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: a.clone(),
            id: id.into(),
            label: label.into(),
            start_label: "Start date".into(),
            end_label: "End date".into(),
            trigger_label: None,
            calendar_label: None,
            value: None,
            open: None,
            on_open_change: None,
            options: CalendarOptions::default(),
            place: PanelPlace::default(),
            days: (None, None),
            feedback: RangeFeedback::new("End date cannot be before start date."),
            on_change: None,
        }
    }

    /// Size of the segments and the trigger, `ThreeXs` to `TwoXl`, matching Input's; the legend, the labels, the help, the error and the calendar step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
    }

    /// The visible label of the first field, "Start date" by default.
    pub fn start_label(mut self, label: impl Into<SharedString>) -> Self {
        self.start_label = label.into();
        self
    }

    /// The visible label of the second field, "End date" by default.
    pub fn end_label(mut self, label: impl Into<SharedString>) -> Self {
        self.end_label = label.into();
        self
    }

    /// The open button's text, "Choose" and the label by default.
    pub fn trigger_label(mut self, label: impl Into<SharedString>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    /// The calendar's accessible name, the picker's label by default.
    pub fn calendar_label(mut self, label: impl Into<SharedString>) -> Self {
        self.calendar_label = Some(label.into());
        self
    }

    /// Supplies the current range. The application owns persistence.
    pub fn value(mut self, value: DateRange) -> Self {
        self.value = Some(value);
        self
    }

    /// Controls whether the calendar is visible. Omitting this uses local open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports opening and dismissal, including dismissal after a range is completed.
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// The month the calendar opens on while no date is chosen, as the web's `placeholder`.
    pub fn placeholder(mut self, month: Date) -> Self {
        self.options.initial_month = Some(month);
        self
    }

    /// Sets localization, bounds and other date availability.
    pub fn options(mut self, options: CalendarOptions) -> Self {
        self.options = options;
        self
    }

    /// The side of the trigger the calendar opens on; collision handling may flip it. `Bottom` by default.
    pub fn side(mut self, side: Placement) -> Self {
        self.place.side = Some(side);
        self
    }

    /// Aligns the calendar along its side. `Start` by default.
    pub fn align(mut self, align: Align) -> Self {
        self.place.align = Some(align);
        self
    }

    /// The calendar's distance from the trigger. The region's `gap-md` by default.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.place.side_offset = Some(offset);
        self
    }

    /// The calendar's safe distance from the window's edges. The region's `gap-md` by default.
    pub fn collision_padding(mut self, padding: Pixels) -> Self {
        self.place.collision_padding = Some(padding);
        self
    }

    /// Fewest days in a complete range, both ends included. A shorter one starts over at the day pressed.
    pub fn min_days(mut self, days: u32) -> Self {
        self.days.0 = Some(days);
        self
    }

    /// Most days in a complete range, both ends included. A longer one starts over at the day pressed.
    pub fn max_days(mut self, days: u32) -> Self {
        self.days.1 = Some(days);
        self
    }

    /// Supporting text under the pair, as the web's `help`. Shown under a labelled range.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.feedback.help = Some(help.into());
        self
    }

    /// What is said when the end comes before the start, as the web's `rangeError`.
    pub fn range_error(mut self, message: impl Into<SharedString>) -> Self {
        self.feedback.range_error = message.into();
        self
    }

    /// Marks both fields required, with the announcement each reads, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.feedback.required = Some(announcement.into());
        self
    }

    /// Disables both fields, as the web's `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.feedback.disabled = disabled;
        self
    }

    /// Hears both ends after each edit, and in the calendar the first one immediately,
    /// then both on completion.
    pub fn on_change(mut self, f: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance;
        let stored =
            window.use_keyed_state((self.id.clone(), "range"), cx, |_, _| DateRange::default());
        let current = self.value.unwrap_or(*stored.read(cx));
        let uncontrolled = self.value.is_none();
        let change = self.on_change;
        let choose: Change<DateRange> = Rc::new(move |range, window, cx| {
            if uncontrolled {
                stored.update(cx, |stored, cx| {
                    *stored = *range;
                    cx.notify();
                });
            }
            if let Some(change) = &change {
                change(range, window, cx);
            }
        });
        let typed = choose.clone();
        let disabled = self.feedback.disabled;
        let field = DateRangeField::new(&a, (self.id.clone(), "field"), current)
            .labels(self.label.clone(), self.start_label, self.end_label)
            .feedback(self.feedback)
            .on_change(move |range, window, cx| typed(range, window, cx));
        let calendar_id = ElementId::from((self.id.clone(), "calendar"));
        let calendar_label = self.calendar_label.unwrap_or_else(|| self.label.clone());
        let trigger_label = self
            .trigger_label
            .unwrap_or_else(|| format!("Choose {}", self.label).into());
        let (popup, options) = (a.clone(), self.options);
        let size = picker_calendar(a.control_size());
        let (fewest, most) = self.days;
        let trigger = Popover::new(&a, (self.id.clone(), "picker"), trigger_label, calendar_label.clone())
            .panel_width(panel_width(&a, size))
            .disabled(disabled || options.disabled)
            .when_some(self.open, |popup, open| popup.open(open))
            .when_some(self.on_open_change, |popup, change| {
                popup.on_open_change(move |open, window, cx| change(open, window, cx))
            })
            .content(move |panel, _, _| {
                RangeCalendar::new(&popup, calendar_id, calendar_label)
                    .size(size)
                    .options(options)
                    .value(current)
                    .in_picker()
                    .when_some(fewest, RangeCalendar::min_days)
                    .when_some(most, RangeCalendar::max_days)
                    .on_change(move |range, window, cx| {
                        choose(range, window, cx);
                        if range.start.is_some() && range.end.is_some() {
                            panel.dismiss(window, cx);
                        }
                    })
            });
        // The pair stacks in a narrow row, so it asks for one date's segments as its
        // basis: where the row cannot hold that and the trigger, the trigger wraps below.
        let basis = a.control_height(None).max(a.spatial().control_height_sm()) * 7.;
        picker_row(&a, self.id, field, Some(basis), self.place.apply(trigger), cx)
    }
}
