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
    basis: Option<Pixels>,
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
            basis: None,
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
    /// Preferred minimum cell width before wrapping: seven md controls, or ten for the figure of
    /// `Xl`, without one. A single cell fits a narrower viewport.
    pub fn cell_width(mut self, width: Pixels) -> Self {
        self.basis = Some(width.max(gpui_kit::px(1.)));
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
                KpiCardSize::Xl => spec::Size::Xl,
            },
        });
        let size = self.size;
        let basis = self.basis.unwrap_or_else(|| {
            a.spatial().control_height_md() * if size == KpiCardSize::Xl { 10. } else { 7. }
        });
        // Each web card spans two rows of the strip's subgrid, its reading and its details,
        // across the strip's own row gap. When no card has details the second row is empty,
        // and a card's reading reaches half the difference between the strip's gap and its
        // own into that gap: the card ends an empty row of that half below its own gap.
        let bare = self.items.iter().all(|card| !card.has_details());
        let strip_gap = slots.root.resolve_gap(a).unwrap_or_default();
        let cards = self.items.into_iter().map(move |card| {
            let card = card.size(size);
            let empty = (strip_gap - card.row_gap(a)) / 2.;
            if bare { card.empty_row(empty) } else { card }.into_any_element()
        });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Scheme, TextRole};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform, px};
    use std::sync::Arc;

    struct Health(Appearance);

    impl Render for Health {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.0;
            div().w(px(760.)).child(MetricStrip::new(a, "health", "Health").items([
                KpiCard::new(a, "cloud", "Cloud", "1420"),
                KpiCard::new(a, "edge", "Edge", "360"),
            ]))
        }
    }

    /// The web's subgrid: a bare card spans its reading and an empty details row across the
    /// strip's gap, so it stands half the strip's and the card's gaps taller than alone.
    #[test]
    fn bare_cards_keep_the_webs_empty_details_row() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let a2 = a.clone();
            let window = open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                move |_, cx| cx.new(|_| Health(a2)),
            )
            .unwrap();
            (window.0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let s = a.spatial();
            let alone = (s.inset_md() + px(1.)) * 2. + a.text_line_height(TextRole::Caption) + a.text_line_height(TextRole::Title);
            let empty_row = (s.layout_gap_md() + s.gap_md()) / 2.;
            assert_eq!(window.find("cloud").bounds().size.height, alone + empty_row);
            assert_eq!(window.find("edge").bounds().size.height, alone + empty_row);
        })
        .unwrap();
    }
}
