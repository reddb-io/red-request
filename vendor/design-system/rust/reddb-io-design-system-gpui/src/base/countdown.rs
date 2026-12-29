//! The time left before something happens, as the web's `Countdown`.
use super::{FieldSize, motion, parts::text_base, spec_sizes::field_step};
use crate::{Appearance, TextRole, specs::{SpecSlot, countdown as spec}};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
};
use std::rc::Rc;

/// The time left and what it is left for. The application owns the clock: it passes a new
/// `remaining` each second, and at zero the words of `complete_label` take the time's place.
#[derive(IntoElement)]
pub struct Countdown {
    appearance: Appearance,
    id: ElementId,
    remaining: f64,
    label: SharedString,
    complete_label: SharedString,
    format_value: Rc<dyn Fn(u64) -> SharedString>,
    size: FieldSize,
}

impl Countdown {
    /// `remaining` is in seconds; a part of one is dropped, and less than none is none.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, remaining: impl Into<f64>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            remaining: remaining.into(),
            label: "Time remaining".into(),
            complete_label: "Complete".into(),
            format_value: Rc::new(clock),
            size: FieldSize::default(),
        }
    }

    /// Names what is counting down, beside the time.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Stands in for the time once none is left.
    pub fn complete_label(mut self, label: impl Into<SharedString>) -> Self {
        self.complete_label = label.into();
        self
    }

    /// The size of the time and the words beside it, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Writes the whole seconds left. The default is a clock, such as `1:05` or `1:02:05`.
    pub fn format_value(mut self, format: impl Fn(u64) -> SharedString + 'static) -> Self {
        self.format_value = Rc::new(format);
        self
    }
}

/// The time the application passed, in whole seconds from zero up.
fn whole(remaining: f64) -> u64 {
    if remaining.is_finite() { remaining.max(0.) as u64 } else { 0 }
}

fn clock(seconds: u64) -> SharedString {
    let (hours, minutes, rest) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    match hours {
        0 => format!("{minutes}:{rest:02}"),
        hours => format!("{hours}:{minutes:02}:{rest:02}"),
    }
    .into()
}

impl RenderOnce for Countdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance.for_app(cx);
        // The Spec's words and time, drawn the same on the web at each size.
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let left = whole(self.remaining);
        let over = left == 0;
        let value = if over { self.complete_label } else { (self.format_value)(left) };
        // The words that take the time's place come in as an arriving row does, when it ran out
        // while it was watched.
        let id = ElementId::from((self.id.clone(), "ended"));
        let frame = motion::text_arrival(id, if over { "over" } else { "left" }, a, window, cx).filter(|_| over);
        let role = |slot: &SpecSlot, otherwise: TextRole| slot.resolve_role(a).unwrap_or(otherwise);
        let said = role(&slots.label, TextRole::Body);
        let words = text_base(a, said, a.text_family(said), window);
        let digits = text_base(a, role(&slots.value, TextRole::Title), a.mono_family(), window);
        let line = words.max(digits);
        div()
            .id(self.id)
            .test_support()
            .role(if over { Role::Status } else { Role::Timer })
            .aria_label(format!("{} {value}", self.label))
            .flex()
            .items_start()
            .gap(slots.root.resolve_gap(a).unwrap_or_default())
            .child(slots.label.apply_text(div(), a).mt(line - words).child(self.label))
            .child(
                slots
                    .value
                    .apply_text(div(), a)
                    .mt(line - digits)
                    .text_color(a.palette().ink.gpui())
                    .when_some(frame, |time, frame| time.relative().top(frame.offset).opacity(frame.opacity))
                    .child(value),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{clock, whole};

    #[test]
    fn the_time_left_reads_as_a_clock_and_never_falls_below_zero() {
        assert_eq!(["0:00", "1:05", "59:59", "1:02:05"], [0, 65, 3599, 3725].map(clock).each_ref().map(|text| text.as_ref()));
        assert_eq!([0, 0, 0, 65], [-3., f64::NAN, f64::INFINITY, 65.9].map(whole));
    }
}
