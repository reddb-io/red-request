use super::{FieldSize, skeleton_drawing::{self, Drawing, Metrics, Rows}, spec_sizes::field_step};
use crate::Appearance;
use crate::specs::{SpecSlot, skeleton as spec};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, bounce, canvas, component::skeleton::Skeleton as KitSkeleton, div,
    ease_in_out, prelude::FluentBuilder as _, px,
};
use gpui_kit as gpui;

/// Primitive shapes and content silhouettes for a loading placeholder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonShape {
    #[default]
    Text,
    Rectangle,
    Circle,
    /// A header row over `rows` rows of `columns` cells.
    Table,
    /// `rows` rows of an avatar, two lines and a trailing value.
    List,
    /// `rows` rows of `columns` equal cells.
    Heatmap,
    /// A KPI's label, value and comparison.
    Kpi,
    /// Six horizontal bars with their categories.
    Bar,
    /// Twelve columns with their categories.
    Column,
    /// Columns under a trend line.
    Combo,
    /// A trend line over four axis ticks.
    Line,
    /// A filled trend over four axis ticks.
    Area,
    /// Three equal sectors, square.
    Pie,
    /// A ring in three arcs around a value, square.
    Donut,
    /// A thin ring around a value, square.
    Radial,
    /// Twenty candles on their wicks.
    Candlestick,
    /// Eighteen scattered points.
    Scatter,
    /// Six nodes and their links.
    Graph,
    /// A title over two paragraphs, at a reading measure.
    Document,
    /// Media over a title and two lines.
    Card,
    /// A page about one thing: its title and action, tabs, cards and facts.
    Detail,
}

/// A loading placeholder. Decorative unless labelled, when it announces the loading itself.
#[derive(IntoElement)]
pub struct Skeleton {
    appearance: Appearance,
    id: ElementId,
    shape: SkeletonShape,
    size: FieldSize,
    rows: Rows,
    columns: Option<usize>,
    label: Option<SharedString>,
    animated: bool,
}

impl Skeleton {
    /// Creates a placeholder for one line of text.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            shape: SkeletonShape::default(),
            size: FieldSize::default(),
            rows: Rows::Count(5),
            columns: None,
            label: None,
            animated: true,
        }
    }

    /// Selects a primitive shape or a content silhouette.
    pub fn shape(mut self, shape: SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    /// The size of what is loading, relative to Density: the thickness of a line, a ListRow's or a
    /// table's row, an Avatar, a chart's height. Defaults to `Md`.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Placeholder rows in the table, list and heatmap silhouettes, from 1 to 20 (5 by default).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Rows::Count(rows.clamp(1, 20));
        self
    }

    /// Takes the parent's height instead of a number of rows. A table, list,
    /// document or detail repeats down to its end and fades out there; the other
    /// silhouettes grow. The web's `rows="fill"`.
    pub fn fill(mut self) -> Self {
        self.rows = Rows::Fill;
        self
    }

    /// Placeholder columns in the table and heatmap silhouettes, from 1 to 12
    /// (4 in a table and 12 in a heatmap by default).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.clamp(1, 12));
        self
    }

    /// Names the placeholder, which then announces the loading as a polite status.
    /// Leave it unset when a parent owns the busy state.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Enables pulsing when the platform allows motion.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        // A placeholder shows that content is loading, so it pulses at calm
        // too; reduced motion holds it still, as the web's `motion-reduce:opacity-75`.
        let pulse = self.animated && appearance.loop_motion() != crate::LoopMotion::Pulse;
        // The Spec's muted surface, painted over its whole part on the fill that pulses.
        let paint = |slot: SpecSlot| -> AnyElement {
            let paint = SpecSlot { surface: slot.surface, ..SpecSlot::default() };
            if pulse {
                paint.apply_styled(KitSkeleton::new().absolute().inset_0().size_full(), appearance).into_any_element()
            } else {
                paint.apply_styled(div().absolute().inset_0().size_full(), appearance).into_any_element()
            }
        };
        let fills = self.rows == Rows::Fill;
        let root = div()
            .id(self.id)
            .relative()
            .when(!fills, |root| root.flex_shrink_0())
            .overflow_hidden()
            .when_some(self.label, |root, label| root.role(Role::Status).aria_label(label))
            .test_support();
        let metrics = Metrics::of(appearance, self.size);
        let resolve = |shape| spec::resolve(spec::Props { shape, size: field_step!(spec, self.size) }).root;
        let primitive = match self.shape {
            SkeletonShape::Text => Some(resolve(spec::Shape::Text)),
            SkeletonShape::Rectangle => Some(resolve(spec::Shape::Rectangle)),
            SkeletonShape::Circle => Some(resolve(spec::Shape::Circle)),
            _ => None,
        };
        if let Some(slot) = primitive {
            // The Spec's frame (height, width and radius) on the root; a line of text
            // takes the step its size reads, as the web's recipe.
            let root = SpecSlot { surface: None, ..slot }
                .apply_styled(root, appearance)
                .when(matches!(self.shape, SkeletonShape::Text), |root| root.h(px(metrics.three_xs)))
                // A rectangle filling its parent takes its whole height, as the web's.
                .when(fills && matches!(self.shape, SkeletonShape::Rectangle), |root| root.h_full());
            return root.child(paint(slot)).into_any_element();
        }
        // Density-sized rows reserve a silhouette's height, as the web's grid
        // tracks; a round one is square up to eight md controls wide. Painting
        // lays the marks out for the box the parent finally gives it.
        let drawing = Drawing {
            shape: self.shape,
            rows: self.rows,
            columns: self.columns.unwrap_or(if self.shape == SkeletonShape::Heatmap { 12 } else { 4 }),
            metrics,
            color: appearance.palette().border_muted().gpui(),
        };
        let root = if skeleton_drawing::round(self.shape) {
            root.w_full().max_w(px(metrics.md * 8.)).aspect_square()
        } else if fills {
            root.w_full().h_full().min_h(px(metrics.md * 3.))
        } else {
            root.w_full().h(px(skeleton_drawing::natural_height(self.shape, self.rows, &metrics)))
        };
        let board = canvas(|_, _, _| (), move |bounds, (), window, _| {
            skeleton_drawing::paint(&drawing, bounds, window)
        })
        .size_full();
        // The same calm pulse as GPUI Kit's skeleton, over the whole drawing.
        let board = if pulse {
            div()
                .size_full()
                .child(board)
                .with_animation(
                    "skeleton",
                    Animation::new(std::time::Duration::from_secs(2))
                        .repeat()
                        .with_easing(bounce(ease_in_out)),
                    |board, delta| board.opacity(1. - delta * 0.5),
                )
                .into_any_element()
        } else {
            board.into_any_element()
        };
        root.child(board).into_any_element()
    }
}
