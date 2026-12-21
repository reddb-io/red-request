use super::{
    ButtonVariant, Field, InputSize, Tone, button::resolve_button_colors, inputs::field_height,
};
use crate::{Appearance, ControlSize, TextRole, TypeRole as _, specs::number_field as spec};
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, Focusable as _, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Subscription, TestSupportExt as _, TextAlign, Window,
    base::{Button as KitButton, Decrement, Increment, NumberInput},
    component::{
        Sizable as _, Size,
        input::{Input, InputEvent, InputState},
    },
    div,
    prelude::FluentBuilder as _,
};
use std::{cell::RefCell, rc::Rc};

/// Initial value and stepping constraints for a NumberField.
#[derive(Clone, Copy, Debug)]
pub struct NumberFieldOptions {
    /// Finite initial value. `None` leaves the input empty.
    pub value: Option<f64>,
    /// Inclusive lower bound used by the native editor on stepping and blur.
    pub min: Option<f64>,
    /// Inclusive upper bound used by the native editor on stepping and blur.
    pub max: Option<f64>,
    /// Positive finite increment.
    pub step: f64,
}

impl Default for NumberFieldOptions {
    fn default() -> Self {
        Self {
            value: None,
            min: None,
            max: None,
            step: 1.,
        }
    }
}

/// Persistent numeric editor state. Store one per field in the owning view.
#[derive(Clone)]
pub struct NumberFieldState {
    input: Entity<InputState>,
    /// The bounds the editor steps within, read to disable a step at its bound.
    bounds: Rc<RefCell<(Option<f64>, Option<f64>, f64)>>,
}

impl NumberFieldState {
    /// Creates an editor. Invalid or reversed bounds, non-finite values and non-positive steps fail.
    pub fn new(
        window: &mut Window,
        cx: &mut App,
        options: NumberFieldOptions,
    ) -> Result<Self, &'static str> {
        if [options.value, options.min, options.max]
            .into_iter()
            .flatten()
            .any(|value| !value.is_finite())
            || !options.step.is_finite()
            || options.step <= 0.
            || options
                .min
                .zip(options.max)
                .is_some_and(|(min, max)| min > max)
        {
            return Err(
                "NumberField requires finite values, ordered bounds and a positive finite step",
            );
        }
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx)
                .step(options.step)
                .default_value(number_text(options.value));
            if let Some(min) = options.min {
                state = state.min(min);
            }
            if let Some(max) = options.max {
                state = state.max(max);
            }
            state
        });
        Ok(Self {
            input,
            bounds: Rc::new(RefCell::new((options.min, options.max, options.step))),
        })
    }

    /// Returns the current finite number, or `None` for an empty or unfinished edit.
    pub fn value(&self, cx: &App) -> Option<f64> {
        parse(&self.input.read(cx).unmask_value())
    }

    /// Sets the editor without emitting a change event. Passing `None` clears it.
    pub fn set_value(&self, value: Option<f64>, window: &mut Window, cx: &mut App) {
        self.input.update(cx, |state, cx| {
            state.set_value(number_text(value), window, cx)
        });
    }

    /// Subscribes to native edits and steps. Keep the returned subscription in the view.
    pub fn on_change<T: 'static>(
        &self,
        window: &Window,
        cx: &mut Context<T>,
        mut handler: impl FnMut(&mut T, Option<f64>, &mut Window, &mut Context<T>) + 'static,
    ) -> Subscription {
        let state = self.clone();
        cx.subscribe_in(&self.input, window, move |view, _, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                handler(view, state.value(cx), window, cx);
            }
        })
    }

    /// Moves the editor's bounds and step, when a caller's differ from the ones it has.
    fn constrain(
        &self,
        min: Option<f64>,
        max: Option<f64>,
        step: f64,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *self.bounds.borrow() == (min, max, step) {
            return;
        }
        *self.bounds.borrow_mut() = (min, max, step);
        self.input.update(cx, |state, cx| {
            state.set_min(min, window, cx);
            state.set_max(max, window, cx);
            state.set_step(Some(gpui_kit::base::NumberStep::Fixed(step)), window, cx);
        });
    }
}

fn parse(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| value.is_finite())
}

fn number_text(value: Option<f64>) -> String {
    value
        .filter(|value| value.is_finite())
        .map_or_else(String::new, |value| value.to_string())
}

type NumberHandler = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;

/// What a NumberField keeps across frames: the subscription on its editor, the
/// handler from the latest frame, the caller's value as last seen, a value just
/// written into the editor (whose change event is not an edit), and whether the
/// caller's default value has had its chance.
struct NumberSync {
    handler: Rc<RefCell<Option<NumberHandler>>>,
    written: Rc<RefCell<Option<String>>>,
    seen: Option<Option<f64>>,
    started: bool,
    _subscription: Subscription,
}

/// A labelled number editor between a decrease and an increase Button, on the
/// shared NumberField Spec: the three parts in one row a sm gap apart, at the
/// field's control size; Up and Down step from the keyboard, as on the web.
#[derive(IntoElement)]
pub struct NumberField {
    field: Field,
    state: NumberFieldState,
    decrement: Option<SharedString>,
    increment: Option<SharedString>,
    disabled: bool,
    size: Option<InputSize>,
    value: Option<Option<f64>>,
    default_value: Option<f64>,
    min: Option<Option<f64>>,
    max: Option<Option<f64>>,
    step: Option<f64>,
    on_change: Option<NumberHandler>,
}

impl NumberField {
    /// Renders an existing editor. The step buttons use `(id, "decrement")`
    /// and `(id, "increment")`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &NumberFieldState,
    ) -> Self {
        Self::in_field(Field::new(appearance, id, label), state)
    }

    /// Renders an editor with the field's requirement and validation feedback.
    pub fn in_field(field: Field, state: &NumberFieldState) -> Self {
        Self {
            field,
            state: state.clone(),
            decrement: None,
            increment: None,
            disabled: false,
            size: None,
            value: None,
            default_value: None,
            min: None,
            max: None,
            step: None,
            on_change: None,
        }
    }

    /// Supplies localized accessible names for the two step buttons.
    pub fn step_labels(
        self,
        decrement: impl Into<SharedString>,
        increment: impl Into<SharedString>,
    ) -> Self {
        self.decrement_label(decrement).increment_label(increment)
    }

    /// The decrease action's accessible name; "Decrease" and the label by default.
    pub fn decrement_label(mut self, label: impl Into<SharedString>) -> Self {
        self.decrement = Some(label.into());
        self
    }

    /// The increase action's accessible name; "Increase" and the label by default.
    pub fn increment_label(mut self, label: impl Into<SharedString>) -> Self {
        self.increment = Some(label.into());
        self
    }

    /// Supporting text under the field.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.field = self.field.help(help);
        self
    }

    /// An application validation message, shown under the field and announced.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.field = self.field.error(error);
        self
    }

    /// The control height shared by the field and both steps; the region's by default.
    pub fn size(mut self, size: impl Into<InputSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// The number to show; `None` empties the field. Written only when it changes.
    pub fn value(mut self, value: Option<f64>) -> Self {
        self.value = Some(value);
        self
    }

    /// The number an empty, untouched editor starts from.
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value).filter(|value| value.is_finite());
        self
    }

    /// Inclusive lower bound; the decrease action rests at it.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(Some(min).filter(|min| min.is_finite()));
        self
    }

    /// Inclusive upper bound; the increase action rests at it.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(Some(max).filter(|max| max.is_finite()));
        self
    }

    /// Positive finite increment for both steps and the arrow keys.
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step).filter(|step| step.is_finite() && *step > 0.);
        self
    }

    /// Called with the new number after each edit or step; `None` while empty or unfinished.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Disables editing and both step buttons.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.field.appearance.clone();
        let id = self.field.id.clone();
        let input = self.state.input.clone();

        let (min, max, step) = *self.state.bounds.borrow();
        let (min, max, step) = (
            self.min.unwrap_or(min),
            self.max.unwrap_or(max),
            self.step.unwrap_or(step),
        );
        if min.zip(max).is_none_or(|(min, max)| min <= max) {
            self.state.constrain(min, max, step, window, cx);
        }

        let subscribed = input.clone();
        let sync = window.use_keyed_state((id.clone(), "number-sync"), cx, move |window, cx| {
            let handler: Rc<RefCell<Option<NumberHandler>>> = Rc::default();
            let written: Rc<RefCell<Option<String>>> = Rc::default();
            let (heard, skip) = (handler.clone(), written.clone());
            let subscription =
                cx.subscribe_in(&subscribed, window, move |_, input, event, window, cx| {
                    if !matches!(event, InputEvent::Change) {
                        return;
                    }
                    let text = input.read(cx).unmask_value().to_string();
                    // A value the caller writes is not an edit: the web's
                    // `onvaluechange` hears the user's edits and steps only.
                    if skip
                        .borrow_mut()
                        .take()
                        .is_some_and(|written| written == text)
                    {
                        return;
                    }
                    let handler = heard.borrow().clone();
                    if let Some(handler) = handler {
                        handler(parse(&text), window, cx);
                    }
                });
            NumberSync {
                handler,
                written,
                seen: None,
                started: false,
                _subscription: subscription,
            }
        });
        *sync.read(cx).handler.borrow_mut() = self.on_change;
        // The caller's value is written when it changes, never because the field
        // ran ahead of it; a default fills an empty editor once.
        let first = !sync.read(cx).started;
        let write = match self.value {
            Some(value) if sync.read(cx).seen != Some(value) => Some(value),
            None if first && input.read(cx).value().is_empty() => self.default_value.map(Some),
            _ => None,
        };
        sync.update(cx, |sync, _| {
            sync.started = true;
            if let Some(value) = self.value {
                sync.seen = Some(value);
            }
        });
        if let Some(value) = write {
            let (editor, written) = (input.clone(), sync.read(cx).written.clone());
            let apply = move |window: &mut Window, cx: &mut App| {
                let text = number_text(value);
                editor.update(cx, |state, cx| {
                    if state.unmask_value().as_ref() != text {
                        *written.borrow_mut() = Some(text.clone());
                        state.set_value(text, window, cx);
                    }
                });
            };
            // The first frame shows the starting number at once; a later write
            // waits for the frame to end.
            if first {
                apply(window, cx);
            } else {
                window.defer(cx, apply);
            }
        }

        let size = self.size.unwrap_or_else(|| a.control_size().into());
        let height = field_height(&a, size);
        // The web's `buttonStep`: an xs field keeps sm steps.
        let button = match size {
            InputSize::ThreeXs => ControlSize::ThreeXs,
            InputSize::TwoXs => ControlSize::TwoXs,
            InputSize::Xs | InputSize::Sm => ControlSize::Sm,
            InputSize::Md => ControlSize::Md,
            InputSize::Lg => ControlSize::Lg,
            InputSize::Xl => ControlSize::Xl,
            InputSize::TwoXl => ControlSize::TwoXl,
        };
        let side = a.control_height(Some(button));
        let current = self.state.value(cx);
        let slots = spec::resolve(spec::Props {});
        let focused = input.focus_handle(cx).is_focused(window);
        // The field is the web's Input: filled (a muted ground, the subtle edge)
        // where the region is quiet, outlined on the page ground elsewhere.
        let filled = a.quiet_defaults();
        let edge = if focused && !self.disabled {
            a.workspace_colors().focus
        } else if filled && !self.field.is_invalid() {
            a.workspace_colors().edge_subtle()
        } else {
            self.field.border_color()
        };
        let ground = if filled {
            super::feedback::colors(&a, Tone::Neutral).surface
        } else {
            a.palette().canvas
        };
        let label = self.field.label().clone();
        // Each step is the secondary Button's face (its edge, ink, hover and type)
        // on the kit's button, which tells assistive technology when it is disabled.
        let (bg, fg, border, hover_bg, hover_fg, hover_border) =
            resolve_button_colors(&a, ButtonVariant::Secondary, Tone::Neutral, false);
        let role = if matches!(
            button,
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs | ControlSize::Sm
        ) {
            TextRole::Caption
        } else {
            a.label_role()
        };
        let stepper = |part: &'static str,
                       name: SharedString,
                       glyph: &'static str,
                       rested: bool,
                       forward: bool| {
            let editor = input.clone();
            let inactive = self.disabled || rested;
            slots
                .step
                .apply_styled(KitButton::new((id.clone(), part)), &a)
                .accessibility_label(name)
                .disabled(inactive)
                .items_center()
                .justify_center()
                .size(side)
                .rounded(a.radius())
                .border_1()
                .border_color(border)
                .bg(bg)
                .text_color(fg)
                .font_family(a.sans_family())
                .type_role_tight(&a, role)
                .font_weight(FontWeight::MEDIUM)
                .hover(move |style| {
                    style
                        .bg(hover_bg)
                        .border_color(hover_border)
                        .text_color(hover_fg)
                })
                .when(inactive, |step| step.opacity(0.5))
                .on_click(move |_, window, cx| {
                    // Steps go through the editor, as the arrow keys do, so the
                    // bounds, the step and the change event are the editor's own.
                    editor.focus_handle(cx).focus(window, cx);
                    if forward {
                        window.dispatch_action(Box::new(Increment), cx);
                    } else {
                        window.dispatch_action(Box::new(Decrement), cx);
                    }
                })
                .child(glyph)
        };
        let decrement = stepper(
            "decrement",
            self.decrement
                .unwrap_or_else(|| format!("Decrease {label}").into()),
            "−",
            current.zip(min).is_some_and(|(value, min)| value <= min),
            false,
        );
        let increment = stepper(
            "increment",
            self.increment
                .unwrap_or_else(|| format!("Increase {label}").into()),
            "+",
            current.zip(max).is_some_and(|(value, max)| value >= max),
            true,
        );
        let editor = NumberInput::new(&input)
            .stepper(false)
            .disabled(self.disabled)
            .accessibility_label(self.field.control_label())
            .size_full()
            .input(
                Input::new(&input)
                    .aria_label(self.field.control_label())
                    .appearance(false)
                    .with_size(Size::Size(height))
                    .disabled(self.disabled)
                    .h_full()
                    .text_align(TextAlign::Center)
                    // The field's editable role, as the web's Input, not a size
                    // the kit would derive from the control height.
                    .font_family(a.sans_family())
                    .type_role(&a, a.field_role())
                    .font_features(crate::tabular_figures()),
            );
        let control = slots
            .input
            .apply_styled(div(), &a)
            .flex_1()
            .h(height)
            .rounded(a.radius())
            .border_1()
            .border_color(edge.gpui())
            .bg(ground.gpui())
            .font_family(a.sans_family())
            .type_role(&a, a.field_role())
            .when(self.disabled, |control| control.opacity(0.5))
            .child(editor);
        let row = slots
            .root
            .apply_styled(div(), &a)
            .child(decrement)
            .child(control)
            .child(increment);
        let focus = (!self.disabled).then(|| input.focus_handle(cx));
        div()
            .id(id)
            .test_support()
            .child(self.field.control(focus, row))
    }
}
