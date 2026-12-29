use super::{Desktop, section_label};
use crate::developer_console::{Level, Source};
use reddb_design_system_gpui::{
    IconName as DsIcon,
    app::{StatusBar, StatusBarItem},
    base::{IconButton, ToggleGroup, ToggleGroupVariant, ToggleOption, Tone},
    data::{EventLog, EventLogLayout, EventLogSize, EventLogTimePosition, LogEvent},
    gpui::{component::Icon, prelude::FluentBuilder as _, *},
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
        let filter = match self.developer.filter {
            None => "all",
            Some(Source::App) => "app",
            Some(Source::Reddb) => "reddb",
        };
        let owner = cx.entity().downgrade();
        let mut bar = StatusBar::new(&self.skin, "developer-bar")
            .label("Developer console")
            .item(
                StatusBarItem::new(
                    "developer",
                    format!("Developer {}", self.developer.entries.len()),
                )
                .description(if self.developer.open {
                    "Close developer console"
                } else {
                    "Open developer console"
                })
                .interactive()
                .selected(self.developer.open),
            )
            .when(errors > 0, |bar| {
                bar.item(
                    StatusBarItem::new("errors", format!("{errors} errors")).tone(Tone::Danger),
                )
            })
            .item(StatusBarItem::new("status", self.status.clone()))
            .on_select(move |id, _, cx| {
                if id.as_ref() == "developer" {
                    let _ = owner.update(cx, |app, cx| {
                        app.developer.open = !app.developer.open;
                        cx.notify();
                    });
                }
            });
        let controls = bar.controls();
        bar = bar.control_end(
            div()
                .flex()
                .items_center()
                .gap(px(t.sp.gap_md))
                .child(
                    ToggleGroup::new(
                        &controls,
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
                    .value(filter)
                    .on_change(cx.listener(
                        |app, value: &SharedString, _, cx| {
                            app.developer.set_filter(match value.as_ref() {
                                "app" => Some(Source::App),
                                "reddb" => Some(Source::Reddb),
                                _ => None,
                            });
                            cx.notify();
                        },
                    )),
                )
                .child(
                    IconButton::new(
                        &controls,
                        "developer-clear",
                        "Clear developer console",
                        Icon::from(DsIcon::Trash),
                    )
                    .tooltip("Clear developer console")
                    .disabled(self.developer.entries.is_empty())
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.developer.clear();
                        cx.notify();
                    })),
                )
                .child(
                    IconButton::new(
                        &controls,
                        "developer-expand",
                        "Toggle developer console",
                        Icon::from(if self.developer.open {
                            DsIcon::ChevronDown
                        } else {
                            DsIcon::ChevronUp
                        }),
                    )
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.developer.open = !app.developer.open;
                        cx.notify();
                    })),
                ),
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
        // The DS log, unframed and filling the pane: one row-xs line per event with
        // its status dot, source tag, message, then metrics and time as tabular figures.
        let events: Vec<LogEvent> = self
            .developer
            .visible()
            .map(|entry| {
                let tone = match entry.event.level {
                    Level::Info => Tone::Success,
                    Level::Warn => Tone::Warning,
                    Level::Error => Tone::Danger,
                };
                LogEvent::new(
                    entry.id.to_string(),
                    entry.time.clone(),
                    entry.event.action.clone(),
                )
                .source(entry.event.source.label())
                .tone(tone)
                .duration(entry.event.metrics.clone())
            })
            .collect();
        let owner = cx.entity().downgrade();
        let log = EventLog::new(&self.skin, "developer-entries", "Developer events", events)
            .layout(EventLogLayout::Line)
            .size(EventLogSize::Sm)
            // One source column, so messages align as Tauri's (App / RedDB).
            .source_width(px(48.))
            .framed(false)
            .fill(true)
            // As Tauri's console: the time leads each line, rows split by hairlines.
            .time_position(EventLogTimePosition::Leading)
            .dividers(true)
            .limit(10_000)
            .empty_label(if self.developer.entries.is_empty() {
                "No activity yet. Send a request to see events."
            } else {
                "No events for this filter."
            })
            .when_some(self.developer.selected, |log, id| {
                log.selected(id.to_string())
            })
            .on_select(move |id, _, cx| {
                let Ok(id) = id.parse::<usize>() else { return };
                let _ = owner.update(cx, |app, cx| {
                    app.developer.selected = Some(id);
                    cx.notify();
                });
            });
        let list = div().size_full().min_h_0().flex().flex_col().child(log);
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
            .bg(t.canvas)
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
