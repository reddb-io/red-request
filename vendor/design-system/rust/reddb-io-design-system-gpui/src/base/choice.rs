use super::{Field, FieldSize};
use super::roving::RovingFocus;
use crate::{
    Appearance, Color, ControlSize,
    specs::{checkbox as checkbox_spec, radio_group as radio_group_spec, switch as switch_spec},
};
use gpui::{
    AnyElement, App, Axis, Div, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    base::ElementExt as _,
    base::{
        Checkbox as NativeCheckbox, Radio as NativeRadio, RadioGroup as NativeRadioGroup,
        Switch as NativeSwitch,
    },
    component::Sizable as _,
    div,
    prelude::FluentBuilder as _,
    px,
};
use gpui_kit as gpui;
use std::rc::Rc;

/// The Checkbox tick keeps its own weight. The web draws it as two 2px token
/// strokes, not the `check` icon, so it doesn't follow the icon's stroke 2,
/// which at the tick's size would be about 1.1px.
const CHECKBOX_MARK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;

pub use gpui::base::CheckboxState;

type Change<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// Size of a Checkbox, a Switch, a RadioGroup or a Slider relative to Density, matching Web
/// `CHOICE_SIZES`: the mark, its target and the text beside it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChoiceSize {
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
    Xl,
}

impl ChoiceSize {
    /// The size that sits with a group's controls, as the web's `resolveChoiceSize`: a mark is
    /// quieter than the Buttons and fields beside it, so `sm` and `md` groups draw it at `sm`.
    pub(crate) fn under(group: ControlSize) -> Self {
        match group {
            ControlSize::ThreeXs | ControlSize::TwoXs | ControlSize::Xs => Self::Xs,
            ControlSize::Sm | ControlSize::Md => Self::Sm,
            ControlSize::Lg => Self::Md,
            ControlSize::Xl => Self::Lg,
            ControlSize::TwoXl => Self::Xl,
        }
    }

    /// The text beside it, the web's `CHOICE_FIELD_SIZES`.
    pub(super) fn field(self) -> FieldSize {
        match self {
            Self::Xs => FieldSize::Xs,
            Self::Sm => FieldSize::Md,
            Self::Md => FieldSize::Lg,
            Self::Lg | Self::Xl => FieldSize::Xl,
        }
    }

    /// A Switch's track or thumb at this size: its density role times the size's step, on whole
    /// even pixels, as the web's `round(nearest, …, 2px)`.
    fn switch(self, role: Pixels) -> Pixels {
        let step = match self {
            Self::Xs => 0.72,
            Self::Sm => return role,
            Self::Md => 1.2,
            Self::Lg => 1.4,
            Self::Xl => 1.6,
        };
        px((role.as_f32() * step / 2.).round() * 2.)
    }
}

struct ChoiceStyle {
    target: Pixels,
    glyph: Pixels,
    track: Pixels,
    thumb: Pixels,
    radius: Pixels,
    ink: Hsla,
    muted: Hsla,
    edge: Hsla,
    focus: Hsla,
    canvas: Hsla,
    off_track: Hsla,
    primary: Hsla,
    primary_active: Hsla,
    on_primary: Hsla,
}

impl ChoiceStyle {
    fn new(appearance: &Appearance) -> Self {
        let sizes = appearance
            .system
            .tokens
            .choice_spacing(appearance.density());
        let palette = appearance.palette();
        let roles = appearance.workspace_colors();
        let typography = appearance.system.tokens.typography();
        Self {
            // The web control square: the sm control height (22px at Tiny), not the
            // 24px pointer floor, which the web keeps for the hit area alone.
            target: appearance.spatial().control_height_sm(),
            glyph: px(sizes.glyph),
            track: px(sizes.switch_track),
            thumb: px(sizes.switch_thumb),
            radius: typography
                .choice_radius
                .map(px)
                .unwrap_or_else(|| appearance.radius()),
            ink: palette.ink.gpui(),
            muted: palette.muted.gpui(),
            edge: roles.edge.gpui(),
            focus: roles.focus.gpui(),
            canvas: palette.canvas.gpui(),
            off_track: appearance
                .config()
                .colors
                .muted
                .as_deref()
                .and_then(Color::from_hex)
                .unwrap_or(palette.sunken)
                .gpui(),
            primary: palette.primary.gpui(),
            primary_active: palette.primary_active.unwrap_or(palette.primary).gpui(),
            on_primary: palette.on_primary.gpui(),
        }
    }

    /// A control and its label in one row, `gap` apart: the web Field's inline
    /// gap. The label carries its own text role.
    fn row<T: Styled + StatefulInteractiveElement>(
        &self,
        row: T,
        gap: Pixels,
        disabled: bool,
    ) -> T {
        let row = row
            .flex()
            .items_center()
            .gap(gap)
            .min_h(self.target)
            .min_w(self.target)
            .flex_shrink_0()
            .rounded(self.radius);
        if disabled {
            row.cursor_not_allowed()
        } else {
            row.relative().cursor_pointer()
        }
    }

    /// The web's focus outline on a box, a track or a circle: 2px wide and
    /// 2px off its edge (`outline-2 outline-offset-2`), following its corners.
    /// A ring of its own, not the shared shadow ring: a shadow paints under
    /// the element, and the off track's translucent fill would show it through.
    /// `height` is the element the web outlines when it is taller than the
    /// painted shape: the Switch's `control-sm` input around its track.
    fn outline(
        &self,
        el: Div,
        ring: bool,
        radius: Pixels,
        height: Option<(Pixels, Pixels)>,
    ) -> Div {
        // Offset and width past the edge; the inset counts from inside the
        // 1px edge, as CSS absolute insets do.
        let reach = px(4.);
        let inset = -(reach + px(1.));
        let taller = height.map_or(px(0.), |(outlined, painted)| {
            ((outlined - painted) / 2.).max(px(0.))
        });
        el.when(ring, |el| {
            el.relative().child(
                div()
                    .absolute()
                    .top(inset - taller)
                    .left(inset)
                    .right(inset)
                    .bottom(inset - taller)
                    .border_2()
                    .border_color(self.focus)
                    .rounded(radius + reach),
            )
        })
    }

    /// The control's own focus handle and whether it shows its ring now. The
    /// row takes focus, but the ring belongs to the box or track, as the
    /// web's `peer-focus-visible` outline: GPUI styles only the focused
    /// element itself, so the handle is the caller's and the ring is painted
    /// where the web paints it.
    fn focus(
        &self,
        id: &ElementId,
        disabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (FocusHandle, bool) {
        let handle = window
            .use_keyed_state((id.clone(), "choice-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = !disabled && super::focus::keyboard_focused(&handle, window);
        (handle, ring)
    }

    fn slot(&self) -> Div {
        div()
            .flex()
            .items_center()
            .justify_center()
            .size(self.target)
            .flex_shrink_0()
    }

    /// The states over a box at rest: `el` carries its Spec's resting geometry,
    /// edge and ground, which the hover, selected and invalid states repaint.
    fn indicator_on(
        &self,
        el: Div,
        selected: bool,
        disabled: bool,
        motion: super::motion::ControlFrame,
    ) -> Div {
        el.flex()
            .items_center()
            .justify_center()
            .size(self.glyph * motion.scale)
            .flex_shrink_0()
            .border_1()
            .border_color(if motion.hovered {
                self.ink
            } else if selected {
                self.primary
            } else {
                self.edge
            })
            .bg(if selected && motion.hovered {
                self.primary_active
            } else if selected {
                self.primary
            } else {
                self.canvas
            })
            .when(disabled, |indicator| indicator.opacity(0.5))
    }
}

/// The box's scale while a check settles: 1 + press depth Ã— 2.4 the moment it
/// is checked (1.072 at tactile, 1.12 at playful), easing to 1 on the pop
/// spring's `settled`.
fn check_pop(press_scale: f32, settled: f32) -> f32 {
    1. + (1. - press_scale) * 2.4 * (1. - settled)
}

/// Flourish: a mark whose value (`key`) changed after it was drawn wiggles
/// once over the pop spring's run, at playful only (the level's `wiggle_deg`),
/// as the web `reddb-flourish-wiggle`. GPUI rotates only an SVG, so a box,
/// circle or thumb (a `div`) shows the wiggle's squash: (width, height) scale.
/// `None` at rest, at calm and under reduced motion.
fn wiggle(
    appearance: &Appearance,
    id: &ElementId,
    key: u64,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<(f32, f32)> {
    let deg = appearance.motion_spec().wiggle_deg;
    let run = super::motion::flourish_run(appearance, deg).filter(|_| !disabled);
    let t = super::motion::flourish_time(ElementId::from((id.clone(), "wiggle")), key, run, window, cx)?;
    let (_, width, height) = super::motion::wiggle_frame(t, deg);
    Some((width, height))
}

/// The web's `reddb-check-draw` over the check glyph's width, at `time` (0..1)
/// of the settle run: the short leg over the first 40%, then the long leg, each
/// keyframe on cubic-bezier(0.16, 1, 0.3, 1) as CSS eases every step. The glyph
/// (`M20 6 9 17l-5-5`, stroke 3 of 24) starts 2.5/24 in and turns at 9/24.
fn check_drawn(time: f32) -> f32 {
    const CURVE: [f32; 4] = [0.16, 1., 0.3, 1.];
    const START: f32 = 2.5 / 24.;
    const VERTEX: f32 = 9. / 24.;
    let time = time.clamp(0., 1.);
    if time < 0.4 {
        START + (VERTEX - START) * super::motion::eased(time / 0.4, CURVE)
    } else {
        VERTEX + (1. - VERTEX) * super::motion::eased((time - 0.4) / 0.6, CURVE)
    }
}

/// A controlled checkbox with a visible label and support for the mixed state.
#[derive(IntoElement)]
pub struct Checkbox {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    state: CheckboxState,
    size: Option<ChoiceSize>,
    disabled: bool,
    label_hidden: bool,
    cell: bool,
    cell_end: bool,
    note: Option<SharedString>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    on_change: Option<Change<CheckboxState>>,
}

impl Checkbox {
    /// Creates a checkbox with a stable ID and the current value.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: CheckboxState,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            state,
            size: None,
            disabled: false,
            label_hidden: false,
            cell: false,
            cell_end: false,
            note: None,
            help: None,
            error: None,
            required: None,
            on_change: None,
        }
    }

    /// Size of the box, its target and its text relative to Density. Defaults to the one that sits
    /// with the enclosing group's controls, else `Sm`.
    pub fn size(mut self, size: ChoiceSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the value from a plain checked flag, as the web's `checked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        self
    }

    /// Supporting text under the label, announced with the checkbox.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// An application-supplied validation message under the label: the box
    /// takes the danger edge and the message is an accessibility alert.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the label with an asterisk and supplies its localized spoken equivalent.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// A table cell's mark, as the web's KeyValueTable toggle: the box at its
    /// glyph (icon-size-md) with no larger minimum target, filling the cell's
    /// height so the whole column of its row takes the pointer. The row keeps
    /// its own height.
    pub(crate) fn cell(mut self, cell: bool) -> Self {
        self.cell = cell;
        // One mark in every cell, as the web's `dataTableCheck`, whatever the table's size.
        if cell {
            self.size = Some(ChoiceSize::Sm);
        }
        self
    }

    /// [`cell`](Self::cell) with the box at the cell's end and its whole width the
    /// target, as the web's DataTable selection column sets it.
    pub(crate) fn cell_end(mut self) -> Self {
        self.cell_end = true;
        self.cell(true)
    }

    /// Text drawn beside the checkbox that is announced with it, such as a count: the web's
    /// `aria-describedby`.
    pub(crate) fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Excludes the checkbox from activation and Tab navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keeps the label as the accessible name while drawing only the box, for
    /// a checkbox whose row or column already says what it marks.
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// Requests a new value. Update the application's state and redraw in this callback.
    pub fn on_change(
        mut self,
        change: impl Fn(&CheckboxState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let mut style = ChoiceStyle::new(&appearance);
        // The target square and the box at rest are the Spec's
        // (checkbox.spec.json), as the web's recipe extends it.
        let size = self
            .size
            .unwrap_or_else(|| ChoiceSize::under(appearance.control_size()));
        let slots = checkbox_spec::resolve(checkbox_spec::Props {
            size: match size {
                ChoiceSize::Xs => checkbox_spec::Size::Xs,
                ChoiceSize::Sm => checkbox_spec::Size::Sm,
                ChoiceSize::Md => checkbox_spec::Size::Md,
                ChoiceSize::Lg => checkbox_spec::Size::Lg,
                ChoiceSize::Xl => checkbox_spec::Size::Xl,
            },
        });
        style.target = slots.root.resolve_box(&appearance).unwrap_or(style.target);
        style.glyph = slots.r#box.resolve_box(&appearance).unwrap_or(style.glyph);
        if self.cell {
            style.target = style.glyph;
        }
        let mut field = Field::new(&appearance, self.id.clone(), self.label.clone()).size(size.field());
        if let Some(help) = self.help {
            field = field.help(help);
        }
        if let Some(error) = self.error {
            field = field.error(error);
        }
        if let Some(required) = self.required {
            field = field.required(required);
        }
        let invalid = field.is_invalid();
        // The web's `feedback-danger-border`.
        let danger = super::feedback::colors(&appearance, super::Tone::Danger)
            .border
            .gpui();
        // The check draws itself from its short leg to its long one over the
        // settle time, on the web's `reddb-check-draw` keyframes. Clearing it
        // is immediate.
        let draw_ms = appearance
            .settle()
            .filter(|_| !self.disabled)
            .map_or(0, |(_, run)| run.as_millis() as u32);
        let drawn = check_drawn(super::motion::transition_time(
            ElementId::from((self.id.clone(), "check-draw")),
            self.state == CheckboxState::Checked,
            draw_ms,
            window,
            cx,
        ));
        // Checked, the box pops in place and settles on the level's pop
        // spring, as the web's `reddb-check-pop`; a clear does not pop.
        let checked = self.state == CheckboxState::Checked;
        let settled = super::motion::pop_progress(
            ElementId::from((self.id.clone(), "check-pop")),
            checked,
            self.disabled,
            &appearance,
            window,
            cx,
        );
        // Flourish: changed after it was drawn, the box wiggles at playful.
        let key = match self.state {
            CheckboxState::Checked => 1,
            CheckboxState::Unchecked => 0,
            _ => 2,
        };
        let wiggle = wiggle(&appearance, &self.id, key, self.disabled, window, cx);
        let (focus, ring) = style.focus(&self.id, self.disabled, window, cx);
        let (control, mut motion) = super::motion::selection_motion(
            NativeCheckbox::new(self.id.clone()).track_focus(&focus),
            self.id,
            &appearance,
            self.disabled,
            window,
            cx,
        );
        if checked {
            motion.scale *= check_pop(appearance.motion_spec().press_scale, settled);
        }
        let indicator = style
            .indicator_on(
                slots.r#box.apply_styled(div(), &appearance),
                self.state != CheckboxState::Unchecked,
                self.disabled,
                motion,
            )
            // The web's invalid edge, over hover and the checked edge.
            .when(invalid, |indicator| indicator.border_color(danger))
            .when_some(wiggle, |indicator, (width, height)| {
                let side = style.glyph * motion.scale;
                indicator.w(side * width).h(side * height)
            })
            .when(self.state == CheckboxState::Checked, |indicator| {
                let check = style.glyph * 0.85;
                indicator.child(
                    div().w(check).flex().child(
                        div().w(check * drawn).overflow_hidden().child(
                            div().w(check).flex_shrink_0().child(
                                gpui::component::Icon::default()
                                    .data(CHECKBOX_MARK)
                                    .with_size(check)
                                    .text_color(style.on_primary),
                            ),
                        ),
                    ),
                )
            })
            .when(self.state == CheckboxState::Indeterminate, |indicator| {
                // The web's stroke: heavier on the biggest boxes.
                let stroke = if matches!(size, ChoiceSize::Lg | ChoiceSize::Xl) { px(3.) } else { px(2.) };
                indicator.child(div().w(style.glyph / 2.).h(stroke).bg(style.on_primary))
            });
        let indicator = style.outline(indicator, ring, style.radius, None);
        let gap = size.field().inline_gap(&appearance);
        let name = field.control_label();
        let name = self.note.map_or(name.clone(), |note| format!("{name}\n{note}").into());
        let row = style
            .row(
                control
                    .state(self.state)
                    .disabled(self.disabled)
                    .accessibility_label(name)
                    .when_some(self.on_change, |control, change| {
                        control.on_change(move |state, _, window, cx| change(&state, window, cx))
                    }),
                gap,
                self.disabled,
            )
            .child(style.slot().child(indicator))
            .when(!self.label_hidden, |row| row.child(field.choice_label(self.disabled)))
            .when(self.cell, |row| row.h_full().justify_center())
            .when(self.cell_end, |row| row.w_full().justify_end());
        if self.cell {
            return row.into_any_element();
        }
        // The web's inline Field: help and error under the label.
        field.choice(row, style.target + gap)
    }
}

/// A controlled binary switch that keeps its on/off position visible without color.
#[derive(IntoElement)]
pub struct Switch {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    checked: bool,
    size: Option<ChoiceSize>,
    disabled: bool,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    on_change: Option<Change<bool>>,
}

impl Switch {
    /// Creates a switch with a stable ID and the current checked value.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            checked,
            size: None,
            disabled: false,
            help: None,
            error: None,
            required: None,
            on_change: None,
        }
    }

    /// Size of the track, its thumb and its text relative to Density. Defaults to the one that sits
    /// with the enclosing group's controls, else `Sm`.
    pub fn size(mut self, size: ChoiceSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Supporting text under the label, announced with the switch.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// An application-supplied validation message under the label: the track
    /// takes the danger edge and the message is an accessibility alert.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the label with an asterisk and supplies its localized spoken equivalent.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Excludes the switch from activation and Tab navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Requests a new checked value. Update the application's state and redraw in this callback.
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let mut style = ChoiceStyle::new(&appearance);
        // The control-height target is the Spec's (switch.spec.json), as the
        // web's recipe extends it; the track and thumb are drawn here.
        let size = self
            .size
            .unwrap_or_else(|| ChoiceSize::under(appearance.control_size()));
        style.track = size.switch(style.track);
        style.thumb = size.switch(style.thumb);
        let slots = switch_spec::resolve(switch_spec::Props {
            size: match size {
                ChoiceSize::Xs => switch_spec::Size::Xs,
                ChoiceSize::Sm => switch_spec::Size::Sm,
                ChoiceSize::Md => switch_spec::Size::Md,
                ChoiceSize::Lg => switch_spec::Size::Lg,
                ChoiceSize::Xl => switch_spec::Size::Xl,
            },
        });
        style.target = slots
            .root
            .resolve_height(&appearance)
            .unwrap_or(style.target);
        let mut field = Field::new(&appearance, self.id.clone(), self.label.clone()).size(size.field());
        if let Some(help) = self.help {
            field = field.help(help);
        }
        if let Some(error) = self.error {
            field = field.error(error);
        }
        if let Some(required) = self.required {
            field = field.required(required);
        }
        let invalid = field.is_invalid();
        // The web's `feedback-danger-border`.
        let danger = super::feedback::colors(&appearance, super::Tone::Danger)
            .border
            .gpui();
        let pad = ((style.track - style.thumb) / 2. - px(1.)).max(px(0.));
        let track_width = style.track * 1.75;
        let travel = (track_width - style.thumb - pad * 2. - px(2.)).max(px(0.));
        let checked = self.checked;
        let thumb_base = div().size(style.thumb).rounded_full().bg(if checked {
            style.on_primary
        } else {
            style.muted
        });
        // The thumb settles on the motion level's spring, overshooting a
        // little at expressive and playful; calm and reduced motion jump.
        let position = super::motion::settle_progress(
            self.id.clone(),
            checked,
            self.disabled,
            &appearance,
            window,
            cx,
        );
        // Flourish: switched after it was drawn, the thumb wiggles at playful.
        let wiggle = wiggle(&appearance, &self.id, u64::from(checked), self.disabled, window, cx);
        let id = self.id.clone();
        let (focus, ring) = style.focus(&self.id, self.disabled, window, cx);
        let (control, motion) = super::motion::selection_motion(
            NativeSwitch::new(self.id.clone()).track_focus(&focus),
            self.id,
            &appearance,
            self.disabled,
            window,
            cx,
        );
        // While held, the thumb stretches toward where it will go: four times
        // the press compression (12% wider at tactile, 20% at playful, none
        // when calm), kept inside the track by giving up as much travel at the
        // far end. The stretch is in place, so it springs on the pop spring;
        // the thumb's travel stays on the settle spring.
        let held = super::motion::pop_progress(
            ElementId::from((id, "stretch")),
            motion.pressed,
            self.disabled,
            &appearance,
            window,
            cx,
        );
        let depth = 1. - appearance.motion_spec().press_scale;
        let stretch = style.thumb * (depth * 4. * held).max(0.);
        let (width, height) = wiggle.unwrap_or((1., 1.));
        let thumb = thumb_base
            .relative()
            .w((style.thumb + stretch) * width)
            .h(style.thumb * height)
            .left((travel - stretch) * position);
        let track = div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .h(style.track)
            .w(track_width)
            .px(pad)
            .rounded_full()
            .border_1()
            .border_color(if invalid {
                // The web's invalid edge, over hover and the checked edge.
                danger
            } else if motion.hovered {
                style.ink
            } else if self.checked {
                style.primary
            } else {
                style.edge
            })
            .bg(if self.checked && motion.hovered {
                style.primary_active
            } else if self.checked {
                style.primary
            } else {
                style.off_track
            })
            .when(self.disabled, |track| track.opacity(0.5))
            .child(thumb);
        let track = style.outline(track, ring, track_width, Some((style.target, style.track)));
        let gap = size.field().inline_gap(&appearance);
        let row = style
            .row(
                control
                    .checked(self.checked)
                    .disabled(self.disabled)
                    .accessibility_label(field.control_label())
                    .when_some(self.on_change, |control, change| {
                        control
                            .on_change(move |checked, _, window, cx| change(&checked, window, cx))
                    }),
                gap,
                self.disabled,
            )
            .child(track)
            .child(field.choice_label(self.disabled));
        // The web's inline Field: help and error under the label, past the
        // control's width (the wider of the touch floor and the track).
        let width = track_width.max(appearance.spatial().target_min());
        field.choice(row, width + gap)
    }
}

/// One choice in a radio group. IDs must be unique and stable within the group.
pub struct RadioOption {
    id: usize,
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

impl RadioOption {
    /// Creates a choice with an application-owned ID and a visible label.
    pub fn new(id: usize, label: impl Into<SharedString>) -> Self {
        Self {
            id,
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Adds supporting text drawn below the label and announced by assistive technology.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Excludes this option from selection and keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// How a RadioGroup draws its options, matching Web `RadioGroupVariant`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RadioGroupVariant {
    /// Plain rows: the circle, then the label and its description.
    #[default]
    List,
    /// Each option framed in a padded, rounded control edge, its label in the
    /// body role; two columns once the group is the `lg` container wide.
    Cards,
}

type Media = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// A named group with a single Tab stop and arrow-key selection: controlled
/// through `selected`, or uncontrolled from `default_value`.
#[derive(IntoElement)]
pub struct RadioGroup {
    appearance: Appearance,
    id: ElementId,
    legend: SharedString,
    options: Vec<RadioOption>,
    selected: Option<usize>,
    controlled: bool,
    default_value: Option<usize>,
    variant: RadioGroupVariant,
    size: Option<ChoiceSize>,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: Option<SharedString>,
    option_media: Option<Media>,
    disabled: bool,
    on_change: Option<Change<usize>>,
}

impl RadioGroup {
    /// Creates a vertical list of radio options under a visible legend.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
        options: impl IntoIterator<Item = RadioOption>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            legend: legend.into(),
            options: options.into_iter().collect(),
            selected: None,
            controlled: false,
            default_value: None,
            variant: RadioGroupVariant::default(),
            size: None,
            help: None,
            error: None,
            required: None,
            option_media: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Supplies the current selected option ID, if any: the web's `value`.
    /// The application stores each change and redraws.
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self.controlled = true;
        self
    }

    /// The option selected first when the application does not supply
    /// `selected`; the group then keeps its own selection, as the web's
    /// `defaultValue`.
    pub fn default_value(mut self, id: usize) -> Self {
        self.default_value = Some(id);
        self
    }

    /// Plain rows (the default) or framed cards.
    pub fn variant(mut self, variant: RadioGroupVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Size of the circles, their targets, the text and the rhythm relative to Density. Defaults to the one that sits
    /// with the enclosing group's controls, else `Sm`.
    pub fn size(mut self, size: ChoiceSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Supporting text under the options, announced with every radio.
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = super::fieldset::nonempty(help.into());
        self
    }

    /// An application-supplied validation message under the options: the
    /// circles take the danger edge and the message is an accessibility alert.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = super::fieldset::nonempty(error.into());
        self
    }

    /// Marks the group as required with its localized spoken equivalent. The
    /// web draws no mark for a required group, and neither does this.
    pub fn required(mut self, announcement: impl Into<SharedString>) -> Self {
        self.required = Some(announcement.into());
        self
    }

    /// Noninteractive media or metadata before each option's label, built
    /// from its ID. The label and description remain the accessible text.
    pub fn option_media(
        mut self,
        media: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.option_media = Some(Rc::new(media));
        self
    }

    /// Excludes every option from activation and keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Requests selection by option ID. The application stores the value and redraws.
    pub fn on_change(mut self, change: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = self.appearance.for_app(cx);
        let mut style = ChoiceStyle::new(&appearance);
        let cards = self.variant == RadioGroupVariant::Cards;
        let size = self
            .size
            .unwrap_or_else(|| ChoiceSize::under(appearance.control_size()));
        // The resting geometry is the Spec's (radio-group.spec.json), as the
        // web's recipe extends it: the rhythm, the target square, the round
        // box, the roles and the cards' frame. States are drawn here.
        let slots = radio_group_spec::resolve(radio_group_spec::Props {
            variant: if cards {
                radio_group_spec::Variant::Cards
            } else {
                radio_group_spec::Variant::List
            },
            size: match size {
                ChoiceSize::Xs => radio_group_spec::Size::Xs,
                ChoiceSize::Sm => radio_group_spec::Size::Sm,
                ChoiceSize::Md => radio_group_spec::Size::Md,
                ChoiceSize::Lg => radio_group_spec::Size::Lg,
                ChoiceSize::Xl => radio_group_spec::Size::Xl,
            },
        });
        style.target = slots
            .choice
            .resolve_box(&appearance)
            .unwrap_or(style.target);
        style.glyph = slots.r#box.resolve_box(&appearance).unwrap_or(style.glyph);
        let palette = appearance.palette();
        let danger = super::feedback::colors(&appearance, super::Tone::Danger)
            .border
            .gpui();
        let invalid = self.error.is_some();
        // Uncontrolled, the group keeps its own choice, first `default_value`.
        let local = window.use_keyed_state((self.id.clone(), "radio-value"), cx, {
            let initial = self.default_value;
            move |_, _| initial
        });
        let selected = if self.controlled {
            self.selected
        } else {
            *local.read(cx)
        };
        let select: Change<usize> = {
            let local = local.clone();
            let change = self.on_change.clone();
            Rc::new(move |id: &usize, window: &mut Window, cx: &mut App| {
                local.update(cx, |value, cx| {
                    *value = Some(*id);
                    cx.notify();
                });
                if let Some(change) = &change {
                    change(id, window, cx);
                }
            })
        };
        // Every radio is described by its own description, then the group's
        // help and error, as the web's `aria-describedby`.
        let group_description = [self.help.clone(), self.error.clone()]
            .into_iter()
            .flatten()
            .map(|text| text.to_string())
            .collect::<Vec<_>>();
        // A message that shows up after the first render comes out from under the choices.
        let frames = super::motion::message_frames(
            self.id.clone(),
            self.help.is_some(),
            self.error.is_some(),
            &appearance,
            window,
            cx,
        );
        let enabled = self
            .options
            .iter()
            .filter(|option| !self.disabled && !option.disabled)
            .map(|option| option.id)
            .collect();
        let focus = window
            .use_keyed_state((self.id.clone(), "radio-focus"), cx, |_, _| {
                RovingFocus::default()
            })
            .read(cx)
            .prepare(enabled, selected, cx);
        // Cards pair up from the `lg` container, the web's
        // `@lg/radio-cards:grid-cols-2`, read from the group's last width.
        let breakpoint = appearance.container(crate::ContainerStep::Lg);
        let wide = window.use_keyed_state((self.id.clone(), "radio-wide"), cx, |_, _| false);
        let columns = if cards && *wide.read(cx) { 2 } else { 1 };
        let total = self.options.len();
        let rows = self
            .options
            .into_iter()
            .enumerate()
            .map(|(position, option)| {
                let disabled = self.disabled || option.disabled;
                let checked = selected == Some(option.id);
                let id = option.id;
                let target = ElementId::from((self.id.clone(), id.to_string()));
                // The ring on the circle, not the row, as the web's.
                let ring = !disabled
                    && focus
                        .target(id)
                        .is_some_and(|(handle, _)| super::focus::keyboard_focused(handle, window));
                // The dot pops in on the pop spring, as the web dot's scale;
                // changed after it was drawn, the circle wiggles at playful.
                let dot = super::motion::pop_progress(
                    ElementId::from((target.clone(), "dot")),
                    checked,
                    disabled,
                    &appearance,
                    window,
                    cx,
                );
                // Only the newly chosen circle wiggles, as the web's `change` fires on it alone.
                let wiggle = wiggle(&appearance, &target, u64::from(checked), disabled, window, cx)
                    .filter(|_| checked);
                let (radio, motion) = super::motion::selection_motion(
                    NativeRadio::new(target.clone()),
                    target,
                    &appearance,
                    disabled,
                    window,
                    cx,
                );
                let description = option
                    .description
                    .iter()
                    .map(|text| text.to_string())
                    .chain(group_description.iter().cloned())
                    .collect::<Vec<_>>()
                    .join("\n");
                let select = select.clone();
                let radio = radio
                    .set_position(position + 1, total)
                    .checked(checked)
                    .disabled(disabled)
                    .accessibility_label(option.label.clone())
                    .when(!description.is_empty(), |row| {
                        row.aria_description(description)
                    })
                    .when_some(focus.target(id), |row, (handle, tab_stop)| {
                        row.track_focus(handle).tab_stop(tab_stop)
                    })
                    .on_change(move |_, _, window, cx| select(&id, window, cx));
                let indicator = style
                    .indicator_on(
                        slots.r#box.apply_styled(div(), &appearance),
                        checked,
                        disabled,
                        motion,
                    )
                    // The web's invalid edge, over hover and the checked edge.
                    .when(invalid, |indicator| indicator.border_color(danger))
                    .when_some(wiggle, |indicator, (width, height)| {
                        let side = style.glyph * motion.scale;
                        indicator.w(side * width).h(side * height)
                    })
                    .when(checked, |indicator| {
                        indicator.child(
                            div()
                                .size(style.glyph * 0.4 * dot.max(0.))
                                .rounded_full()
                                .bg(style.on_primary),
                        )
                    });
                let indicator = style.outline(indicator, ring, style.glyph, None);
                let media = self
                    .option_media
                    .as_ref()
                    .map(|media| media(id, window, cx));
                let content = slots
                    .content
                    .apply(div(), &appearance)
                    .flex_col()
                    .children(media)
                    .child(
                        slots
                            .label
                            .apply_text(div(), &appearance)
                            .child(option.label),
                    )
                    .when_some(option.description, |content, description| {
                        content.child(
                            slots
                                .description
                                .apply_text(div(), &appearance)
                                .child(description),
                        )
                    });
                slots
                    .option
                    .apply_styled(radio, &appearance)
                    .min_h(style.target)
                    .min_w_0()
                    .font_family(appearance.sans_family())
                    .when(cards, |card| {
                        // The web's cards: the selected ground and an ink edge
                        // when checked, the hover ground under the pointer.
                        card.when(checked, |card| {
                            card.bg(palette.selected.gpui()).border_color(style.ink)
                        })
                        .when(motion.hovered && !checked, |card| {
                            card.bg(palette.hover.gpui())
                        })
                        .when(disabled, |card| card.opacity(0.5))
                    })
                    .when(disabled, |row| {
                        row.cursor_not_allowed().text_color(style.muted)
                    })
                    .when(!disabled, |row| row.cursor_pointer())
                    .child(style.slot().child(indicator))
                    .child(content)
            })
            .collect::<Vec<_>>();
        let list = slots
            .list
            .apply(div(), &appearance)
            .id((self.id.clone(), "list"));
        let list = if columns == 2 {
            list.grid().grid_cols(2)
        } else {
            list.flex_col()
        };
        // The web fieldset: the legend above the list, the help and error
        // under it; the Spec's root carries that rhythm at each size.
        let legend = super::fieldset::slots(size.field())
            .legend
            .apply_text(div(), &appearance)
            .when(self.disabled, |legend| legend.text_color(style.muted))
            .child(self.legend.clone());
        let name: SharedString = match &self.required {
            Some(required) => format!("{}\n{required}", self.legend).into(),
            None => self.legend.clone(),
        };
        let id = self.id.clone();
        let on_change = select;
        slots
            .root
            .apply_styled(NativeRadioGroup::new(self.id), &appearance)
            .flex_col()
            .w_full()
            .aria_label(name)
            .on_key_down(move |event, window, cx| {
                let axis = match event.keystroke.key.as_str() {
                    "left" | "right" => Axis::Horizontal,
                    _ => Axis::Vertical,
                };
                if let Some(id) = focus.move_focus(axis, event, window, cx)
                    && Some(id) != selected
                {
                    on_change(&id, window, cx);
                }
            })
            .child(legend)
            .child(super::motion::shaken(
                list.when(cards, |list| {
                    list.on_prepaint(move |bounds, _, cx| {
                        let now = bounds.size.width >= breakpoint;
                        if *wide.read(cx) != now {
                            wide.update(cx, |wide, cx| {
                                *wide = now;
                                cx.notify();
                            });
                        }
                    })
                })
                .children(rows)
                .into_any_element(),
                frames.shake,
            ))
            .children(self.help.map(|help| {
                super::motion::arriving(super::fieldset::help_text(&appearance, &id, size.field(), help), frames.help)
            }))
            .children(self.error.map(|error| {
                super::motion::arriving(super::fieldset::error_text(&appearance, &id, size.field(), error), frames.error)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{check_drawn, check_pop};

    #[test]
    fn the_check_draws_its_short_leg_then_its_long_one_as_the_web() {
        // Nothing shows at the start, the short leg is whole at 40%, all at the end.
        assert!(check_drawn(0.) <= 2.5 / 24. + 1e-6);
        assert!((check_drawn(0.4) - 9. / 24.).abs() < 1e-5);
        assert_eq!(check_drawn(1.), 1.);
        // Each leg is an ease-out: most of it lands in its first half.
        assert!(check_drawn(0.2) > 2.5 / 24. + (9. - 2.5) / 24. * 0.8);
        assert!(check_drawn(0.7) > 9. / 24. + 15. / 24. * 0.8);
        // It never runs back.
        let mut last = 0.;
        for step in 0..=100 {
            let drawn = check_drawn(step as f32 / 100.);
            assert!(drawn >= last - 1e-6);
            last = drawn;
        }
    }

    #[test]
    fn a_checked_box_pops_by_the_level_and_settles_to_its_size() {
        // The web's `reddb-check-pop`: 1 + press depth Ã— 2.4.
        assert!((check_pop(0.97, 0.) - 1.072).abs() < 1e-5);
        assert!((check_pop(0.95, 0.) - 1.12).abs() < 1e-5);
        assert!(check_pop(0.96, 0.) > check_pop(0.97, 0.));
        assert!(check_pop(0.95, 0.) > check_pop(0.96, 0.));
        assert_eq!(check_pop(1., 0.), 1.);
        assert_eq!(check_pop(0.97, 1.), 1.);
    }
}

#[cfg(test)]
mod field_tests {
    use super::*;
    use crate::{Density, Scheme};
    use gpui::{
        AppContext as _, Bounds, Context, HeadlessAppContext, Render, Role, WindowBounds,
        WindowOptions, open_window, platform, point, size, test::TestQueryExt as _,
        test::TestWindowExt as _,
    };
    use std::sync::Arc;

    struct Terms {
        a: Appearance,
    }

    impl Render for Terms {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            div().child(
                Checkbox::new(a, "terms", "Accept the terms", CheckboxState::Unchecked)
                    .checked(true)
                    .help("Shown on the invoice.")
                    .error("Accept the terms to continue.")
                    .required("required"),
            )
        }
    }

    // The web's inline Field: help and error under the label, past the
    // control and the row's gap; the error is an alert.
    #[test]
    fn help_and_error_sit_under_the_label_as_the_web_field() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, indent) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let indent = a.spatial().control_height_sm() + a.spatial().gap_md();
            let (handle, _) = open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(480.), px(200.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Terms { a }),
            )
            .unwrap();
            (handle, indent)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let help = window.find_by_label("Shown on the invoice.");
            let error = window.find_by_label("Accept the terms to continue.");
            assert_eq!(help.bounds().left(), indent);
            assert_eq!(error.bounds().left(), indent);
            assert_eq!(error.role(), Some(Role::Alert));
        })
        .unwrap();
    }

    const SIZES: [ChoiceSize; 5] = [ChoiceSize::Xs, ChoiceSize::Sm, ChoiceSize::Md, ChoiceSize::Lg, ChoiceSize::Xl];
    const NAMES: [&str; 5] = ["xs", "sm", "md", "lg", "xl"];

    struct Sizes {
        a: Appearance,
    }

    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            div().flex().flex_col().items_start().children(SIZES.iter().zip(NAMES).map(|(size, name)| {
                // Required, so the control's name differs from its Field's.
                Checkbox::new(a, name, name, CheckboxState::Checked).size(*size).required("on")
            }))
            .children(SIZES.iter().zip(NAMES).map(|(size, name)| {
                let id = SharedString::from(format!("switch {name}"));
                Switch::new(a, id.clone(), id, true).size(*size).required("on")
            }))
        }
    }

    // Each size's row is as tall as its target, the web's `control-height-*`, at every Density;
    // the switch tracks are the web's rounded ones.
    #[test]
    fn every_size_stands_on_its_own_target_at_every_density() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        for (density, tracks) in [
            (Density::Tiny, [14., 20., 24., 28., 32.]),
            (Density::Compact, [16., 22., 26., 30., 36.]),
            (Density::Comfortable, [18., 24., 28., 34., 38.]),
            (Density::Spacious, [24., 32., 38., 44., 52.]),
        ] {
            let (handle, a) = app.update(|cx| {
                let a = Appearance::initialize(cx, Scheme::Light).region(Some(density));
                let view = a.clone();
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(480.), px(600.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                };
                let (handle, _) = open_window(options, cx, |_, cx| cx.new(|_| Sizes { a: view })).unwrap();
                (handle, a)
            });
            let role = ChoiceStyle::new(&a).track;
            assert_eq!(SIZES.map(|size| size.switch(role).as_f32()), tracks, "{density:?}");
            let s = a.spatial();
            let targets = [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                for (name, target) in NAMES.into_iter().zip(targets) {
                    let label = format!("{name}
on");
                    assert_eq!(window.find_by_label(label.as_str()).bounds().size.height, target, "{name} at {density:?}");
                    let switch = format!("switch {name}
on");
                    assert_eq!(window.find_by_label(switch.as_str()).bounds().size.height, target, "{switch} at {density:?}");
                }
            })
            .unwrap();
        }
    }

    // The web's `resolveChoiceSize` and `resolveFieldSize`.
    #[test]
    fn a_choice_and_its_text_follow_the_group() {
        use ControlSize as G;
        let groups = [G::ThreeXs, G::TwoXs, G::Xs, G::Sm, G::Md, G::Lg, G::Xl, G::TwoXl];
        use ChoiceSize as C;
        assert_eq!(groups.map(C::under), [C::Xs, C::Xs, C::Xs, C::Sm, C::Sm, C::Md, C::Lg, C::Xl]);
        use FieldSize as F;
        assert_eq!(groups.map(F::under), [F::Xs, F::Xs, F::Xs, F::Md, F::Md, F::Lg, F::Xl, F::Xl]);
        for group in groups {
            assert_eq!(C::under(group).field(), F::under(group));
        }
    }

    struct Regions {
        a: Appearance,
        changes: Vec<usize>,
    }

    impl Render for Regions {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = cx.entity();
            div().child(
                RadioGroup::new(
                    &self.a,
                    "region",
                    "Region",
                    [
                        RadioOption::new(1, "Brazil"),
                        RadioOption::new(2, "Europe"),
                        RadioOption::new(3, "Asia"),
                    ],
                )
                .default_value(1)
                .error("Choose a region.")
                .on_change(move |id, _, cx| entity.update(cx, |view, _| view.changes.push(*id))),
            )
        }
    }

    // Uncontrolled, the group starts on `default_value` and keeps each choice
    // itself, as the web's `defaultValue`; the error is an alert under it.
    #[test]
    fn an_uncontrolled_group_keeps_its_own_choice() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, view) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(480.), px(240.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Regions {
                        a,
                        changes: Vec::new(),
                    })
                },
            )
            .unwrap()
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find_by_label("Choose a region.").role(),
                Some(Role::Alert)
            );
            assert_eq!(window.find_by_label("Brazil").checked(), Some(true));
            // Down moves the choice; the application stores nothing, yet the
            // group draws Europe chosen.
            window.focus_next(cx);
            window.render_frame(cx);
            window.press("down", cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).changes, [2]);
            assert_eq!(window.find_by_label("Europe").checked(), Some(true));
            assert_eq!(window.find_by_label("Brazil").checked(), Some(false));
        })
        .unwrap();
    }

    struct Toggles {
        a: Appearance,
        changes: Vec<&'static str>,
    }

    impl Render for Toggles {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = &self.a;
            let entity = cx.entity();
            let other = entity.clone();
            div()
                .child(
                    Checkbox::new(a, "terms", "Accept", CheckboxState::Unchecked).on_change(
                        move |_, _, cx| entity.update(cx, |view, _| view.changes.push("checkbox")),
                    ),
                )
                .child(
                    Switch::new(a, "alerts", "Alerts", false).on_change(move |_, _, cx| {
                        other.update(cx, |view, _| view.changes.push("switch"))
                    }),
                )
        }
    }

    // The ring moved onto the box and the track, so the controls take focus
    // through their own handles: Tab still reaches each, and Space toggles it.
    #[test]
    fn tab_reaches_each_control_through_its_own_focus_handle() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let (handle, view) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(480.), px(200.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Toggles {
                        a,
                        changes: Vec::new(),
                    })
                },
            )
            .unwrap()
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.focus_next(cx);
            window.render_frame(cx);
            window.press("space", cx);
            window.focus_next(cx);
            window.render_frame(cx);
            window.press("space", cx);
            assert_eq!(view.read(cx).changes, ["checkbox", "switch"]);
        })
        .unwrap();
    }
}
