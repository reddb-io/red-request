//! What a panel tells the charts in it: the room it offers, and that it holds the inset.
//!
//! A chart takes the height it was given, or its size's. In a [`super::VizFrame`] opened over
//! the window that would leave the panel empty under it, so the frame declares its stage's
//! height with [`offer`] and the charts read it with [`offered`], as the web's do through
//! `--reddb-chart-room`. Components render while their parent lays out, so the nearest
//! declaration is the one in force.
use crate::{
    Appearance,
    base::scope::{Scope, declare},
};
use gpui_kit::{IntoElement, Pixels, px};
use std::cell::Cell;

/// What the nearest panel declares.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Room {
    /// The height it offers the charts in it; `None` in the page.
    pub height: Option<Pixels>,
    /// It holds the inset, so the charts drop theirs: the web's `--reddb-composition-inset: 0px`.
    pub flush: bool,
}

thread_local! {
    static ROOM: Cell<Room> = const { Cell::new(Room { height: None, flush: false }) };
}

/// The height the panel around this chart offers it; `None` in the page.
pub(super) fn offered() -> Option<Pixels> {
    ROOM.get().height
}

/// A chart's own inset, none in a panel that holds it.
pub(super) fn inset(a: &Appearance) -> Pixels {
    if flush() { px(0.) } else { a.spatial().inset_sm() }
}

/// Whether what is around already holds the inset.
pub(super) fn flush() -> bool {
    ROOM.get().flush
}

/// Holds the inset for the charts in `child`, in the room they already have.
pub(super) fn hold_inset(child: impl IntoElement) -> Scope<Room> {
    offer(Room { flush: true, ..ROOM.get() }, child)
}

/// Declares `room` to the charts in `child`. It adds no box of its own.
pub(super) fn offer(room: Room, child: impl IntoElement) -> Scope<Room> {
    declare(&ROOM, room, child)
}
