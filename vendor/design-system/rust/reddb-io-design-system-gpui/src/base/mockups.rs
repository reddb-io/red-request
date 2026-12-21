use super::{Button, ButtonVariant, typography::Text};
use crate::{Appearance, ControlSize, TextRole};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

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

/// Indexed carousel, as the web's: the active slide in a rounded viewport over a
/// row of Previous, the "2 of 5" position and Next. Previous and Next wrap around.
#[derive(IntoElement)]
pub struct Carousel {
    appearance: Appearance,
    id: ElementId,
    index: usize,
    items: crate::Children,
    label: Option<SharedString>,
    on_change: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl Carousel {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        index: usize,
        items: crate::Children,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            index,
            items,
            label: None,
            on_change: None,
        }
    }

    /// The carousel region's accessible name, as the web's `label`.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Reports the slide Previous or Next selects, wrapping past either end.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Carousel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let total = self.items.len();
        let current = if total == 0 { 0 } else { self.index.min(total - 1) };
        let active = self.items.into_iter().nth(current);

        let single = total < 2;
        let mut prev = Button::new(a, (self.id.clone(), "prev"), "Previous")
            .accessible_label("Previous slide")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .disabled(single);
        let mut next = Button::new(a, (self.id.clone(), "next"), "Next")
            .accessible_label("Next slide")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .disabled(single);

        if let (Some(cb), false) = (&self.on_change, single) {
            let (before, after) = ((current + total - 1) % total, (current + 1) % total);
            let back = cb.clone();
            prev = prev.on_click(move |_: &ClickEvent, win, cx| back(before, win, cx));
            let forward = cb.clone();
            next = next.on_click(move |_: &ClickEvent, win, cx| forward(after, win, cx));
        }

        // The web's `data-carousel-position`: "2 of 5", or "0 of 0" with no slides.
        let position: SharedString =
            if total == 0 { "0 of 0".into() } else { format!("{} of {}", current + 1, total).into() };
        let position_id = (self.id.clone(), "position");

        div()
            .id(self.id)
            .test_support()
            .role(Role::Region)
            .when_some(self.label, |root, label| root.aria_label(label))
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(s.gap_sm())
            .child(div().min_w_0().overflow_hidden().rounded(a.radius()).children(active))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(s.gap_sm())
                    .child(prev)
                    .child(
                        a.text(TextRole::Body)
                            .id(position_id)
                            .test_support()
                            .role(Role::Label)
                            .aria_label(position.clone())
                            .text_color(a.palette().ink.gpui())
                            .child(position),
                    )
                    .child(next),
            )
    }
}

/// Tabular countdown readout displaying days, hours, minutes, and seconds.
#[derive(IntoElement)]
pub struct Countdown {
    appearance: Appearance,
    days: u32,
    hours: u8,
    minutes: u8,
    seconds: u8,
}

impl Countdown {
    /// A part past its limit carries over: 36 hours read as one day and 12 hours.
    pub fn new(appearance: &Appearance, days: u32, hours: u8, minutes: u8, seconds: u8) -> Self {
        let (days, hours, minutes, seconds) = carry_over(days, hours, minutes, seconds);
        Self {
            appearance: appearance.clone(),
            days,
            hours,
            minutes,
            seconds,
        }
    }
}

fn carry_over(days: u32, hours: u8, minutes: u8, seconds: u8) -> (u32, u8, u8, u8) {
    let total = u32::from(hours) * 3600 + u32::from(minutes) * 60 + u32::from(seconds);
    (
        days.saturating_add(total / 86_400),
        (total / 3600 % 24) as u8,
        (total / 60 % 60) as u8,
        (total % 60) as u8,
    )
}

#[cfg(test)]
mod countdown_tests {
    use super::carry_over;

    #[test]
    fn a_part_past_its_limit_carries_over() {
        assert_eq!(carry_over(0, 36, 0, 0), (1, 12, 0, 0));
        assert_eq!(carry_over(2, 23, 59, 60), (3, 0, 0, 0));
        assert_eq!(carry_over(1, 2, 3, 4), (1, 2, 3, 4));
    }
}

impl RenderOnce for Countdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let unit = |val: String, label: &'static str| {
            div()
                .px(s.inset_sm())
                .py(s.gap_sm())
                .rounded(a.radius())
                .border_1()
                .border_color(p.border.gpui())
                .bg(p.raised.gpui())
                .flex()
                .flex_col()
                .items_center()
                .child(a.text(TextRole::Heading).font_family(a.mono_family()).child(val))
                .child(Text::new(a, label).role(TextRole::Caption).muted(true))
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(s.gap_sm())
            .child(unit(format!("{:02}", self.days), "d"))
            .child(unit(format!("{:02}", self.hours), "h"))
            .child(unit(format!("{:02}", self.minutes), "m"))
            .child(unit(format!("{:02}", self.seconds), "s"))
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
