//! The transient-notification queue, as the web's `createToastQueue`: a few toasts show at once
//! and the rest wait in order, each leaves by itself unless a person must act on it, and the
//! clocks stop while a person reads.
use super::Tone;
use gpui_kit::{App, Context, SharedString, Task, Window};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

pub(super) type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a caller pushes to a [`ToastQueue`].
#[derive(Clone)]
pub struct Toast {
    id: Option<SharedString>,
    pub(super) tone: Tone,
    pub(super) title: SharedString,
    pub(super) description: Option<SharedString>,
    pub(super) action: Option<(SharedString, Act)>,
    /// How long it stays, once a caller says: `None` inside keeps it until it is dismissed.
    stays: Option<Option<Duration>>,
}

impl Toast {
    /// `title` is what the toast announces.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { id: None, tone: Tone::Neutral, title: title.into(), description: None, action: None, stays: None }
    }

    /// A stable identity: pushing it again replaces the toast in its place.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A follow-up, which dismisses the toast once taken. A toast with one stays until it is
    /// handled, unless [`Self::duration`] says otherwise.
    pub fn action(mut self, label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(act)));
        self
    }

    /// How long it shows before it leaves by itself.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.stays = Some(Some(duration));
        self
    }

    /// Keeps it until it is dismissed, as a `null` duration on the web.
    pub fn until_dismissed(mut self) -> Self {
        self.stays = Some(None);
        self
    }
}

struct Queued {
    id: SharedString,
    toast: Toast,
    /// The time a toast that leaves by itself had when its clock last started.
    left: Option<Duration>,
    clock: Option<(Instant, Task<()>)>,
}

/// The toasts a [`super::Toaster`] shows. Keep one per window in an `Entity` and push to it from
/// anywhere: `queue.update(cx, |queue, cx| queue.push(Toast::new("Saved"), cx))`.
pub struct ToastQueue {
    max: usize,
    stays: Duration,
    pushed: usize,
    paused: bool,
    toasts: Vec<Queued>,
}

impl Default for ToastQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastQueue {
    /// Three toasts at once, six seconds each.
    pub fn new() -> Self {
        Self { max: 3, stays: Duration::from_secs(6), pushed: 0, paused: false, toasts: Vec::new() }
    }

    /// Toasts shown at once, at least one.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    /// How long a toast without an action shows.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.stays = duration;
        self
    }

    /// Queues a toast and returns its id. One pushed again with the same id takes its place,
    /// with its whole time ahead.
    pub fn push(&mut self, toast: Toast, cx: &mut Context<Self>) -> SharedString {
        let id = match &toast.id {
            Some(id) => id.clone(),
            None => {
                self.pushed += 1;
                SharedString::from(format!("toast-{}", self.pushed))
            }
        };
        let left = match toast.stays {
            Some(stays) => stays,
            None if toast.action.is_some() => None,
            None => Some(self.stays),
        };
        let queued = Queued { id: id.clone(), toast, left, clock: None };
        match self.toasts.iter().position(|held| held.id == id) {
            Some(at) => self.toasts[at] = queued,
            None => self.toasts.push(queued),
        }
        self.wind(cx);
        cx.notify();
        id
    }

    /// Removes a toast, shown or waiting.
    pub fn dismiss(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(at) = self.toasts.iter().position(|held| &*held.id == id) else {
            return;
        };
        self.toasts.remove(at);
        self.wind(cx);
        cx.notify();
    }

    /// Removes every toast.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.toasts.is_empty() {
            self.toasts.clear();
            cx.notify();
        }
    }

    /// Stops every clock and keeps the time each toast had left.
    pub fn pause(&mut self, cx: &mut Context<Self>) {
        if self.paused {
            return;
        }
        self.paused = true;
        let now = cx.background_executor().now();
        for held in &mut self.toasts {
            if let (Some(left), Some((since, _))) = (held.left, held.clock.take()) {
                held.left = Some(left.saturating_sub(now.duration_since(since)));
            }
        }
    }

    /// Starts the clocks again, each with the time it had left.
    pub fn resume(&mut self, cx: &mut Context<Self>) {
        if self.paused {
            self.paused = false;
            self.wind(cx);
        }
    }

    /// The toasts shown now, oldest first.
    pub(super) fn shown(&self) -> Vec<(SharedString, Toast)> {
        self.toasts.iter().take(self.max).map(|held| (held.id.clone(), held.toast.clone())).collect()
    }

    /// Starts the clock of every toast shown that has none.
    fn wind(&mut self, cx: &mut Context<Self>) {
        if self.paused {
            return;
        }
        let now = cx.background_executor().now();
        for held in self.toasts.iter_mut().take(self.max) {
            let (Some(left), None) = (held.left, &held.clock) else {
                continue;
            };
            let id = held.id.clone();
            let task = cx.spawn(async move |queue, cx| {
                cx.background_executor().timer(left).await;
                queue.update(cx, |queue, cx| queue.dismiss(&id, cx)).ok();
            });
            held.clock = Some((now, task));
        }
    }
}
