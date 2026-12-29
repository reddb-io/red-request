use crate::{Appearance, SeriesRole, specs::breakdown_bar as spec};
use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TestSupportExt, Window, div, relative,
};

/// A BreakdownBar's size, each relative to Density: the bar's and each group's height and type.
pub use spec::Size as BreakdownBarSize;
use std::{collections::HashSet, rc::Rc};

/// A contribution identified independently of its position in the legend.
pub struct BreakdownItem {
    id: SharedString,
    label: SharedString,
    value: f64,
    series: Option<SeriesRole>,
}
impl BreakdownItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            series: None,
        }
    }
    pub fn series(mut self, series: SeriesRole) -> Self {
        self.series = Some(series);
        self
    }
}
type Select = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
/// Part-to-whole chart with a wrapping legend. Selection never changes the denominator.
#[derive(IntoElement)]
pub struct BreakdownBar {
    a: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<BreakdownItem>,
    selected: Option<SharedString>,
    select: Option<Select>,
    format: Rc<dyn Fn(f64) -> String>,
    size: BreakdownBarSize,
}
impl BreakdownBar {
    /// Rejects duplicate IDs and negative or non-finite contributions.
    pub fn new(
        a: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: Vec<BreakdownItem>,
    ) -> Result<Self, &'static str> {
        let mut ids = HashSet::new();
        for item in &items {
            if !ids.insert(&item.id) {
                return Err("duplicate breakdown item ID");
            }
            if !item.value.is_finite() || item.value < 0. {
                return Err("expected finite non-negative contributions");
            }
        }
        Ok(Self {
            a: a.clone(),
            id: id.into(),
            label: label.into(),
            items,
            selected: None,
            select: None,
            format: Rc::new(super::plot::number),
            size: BreakdownBarSize::Sm,
        })
    }
    pub fn selection(
        mut self,
        selected: Option<SharedString>,
        on_select: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.selected = selected;
        self.select = Some(Rc::new(on_select));
        self
    }
    /// The bar's and each group's height and type, relative to Density. Defaults to `Sm`.
    pub fn size(mut self, size: BreakdownBarSize) -> Self {
        self.size = size;
        self
    }
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }
}
/// The web's `breakdownItems` paint: an item without a Series Role takes
/// `--reddb-color-chart-<n>` by its sorted ID, so reordering items never repaints one.
fn item_colors(a: &Appearance, items: &[BreakdownItem]) -> Vec<gpui_kit::Hsla> {
    let ids: Vec<&str> = items.iter().map(|item| item.id.as_ref()).collect();
    let (positions, count) = super::charts::automatic_chart_positions(&ids);
    items
        .iter()
        .zip(positions)
        .map(|(item, position)| {
            item.series
                .map_or_else(|| a.chart_color(position, count), |role| a.series_color(role))
                .gpui()
        })
        .collect()
}
impl RenderOnce for BreakdownBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.a;
        let s = a.spatial();
        let palette = a.palette();
        let slots = spec::resolve(spec::Props { size: self.size });
        let total: f64 = self.items.iter().map(|item| item.value).sum();
        let active = self.selected.filter(|id| self.items.iter().any(|item| &item.id == id));
        let mut track = slots.track.apply(div(), a).w_full();
        let mut legend = slots.legend.apply(div(), a).gap_y(s.gap_sm());
        let colors = item_colors(a, &self.items);
        for (i, (item, color)) in self.items.into_iter().zip(colors).enumerate() {
            let dimmed = active.as_ref().is_some_and(|id| id != &item.id);
            if item.value > 0. {
                track = track.child(
                    div()
                        .w(relative((item.value / total) as f32))
                        .h_full()
                        .bg(color)
                        .opacity(if dimmed { 0.35 } else { 1. })
                        .border_r_1()
                        .border_color(palette.canvas.gpui()),
                );
            }
            let pressed = active.as_ref() == Some(&item.id);
            let mut group = slots
                .group
                .apply(div(), a)
                .id(("group", i))
                .test_support()
                .role(Role::Button)
                .aria_label(format!("{}, {}", item.label, (self.format)(item.value)))
                .border_b_2()
                .border_color(if pressed { palette.ink.gpui() } else { gpui_kit::transparent_black() })
                .child(div().flex_none().size(s.gap_md()).rounded_full().bg(color))
                .child(item.label.clone())
                .child(slots.amount.apply(div(), a).child((self.format)(item.value)));
            if let Some(select) = self.select.clone() {
                let id = item.id.clone();
                group = group
                    .cursor_pointer()
                    .hover(|style| style.bg(palette.hover.gpui()))
                    .on_click(move |_, w, cx| select((!pressed).then(|| id.clone()), w, cx));
            }
            legend = legend.child(group);
        }
        if let (Some(_), Some(select)) = (active.as_ref(), self.select.clone()) {
            legend = legend.child(
                slots
                    .group
                    .apply(div(), a)
                    .id("show-all")
                    .test_support()
                    .role(Role::Button)
                    .cursor_pointer()
                    .underline()
                    .child("Show all groups")
                    .on_click(move |_, w, cx| select(None, w, cx)),
            );
        }
        if total == 0. {
            legend = legend.child(
                div()
                    .self_center()
                    .text_color(palette.muted.gpui())
                    .child("No contribution in this period."),
            );
        }
        let name = format!("{}: {} total", self.label, (self.format)(total));
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(name)
            .flex_col()
            .child(track)
            .child(legend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{HeadlessAppContext, platform};
    use std::sync::Arc;

    /// The web paints `wait` with chart-2 and `download` with chart-1 (sorted IDs), whatever their order.
    #[test]
    fn items_without_a_role_take_the_webs_chart_palette_by_sorted_id() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        app.update(|cx| {
            for scheme in [Scheme::Light, Scheme::Dark] {
                let a = Appearance::initialize(cx, scheme);
                let items = [
                    BreakdownItem::new("wait", "Wait", 2.),
                    BreakdownItem::new("download", "Download", 1.),
                    BreakdownItem::new("dns", "DNS", 1.).series(SeriesRole::Three),
                ];
                let colors = item_colors(&a, &items);
                assert_eq!(colors[0], a.chart_color(2, 3).gpui());
                assert_eq!(colors[1], a.chart_color(1, 3).gpui());
                assert_eq!(colors[2], a.series_color(SeriesRole::Three).gpui());
            }
        });
    }
}
