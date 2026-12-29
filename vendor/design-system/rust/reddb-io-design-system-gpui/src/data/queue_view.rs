//! QueueView: ordered positions and what occupies each, in cells whose parts line up.
use super::StateCell;
use super::explorer::{Request, character};
use super::viewers::state_grid_columns;
use crate::base::motion::{self, ArrivalFrame, focus_ring};
use crate::base::{CollectionState, FieldSize, StatusIndicator, spec_sizes::field_step};
use crate::{Appearance, TextRole, specs::queue_view as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    Window, accesskit::Toggled, base::ElementExt as _, div, px,
};
use std::collections::HashMap;
use std::rc::Rc;

/// One position of a [`QueueView`], occupied or free.
#[derive(Clone, Debug)]
pub struct QueueSlot {
    id: SharedString,
    label: SharedString,
    item: Option<StateCell>,
}

impl QueueSlot {
    /// A free position named `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), item: None }
    }

    /// What occupies the position.
    pub fn item(mut self, item: StateCell) -> Self {
        self.item = Some(item);
        self
    }

    /// The position with what holds it now.
    fn taken(&self) -> String {
        format!("{}\n{}", self.id, self.item.as_ref().map_or("", |item| item.id.as_ref()))
    }
}

type Select = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A queue's positions in their order, as the web's QueueView. The component never
/// schedules or reorders them.
#[derive(IntoElement)]
pub struct QueueView {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    slots: Vec<QueueSlot>,
    selected: Option<SharedString>,
    interactive: bool,
    on_selected_change: Option<Select>,
    empty_label: SharedString,
    request: Request,
}

impl QueueView {
    /// A queue named `label` over `slots`, whose ids must be unique.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        slots: impl IntoIterator<Item = QueueSlot>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            slots: slots.into_iter().collect(),
            selected: None,
            interactive: false,
            on_selected_change: None,
            empty_label: "Empty slot".into(),
            request: Request::new("Could not load the queue."),
        }
    }

    /// The cells, the gaps between them, the names and the states together, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.request.size = size;
        self
    }

    /// The occupant drawn selected, by its own id.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Occupied positions become buttons that report a selection.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Reports the id of an occupant the person selects, without changing `selected`.
    pub fn on_selected_change(mut self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }

    /// What a free position reads.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// The request behind the slots. The title stays while they load.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// The failure's words when the state names none.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    /// Placeholder rows while the first load runs, one to twenty. Defaults to 5.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows.clamp(1, 20);
        self
    }

    /// Called when the person retries after a failed load.
    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }
}

/// The gap between the cells, and the one between a cell's lines.
fn gaps(parts: &spec::Slots, a: &Appearance) -> (Pixels, Pixels) {
    (parts.queue.resolve_gap(a).unwrap_or_default(), parts.cell.resolve_gap(a).unwrap_or_default())
}

/// A row of slots: the position, the occupant and its state each on one line across the
/// row, in frames that span the three.
#[allow(clippy::too_many_arguments)]
fn row(
    a: &Appearance,
    id: &ElementId,
    parts: &spec::Slots,
    size: FieldSize,
    slots: &[QueueSlot],
    arriving: &HashMap<String, ArrivalFrame>,
    columns: usize,
    selected: Option<&SharedString>,
    select: Option<&Option<Select>>,
    empty: &SharedString,
) -> Div {
    let p = a.palette();
    let edge = parts.cell.resolve_inset(a) + px(1.);
    let (between, gap) = gaps(parts, a);
    // The web's cells pull each line in to meet their own gap. A line without states has
    // nothing to pull, and the frames keep half of the difference.
    let bare = slots.iter().all(|slot| slot.item.is_none());
    let foot = if bare { edge + (between - gap) / 2. } else { edge };
    let mut grid = div().w_full().grid().grid_cols(columns as u16).gap_x(between).gap_y(gap);
    for (index, slot) in slots.iter().enumerate() {
        let column = index as i16 + 1;
        let place = |row: i16| {
            div().col_start(column).col_end(column + 1).row_start(row).row_end(row + 1).min_w_0().px(edge)
        };
        let item = slot.item.as_ref();
        let on = item.is_some_and(|item| selected == Some(&item.id));
        let faded = select.is_some() && item.is_some_and(|item| item.disabled);
        let key = ElementId::from((id.clone(), format!("slot-{}", slot.id)));
        let name = match item {
            Some(item) => format!("{} {} {}", slot.label, item.label, item.state),
            None => format!("{} {empty}", slot.label),
        };
        let frame = div()
            .id(key)
            .test_support()
            .aria_label(name)
            .col_start(column)
            .col_end(column + 1)
            .row_start(1)
            .row_end(4)
            .relative()
            .rounded(a.radius())
            .border_1()
            .border_color(a.workspace_colors().edge.gpui())
            .bg(if on { p.selected.gpui() } else { p.raised.gpui() })
            .when(faded, |frame| frame.opacity(0.5))
            .when(on, |frame| {
                // The web's outline: two pixels, two pixels out from the edge.
                frame.child(
                    div()
                        .absolute()
                        .top(px(-5.))
                        .left(px(-5.))
                        .right(px(-5.))
                        .bottom(px(-5.))
                        .rounded(a.radius() + px(4.))
                        .border_2()
                        .border_color(p.ink.gpui()),
                )
            });
        grid = grid.child(match (select, item) {
            (Some(select), Some(item)) => {
                let (hover, focus) = (p.hover.gpui(), a.workspace_colors().focus.gpui());
                let frame = frame.role(Role::Button).aria_toggled(if on { Toggled::True } else { Toggled::False });
                if item.disabled {
                    frame
                } else {
                    let (select, id) = (select.clone(), item.id.clone());
                    frame
                        .tab_index(0)
                        .cursor_pointer()
                        .when(!on, |frame| frame.hover(move |style| style.bg(hover)))
                        .focus_visible(move |style| focus_ring(style, focus))
                        .when_some(select, |frame, select| {
                            frame.on_click(move |_, window, cx| select(&id, window, cx))
                        })
                }
            }
            _ => frame.role(Role::ListItem),
        });
        let fade = if faded { 0.5 } else { 1. };
        let arrival = arriving.get(&slot.taken()).copied();
        let comes = |part: Div| match arrival {
            Some(frame) => part.relative().top(frame.offset).opacity(fade * frame.opacity),
            None => part.opacity(fade),
        };
        grid = grid
            .child(
                place(1).pt(edge).opacity(fade).child(
                    parts
                        .position
                        .apply_text(div(), a)
                        .when(on, |text| text.font_weight(FontWeight::MEDIUM))
                        .child(slot.label.clone()),
                ),
            )
            .child(
                comes(place(2)).id((id.clone(), format!("occupant-{}", slot.id))).test_support().child(
                    parts
                        .occupant
                        .apply_text(div(), a)
                        .child(item.map_or_else(|| empty.clone(), |item| item.label.clone())),
                ),
            )
            .child(comes(place(3).pb(foot)).children(
                item.map(|item| StatusIndicator::new(a, item.state.clone()).tone(item.tone).size(size)),
            ));
    }
    grid
}

impl RenderOnce for QueueView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let size = self.request.size;
        let parts = spec::resolve(spec::Props { size: field_step!(spec, size) });
        let (between, _) = gaps(&parts, a);
        let id = self.id;
        let mut ids = std::collections::HashSet::new();
        assert!(
            self.slots.iter().all(|slot| !slot.id.is_empty() && ids.insert(slot.id.clone())),
            "QueueView: ids must be non-empty and unique"
        );
        let count = self.slots.len();
        // As many cells of twelve characters of the queue's face as fit its own width.
        let width = window.use_keyed_state((id.clone(), "width"), cx, |_, _| None::<Pixels>);
        let ch = character(a, parts.queue.resolve_role(a).unwrap_or(TextRole::Body), window).as_f32();
        let columns = width
            .read(cx)
            .map_or(count, |width| state_grid_columns(width.as_f32(), 12. * ch, between.as_f32(), count))
            .max(1);
        let placeholder = self.request.placeholder(a, &id, "No slots", count);
        // What takes a position, or leaves it empty, while the queue is watched comes in there.
        let taken = self.slots.iter().filter(|_| placeholder.is_none()).map(QueueSlot::taken);
        let arriving = motion::row_arrivals(id.clone(), taken, a, window, cx);
        let body: AnyElement = match placeholder {
            Some(placeholder) => placeholder.into_any_element(),
            None => div()
                .id((id.clone(), "slots"))
                .role(Role::List)
                .aria_label(self.label.clone())
                .flex()
                .flex_col()
                .gap(between)
                .children(self.slots.chunks(columns).map(|slots| {
                    let select = self.interactive.then_some(&self.on_selected_change);
                    row(a, &id, &parts, size, slots, &arriving, columns, self.selected.as_ref(), select, &self.empty_label)
                }))
                .into_any_element(),
        };
        a.text(TextRole::Body)
            .text_color(a.palette().ink.gpui())
            .id(id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .w_full()
            .min_w_0()
            .on_prepaint(move |bounds, _, cx| {
                let measured = Some(bounds.size.width);
                if *width.read(cx) != measured {
                    width.update(cx, |width, cx| {
                        *width = measured;
                        cx.notify();
                    });
                }
            })
            .child(parts.title.apply_text(div(), a).child(self.label))
            .when(self.request.refreshing(count), |queue| {
                queue.child(self.request.loading(a, &id))
            })
            .children(self.request.stale(a, &id, count))
            .child(body)
    }
}
