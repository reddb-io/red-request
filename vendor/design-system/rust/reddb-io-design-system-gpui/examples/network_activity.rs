//! Controlled, shared navigation and filters with a native table and inspector.
use reddb_design_system_gpui::{
    Appearance, Density, IconName, Scheme, TextRole,
    app::{
        CategoryFilterOption, FilterGroup, FilterPanel, FilterValues, InspectorPanel, SidebarNavigation, SidebarRail,
        SidebarRailItem, ToolbarItem,
    },
    base::Button,
    data::{
        ChartCurve, CountPlacement, DataColumn, DataTable, MonitorOptions, MonitorView, TimeSeries,
        TimeSeriesDataset, TimeSeriesPoint,
    },
    gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window,
        WindowBounds, WindowOptions, div, open_window, px, size,
    },
};

struct Network {
    a: Appearance,
    table: DataTable,
    paused: bool,
    area: SharedString,
    menu: bool,
    open: bool,
    selected: usize,
    filters: FilterValues,
    placement: CountPlacement,
    revision: i64,
}

const DEVICES: [(&str, &str); 2] = [("Studio AP", "WiFi"), ("Edge switch", "Wired")];

impl Network {
    fn new(a: Appearance, cx: &mut Context<Self>) -> Self {
        let table = DataTable::new(
            "devices",
            "Devices",
            vec![DataColumn::new("Device"), DataColumn::new("Connection")],
            DEVICES
                .iter()
                .map(|(name, link)| vec![(*name).into(), (*link).into()])
                .collect(),
            cx,
        )
        .unwrap();
        Self {
            a,
            table,
            paused: false,
            area: "devices".into(),
            menu: true,
            open: true,
            selected: 0,
            filters: FilterValues::new(),
            placement: CountPlacement::Overlay,
            revision: 0,
        }
    }

    fn filter(&mut self, filters: &FilterValues) {
        let links = filters.get(&SharedString::from("links")).into_iter().flatten();
        self.table.set_facet_filter(1, links.map(ToString::to_string).collect());
        self.filters = filters.clone();
        if !self.table.visible_rows().contains(&self.selected) {
            self.selected = self.table.visible_rows()[0];
        }
    }
}

impl Render for Network {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let nav = SidebarNavigation::new(a, "destinations")
            .section("Monitoring", a.text(TextRole::Body).child("Devices"));
        let links = DEVICES.map(|(_, link)| CategoryFilterOption::new(link, link).count(1));
        let owner = cx.weak_entity();
        let pause = ToolbarItem::new("pause", "Pause readings")
            .icon(IconName::Play)
            .pressed(self.paused)
            .on_select(move |_, cx| {
                let _ = owner.update(cx, |v, cx| {
                    v.paused = !v.paused;
                    cx.notify();
                });
            })
            .separator_before();
        let owner = cx.weak_entity();
        let hide = ToolbarItem::new("hide-menu", "Hide menu").icon(IconName::ChevronLeft).on_select(move |_, cx| {
            let _ = owner.update(cx, |v, cx| {
                v.menu = false;
                cx.notify();
            });
        });
        let (filtered, shown) = (cx.weak_entity(), cx.weak_entity());
        let sidebar = FilterPanel::new(a, "menu", "Network", [FilterGroup::new("links", "Connection", links)])
            .navigation(nav)
            .open(self.open)
            .on_open_change(move |open, _, cx| {
                let _ = shown.update(cx, |v, cx| {
                    v.open = open;
                    cx.notify();
                });
            })
            .value(self.filters.clone())
            .on_value_change(move |filters, _, cx| {
                let _ = filtered.update(cx, |v, cx| {
                    v.filter(filters);
                    cx.notify();
                });
            })
            .show_active(true)
            .clearable(true)
            .header_items([hide])
            // Any other command follows the panel's own.
            .footer_items([pause])
            .result_label(format!("{} devices", self.table.visible_rows().len()));
        self.table.set_selected_row(Some(self.selected));
        let owner = cx.weak_entity();
        let table = self
            .table
            .render(a, "No devices", window, move |event, _, cx| {
                let _ = owner.update(cx, |v, cx| {
                    let activated = v.table.handle_event_with_activation(event, &v.a);
                    if let Some(index) = activated.or_else(|| v.table.active_cell().map(|c| c.0)) {
                        v.selected = index;
                    }
                    cx.notify();
                });
            });
        let series = ["Download", "Upload", "VPN", "Sync"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                TimeSeriesDataset::new(
                    label,
                    (0..31).map(|n| {
                        TimeSeriesPoint::new(
                            (n + self.revision) * 2000,
                            22. + (i as f64 * 10.)
                                + ((n as f64 / 3.) + i as f64 + self.selected as f64).sin() * 7.,
                        )
                    }),
                )
                .shape(
                    [
                        ChartCurve::Step,
                        ChartCurve::Step,
                        ChartCurve::Smooth,
                        ChartCurve::Linear,
                    ][i],
                )
                .icon(
                    [
                        reddb_design_system_gpui::IconName::ChevronDown,
                        reddb_design_system_gpui::IconName::ChevronUp,
                        reddb_design_system_gpui::IconName::Plug,
                        reddb_design_system_gpui::IconName::Code,
                    ][i],
                )
                .dashed(i == 2)
            });
        let chart = TimeSeries::new(a, ("traffic", self.selected), "Traffic", series)
            .format_time(|t| format!("T+{}s", t / 1000).into())
            .monitor(MonitorOptions {
                unit: "Kbps".into(),
                view: MonitorView::Sparkline,
                placement: self.placement,
                show_time: true,
                count_icon: Some(reddb_design_system_gpui::IconName::Database),
                legend_overflow: if self.selected == 0 {
                    Default::default()
                } else {
                    reddb_design_system_gpui::data::LegendOverflow::Truncate
                },
                show_pause: true,
                show_age: true,
                now: Some((30 + self.revision) * 2000),
                count_label: "devices".into(),
                counts: (0..31)
                    .map(|n| ((n + self.revision) * 2000, 4 + n as usize % 3))
                    .collect(),
                ..Default::default()
            });
        let owner = cx.weak_entity();
        let advance = Button::new(a, "advance", "Next sample").on_click(move |_, _, cx| {
            let _ = owner.update(cx, |v, cx| {
                v.revision += 1;
                cx.notify();
            });
        });
        let inspector = InspectorPanel::new(
            "inspector",
            "Details",
            a.text(TextRole::Body).child(DEVICES[self.selected].0),
            chart,
        )
        .actions(advance)
        .render(a);
        let owner = cx.weak_entity();
        let area = |id: &'static str, label: &'static str, icon: IconName| {
            SidebarRailItem::new(id, label).icon(icon).expanded(self.menu && self.area == id)
        };
        let areas = [area("devices", "Devices", IconName::Database), area("rules", "Rules", IconName::Code)];
        // The same tile at the foot of the rail, after a divider.
        let account = SidebarRailItem::new("account", "Maya Chen").fallback("MC");
        // The open area folds its menu away. Any other area opens its own.
        let rail = SidebarRail::new(a, "areas", "Network areas", areas)
            .top(IconName::Plug.render(px(20.)))
            .footer_items([SidebarRailItem::new("settings", "Settings").icon(IconName::Settings), account])
            .current_id(self.area.clone())
            .on_select(move |id, _, cx| {
                let _ = owner.update(cx, |v, cx| {
                    v.menu = SidebarRail::choose(&v.area, v.menu, id);
                    v.area = id.clone();
                    cx.notify();
                });
            });
        a.canvas()
            .size_full()
            .flex()
            .flex_row()
            .child(rail)
            .children(self.menu.then(|| div().w(px(240.)).h_full().flex_none().child(sidebar)))
            .child(div().flex_1().min_w_0().h_full().child(table))
            .child(div().w(px(380.)).h_full().child(inspector))
    }
}

fn main() {
    reddb_design_system_gpui::run(Scheme::Light, |cx, a| {
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1200.), px(620.)), cx)),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|cx| Network::new(a.region(Some(Density::Compact)), cx)),
        )
        .unwrap();
    })
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use reddb_design_system_gpui::gpui::{self, HeadlessAppContext, test::TestWindowExt};
    use std::sync::Arc;

    #[test]
    fn controls_filter_and_freeze_real_native_readings() {
        let mut app = HeadlessAppContext::with_asset_source(
            gpui::platform::current_platform(true).text_system(),
            Arc::new(reddb_design_system_gpui::Assets),
        );
        let (handle, view) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark)
                .region(Some(Density::Tiny))
                // Calm skips the slide that briefly draws the menu over the rail.
                .with_motion(reddb_design_system_gpui::MotionLevel::Calm);
            open_window(
                WindowOptions {
                    show: false,
                    focus: false,
                    window_bounds: Some(WindowBounds::centered(
                        None,
                        size(px(1280.), px(720.)),
                        cx,
                    )),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|cx| Network::new(a, cx)),
            )
            .unwrap()
        });
        app.update_window(handle, |_, w, cx| {
            let read = |w: &mut Window| w.find("time-samples").value().unwrap().to_owned();
            let part = |id: gpui::ElementId, name: &'static str| gpui::ElementId::from((id, name));
            let menu = |name| part("menu".into(), name);
            let trigger = part(menu("tools"), "toggle-filters");
            let wired = part(part(menu("group"), "links"), "Wired");
            w.render_frame(cx);
            assert!(read(w).starts_with("T+60s"));
            // The filters are there with the table. The toggle hides and restores them.
            assert!(view.read(cx).open);
            for open in [false, true] {
                w.click(trigger.clone(), cx);
                w.render_frame(cx);
                assert_eq!(view.read(cx).open, open);
            }
            // Choosing the open area folds its menu. Another area opens its own.
            let area = |id| part("areas".into(), id);
            let tile = w.find(area("devices")).bounds();
            assert_eq!(tile.size.width, tile.size.height);
            // The foot of the rail wears the same tile, in the same column.
            for id in ["settings", "account"] {
                let foot = w.find(area(id)).bounds();
                assert_eq!((foot.size, foot.left()), (tile.size, tile.left()));
                assert!(foot.top() > w.find(area("rules")).bounds().bottom());
            }
            // The foot of the menu holds any command. The header can hide the menu.
            w.click(part(menu("tools"), "pause"), cx);
            w.render_frame(cx);
            assert!(view.read(cx).paused);
            w.click(part(menu("commands"), "hide-menu"), cx);
            w.render_frame(cx);
            assert!(!view.read(cx).menu);
            w.click(area("devices"), cx);
            w.render_frame(cx);
            assert!(view.read(cx).menu);
            for (id, open) in [("devices", false), ("devices", true), ("rules", true), ("devices", true)] {
                w.click(area(id), cx);
                w.render_frame(cx);
                assert!(view.read(cx).area == id && view.read(cx).menu == open, "{id}");
            }
            let header_height = w.find("monitor-header").bounds().size.height;
            let plot_top = w.find("time-samples").bounds().top();
            assert!(
                w.find("monitor-title").bounds().right()
                    <= w.find("monitor-legend").bounds().left()
            );
            w.click(wired.clone(), cx);
            w.render_frame(cx);
            assert_eq!(view.read(cx).table.visible_rows(), &[1]);
            assert_eq!(view.read(cx).selected, 1);
            assert_eq!(w.find("monitor-header").bounds().size.height, header_height);
            assert_eq!(w.find("time-samples").bounds().top(), plot_top);
            assert!(read(w).contains("Download"));
            assert!(read(w).contains("Sync"));
            w.click(part(menu("tag"), "links: Wired"), cx);
            w.render_frame(cx);
            assert_eq!(view.read(cx).table.visible_rows().len(), 2);
            w.click(wired, cx);
            w.render_frame(cx);
            w.click(part(menu("tools"), "clear-filters"), cx);
            w.render_frame(cx);
            assert_eq!(view.read(cx).table.visible_rows().len(), 2);
            w.hover("time-samples", cx);
            w.render_frame(cx);
            assert!(read(w).starts_with("T+30s"), "{}", read(w));
            w.click("time-samples", cx);
            w.press("home", cx);
            w.render_frame(cx);
            assert!(read(w).starts_with("T+0s"));
            w.press("escape", cx);
            w.render_frame(cx);
            let pause = (gpui::ElementId::from(("traffic", 1usize)), "pause");
            w.click(pause.clone(), cx);
            w.render_frame(cx);
            w.click("advance", cx);
            w.render_frame(cx);
            assert!(read(w).starts_with("T+60s"));
            w.click(pause, cx);
            w.render_frame(cx);
            assert!(read(w).starts_with("T+62s"));
            for p in [
                CountPlacement::Separate,
                CountPlacement::Only,
                CountPlacement::Off,
            ] {
                view.update(cx, |v, cx| {
                    v.placement = p;
                    cx.notify();
                });
                w.render_frame(cx);
                assert_eq!(read(w).contains("Download"), p != CountPlacement::Only);
                assert_eq!(read(w).contains("devices"), p != CountPlacement::Off);
            }
        })
        .unwrap();
    }
}
