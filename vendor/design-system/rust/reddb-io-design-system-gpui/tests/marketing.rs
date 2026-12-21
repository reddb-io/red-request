use reddb_design_system_gpui::{
    Assets,
    base::{Appearance, Scheme},
    gpui::{
        self, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement, Render,
        SharedString, Window, WindowBounds, WindowOptions, open_window, point, px, size,
        test::TestWindowExt as _,
    },
    marketing::{Pricing, PricingFeature, PricingPlan},
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

struct Plans {
    appearance: Appearance,
    chosen: Rc<RefCell<Option<SharedString>>>,
}

impl Render for Plans {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let chosen = self.chosen.clone();
        Pricing::new(
            &self.appearance,
            "plans",
            "Plans",
            [
                PricingPlan::new("cloud", "Cloud", "$42")
                    .value("backups", "Daily")
                    .action("Choose Cloud", "/cloud"),
                PricingPlan::new("team", "Team", "$99")
                    .value("backups", "Hourly")
                    .action("Choose Team", "/team")
                    .featured(true),
            ],
            [PricingFeature::new("backups", "Backups")],
        )
        .on_select(move |plan, _, _, _| *chosen.borrow_mut() = Some(plan.clone()))
    }
}

#[test]
fn buyer_chooses_a_plan_from_its_column() {
    let text = gpui::platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(Assets));
    let chosen = Rc::new(RefCell::new(None));
    let (handle, _) = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        let chosen = chosen.clone();
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(640.), px(400.)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| Plans { appearance, chosen }),
        )
        .unwrap()
    });
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let action = |plan: &'static str| -> ElementId { (ElementId::from("plans"), plan).into() };
        // Each plan's action sits in its own column, in plan order.
        assert!(
            window.find(action("cloud")).bounds().origin.x
                < window.find(action("team")).bounds().origin.x
        );
        window.click(action("team"), cx);
        assert_eq!(chosen.borrow().as_deref(), Some("team"));
    })
    .unwrap();
}
