use anyhow::{Context as _, Result, ensure};
use red_request_native::http::Response;
use serde_json::Value;

use super::{Desktop, section_label};
use crate::{ResponseMode, ResponseTab};
use reddb_design_system_gpui::{
    ControlSize, IconName, SeriesRole, TextRole,
    base::{
        Badge, ButtonVariant, CodeBlock, Disclosure, DisclosureVariant, EmptyState, EmptyStateSize,
        NumberTicker, NumberTickerFamily, NumberTickerFormat, StatusIndicator, TabItem, Tabs,
        TabsVariant, Text as DsText, ToggleGroup, ToggleGroupVariant, ToggleOption, Tone,
    },
    data::{HexViewer, JsonTree, KeyValueRow, KeyValueTable},
    gpui::{prelude::FluentBuilder as _, *},
};

impl Desktop {
    pub(super) fn response_panel(&self, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let a = &self.skin;
        let panel = div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(t.well);
        let selected = self.current.as_ref().map(|editor| editor.id);
        let result = selected.and_then(|id| self.responses.get(&id));
        // Same height as the sidebar and request headers so the three align.
        let mut status = div()
            .h(t.pane_header())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(t.sp.gap_lg))
            .px(px(t.sp.inset_md));
        let Some(result) = result else {
            let sending = self.sending.is_some() && self.sending == selected;
            return panel.child(status.child(self.quiet("Response"))).child(
                div().flex_1().flex().items_center().justify_center().child(
                    EmptyState::new(
                        a,
                        "response-empty",
                        if sending {
                            "Waiting for response…"
                        } else {
                            "No response yet"
                        },
                    )
                    .description("Send the request to see its status, headers and body.")
                    .icon(IconName::Play)
                    .size(EmptyStateSize::Small)
                    .bordered(false),
                ),
            );
        };
        if let Ok(response) = &result.result {
            let tone = if response.status.is_success() {
                Tone::Success
            } else if response.status.is_redirection() {
                Tone::Warning
            } else {
                Tone::Danger
            };
            status = status
                .child(
                    // The status reading: the Code role in the tone's AA text ink, bold
                    // as the address bar's method.
                    DsText::new(a, response.status.to_string())
                        .role(TextRole::Code)
                        .tone(tone)
                        .font_weight(FontWeight::BOLD),
                )
                // DS readings in the line's sans with tabular figures: static at
                // calm motion, as Tauri's line, counting at Tactile.
                .child(
                    self.reading(
                        NumberTicker::new(
                            a,
                            "response-time",
                            response.elapsed.as_secs_f64() * 1000.,
                        )
                        .format(NumberTickerFormat::Duration)
                        .family(NumberTickerFamily::Inherit),
                    ),
                )
                .child(
                    self.reading(
                        NumberTicker::new(a, "response-size", response.body.len() as f64)
                            .format(NumberTickerFormat::Bytes)
                            .family(NumberTickerFamily::Inherit),
                    ),
                )
                .child(div().flex_1())
                .child(self.command("copy-response", "Copy").on_click(cx.listener(
                    move |app, _, _, cx| {
                        if let Some(response) = selected
                            .and_then(|id| app.responses.get(&id))
                            .and_then(|result| result.result.as_ref().ok())
                        {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                String::from_utf8_lossy(&response.body).into_owned(),
                            ));
                        }
                    },
                )))
                .when(!response.body.is_empty(), |bar| {
                    bar.child(self.command("save-response", "Save").on_click(
                        cx.listener(|app, _, window, cx| app.save_response_body(window, cx)),
                    ))
                });
        } else {
            status =
                status.child(Badge::new(a, "response-status", "Request failed").tone(Tone::Danger));
        }
        let sections = [
            (ResponseTab::Request, "request", "Request"),
            (ResponseTab::Body, "body", "Body"),
            (ResponseTab::Insights, "insights", "Insights"),
            (ResponseTab::Timings, "timings", "Timings"),
            (ResponseTab::Tls, "tls", "TLS"),
        ];
        let current = sections
            .iter()
            .find(|(tab, _, _)| *tab == self.response_tab)
            .map_or("body", |(_, value, _)| *value);
        // A list-only tablist that fills the column; the content region beside it
        // stays application-owned so each section keeps its own scrolling. Since .65
        // the DS starts the labels on the panel inset, in line with the status line.
        let nav = div().flex_none().child(
            Tabs::new(
                a,
                "response-sections",
                "Response sections",
                sections.iter().map(|(tab, value, label)| {
                    TabItem::new(*value, *label, div()).group(if *tab == ResponseTab::Request {
                        "Request"
                    } else {
                        "Response"
                    })
                }),
            )
            .axis(Axis::Vertical)
            .variant(TabsVariant::Text)
            .list_only(true)
            .fill(true)
            .value(current)
            .on_change(cx.listener(move |app, value: &SharedString, _, cx| {
                if let Some((tab, _, _)) =
                    sections.iter().find(|(_, key, _)| *key == value.as_ref())
                {
                    app.response_tab = *tab;
                    cx.notify();
                }
            })),
        );
        let contents = match (self.response_tab, &result.result) {
            (ResponseTab::Request, _) => div()
                .size_full()
                .child(self.request_summary(&result.request)),
            (ResponseTab::Body, Ok(response)) => self.response_body(
                response,
                &result.text,
                result.tree.as_ref().map(|(tree, _)| tree),
                cx,
            ),
            (ResponseTab::Insights, Ok(response)) => self.response_insights(response),
            (ResponseTab::Tls, Ok(response)) => self.response_tls(response),
            (ResponseTab::Timings, Ok(response)) => self.response_timings(response),
            (_, Err(error)) => div().p(px(t.sp.inset_md)).child(
                EmptyState::new(a, "response-error", "Request failed")
                    .description(error.to_string())
                    .size(EmptyStateSize::Small)
                    .bordered(false),
            ),
        };
        panel.child(status).child(
            div()
                .min_h_0()
                .flex_1()
                .flex()
                .child(nav)
                .child(div().flex_1().min_w_0().min_h_0().child(contents)),
        )
    }

    fn save_response_body(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(response) = self
            .current
            .as_ref()
            .and_then(|editor| self.responses.get(&editor.id))
            .and_then(|result| result.result.as_ref().ok())
        else {
            return;
        };
        let (name, bytes) = (
            if response.json.is_some() {
                "response.json"
            } else {
                "response.bin"
            },
            response.body.clone(),
        );
        let folder = self
            .project
            .clone()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(std::env::temp_dir);
        let picker = cx.prompt_for_new_path(&folder, Some(name));
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |owner, cx| {
            let result = async {
                if let Some(path) = picker.await.context("Save dialog was interrupted")?? {
                    // Write off the UI thread so a slow disk never stalls a frame.
                    runtime
                        .spawn(tokio::fs::write(path, bytes))
                        .await
                        .context("Save response")?
                        .context("Save response")?;
                }
                Ok(())
            }
            .await;
            let _ = owner.update_in(cx, |app, _, cx| app.report(result, cx));
        })
        .detach();
    }

    fn response_headers(&self, response: &Response, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.tones();
        let mut entries: Vec<_> = response.headers.iter().collect();
        entries.sort_by(|(left, _), (right, _)| left.as_str().cmp(right.as_str()));
        // The DS read-only inspector: row-xs rows in the Code role, a long value
        // truncated with its full text in a tooltip.
        let table = KeyValueTable::new(&self.skin, "response-headers-rows", "Response headers")
            .mono(true)
            .mono_keys(true)
            .rows(
                entries
                    .into_iter()
                    .enumerate()
                    .map(|(index, (name, value))| {
                        KeyValueRow::new(
                            index.to_string(),
                            name.as_str().to_owned(),
                            String::from_utf8_lossy(value.as_bytes()).into_owned(),
                        )
                    }),
            );
        Disclosure::new(
            &self.skin,
            "response-headers",
            format!("Headers ({})", response.headers.len()),
        )
        .variant(DisclosureVariant::Flush)
        .open(self.response_headers_open)
        .on_open_change(cx.listener(|app, open: &bool, _, cx| {
            app.response_headers_open = *open;
            cx.notify();
        }))
        .content(
            div()
                .id("response-headers-table")
                .max_h(px(t.sp.row_xs) * 8.)
                .overflow_y_scroll()
                .child(table),
        )
    }

    fn response_body(
        &self,
        response: &Response,
        text: &SharedString,
        tree: Option<&Entity<JsonTree>>,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.tones();
        let mut area = div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .p(px(t.sp.inset_sm))
            .overflow_hidden();
        if !response.headers.is_empty() {
            area = area.child(div().flex_none().child(self.response_headers(response, cx)));
        }
        if response.body.is_empty() {
            return area.child(self.quiet("Empty response body"));
        }
        let mode = if self.response_mode == ResponseMode::Tree && tree.is_none() {
            ResponseMode::Raw
        } else {
            self.response_mode
        };
        let mut options = vec![ToggleOption::new("raw", "Raw")];
        if tree.is_some() {
            options.push(ToggleOption::new("tree", "Tree"));
        }
        options.push(ToggleOption::new("hex", "Hex"));
        let mut controls = div()
            .flex()
            .flex_none()
            .min_w_0()
            .items_center()
            .gap(px(t.sp.gap_md))
            .child(
                ToggleGroup::new(&self.skin, "response-mode", "Body view", options)
                    .variant(ToggleGroupVariant::Filled)
                    .label_hidden(true)
                    .size(ControlSize::Sm)
                    .value(match mode {
                        ResponseMode::Raw => "raw",
                        ResponseMode::Tree => "tree",
                        ResponseMode::Hex => "hex",
                    })
                    .on_change(cx.listener(|app, value: &SharedString, _, cx| {
                        app.response_mode = match value.as_ref() {
                            "tree" => ResponseMode::Tree,
                            "hex" => ResponseMode::Hex,
                            _ => ResponseMode::Raw,
                        };
                        cx.notify();
                    })),
            );
        if mode == ResponseMode::Raw {
            controls = controls.child(div().flex_1().min_w_0().child(self.product_field(
                "response-search",
                &self.response_search,
                "Search in body",
            )));
        } else if response.json.is_some() && tree.is_none() {
            controls = controls.child(self.quiet("JSON is too large for the tree view"));
        }
        area = area.child(controls);
        if let Some(json) = response.json.as_ref().filter(|_| mode != ResponseMode::Hex) {
            let locked = self.store.is_none()
                || (self.cloud_task.is_some() && self.cloud_connection.is_some());
            let path = self.response_path.read(cx).value();
            let name = self.response_var_name.read(cx).value();
            let can_save =
                !locked && !name.trim().is_empty() && json.pointer(path.trim()).is_some();
            area = area.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(t.sp.gap_md))
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field(
                                "response-value-path",
                                &self.response_path,
                                "JSON pointer",
                            )
                            .mono(true),
                        ),
                    )
                    .child(self.quiet("→"))
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field(
                                "response-variable-name",
                                &self.response_var_name,
                                "Variable name",
                            )
                            .mono(true)
                            .disabled(locked),
                        ),
                    )
                    .child(
                        self.command("save-response-variable", "Save var")
                            .variant(ButtonVariant::Secondary)
                            .disabled(!can_save)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.save_response_variable(window, cx)
                            })),
                    ),
            );
        }
        let body = match (mode, tree) {
            (ResponseMode::Tree, Some(tree)) => div().flex_1().min_h_0().child(tree.clone()),
            (ResponseMode::Hex, _) => self.hex_body(&response.body),
            _ => self.raw_body(text, cx),
        };
        area.child(body).when(response.truncated, |area| {
            area.child(self.quiet("Response exceeds the 4 MiB capture limit"))
        })
    }

    fn save_response_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = (|| -> Result<()> {
            ensure!(
                self.cloud_task.is_none() || self.cloud_connection.is_none(),
                "Wait for Cloud sync to finish"
            );
            let name = self.response_var_name.read(cx).value();
            let name = name.trim();
            ensure!(
                !name.is_empty() && !name.contains(['{', '}']),
                "Enter a valid variable name"
            );
            ensure!(
                !self.workspace.data.secrets.contains_key(name),
                "A secret already uses that name"
            );
            let pointer = self.response_path.read(cx).value();
            let value = self
                .current
                .as_ref()
                .and_then(|editor| self.responses.get(&editor.id))
                .and_then(|result| result.result.as_ref().ok())
                .and_then(|response| response.json.as_ref())
                .and_then(|json| json.pointer(pointer.trim()))
                .context("Enter a valid JSON pointer")?;
            let value = match value {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            let mut next = self.workspace.clone();
            next.data.variables.insert(name.to_owned(), value);
            self.persist(next)
        })();
        if result.is_ok() {
            self.response_var_name
                .update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.report(result, cx);
    }

    /// The body as the DS CodeBlock: line numbers, search marks, and only the
    /// lines in view drawn, so a large body scrolls without a cap.
    fn raw_body(&self, text: &SharedString, cx: &Context<Self>) -> Div {
        div().flex_1().min_h_0().flex().flex_col().child(
            CodeBlock::new(&self.skin, "response-raw", text.clone())
                .flush(true)
                .toolbar(false)
                .line_numbers(true)
                .query(self.response_search.read(cx).value())
                .virtualized(true),
        )
    }

    /// Text in the DS Code role: mono, 12 px at Tiny.
    pub(super) fn code_text(&self, text: impl Into<SharedString>) -> Div {
        self.skin.text(TextRole::Code).child(text.into())
    }

    fn hex_body(&self, bytes: &std::sync::Arc<[u8]>) -> Div {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(HexViewer::new(&self.skin, bytes.clone()).virtualized(true))
    }

    fn response_insights(&self, response: &Response) -> Div {
        let t = self.tones();
        let a = &self.skin;
        let mut list = div()
            .id("insights-list")
            .size_full()
            .overflow_y_scroll()
            .p(px(t.sp.gap_lg))
            .flex()
            .flex_col();
        for (index, (title, detail, value, tone)) in
            response_insights(response).into_iter().enumerate()
        {
            list = list.child(
                div()
                    .min_h(px(t.sp.row_xs))
                    .flex()
                    .items_center()
                    .gap(px(t.sp.gap_lg))
                    .px(px(t.sp.inset_sm))
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        // The title column fits the longest label at the default pane width; the
                        // indicator wraps (DS behaviour) only when the pane is narrower.
                        div()
                            .w(relative(0.42))
                            .flex_none()
                            .child(StatusIndicator::new(a, title).tone(tone)),
                    )
                    .child(self.quiet(detail).flex_1().min_w_0().truncate())
                    .when_some(value, |row, value| {
                        row.child(Badge::new(a, ("insight-value", index), value).tone(tone))
                    }),
            );
        }
        div().size_full().child(list)
    }

    fn response_timings(&self, response: &Response) -> Div {
        let t = self.tones();
        let a = &self.skin;
        let read_body = response.elapsed.saturating_sub(response.headers_elapsed);
        let ratio = if response.elapsed.is_zero() {
            1.0
        } else {
            response.headers_elapsed.as_secs_f32() / response.elapsed.as_secs_f32()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .p(px(t.sp.inset_sm))
            .child(self.quiet(format!("This run {}", format_duration(response.elapsed))))
            .child(
                div()
                    .flex()
                    .h(px(t.sp.gap_lg))
                    .rounded(a.radius())
                    .overflow_hidden()
                    .bg(a.series_color(SeriesRole::Three).gpui())
                    .child(
                        div()
                            .h_full()
                            .w(relative(ratio))
                            .bg(a.series_color(SeriesRole::One).gpui()),
                    ),
            )
            .child(self.details(
                "timing-details",
                "Timings",
                vec![
                    (
                        "Response headers",
                        format_duration(response.headers_elapsed),
                    ),
                    ("Body download", format_duration(read_body)),
                ],
            ))
    }

    fn response_tls(&self, response: &Response) -> Div {
        let t = self.tones();
        let a = &self.skin;
        if !response.https {
            return div().p(px(t.sp.inset_md)).child(
                EmptyState::new(a, "tls-none", "No encryption")
                    .description("Connection is plaintext — no TLS was negotiated")
                    .size(EmptyStateSize::Small)
                    .bordered(false),
            );
        }
        let mut rows = vec![
            ("Destination", response.destination.clone()),
            ("HTTP protocol", format!("{:?}", response.version)),
        ];
        if let Some(remote) = response.remote {
            rows.push(("Remote", remote.to_string()));
        }
        let mut content = div()
            .id("tls-details")
            .size_full()
            .overflow_y_scroll()
            .p(px(t.sp.inset_sm))
            .flex()
            .flex_col()
            .gap(px(t.sp.gap_lg))
            .child(section_label(a, "Connection"))
            .child(self.details("connection-details", "Connection", rows));
        if let Some(cert) = &response.certificate {
            let mut rows = vec![
                ("Subject", cert.subject.clone()),
                ("Issuer", cert.issuer.clone()),
                ("Valid from", cert.valid_from.clone()),
                ("Valid to", cert.valid_to.clone()),
            ];
            if !cert.names.is_empty() {
                rows.push(("SAN", cert.names.join(", ")));
            }
            content = content
                .child(section_label(a, "Certificate").pt(px(t.sp.gap_lg)))
                .child(self.details("certificate-details", "Certificate", rows));
        } else {
            content = content.child(self.quiet("Peer certificate metadata unavailable"));
        }
        div().size_full().child(content)
    }

    /// Label/value details as the DS read-only inspector: muted labels, values
    /// in the Code role, a long value truncated with its full text in a tooltip.
    fn details(
        &self,
        id: &'static str,
        label: &'static str,
        rows: Vec<(&'static str, String)>,
    ) -> KeyValueTable {
        KeyValueTable::new(&self.skin, id, label).mono(true).rows(
            rows.into_iter()
                .map(|(name, value)| KeyValueRow::new(name, name, value)),
        )
    }
}

fn format_duration(duration: std::time::Duration) -> String {
    if duration.as_millis() == 0 {
        "<1 ms".into()
    } else if duration.as_secs() < 1 {
        format!("{} ms", duration.as_millis())
    } else {
        format!("{:.2} s", duration.as_secs_f64())
    }
}

fn format_size(size: usize) -> String {
    match size {
        0..1024 => format!("{size} B"),
        1024..1_048_576 => format!("{:.1} KB", size as f64 / 1024.),
        _ => format!("{:.2} MB", size as f64 / 1_048_576.),
    }
}

fn response_insights(response: &Response) -> Vec<(&'static str, String, Option<String>, Tone)> {
    let header = |name| {
        response
            .headers
            .get(name)
            .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
    };
    let mut cards = vec![
        (
            "Destination",
            response.destination.clone(),
            response.remote.map(|addr| addr.to_string()),
            Tone::Neutral,
        ),
        (
            "HTTP protocol",
            format!("{:?}", response.version),
            None,
            Tone::Neutral,
        ),
    ];
    let wait = response.headers_elapsed;
    let download = response.elapsed.saturating_sub(wait);
    let slowest_phase = if wait >= download {
        ("Wait for headers", wait)
    } else {
        ("Body download", download)
    };
    cards.push((
        "Dominant phase",
        slowest_phase.0.into(),
        Some(format_duration(slowest_phase.1)),
        Tone::Neutral,
    ));
    if let Some(cert) = &response.certificate {
        cards.push((
            "Remote certificate",
            format!("{} | {}", cert.subject, cert.issuer),
            cert.names.first().cloned(),
            Tone::Neutral,
        ));
        if let Some(days) = cert.days_remaining.filter(|days| *days <= 30) {
            cards.push((
                "Certificate expires soon",
                cert.valid_to.clone(),
                Some(format!("{days} d")),
                Tone::Warning,
            ));
        }
    }
    if response.status.is_server_error() || response.status.is_client_error() {
        let (title, detail, color) = if response.status.is_server_error() {
            (
                "Server error",
                "The origin returned a 5xx response.",
                Tone::Danger,
            )
        } else {
            (
                "Client error",
                "The origin returned a 4xx response.",
                Tone::Warning,
            )
        };
        cards.push((
            title,
            detail.into(),
            Some(response.status.as_u16().to_string()),
            color,
        ));
    }
    if let Some(location) = header("location").filter(|_| response.status.is_redirection()) {
        cards.push((
            "Redirect target",
            location,
            Some(response.status.as_u16().to_string()),
            Tone::Warning,
        ));
    }
    if let Some(delay) = header("retry-after") {
        cards.push((
            "Retry-After",
            "The server asked clients to wait before trying again.".into(),
            Some(delay),
            Tone::Warning,
        ));
    }
    for (title, names) in [
        (
            "Rate limit remaining",
            &[
                "ratelimit-remaining",
                "x-ratelimit-remaining",
                "x-rate-limit-remaining",
            ][..],
        ),
        (
            "Trace identifier",
            &[
                "traceparent",
                "x-request-id",
                "x-correlation-id",
                "x-amzn-trace-id",
                "cf-ray",
            ][..],
        ),
    ] {
        if let Some((name, value)) = names
            .iter()
            .find_map(|name| header(*name).map(|value| (*name, value)))
        {
            let color = if title == "Rate limit remaining" && value.trim() == "0" {
                Tone::Warning
            } else {
                Tone::Neutral
            };
            cards.push((title, name.into(), Some(value), color));
        }
    }
    if let Some(timing) = header("server-timing") {
        cards.push(("Server-Timing", timing, None, Tone::Neutral));
    }
    if let Some(cache) = header("cache-control") {
        let directives = cache.to_ascii_lowercase();
        if directives.contains("no-store") || directives.contains("no-cache") {
            cards.push(("Cache-Control", cache, None, Tone::Neutral));
        } else if directives.contains("max-age") || directives.contains("public") {
            cards.push(("Cacheable response", cache, None, Tone::Success));
        }
    }
    if response.body.len() >= 100 * 1024
        && !response.headers.contains_key("content-encoding")
        && header("content-type").is_some_and(|value| {
            let content_type = value.to_ascii_lowercase();
            content_type.starts_with("text/")
                || ["json", "xml", "javascript"]
                    .iter()
                    .any(|kind| content_type.contains(kind))
        })
    {
        cards.push((
            "Compression opportunity",
            "Large textual response arrived without Content-Encoding.".into(),
            Some(format_size(response.body.len())),
            Tone::Neutral,
        ));
    }
    if response.truncated {
        cards.push((
            "Capture limit reached",
            "Only the first 4 MiB of the response body were captured.".into(),
            None,
            Tone::Warning,
        ));
    }
    cards
}

#[cfg(test)]
mod tests {
    use super::{Tone, response_insights};
    use red_request_native::http::Response;
    use std::time::Duration;

    #[test]
    fn insight_tones_follow_the_response_status() {
        let response = |status| Response {
            status,
            destination: "http://127.0.0.1/".into(),
            https: false,
            version: reqwest::Version::HTTP_11,
            remote: None,
            certificate: None,
            headers_elapsed: Duration::from_millis(2),
            elapsed: Duration::from_millis(5),
            truncated: false,
            body: Vec::new().into(),
            json: None,
            headers: reqwest::header::HeaderMap::new(),
        };
        let tone = |status, title| {
            response_insights(&response(status))
                .into_iter()
                .find(|insight| insight.0 == title)
                .map(|insight| insight.3)
        };
        assert_eq!(
            tone(reqwest::StatusCode::BAD_GATEWAY, "Server error"),
            Some(Tone::Danger)
        );
        assert_eq!(
            tone(reqwest::StatusCode::NOT_FOUND, "Client error"),
            Some(Tone::Warning)
        );
        assert_eq!(
            tone(reqwest::StatusCode::OK, "Destination"),
            Some(Tone::Neutral)
        );
    }
}
