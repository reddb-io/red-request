//! The selected surface of a navigation, which travels from the destination it left to the new
//! one, as the web's `selection-glide`.
use crate::{Appearance, base::motion};
use gpui_kit::{App, Bounds, ElementId, IntoElement, Pixels, Styled as _, Window, canvas, px};
use std::{cell::RefCell, rc::Rc};

/// A row's box as laid out last frame, and the region it was seen through.
type RowBox = Option<(Bounds<Pixels>, Bounds<Pixels>)>;

/// Whether `row` shows through `clip` by more than a pixel each way, as the web's `selectionBoxVisible`.
fn row_seen(row: Bounds<Pixels>, clip: Bounds<Pixels>) -> bool {
    let one = px(1.);
    row.size.width > px(0.)
        && row.size.height > px(0.)
        && row.origin.x + row.size.width > clip.origin.x + one
        && row.origin.x < clip.origin.x + clip.size.width - one
        && row.origin.y + row.size.height > clip.origin.y + one
        && row.origin.y < clip.origin.y + clip.size.height - one
}

/// Records `found`, the boxes of consecutive rows from `first`, with the region they are seen through.
fn record(boxes: &RefCell<Vec<RowBox>>, first: usize, found: Vec<Bounds<Pixels>>, clip: Bounds<Pixels>) {
    let mut boxes = boxes.borrow_mut();
    if boxes.len() < first + found.len() {
        boxes.resize(first + found.len(), None);
    }
    for (offset, row) in found.into_iter().enumerate() {
        boxes[first + offset] = Some((row, clip));
    }
}

/// While it moves, a layer beneath every row carries the surface and the edge; the current row's
/// own wait under it, transparent, until it lands. Calm, reduced motion and a row it left out of
/// sight swap at once.
pub(super) struct SelectionGlide {
    /// Every row's box as laid out last frame, then the root's at the end.
    boxes: Rc<RefCell<Vec<RowBox>>>,
    total: usize,
    /// Where the layer is, from the root's corner. `None` at rest.
    pub at: Option<Bounds<Pixels>>,
}

impl SelectionGlide {
    /// `index` is the current one of `total` rows.
    pub fn new(
        a: &Appearance,
        id: &ElementId,
        index: Option<usize>,
        total: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let boxes = window
            .use_keyed_state((id.clone(), "row-boxes"), cx, |_, _| Rc::new(RefCell::new(Vec::<RowBox>::new())))
            .read(cx)
            .clone();
        let last = window.use_keyed_state((id.clone(), "row-current"), cx, |_, _| RefCell::new(index));
        let left = last.read(cx).replace(index);
        let (to, seen, origin) = {
            let measured = boxes.borrow();
            let row = |i: Option<usize>| i.and_then(|i| measured.get(i).copied().flatten());
            // The row it left glides only while it was in sight.
            let seen = left == index || row(left).is_some_and(|(row, clip)| row_seen(row, clip));
            (row(index).map(|(row, _)| row), seen, row(Some(total)).map(|(root, _)| root.origin))
        };
        let drawn = motion::settle_edge_seen(id.clone(), index.unwrap_or(0), to, seen, a, window, cx);
        let at = drawn.zip(origin).filter(|_| drawn != to).map(|(at, origin)| Bounds { origin: at.origin - origin, size: at.size });
        Self { boxes, total, at }
    }

    /// Measures the root. Its first child, in a root that is `relative`.
    pub fn root(&self) -> impl IntoElement + use<> {
        let (boxes, total) = (self.boxes.clone(), self.total);
        canvas(
            move |root, window, _| record(&boxes, total, vec![root], window.content_mask().bounds),
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Measures consecutive rows from `first`, for the list that holds them.
    pub fn rows(&self, first: usize) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
        let boxes = self.boxes.clone();
        move |rows, window, _| record(&boxes, first, rows, window.content_mask().bounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{point, size};

    fn bounds(y: f32, height: f32) -> Bounds<Pixels> {
        Bounds { origin: point(px(0.), px(y)), size: size(px(200.), px(height)) }
    }

    /// The row a selection left glides only while it shows through its region,
    /// as the web's `selectionBoxVisible`.
    #[test]
    fn a_row_out_of_its_region_is_not_seen() {
        let region = bounds(0., 400.);
        assert!(row_seen(bounds(100., 32.), region));
        assert!(!row_seen(bounds(-40., 32.), region));
        assert!(!row_seen(bounds(-31.5, 32.), region));
        assert!(!row_seen(bounds(400., 32.), region));
        assert!(!row_seen(bounds(100., 0.), region));
    }
}
