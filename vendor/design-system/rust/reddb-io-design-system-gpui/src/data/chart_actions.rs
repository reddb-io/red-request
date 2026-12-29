//! A chart's own actions, as the web's `chart-actions.variants.ts`: maximize and the data
//! behind it stay out of the drawing until the pointer or the keyboard is on the chart, and a
//! touch screen always shows them.
use crate::base::IconButton;
use crate::{Appearance, ControlSize, IconName};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

/// The group a chart's root names, so its actions answer to the whole chart.
pub(super) const CHART: &str = "reddb-chart";

/// One action: an icon named in words.
pub(super) struct ChartAction {
    pub id: ElementId,
    pub icon: IconName,
    /// The action's word, shown as its hint.
    pub hint: SharedString,
    /// The whole name: the action and the chart it acts on.
    pub label: SharedString,
    /// Over the drawing, on its own ground, rather than in a row.
    pub floating: bool,
    /// For a disclosure: whether what it shows is open.
    pub open: Option<bool>,
    /// The keyboard is on the chart.
    pub attended: bool,
}

impl ChartAction {
    pub fn new(id: impl Into<ElementId>, icon: IconName, hint: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon, hint: hint.into(), label: label.into(), floating: false, open: None, attended: false }
    }

    /// The numbers behind a chart of `count` marks.
    pub fn data(id: impl Into<ElementId>, count: usize, open: bool) -> Self {
        let mut action = Self::new(id, IconName::Table, "Explore data", format!("Explore data ({count})"));
        action.open = Some(open);
        action
    }

    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }

    pub fn attended(mut self, attended: bool) -> Self {
        self.attended = attended;
        self
    }

    pub fn render(
        self,
        a: &Appearance,
        window: &mut Window,
        cx: &mut App,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Div {
        let palette = a.palette();
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true))
            .read(cx)
            .clone();
        let open = self.open == Some(true);
        let shown = open || self.attended || window.last_input_was_touch() || focus.is_focused(window);
        let button = IconButton::new(a, self.id, self.label, self.icon)
            .size(ControlSize::Sm)
            .tooltip(self.hint)
            .managed_focus(&focus, true)
            .on_click(move |_, window, cx| run(window, cx));
        let button = match self.open {
            Some(open) => button.expanded(open),
            None => button,
        };
        div()
            .flex_none()
            .rounded(a.radius())
            .when(self.floating, |ground| ground.bg(palette.overlay().gpui().opacity(0.85)))
            .when(open, |ground| ground.bg(palette.state_subtle().gpui()))
            .when(!shown, |rest| rest.opacity(0.).group_hover(CHART, |style| style.opacity(1.)))
            .child(button)
    }
}

/// The room a data button takes at the end of a chart's first row: an `sm` square and the gap
/// beside it.
pub(super) fn corner(a: &Appearance) -> Pixels {
    a.spatial().control_height_md()
}

/// Puts the data button in the chart's top corner. It takes no room, open or closed.
pub(super) fn in_corner(action: Div) -> Div {
    div().absolute().top_0().right_0().child(action)
}

/// The readings over the plot's corner, for a chart that asks for `ChartReadout::Overlay`.
pub(super) fn over_plot(a: &Appearance, readout: Div) -> Div {
    let (s, palette) = (a.spatial(), a.palette());
    readout
        .absolute()
        .top(s.inset_sm())
        .right(s.inset_sm())
        .px(s.inset_sm())
        .border_1()
        .border_color(palette.border_muted().gpui())
        .bg(palette.raised.gpui())
}

/// The table a data button opens, after the chart, in its own scroll.
pub(super) fn data_table(a: &Appearance, id: impl Into<ElementId>, table: impl IntoElement) -> AnyElement {
    div()
        .id(id)
        .mt(a.spatial().gap_sm())
        .w_full()
        .max_h(a.spatial().control_height_md() * 8.)
        .overflow_y_scroll()
        .child(table)
        .into_any_element()
}
