//! Reads a phone number as the web's `phoneState` does, from the numbering plans
//! in `phone_formats.json`, which kits/base/tools/generate-phone-formats.mjs
//! writes from the same libphonenumber-js metadata the web formats with.
//!
//! The web hands the whole text to libphonenumber-js's `AsYouType` at once, so
//! this follows that one pass: the parser takes the international or national
//! prefix off, the country is told by calling code and number, and the
//! formatter writes the complete number or fills its template with the digits
//! typed so far. Each step keeps libphonenumber-js's name.

use regex::Regex;
use serde::Deserialize;
use std::{cell::RefCell, collections::HashMap, sync::OnceLock};

/// A format's international form or template: `0` in the tables means "the same as
/// the national one", any other value is its own text.
#[derive(Deserialize)]
#[serde(untagged)]
enum Alternative {
    // The `0` marker is matched by shape; its value carries nothing more.
    Same(#[allow(dead_code)] u8),
    Text(String),
}

#[derive(Deserialize)]
struct Format(String, String, Alternative, Vec<String>, String, u8, Alternative, usize, u16, String);

/// A number type's pattern and possible lengths. Its kind (mobile, fixed line)
/// is in the tables for reading but plays no part in formatting.
#[derive(Deserialize)]
struct NumberType(serde::de::IgnoredAny, String, Vec<u8>);

#[derive(Deserialize)]
struct Plan(String, String, String, String, Vec<u8>, String, String, String, u8, String, Vec<NumberType>, Vec<Format>);

#[derive(Deserialize)]
struct Document {
    shared: HashMap<String, Vec<String>>,
    plans: Vec<Plan>,
}

/// One format, as libphonenumber-js's `Format` with its derived parts.
struct PhoneFormat {
    pattern: String,
    national: String,
    international: String,
    leading: Vec<String>,
    rule: String,
    optional: bool,
    uses_prefix: bool,
    keeps_national: bool,
    keeps_international: bool,
    template: Option<String>,
    dummy: usize,
    short_one: u16,
    short_two: u128,
}

struct PhonePlan {
    country: String,
    code: String,
    idd: String,
    pattern: String,
    lengths: Vec<u8>,
    prefix: String,
    prefix_parsing: String,
    prefix_transform: String,
    complex_prefix: bool,
    leading: String,
    types: Vec<NumberType>,
    formats: Vec<PhoneFormat>,
}

struct Plans {
    plans: Vec<PhonePlan>,
    by_country: HashMap<String, usize>,
    by_code: HashMap<String, usize>,
    shared: HashMap<String, Vec<String>>,
}

fn plans() -> &'static Plans {
    static PLANS: OnceLock<Plans> = OnceLock::new();
    PLANS.get_or_init(|| {
        let document: Document =
            serde_json::from_str(include_str!("phone_formats.json")).expect("the generated phone plans parse");
        let plans: Vec<PhonePlan> = document.plans.into_iter().map(PhonePlan::from).collect();
        let mut by_country = HashMap::new();
        let mut by_code = HashMap::new();
        for (index, plan) in plans.iter().enumerate() {
            if plan.country.is_empty() {
                by_code.insert(plan.code.clone(), index);
            } else {
                by_country.insert(plan.country.clone(), index);
            }
        }
        // A shared calling code's numbering plan is its main country's.
        for (index, plan) in plans.iter().enumerate() {
            let main = document.shared.get(&plan.code).map_or(true, |countries| countries[0] == plan.country);
            if !plan.country.is_empty() && main {
                by_code.entry(plan.code.clone()).or_insert(index);
            }
        }
        Plans { plans, by_country, by_code, shared: document.shared }
    })
}

impl From<Format> for PhoneFormat {
    fn from(Format(pattern, national, international, leading, rule, flags, template, dummy, one, two): Format) -> Self {
        let international = match international {
            Alternative::Text(text) => text,
            Alternative::Same(_) => national.clone(),
        };
        let template = match template {
            _ if flags & 16 != 0 => None,
            Alternative::Text(text) => Some(text),
            Alternative::Same(_) => Some(pattern.clone()),
        };
        PhoneFormat {
            pattern,
            national,
            international,
            leading,
            rule,
            optional: flags & 1 != 0,
            uses_prefix: flags & 2 != 0,
            keeps_national: flags & 4 != 0,
            keeps_international: flags & 8 != 0,
            template,
            dummy,
            short_one: one,
            short_two: u128::from_str_radix(&two, 16).unwrap_or(0),
        }
    }
}

impl From<Plan> for PhonePlan {
    fn from(Plan(country, code, idd, pattern, lengths, prefix, parsing, transform, complex, leading, types, formats): Plan) -> Self {
        PhonePlan {
            country,
            code,
            idd,
            pattern,
            lengths,
            prefix,
            prefix_parsing: parsing,
            prefix_transform: transform,
            complex_prefix: complex != 0,
            leading,
            types,
            formats: formats.into_iter().map(PhoneFormat::from).collect(),
        }
    }
}

/// A compiled pattern, kept per thread: the plans hold a few hundred.
fn pattern_of(source: &str) -> Regex {
    thread_local!(static CACHE: RefCell<HashMap<String, Regex>> = RefCell::new(HashMap::new()));
    CACHE.with(|cache| {
        if let Some(found) = cache.borrow().get(source) {
            return found.clone();
        }
        let compiled = Regex::new(source).unwrap_or_else(|_| Regex::new("$^").unwrap());
        cache.borrow_mut().insert(source.to_string(), compiled.clone());
        compiled
    })
}

fn matches_entirely(text: &str, pattern: &str) -> bool {
    pattern_of(&format!("^(?:{pattern})$")).is_match(text)
}

fn starts_with_match(text: &str, pattern: &str) -> bool {
    pattern_of(&format!("^(?:{pattern})")).is_match(text)
}

/// Replaces the first match of `pattern` in `text` with `replacement`, its
/// `$1`–`$9` read as the match's groups, as JavaScript's `String.replace`.
fn replace_first(text: &str, pattern: &Regex, replacement: &str) -> String {
    let Some(captures) = pattern.captures(text) else { return text.to_string() };
    let whole = captures.get(0).unwrap();
    let mut expanded = String::new();
    let mut chars = replacement.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' {
            if let Some(digit) = chars.peek().and_then(|next| next.to_digit(10)).filter(|digit| *digit > 0) {
                chars.next();
                expanded.push_str(captures.get(digit as usize).map_or("", |group| group.as_str()));
                continue;
            }
        }
        expanded.push(c);
    }
    format!("{}{}{}", &text[..whole.start()], expanded, &text[whole.end()..])
}

/// The format with its first group (`$1`) written through the national prefix
/// formatting rule, as `format.replace(FIRST_GROUP_PATTERN, rule)`.
fn with_first_group(format: &str, rule: &str) -> String {
    let bytes = format.as_bytes();
    match (0..bytes.len().saturating_sub(1)).find(|&at| bytes[at] == b'$' && bytes[at + 1].is_ascii_digit()) {
        Some(at) => {
            let group = &format[at..at + 2];
            format!("{}{}{}", &format[..at], rule.replace("$1", group), &format[at + 2..])
        }
        None => format.to_string(),
    }
}

fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// Libphonenumber's punctuation, which international formats collapse to spaces.
fn is_punctuation(c: char) -> bool {
    matches!(c,
        '-' | '\u{2010}'..='\u{2015}' | '\u{2212}' | '\u{30FC}' | '\u{FF0D}'
        | '\u{FF0F}' | '/' | '\u{FF0E}' | '.'
        | ' ' | '\u{00A0}' | '\u{00AD}' | '\u{200B}' | '\u{2060}' | '\u{3000}'
        | '(' | ')' | '\u{FF08}' | '\u{FF09}' | '\u{FF3B}' | '\u{FF3D}' | '[' | ']'
        | '~' | '\u{2053}' | '\u{223C}' | '\u{FF5E}')
}

fn international_separators(text: &str) -> String {
    let mut out = String::new();
    let mut in_run = false;
    for c in text.chars() {
        if is_punctuation(c) {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out.trim().to_string()
}

#[derive(PartialEq)]
enum Length {
    Possible,
    TooShort,
    TooLong,
    Invalid,
}

fn check_length(number: &str, lengths: &[u8]) -> Length {
    let Some((&first, &last)) = lengths.first().zip(lengths.last()) else { return Length::Possible };
    let actual = number.len();
    if usize::from(first) == actual {
        Length::Possible
    } else if usize::from(first) > actual {
        Length::TooShort
    } else if usize::from(last) < actual {
        Length::TooLong
    } else if lengths[1..].iter().any(|&length| usize::from(length) == actual) {
        Length::Possible
    } else {
        Length::Invalid
    }
}

fn plan_for(argument: &str) -> Option<&'static PhonePlan> {
    let plans = plans();
    let index = if argument.chars().all(|c| c.is_ascii_digit()) {
        plans.by_code.get(argument)
    } else {
        plans.by_country.get(argument)
    };
    index.map(|&index| &plans.plans[index])
}

/// `getCountryCodesForCallingCode`: the countries sharing a code, or its one country.
fn countries_for_code(code: &str) -> Option<Vec<&'static str>> {
    let plans = plans();
    if let Some(shared) = plans.shared.get(code) {
        return Some(shared.iter().map(String::as_str).collect());
    }
    plans.by_code.get(code).map(|&index| &plans.plans[index]).filter(|plan| !plan.country.is_empty()).map(|plan| vec![plan.country.as_str()])
}

fn has_calling_code(code: &str) -> bool {
    plans().by_code.contains_key(code)
}

/// `getNumberType`, as far as telling a shared code's countries apart needs it.
fn has_number_type(number: &str, plan: &PhonePlan) -> bool {
    matches_entirely(number, &plan.pattern)
        && plan.types.iter().any(|NumberType(_, pattern, lengths)| {
            !pattern.is_empty()
                && lengths.iter().any(|&length| usize::from(length) == number.len())
                && matches_entirely(number, pattern)
        })
}

fn country_by_national_number(number: &str, countries: &[&'static str]) -> Option<&'static str> {
    countries.iter().copied().find(|&country| {
        let Some(plan) = plan_for(country) else { return false };
        if !plan.leading.is_empty() {
            !number.is_empty() && starts_with_match(number, &plan.leading)
        } else {
            has_number_type(number, plan)
        }
    })
}

fn country_by_calling_code(code: Option<&str>, number: &str) -> Option<&'static str> {
    let countries = countries_for_code(code?)?;
    if countries.len() == 1 {
        return Some(countries[0]);
    }
    country_by_national_number(number, &countries)
}

/// `extractNationalNumberFromPossiblyIncompleteNumber`: the national prefix
/// (and carrier code) taken off, as the plan's prefix for parsing reads them.
fn extract_possibly_incomplete(number: &str, plan: &PhonePlan) -> (String, String, String) {
    if number.is_empty() || plan.prefix_parsing.is_empty() {
        return (String::new(), number.to_string(), String::new());
    }
    let pattern = pattern_of(&format!("^(?:{})", plan.prefix_parsing));
    let Some(found) = pattern.captures(number) else { return (String::new(), number.to_string(), String::new()) };
    let groups = found.len() - 1;
    let last = groups.checked_sub(0).filter(|&count| count > 0).and_then(|count| found.get(count)).map(|group| group.as_str());
    let has_groups = last.is_some_and(|group| !group.is_empty());
    let first = found.get(1).map(|group| group.as_str());
    let (national, carrier) = if !plan.prefix_transform.is_empty() && has_groups {
        let carrier = if groups > 1 { first.unwrap_or("").to_string() } else { String::new() };
        (replace_first(number, &pattern, &plan.prefix_transform), carrier)
    } else {
        let carrier = if has_groups { first.unwrap_or("").to_string() } else { String::new() };
        (number[found.get(0).unwrap().end()..].to_string(), carrier)
    };
    let prefix = if has_groups {
        // `number.indexOf(prefixMatch[1])`, which reads an unmatched group as "undefined".
        let at = number.find(first.unwrap_or("undefined"));
        let before = match at {
            Some(at) => &number[..at],
            None => &number[..number.len().saturating_sub(1)],
        };
        if before == plan.prefix { plan.prefix.clone() } else { String::new() }
    } else {
        found.get(0).unwrap().as_str().to_string()
    };
    (prefix, national, carrier)
}

/// `extractNationalNumber`: the national prefix taken off only when what is left
/// still reads as a number of the plan.
fn extract_national_number(number: &str, plan: &PhonePlan) -> String {
    let (_, national, _) = extract_possibly_incomplete(number, plan);
    if national != number {
        if matches_entirely(number, &plan.pattern) && !matches_entirely(&national, &plan.pattern) {
            return number.to_string();
        }
        if !plan.lengths.is_empty() {
            let lengths = country_by_calling_code(Some(&plan.code), &national)
                .and_then(plan_for)
                .map_or(&plan.lengths, |country| &country.lengths);
            if matches!(check_length(&national, lengths), Length::TooShort | Length::Invalid) {
                return number.to_string();
            }
        }
    }
    national
}

/// `stripIddPrefix`: the number after the default country's international
/// dialling prefix, unless what follows starts with 0.
fn strip_idd(number: &str, country: Option<&str>) -> Option<String> {
    let plan = plan_for(country?)?;
    let found = pattern_of(&plan.idd).find(number).filter(|found| found.start() == 0)?;
    let rest = &number[found.end()..];
    if rest.starts_with('0') {
        return None;
    }
    Some(rest.to_string())
}

/// `extractCountryCallingCodeFromInternationalNumberWithoutPlusSign`.
fn calling_code_without_plus(number: &str, country: Option<&str>) -> Option<String> {
    let plan = plan_for(country?)?;
    let shorter = number.strip_prefix(plan.code.as_str())?;
    let shorter_national = extract_national_number(shorter, plan);
    let national = extract_national_number(number, plan);
    ((!matches_entirely(&national, &plan.pattern) && matches_entirely(&shorter_national, &plan.pattern))
        || check_length(&national, &plan.lengths) == Length::TooLong)
        .then(|| plan.code.clone())
}

/// `cutAndStripNonPairedParens`.
fn cut_and_strip(text: &str, cut: usize) -> String {
    let bytes = text.as_bytes();
    let cut = if bytes.get(cut) == Some(&b')') { cut + 1 } else { cut };
    strip_unpaired(&text[..cut.min(text.len())])
}

fn strip_unpaired(text: &str) -> String {
    let mut open = Vec::new();
    for (at, c) in text.char_indices() {
        if c == '(' {
            open.push(at);
        } else if c == ')' {
            open.pop();
        }
    }
    let mut out = String::new();
    let mut start = 0;
    open.push(text.len());
    for at in open {
        out.push_str(&text[start.min(at)..at]);
        start = at + 1;
    }
    out
}

/// `populateTemplateWithDigits`.
fn populate(template: &str, mut position: isize, digits: &str) -> Option<(String, isize)> {
    let mut template = template.to_string();
    for digit in digits.chars() {
        if !template[((position + 1) as usize).min(template.len())..].contains('x') {
            return None;
        }
        let at = template.find('x')?;
        position = at as isize;
        template.replace_range(at..at + 1, &digit.to_string());
    }
    Some((template, position))
}

/// AsYouType's state, parser, formatter and selected numbering plan, for one pass.
struct Typing {
    default_country: &'static str,
    international: bool,
    missing_plus: bool,
    idd_prefix: String,
    calling_code: Option<String>,
    digits: String,
    national: String,
    national_modified: bool,
    national_prefix: String,
    prefix_not_national: String,
    country: Option<&'static str>,
    plan: Option<&'static PhonePlan>,
    // Parser
    has_selected_plan: bool,
    could_extract_another: bool,
    has_extracted: bool,
    // Formatter
    is_nanp: bool,
    matching: Vec<&'static PhoneFormat>,
    chosen: Option<&'static PhoneFormat>,
    populated: Option<String>,
    populated_position: isize,
}

fn same(a: Option<&PhoneFormat>, b: &PhoneFormat) -> bool {
    a.is_some_and(|a| std::ptr::eq(a, b))
}

impl Typing {
    fn new(country: &'static str) -> Self {
        let mut typing = Typing {
            default_country: country,
            international: false,
            missing_plus: false,
            idd_prefix: String::new(),
            calling_code: None,
            digits: String::new(),
            national: String::new(),
            national_modified: false,
            national_prefix: String::new(),
            prefix_not_national: String::new(),
            country: None,
            plan: None,
            has_selected_plan: false,
            could_extract_another: false,
            has_extracted: false,
            is_nanp: false,
            matching: Vec::new(),
            chosen: None,
            populated: None,
            populated_position: -1,
        };
        typing.country = Some(country);
        typing.set_calling_code(None);
        typing
    }

    fn national_digits(&self) -> String {
        if self.international {
            let skip = self.idd_prefix.len() + self.calling_code.as_ref().map_or(0, String::len);
            self.digits.get(skip..).unwrap_or("").to_string()
        } else {
            self.digits.clone()
        }
    }

    fn digits_without_idd(&self) -> &str {
        if self.international && !self.idd_prefix.is_empty() { &self.digits[self.idd_prefix.len()..] } else { &self.digits }
    }

    fn select_plan(&mut self, argument: Option<&str>) {
        self.plan = argument.and_then(plan_for);
    }

    /// `state.setCallingCode` with AsYouType's `onCallingCodeChange`.
    fn set_calling_code(&mut self, code: Option<String>) {
        self.calling_code = code;
        let argument = self.country.map(str::to_string).or(self.calling_code.clone());
        self.select_plan(argument.as_deref());
        self.reset_formatter();
        self.has_selected_plan = self.plan.is_some();
        self.could_extract_another = self.plan.is_some_and(|plan| plan.complex_prefix);
    }

    fn start_international(&mut self, country: Option<&'static str>, code: Option<String>) {
        self.international = true;
        self.country = country;
        self.set_calling_code(code);
    }

    fn reset_format(&mut self) {
        self.chosen = None;
        self.populated = None;
        self.populated_position = -1;
    }

    fn reset_formatter(&mut self) {
        self.reset_format();
        match self.plan {
            Some(plan) => {
                self.is_nanp = plan.code == "1";
                self.matching = plan.formats.iter().collect();
                if !self.national.is_empty() {
                    self.narrow();
                }
            }
            None => {
                self.is_nanp = false;
                self.matching.clear();
            }
        }
    }

    fn reset_national(&mut self) {
        self.national = self.national_digits();
        self.national_modified = false;
        self.national_prefix.clear();
        self.prefix_not_national.clear();
    }

    fn on_national_change(&mut self) {
        self.determine_country_if_needed();
        self.reset_formatter();
    }

    // ---- Parser

    fn input(&mut self, clean: &str) -> String {
        let has_plus = clean.starts_with('+');
        let digits = clean.trim_start_matches('+').to_string();
        if has_plus && self.digits.is_empty() {
            self.start_international(None, None);
        }
        if digits.is_empty() {
            return if has_plus { "+".into() } else { String::new() };
        }
        self.input_digits(&digits);
        self.determine_country_if_needed();
        if !self.national.is_empty() {
            self.narrow();
        }
        let mut formatted = if self.plan.is_some() { self.format(&digits) } else { None };
        if formatted.is_none() && self.re_extract() {
            self.determine_country_if_needed();
            let national = self.national_digits();
            if !national.is_empty() {
                formatted = self.format(&national);
            }
        }
        match formatted {
            Some(formatted) => self.full_number(&formatted),
            None => self.unformatted(),
        }
    }

    fn input_digits(&mut self, next: &str) {
        let three = self.digits.len() < 3 && self.digits.len() + next.len() >= 3;
        self.digits.push_str(next);
        if three {
            self.extract_idd_prefix();
        }
        if self.international && self.calling_code.is_none() {
            if !self.extract_calling_code() {
                return;
            }
        } else {
            self.national.push_str(next);
        }
        if !self.international && !self.has_extracted {
            self.extract_national(&self.national_digits());
        }
    }

    fn extract_calling_code(&mut self) -> bool {
        let number = self.digits_without_idd().to_string();
        if number.starts_with('0') {
            return false;
        }
        let found = (1..=3.min(number.len())).find(|&length| has_calling_code(&number[..length]));
        let Some(length) = found else { return false };
        self.set_calling_code(Some(number[..length].to_string()));
        self.national = number[length..].to_string();
        true
    }

    fn extract_national(&mut self, national_digits: &str) -> bool {
        let Some(plan) = self.plan.filter(|_| self.has_selected_plan) else { return false };
        let (prefix, national, _) = extract_possibly_incomplete(national_digits, plan);
        if national == national_digits {
            return false;
        }
        self.on_extracted(prefix, national, national_digits);
        true
    }

    fn on_extracted(&mut self, prefix: String, national: String, national_digits: &str) {
        let mut modified = false;
        let mut before_not_prefix = String::new();
        match national_digits.rfind(&national) {
            Some(at) if at == national_digits.len() - national.len() => {
                let before = &national_digits[..at];
                if !before.is_empty() && before != prefix {
                    before_not_prefix = before.to_string();
                }
            }
            _ => modified = true,
        }
        self.national_prefix = prefix;
        self.national = national;
        self.national_modified = modified;
        self.prefix_not_national = before_not_prefix;
        self.has_extracted = true;
        self.on_national_change();
    }

    fn re_extract(&mut self) -> bool {
        if self.extract_another() {
            return true;
        }
        if self.extract_idd_prefix() || self.fix_missing_plus() {
            if self.extract_calling_code() {
                self.extract_national(&self.national_digits());
            }
            return true;
        }
        false
    }

    fn extract_another(&mut self) -> bool {
        let national_digits = self.national_digits();
        if !self.has_extracted {
            return self.extract_national(&national_digits);
        }
        if !self.could_extract_another {
            return false;
        }
        let Some(plan) = self.plan else { return false };
        let (prefix, national, _) = extract_possibly_incomplete(&national_digits, plan);
        if national == self.national {
            return false;
        }
        self.on_extracted(prefix, national, &national_digits);
        true
    }

    fn extract_idd_prefix(&mut self) -> bool {
        if self.international || !self.idd_prefix.is_empty() {
            return false;
        }
        match strip_idd(&self.digits, Some(self.default_country)) {
            Some(rest) if rest != self.digits => {
                self.idd_prefix = self.digits[..self.digits.len() - rest.len()].to_string();
                self.start_international_parser(None, None);
                true
            }
            _ => false,
        }
    }

    fn fix_missing_plus(&mut self) -> bool {
        if self.international {
            return false;
        }
        match calling_code_without_plus(&self.digits, self.country.or(Some(self.default_country))) {
            Some(code) => {
                self.missing_plus = true;
                self.start_international_parser(self.country, Some(code));
                true
            }
            None => false,
        }
    }

    fn start_international_parser(&mut self, country: Option<&'static str>, code: Option<String>) {
        self.start_international(country, code);
        if !self.national.is_empty() {
            self.reset_national();
            self.on_national_change();
            self.has_extracted = false;
        }
    }

    // ---- Country

    fn ambiguous(&self) -> bool {
        self.calling_code.as_deref().and_then(countries_for_code).is_some_and(|countries| countries.len() > 1)
    }

    fn determine_country_if_needed(&mut self) {
        if self.country.is_none() || self.ambiguous() {
            let code = if self.international { self.calling_code.clone() } else { None };
            let country = country_by_calling_code(code.as_deref(), &self.national);
            if country != self.country {
                self.country = country;
                if let Some(country) = country {
                    self.select_plan(Some(country));
                }
            }
        }
    }

    // ---- Formatter

    fn suits(&self, format: &PhoneFormat) -> bool {
        let prefix = !self.national_prefix.is_empty();
        if prefix && !format.uses_prefix && !format.optional {
            return false;
        }
        !(!self.international && !prefix && format.uses_prefix && !format.optional)
    }

    fn leads(format: &PhoneFormat, leading: &str, index: usize) -> bool {
        if format.leading.is_empty() {
            return true;
        }
        let index = index.min(format.leading.len() - 1);
        let bytes = leading.as_bytes();
        match bytes.len() {
            1 => format.short_one & (1 << (bytes[0] - b'0')) != 0,
            2 => format.short_two & (1u128 << ((bytes[0] - b'0') * 10 + (bytes[1] - b'0'))) != 0,
            _ => pattern_of(&format!("^({})", format.leading[index])).is_match(leading),
        }
    }

    fn narrow(&mut self) {
        let leading = self.national.clone();
        let index = leading.len().saturating_sub(3);
        let matching: Vec<_> = self.matching.iter().copied().filter(|format| self.suits(format) && Self::leads(format, &leading, index)).collect();
        self.matching = matching;
        if let Some(chosen) = self.chosen {
            if !self.matching.iter().any(|format| std::ptr::eq(*format, chosen)) {
                self.reset_format();
            }
        }
    }

    fn separator_after_prefix(&self, format: &PhoneFormat) -> &'static str {
        if self.is_nanp || (!format.rule.is_empty() && format.rule.contains(['-', ' '])) { " " } else { "" }
    }

    fn should_try_rule(&self, format: &PhoneFormat) -> bool {
        !format.rule.is_empty()
            && ((format.uses_prefix && !self.national_prefix.is_empty()) || (!format.uses_prefix && !self.international))
    }

    fn format(&mut self, next: &str) -> Option<String> {
        let complete = self.plan.is_some_and(|plan| check_length(&self.national, &plan.lengths) == Length::Possible);
        if complete {
            for format in self.matching.clone() {
                if let Some(formatted) = self.format_complete(format) {
                    self.reset_format();
                    self.chosen = Some(format);
                    self.populated = Some(formatted.clone());
                    return Some(formatted);
                }
            }
        }
        let previous = self.chosen;
        let chosen = self.choose_format()?;
        let digits = if same(previous, chosen) { next.to_string() } else { self.national_digits() };
        self.format_next(&digits)
    }

    fn format_complete(&self, format: &PhoneFormat) -> Option<String> {
        if !matches_entirely(&self.national, &format.pattern) {
            return None;
        }
        if self.should_try_rule(format) {
            if let Some(formatted) = self.format_national(format, true) {
                return Some(formatted);
            }
        }
        self.format_national(format, false)
    }

    fn format_national(&self, format: &PhoneFormat, with_rule: bool) -> Option<String> {
        let mut formatted = format_using(&self.national, format, self.international, with_rule);
        if !with_rule {
            if !self.national_prefix.is_empty() {
                formatted = format!("{}{}{formatted}", self.national_prefix, self.separator_after_prefix(format));
            } else if !self.prefix_not_national.is_empty() {
                formatted = format!("{} {formatted}", self.prefix_not_national);
            }
        }
        (digits_of(&formatted) == self.national_digits()).then_some(formatted)
    }

    fn choose_format(&mut self) -> Option<&'static PhoneFormat> {
        for format in self.matching.clone() {
            if same(self.chosen, format) {
                break;
            }
            if !(if self.international { format.keeps_international } else { format.keeps_national }) {
                continue;
            }
            match self.template_for(format) {
                Some(template) => {
                    self.populated = Some(template);
                    self.populated_position = -1;
                    self.chosen = Some(format);
                    break;
                }
                None => self.matching.retain(|other| !std::ptr::eq(*other, format)),
            }
        }
        if self.chosen.is_none() {
            self.reset_format();
        }
        self.chosen
    }

    fn template_for(&self, format: &PhoneFormat) -> Option<String> {
        let pattern = format.template.as_deref()?;
        if self.national.len() > format.dummy {
            return None;
        }
        let dummy_national = "9".repeat(self.national.len());
        let digits = if pattern_of(&format!("^{pattern}$")).is_match(&dummy_national) { dummy_national } else { "9".repeat(format.dummy) };
        let mut number_format = if self.international { format.international.clone() } else { format.national.clone() };
        let mut prefix_in_template = false;
        if self.should_try_rule(format) && digits_of(&format.rule) == format!("{}1", self.national_prefix) {
            number_format = with_first_group(&number_format, &format.rule);
            prefix_in_template = true;
            for _ in 0..self.national_prefix.len() {
                if let Some(at) = number_format.find(|c: char| c.is_ascii_digit()) {
                    number_format.replace_range(at..at + 1, "x");
                }
            }
        }
        let mut template = replace_first(&digits, &pattern_of(pattern), &number_format).replace('9', "x");
        if !prefix_in_template {
            if !self.prefix_not_national.is_empty() {
                template = format!("{} {template}", "x".repeat(self.prefix_not_national.len()));
            } else if !self.national_prefix.is_empty() {
                template = format!("{}{}{template}", "x".repeat(self.national_prefix.len()), self.separator_after_prefix(format));
            }
        }
        if self.international {
            template = international_separators(&template);
        }
        Some(template)
    }

    fn format_next(&mut self, digits: &str) -> Option<String> {
        let populated = self.populated.clone()?;
        match populate(&populated, self.populated_position, digits) {
            Some((template, position)) => {
                let cut = cut_and_strip(&template, (position + 1) as usize);
                self.populated = Some(template);
                self.populated_position = position;
                Some(cut)
            }
            None => {
                self.reset_format();
                None
            }
        }
    }

    // ---- Output

    fn prefix_before_code(&self, spacing: bool) -> String {
        if !self.idd_prefix.is_empty() {
            if spacing { format!("{} ", self.idd_prefix) } else { self.idd_prefix.clone() }
        } else if self.missing_plus {
            String::new()
        } else {
            "+".into()
        }
    }

    fn full_number(&self, formatted: &str) -> String {
        if !self.international {
            return formatted.to_string();
        }
        let prefix = |text: &str| format!("{}{text}", self.prefix_before_code(!text.is_empty()));
        match &self.calling_code {
            None => prefix(self.digits_without_idd()),
            Some(code) if formatted.is_empty() => prefix(code),
            Some(code) => prefix(&format!("{code} {formatted}")),
        }
    }

    fn unformatted(&self) -> String {
        if self.national_modified {
            return self.full_number(&self.national_digits());
        }
        let prefix = if self.prefix_not_national.is_empty() { &self.national_prefix } else { &self.prefix_not_national };
        self.full_number(&format!("{prefix}{}", self.national))
    }

    /// `getNumber`: the country (told by number when the code is shared) or the calling code.
    fn number(&self) -> Option<(&'static PhonePlan, String)> {
        if self.national.is_empty() {
            return None;
        }
        let mut country = self.country;
        if country.is_none() && self.calling_code.is_none() {
            return None;
        }
        if country == Some(self.default_country) {
            if let Some(plan) = self.plan {
                if let Some(countries) = countries_for_code(&plan.code).filter(|countries| countries.len() > 1) {
                    if let Some(exact) = country_by_national_number(&self.national, &countries) {
                        country = Some(exact);
                    }
                }
            }
        }
        let plan = match country {
            Some(country) => plan_for(country),
            None => self.calling_code.as_deref().and_then(plan_for),
        }?;
        Some((plan, self.national.clone()))
    }

    fn value(&self) -> Option<String> {
        if self.digits.is_empty() {
            return None;
        }
        if self.international {
            return Some(match &self.calling_code {
                Some(code) => format!("+{code}{}", self.national),
                None => format!("+{}", self.digits),
            });
        }
        if self.country.is_some() || self.calling_code.is_some() {
            let code = match self.country {
                Some(_) => self.plan.map(|plan| plan.code.clone())?,
                None => self.calling_code.clone()?,
            };
            return Some(format!("+{code}{}", self.national));
        }
        None
    }
}

fn format_using(number: &str, format: &PhoneFormat, international: bool, with_rule: bool) -> String {
    let written = if international {
        format.international.clone()
    } else if with_rule && !format.rule.is_empty() {
        with_first_group(&format.national, &format.rule)
    } else {
        format.national.clone()
    };
    let formatted = replace_first(number, &pattern_of(&format.pattern), &written);
    if international { international_separators(&formatted) } else { formatted }
}

/// `formatNational` for a complete number of a plan.
fn format_national_number(plan: &PhonePlan, number: &str) -> String {
    let chosen = plan.formats.iter().find(|format| {
        format.leading.last().is_none_or(|leading| starts_with_match(number, leading)) && matches_entirely(number, &format.pattern)
    });
    match chosen {
        Some(format) => format_using(number, format, false, true),
        None => number.to_string(),
    }
}

/// `parseIncompletePhoneNumber`: digits in any of the scripts libphonenumber
/// reads, as ASCII, and a plus only before them.
fn parse_incomplete(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c == '+' {
            if out.is_empty() {
                out.push('+');
            }
            continue;
        }
        let digit = match c {
            '0'..='9' => Some(c as u32 - '0' as u32),
            '\u{FF10}'..='\u{FF19}' => Some(c as u32 - 0xFF10),
            '\u{0660}'..='\u{0669}' => Some(c as u32 - 0x0660),
            '\u{06F0}'..='\u{06F9}' => Some(c as u32 - 0x06F0),
            _ => None,
        };
        if let Some(digit) = digit {
            out.push(char::from_digit(digit, 10).unwrap());
        }
    }
    out
}

/// A number read as the web's `phoneState` reads it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PhoneReading {
    /// The country the number belongs to: told by an international number, else the field's.
    pub(crate) country: &'static str,
    /// What the field shows: the number as typed, formatted as the country writes it.
    pub(crate) display: String,
    /// The international value, `+<code><national number>`; empty for no number.
    pub(crate) value: String,
    /// Whether the number has a length its country allows.
    pub(crate) possible: bool,
}

/// Reads typed or pasted `text` with `fallback` as the field's country.
pub(crate) fn phone_reading(text: &str, fallback: &'static str) -> PhoneReading {
    let clean = parse_incomplete(text);
    if clean.is_empty() || clean == "+" {
        return PhoneReading { country: fallback, display: clean, value: String::new(), possible: false };
    }
    let international = clean.starts_with('+');
    let mut typing = Typing::new(fallback);
    let formatted = typing.input(&clean);
    let number = typing.number();
    let told = typing.country;
    let fallback_code = plan_for(fallback).map_or("", |plan| plan.code.as_str());
    let value = typing.value().unwrap_or_else(|| if international { clean.clone() } else { format!("+{fallback_code}{clean}") });
    let display = match (&number, told) {
        (Some((plan, national)), Some(_)) if international => format_national_number(plan, national),
        _ => formatted,
    };
    let extension = pattern_of(r"(?i)(?:ext\.?|extension|[#x])\s*\d").is_match(text);
    let possible = number.as_ref().is_some_and(|(plan, national)| check_length(national, &plan.lengths) == Length::Possible)
        && told.is_some()
        && value.len() <= 16
        && !extension;
    PhoneReading { country: told.unwrap_or(fallback), display, value, possible }
}

/// The digits in `text`, in any script libphonenumber reads, as the web's `phoneDigitCount`.
pub(crate) fn phone_digit_count(text: &str) -> usize {
    parse_incomplete(text).trim_start_matches('+').len()
}

/// The caret after `digits` digits of `display`, as the web's `phoneCaret`.
pub(crate) fn phone_caret(display: &str, digits: usize) -> usize {
    if digits == 0 {
        return 0;
    }
    let mut count = 0;
    for (at, c) in display.char_indices() {
        if c.is_ascii_digit() {
            count += 1;
            if count >= digits {
                return at + c.len_utf8();
            }
        }
    }
    display.len()
}

/// Backspace or Delete on an auto-inserted separator deletes the adjacent digit
/// instead, as the web's `phoneSeparatorDeletion`: the text left and the digits before the caret.
pub(crate) fn phone_separator_deletion(display: &str, backward: bool, caret: usize) -> Option<(String, usize)> {
    let character = if backward { display[..caret].chars().next_back() } else { display[caret..].chars().next() }?;
    if character.is_ascii_digit() {
        return None;
    }
    let digits = digits_of(&parse_incomplete(display));
    let before = display[..caret].chars().filter(char::is_ascii_digit).count();
    let index = if backward { before.checked_sub(1)? } else { before };
    if index >= digits.len() {
        return None;
    }
    let text = format!("{}{}", &digits[..index], &digits[index + 1..]);
    Some((text, if backward { before - 1 } else { before }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Cases {
        cases: Vec<(String, String, String, String, String, bool)>,
    }

    // Every case reads as the web's `phoneState` read it when the cases were generated.
    #[test]
    fn every_case_reads_as_the_web_reads_it() {
        let cases: Cases = serde_json::from_str(include_str!("phone_format_cases.json")).unwrap();
        let mut failures = Vec::new();
        for (fallback, text, display, value, country, possible) in &cases.cases {
            let fallback: &'static str = plans().plans[plans().by_country[fallback.as_str()]].country.as_str();
            let reading = phone_reading(text, fallback);
            let expected = (display.as_str(), value.as_str(), country.as_str(), *possible);
            if (reading.display.as_str(), reading.value.as_str(), reading.country, reading.possible) != expected {
                failures.push(format!("{fallback} {text:?}: {reading:?}, the web reads {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{} of {} cases differ:\n{}", failures.len(), cases.cases.len(), failures.join("\n"));
    }

    #[test]
    fn the_caret_follows_the_digits_and_a_separator_takes_its_digit() {
        assert_eq!(phone_caret("(201) 555-0123", 3), 4);
        assert_eq!(phone_caret("(201) 555-0123", 4), 7);
        assert_eq!(phone_separator_deletion("(201) 555-0123", true, 10), Some(("201550123".into(), 5)));
        assert_eq!(phone_separator_deletion("(201) 555-0123", false, 9), Some(("201555123".into(), 6)));
        assert_eq!(phone_separator_deletion("(201) 555-0123", true, 11), None);
    }
}
