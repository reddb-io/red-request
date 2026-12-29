use super::{FieldSize, roving::RovingFocus, spec_sizes::field_step};
use crate::{Appearance, IconName, specs::rating as spec};
use gpui_kit::{
    App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    base::{LogicalStyledExt as _, Radio as NativeRadio}, div, prelude::FluentBuilder as _,
};
use std::{rc::Rc, time::Instant};

type Change = Rc<dyn Fn(u8, &mut Window, &mut App)>;

/// What a Rating shows between renders.
struct Chosen {
    /// The value the caller last passed.
    passed: u8,
    /// The caller's value, then what the user chose since.
    value: u8,
    /// The stars the user just filled, from the first to the last, and when.
    filled: Option<(u8, u8, Instant)>,
}

/// A 1..=max star rating, as the web's: a Fieldset whose visible legend names the
/// group, one radio per star, and the "n of max" readout under them. A click or the
/// arrow keys choose, and [`Rating::on_change`] hears the new value. The value passed
/// in shows when it changes, so a caller can set it or keep passing the same one.
#[derive(IntoElement)]
pub struct Rating {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    value: u8,
    max: u8,
    size: Option<FieldSize>,
    disabled: bool,
    help: Option<SharedString>,
    error: Option<SharedString>,
    on_change: Option<Change>,
}

impl Rating {
    /// A rating named by its visible `legend`, which is also the group's accessible name.
    /// Zero chooses no star.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
        value: u8,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            value,
            max: 5,
            size: None,
            disabled: false,
            help: None,
            error: None,
            on_change: None,
        }
    }

    /// The number of stops, from one to ten. Defaults to five.
    pub fn max(mut self, max: u8) -> Self {
        self.max = max.clamp(1, 10);
        self
    }

    /// The size of the stars, the legend, the reading and the messages together, relative to
    /// Density. Defaults to the group's, or `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Dims the legend and the stars, as a read-only score such as a Review's.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Supporting text under the stars, announced with every star, as the web's `help`.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = super::fieldset::nonempty(help.into());
        self
    }

    /// A validation message under the stars, which take the danger ink, as the web's `error`.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = super::fieldset::nonempty(error.into());
        self
    }

    /// Hears the newly chosen rating, as the web's `onValueChange`.
    pub fn on_change(mut self, handler: impl Fn(u8, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let max = self.max;
        let disabled = self.disabled;
        let size = self.size.unwrap_or(FieldSize::under(a.control_size()));
        let slots = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let passed = self.value.min(max);
        let state = window
            .use_keyed_state((self.id.clone(), "value"), cx, |_, _| Chosen { passed, value: passed, filled: None });
        if state.read(cx).passed != passed {
            // A caller that keeps what the user chose passes it back while its stars still pop.
            state.update(cx, |state, _| {
                state.passed = passed;
                if state.value != passed {
                    (state.value, state.filled) = (passed, None);
                }
            });
        }
        let value = state.read(cx).value.min(max);
        // The stars the user just filled pop one after the other, as the web's.
        let filled = state.read(cx).filled;
        let now = cx.background_executor().now();
        let pops: Vec<Option<f32>> = (1..=max)
            .map(|stop| {
                let (first, _, at) = filled.filter(|(first, last, _)| (*first..=*last).contains(&stop))?;
                super::motion::filled_scale(&a, usize::from(stop - first), now.saturating_duration_since(at))
            })
            .collect();
        if pops.iter().any(Option::is_some) {
            window.request_animation_frame();
        }
        let choose: Change = {
            let change = self.on_change.clone();
            Rc::new(move |stop, window, cx| {
                if state.read(cx).value == stop {
                    return;
                }
                state.update(cx, |state, cx| {
                    // A lower score pops the star it lands on.
                    let first = if stop > state.value { state.value + 1 } else { stop };
                    state.filled = Some((first, stop, cx.background_executor().now()));
                    state.value = stop;
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(stop, window, cx);
                }
            })
        };
        let enabled = if disabled { Vec::new() } else { (1..=max).map(usize::from).collect() };
        let focus = window
            .use_keyed_state((self.id.clone(), "stars-focus"), cx, |_, _| RovingFocus::default())
            .read(cx)
            .prepare(enabled, (value > 0).then_some(usize::from(value)), cx);
        let description = [self.help.clone(), self.error.clone()]
            .into_iter()
            .flatten()
            .map(|text| text.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let ink = if self.error.is_some() {
            super::feedback::colors(&a, super::Tone::Danger).foreground.gpui()
        } else {
            a.palette().ink.gpui()
        };
        let ring_ink = a.workspace_colors().focus.gpui();
        // The web's pull under the pointer: four times the press's depth, outwards.
        let pull = 4. * (1. - a.motion_spec().press_scale);
        let reading: SharedString = format!("{value} of {max}").into();
        let square = slots.mark.resolve_box(&a).unwrap_or_default();
        let glyph = slots.icon.resolve_box(&a).unwrap_or_default();
        let marks: Vec<_> = (1..=max)
            .map(|stop| {
                let index = usize::from(stop);
                let target = ElementId::from((self.id.clone(), stop.to_string()));
                let (radio, motion) = super::motion::selection_motion(
                    NativeRadio::new(target.clone()),
                    target,
                    &a,
                    disabled,
                    window,
                    cx,
                );
                let ring = !disabled
                    && focus
                        .target(index)
                        .is_some_and(|(handle, _)| super::focus::keyboard_focused(handle, window));
                let scale = if motion.hovered && !motion.pressed { 1. + pull } else { motion.scale };
                let scale = scale * pops[index - 1].unwrap_or(1.);
                // The web's mark: a square as tall as a control holding the star, open or
                // filled, both in the ink.
                let star = if stop <= value { IconName::StarFilled } else { IconName::Star };
                let choose = choose.clone();
                radio
                    .set_position(index, usize::from(max))
                    .checked(stop == value)
                    .disabled(disabled)
                    .accessibility_label(format!("{stop} of {max}"))
                    .when(!description.is_empty(), |radio| radio.aria_description(description.clone()))
                    .when_some(focus.target(index), |radio, (handle, tab_stop)| {
                        radio.track_focus(handle).tab_stop(tab_stop)
                    })
                    .on_change(move |_, _, window, cx| choose(stop, window, cx))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(square)
                    .rounded(a.radius())
                    .text_color(ink)
                    .map(|radio| if disabled { radio.opacity(0.5).cursor_not_allowed() } else { radio.cursor_pointer() })
                    .map(|radio| super::focus::ring_when(radio, ring, ring_ink))
                    .child(star.render(glyph * scale))
            })
            .collect();
        let keys = choose.clone();
        let row = div()
            .id((self.id.clone(), "stars"))
            .test_support()
            .flex_row_dir(cx)
            .flex_wrap()
            .items_center()
            .gap(slots.list.resolve_gap(&a).unwrap_or_default())
            .on_key_down(move |event, window, cx| {
                let axis = match event.keystroke.key.as_str() {
                    "left" | "right" => Axis::Horizontal,
                    _ => Axis::Vertical,
                };
                if let Some(stop) = focus.move_focus(axis, event, window, cx) {
                    keys(stop as u8, window, cx);
                    cx.stop_propagation();
                }
            })
            .children(marks);
        // The web's live `<output>`.
        let readout = slots
            .output
            .apply_text(div(), &a)
            .font_family(a.sans_family())
            .id((self.id.clone(), "readout"))
            .test_support()
            .child(reading);
        let mut group = super::Fieldset::new(&a, self.id, self.legend).size(size).disabled(disabled);
        if let Some(help) = self.help {
            group = group.help(help);
        }
        if let Some(error) = self.error {
            group = group.error(error);
        }
        group.controls(move |_| [row.into_any_element(), readout.into_any_element()])
    }
}
