use super::{KpiCard, KpiCardSize};
use crate::{Appearance, specs::metric_strip as spec};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window, div,
};

/// A wrapping row of equal-width metric cells. A card and its actions may share a cell.
/// The size is the cards' size and sets the gutter, as the web's `size`.
#[derive(IntoElement)]
pub struct MetricStrip {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    size: KpiCardSize,
    basis: Pixels,
    items: Vec<KpiCard>,
    children: crate::Children,
}
impl MetricStrip {
    pub fn new(a: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: a.clone(),
            id: id.into(),
            label: label.into(),
            size: KpiCardSize::Md,
            basis: a.spatial().control_height_md() * 7.,
            items: Vec::new(),
            children: crate::Children::new(),
        }
    }
    /// The metrics in reading order. Each card takes the strip's size.
    pub fn items(mut self, items: impl IntoIterator<Item = KpiCard>) -> Self {
        self.items.extend(items);
        self
    }
    /// The cards' size and the gutter between them, relative to Density. Defaults to `Md`.
    pub fn size(mut self, size: KpiCardSize) -> Self {
        self.size = size;
        self
    }
    /// Preferred minimum cell width before wrapping. A single cell fits a narrower viewport.
    pub fn cell_width(mut self, width: Pixels) -> Self {
        self.basis = width.max(gpui_kit::px(1.));
        self
    }
}
impl ParentElement for MetricStrip {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
impl RenderOnce for MetricStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let slots = spec::resolve(spec::Props {
            size: match self.size {
                KpiCardSize::Xs => spec::Size::Xs,
                KpiCardSize::Sm => spec::Size::Sm,
                KpiCardSize::Md => spec::Size::Md,
                KpiCardSize::Lg => spec::Size::Lg,
            },
        });
        let size = self.size;
        let basis = self.basis;
        let cards = self.items.into_iter().map(move |card| card.size(size).into_any_element());
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .flex_wrap()
            .items_stretch()
            .children(cards.chain(self.children).enumerate().map(|(i, card)| {
                div()
                    .id(("metric-cell", i))
                    .test_support()
                    .flex()
                    .flex_col()
                    .flex_grow(1.)
                    .flex_basis(basis)
                    .min_w_0()
                    .max_w_full()
                    .child(card)
            }))
    }
}
