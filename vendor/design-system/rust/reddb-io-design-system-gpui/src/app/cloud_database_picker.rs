//! A searchable Cloud inventory. The host supplies only the signed-in account's options.
use crate::Appearance;
use crate::base::{Combobox, SelectOption, Selection, TextRole};
use gpui_kit::{App, ElementId, IntoElement, ParentElement as _, Styled as _, Window, div};

/// The application chooses the identity namespace before sign-in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloudAuthRealm {
    Clients,
    Staff,
}

impl CloudAuthRealm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clients => "clients",
            Self::Staff => "reddb.io",
        }
    }
}

/// Keep one picker per view. Subscribe to both selections and refresh the
/// database list on every organization change, including while loading.
pub struct CloudDatabasePicker {
    auth_realm: CloudAuthRealm,
    organization: Combobox,
    database: Combobox,
    count: usize,
}

impl CloudDatabasePicker {
    /// Creates empty, persistent controls for the current account.
    pub fn new(
        appearance: &Appearance,
        auth_realm: CloudAuthRealm,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self {
            auth_realm,
            organization: Combobox::new(appearance, [], window, cx),
            database: Combobox::new(appearance, [], window, cx),
            count: 0,
        }
    }

    /// A change of realm requires a fresh picker and subscriptions.
    pub fn auth_realm(&self) -> CloudAuthRealm {
        self.auth_realm
    }

    /// Subscribe with `on_change` and keep the subscription in the view.
    pub fn organization(&self) -> &Selection {
        self.organization.selection()
    }

    /// Subscribe with `on_change` or read the selected database ID.
    pub fn database(&self) -> &Selection {
        self.database.selection()
    }

    /// Replacing the signed-in account always clears its previous inventory.
    pub fn set_organizations(
        &mut self,
        options: impl IntoIterator<Item = SelectOption>,
        selected: Option<&str>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.set_databases([], window, cx);
        self.organization().set_options(options, window, cx);
        self.organization().set_value(selected, window, cx);
    }

    /// Replace the current organization's results. Use descriptions for region
    /// and readiness. Identical database IDs across organizations are distinct.
    pub fn set_databases(
        &mut self,
        options: impl IntoIterator<Item = SelectOption>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let options: Vec<_> = options.into_iter().collect();
        self.count = options.len();
        self.database().set_value(None, window, cx);
        self.database().set_options(options, window, cx);
    }

    /// Render under a unique parent ID. Supply a status during loading or on failure.
    pub fn render<I: Into<ElementId>>(
        &self,
        a: &Appearance,
        id: I,
        status: Option<&str>,
    ) -> impl IntoElement + use<I> {
        self.render_options(a, id, status, false)
    }

    pub(super) fn render_options<I: Into<ElementId>>(
        &self,
        a: &Appearance,
        id: I,
        status: Option<&str>,
        keys: bool,
    ) -> impl IntoElement + use<I> {
        use gpui_kit::InteractiveElement as _;
        let panel = div()
            .id(id)
            .flex()
            .flex_col()
            .gap(a.spatial().layout_gap_sm())
            .child(
                self.organization
                    .render(
                        a,
                        "organization",
                        match self.auth_realm {
                            CloudAuthRealm::Clients => "Organization",
                            CloudAuthRealm::Staff => "Staff organization",
                        },
                    )
                    .clearable(false),
            );
        if let Some(message) = status {
            panel.child(a.text(TextRole::Body).child(message.to_owned()))
        } else if self.count == 0 {
            panel.child(a.text(TextRole::Body).child(if keys {
                "No API keys in this organization."
            } else {
                "No databases here. Choose another organization."
            }))
        } else {
            panel.child(
                self.database
                    .render(
                        a,
                        if keys { "api-key" } else { "database" },
                        format!(
                            "{} ({})",
                            if keys { "API key" } else { "Database" },
                            self.count
                        ),
                    )
                    .placeholder(if keys {
                        "Search by name or owner"
                    } else {
                        "Search by name or region"
                    })
                    .clearable(true),
            )
        }
    }
}
