use super::typography::Text;
use crate::{Appearance, TextRole};
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _, Window, div, px,
};

/// Progressive reveal wrapper honoring reduced-motion by default on desktop.
#[derive(IntoElement)]
pub struct Reveal {
    visible: bool,
    children: crate::Children,
}

impl Reveal {
    pub fn new(visible: bool) -> Self {
        Self {
            visible,
            children: crate::Children::new(),
        }
    }
}

impl ParentElement for Reveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Reveal {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        if self.visible {
            div().min_w_0().flex().flex_col().children(self.children)
        } else {
            div()
        }
    }
}

/// Desktop browser chrome frame with URL bar around caller content.
#[derive(IntoElement)]
pub struct BrowserMockup {
    appearance: Appearance,
    url: SharedString,
    ratio: f32,
    children: crate::Children,
}

impl BrowserMockup {
    pub fn new(appearance: &Appearance, url: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            url: url.into(),
            ratio: 16. / 9.,
            children: crate::Children::new(),
        }
    }

    /// Width divided by viewport height, 16:9 by default, as on the web.
    pub fn ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0. {
            self.ratio = ratio;
        }
        self
    }
}

impl ParentElement for BrowserMockup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BrowserMockup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let muted = p.border_muted().gpui();
        mockup_frame(a)
            .child(
                // The web chrome: three dots and an address pill on the sm control height.
                mockup_chrome(a)
                    .child(window_controls(a))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .px(s.inset_sm())
                            .rounded(a.radius())
                            .border_1()
                            .border_color(muted)
                            .bg(p.canvas.gpui())
                            .child(Text::new(a, self.url).role(TextRole::Caption).muted(true)),
                    ),
            )
            // The viewport keeps the web's ratio and inset, whatever its content.
            .child(mockup_viewport(a, self.ratio).children(self.children))
    }
}

/// A phone frame around caller content, as the web's: up to the `sm` container
/// wide and centred, a speaker in the top bezel, and a 9:16 screen.
#[derive(IntoElement)]
pub struct PhoneMockup {
    appearance: Appearance,
    ratio: f32,
    children: crate::Children,
}

impl PhoneMockup {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            ratio: 9. / 16.,
            children: crate::Children::new(),
        }
    }

    /// Width divided by screen height, 9:16 by default, as on the web.
    pub fn ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0. {
            self.ratio = ratio;
        }
        self
    }
}

impl ParentElement for PhoneMockup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PhoneMockup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let muted = p.border_muted().gpui();
        // The web's `rounded-2xl`.
        let radius = px(16.);
        div().w_full().min_w_0().flex().justify_center().child(
            div()
                .w_full()
                .max_w(a.container(crate::ContainerStep::Sm))
                .rounded(radius)
                .border_1()
                .border_color(muted)
                .bg(p.canvas.gpui())
                .shadow(a.shadow(crate::ShadowStep::Lg))
                .p(s.inset_sm())
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(s.control_height_sm())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().w(px(48.)).h(px(4.)).rounded_full().bg(muted)),
                )
                .child(
                    mockup_viewport(a, self.ratio)
                        .rounded(radius)
                        .border_1()
                        .border_color(muted)
                        .children(self.children),
                ),
        )
    }
}

/// A desktop window around caller content, as the web's: window controls and a
/// centred title in the chrome over a 16:9 viewport.
#[derive(IntoElement)]
pub struct WindowMockup {
    appearance: Appearance,
    title: SharedString,
    ratio: f32,
    children: crate::Children,
}

impl WindowMockup {
    pub fn new(appearance: &Appearance, title: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: title.into(),
            ratio: 16. / 9.,
            children: crate::Children::new(),
        }
    }

    /// Width divided by viewport height, 16:9 by default, as on the web.
    pub fn ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0. {
            self.ratio = ratio;
        }
        self
    }
}

impl ParentElement for WindowMockup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WindowMockup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        mockup_frame(a)
            .child(
                mockup_chrome(a)
                    .child(window_controls(a))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .flex()
                            .justify_center()
                            .child(Text::new(a, self.title).role(TextRole::Caption).muted(true)),
                    )
                    // The web's balance: as wide as the controls, so the title centres on the window.
                    .child(div().w(px(40.)).flex_shrink_0()),
            )
            .child(mockup_viewport(a, self.ratio).children(self.children))
    }
}

/// The web's mockup frame: `rounded-lg`, the `border-muted` edge, the page ground
/// and `shadow-lg`.
fn mockup_frame(a: &Appearance) -> gpui_kit::Div {
    let p = a.palette();
    div()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .rounded(a.panel_radius())
        .border_1()
        .border_color(p.border_muted().gpui())
        .bg(p.canvas.gpui())
        .shadow(a.shadow(crate::ShadowStep::Lg))
        .flex()
        .flex_col()
}

/// The web's mockup chrome: the muted fill on the sm control height, ruled off below.
fn mockup_chrome(a: &Appearance) -> gpui_kit::Div {
    let s = a.spatial();
    let muted = a.palette().border_muted().gpui();
    div()
        .min_h(s.control_height_sm())
        .px(s.inset_sm())
        .border_b_1()
        .border_color(muted)
        .bg(muted)
        .flex()
        .flex_row()
        .items_center()
        .gap(s.gap_sm())
}

/// Three 8px window controls in the muted fill.
fn window_controls(a: &Appearance) -> gpui_kit::Div {
    let muted = a.palette().border_muted().gpui();
    div()
        .flex()
        .flex_shrink_0()
        .gap(a.spatial().gap_sm())
        .children((0..3).map(move |_| div().size(px(8.)).rounded_full().bg(muted)))
}

/// The web's AspectRatio viewport: full width at `ratio`, clipped, `inset-sm` inside.
fn mockup_viewport(a: &Appearance, ratio: f32) -> gpui_kit::Div {
    div()
        .w_full()
        .relative()
        .overflow_hidden()
        .aspect_ratio(ratio)
        .p(a.spatial().inset_sm())
        .bg(a.palette().canvas.gpui())
        .flex()
        .flex_col()
}
