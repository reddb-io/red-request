use super::{Desktop, section_label};
use crate::developer_console::{Level, Source};
use reddb_design_system_gpui::{
    ControlSize,
    base::{
        Badge, BadgeSize, StatusIndicator, ToggleGroup, ToggleGroupVariant, ToggleOption, Tone,
    },
    gpui::{component::IconName, prelude::FluentBuilder as _, *},
};

impl Desktop {
    pub(super) fn developer_panel(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let errors = self
            .developer
            .entries
            .iter()
            .filter(|entry| entry.event.level == Level::Error)
            .count();
        let mut bar = div()
            .h(t.row())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.sp.gap_md))
            .px(px(t.sp.inset_sm))
            .border_t_1()
            .border_color(t.border)
            .bg(t.canvas)
            .child(
                self.command("developer-toggle", "Developer")
                    .tooltip(if self.developer.open {
                        "Close developer console"
                    } else {
                        "Open developer console"
                    })
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.developer.open = !app.developer.open;
                        cx.notify();
                    })),
            )
            .child(
                Badge::new(
                    &self.skin,
                    "developer-count",
                    self.developer.entries.len().to_string(),
                )
                .size(BadgeSize::Xs),
            )
            .when(errors > 0, |bar| {
                bar.child(
                    Badge::new(&self.skin, "developer-errors", format!("{errors} errors"))
                        .size(BadgeSize::Xs)
                        .tone(Tone::Danger),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(t.sp.inset_sm))
                    .child(self.quiet(self.status.clone()).truncate()),
            );
        let filter = match self.developer.filter {
            None => "all",
            Some(Source::App) => "app",
            Some(Source::Reddb) => "reddb",
        };
        bar = bar
            .child(
                ToggleGroup::new(
                    &self.skin,
                    "developer-filter",
                    "Event source",
                    [
                        ToggleOption::new("all", "All"),
                        ToggleOption::new("app", "App"),
                        ToggleOption::new("reddb", "RedDB"),
                    ],
                )
                .variant(ToggleGroupVariant::Filled)
                .label_hidden(true)
                .size(ControlSize::Sm)
                .value(filter)
                .on_change(cx.listener(|app, value: &SharedString, _, cx| {
                    app.developer.set_filter(match value.as_ref() {
                        "app" => Some(Source::App),
                        "reddb" => Some(Source::Reddb),
                        _ => None,
                    });
                    cx.notify();
                })),
            )
            .child(
                self.command("developer-clear", "Clear")
                    .disabled(self.developer.entries.is_empty())
                    .tooltip("Clear developer console")
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.developer.clear();
                        cx.notify();
                    })),
            )
            .child(
                self.icon_button(
                    "developer-expand",
                    "Toggle developer console",
                    (if self.developer.open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronUp
                    })
                    .into(),
                    false,
                )
                .on_click(cx.listener(|app, _, _, cx| {
                    app.developer.open = !app.developer.open;
                    cx.notify();
                })),
            );
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(bar)
            .when(self.developer.open, |panel| {
                panel.child(self.developer_body(window, cx))
            })
    }

    fn developer_body(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let mut list = div()
            .id("developer-entries")
            .size_full()
            .overflow_y_scroll();
        let mut entries = self.developer.visible().peekable();
        if entries.peek().is_none() {
            list = list.child(
                self.quiet(if self.developer.entries.is_empty() {
                    "No activity yet. Send a request to see events."
                } else {
                    "No events for this filter."
                })
                .p(px(t.sp.inset_md)),
            );
        }
        for entry in entries {
            let id = entry.id;
            let tone = match entry.event.level {
                Level::Info => Tone::Success,
                Level::Warn => Tone::Warning,
                Level::Error => Tone::Danger,
            };
            list = list.child(
                self.dense_row(("developer-entry", id), self.developer.selected == Some(id))
                    .h(px(t.sp.row_xs))
                    .rounded_none()
                    .child(StatusIndicator::new(&self.skin, entry.event.source.label()).tone(tone))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(entry.event.action.clone()),
                    )
                    .child(self.quiet(format!("{}  {}", entry.event.metrics, entry.time)))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.developer.selected = Some(id);
                        cx.notify();
                    })),
            );
        }
        let details = if let Some(entry) = self.developer.selected_entry() {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(t.sp.gap_lg))
                        .px(px(t.sp.inset_sm))
                        .h(t.row())
                        .border_b_1()
                        .border_color(t.border)
                        .child(self.quiet(entry.event.source.label()).flex_none())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(t.caption)
                                .child(entry.event.action.clone()),
                        )
                        .child(self.quiet(entry.event.metrics.clone()).flex_none())
                        .child(
                            self.command("developer-copy", "Copy")
                                .tooltip("Copy event details")
                                .on_click(cx.listener(|app, _, _, cx| {
                                    if let Some(entry) = app.developer.selected_entry() {
                                        cx.write_to_clipboard(ClipboardItem::new_string(format!(
                                            "{} · {}\n{}",
                                            entry.event.source.label(),
                                            entry.event.action,
                                            entry.event.detail
                                        )));
                                    }
                                })),
                        ),
                )
                .child(
                    div()
                        .id("developer-detail")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p(px(t.sp.inset_sm))
                        .child(section_label(&self.skin, "DETAILS").pb(px(t.sp.gap_md)))
                        .child(
                            self.code_text(entry.event.detail.clone())
                                .p(px(t.sp.inset_sm))
                                .rounded(self.skin.radius())
                                .bg(t.canvas)
                                .text_color(t.muted),
                        ),
                )
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(self.quiet("Select an event to inspect its details"))
        };
        div()
            .h((window.viewport_size().height * 0.33).clamp(px(154.), px(265.)))
            .flex()
            .flex_none()
            .min_w_0()
            .border_t_1()
            .border_color(t.border)
            .bg(t.pane)
            .child(
                div()
                    .w(relative(0.43))
                    .min_w_0()
                    .border_r_1()
                    .border_color(t.border)
                    .child(list),
            )
            .child(div().flex_1().min_w_0().child(details))
    }
}
