//! A bar in equal parts, as the web's `segments` and `segmentColumns` of Meter and Progress.

use crate::Appearance;
use gpui_kit::{
    App, Div, Hsla, ParentElement as _, Pixels, Styled as _, base::LogicalStyledExt as _, div, prelude::FluentBuilder as _,
    px, relative,
};

/// The most parts a bar is drawn in. The reading itself stays exact.
const MOST: usize = 128;

/// How a bar is cut: into how many parts, and how many of them stand on one line.
#[derive(Clone, Copy, Default)]
pub(super) struct Segments {
    pub count: Option<usize>,
    pub columns: Option<usize>,
}

impl Segments {
    /// How full each part is at `percent`, from 0 to 1, line by line, and how many one line holds.
    /// `None` for a bar in one piece.
    fn lines(self, percent: f32) -> Option<(usize, Vec<Vec<f32>>)> {
        let count = self.count?.clamp(1, MOST);
        let columns = self.columns.unwrap_or(count).clamp(1, count);
        let lit = percent.clamp(0., 100.) / 100. * count as f32;
        let parts: Vec<f32> = (0..count).map(|at| (lit - at as f32).clamp(0., 1.)).collect();
        Some((columns, parts.chunks(columns).map(<[f32]>::to_vec).collect()))
    }

    /// The parts, each as thick as the bar of its size. `grown` is what a swelling bar takes on
    /// each side; a line gives it back as a margin, so nothing around it moves.
    pub fn track(self, a: &Appearance, percent: f32, thickness: Pixels, grown: Pixels, ground: Hsla, fill: Hsla, cx: &App) -> Option<Div> {
        let (columns, lines) = self.lines(percent)?;
        let gap = a.spatial().gap_sm();
        let radius = thickness / 2.;
        let lines = lines.into_iter().map(|line| {
            let parts = (0..columns).map(|at| {
                let part = div().flex_1().min_w_0().h_full();
                // A last line that is not full keeps its parts as wide as those above.
                let Some(&lit) = line.get(at) else { return part };
                part.relative().overflow_hidden().rounded(radius).bg(ground).when(lit > 0., |part| {
                    part.child(div().absolute().inset_s(px(0.), cx).top_0().h_full().w(relative(lit)).rounded(radius).bg(fill))
                })
            });
            div().w_full().flex().flex_row_dir(cx).gap(gap).h(thickness + grown * 2.).my(-grown).children(parts.collect::<Vec<_>>())
        });
        Some(div().flex().flex_col().gap(gap).children(lines.collect::<Vec<_>>()))
    }
}

#[cfg(test)]
mod tests {
    use super::Segments;

    fn lines(count: usize, columns: Option<usize>, percent: f32) -> (usize, Vec<Vec<f32>>) {
        Segments { count: Some(count), columns }.lines(percent).expect("cut")
    }

    // The web's `segmentGeometry` is held to these same readings in
    // kits/base/test/framework-operational.test.ts.
    #[test]
    fn the_reading_lights_the_parts_in_order() {
        assert_eq!(lines(4, None, 62.5), (4, vec![vec![1., 1., 0.5, 0.]]));
        assert_eq!(lines(5, Some(2), 60.), (2, vec![vec![1., 1.], vec![1., 0.], vec![0.]]));
        assert_eq!(lines(3, Some(9), 100.), (3, vec![vec![1.; 3]]));
        assert_eq!(lines(0, Some(0), 50.), (1, vec![vec![0.5]]));
        assert_eq!(lines(400, None, 100.).0, 128);
        assert!(Segments::default().lines(50.).is_none());
    }
}
