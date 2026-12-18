use anyhow::{Context as _, Result, ensure};
use red_request_native::http::Response;
use serde_json::Value;

use super::{Desktop, section_label};
use crate::{ResponseMode, ResponseTab, tones::Tones};
use reddb_design_system_gpui::gpui::{
    component::{
        Disableable as _,
        button::{Button, ButtonVariants as _},
    },
    prelude::FluentBuilder as _,
    *,
};

const DISPLAY_LIMIT: usize = 1_000;
const MONO: &str = "Cascadia Code";

impl Desktop {
    pub(super) fn response_panel(&self, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let panel = div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(t.canvas);
        let selected = self.current.as_ref().map(|editor| editor.id);
        let result = selected.and_then(|id| self.responses.get(&id));
        let mut status = div()
            .h(px(36.))
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .px_3()
            .border_b_1()
            .border_color(t.border)
            .bg(t.canvas);
        let Some(result) = result else {
            let sending = self.sending.is_some() && self.sending == selected;
            return panel.child(status.child(self.quiet("Response"))).child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.quiet(if sending {
                        "Waiting for response…"
                    } else {
                        "Send the request to see the response"
                    })),
            );
        };
        if let Ok(response) = &result.result {
            let color = if response.status.is_success() {
                t.positive
            } else if response.status.is_redirection() {
                t.caution
            } else {
                t.danger
            };
            status =
                status
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color)
                            .truncate()
                            .child(response.status.to_string()),
                    )
                    .child(self.quiet(format_duration(response.elapsed)).flex_none())
                    .child(self.quiet(format_size(response.body.len())).flex_none())
                    .child(div().flex_1())
                    .child(
                        self.command("copy-response", "Copy")
                            .bg(t.control)
                            .on_click(cx.listener(move |app, _, _, cx| {
                                if let Some(response) = selected
                                    .and_then(|id| app.responses.get(&id))
                                    .and_then(|result| result.result.as_ref().ok())
                                {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        String::from_utf8_lossy(&response.body).into_owned(),
                                    ));
                                }
                            })),
                    )
                    .when(!response.body.is_empty(), |bar| {
                        bar.child(
                            self.command("save-response", "Save")
                                .bg(t.control)
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.save_response_body(window, cx)
                                })),
                        )
                    });
        } else {
            status = status.child(
                div()
                    .text_size(px(11.))
                    .text_color(t.danger)
                    .child("Request failed"),
            );
        }
        let mut nav = div()
            .w(px(74.))
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .p_1()
            .border_r_1()
            .border_color(t.border)
            .child(section_label(t, "REQUEST").px_1());
        for (tab, key, label) in [
            (ResponseTab::Request, "sent-request", "Request"),
            (ResponseTab::Body, "response-body", "Body"),
            (ResponseTab::Insights, "response-insights", "Insights"),
            (ResponseTab::Timings, "response-timings", "Timings"),
            (ResponseTab::Tls, "response-tls", "TLS"),
        ] {
            if tab == ResponseTab::Body {
                nav = nav.child(section_label(t, "RESPONSE").px_1().pt_1());
            }
            let active = self.response_tab == tab;
            nav = nav.child(
                self.command(key, label)
                    .justify_start()
                    .when(active, |button| {
                        button.bg(t.control).border_l_1().border_color(t.brand)
                    })
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.response_tab = tab;
                        cx.notify();
                    })),
            );
        }
        let contents = match (self.response_tab, &result.result) {
            (ResponseTab::Request, _) => div()
                .size_full()
                .child(self.request_summary(&result.request)),
            (ResponseTab::Body, Ok(response)) => self.response_body(response, cx),
            (ResponseTab::Insights, Ok(response)) => self.response_insights(response),
            (ResponseTab::Tls, Ok(response)) => self.response_tls(response),
            (ResponseTab::Timings, Ok(response)) => self.response_timings(response),
            (_, Err(error)) => div()
                .p_3()
                .text_size(px(12.))
                .text_color(t.danger)
                .child(error.to_string()),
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

    fn response_headers(&self, response: &Response, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let label = if self.response_headers_open {
            "▾  Headers"
        } else {
            "▸  Headers"
        };
        let mut headers = div()
            .flex()
            .flex_col()
            .flex_none()
            .min_w_0()
            .rounded_md()
            .border_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        self.command("response-headers", label)
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.response_headers_open = !app.response_headers_open;
                                cx.notify();
                            })),
                    )
                    .child(section_label(t, response.headers.len().to_string())),
            );
        if self.response_headers_open {
            let mut entries: Vec<_> = response.headers.iter().collect();
            entries.sort_by(|(left, _), (right, _)| left.as_str().cmp(right.as_str()));
            headers = headers.child(
                div()
                    .id("response-headers-table")
                    .flex_none()
                    .max_h(px(190.))
                    .overflow_y_scroll()
                    .px_2()
                    .border_t_1()
                    .border_color(t.border)
                    .children(entries.into_iter().map(|(name, value)| {
                        response_row(
                            t,
                            name.as_str(),
                            String::from_utf8_lossy(value.as_bytes()).into_owned(),
                        )
                    })),
            );
        }
        headers
    }

    fn response_body(&self, response: &Response, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let mut area = div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .overflow_hidden();
        if !response.headers.is_empty() {
            area = area.child(self.response_headers(response, cx));
        }
        if response.body.is_empty() {
            return area.child(self.quiet("Empty response body"));
        }
        let mode = if self.response_mode == ResponseMode::Tree && response.json.is_none() {
            ResponseMode::Raw
        } else {
            self.response_mode
        };
        let tabs = div()
            .flex()
            .flex_none()
            .gap_1()
            .child(
                self.response_mode_button(
                    "response-text",
                    "Text",
                    ResponseMode::Raw,
                    mode != ResponseMode::Hex,
                    cx,
                )
                .flex_1(),
            )
            .child(
                self.response_mode_button(
                    "response-hex",
                    "Hex",
                    ResponseMode::Hex,
                    mode == ResponseMode::Hex,
                    cx,
                )
                .flex_1(),
            );
        let mut controls = div().flex().flex_none().min_w_0().items_center().gap_1();
        if mode != ResponseMode::Hex {
            controls = controls.child(self.response_mode_button(
                "response-raw",
                "Raw",
                ResponseMode::Raw,
                mode == ResponseMode::Raw,
                cx,
            ));
            if response.json.is_some() {
                controls = controls.child(self.response_mode_button(
                    "response-tree",
                    "Tree",
                    ResponseMode::Tree,
                    mode == ResponseMode::Tree,
                    cx,
                ));
            }
            if mode == ResponseMode::Raw {
                controls = controls.child(div().flex_1().min_w_0().child(self.product_field(
                    "response-search",
                    &self.response_search,
                    "Search in body",
                )));
            }
        }
        area = area
            .child(tabs)
            .when(mode != ResponseMode::Hex, |area| area.child(controls));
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
                    .gap_1()
                    .child(div().flex_1().min_w_0().child(self.product_field(
                        "response-value-path",
                        &self.response_path,
                        "JSON pointer",
                    )))
                    .child(self.quiet("→"))
                    .child(
                        div().flex_1().min_w_0().child(
                            self.product_field(
                                "response-variable-name",
                                &self.response_var_name,
                                "Variable name",
                            )
                            .disabled(locked),
                        ),
                    )
                    .child(
                        self.command("save-response-variable", "Save var")
                            .bg(t.control)
                            .disabled(!can_save)
                            .on_click(cx.listener(|app, _, window, cx| {
                                app.save_response_variable(window, cx)
                            })),
                    ),
            );
        }
        let body = match (mode, &response.json) {
            (ResponseMode::Tree, Some(value)) => self.json_tree(value, cx),
            (ResponseMode::Hex, _) => self.hex_body(&response.body),
            _ => self.raw_body(&response.body, cx),
        };
        area.child(body).when(response.truncated, |area| {
            area.child(self.quiet("Response exceeds the 4 MiB capture limit"))
        })
    }

    fn response_mode_button(
        &self,
        id: &'static str,
        label: &'static str,
        mode: ResponseMode,
        active: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let t = self.tones();
        self.command(id, label)
            .when(active, |button| {
                button.bg(t.control).border_b_1().border_color(t.brand)
            })
            .on_click(cx.listener(move |app, _, _, cx| {
                app.response_mode = mode;
                cx.notify();
            }))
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

    fn raw_body(&self, bytes: &[u8], cx: &Context<Self>) -> Div {
        let t = self.tones();
        let text = String::from_utf8_lossy(bytes);
        let needle = self.response_search.read(cx).value().to_lowercase();
        let mut matches = text
            .lines()
            .enumerate()
            .filter(|(_, line)| needle.is_empty() || line.to_lowercase().contains(&needle))
            .peekable();
        if matches.peek().is_none() {
            return self.quiet("No matching lines");
        }
        let mut rows = body_scroll("response-raw-lines");
        for (index, line) in matches.by_ref().take(DISPLAY_LIMIT) {
            rows = rows.child(code_row(
                t,
                (index + 1).to_string(),
                line.chars().take(8192).collect::<String>(),
            ));
        }
        if matches.next().is_some() {
            rows = rows.child(self.quiet("Showing the first 1,000 matching lines"));
        }
        div().flex_1().min_h_0().child(rows)
    }

    fn hex_body(&self, bytes: &[u8]) -> Div {
        let t = self.tones();
        let mut rows = body_scroll("response-hex-lines");
        for (index, chunk) in bytes.chunks(16).take(DISPLAY_LIMIT).enumerate() {
            let hex = chunk
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .join(" ");
            let ascii: String = chunk
                .iter()
                .map(|&byte| {
                    if byte.is_ascii_graphic() || byte == b' ' {
                        char::from(byte)
                    } else {
                        '.'
                    }
                })
                .collect();
            rows = rows.child(code_row(
                t,
                format!("{:06x}", index * 16),
                format!("{hex:<47}   {ascii}"),
            ));
        }
        if bytes.len() > DISPLAY_LIMIT * 16 {
            rows = rows.child(self.quiet("Showing the first 16,000 bytes"));
        }
        div().flex_1().min_h_0().child(rows)
    }

    fn json_tree(&self, value: &Value, cx: &mut Context<Self>) -> Div {
        let t = self.tones();
        let mut tree = JsonTree {
            tones: t,
            rows: Vec::new(),
            toggles: &self.tree_toggles,
            limited: false,
        };
        tree.visit(value, String::new(), String::new(), 0);
        let mut body = body_scroll("response-json-rows");
        for row in tree.rows {
            let JsonRow {
                key,
                path,
                depth,
                summary,
                open,
                color,
            } = row;
            let is_parent = open.is_some();
            let opened = open.unwrap_or(false);
            let path_to_toggle = path.clone();
            let mut line = div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .min_h(px(18.))
                .pl(px((depth.saturating_sub(1) * 14) as f32));
            if is_parent {
                line = line.child(
                    self.command(
                        format!("toggle-json-{path}"),
                        if opened { "▾" } else { "▸" },
                    )
                    .h(px(18.))
                    .w(px(17.))
                    .px_0()
                    .accessibility_label(format!(
                        "{} {key}",
                        if opened { "Collapse" } else { "Expand" }
                    ))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        if !app.tree_toggles.remove(&path_to_toggle) {
                            app.tree_toggles.insert(path_to_toggle.clone());
                        }
                        cx.notify();
                    })),
                );
            } else {
                line = line.child(div().w(px(17.)).flex_none());
            }
            if !key.is_empty() {
                let key = if is_parent { key } else { format!("{key}:") };
                line = line.child(div().text_color(t.muted).child(key));
            }
            line = line.child(
                Button::new(format!("pick-json-{path}"))
                    .ghost()
                    .h(px(18.))
                    .px_1()
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .text_color(color)
                            .child(summary),
                    )
                    .accessibility_label(format!("Use JSON value {path}"))
                    .on_click(cx.listener(move |app, _, window, cx| {
                        app.response_path
                            .update(cx, |field, cx| field.set_value(path.clone(), window, cx));
                    })),
            );
            body = body.child(line);
        }
        if tree.limited {
            body = body.child(self.quiet("Showing the first 1,000 visible nodes"));
        }
        div().flex_1().min_h_0().child(body)
    }

    fn response_insights(&self, response: &Response) -> Div {
        let t = self.tones();
        let mut list = div()
            .id("insights-list")
            .size_full()
            .overflow_y_scroll()
            .p_3()
            .flex()
            .flex_col()
            .gap_2();
        for (title, detail, value, color) in response_insights(t, response) {
            let card = div()
                .border_1()
                .border_color(color)
                .rounded_md()
                .bg(t.pane)
                .p_2()
                .flex()
                .items_start()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(section_label(t, title))
                        .child(self.quiet(detail)),
                )
                .when_some(value, |card, value| {
                    card.child(
                        div()
                            .flex_none()
                            .max_w(relative(0.45))
                            .font_family(MONO)
                            .text_size(px(10.))
                            .text_color(t.muted)
                            .bg(t.control)
                            .rounded_sm()
                            .px_1()
                            .child(value),
                    )
                });
            list = list.child(card);
        }
        div().size_full().child(list)
    }

    fn response_timings(&self, response: &Response) -> Div {
        let t = self.tones();
        let read_body = response.elapsed.saturating_sub(response.headers_elapsed);
        let ratio = if response.elapsed.is_zero() {
            1.0
        } else {
            response.headers_elapsed.as_secs_f32() / response.elapsed.as_secs_f32()
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .child(self.quiet(format!("This run {}", format_duration(response.elapsed))))
            .child(
                div()
                    .flex()
                    .h(px(14.))
                    .rounded_sm()
                    .overflow_hidden()
                    .bg(t.positive)
                    .child(div().h_full().w(relative(ratio)).bg(t.info)),
            )
            .child(response_row(
                t,
                "Response headers",
                format_duration(response.headers_elapsed),
            ))
            .child(response_row(t, "Body download", format_duration(read_body)))
    }

    fn response_tls(&self, response: &Response) -> Div {
        let t = self.tones();
        if !response.https {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .pt_8()
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child("No encryption"),
                )
                .child(self.quiet("Connection is plaintext — no TLS was negotiated"));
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
            .p_3()
            .flex()
            .flex_col()
            .gap_3()
            .child(details_card(t, "CONNECTION", rows));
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
            content = content.child(details_card(t, "CERTIFICATE", rows));
        } else {
            content = content.child(self.quiet("Peer certificate metadata unavailable"));
        }
        div().size_full().child(content)
    }
}

fn body_scroll(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .size_full()
        .overflow_scroll()
        .font_family(MONO)
        .text_size(px(11.))
        .line_height(px(18.))
}

fn code_row(t: Tones, number: String, line: String) -> Div {
    div()
        .flex()
        .flex_none()
        .min_h(px(18.))
        .gap_2()
        .pr_2()
        .child(
            div()
                .min_w(px(33.))
                .text_right()
                .flex_none()
                .text_color(t.faint)
                .child(number),
        )
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .text_color(t.ink)
                .child(line),
        )
}

fn response_row(t: Tones, label: impl Into<SharedString>, value: String) -> Div {
    div()
        .flex()
        .items_start()
        .gap_2()
        .py_1()
        .font_family(MONO)
        .text_size(px(10.))
        .border_b_1()
        .border_color(t.control)
        .child(
            div()
                .w(relative(0.36))
                .min_w_0()
                .flex_none()
                .truncate()
                .text_color(t.muted)
                .child(label.into()),
        )
        .child(div().flex_1().min_w_0().text_color(t.ink).child(value))
}

fn details_card(t: Tones, title: &'static str, rows: Vec<(&'static str, String)>) -> Div {
    div()
        .bg(t.pane)
        .rounded_md()
        .border_1()
        .border_color(t.border)
        .p_2()
        .child(section_label(t, title).pb_1())
        .children(
            rows.into_iter()
                .map(|(label, value)| response_row(t, label, value)),
        )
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

struct JsonTree<'a> {
    tones: Tones,
    rows: Vec<JsonRow>,
    toggles: &'a std::collections::BTreeSet<String>,
    limited: bool,
}

struct JsonRow {
    key: String,
    path: String,
    depth: usize,
    summary: String,
    open: Option<bool>,
    color: Hsla,
}

impl JsonTree<'_> {
    fn visit(&mut self, value: &Value, key: String, path: String, depth: usize) {
        let t = self.tones;
        if self.rows.len() >= DISPLAY_LIMIT {
            self.limited = true;
            return;
        }
        let is_parent = value.is_array() || value.is_object();
        let open = depth == 0 || ((depth < 2) ^ self.toggles.contains(&path));
        if depth != 0 || !is_parent {
            let (summary, color) = match value {
                Value::Object(map) => (format!("{{{}}}", map.len()), t.faint),
                Value::Array(values) => (format!("[{}]", values.len()), t.faint),
                Value::String(text) => {
                    let mut short: String = text.chars().take(240).collect();
                    if short.len() < text.len() {
                        short.push('…');
                    }
                    (Value::String(short).to_string(), t.positive)
                }
                Value::Number(_) => (value.to_string(), t.caution),
                Value::Bool(_) => (value.to_string(), t.info),
                Value::Null => ("null".into(), t.faint),
            };
            self.rows.push(JsonRow {
                key,
                path: path.clone(),
                depth,
                summary,
                open: is_parent.then_some(open),
                color,
            });
        }
        if !open {
            return;
        }
        match value {
            Value::Object(map) => {
                for (name, value) in map {
                    let token = name.replace('~', "~0").replace('/', "~1");
                    self.visit(value, name.clone(), format!("{path}/{token}"), depth + 1);
                    if self.limited {
                        break;
                    }
                }
            }
            Value::Array(values) => {
                for (index, value) in values.iter().enumerate() {
                    self.visit(
                        value,
                        index.to_string(),
                        format!("{path}/{index}"),
                        depth + 1,
                    );
                    if self.limited {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

fn response_insights(
    t: Tones,
    response: &Response,
) -> Vec<(&'static str, String, Option<String>, Hsla)> {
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
            t.border,
        ),
        (
            "HTTP protocol",
            format!("{:?}", response.version),
            None,
            t.border,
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
        t.border,
    ));
    if let Some(cert) = &response.certificate {
        cards.push((
            "Remote certificate",
            format!("{} | {}", cert.subject, cert.issuer),
            cert.names.first().cloned(),
            t.border,
        ));
        if let Some(days) = cert.days_remaining.filter(|days| *days <= 30) {
            cards.push((
                "Certificate expires soon",
                cert.valid_to.clone(),
                Some(format!("{days} d")),
                t.caution,
            ));
        }
    }
    if response.status.is_server_error() || response.status.is_client_error() {
        let (title, detail, color) = if response.status.is_server_error() {
            (
                "Server error",
                "The origin returned a 5xx response.",
                t.danger,
            )
        } else {
            (
                "Client error",
                "The origin returned a 4xx response.",
                t.caution,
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
            t.caution,
        ));
    }
    if let Some(delay) = header("retry-after") {
        cards.push((
            "Retry-After",
            "The server asked clients to wait before trying again.".into(),
            Some(delay),
            t.caution,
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
                t.caution
            } else {
                t.border
            };
            cards.push((title, name.into(), Some(value), color));
        }
    }
    if let Some(timing) = header("server-timing") {
        cards.push(("Server-Timing", timing, None, t.border));
    }
    if let Some(cache) = header("cache-control") {
        let directives = cache.to_ascii_lowercase();
        if directives.contains("no-store") || directives.contains("no-cache") {
            cards.push(("Cache-Control", cache, None, t.border));
        } else if directives.contains("max-age") || directives.contains("public") {
            cards.push(("Cacheable response", cache, None, t.positive));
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
            t.border,
        ));
    }
    if response.truncated {
        cards.push((
            "Capture limit reached",
            "Only the first 4 MiB of the response body were captured.".into(),
            None,
            t.caution,
        ));
    }
    cards
}

#[cfg(test)]
mod tests {
    use super::{JsonTree, Tones, Value};

    #[test]
    fn tree_keeps_entry_order_and_builds_unambiguous_paths() {
        let value: Value =
            serde_json::from_str(r#"{"z": 42, "a/b~c": [{"hello": true}]}"#).unwrap();
        let mut toggles = std::collections::BTreeSet::new();
        toggles.insert("/a~1b~0c/0".into());
        let mut tree = JsonTree {
            tones: Tones::plain(),
            rows: Vec::new(),
            toggles: &toggles,
            limited: false,
        };
        tree.visit(&value, String::new(), String::new(), 0);
        let keys: Vec<_> = tree.rows.iter().map(|node| node.key.as_str()).collect();
        assert_eq!(keys, ["z", "a/b~c", "0", "hello"]);
        let pointer = &tree.rows[3].path;
        assert_eq!(value.pointer(pointer), Some(&Value::Bool(true)));
    }
}
