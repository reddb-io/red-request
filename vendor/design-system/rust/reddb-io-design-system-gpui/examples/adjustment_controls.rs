use reddb_design_system_gpui::{
    automation::Runner,
    base::{
        Appearance, AppearanceAxis, AppearanceSwitch, Density, Scheme, SelectOption, Slider, SliderState, ToggleButton, ToggleGroup, ToggleOption,
    },
    gpui::{
        AppContext as _, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
        ParentElement as _, Render, SharedString, Styled as _, TestSupportExt as _, Window,
        WindowBounds, WindowOptions, div, open_window, px, size,
    },
};

struct Controls {
    appearance: Appearance,
    pinned: bool,
    layout: SharedString,
    zoom: Entity<SliderState>,
    range: Entity<SliderState>,
    locked: Entity<SliderState>,
}

impl Controls {
    fn new(appearance: Appearance, cx: &mut Context<Self>) -> Self {
        Self {
            appearance,
            pinned: false,
            layout: "list".into(),
            zoom: cx.new(|_| SliderState::new().step(5.).default_value(40.)),
            range: cx.new(|_| SliderState::new().step(5.).default_value((20., 70.))),
            locked: cx.new(|_| SliderState::new().default_value(35.)),
        }
    }
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.appearance.canvas().size_full().child(
            div()
                .id("controls")
                .test_support()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .gap(self.appearance.spatial().gap_md())
                .child(
                    ToggleButton::new(&self.appearance, "pin", "Fixar painel", self.pinned)
                        .on_change(cx.listener(|view, pressed, _, cx| {
                            view.pinned = *pressed;
                            cx.notify();
                        })),
                )
                .child(
                    ToggleGroup::new(
                        &self.appearance,
                        "layout",
                        "Modo de exibição",
                        [
                            ToggleOption::new("list", "Lista"),
                            ToggleOption::new("legacy", "Legado").disabled(true),
                            ToggleOption::new("grid", "Grade"),
                        ],
                    )
                    .value(self.layout.clone())
                    .on_change(cx.listener(
                        |view, value: &SharedString, _, cx| {
                            view.layout = value.clone();
                            cx.notify();
                        },
                    )),
                )
                .child(div().w_full().child(Slider::new(
                    &self.appearance,
                    "zoom",
                    "Zoom",
                    &self.zoom,
                )))
                .child(
                    div().w_full().child(
                        Slider::new(&self.appearance, "range", "Limite superior", &self.range)
                            .start_label("Limite inferior"),
                    ),
                )
                .child(
                    div().w_full().child(
                        Slider::new(&self.appearance, "locked", "Somente leitura", &self.locked)
                            .disabled(true),
                    ),
                )
                .child(
                    AppearanceSwitch::new(
                        &self.appearance,
                        "scheme",
                        AppearanceAxis::ColorScheme,
                        "Esquema de cores",
                        Scheme::ALL.map(|scheme| SelectOption::new(scheme.key(), scheme.label())),
                    )
                    .on_change({
                        let owner = cx.weak_entity();
                        move |_, chosen, _, cx| {
                            let Some(scheme) = Scheme::ALL.into_iter().find(|scheme| scheme.key() == chosen.as_ref()) else { return };
                            let _ = owner.update(cx, |view, cx| {
                                view.appearance.set_scheme(scheme, cx);
                                cx.notify();
                            });
                        }
                    }),
                )
                .child(
                    AppearanceSwitch::new(
                        &self.appearance,
                        "density",
                        AppearanceAxis::Density,
                        "Densidade",
                        Density::ALL.map(|density| SelectOption::new(density.key(), density.label())),
                    )
                    .on_change({
                        let owner = cx.weak_entity();
                        move |_, chosen, _, cx| {
                            let Some(density) = Density::ALL.into_iter().find(|density| density.key() == chosen.as_ref()) else { return };
                            let _ = owner.update(cx, |view, cx| {
                                view.appearance = view.appearance.region(Some(density));
                                cx.notify();
                            });
                        }
                    }),
                ),
        )
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let appearance = match args.as_slice() {
        [flag, surface, scheme, density] if flag == "--agent" && surface == "controls" => {
            let scheme = Scheme::ALL.into_iter().find(|item| item.key() == scheme);
            let density = Density::ALL.into_iter().find(|item| item.key() == density);
            scheme.zip(density)
        }
        _ => None,
    };
    let Some((scheme, density)) = appearance else {
        eprintln!("usage: adjustment_controls --agent controls <light|dark> <density>");
        return std::process::ExitCode::from(2);
    };
    reddb_design_system_gpui::run(scheme, move |cx, appearance| {
        let extent = size(px(520.), px(620.));
        let (handle, _) = open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, extent, cx)),
                show: false,
                focus: false,
                ..Default::default()
            },
            cx,
            |window, cx| {
                window.resize(extent);
                cx.new(|cx| Controls::new(appearance.region(Some(density)), cx))
            },
        )
        .expect("open controls example");
        Runner::new("controls", "controls")
            .allow_clicks([
                "pin".into(),
                (ElementId::from("layout"), "list").into(),
                (ElementId::from("layout"), "legacy").into(),
                (ElementId::from("layout"), "grid").into(),
            ])
            .allow_slider_adjustments([
                "zoom".into(),
                "range".into(),
                (ElementId::from("range"), "start").into(),
                "locked".into(),
            ])
            .with_details(move |_, _, _| serde_json::json!({ "density": density.key() }))
            .serve(handle, &appearance, cx);
    });
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use reddb_design_system_gpui::{
        automation::{Action, Automation, Error, SliderAdjustment},
        gpui::{
            self, Bounds, HeadlessAppContext, Hsla, point,
            test::{TestQueryExt as _, TestWindowExt as _},
        },
    };
    use std::sync::Arc;

    #[test]
    fn synced_controls_use_reddb_geometry_and_native_actions_in_every_appearance() {
        let text = gpui::platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(reddb_design_system_gpui::Assets));
        let (handle, view) = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(520.), px(760.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|cx| Controls::new(appearance, cx)),
            )
            .unwrap()
        });
        app.update_window(handle, |_, window, cx| {
            for scheme in Scheme::ALL {
                for (density, thumb_size) in Density::ALL.into_iter().zip([12., 16., 16., 20.]) {
                    view.update(cx, |view, cx| {
                        view.appearance.set_scheme(scheme, cx);
                        view.appearance = view.appearance.region(Some(density));
                        view.pinned = false;
                        view.layout = "list".into();
                        view.zoom
                            .update(cx, |state, cx| state.set_value(40., window, cx));
                        cx.notify();
                    });
                    let appearance = &view.read(cx).appearance;
                    let row = appearance.spatial().control_height_md();
                    let pressed_fill = appearance.palette().selected.gpui();
                    let accent = appearance.palette().primary.gpui();
                    let ink = appearance.palette().ink.gpui();
                    let quiet = appearance.quiet_defaults();
                    let mut agent = Automation::new(window, "controls")
                        .allow_slider_adjustments(["zoom".into(), "locked".into()]);
                    let snapshot = agent.observe(window, cx).unwrap();
                    let pin = snapshot
                        .controls
                        .iter()
                        .find(|item| item.id == "pin")
                        .unwrap();
                    let zoom = snapshot
                        .controls
                        .iter()
                        .find(|item| item.label.as_deref() == Some("Zoom"))
                        .unwrap();
                    assert_eq!(pin.height, row.as_f32());
                    assert_eq!(pin.checked, Some(false));
                    assert_eq!(zoom.value.as_deref(), Some("40"));
                    assert_eq!((zoom.width, zoom.height), (thumb_size, thumb_size));
                    assert!(zoom.can_adjust);
                    assert!(
                        !snapshot
                            .controls
                            .iter()
                            .find(|item| item.id == "locked")
                            .unwrap()
                            .can_adjust
                    );
                    assert!(snapshot.controls.iter().any(|item| item.id == "range-start"
                        && item.label.as_deref() == Some("Limite inferior")));
                    assert!(
                        snapshot
                            .controls
                            .iter()
                            .any(|item| item.id == "layout-legacy" && item.disabled == Some(true))
                    );
                    agent.act(Action::Click(pin.target), window, cx).unwrap();
                    assert_eq!(
                        agent.act(
                            Action::AdjustSlider {
                                target: zoom.target,
                                direction: SliderAdjustment::Increase
                            },
                            window,
                            cx
                        ),
                        Err(Error::StaleObservation)
                    );
                    assert_eq!(window.find("pin").checked(), Some(true));
                    for axis in ["scheme", "density"] {
                        assert_eq!(window.within(axis).find("select-trigger").bounds().size.height, row);
                    }
                    let quads = window.painted_quads();
                    let has_fill = |color: Hsla| {
                        quads
                            .iter()
                            .any(|quad| quad.background.as_solid() == Some(color))
                    };
                    assert!(has_fill(pressed_fill));
                    assert!(has_fill(accent));
                    // The chosen segment's ink edge, 2px at its foot, clipped to the group's corners.
                    // Its corners make GPUI paint it in strips, each the whole quad behind its own
                    // mask, so what shows is from the first strip's top to the last one's bottom.
                    // At the quiet defaults the group is filled, and the fill alone marks it.
                    let edges: Vec<f32> = quads
                        .iter()
                        .filter(|quad| quad.background.as_solid() == Some(ink))
                        .map(|quad| {
                            let strips = quads
                                .iter()
                                .filter(|strip| strip.background.as_solid() == Some(ink) && strip.bounds == quad.bounds)
                                .map(|strip| strip.bounds.intersect(&strip.content_mask.bounds))
                                .filter(|strip| strip.size.width.as_f32() > 0. && strip.size.height.as_f32() > 0.);
                            let (top, bottom) = strips.fold((f32::MAX, f32::MIN), |(top, bottom), strip| {
                                let y = strip.origin.y.as_f32();
                                (top.min(y), bottom.max(y + strip.size.height.as_f32()))
                            });
                            (bottom - top) / window.scale_factor()
                        })
                        .collect();
                    assert!(
                        quiet || edges.iter().any(|edge| (edge - 2.).abs() < 0.5),
                        "{scheme:?} {density:?}: {edges:?}"
                    );
                    window.click((ElementId::from("layout"), "list"), cx);
                    window.press("right", cx);
                    assert_eq!(window.find_by_label("Grade").checked(), Some(true));
                    assert_eq!(window.find_by_label("Lista").checked(), Some(false));
                    window.press("home", cx);
                    assert_eq!(window.find_by_label("Lista").checked(), Some(true));
                    let snapshot = agent.observe(window, cx).unwrap();
                    let zoom = snapshot
                        .controls
                        .iter()
                        .find(|item| item.id == "zoom")
                        .unwrap();
                    agent
                        .act(
                            Action::AdjustSlider {
                                target: zoom.target,
                                direction: SliderAdjustment::Increase,
                            },
                            window,
                            cx,
                        )
                        .unwrap();
                    assert_eq!(window.find("zoom").value(), Some("45"));

                    view.update(cx, |view, cx| {
                        view.range
                            .update(cx, |state, cx| state.set_value((50., 50.), window, cx));
                    });
                    let mut range_agent = Automation::new(window, "controls")
                        .allow_slider_adjustments([(ElementId::from("range"), "start").into()]);
                    let snapshot = range_agent.observe(window, cx).unwrap();
                    let start = snapshot
                        .controls
                        .iter()
                        .find(|item| item.id == "range-start")
                        .unwrap();
                    range_agent
                        .act(
                            Action::AdjustSlider {
                                target: start.target,
                                direction: SliderAdjustment::Decrease,
                            },
                            window,
                            cx,
                        )
                        .unwrap();
                    assert_eq!(
                        window.find((ElementId::from("range"), "start")).value(),
                        Some("45")
                    );
                    assert_eq!(window.find("range").value(), Some("50"));
                }
            }
        })
        .unwrap();

        // Each switch changes its own axis and leaves the other. Each step has its own update, so
        // the list opens before a choice and closes after it.
        let mut choose = |axis: &'static str, option: &'static str| {
            app.update_window(handle, |_, window, cx| window.within(axis).click("select-trigger", cx)).unwrap();
            app.run_until_parked();
            app.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.click(option, cx);
            })
            .unwrap();
            app.run_until_parked();
            app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
            app.update(|cx| {
                let appearance = &view.read(cx).appearance;
                (appearance.scheme(), appearance.density())
            })
        };
        let last = Scheme::ALL[Scheme::ALL.len() - 1];
        let other = if last == Scheme::Light { Scheme::Dark } else { Scheme::Light };
        assert_eq!(choose("scheme", other.key()), (other, Density::Spacious));
        assert_eq!(choose("scheme", last.key()), (last, Density::Spacious));
        assert_eq!(choose("density", Density::Compact.key()), (last, Density::Compact));
        assert_eq!(choose("density", Density::Spacious.key()), (last, Density::Spacious));
    }
}
