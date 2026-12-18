use super::{BORDER, CANVAS, CONTROL, Desktop, FAINT, INK, MUTED, PANE, POSITIVE, section_label};
use crate::developer_console::{Level, Source};
use reddb_design_system_gpui::gpui::{
    component::{
        Disableable as _, IconName,
        button::{Button, ButtonVariants as _},
    },
    prelude::FluentBuilder as _,
    *,
};

const MONO: &str = "Cascadia Code";
const ERROR: u32 = 0xf87171;

impl Desktop {
    pub(super) fn developer_panel(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let errors = self
            .developer
            .entries
            .iter()
            .filter(|entry| entry.event.level == Level::Error)
            .count();
        let mut bar = div()
            .h(px(27.))
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .px_2()
            .border_t_1()
            .border_color(rgb(BORDER))
            .bg(rgb(CANVAS))
            .child(
                self.command("developer-toggle", "Developer")
                    .accessibility_label(if self.developer.open {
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
                self.quiet(self.developer.entries.len().to_string())
                    .flex_none(),
            )
            .when(errors > 0, |bar| {
                bar.child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(ERROR))
                        .flex_none()
                        .child(format!("{errors} errors")),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .child(self.quiet(self.status.clone()).truncate()),
            );
        for (id, label, filter) in [
            ("developer-filter-all", "All", None),
            ("developer-filter-app", "App", Some(Source::App)),
            ("developer-filter-reddb", "RedDB", Some(Source::Reddb)),
        ] {
            bar = bar.child(
                self.command(id, label)
                    .when(self.developer.filter == filter, |button| {
                        button.bg(rgb(CONTROL))
                    })
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.developer.set_filter(filter);
                        cx.notify();
                    })),
            );
        }
        bar = bar
            .child(
                self.command("developer-clear", "Clear")
                    .disabled(self.developer.entries.is_empty())
                    .accessibility_label("Clear developer console")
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
                .size(px(23.))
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
                .p_3(),
            );
        }
        for entry in entries {
            let id = entry.id;
            let color = match entry.event.level {
                Level::Info => POSITIVE,
                Level::Warn => 0xfbbf24,
                Level::Error => ERROR,
            };
            let row = div()
                .w_full()
                .flex()
                .items_center()
                .gap_2()
                .child(div().size(px(5.)).flex_none().rounded_full().bg(rgb(color)))
                .child(
                    div()
                        .w(px(35.))
                        .flex_none()
                        .font_family(MONO)
                        .text_color(rgb(FAINT))
                        .child(entry.time.clone()),
                )
                .child(
                    div()
                        .w(px(40.))
                        .flex_none()
                        .text_color(rgb(MUTED))
                        .child(entry.event.source.label()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(INK))
                        .child(entry.event.action.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .font_family(MONO)
                        .text_color(rgb(MUTED))
                        .child(entry.event.metrics.clone()),
                );
            list = list.child(
                Button::new(("developer-entry", id))
                    .ghost()
                    .w_full()
                    .h(px(24.))
                    .justify_start()
                    .px_2()
                    .rounded_none()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .text_size(px(10.))
                    .accessibility_label(format!(
                        "{} {}",
                        entry.event.source.label(),
                        entry.event.action
                    ))
                    .when(self.developer.selected == Some(id), |button| {
                        button.bg(rgb(CONTROL))
                    })
                    .child(row)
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
                        .gap_2()
                        .px_2()
                        .h(px(26.))
                        .border_b_1()
                        .border_color(rgb(BORDER))
                        .child(self.quiet(entry.event.source.label()).flex_none())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(11.))
                                .child(entry.event.action.clone()),
                        )
                        .child(self.quiet(entry.event.metrics.clone()).flex_none())
                        .child(
                            self.command("developer-copy", "Copy")
                                .accessibility_label("Copy event details")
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
                        .p_2()
                        .child(section_label("DETAILS").pb_1())
                        .child(
                            div()
                                .bg(rgb(CANVAS))
                                .rounded_md()
                                .p_2()
                                .text_size(px(11.))
                                .line_height(px(17.))
                                .font_family(MONO)
                                .text_color(rgb(MUTED))
                                .child(entry.event.detail.clone()),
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
            .border_color(rgb(BORDER))
            .bg(rgb(PANE))
            .child(
                div()
                    .w(relative(0.43))
                    .min_w_0()
                    .border_r_1()
                    .border_color(rgb(BORDER))
                    .child(list),
            )
            .child(div().flex_1().min_w_0().child(details))
    }
}
