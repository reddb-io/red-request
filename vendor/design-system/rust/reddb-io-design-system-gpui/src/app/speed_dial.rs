//! Quick actions behind one Button, as the web's `SpeedDial`.

use crate::base::motion::arrival_frame;
use crate::base::spec_sizes::field_step;
use crate::base::{Button, ButtonVariant, FieldSize, Popover};
use crate::specs::speed_dial as dial_spec;
use crate::Appearance;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString, Styled as _, Window,
    base::{Align, Placement},
    component::Icon,
    div,
};
use std::{cell::Cell, rc::Rc};

type Select = Rc<dyn Fn(&mut Window, &mut App)>;
type Open = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The last stagger step an action waits for, so a long dial does not keep its reader waiting.
const LAST_STEP: usize = 7;

/// One action or destination a [`SpeedDial`] reveals.
#[derive(Clone)]
pub struct SpeedDialAction {
    pub id: SharedString,
    pub label: SharedString,
    href: Option<SharedString>,
    disabled: bool,
    on_select: Option<Select>,
}

impl SpeedDialAction {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), href: None, disabled: false, on_select: None }
    }

    /// Makes a destination of the action: choosing it opens `href`.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs when the action is chosen. A destination opens its address instead.
    pub fn on_select(mut self, select: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(select));
        self
    }
}

/// A primary Button that reveals a few actions over the page. They come in one after another
/// from the side of the Button, and choosing one closes the dial and gives it the focus back.
#[derive(IntoElement)]
pub struct SpeedDial {
    appearance: Appearance,
    id: ElementId,
    trigger_label: SharedString,
    trigger_icon: Option<Icon>,
    content_label: SharedString,
    actions: Vec<SpeedDialAction>,
    open: Option<bool>,
    disabled: bool,
    size: FieldSize,
    side: Placement,
    align: Align,
    side_offset: Option<Pixels>,
    collision_padding: Option<Pixels>,
    on_open_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
    on_open: Option<Open>,
}

impl SpeedDial {
    /// `trigger_label` names the Button and `content_label` the actions it reveals. The trigger
    /// is `(id, "trigger")`, the panel `(id, "panel")` and an action `(id, its id)`.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        trigger_label: impl Into<SharedString>,
        content_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            trigger_label: trigger_label.into(),
            trigger_icon: None,
            content_label: content_label.into(),
            actions: Vec::new(),
            open: None,
            disabled: false,
            size: FieldSize::Md,
            side: Placement::Top,
            align: Align::End,
            side_offset: None,
            collision_padding: None,
            on_open_change: None,
            on_open: None,
        }
    }

    /// The actions, in order.
    pub fn actions(mut self, actions: impl IntoIterator<Item = SpeedDialAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// Shows an icon alone on the trigger, which keeps its name.
    pub fn trigger_icon(mut self, icon: Icon) -> Self {
        self.trigger_icon = Some(icon);
        self
    }

    /// Whether the actions are revealed, when the application holds it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Reports each opening and closing.
    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// Disables the trigger, so the actions cannot be revealed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Steps the trigger, the actions and the panel around them, relative to Density. `Md` by
    /// default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Prefers a side of the trigger; collision handling may flip it. `Top` by default.
    pub fn side(mut self, side: Placement) -> Self {
        self.side = side;
        self
    }

    /// Aligns the actions along their side. `End` by default.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Distance from the trigger. The region's `gap-md` by default.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = Some(offset);
        self
    }

    /// Safe distance from the window's edges. The region's `gap-md` by default.
    pub fn collision_padding(mut self, padding: Pixels) -> Self {
        self.collision_padding = Some(padding);
        self
    }

    /// Opens a destination. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for SpeedDial {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let slots = dial_spec::resolve(dial_spec::Props { size: field_step!(dial_spec, self.size) });
        // A dial the application opens before it is first drawn is simply open.
        let held = self.open == Some(true);
        let still = window.use_keyed_state((self.id.clone(), "still"), cx, |_, _| Cell::new(held));
        if !held {
            still.read(cx).set(false);
        }
        let still = still.read(cx).get();
        let (size, side, id) = (self.size.controls(), self.side, self.id.clone());
        let (actions, on_open, appearance) = (self.actions, self.on_open, a.clone());
        let content = slots.content;
        Popover::new(&a, self.id.clone(), self.trigger_label, self.content_label)
            .variant(ButtonVariant::Primary)
            .size(size)
            .content_size(self.size)
            .panel_hugs()
            .panel_inset(slots.content.resolve_inset(&a))
            .side(side)
            .align(self.align)
            .disabled(self.disabled)
            .when_some(self.trigger_icon, Popover::trigger_icon)
            .when_some(self.open, Popover::open)
            .when_some(self.side_offset, Popover::side_offset)
            .when_some(self.collision_padding, Popover::collision_padding)
            .when_some(self.on_open_change, |popover, change| {
                popover.on_open_change(move |open, window, cx| change(open, window, cx))
            })
            .content(move |panel, window, cx| {
                let a = &appearance;
                let now = cx.background_executor().now();
                let opened = window.use_keyed_state((id.clone(), "opened"), cx, |_, _| (now, Cell::new(false)));
                let first = window.use_keyed_state((id.clone(), "first"), cx, |_, cx| cx.focus_handle()).read(cx).clone();
                let first = first.tab_index(0).tab_stop(true);
                let elapsed = now.saturating_duration_since(opened.read(cx).0);
                // The first action that can be chosen takes the focus, as on the web.
                let lead = actions.iter().position(|action| !action.disabled);
                if lead.is_some() && !opened.read(cx).1.replace(true) {
                    first.focus(window, cx);
                }
                let count = actions.len();
                let rows: Vec<_> = actions
                    .into_iter()
                    .enumerate()
                    .map(|(at, action)| {
                        let (panel, on_open) = (panel.clone(), on_open.clone());
                        let (href, select) = (action.href, action.on_select);
                        let button = Button::new(a, (id.clone(), action.id), action.label)
                            .variant(ButtonVariant::Ghost)
                            .strong()
                            .size(size)
                            .disabled(action.disabled)
                            .block(true)
                            .when(lead == Some(at), |button| button.managed_focus(&first))
                            .on_click(move |_, window, cx| {
                                panel.dismiss(window, cx);
                                match (&href, &on_open, &select) {
                                    (Some(href), Some(open), _) => open(href, window, cx),
                                    (Some(href), None, _) => cx.open_url(href),
                                    (None, _, Some(select)) => select(window, cx),
                                    _ => {}
                                }
                            })
                            .justify_start();
                        // The nearest to the trigger comes in first.
                        let step = if matches!(side, Placement::Top) { count - 1 - at } else { at };
                        let frame = (!still).then(|| arrival_frame(a, step.min(LAST_STEP), elapsed)).flatten();
                        let row = div().relative().when_some(frame, |row, frame| row.top(frame.offset).opacity(frame.opacity));
                        (row.child(button), frame.is_some())
                    })
                    .collect();
                if rows.iter().any(|(_, moving)| *moving) {
                    window.request_animation_frame();
                }
                content.apply(div(), a).p_0().children(rows.into_iter().map(|(row, _)| row))
            })
    }
}
