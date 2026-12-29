//! What a navigation surface has to tell beside a name: notifications waiting there, and its
//! health, as the web's `NavigationMarkers`.
use crate::base::Tone;
use gpui_kit::SharedString;

/// A count, or a word.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Notice {
    Count(usize),
    Word(SharedString),
}

#[derive(Clone, Debug)]
pub(super) struct Markers {
    notice: Option<Notice>,
    /// The whole notice in words, where the application writes it.
    pub label: Option<SharedString>,
    pub tone: Tone,
    pub status: Option<(SharedString, Tone)>,
}

impl Default for Markers {
    fn default() -> Self {
        Self { notice: None, label: None, tone: Tone::Neutral, status: None }
    }
}

impl Markers {
    pub fn count(&mut self, count: usize) {
        self.notice = Some(Notice::Count(count));
    }

    pub fn word(&mut self, word: SharedString) {
        self.notice = Some(Notice::Word(word));
    }

    /// The number that waits, where it is one.
    pub fn counted(&self) -> Option<usize> {
        match self.notice {
            Some(Notice::Count(count)) => Some(count),
            _ => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.notice.is_none() && self.status.is_none()
    }

    /// The badge's own text. Above 99 a count reads "99+".
    pub fn shown(&self) -> Option<SharedString> {
        Some(match self.notice.as_ref()? {
            Notice::Count(count) if *count > 99 => "99+".into(),
            Notice::Count(count) => count.to_string().into(),
            Notice::Word(word) => word.clone(),
        })
    }

    /// The whole notice, with the exact number.
    pub fn said(&self) -> Option<SharedString> {
        let notice = self.notice.as_ref()?;
        Some(self.label.clone().unwrap_or_else(|| {
            match notice {
                Notice::Count(count) => format!("{count} notifications"),
                Notice::Word(word) => format!("{word} notifications"),
            }
            .into()
        }))
    }

    /// `name` with its notice and its status, as one announcement.
    pub fn announced(&self, name: &SharedString) -> SharedString {
        let notice = self.shown().zip(self.said()).map(|(shown, said)| {
            if said.contains(shown.as_ref()) { said } else { format!("{shown} ({said})").into() }
        });
        let status = self.status.as_ref().map(|(label, _)| label.clone());
        [Some(name.clone()), notice, status].into_iter().flatten().collect::<Vec<_>>().join(", ").into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_announced_with_its_notice_and_then_its_status() {
        let said = |set: &dyn Fn(&mut Markers)| {
            let mut markers = Markers::default();
            set(&mut markers);
            markers.announced(&"Inbox".into())
        };
        assert_eq!(said(&|_| ()), "Inbox");
        assert_eq!(said(&|markers| markers.count(3)), "Inbox, 3 notifications");
        // What the badge cannot show whole, the announcement says.
        assert_eq!(said(&|markers| markers.count(120)), "Inbox, 99+ (120 notifications)");
        let labelled = |markers: &mut Markers| {
            markers.count(91);
            markers.label = Some("91 unread".into());
        };
        assert_eq!(said(&labelled), "Inbox, 91 unread");
        let both = |markers: &mut Markers| {
            markers.word("New".into());
            markers.status = Some(("Online".into(), Tone::Success));
        };
        assert_eq!(said(&both), "Inbox, New notifications, Online");
    }
}
