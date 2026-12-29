//! A surface of the page drawn over the window, and back: an expanded VizFrame, a dashboard on
//! a TV. The page keeps its layout under it, and the surface keeps its place on the element
//! path, so the charts in it keep what they were drawing.
use crate::base::layer;
use gpui_kit::{
    App, Bounds, Div, FocusHandle, InteractiveElement as _, ParentElement as _, Pixels, Styled as _, WeakFocusHandle, Window,
    anchored, deferred, div, point, px,
};
use std::time::Instant;

/// What the surface keeps between renders.
pub(super) struct OverPage {
    /// Since when it is over the window.
    pub since: Option<Instant>,
    /// Its box in the page, which it leaves empty while it is over the window.
    pub place: Bounds<Pixels>,
    pub focus: FocusHandle,
    previous: Option<WeakFocusHandle>,
}

impl OverPage {
    pub fn new(cx: &App) -> Self {
        Self { since: None, place: Bounds::default(), focus: cx.focus_handle(), previous: None }
    }

    /// Takes the keyboard as the surface goes over the window, and gives it back after.
    pub fn sync(&mut self, over: bool, window: &mut Window, cx: &mut App) {
        if over == self.since.is_some() {
            return;
        }
        if over {
            self.since = Some(cx.background_executor().now());
            self.previous = window.focused(cx).map(|focus| focus.downgrade());
            self.focus.focus(window, cx);
        } else {
            self.since = None;
            let previous = self.previous.take().and_then(|focus| focus.upgrade());
            if self.focus.contains_focused(window, cx) {
                match previous {
                    Some(previous) => previous.focus(window, cx),
                    None => window.blur(cx),
                }
            }
        }
    }
}

/// Draws `cover` over the whole window and leaves `height` empty in the page, where it was.
pub(super) fn over_window(height: Pixels, cover: Div, window: &Window) -> Div {
    let view = window.viewport_size();
    let over = layer::above(layer::OVER_PAGE);
    let cover = cover.absolute().top_0().left_0().w(view.width).h(view.height).occlude();
    div()
        .w_full()
        .min_w_0()
        .h(height)
        .child(deferred(anchored().position(point(px(0.), px(0.))).child(layer::within(over, cover))).with_priority(over))
}
