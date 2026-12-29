use super::choice::ChoiceSize;
use super::field::FieldLayout;
use crate::specs::slider as spec;
use crate::{Appearance, TextRole, TypeRole as _};
use gpui_kit as gpui;
use gpui_kit::{
    App, Bounds, BoxShadow, Element, ElementId, Entity, GlobalElementId, Hitbox,
    InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, MouseButton,
    ParentElement as _, Pixels, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    accesskit::{Action, ActionData},
    base::{LayoutDirection, LogicalStyledExt as _, SliderIndicator, SliderThumb, SliderTrack},
    div,
    prelude::FluentBuilder as _,
    px, relative,
};

pub use gpui::base::slider::{SliderEvent, SliderState, SliderValue};

/// A labeled, density-aware slider backed by GPUI Kit's numeric state.
#[derive(IntoElement)]
pub struct Slider {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    state: Entity<SliderState>,
    size: Option<ChoiceSize>,
    start_label: Option<SharedString>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    format: Option<Box<dyn Fn(f32) -> SharedString>>,
    beside: bool,
    caption: bool,
}

impl Slider {
    /// Connects the slider to state owned by the view. The supplied ID names the end
    /// thumb or the single thumb. Subscribe to [SliderEvent] to observe changes.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: &Entity<SliderState>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            size: None,
            start_label: None,
            help: None,
            error: None,
            disabled: false,
            format: None,
            beside: false,
            caption: false,
        }
    }

    /// Size of the row, the rail, the thumb and the text relative to Density. Defaults to the
    /// one that sits with the enclosing group's controls, else `Sm`.
    pub fn size(mut self, size: ChoiceSize) -> Self {
        self.size = Some(size);
        self
    }

    fn resolved_size(&self) -> ChoiceSize {
        self.size
            .unwrap_or_else(|| ChoiceSize::under(self.appearance.control_size()))
    }

    /// The Spec's parts at this size, the same as the web's.
    fn slots(&self) -> spec::Slots {
        spec::resolve(spec::Props {
            size: match self.resolved_size() {
                ChoiceSize::Xs => spec::Size::Xs,
                ChoiceSize::Sm => spec::Size::Sm,
                ChoiceSize::Md => spec::Size::Md,
                ChoiceSize::Lg => spec::Size::Lg,
                ChoiceSize::Xl => spec::Size::Xl,
            },
        })
    }

    /// Words the reading, on the screen and to assistive technology, as the web's `formatValue`.
    pub fn format_value(mut self, format: impl Fn(f32) -> SharedString + 'static) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// Sets the label, the track and the reading on one line, a `gap-md` apart.
    pub(crate) fn beside(mut self) -> Self {
        self.beside = true;
        self
    }

    /// Reads as a figure's own control under its drawing: the caption's type, the reading in
    /// the code face, a `gap-sm` apart, as the web's `visualizationControls` field.
    pub(crate) fn caption(mut self) -> Self {
        self.caption = true;
        self
    }

    /// Overrides the accessible name of the start thumb for range state.
    /// Its ID combines the slider ID and `start`. Supply a localized name for range sliders.
    pub fn start_label(mut self, label: impl Into<SharedString>) -> Self {
        self.start_label = Some(label.into());
        self
    }

    /// Supporting text under the readout, announced with the slider. It stays when an error joins it.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = super::field::nonempty(help.into());
        self
    }

    /// The current validation error, announced and shown under the slider.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = super::field::nonempty(error.into());
        self
    }

    /// Prevents changes from the pointer, keyboard and assistive technology.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The help and the error, said with the thumb as the web's `aria-describedby`.
    fn description(&self) -> Option<SharedString> {
        let said: Vec<&str> = self.help.iter().chain(self.error.iter()).map(SharedString::as_str).collect();
        (!said.is_empty()).then(|| said.join("
").into())
    }

    fn thumb(
        &self,
        start: bool,
        position: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let appearance = &self.appearance.for_app(cx);
        let state = self.state.read(cx);
        let id = if start {
            (self.id.clone(), "start").into()
        } else {
            self.id.clone()
        };
        let value = state.value();
        let min = if !start && value.is_range() {
            value.start()
        } else {
            state.min_value()
        };
        let max = if start {
            value.end()
        } else {
            state.max_value()
        };
        let current = if start { value.start() } else { value.end() };
        let said: SharedString = self.format.as_ref().map_or_else(|| current.to_string().into(), |format| format(current));
        let label = if start {
            self.start_label
                .clone()
                .unwrap_or_else(|| format!("{} (start)", self.label).into())
        } else {
            self.label.clone()
        };
        let step = state.accessibility_step();
        let focus = window
            .use_keyed_state((id.clone(), "slider-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
            .tab_index(0)
            .tab_stop(!self.disabled);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let slots = self.slots();
        let diameter = slots.thumb.resolve_box(appearance).unwrap_or(px(16.));
        let rail = slots.rail.resolve_thickness(appearance).unwrap_or(px(8.));
        let color = appearance.palette().primary.gpui();
        let ring = appearance.workspace_colors().focus.gpui();
        let state = &self.state;
        let pointer_focus = focus.clone();
        let move_thumb = move |delta: f32| {
            let state = state.clone();
            move |_: Option<&ActionData>, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| state.step_thumb(start, delta, window, cx));
            }
        };
        // The native thumb takes the pointer, so it reports hover and press. Under
        // the pointer the thumb grows by the level, as the web range thumb does,
        // about its own centre, so the track and the readout stay put.
        let native = SliderThumb::new(state)
            .start(start)
            .disabled(self.disabled)
            .size_full()
            .when(!self.disabled, |native| {
                native.block_mouse_except_scroll().capture_any_mouse_down(
                    move |event, window, cx| {
                        if event.button == MouseButton::Left {
                            pointer_focus.focus(window, cx);
                        }
                    },
                )
            });
        let (native, frame) = super::motion::control_motion(
            native,
            (id.clone(), "grow").into(),
            appearance,
            self.disabled,
            window,
            cx,
        );
        // The thumb grows in place, so it grows on the pop spring, as the web
        // range thumb's transition on `--reddb-motion-pop`.
        let hover = super::motion::pop_progress(
            (id.clone(), "grow-hover").into(),
            frame.hovered,
            self.disabled,
            appearance,
            window,
            cx,
        );
        let press = super::motion::pop_progress(
            (id.clone(), "grow-press").into(),
            frame.pressed,
            self.disabled,
            appearance,
            window,
            cx,
        );
        let grown = diameter * super::motion::range_scale(&appearance.motion_spec(), hover, press);
        // Grabbed, or focused from the keyboard, a bubble with the value rises over
        // the thumb on the settle spring, as the web grab bubble: 4px and faded
        // in, at once where the level has no spring. It repeats the readout, so it
        // stays out of the accessibility tree.
        let shown = !self.disabled
            && (frame.pressed || (focus.is_focused(window) && window.last_input_was_keyboard()));
        let rise = super::motion::settle_progress(
            (id.clone(), "bubble").into(),
            shown,
            self.disabled,
            appearance,
            window,
            cx,
        );
        let bubble = (rise > 0.001).then(|| {
            let gap = appearance.spatial().gap_sm();
            div()
                .absolute()
                .bottom_full()
                .left(grown / 2. - px(60.))
                .w(px(120.))
                .flex()
                .justify_center()
                .pb((gap - px(4.) * (1. - rise)).max(px(0.)))
                .opacity(rise.clamp(0., 1.))
                .child(
                    super::overlays::overlay(appearance, cx)
                        .px(appearance.spatial().inset_sm())
                        .type_role_tight(appearance, TextRole::Caption)
                        .whitespace_nowrap()
                        .child(said.clone()),
                )
        });
        let thumb = div()
            .id(id)
            .role(Role::Slider)
            .aria_label(label)
            .aria_value(said)
            .aria_numeric_value(current.into())
            .aria_min_numeric_value(min.into())
            .aria_max_numeric_value(max.into())
            .aria_numeric_value_step(step.into())
            .aria_orientation(gpui::accesskit::Orientation::Horizontal)
            .when_some(self.description(), |thumb, text| thumb.aria_description(text))
            .absolute()
            .inset_s(relative(position), cx)
            .ms(-grown / 2., cx)
            .top((rail - grown) / 2.)
            .size(grown)
            .rounded_full()
            .bg(color)
            .when(!self.disabled, |thumb| {
                let motion = appearance.motion_spec();
                // The web thumb's glow: the primary at the level's glow × 1.4, at
                // most 60%, so calm has none. The native thumb blocks the pointer,
                // so its hover and press drive the glow, as they drive the grow.
                let strength = (motion.glow_opacity * 1.4).min(0.6);
                let glow = color.opacity(strength);
                let spread = px(if frame.pressed { 3. } else { 2. });
                thumb
                    .when(strength > 0. && (frame.hovered || frame.pressed), |thumb| {
                        thumb.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), glow).spread_radius(spread),
                        ])
                    })
                    .focus_visible(move |style| {
                        style.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), ring).spread_radius(px(2.)),
                        ])
                    })
                    .on_a11y_action(Action::Increment, move_thumb(step))
                    .on_a11y_action(Action::Decrement, move_thumb(-step))
                    .on_a11y_action(Action::SetValue, {
                        let state = state.clone();
                        move |data: Option<&ActionData>, window, cx| {
                            if let Some(ActionData::NumericValue(value)) = data
                                && value.is_finite()
                            {
                                state.update(cx, |state, cx| {
                                    let position = if start {
                                        state.value().start()
                                    } else {
                                        state.value().end()
                                    };
                                    state.step_thumb(
                                        start,
                                        (*value as f32).clamp(min, max) - position,
                                        window,
                                        cx,
                                    );
                                });
                            }
                        }
                    })
                    .on_key_down({
                        let state = state.clone();
                        move |event, window, cx| {
                            if event.keystroke.modifiers.modified() {
                                return;
                            }
                            let forward = if rtl { -step } else { step };
                            let delta = match event.keystroke.key.as_str() {
                                "right" => forward,
                                "left" => -forward,
                                "up" => step,
                                "down" => -step,
                                "pageup" => 10. * step,
                                "pagedown" => -10. * step,
                                "home" => min - current,
                                "end" => max - current,
                                _ => return,
                            };
                            state
                                .update(cx, |state, cx| state.step_thumb(start, delta, window, cx));
                            cx.stop_propagation();
                        }
                    })
            })
            .child(native)
            .children(bubble);
        SliderSemantics {
            inner: thumb,
            disabled: self.disabled,
            #[cfg(feature = "test-support")]
            focus: focus.downgrade(),
        }
        .test_support()
        .when(!self.disabled || focus.is_focused(window), |thumb| {
            thumb.track_focus(&focus)
        })
    }
}

// GPUI exposes numeric and action builders on Div; its disabled flag lives on the node.
struct SliderSemantics<E> {
    inner: E,
    disabled: bool,
    #[cfg(feature = "test-support")]
    focus: gpui::WeakFocusHandle,
}

impl<E: InteractiveElement> InteractiveElement for SliderSemantics<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl<E: Element<PrepaintState = Option<Hitbox>>> Element for SliderSemantics<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }
    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector, window, cx)
    }
    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        #[cfg(feature = "test-support")]
        if !self.disabled
            && let Some(id) = id
        {
            crate::automation::bind_slider(window, cx, id, &self.focus);
        }
        self.inner
            .prepaint(id, inspector, bounds, layout, window, cx)
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner
            .paint(id, inspector, bounds, layout, prepaint, window, cx);
    }
    fn a11y_role(&self) -> Option<Role> {
        self.inner.a11y_role()
    }
    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        self.inner.write_a11y_info(node);
        if self.disabled {
            node.set_disabled();
        }
    }
}

impl gpui::RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let palette = appearance.palette();
        // One Spec draws the rail, the fill and the thumb here and on the web.
        let slots = self.slots();
        let field = self.resolved_size().field().slots(FieldLayout::Stacked);
        let inset = slots.thumb.resolve_box(appearance).unwrap_or(px(16.)) / 2.;
        let row = slots
            .control
            .resolve_height(appearance)
            .unwrap_or_else(|| appearance.spatial().control_height_sm());
        let field_gap = field
            .root
            .resolve_gap(appearance)
            .unwrap_or_else(|| appearance.spatial().gap_sm());
        let state = self.state.read(cx);
        let value = state.value();
        let position = state.percentage();
        let range = value.is_range();
        let start = range.then(|| self.thumb(true, position.start, window, cx));
        let end = self.thumb(false, position.end, window, cx);
        let value_text = match value {
            SliderValue::Single(value) => self.format.as_ref().map_or_else(|| value.to_string(), |format| format(value).into()),
            SliderValue::Range(start, end) => format!("{start} – {end}"),
        };
        let release = window.listener_for(&self.state, |state, _, _, cx| state.handle_release(cx));
        let release_out =
            window.listener_for(&self.state, |state, _, _, cx| state.handle_release(cx));
        // The web field: label, track and readout its own gap apart.
        div()
            .flex()
            .map(|field| {
                if self.beside {
                    let s = appearance.spatial();
                    field.w_full().min_w_0().items_center().gap(if self.caption { s.gap_sm() } else { s.gap_md() })
                } else {
                    field.flex_col().gap(field_gap)
                }
            })
            .font_family(appearance.sans_family())
            .type_role(appearance, if self.caption { TextRole::Caption } else { appearance.label_role() })
            // A disabled control takes its label down with it, as the web's Field.
            .text_color(if self.disabled { palette.muted.gpui() } else { palette.ink.gpui() })
            .child(if self.caption {
                div().child(self.label.clone())
            } else {
                field
                    .label
                    .apply_text(div(), appearance)
                    .when(self.disabled, |label| label.text_color(palette.muted.gpui()))
                    .child(self.label.clone())
            })
            .child(
                div()
                    .id((self.id.clone(), "track"))
                    .when(self.beside, |row| row.flex_1().min_w_0())
                    .when(self.disabled, |row| row.opacity(0.5).cursor_not_allowed())
                    .when(!self.disabled, |row| {
                        row.cursor_pointer()
                            .on_mouse_up(MouseButton::Left, release)
                            .on_mouse_up_out(MouseButton::Left, release_out)
                    })
                    .px(inset)
                    .child(
                        SliderTrack::new(&self.state)
                            .disabled(self.disabled)
                            .flex()
                            .items_center()
                            .h(row)
                            .w_full()
                            .child(
                                slots
                                    .rail
                                    .apply_styled(SliderIndicator::new(&self.state), appearance)
                                    .relative()
                                    .child(
                                        slots
                                            .fill
                                            .apply(div(), appearance)
                                            .absolute()
                                            .inset_s(relative(position.start), cx)
                                            .inset_e(relative(1. - position.end), cx),
                                    )
                                    .children(start)
                                    .child(end),
                            ),
                    ),
            )
            .child(if self.caption {
                div().font_family(appearance.mono_family()).child(value_text)
            } else {
                slots.output.apply(div(), appearance).child(value_text)
            })
            // The Field's own help and error, under the readout as on the web.
            .children(self.help.clone().map(|text| {
                field.help.apply_text(div(), appearance).id((self.id.clone(), "help")).role(Role::Label).aria_label(text.clone()).child(text)
            }))
            .children(self.error.clone().map(|text| {
                field.error.apply_text(div(), appearance).id((self.id.clone(), "error")).role(Role::Alert).aria_label(text.clone()).child(text)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::{Input, InputSize, Textarea, TextareaSize};
    use crate::{Density, Scheme};
    use gpui::{
        AppContext as _, Context, HeadlessAppContext, Render, WindowBounds, WindowOptions, open_window,
        platform, point, size, test::TestQueryExt as _, test::TestWindowExt as _,
        base::input::{InputState, TextareaState},
    };
    use std::sync::Arc;

    const SIZES: [(ChoiceSize, InputSize, TextareaSize); 5] = [
        (ChoiceSize::Xs, InputSize::Xs, TextareaSize::Xs),
        (ChoiceSize::Sm, InputSize::Sm, TextareaSize::Sm),
        (ChoiceSize::Md, InputSize::Md, TextareaSize::Md),
        (ChoiceSize::Lg, InputSize::Lg, TextareaSize::Lg),
        (ChoiceSize::Xl, InputSize::Xl, TextareaSize::Xl),
    ];

    struct Sheet {
        a: Appearance,
        rate: Entity<SliderState>,
        title: Entity<InputState>,
        notes: Entity<TextareaState>,
    }

    impl Render for Sheet {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            div().flex().items_start().children(SIZES.iter().enumerate().map(|(i, &(size, input, area))| {
                let id = move |name: &str| SharedString::from(format!("{name}-{i}"));
                let cell = move |name: usize, control: gpui::AnyElement| {
                    let name = SharedString::from(format!("cell-{i}-{name}"));
                    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w_full().child(control)
                };
                div().flex().flex_col().flex_none().w(px(280.)).children([
                    cell(0, Slider::new(a, id("rate"), "Rate", &self.rate).size(size).help("Of every request.").into_any_element()),
                    cell(1, Slider::new(a, id("locked"), "Locked", &self.rate).size(size).disabled(true).into_any_element()),
                    cell(2, Input::new(a, id("title"), &self.title, "Title").size(input).into_any_element()),
                    cell(3, Textarea::new(a, id("notes"), &self.notes, "Notes").size(area).into_any_element()),
                    cell(4, Textarea::new(a, id("more"), &self.notes, "More").size(area).rows(3).into_any_element()),
                ])
            }))
        }
    }

    // The heights the web draws, measured in a browser: a Slider with help, a disabled one, an
    // Input, and a Textarea of two rows and of three, at xs, sm, md and lg.
    #[test]
    fn every_size_is_as_tall_as_on_the_web_at_every_density() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        for (density, heights) in [
            (Density::Tiny, [[77., 58., 20., 42., 60.], [82., 62., 22., 46., 64.], [90., 68., 24., 54., 72.], [94., 72., 28., 68., 89.]]),
            (Density::Compact, [[86., 64., 20., 52., 73.], [99., 74., 24., 56., 77.], [109., 82., 28., 64., 85.], [117., 90., 36., 78., 102.]]),
            (Density::Comfortable, [[86., 64., 20., 52., 73.], [99., 74., 24., 60., 81.], [119., 90., 32., 68., 89.], [127., 98., 40., 82., 106.]]),
            (Density::Spacious, [[102., 76., 24., 60., 81.], [119., 90., 32., 68., 89.], [139., 106., 40., 76., 97.], [147., 114., 48., 90., 114.]]),
        ] {
            let (handle, a) = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
                let shown = a.clone();
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(1500.), px(900.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                };
                let sheet = open_window(options, cx, |window, cx| {
                    let rate = cx.new(|_| SliderState::new().default_value(40.));
                    let title = cx.new(|cx| InputState::new(window, cx));
                    let notes = cx.new(|cx| TextareaState::new(window, cx));
                    cx.new(|_| Sheet { a: shown, rate, title, notes })
                })
                .unwrap()
                .0;
                (sheet, a)
            });
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                for (i, column) in heights.iter().enumerate() {
                    let drawn: Vec<f32> = (0..column.len())
                        .map(|name| window.find_by_label(&format!("cell-{i}-{name}")).bounds().size.height.as_f32())
                        .collect();
                    assert!(
                        drawn.iter().zip(column).all(|(drawn, web)| (drawn - web).abs() <= 1.),
                        "{density:?} {:?}: {drawn:?}, on the web {column:?}",
                        SIZES[i].0,
                    );
                }
                // `Xl` keeps the text of `Lg` over a control of its own height.
                let tall = |i: usize, name: usize| window.find_by_label(&format!("cell-{i}-{name}")).bounds().size.height;
                let s = a.spatial();
                for name in [0, 1] {
                    let grown = tall(4, name) - tall(3, name);
                    assert_eq!(grown, s.control_height_xl() - s.control_height_lg(), "{density:?} Xl slider {name}");
                }
            })
            .unwrap();
        }
    }
}
