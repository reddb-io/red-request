use crate::Appearance;
use crate::specs::description_list as spec;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, base::{ElementExt as _, LogicalStyledExt as _}, div,
    prelude::FluentBuilder as _,
};

/// Density-based gap between terms, details and consecutive items.
#[derive(Clone, Copy, Default)]
pub enum DescriptionListGap {
    Small,
    #[default]
    Medium,
    Large,
}

/// Each pair's row, as the web's `size`: `Xs` exactly row-xs in the caption
/// role and `Sm` exactly row-sm, for a dense readout; `Md` (default) the
/// padded rows the gap tier sets; `Lg` and `Xl` those rows on their control's height.
pub type DescriptionListSize = spec::Size;

/// One term and its associated definition.
pub struct DescriptionListItem {
    id: ElementId,
    term: SharedString,
    detail: SharedString,
    content: Option<AnyElement>,
}

impl DescriptionListItem {
    /// Creates a text pair. The two parts have IDs `(id, "term")` and `(id, "detail")`.
    pub fn new(
        id: impl Into<ElementId>,
        term: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            term: term.into(),
            detail: detail.into(),
            content: None,
        }
    }

    /// Replaces the visible detail with a component, keeping the detail text as its accessible name.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

/// A semantic list of term and detail pairs that responds to its own width.
#[derive(IntoElement)]
pub struct DescriptionList {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<DescriptionListItem>,
    gap: DescriptionListGap,
    dividers: bool,
    size: DescriptionListSize,
    halves: bool,
}

impl DescriptionList {
    /// Creates a named description list using medium spacing and subtle row dividers.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = DescriptionListItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            gap: DescriptionListGap::Medium,
            dividers: true,
            size: DescriptionListSize::Md,
            halves: false,
        }
    }

    /// Two equal columns with each detail at the end, as the web's PropertyPanel lays its list out.
    pub(crate) fn halves(mut self) -> Self {
        self.halves = true;
        self
    }

    /// Sets the gap tier independently of Density.
    pub fn gap(mut self, gap: DescriptionListGap) -> Self {
        self.gap = gap;
        self
    }

    /// Each pair's row, from the Spec: `Xs`/`Sm` exactly their row role, the others padded.
    pub fn size(mut self, size: DescriptionListSize) -> Self {
        self.size = size;
        self
    }

    /// Toggles subtle hairline separators between consecutive rows (defaults to `true`).
    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
        self
    }
}

impl RenderOnce for DescriptionList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance;
        let tokens = &appearance.system.tokens;
        let spatial = appearance.spatial();
        // The Spec owns each pair's row and type roles, the same as the web recipe.
        let slots = spec::resolve(spec::Props { size: self.size });
        // `xs` and `sm` rows are exactly their row role, so the gap tier does not pad them.
        let padded = !matches!(self.size, DescriptionListSize::Xs | DescriptionListSize::Sm);
        let row_pad = if !padded {
            gpui_kit::px(0.)
        } else {
            match self.gap {
                DescriptionListGap::Small => spatial.gap_md(),
                DescriptionListGap::Medium => spatial.inset_sm(),
                DescriptionListGap::Large => spatial.inset_md(),
            }
        };
        let col_gap = spatial.gap_lg();
        let palette = appearance.palette();
        let row_gap = spatial.gap_sm();
        let breakpoint = tokens.description_list_breakpoint();
        // The web's `minmax(10rem, 16rem) minmax(0, 1fr)`: past the breakpoint the term
        // column always has its 16rem, and the detail takes the rest.
        let term_width = gpui_kit::px(256.);
        let layout = window.use_keyed_state((self.id.clone(), "columns"), cx, |_, _| false);
        let columns = *layout.read(cx);
        let dividers = self.dividers;
        let halves = self.halves;
        let total = self.items.len();
        slots
            .root
            .apply(div(), appearance)
            .id(self.id)
            .test_support()
            .role(Role::DescriptionList)
            .aria_label(self.label)
            .min_w_0()
            .flex_col()
            .when(!dividers, |list| list.gap(row_pad))
            .font_family(appearance.sans_family())
            .on_prepaint(move |bounds, _, cx| {
                let wide = bounds.size.width >= breakpoint;
                if *layout.read(cx) != wide {
                    layout.update(cx, |columns, cx| {
                        *columns = wide;
                        cx.notify();
                    });
                }
            })
            .children(self.items.into_iter().enumerate().map(|(idx, item)| {
                let term = slots
                    .term
                    .apply(div(), appearance)
                    .id((item.id.clone(), "term"))
                    .test_support()
                    .role(Role::Term)
                    .aria_label(item.term.clone())
                    .min_w_0()
                    .when(columns && !halves, |term| term.w(term_width).flex_none())
                    .when(columns && halves, |term| term.flex_1())
                    .child(item.term);
                let detail = slots
                    .detail
                    .apply(div(), appearance)
                    .id((item.id.clone(), "detail"))
                    .test_support()
                    .role(Role::Definition)
                    .aria_label(item.detail.clone())
                    .when(columns, |detail| detail.flex_1())
                    .when(halves, |detail| detail.block().text_right())
                    .child(
                        item.content
                            .unwrap_or_else(|| item.detail.into_any_element()),
                    );
                slots
                    .item
                    .apply(div(), appearance)
                    .id(item.id)
                    .role(Role::Group)
                    .flex()
                    .gap_x(col_gap)
                    .gap_y(row_gap)
                    .when(columns, |row| row.flex_row_dir(cx))
                    // Stacked, each part keeps the row's whole width at its start.
                    .when(!columns, |row| row.flex_col().items_stretch())
                    .when(dividers && idx > 0, |row| {
                        row.border_t_1().border_color(palette.border_muted().gpui()).pt(row_pad)
                    })
                    .when(dividers && idx + 1 < total, |row| row.pb(row_pad))
                    .child(term)
                    .child(detail)
            }))
    }
}
