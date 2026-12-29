use crate::base::{Tone, feedback};
use crate::Appearance;
use gpui_kit::{
    App, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, relative,
};

/// A StatusBreakdown's size, each relative to Density: the legend entries' height and type.
pub use crate::specs::status_breakdown::Size as StatusBreakdownSize;

type StatusSelect = std::rc::Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;

/// Multi-status count & proportional bar breakdown: a heading with the total, a track,
/// and a wrapping legend of swatch, label and count, as the web's StatusBreakdown.
/// Each state's label is its identity for selection.
#[derive(IntoElement)]
pub struct StatusBreakdown {
    appearance: Appearance,
    title: Option<SharedString>,
    items: Vec<(SharedString, usize, Tone)>,
    size: StatusBreakdownSize,
    selected: Option<SharedString>,
    interactive: bool,
    on_change: Option<StatusSelect>,
    empty_label: SharedString,
}

impl StatusBreakdown {
    pub fn new(appearance: &Appearance, items: Vec<(SharedString, usize, Tone)>) -> Self {
        Self {
            appearance: appearance.clone(),
            title: None,
            items,
            size: StatusBreakdownSize::Sm,
            selected: None,
            interactive: false,
            on_change: None,
            empty_label: "No items".into(),
        }
    }

    /// The visible and accessible name of the summary, shown in the heading.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.title = Some(label.into());
        self
    }

    /// The same as `label`.
    pub fn title(self, title: impl Into<SharedString>) -> Self {
        self.label(title)
    }

    /// The legend entries' height and type, relative to Density. Defaults to `Sm`.
    pub fn size(mut self, size: StatusBreakdownSize) -> Self {
        self.size = size;
        self
    }

    /// The caller-controlled state filter, by label; `None` shows the whole collection.
    pub fn selected(mut self, selected: Option<SharedString>) -> Self {
        self.selected = selected;
        self
    }

    /// Makes each legend entry a filter toggle.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Requests a state filter; activating the current state requests `None`.
    pub fn on_change(mut self, on_change: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(on_change));
        self.interactive = true;
        self
    }

    /// The note shown when every count is zero. Defaults to `No items`.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }
}

impl RenderOnce for StatusBreakdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let palette = a.palette();
        let slots = crate::specs::status_breakdown::resolve(crate::specs::status_breakdown::Props { size: self.size });
        let total = self.items.iter().map(|(_, c, _)| *c).sum::<usize>();
        let paint = |tone: Tone| if tone == Tone::Neutral { palette.muted } else { feedback::colors(a, tone).foreground };
        let mut track = slots.track.apply(div(), a).w_full().h(s.gap_md());
        let mut legend = slots.list.apply(div(), a).w_full().gap_y(s.gap_sm());
        for (i, (label, count, tone)) in self.items.into_iter().enumerate() {
            let color = paint(tone).gpui();
            if count > 0 {
                track = track.child(
                    div()
                        .h_full()
                        .w(relative(count as f32 / total.max(1) as f32))
                        .bg(color)
                        .border_r_1()
                        .border_color(palette.canvas.gpui()),
                );
            }
            let pressed = self.selected.as_ref() == Some(&label);
            let mut item = slots
                .item
                .apply(div(), a)
                .id(("status", i))
                .test_support()
                .max_w_full()
                .child(div().flex_none().size(s.gap_sm()).rounded_full().bg(color))
                .child(div().min_w_0().truncate().child(label.clone()))
                .child(slots.count.apply(div(), a).child(count.to_string()));
            if self.interactive {
                item = item
                    .role(Role::Button)
                    .aria_label(format!("{label}, {count}"))
                    .cursor_pointer()
                    .px(s.gap_sm())
                    .hover(|style| style.bg(palette.hover.gpui()));
                if pressed {
                    item = item.font_weight(gpui_kit::FontWeight::MEDIUM).border_2().border_color(palette.ink.gpui());
                }
                if let Some(on_change) = self.on_change.clone() {
                    item = item.on_click(move |_, window, cx| on_change((!pressed).then(|| label.clone()), window, cx));
                }
            }
            legend = legend.child(item);
        }
        let mut root = slots.root.apply(div(), a).w_full().flex_col();
        if let Some(title) = self.title {
            root = root.child(
                slots
                    .heading
                    .apply(div(), a)
                    .child(title)
                    .child(slots.total.apply(div(), a).child(format!("{total} total"))),
            );
        }
        root.child(track)
            .child(legend)
            .children((total == 0).then(|| slots.empty.apply(div(), a).child(self.empty_label)))
    }
}
