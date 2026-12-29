use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use anyhow::Result;
use red_request_native::http::Response;

const MAX_ENTRIES: usize = 400;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    App,
    Reddb,
}

impl Source {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::App => "App",
            Self::Reddb => "RedDB",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    Info,
    Warn,
    Error,
}

pub(crate) struct Event {
    pub(crate) source: Source,
    pub(crate) level: Level,
    pub(crate) action: String,
    pub(crate) detail: String,
    pub(crate) metrics: String,
}

impl Event {
    pub(crate) fn operation(
        source: Source,
        action: &'static str,
        detail: &'static str,
        elapsed: Duration,
        ok: bool,
    ) -> Self {
        Self {
            source,
            level: if ok { Level::Info } else { Level::Error },
            action: action.into(),
            detail: format!("{detail}\n{}", if ok { "Completed" } else { "Failed" }),
            metrics: time_label(elapsed),
        }
    }

    pub(crate) fn http(method: &str, result: &Result<Response>, elapsed: Duration) -> Self {
        // Arbitrary custom methods are user input. They do not belong in copied logs.
        let method = match method {
            "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS" | "TRACE"
            | "CONNECT" => method,
            _ => "Custom method",
        };
        let (level, detail, metrics) = match result {
            Ok(response) => {
                let level = if response.status.is_server_error() {
                    Level::Error
                } else if response.status.is_client_error() {
                    Level::Warn
                } else {
                    Level::Info
                };
                (
                    level,
                    format!(
                        "Method: {method}\nStatus: {}\nProtocol: {:?}\nHeaders received: {}\nBody received: {} B\nResponse headers: {}\nTotal send: {}",
                        response.status,
                        response.version,
                        response.headers.len(),
                        response.body.len(),
                        time_label(response.headers_elapsed),
                        time_label(elapsed),
                    ),
                    format!(
                        "{} · {} · {} B",
                        response.status.as_u16(),
                        time_label(elapsed),
                        response.body.len()
                    ),
                )
            }
            Err(error) => {
                let kind = match error.downcast_ref::<reqwest::Error>() {
                    Some(reason) if reason.is_timeout() => "Timed out",
                    Some(reason) if reason.is_connect() => "Connection failed",
                    _ => "Request failed",
                };
                (
                    Level::Error,
                    format!("Method: {method}\n{kind}"),
                    time_label(elapsed),
                )
            }
        };
        Self {
            source: Source::App,
            level,
            action: format!("HTTP {method}"),
            detail,
            metrics,
        }
    }
}

pub(crate) struct Entry {
    pub(crate) id: usize,
    pub(crate) time: String,
    pub(crate) event: Event,
}

pub(crate) struct DeveloperConsole {
    pub(crate) entries: VecDeque<Entry>,
    pub(crate) filter: Option<Source>,
    pub(crate) selected: Option<usize>,
    pub(crate) open: bool,
    sequence: usize,
    started: Instant,
}

impl Default for DeveloperConsole {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            filter: None,
            selected: None,
            open: false,
            sequence: 0,
            started: Instant::now(),
        }
    }
}

impl DeveloperConsole {
    pub(crate) fn push(&mut self, event: Event) {
        let elapsed = self.started.elapsed().as_secs();
        self.entries.push_front(Entry {
            id: self.sequence,
            time: format!("{:02}:{:02}", elapsed / 60, elapsed % 60),
            event,
        });
        self.sequence += 1;
        if self.entries.len() > MAX_ENTRIES
            && self
                .entries
                .pop_back()
                .is_some_and(|entry| self.selected == Some(entry.id))
        {
            self.selected = None;
        }
    }

    pub(crate) fn visible(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|entry| {
            self.filter
                .is_none_or(|source| source == entry.event.source)
        })
    }

    pub(crate) fn selected_entry(&self) -> Option<&Entry> {
        self.visible().find(|entry| self.selected == Some(entry.id))
    }

    pub(crate) fn set_filter(&mut self, filter: Option<Source>) {
        self.filter = filter;
        if self.selected_entry().is_none() {
            self.selected = None;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.selected = None;
    }
}

fn time_label(elapsed: Duration) -> String {
    format!("{:.1} ms", elapsed.as_secs_f64() * 1_000.)
}

#[cfg(test)]
mod tests {
    use super::{DeveloperConsole, Event, MAX_ENTRIES, Source};
    use std::time::Duration;

    #[test]
    fn logs_are_bounded_and_filtering_clears_hidden_selection() {
        let mut console = DeveloperConsole::default();
        for _ in 0..=MAX_ENTRIES {
            console.push(Event::operation(
                Source::App,
                "App event",
                "Test",
                Duration::ZERO,
                true,
            ));
        }
        assert_eq!(console.entries.len(), MAX_ENTRIES);
        assert_eq!(console.entries.back().unwrap().id, 1);
        console.selected = console.entries.front().map(|entry| entry.id);
        console.set_filter(Some(Source::Reddb));
        assert_eq!(console.visible().count(), 0);
        assert!(console.selected.is_none());
        console.clear();
        assert!(console.entries.is_empty());
    }

    #[test]
    fn http_failure_log_excludes_custom_method_and_raw_error() {
        let result = Err(anyhow::anyhow!(
            "https://user:password@example.test/?token=private"
        ));
        let entry = Event::http("private-custom-method", &result, Duration::ZERO);
        assert_eq!(entry.action, "HTTP Custom method");
        assert_eq!(entry.detail, "Method: Custom method\nRequest failed");
    }
}
