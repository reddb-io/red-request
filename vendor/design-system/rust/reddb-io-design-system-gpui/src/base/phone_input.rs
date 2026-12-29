//! The web's PhoneInput (`PhoneInput.tsx`, `core/phone-input.ts`): a searchable
//! country choice that reads as the flag and calling code, beside the number.
//! Search matches the country's name, ISO code and calling code. The number is
//! written as its country writes it while it is typed, from the same numbering
//! plans the web formats with (`phone_format`); an international number typed or
//! pasted with its `+` picks its country. The value is reported as
//! `+<calling code><national number>`, and as empty while no digit is entered.

use super::phone_countries::{PHONE_COUNTRIES, PhoneCountryRow};
use super::phone_format::{PhoneReading, phone_caret, phone_digit_count, phone_reading, phone_separator_deletion};
use super::{Combobox, Field, Input, InputSize, InputVariant, SelectOption};
use crate::Appearance;
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Subscription, Window,
    component::input::{Backspace, Delete, InputEvent, InputState},
    div,
};
use std::rc::Rc;

type Report = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The table row for an ISO country code.
pub(crate) fn phone_country(country: &str) -> Option<&'static PhoneCountryRow> {
    PHONE_COUNTRIES.iter().find(|row| row.country == country)
}

/// The web's `phoneFlag`: the country's regional indicator pair. Decorative;
/// the choice also names the calling code, and its accessible name the country.
pub(crate) fn phone_flag(country: &str) -> String {
    country
        .chars()
        .filter_map(|letter| char::from_u32(0x1F1E6 + (letter as u32).checked_sub('A' as u32)?))
        .collect()
}

/// A number read as the web's `phoneState` reads it, its country one of the table's rows.
fn read_number(text: &str, fallback: &'static str) -> PhoneReading {
    let mut reading = phone_reading(text, fallback);
    reading.country = phone_country(reading.country).map_or(fallback, |row| row.country);
    reading
}

/// The choice's label, as the web option's: the flag and the calling code.
fn option_label(row: &PhoneCountryRow) -> String {
    format!("{} +{}", phone_flag(row.country), row.code)
}

/// The web's `phoneOptions`: the allowed countries, and the current one shown
/// disabled when a pasted number belongs to a country outside the list.
fn options(allowed: &[&'static PhoneCountryRow], current: &str) -> Vec<SelectOption> {
    let option = |row: &PhoneCountryRow| {
        SelectOption::new(row.country, option_label(row))
            .description(row.name)
            .keywords([row.country, row.code])
    };
    let mut options: Vec<_> = allowed.iter().map(|row| option(row)).collect();
    if !allowed.iter().any(|row| row.country == current) {
        options.extend(phone_country(current).map(|row| option(row).disabled(true)));
    }
    options
}

/// One PhoneInput's country choice and number, kept across renders.
struct PhoneEntry {
    countries: Combobox,
    number: Entity<InputState>,
    allowed: Vec<&'static PhoneCountryRow>,
    country: &'static str,
    /// The value last reported, so an edit that leaves it unchanged is not reported.
    published: String,
    /// The caller's value last seen, so only the caller's own changes reset the number.
    seen: String,
    report: Option<Report>,
    report_country: Option<Report>,
    _subscriptions: Vec<Subscription>,
}

impl PhoneEntry {
    fn new(
        appearance: &Appearance,
        allowed: Vec<&'static PhoneCountryRow>,
        country: &'static str,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let reading = read_number(value, country);
        let countries = Combobox::new(appearance, options(&allowed, reading.country), window, cx);
        countries.selection().set_value(Some(reading.country), window, cx);
        let number = cx.new(|cx| InputState::new(window, cx));
        number.update(cx, |input, cx| input.set_value(reading.display.clone(), window, cx));
        let chosen = countries.selection().on_change(window, cx, |entry, country, window, cx| {
            if let Some(country) = country {
                entry.choose(country, window, cx);
            }
        });
        let typed = cx.subscribe_in(&number, window, |entry, _, event, window, cx| {
            if let InputEvent::Change = event {
                let (text, caret) = {
                    let input = entry.number.read(cx);
                    (input.value(), input.cursor())
                };
                entry.edit(&text, Some(phone_digit_count(&text[..caret.min(text.len())])), window, cx);
            }
        });
        Self {
            countries,
            number,
            allowed,
            country: reading.country,
            published: reading.value,
            seen: value.to_string(),
            report: None,
            report_country: None,
            _subscriptions: vec![chosen, typed],
        }
    }

    /// A country chosen in the list: the number is read again under it, and
    /// focus returns to the number, as the web's `onValueChange`.
    fn choose(&mut self, country: &SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.allowed.iter().find(|row| row.country == country.as_ref()) else {
            return;
        };
        let previous = self.country;
        self.country = row.country;
        let text = self.number.read(cx).value();
        self.edit(&text, None, window, cx);
        if self.country != previous {
            self.options(window, cx);
            if let Some(report) = self.report_country.clone() {
                report(self.country, window, cx);
            }
        }
        self.number.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Typed or pasted text, with `digits` digits before the caret (`None` puts
    /// it at the end): the number is written as its country writes it with the
    /// caret after the same digits, as the web's `bindPhoneEditing`; an
    /// international number moves to its own country; the value is reported
    /// when it changes.
    fn edit(&mut self, text: &str, digits: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let reading = read_number(text, self.country);
        if reading.country != self.country {
            self.country = reading.country;
            self.options(window, cx);
            if let Some(report) = self.report_country.clone() {
                report(self.country, window, cx);
            }
        }
        if self.number.read(cx).value().as_ref() != reading.display {
            let caret = phone_caret(&reading.display, digits.unwrap_or(usize::MAX));
            self.number.update(cx, |input, cx| {
                input.set_value(reading.display.clone(), window, cx);
                input.set_selected_range(caret..caret, cx);
            });
        }
        if reading.value != self.published {
            self.published = reading.value;
            if let Some(report) = self.report.clone() {
                report(&self.published, window, cx);
            }
        }
    }

    /// Backspace or Delete on an auto-inserted separator takes the adjacent
    /// digit instead, as the web's `phoneSeparatorDeletion`; false leaves the key to the field.
    fn delete_separator(&mut self, backward: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (display, range) = {
            let input = self.number.read(cx);
            (input.value().to_string(), input.selected_range())
        };
        if !range.is_empty() {
            return false;
        }
        let Some((text, digits)) = phone_separator_deletion(&display, backward, range.start.min(display.len())) else {
            return false;
        };
        self.edit(&text, Some(digits), window, cx);
        true
    }

    /// Shows the current country in the trigger, with a disabled row for one outside the list.
    fn options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selection = self.countries.selection();
        selection.set_options(options(&self.allowed, self.country), window, cx);
        selection.set_value(Some(self.country), window, cx);
    }

    /// Takes the caller's value when the caller changed it, not when it only
    /// echoes an edit already reported.
    fn sync(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        if value == self.seen {
            return;
        }
        self.seen = value.to_string();
        if value == self.published {
            return;
        }
        let reading = read_number(value, self.country);
        self.published = reading.value;
        self.number.update(cx, |input, cx| input.set_value(reading.display, window, cx));
        if reading.country != self.country {
            self.country = reading.country;
            self.options(window, cx);
        }
    }
}

/// A phone number with its country: a searchable country choice that reads as
/// the flag and calling code, beside the number, as the web's PhoneInput.
#[derive(IntoElement)]
pub struct PhoneInput {
    appearance: Appearance,
    id: ElementId,
    country: Option<SharedString>,
    dial_code: SharedString,
    countries: Option<Vec<SharedString>>,
    value: SharedString,
    label: Option<SharedString>,
    country_label: SharedString,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    disabled: bool,
    on_change: Option<Report>,
    on_country_change: Option<Report>,
}

impl PhoneInput {
    /// A number starting in the main country for `dial_code` (`"+1"` is the
    /// United States); `country` names one directly. `value` is an
    /// international (`+12015550123`) or national number.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        dial_code: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            country: None,
            dial_code: dial_code.into(),
            countries: None,
            value: value.into(),
            label: None,
            country_label: "Country".into(),
            help: None,
            error: None,
            required: None,
            disabled: false,
            on_change: None,
            on_country_change: None,
        }
    }

    /// Size of the country and the number, `ThreeXs` to `TwoXl`, matching Input's; the label, the help and the error step
    /// with it. A `ControlSize` converts; unset follows the region's control size.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.appearance = self.appearance.with_control_size(size.into().into());
        self
    }

    /// The visible label stacked over the control, as the web's `label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The starting country by ISO code, as the web's `defaultCountry`; it wins over the dial code.
    pub fn country(mut self, country: impl Into<SharedString>) -> Self {
        self.country = Some(country.into());
        self
    }

    /// The countries offered, by ISO code, as the web's `countries`. Unknown codes
    /// are skipped; an empty or unknown list offers every country.
    pub fn countries(mut self, countries: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.countries = Some(countries.into_iter().map(Into::into).collect());
        self
    }

    /// The country choice's accessible name before the country's own, as the web's `countryLabel`.
    pub fn country_label(mut self, label: impl Into<SharedString>) -> Self {
        self.country_label = label.into();
        self
    }

    /// Guidance under the control, as the web's `help`.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// A validation message under the control, edging the number in danger, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the label required, with its spoken equivalent, as the web's `required`.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Prevents choosing a country or editing the number.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Reports the international value (`+12015550123`) after each edit that
    /// changes it, and an empty string once no digit is left.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Reports the ISO code of a country chosen in the list or taken from a pasted number.
    pub fn on_country_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_country_change = Some(Rc::new(handler));
        self
    }

    fn allowed(&self) -> Vec<&'static PhoneCountryRow> {
        let allowed: Vec<_> = self
            .countries
            .iter()
            .flatten()
            .filter_map(|country| phone_country(country))
            .collect();
        if allowed.is_empty() { PHONE_COUNTRIES.iter().collect() } else { allowed }
    }

    fn starting_country(&self, allowed: &[&'static PhoneCountryRow]) -> &'static str {
        let code = self.dial_code.trim_start_matches('+');
        let wanted = match &self.country {
            Some(country) => phone_country(country),
            None => PHONE_COUNTRIES.iter().find(|row| row.code == code && row.main),
        };
        // As the web: a country outside the list starts on the list's first.
        match wanted.filter(|row| allowed.iter().any(|allowed| allowed.country == row.country)) {
            Some(row) => row.country,
            None => allowed[0].country,
        }
    }
}

impl RenderOnce for PhoneInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.clone();
        let s = a.spatial();
        let allowed = self.allowed();
        let starting = self.starting_country(&allowed);
        let value = self.value.to_string();
        let entry = window.use_keyed_state((self.id.clone(), "phone"), cx, {
            let a = a.clone();
            let value = value.clone();
            move |window, cx| PhoneEntry::new(&a, allowed, starting, &value, window, cx)
        });
        entry.update(cx, |entry, cx| {
            entry.report = self.on_change.clone();
            entry.report_country = self.on_country_change.clone();
            entry.sync(&value, window, cx);
        });
        let (number, country) = {
            let entry = entry.read(cx);
            (entry.number.clone(), entry.country)
        };
        let name = phone_country(country).map_or(country, |row| row.name);
        let label = self.label.clone().unwrap_or_else(|| "Phone".into());
        let invalid = self.error.is_some();
        let trigger = entry
            .read(cx)
            .countries
            .render(&a, (self.id.clone(), "country"), format!("{}: {name}", self.country_label))
            .inline(true)
            .clearable(false)
            .disabled(self.disabled);
        // The web's row: the country as wide as its value, the number the rest.
        let row = div()
            .flex()
            .flex_row()
            .items_start()
            .min_w_0()
            .gap(s.gap_sm())
            .child(div().flex_none().child(trigger))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    // The Input binds Backspace and Delete to its own actions, which
                    // run before any key listener, so the separator rule takes them first.
                    .capture_action({
                        let entry = entry.clone();
                        move |_: &Backspace, window, cx| {
                            if entry.update(cx, |entry, cx| entry.delete_separator(true, window, cx)) {
                                cx.stop_propagation();
                            }
                        }
                    })
                    .capture_action({
                        let entry = entry.clone();
                        move |_: &Delete, window, cx| {
                            if entry.update(cx, |entry, cx| entry.delete_separator(false, window, cx)) {
                                cx.stop_propagation();
                            }
                        }
                    })
                    .child(
                    Input::new(&a, (self.id.clone(), "number"), &number, label.clone())
                        // The web's number is the bare outline recipe at every Density.
                        .variant(InputVariant::Outline)
                        .numeric(true)
                        .invalid(invalid)
                        .disabled(self.disabled),
                ),
            );
        if self.label.is_none() {
            return row.into_any_element();
        }
        let mut field = Field::new(&a, self.id, label);
        if let Some(help) = self.help {
            field = field.help(help);
        }
        if let Some(error) = self.error {
            field = field.error(error);
        }
        if let Some(required) = self.required {
            field = field.required(required);
        }
        field.control(number.focus_handle(cx), row)
    }
}

#[cfg(test)]
mod tests {
    use super::{phone_flag, read_number};

    fn read(text: &str, fallback: &'static str) -> (&'static str, String, String) {
        let reading = read_number(text, fallback);
        (reading.country, reading.display, reading.value)
    }

    #[test]
    fn reads_national_and_international_numbers_as_the_web_does() {
        assert_eq!(read("", "US"), ("US", "".into(), "".into()));
        assert_eq!(read("+", "US"), ("US", "+".into(), "".into()));
        assert_eq!(read("2015550123", "US"), ("US", "(201) 555-0123".into(), "+12015550123".into()));
        assert_eq!(read("11 91234-5678", "BR"), ("BR", "(11) 91234-5678".into(), "+5511912345678".into()));
        // A pasted international number keeps its own code and picks its country.
        assert_eq!(read("+44 20 7946 0958", "US"), ("GB", "020 7946 0958".into(), "+442079460958".into()));
        // A shared code's country is told by the number.
        assert_eq!(read("+1 416 555 0123", "GB"), ("CA", "(416) 555-0123".into(), "+14165550123".into()));
    }

    #[test]
    fn flags_are_regional_indicator_pairs() {
        assert_eq!(phone_flag("US"), "\u{1F1FA}\u{1F1F8}");
        assert_eq!(phone_flag("BR"), "\u{1F1E7}\u{1F1F7}");
    }
}
