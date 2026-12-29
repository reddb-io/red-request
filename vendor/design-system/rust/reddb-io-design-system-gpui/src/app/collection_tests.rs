use crate::Appearance;
use crate::{
    Scheme,
    app::{ActivityFeed, ProductList, ProductListItem, TaskList, TaskListItem, TaskState},
    base::{Button, Card, CollectionState},
};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AppContext as _, Bounds, ClickEvent, Context, ElementId, HeadlessAppContext, IntoElement,
    ParentElement as _, Render, Styled as _, Window, WindowBounds, WindowOptions, open_window,
    platform, point, px, size, test::TestWindowExt as _,
};
use std::sync::Arc;

struct Dashboard {
    appearance: Appearance,
    state: CollectionState,
}

impl Render for Dashboard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let retry = cx.listener(|view, _: &ClickEvent, _, cx| {
            view.state = CollectionState::Refreshing;
            cx.notify();
        });
        a.canvas()
            .size_full()
            .flex()
            .flex_col()
            .child(
                Card::new(a)
                    .id("panel")
                    .busy(true)
                    .busy_label("Saving")
                    .busy_label_hidden(true)
                    .header(Button::new(a, "header", "Options"))
                    .child(
                        TaskList::new(a, "tasks", "Tasks", [TaskListItem::new("replay", "Replay", TaskState::Running)])
                            .state(self.state.clone())
                            .on_retry(retry)
                            .refreshing_label("Updating")
                            .actions({
                                let a = a.clone();
                                move |_, _, _| Button::new(&a, "job", "Open job").into_any_element()
                            }),
                    )
                    .footer(Button::new(a, "footer", "History")),
            )
            .child(
                ProductList::new(
                    a,
                    "products",
                    "Products",
                    [ProductListItem::new("api", "API").actions(Button::new(a, "hidden", "Hidden"))],
                )
                .state(CollectionState::Empty),
            )
            .child(
                ActivityFeed::new(a, "feed", [])
                    .label("Fetching activity")
                    .state(CollectionState::Refreshing)
                    .loading_rows(2),
            )
    }
}

fn retry_id() -> ElementId {
    (ElementId::from("tasks"), "retry").into()
}

#[test]
fn retry_keeps_card_controls_and_stale_tasks_while_the_other_lists_are_independent() {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(800.), px(880.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| {
                cx.new(|_| Dashboard {
                    appearance,
                    state: CollectionState::Error("Offline".into()),
                })
            },
        )
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find_by_label("Saving").is_some());
        assert!(window.try_find_by_label("Offline").is_some());
        assert!(window.try_find_by_label("Fetching activity").is_some());
        assert!(window.try_find("hidden").is_none());
        assert!(window.try_find("job").is_some());
        window.within("tasks").click(retry_id(), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).state, CollectionState::Refreshing);
        assert!(window.try_find_by_label("Updating").is_some());
        assert!(window.try_find(retry_id()).is_none());
        for id in ["header", "job", "footer"] {
            assert!(window.try_find(id).is_some(), "{id} must stay visible");
        }
    })
    .unwrap();
}
