//! A value a surface declares to everything drawn in it.
//!
//! Components render while their parent lays out, and list rows and cached
//! views while it prepaints, so the nearest declaration around both is the one
//! in force.
use crate::{Color, SeriesRole};
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Window,
};
use std::{cell::Cell, thread::LocalKey};

/// Where a declared value lives.
pub(crate) type Declared<T> = &'static LocalKey<Cell<T>>;

thread_local! {
    static SERIES: Cell<Option<[Color; 6]>> = const { Cell::new(None) };
}

/// The colour the surface around gives a categorical series role, when it puts its own over
/// the Theme's. The web scopes `--reddb-color-series-1` to `-6` the same way.
pub(crate) fn series(role: SeriesRole) -> Option<Color> {
    SERIES.get()?.get(role as usize).copied()
}

/// Gives the six categorical series roles these colours in `child`.
#[allow(dead_code)] // The Data Kit's.
pub(crate) fn with_series(colors: [Color; 6], child: impl IntoElement) -> Scope<Option<[Color; 6]>> {
    declare(&SERIES, Some(colors), child)
}

/// Runs `f` with `value` declared, and puts back what was there.
pub(crate) fn within<T: Copy + 'static, R>(key: Declared<T>, value: T, f: impl FnOnce() -> R) -> R {
    struct Restore<T: Copy + 'static>(Declared<T>, T);
    impl<T: Copy + 'static> Drop for Restore<T> {
        fn drop(&mut self) {
            self.0.set(self.1);
        }
    }
    let _restore = Restore(key, key.replace(value));
    f()
}

/// Declares `value` to everything in `child`. It adds no box of its own.
pub(crate) fn declare<T: Copy + 'static>(key: Declared<T>, value: T, child: impl IntoElement) -> Scope<T> {
    Scope { key, value, child: child.into_any_element() }
}

/// See [`declare`].
pub(crate) struct Scope<T: Copy + 'static> {
    key: Declared<T>,
    value: T,
    child: AnyElement,
}

impl<T: Copy + 'static> Element for Scope<T> {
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
        (within(self.key, self.value, || child.request_layout(window, cx)), ())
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
        within(self.key, self.value, || {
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
