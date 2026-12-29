//! What happened, in the order it happened, as the web's `ActivityFeed`: a Timeline with the
//! state of the request that loads it.
use crate::Appearance;
use crate::base::parts::{Open, Request};
use crate::base::{CollectionState, FieldSize, Timeline, TimelineItem};
use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, TestSupportExt as _, Window, div,
};
use std::rc::Rc;

/// A stream of activity, oldest or newest first as the application gives it.
#[derive(IntoElement)]
pub struct ActivityFeed {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<TimelineItem>,
    request: Request,
    on_open: Option<Open>,
}

impl ActivityFeed {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Activity feed".into(),
            items: items.into_iter().collect(),
            request: Request::new("Could not load activity."),
            on_open: None,
        }
    }

    /// The feed's name for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The size of the Timeline and of what the feed says of its request, relative to Density.
    /// Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.request.size = size;
        self
    }

    /// Where the request that loads the activity stands.
    pub fn state(mut self, state: CollectionState) -> Self {
        self.request.state = state;
        self
    }

    /// What a failed request says when the state carries no message of its own.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.request.error = message.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.retry = label.into();
        self
    }

    pub fn refreshing_label(mut self, label: impl Into<SharedString>) -> Self {
        self.request.refreshing = label.into();
        self
    }

    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.request.rows = rows;
        self
    }

    pub fn on_retry(mut self, retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.request.on_retry = Some(Rc::new(retry));
        self
    }

    /// Opens an entry's `href`. Without it the system opens the address.
    pub fn on_open(mut self, open: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for ActivityFeed {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let count = self.items.len();
        let root = div().id(self.id.clone()).test_support().w_full().min_w_0().flex().flex_col();
        if let Some(placeholder) = self.request.placeholder(a, &self.id, "No activity", count) {
            return root.child(placeholder.label(self.label)).into_any_element();
        }
        let over = self.request.over(a, &self.id, count);
        let line = Timeline::new(a, self.items).id((self.id, "entries")).label(self.label).size(self.request.size);
        let line = match self.on_open {
            Some(open) => line.on_open(move |href, window, cx| open(href, window, cx)),
            None => line,
        };
        root.children(over).child(line).into_any_element()
    }
}
