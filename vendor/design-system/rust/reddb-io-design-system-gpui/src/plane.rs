//! The plane a reading sits on, so the hint ink can pick its grey by itself.
//!
//! `ink-subtle` holds AA only on the page, the navigation surface and the
//! sunken and base planes; on a raised, overlay or tinted plane a hint needs
//! `ink-muted`. A surface declares its plane with [`on_plane`] around its
//! content, and [`Appearance::hint_ink`] reads the nearest one. Where no
//! surface declared one the plane is unknown, and the hint takes `ink-muted`,
//! which holds AA on every ground: a hint never drops below AA because a
//! surface forgot to say what it is.
//!
//! Components render while their parent lays out (and list rows while it
//! prepaints), so a hint built before the surface that holds it still reads
//! that surface's plane. The web does the same through the cascade: the
//! surface utilities declare `--reddb-color-ink-hint`.

use crate::{Appearance, Surface};
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window,
};
use std::cell::RefCell;

/// A ground a surface draws, as the contrast contract names them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Plane {
    /// The page: the window's canvas.
    Canvas,
    /// The masthead and the sidebars.
    Navigation,
    /// A well below the page: a code block, an inset table.
    Sunken,
    /// A panel level with the page.
    Base,
    /// A Card, a raised panel.
    Raised,
    /// A Dialog, a Popover, a menu, a Notification.
    Overlay,
    /// A feedback surface: a Callout or an Alert in a tone.
    Tinted,
}

impl Plane {
    /// Whether `ink-subtle` holds AA here: the contrast contract's subtle grounds.
    pub fn holds_subtle(self) -> bool {
        matches!(self, Self::Canvas | Self::Navigation | Self::Sunken | Self::Base)
    }
}

thread_local! {
    static PLANES: RefCell<Vec<Plane>> = const { RefCell::new(Vec::new()) };
}

/// The plane of the surface being laid out, if one declared it.
pub(crate) fn current() -> Option<Plane> {
    PLANES.with(|planes| planes.borrow().last().copied())
}

fn within<R>(plane: Plane, f: impl FnOnce() -> R) -> R {
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            PLANES.with(|planes| planes.borrow_mut().pop());
        }
    }
    PLANES.with(|planes| planes.borrow_mut().push(plane));
    let _pop = Pop;
    f()
}

/// Declares that `child` is drawn on `plane`. It adds no box of its own: the
/// child lays out and paints exactly as it would without it.
pub fn on_plane(plane: Plane, child: impl IntoElement) -> PlaneScope {
    PlaneScope { plane, child: child.into_any_element() }
}

/// See [`on_plane`].
pub struct PlaneScope {
    plane: Plane,
    child: AnyElement,
}

impl Element for PlaneScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child = &mut self.child;
        (within(self.plane, || child.request_layout(window, cx)), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = &mut self.child;
        within(self.plane, || {
            child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl Appearance {
    /// The ink of a hint or a description on the plane being laid out:
    /// `ink-subtle` on the page, navigation, sunken and base planes,
    /// `ink-muted` on any other and wherever the plane is unknown. An
    /// Appearance a raised or overlay surface handed down reads muted too.
    pub fn hint_ink(&self) -> Hsla {
        let palette = self.palette();
        let lifted = matches!(self.surface(), Surface::Raised | Surface::Overlay);
        match current() {
            Some(plane) if plane.holds_subtle() && !lifted => palette.ink_subtle().gpui(),
            _ => palette.muted.gpui(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_plane_wins_and_an_undeclared_one_is_unknown() {
        assert_eq!(current(), None);
        within(Plane::Canvas, || {
            assert_eq!(current(), Some(Plane::Canvas));
            within(Plane::Raised, || assert_eq!(current(), Some(Plane::Raised)));
            assert_eq!(current(), Some(Plane::Canvas));
        });
        assert_eq!(current(), None);
    }

    #[test]
    fn subtle_holds_only_on_the_contract_grounds() {
        let subtle: Vec<_> = [
            Plane::Canvas, Plane::Navigation, Plane::Sunken, Plane::Base,
            Plane::Raised, Plane::Overlay, Plane::Tinted,
        ]
        .into_iter()
        .filter(|plane| plane.holds_subtle())
        .collect();
        assert_eq!(subtle, [Plane::Canvas, Plane::Navigation, Plane::Sunken, Plane::Base]);
    }
}
