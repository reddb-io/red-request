//! When a control shows its focus ring.
//!
//! The web draws a control's ring for `:focus-visible`: after keyboard focus or
//! keyboard interaction, never after a pointer press or a pointer pick. GPUI's
//! own `focus_visible` follows the same rule (the window's last input), and
//! the Design System's own controls use it. GPUI Kit's controls ring on any
//! focus instead, and its Select, Combobox and menus hand focus back to their
//! trigger after a pointer pick, so the trigger kept a ring nothing keyboard
//! asked for. Controls drawn by GPUI Kit take their ring from here.

use super::motion::focus_ring;
use gpui_kit::{FocusHandle, Hsla, InteractiveElement, Styled, Window, base::FocusableExt};

/// The handle is focused and the last input was the keyboard: the web's
/// `:focus-visible` for a control that is not a text field.
pub(crate) fn keyboard_focused(handle: &FocusHandle, window: &Window) -> bool {
    handle.is_focused(window) && window.last_input_was_keyboard()
}

/// Draws the Design System's ring on `el` when `visible`.
pub(crate) fn ring_when<E: Styled>(el: E, visible: bool, color: Hsla) -> E {
    if visible { focus_ring(el, color) } else { el }
}

/// Draws the Design System's ring on `el` after keyboard input only (GPUI's
/// `focus_visible`, the web's `:focus-visible`), never after a pointer press.
/// For a control that draws no ring of its own, such as a GPUI Kit Button used
/// as a composite's trigger.
pub(crate) fn keyboard_ring<E: InteractiveElement>(el: E, color: Hsla) -> E {
    el.focus_visible(move |style| focus_ring(style, color))
}

/// Replaces a GPUI Kit control's own ring, drawn on any focus, with the Design
/// System's ring after keyboard input only.
pub(crate) trait KitFocusRing: FocusableExt + InteractiveElement + Sized {
    fn keyboard_focus_ring(self, color: Hsla) -> Self {
        keyboard_ring(self.focus_ring(false), color)
    }
}

impl<T: FocusableExt + InteractiveElement> KitFocusRing for T {}
