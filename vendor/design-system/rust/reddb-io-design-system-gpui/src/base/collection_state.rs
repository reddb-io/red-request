//! Only the body of a collection follows its request state.
use super::{
    Button, ContentState, ContentStateKind, FieldSize, LoadingIndicator, LoadingIndicatorSize, Skeleton,
    SkeletonShape,
};
use crate::{Appearance, ControlSize};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Styled as _, TestSupportExt as _, Window, div,
};

/// The load state of the collection, independent of an individual item's lifecycle.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum CollectionState {
    Loading,
    #[default]
    Ready,
    Empty,
    Error(SharedString),
    Refreshing,
}

/// The same decisions as the portable collectionView helper.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CollectionView {
    pub placeholder: Option<ContentStateKind>,
    pub busy: bool,
    pub stale: bool,
}

impl CollectionState {
    pub fn view(&self, item_count: usize) -> CollectionView {
        let placeholder = match self {
            Self::Loading => Some(ContentStateKind::Loading),
            Self::Refreshing if item_count == 0 => Some(ContentStateKind::Loading),
            Self::Error(message) if item_count == 0 => {
                Some(ContentStateKind::Error(message.clone()))
            }
            Self::Empty => Some(ContentStateKind::Empty),
            Self::Ready if item_count == 0 => Some(ContentStateKind::Empty),
            _ => None,
        };
        CollectionView {
            placeholder,
            busy: matches!(self, Self::Loading | Self::Refreshing),
            stale: matches!(self, Self::Error(_)) && item_count > 0,
        }
    }
}

/// Localized collection feedback. Give each instance a stable ID to scope retry and child controls.
pub struct CollectionFeedback {
    id: Option<ElementId>,
    state: CollectionState,
    loading_rows: usize,
    size: FieldSize,
    loading_label: SharedString,
    refreshing_label: SharedString,
    retry_label: SharedString,
    on_retry: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    fill: bool,
}

impl CollectionFeedback {
    pub fn new(id: impl Into<ElementId>, state: CollectionState) -> Self {
        Self {
            id: Some(id.into()),
            state,
            loading_rows: 5,
            size: FieldSize::default(),
            loading_label: "Loading".into(),
            refreshing_label: "Refreshing".into(),
            retry_label: "Retry".into(),
            on_retry: None,
            fill: false,
        }
    }

    /// Lets the body grow into its parent's height, for a list that fills a pane.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Uses the shared list skeleton limit of one to twenty rows.
    pub fn loading_rows(mut self, rows: usize) -> Self {
        self.loading_rows = rows.clamp(1, 20);
        self
    }

    /// The size of the loading rows, those of a ListRow. `Md` by default.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = label.into();
        self
    }

    pub fn refreshing_label(mut self, label: impl Into<SharedString>) -> Self {
        self.refreshing_label = label.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    pub fn on_retry(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Box::new(callback));
        self
    }

    /// Renders the status and the retained items as siblings, never as items in the list.
    pub fn body(
        self,
        a: &Appearance,
        count: usize,
        empty_title: impl Into<SharedString>,
        items: impl IntoElement,
    ) -> AnyElement {
        let Some(id) = self.id else {
            return if count == 0 {
                super::EmptyState::new(a, "empty", empty_title).into_any_element()
            } else {
                items.into_any_element()
            };
        };
        let view = self.state.view(count);
        let mut body = div()
            .id(id)
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(a.spatial().gap_sm());
        if self.fill {
            body = body.flex_1().min_h_0();
        }
        if let CollectionState::Error(message) = self.state {
            body = body.child(ContentState::new(
                a,
                "failure",
                ContentStateKind::Error(message),
            ));
            if let Some(on_retry) = self.on_retry {
                body = body.child(
                    Button::new(a, "retry", self.retry_label)
                        .size(ControlSize::Sm)
                        .on_click(on_retry),
                );
            }
        } else if view.busy {
            let label = if view.placeholder.is_some() {
                self.loading_label
            } else {
                self.refreshing_label
            };
            // A row, so the status keeps its own width at the start, as the web's
            // inline indicator does above a list.
            body = body.child(
                div().flex().child(LoadingIndicator::new(a, "status", label).size(LoadingIndicatorSize::Small)),
            );
        }
        match view.placeholder {
            Some(ContentStateKind::Loading) => {
                // The web's `shape="list"`; a list that fills a pane loads down to its end.
                let rows = Skeleton::new(a, "loading-rows").shape(SkeletonShape::List).size(self.size);
                body.child(if self.fill { rows.fill() } else { rows.rows(self.loading_rows) })
            }
            Some(ContentStateKind::Empty) => {
                body.child(super::EmptyState::new(a, "empty", empty_title))
            }
            Some(ContentStateKind::Error(_)) => body,
            None | Some(ContentStateKind::Ready) => body.child(items),
        }
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_view_matches_the_portable_states_with_and_without_rows() {
        use CollectionState::*;
        let error = Error("offline".into());
        for (state, count, placeholder, busy, stale) in [
            (Loading, 0, Some(ContentStateKind::Loading), true, false),
            (Loading, 1, Some(ContentStateKind::Loading), true, false),
            (Ready, 0, Some(ContentStateKind::Empty), false, false),
            (Ready, 1, None, false, false),
            (Empty, 0, Some(ContentStateKind::Empty), false, false),
            (Empty, 1, Some(ContentStateKind::Empty), false, false),
            (
                error.clone(),
                0,
                Some(ContentStateKind::Error("offline".into())),
                false,
                false,
            ),
            (error, 1, None, false, true),
            (Refreshing, 0, Some(ContentStateKind::Loading), true, false),
            (Refreshing, 1, None, true, false),
        ] {
            assert_eq!(
                state.view(count),
                CollectionView {
                    placeholder,
                    busy,
                    stale
                }
            );
        }
    }
}
