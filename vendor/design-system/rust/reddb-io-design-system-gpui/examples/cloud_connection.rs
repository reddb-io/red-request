//! Offline Cloud component preview. The browser stories run the same example traces.
use reddb_design_system_gpui::{
    app::{CloudAuthRealm, CloudDatabasePicker},
    base::{Appearance, ButtonStyle, Scheme, SelectOption, TextRole},
    gpui::{
        AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
        Subscription, Window, WindowOptions, component::Disableable as _, open_window,
    },
    run,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Account {
    id: String,
    name: String,
    email: String,
    organizations: Vec<String>,
}

#[derive(Deserialize)]
struct Organization {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct Database {
    id: String,
    org: String,
    name: String,
    region: String,
    writable: bool,
}

impl Database {
    fn access(&self) -> &'static str {
        if self.writable {
            "Read and write"
        } else {
            "Read only"
        }
    }
}

#[derive(Deserialize)]
struct Fixture {
    accounts: Vec<Account>,
    organizations: Vec<Organization>,
    databases: Vec<Database>,
    #[cfg(test)]
    cases: Vec<Case>,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("fixtures/cloud-connection.json")).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Screen {
    Login,
    Accounts,
    Account,
    Picker,
    Review,
    Connected,
    Failed,
}

#[derive(Clone, Copy)]
struct Model<'a> {
    screen: Screen,
    user: Option<&'a Account>,
    org: Option<&'a Organization>,
    db: Option<&'a Database>,
}

impl<'a> Model<'a> {
    fn new() -> Self {
        Self {
            screen: Screen::Login,
            user: None,
            org: None,
            db: None,
        }
    }

    fn start(data: &'a Fixture, initial: &str) -> Self {
        let mut model = Self::new();
        if initial == "login" {
            return model;
        }
        model.send(data, "login");
        if initial == "accounts" {
            return model;
        }
        model.send(data, "user:maya");
        match initial {
            "account" => model.screen = Screen::Account,
            "picker" => {}
            "empty" => model.send(data, "org:empty"),
            "review" | "connected" | "failed" => {
                model.send(data, "db:01");
                model.send(data, "review");
                match initial {
                    "failed" => model.screen = Screen::Failed,
                    "connected" => model.send(data, "connect"),
                    _ => {}
                }
            }
            _ => panic!("unknown Cloud example: {initial}"),
        }
        model
    }

    fn organizations(&self, data: &'a Fixture) -> impl Iterator<Item = &'a Organization> {
        data.organizations
            .iter()
            .filter(|o| self.user.is_some_and(|u| u.organizations.contains(&o.id)))
    }

    fn databases(&self, data: &'a Fixture) -> impl Iterator<Item = &'a Database> {
        data.databases
            .iter()
            .filter(|d| self.org.is_some_and(|o| o.id == d.org))
    }

    fn send(&mut self, data: &'a Fixture, action: &str) {
        use Screen::*;
        match (self.screen, action) {
            (Login, "login") | (_, "switch") if self.user.is_some() || action == "login" => {
                *self = Self {
                    screen: Accounts,
                    ..Self::new()
                }
            }
            (Accounts, "cancel") | (_, "logout") => *self = Self::new(),
            (Accounts, value) => {
                if let Some(user) = data
                    .accounts
                    .iter()
                    .find(|a| Some(a.id.as_str()) == value.strip_prefix("user:"))
                {
                    self.user = Some(user);
                    self.org = data
                        .organizations
                        .iter()
                        .find(|o| user.organizations.first() == Some(&o.id));
                    self.screen = Picker;
                }
            }
            (Picker, "review") if self.db.is_some() => self.screen = Review,
            (Picker, "db:") => self.db = None,
            (Picker, value) => {
                let org = self
                    .organizations(data)
                    .find(|o| Some(o.id.as_str()) == value.strip_prefix("org:"));
                let db = self
                    .databases(data)
                    .find(|d| d.writable && Some(d.id.as_str()) == value.strip_prefix("db:"));
                if let Some(org) = org {
                    if self.org.is_none_or(|old| old.id != org.id) {
                        self.org = Some(org);
                        self.db = None;
                    }
                } else if db.is_some() {
                    self.db = db;
                }
            }
            (Review | Failed, "cancel") | (Account | Connected, "change") => {
                self.screen = Picker;
                self.db = None;
            }
            (Failed, "retry") if self.db.is_some() => self.screen = Review,
            (Review, "connect") if self.db.is_some() => self.screen = Connected,
            _ => {}
        }
    }
}

struct CloudConnection {
    appearance: Appearance,
    data: &'static Fixture,
    model: Model<'static>,
    picker: CloudDatabasePicker,
    _subscriptions: [Subscription; 2],
}

impl CloudConnection {
    fn new(
        appearance: Appearance,
        initial: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        static DATA: std::sync::OnceLock<Fixture> = std::sync::OnceLock::new();
        let picker = CloudDatabasePicker::new(&appearance, CloudAuthRealm::Clients, window, cx);
        let subscriptions = [
            picker
                .organization()
                .on_change(window, cx, |view: &mut Self, value, window, cx| {
                    if let Some(id) = value {
                        view.send(&format!("org:{id}"), window, cx);
                    }
                }),
            picker
                .database()
                .on_change(window, cx, |view: &mut Self, value, window, cx| {
                    view.send(
                        &format!("db:{}", value.map_or("", |id| id.as_ref())),
                        window,
                        cx,
                    );
                }),
        ];
        let mut view = Self {
            appearance,
            data: DATA.get_or_init(fixture),
            model: Model::new(),
            picker,
            _subscriptions: subscriptions,
        };
        let start = Model::start(view.data, initial);
        view.sync(start, window, cx);
        view
    }

    fn send(&mut self, action: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut next = self.model;
        next.send(self.data, action);
        self.sync(next, window, cx);
    }

    fn sync(&mut self, model: Model<'static>, window: &mut Window, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.model, model);
        if model.user.map(|u| &u.id) != old.user.map(|u| &u.id) {
            self.picker.set_organizations(
                model
                    .organizations(self.data)
                    .map(|o| SelectOption::new(o.id.clone(), o.name.clone())),
                model.org.map(|o| o.id.as_str()),
                window,
                cx,
            );
        }
        if model.org.map(|o| &o.id) != old.org.map(|o| &o.id)
            || model.user.map(|u| &u.id) != old.user.map(|u| &u.id)
        {
            self.picker.set_databases(
                model.databases(self.data).map(|d| {
                    SelectOption::new(d.id.clone(), d.name.clone())
                        .description(format!("{} · {}", d.region, d.access()))
                        .disabled(!d.writable)
                }),
                window,
                cx,
            );
        }
        if model.db.map(|d| &d.id) != old.db.map(|d| &d.id) {
            self.picker
                .database()
                .set_value(model.db.map(|d| d.id.as_str()), window, cx);
        }
        cx.notify();
    }

    fn action(
        &self,
        id: String,
        label: &str,
        primary: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        self.appearance
            .button(
                SharedString::from(id.clone()),
                label.to_owned(),
                if primary {
                    ButtonStyle::Primary
                } else {
                    ButtonStyle::Outline
                },
                None,
            )
            .disabled(id == "review" && self.model.db.is_none())
            .on_click(cx.listener(move |view, _, window, cx| view.send(&id, window, cx)))
    }
}

impl Render for CloudConnection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use Screen::*;
        let a = &self.appearance;
        let m = self.model;
        let mut panel = a
            .canvas()
            .size_full()
            .flex()
            .flex_col()
            .p(a.spatial().layout_gap_md())
            .gap(a.spatial().layout_gap_sm())
            .child(a.brand_mark())
            .child(a.text(TextRole::Caption).child("RedDB Cloud · Simulation"));
        let button = |id: &str, label: &str, primary: bool, cx: &mut Context<Self>| {
            self.action(id.into(), label, primary, cx)
        };
        panel = match m.screen {
            Login => panel
                .child(a.text(TextRole::Heading).child("Connect to RedDB Cloud"))
                .child(button("login", "Sign in with RedDB", true, cx)),
            Accounts => {
                for account in &self.data.accounts {
                    panel = panel.child(self.action(
                        format!("user:{}", account.id),
                        &account.name,
                        false,
                        cx,
                    ));
                }
                panel.child(button("cancel", "Cancel", false, cx))
            }
            Account => panel.child(button("change", "Choose a database", true, cx)),
            Picker => {
                panel = panel
                    .child(a.text(TextRole::Heading).child("Choose a database"))
                    .child(
                        a.text(TextRole::Body)
                            .child("Red Request needs read and write access to save requests."),
                    )
                    .child(self.picker.render(a, "cloud-databases", None));
                panel.child(button("review", "Review access", true, cx))
            }
            Review | Connected | Failed => {
                let db = m.db.unwrap();
                let (title, action, label) = match m.screen {
                    Review => ("Review access", "connect", "Connect"),
                    Failed => ("Connection interrupted", "retry", "Try again"),
                    _ => ("Database connected", "change", "Disconnect"),
                };
                panel = panel
                    .child(a.text(TextRole::Heading).child(title))
                    .child(a.text(TextRole::Body).child(format!(
                        "Red Request · {} · {} · {} · {}",
                        m.org.unwrap().name,
                        db.name,
                        db.region,
                        db.access()
                    )))
                    .child(button(action, label, m.screen != Connected, cx));
                if m.screen != Connected {
                    panel = panel.child(button("cancel", "Cancel", false, cx));
                }
                panel
            }
        };
        if let Some(user) = m.user {
            panel = panel
                .child(
                    a.text(TextRole::Label)
                        .child(format!("{} · {}", user.name, user.email)),
                )
                .child(button("switch", "Switch account", false, cx))
                .child(button("logout", "Sign out", false, cx));
        }
        panel
    }
}

fn main() {
    let initial = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "login".to_owned());
    run(Scheme::Light, move |cx, appearance| {
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| CloudConnection::new(appearance, &initial, window, cx))
        })
        .expect("open the Cloud connection preview");
        cx.activate(true);
    });
}

#[cfg(test)]
#[derive(Deserialize)]
struct Case {
    from: String,
    actions: Vec<String>,
    expect: [String; 4],
}

#[test]
fn shared_cloud_scenarios() {
    let data = fixture();
    for case in &data.cases {
        let mut model = Model::start(&data, &case.from);
        for action in &case.actions {
            model.send(&data, action);
        }
        assert_eq!(
            [
                format!("{:?}", model.screen).to_lowercase(),
                model.user.map_or_else(String::new, |u| u.id.clone()),
                model.org.map_or_else(String::new, |o| o.id.clone()),
                model.db.map_or_else(String::new, |d| d.id.clone())
            ],
            case.expect,
            "{:?}",
            case.actions
        );
    }
}

#[test]
fn find_the_last_database_with_the_keyboard() {
    use reddb_design_system_gpui::gpui::{
        self, Bounds, HeadlessAppContext, WindowBounds, point, px, size, test::TestWindowExt as _,
    };
    use std::{sync::Arc, time::Duration};
    let text = gpui::platform::current_platform(true).text_system();
    let mut app =
        HeadlessAppContext::with_asset_source(text, Arc::new(reddb_design_system_gpui::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(540.), px(680.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| CloudConnection::new(appearance, "picker", window, cx)),
        )
        .unwrap()
    });
    app.run_until_parked();
    app.update_window(handle, |_, window, cx| {
        assert_eq!(
            view.read(cx).model.databases(view.read(cx).data).count(),
            28
        );
        window.render_frame(cx);
        window.within("database").click("input", cx);
        window.render_frame(cx);
        window.input("worker-queue", cx);
    })
    .unwrap();
    app.advance_clock(Duration::from_secs(1));
    app.run_until_parked();
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let list = window.within("database");
        assert!(list.try_find("30").is_some());
        assert!(list.try_find("01").is_none());
        window.press("down", cx);
        window.press("enter", cx);
    })
    .unwrap();
    app.run_until_parked();
    app.update_window(handle, |_, _, cx| {
        assert_eq!(view.read(cx).model.db.unwrap().name, "worker-queue");
    })
    .unwrap();
}

#[test]
fn api_key_creation_requires_a_second_action() {
    use reddb_design_system_gpui::{
        app::{CloudResourceAction, CloudResourceMode, CloudResourcePicker, CloudResourceState},
        gpui::{
            self, Bounds, HeadlessAppContext, WindowBounds, point, px, size,
            test::TestWindowExt as _,
        },
    };
    use std::{cell::Cell, rc::Rc, sync::Arc};
    struct View {
        appearance: Appearance,
        picker: CloudResourcePicker,
        last: Rc<Cell<Option<CloudResourceAction>>>,
    }
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let last = self.last.clone();
            let state = if last.get() == Some(CloudResourceAction::ReviewKey) {
                CloudResourceState::ConfirmKey {
                    organization: "Studio",
                    terms: "Bill usage to Studio.",
                }
            } else {
                CloudResourceState::Ready { can_create: true }
            };
            self.appearance
                .canvas()
                .size_full()
                .child(self.picker.render(
                    &self.appearance,
                    "keys",
                    state,
                    move |action, window, _| {
                        last.set(Some(action));
                        window.refresh();
                    },
                ))
        }
    }
    let text = gpui::platform::current_platform(true).text_system();
    let mut app =
        HeadlessAppContext::with_asset_source(text, Arc::new(reddb_design_system_gpui::Assets));
    let (handle, view) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(500.), px(600.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |window, cx| {
                cx.new(|cx| {
                    let mut picker = CloudResourcePicker::new(
                        &appearance,
                        CloudAuthRealm::Clients,
                        CloudResourceMode::ApiKey,
                        window,
                        cx,
                    );
                    picker.set_organizations(
                        [SelectOption::new("studio", "Studio")],
                        Some("studio"),
                        window,
                        cx,
                    );
                    picker.set_resources([SelectOption::new("1", "Assistant")], window, cx);
                    View {
                        appearance,
                        picker,
                        last: Rc::new(Cell::new(None)),
                    }
                })
            },
        )
        .unwrap()
    });
    for (button, expected) in [
        ("create-key", CloudResourceAction::ReviewKey),
        ("cancel", CloudResourceAction::Cancel),
        ("create-key", CloudResourceAction::ReviewKey),
        (
            "confirm-key",
            CloudResourceAction::AcceptChargesAndCreateKey,
        ),
    ] {
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.within("keys").click(button, cx);
            assert_eq!(view.read(cx).last.get(), Some(expected));
        })
        .unwrap();
    }
}
