use red_request_native::cloud::{Database, Organization};
use reddb_design_system_gpui::{
    Appearance,
    app::{
        CloudAuthRealm, CloudResourceAction, CloudResourceMode, CloudResourcePicker,
        CloudResourceState,
    },
    base::SelectOption,
    gpui::*,
};

pub enum PickerEvent {
    Load,
    Create(url::Url),
    Selected(Database),
}

pub enum PickerState {
    SignedOut,
    Loading,
    Error(String),
    Ready(Vec<Organization>),
}

pub struct CloudPicker {
    skin: Appearance,
    picker: CloudResourcePicker,
    state: PickerState,
    _changes: [Subscription; 2],
}

impl EventEmitter<PickerEvent> for CloudPicker {}

impl CloudPicker {
    pub fn new(skin: &Appearance, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let picker = CloudResourcePicker::new(
            skin,
            CloudAuthRealm::Clients,
            CloudResourceMode::Database,
            window,
            cx,
        );
        let changes = [
            picker
                .organization()
                .on_change(window, cx, |view: &mut Self, _, window, cx| {
                    view.show_databases(window, cx);
                }),
            picker
                .resource()
                .on_change(window, cx, |view: &mut Self, id, _, cx| {
                    let Some(id) = id else { return };
                    if view.picker.resource().value(cx) != Some(id) {
                        return;
                    }
                    if let Some(db) = view
                        .organization(cx)
                        .and_then(|org| org.databases.iter().find(|db| db.id == id.as_ref()))
                    {
                        cx.emit(PickerEvent::Selected(db.clone()));
                    }
                }),
        ];
        Self {
            skin: skin.clone(),
            picker,
            state: PickerState::SignedOut,
            _changes: changes,
        }
    }

    fn organization(&self, cx: &App) -> Option<&Organization> {
        let PickerState::Ready(orgs) = &self.state else {
            return None;
        };
        let id = self.picker.organization().value(cx)?;
        orgs.iter().find(|org| org.id == id.as_ref())
    }

    fn show_databases(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options: Vec<_> = self
            .organization(cx)
            .into_iter()
            .flat_map(|org| &org.databases)
            .map(|db| {
                let option = SelectOption::new(db.id.clone(), db.name.clone());
                match &db.region {
                    Some(region) => option.description(region.clone()),
                    None => option,
                }
            })
            .collect();
        self.picker.set_resources(options, window, cx);
        cx.notify();
    }

    pub fn set_state(&mut self, state: PickerState, window: &mut Window, cx: &mut Context<Self>) {
        self.state = state;
        match &self.state {
            PickerState::Ready(orgs) => {
                let previous = self.picker.organization().value(cx).cloned();
                let selected = previous
                    .as_deref()
                    .filter(|id| orgs.iter().any(|org| org.id == *id))
                    .or_else(|| orgs.first().map(|org| org.id.as_str()));
                self.picker.set_organizations(
                    orgs.iter()
                        .map(|org| SelectOption::new(org.id.clone(), org.name.clone())),
                    selected,
                    window,
                    cx,
                );
                self.show_databases(window, cx);
            }
            PickerState::SignedOut => self.picker.set_organizations([], None, window, cx),
            PickerState::Loading | PickerState::Error(_) => {
                self.picker.set_resources([], window, cx)
            }
        }
        cx.notify();
    }

    pub fn clear_selection(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.picker.resource().set_value(None, window, cx);
        cx.notify();
    }
}

impl Render for CloudPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = match &self.state {
            PickerState::SignedOut => CloudResourceState::SignedOut,
            PickerState::Loading => CloudResourceState::Loading,
            PickerState::Error(message) => CloudResourceState::Error(message),
            PickerState::Ready(orgs) if orgs.is_empty() => CloudResourceState::Error(
                "No organizations available. You need owner or administrator access to sync.",
            ),
            PickerState::Ready(_) => CloudResourceState::Ready { can_create: true },
        };
        let owner = cx.weak_entity();
        self.picker
            .render(&self.skin, "cloud-picker", state, move |action, _, cx| {
                let _ = owner.update(cx, |view, cx| match action {
                    CloudResourceAction::SignIn | CloudResourceAction::Refresh => {
                        cx.emit(PickerEvent::Load)
                    }
                    CloudResourceAction::OpenDatabaseCreation => {
                        if let Some(url) =
                            view.organization(cx).and_then(Organization::creation_url)
                        {
                            cx.emit(PickerEvent::Create(url));
                        }
                    }
                    CloudResourceAction::ReviewKey
                    | CloudResourceAction::AcceptChargesAndCreateKey
                    | CloudResourceAction::Cancel => {}
                });
            })
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod tests {
    use super::{CloudPicker, PickerEvent, PickerState};
    use red_request_native::cloud::Organization;
    use reddb_design_system_gpui::{
        Appearance, Assets, Density, MotionLevel, Scheme,
        gpui::{
            self, AppContext, Bounds, HeadlessAppContext, WindowBounds, WindowOptions, point, px,
            size, test::TestWindowExt as _,
        },
    };
    use serde_json::json;
    use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

    fn inventory() -> PickerState {
        let org = |id: &str| {
            serde_json::from_value::<Organization>(json!({
                "id": id, "name": id, "role": "owner"
            }))
            .unwrap()
        };
        let mut first = org("Studio");
        first.databases = (1..=28)
            .map(|i| {
                serde_json::from_value(json!({
                    "id": format!("db-{i}"), "name": format!("Inventory {i}"), "org_id": "Studio",
                    "region": if i == 28 { "Paris" } else { "Berlin" },
                    "status": "ready", "public_hostname_ready": true
                }))
                .unwrap()
            })
            .collect();
        PickerState::Ready(vec![first, org("Empty")])
    }

    #[test]
    fn sign_in_retry_search_and_reset() {
        let text = gpui::platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(Assets));
        let events = Rc::new(RefCell::new(Vec::new()));
        let (handle, view) = app.update(|cx| {
            let skin = Appearance::initialize(cx, Scheme::Dark)
                .region(Some(Density::Tiny))
                .with_motion(MotionLevel::Calm);
            let (handle, view) = gpui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(460.), px(580.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| CloudPicker::new(&skin, window, cx)),
            )
            .unwrap();
            let log = events.clone();
            cx.subscribe(&view, move |_, event: &PickerEvent, _| {
                log.borrow_mut().push(match event {
                    PickerEvent::Load => "load".to_owned(),
                    PickerEvent::Create(url) => url.to_string(),
                    PickerEvent::Selected(db) => db.id.clone(),
                });
            })
            .detach();
            (handle, view)
        });
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("sign-in", cx);
            view.update(cx, |v, cx| v.set_state(PickerState::Loading, window, cx));
            window.render_frame(cx);
            assert!(window.try_find("sign-in").is_none());
            view.update(cx, |v, cx| {
                v.set_state(PickerState::Error("Offline".into()), window, cx)
            });
            window.render_frame(cx);
            window.click("retry", cx);
            view.update(cx, |v, cx| v.set_state(inventory(), window, cx));
            window.render_frame(cx);
            assert!(window.try_find("create-key").is_none());
            assert!(window.try_find("create-database").is_some());
            window.within("database").click("input", cx);
            window.render_frame(cx);
            window.input("Paris", cx);
        })
        .unwrap();
        app.advance_clock(Duration::from_secs(1));
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.within("database").try_find("db-28").is_some());
            assert!(window.within("database").try_find("db-1").is_none());
            window.press("down", cx);
            window.press("enter", cx);
        })
        .unwrap();
        app.run_until_parked();
        assert_eq!(&*events.borrow(), &["load", "load", "db-28"]);
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.within("organization").click("input", cx);
            window.render_frame(cx);
            window.within("organization").click("Empty", cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).organization(cx).unwrap().id, "Empty");
            assert!(view.read(cx).picker.resource().value(cx).is_none());
            assert!(window.try_find("create-database").is_some());
            window.click("create-database", cx);
            window.click("refresh", cx);
            view.update(cx, |v, cx| {
                v.set_state(PickerState::Loading, window, cx);
                v.set_state(inventory(), window, cx);
                assert_eq!(v.organization(cx).unwrap().id, "Empty");
                v.set_state(PickerState::SignedOut, window, cx);
                assert!(v.picker.organization().value(cx).is_none());
            });
            window.render_frame(cx);
            assert!(window.try_find("sign-in").is_some());
            assert!(window.try_find("create-database").is_none());
        })
        .unwrap();
        assert_eq!(
            &*events.borrow(),
            &[
                "load",
                "load",
                "db-28",
                "https://app.reddb.io/orgs/Empty/databases/new",
                "load"
            ]
        );
    }
}
