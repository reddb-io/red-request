use super::{CloudAuthRealm, CloudDatabasePicker};
use crate::Appearance;
use crate::base::{ButtonStyle, SelectOption, Selection, TextRole};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, Window,
    div,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloudResourceMode {
    Database,
    ApiKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloudResourceAction {
    SignIn,
    Refresh,
    OpenDatabaseCreation,
    ReviewKey,
    Cancel,
    AcceptChargesAndCreateKey,
}

pub enum CloudResourceState<'a> {
    SignedOut,
    Loading,
    Error(&'a str),
    Ready {
        can_create: bool,
    },
    ConfirmKey {
        organization: &'a str,
        terms: &'a str,
    },
}

pub struct CloudResourcePicker {
    mode: CloudResourceMode,
    fields: CloudDatabasePicker,
    has_organization: bool,
}

impl CloudResourcePicker {
    pub fn new(
        a: &Appearance,
        auth_realm: CloudAuthRealm,
        mode: CloudResourceMode,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self {
            mode,
            fields: CloudDatabasePicker::new(a, auth_realm, window, cx),
            has_organization: false,
        }
    }
    pub fn auth_realm(&self) -> CloudAuthRealm {
        self.fields.auth_realm()
    }
    pub fn mode(&self) -> CloudResourceMode {
        self.mode
    }
    pub fn organization(&self) -> &Selection {
        self.fields.organization()
    }
    pub fn resource(&self) -> &Selection {
        self.fields.database()
    }
    pub fn set_organizations(
        &mut self,
        options: impl IntoIterator<Item = SelectOption>,
        selected: Option<&str>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.fields.set_organizations(options, selected, window, cx);
        self.has_organization = self.organization().value(cx).is_some();
    }
    pub fn set_resources(
        &mut self,
        options: impl IntoIterator<Item = SelectOption>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.has_organization = self.organization().value(cx).is_some();
        self.fields.set_databases(
            options.into_iter().filter(|_| self.has_organization),
            window,
            cx,
        );
    }
    pub fn render<
        I: Into<ElementId>,
        F: Fn(CloudResourceAction, &mut Window, &mut App) + 'static,
    >(
        &self,
        a: &Appearance,
        id: I,
        state: CloudResourceState<'_>,
        on_action: F,
    ) -> impl IntoElement + use<I, F> {
        use CloudResourceAction::*;
        let handler = Rc::new(on_action);
        let action = |id: &'static str, label: &'static str, event, style| {
            let handler = Rc::clone(&handler);
            a.button(id, label, style, None)
                .on_click(move |_, window, cx| handler(event, window, cx))
        };
        let mut panel = div()
            .id(id)
            .flex()
            .flex_col()
            .gap(a.spatial().layout_gap_sm());
        let keys = self.mode == CloudResourceMode::ApiKey;
        match state {
            CloudResourceState::SignedOut => panel.child(action(
                "sign-in",
                "Sign in with RedDB",
                SignIn,
                ButtonStyle::Primary,
            )),
            CloudResourceState::Loading => panel.child(a.text(TextRole::Body).child("Loading…")),
            CloudResourceState::Error(message) => panel
                .child(a.text(TextRole::Body).child(message.to_owned()))
                .child(action("retry", "Retry", Refresh, ButtonStyle::Outline)),
            CloudResourceState::ConfirmKey {
                organization,
                terms,
            } if keys && self.has_organization && !terms.is_empty() => panel
                .child(
                    a.text(TextRole::Body)
                        .child(format!("Create API key for {organization}?")),
                )
                .child(a.text(TextRole::Body).child(terms.to_owned()))
                .child(action("cancel", "Cancel", Cancel, ButtonStyle::Outline))
                .child(action(
                    "confirm-key",
                    "Accept charges and create",
                    AcceptChargesAndCreateKey,
                    ButtonStyle::Primary,
                )),
            CloudResourceState::ConfirmKey { .. } => {
                panel.child(a.text(TextRole::Body).child("Choose an organization."))
            }
            CloudResourceState::Ready { can_create } => {
                let message = (!self.has_organization).then_some("Choose an organization.");
                panel = panel
                    .child(self.fields.render_options(a, "choices", message, keys))
                    .child(action("refresh", "Refresh", Refresh, ButtonStyle::Outline));
                if can_create && self.has_organization {
                    if keys {
                        panel = panel.child(action(
                            "create-key",
                            "Create API key",
                            ReviewKey,
                            ButtonStyle::Outline,
                        ));
                    } else if self.auth_realm() == CloudAuthRealm::Clients {
                        panel = panel.child(action(
                            "create-database",
                            "Create database",
                            OpenDatabaseCreation,
                            ButtonStyle::Outline,
                        ));
                    }
                }
                panel
            }
        }
    }
}
