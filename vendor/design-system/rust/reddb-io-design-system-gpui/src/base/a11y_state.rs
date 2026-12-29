//! Disabled and busy semantics on a control's accessibility node, as the web's
//! `disabled` and `aria-busy` on a Button.
//!
//! GPUI's elements have no setter for either, so a disabled Button reached
//! assistive technology as a button that accepts input. [`A11yState`] wraps a
//! control's root without adding a layout node, a focus stop or an
//! accessibility node; it only marks the node the root writes. Wrap the root
//! before `test_support()`, so the test snapshot reads the flag too.
use gpui_kit::{
    A11ySubtreeBuilder, AnyElement, App, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, InteractiveElement, Interactivity, LayoutId, ParentElement, Pixels, Role,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, accesskit,
};

/// A control's root whose accessibility node may be marked disabled or busy.
pub(crate) struct A11yState<E> {
    inner: E,
    disabled: bool,
    busy: bool,
}

pub(crate) trait A11yStateExt: Element {
    /// Marks the node disabled while `disabled` is true, and busy while `busy` is.
    fn a11y_state(self, disabled: bool, busy: bool) -> A11yState<Self> {
        A11yState {
            inner: self,
            disabled,
            busy,
        }
    }
}

impl<E: Element> A11yStateExt for E {}

impl<E: Element> Element for A11yState<E> {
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
        self.inner.prepaint(id, inspector, bounds, layout, window, cx)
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
        self.inner.paint(id, inspector, bounds, layout, prepaint, window, cx)
    }

    fn a11y_role(&self) -> Option<Role> {
        self.inner.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.inner.write_a11y_info(node);
        if self.disabled {
            node.set_disabled();
        }
        if self.busy {
            node.set_busy();
        }
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        self.inner.a11y_synthetic_children(prepaint, builder);
    }
}

impl<E: InteractiveElement> InteractiveElement for A11yState<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for A11yState<E> {}

impl<E: Styled> Styled for A11yState<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl<E: ParentElement> ParentElement for A11yState<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.inner.extend(elements);
    }
}
