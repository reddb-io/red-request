//! What draws over what in one window.
//!
//! GPUI draws every deferred layer of a window in one order, by its number
//! alone: a layer opened inside another one is hidden under it unless its
//! number is higher. A surface that covers the page declares its number with
//! [`within`] around what it holds, and what opens in it counts from there
//! with [`above`]: a chart's reading over the dialog the chart is in, a dialog
//! over the panel it was opened from. The web's top layer needs none of this,
//! because it stacks in the order things open.
//!
//! In the page the order is: a list in the flow, a reading, a panel over the
//! page, a closing dialog, a dialog, the toasts, a popup, a hint.
use super::scope::{Scope, declare};
use gpui_kit::{Deferred, IntoElement, base::POPUP_PRIORITY, deferred};
use std::cell::Cell;

/// A list or a dock that belongs to what it covers: completions, bulk actions.
#[allow(dead_code)] // The Data Kit's.
pub(crate) const LIST: usize = 1;
/// A chart's reading.
#[allow(dead_code)] // The Data Kit's.
pub(crate) const READING: usize = 2;
/// A panel or a dashboard over the page. Two of them, one in the other, and
/// the reading of the inner one still fit under a dialog.
#[allow(dead_code)] // The Data Kit's.
pub(crate) const OVER_PAGE: usize = 3;
/// A dialog as it leaves: under any dialog still open.
pub(crate) const LEAVING: usize = 9;
/// A dialog. GPUI Kit's own number for the first one.
pub(crate) const DIALOG: usize = 10;
/// Toasts: over every dialog, under the popups.
const TOASTS: usize = POPUP_PRIORITY - 1;

thread_local! {
    static LAYER: Cell<usize> = const { Cell::new(0) };
}

/// The number of a layer `step` over the one being laid out.
pub(crate) fn above(step: usize) -> usize {
    LAYER.get() + step
}

/// The number of a popup. Its surface and GPUI Kit's own popups, the Selects
/// and the menus, share one, and the last opened of them is on top.
pub(crate) fn popup() -> usize {
    LAYER.get().max(POPUP_PRIORITY)
}

/// Declares that `child` is drawn on `layer`. It adds no box of its own.
pub(crate) fn within(layer: usize, child: impl IntoElement) -> Scope<usize> {
    declare(&LAYER, layer, child)
}

/// Draws `child` over every dialog, where it is laid out.
///
/// The pointer goes to the layer prepared last, and a layer opened in another
/// is prepared a round after it. The toasts wait two rounds, so a dialog
/// opened from a dialog does not take their clicks.
pub(crate) fn toasts(child: impl IntoElement) -> Deferred {
    let last = deferred(within(TOASTS, child)).with_priority(TOASTS);
    deferred(deferred(last).with_priority(TOASTS)).with_priority(TOASTS)
}

/// Writes down the layer it is laid out on.
#[cfg(test)]
#[derive(IntoElement)]
pub(crate) struct Probe {
    pub name: &'static str,
    pub said: Said,
}

#[cfg(test)]
pub(crate) type Said = std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<&'static str, usize>>>;

#[cfg(test)]
impl gpui_kit::RenderOnce for Probe {
    fn render(self, _: &mut gpui_kit::Window, _: &mut gpui_kit::App) -> impl IntoElement {
        self.said.borrow_mut().insert(self.name, above(0));
        gpui_kit::div()
    }
}

#[cfg(test)]
mod tests {
    use super::super::scope;
    use super::*;
    use crate::{
        Appearance, Scheme,
        base::{Dialog, Notification, Toaster},
    };
    use gpui_kit::{
        AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, ParentElement as _, Render, Styled as _, Window,
        WindowBounds, WindowOptions, div, open_window, platform, point, px, size, test::TestWindowExt as _,
    };
    use std::sync::Arc;

    #[test]
    fn a_layer_counts_from_the_one_it_opens_in() {
        assert_eq!(above(READING), 2);
        scope::within(&LAYER, above(OVER_PAGE), || {
            // A panel in a full-screen dashboard, its reading, and a dialog over both.
            let inner = above(OVER_PAGE);
            scope::within(&LAYER, inner, || assert!(above(READING) < LEAVING));
            assert!(above(DIALOG) > inner + READING);
        });
        assert_eq!(above(READING), 2);
    }

    #[test]
    fn popups_share_one_number_until_a_dialog_opens_in_one() {
        assert_eq!(popup(), POPUP_PRIORITY);
        scope::within(&LAYER, DIALOG, || assert_eq!(popup(), POPUP_PRIORITY));
        scope::within(&LAYER, POPUP_PRIORITY + DIALOG, || assert!(popup() > POPUP_PRIORITY));
    }

    struct Page {
        appearance: Appearance,
        said: Said,
        open: bool,
        toast: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            let probe = |name| Probe { name, said: self.said.clone() };
            let page = cx.entity();
            let inner = Dialog::new(a, "inner", "Remove it?").open(true).content(probe("inner"));
            let outer = Dialog::new(a, "outer", "Settings")
                .open(self.open)
                .on_open_change({
                    let page = page.clone();
                    move |open, _, cx| page.update(cx, |page, _| page.open = *open)
                })
                .content(div().child(probe("outer")).child(inner));
            let toasts = self.toast.then(|| {
                Notification::new(a, "saved", "Saved").on_dismiss(move |_, _, cx| page.update(cx, |page, _| page.toast = false))
            });
            a.canvas().size_full().child(probe("page")).child(outer).child(Toaster::new(a).children(toasts))
        }
    }

    // The web's toasts stay in reach over a dialog opened from a dialog, and a click on one
    // is not a click on the backdrop under it.
    #[test]
    fn a_dialog_opens_over_the_one_it_is_in_and_a_toast_is_in_reach_over_both() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let said = Said::default();
        let (handle, view) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(900.), px(600.)) };
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: true,
                show: false,
                ..Default::default()
            };
            let said = said.clone();
            open_window(options, cx, |_, cx| cx.new(|_| Page { appearance, said, open: true, toast: true })).unwrap()
        });
        for click in [false, true] {
            app.update_window(handle.into(), |_, window, cx| {
                window.render_frame(cx);
                if click {
                    window.click((ElementId::from("saved"), "dismiss"), cx);
                }
            })
            .unwrap();
            app.run_until_parked();
        }
        let said = said.borrow();
        assert_eq!((said["page"], said["outer"], said["inner"]), (0, DIALOG, DIALOG * 2));
        assert_eq!(view.read_with(&app, |page, _| (page.open, page.toast)), (true, false));
    }
}
