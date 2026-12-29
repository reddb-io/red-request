//! The Skeleton's silhouettes, laid out for the box they are painted in.
//! Every measure is the web's (`kits/base/src/core/skeleton.ts`): a text line
//! keeps its thickness and only its length follows the box, up to a cap; discs,
//! dots and strokes keep their size; a chart spreads its marks over its plot.
use super::{FieldSize, SkeletonShape};
use crate::Appearance;
use gpui_kit::{
    Bounds, Hsla, LineCap, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, Window, fill,
    outline, point, px, size,
};

/// Rows a filling silhouette reserves, as the web's before it is measured.
const FILL_RESERVED: usize = 8;

/// How many rows a repeating silhouette draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rows {
    Count(usize),
    /// As many as the box holds, fading out toward its end.
    Fill,
}

impl Rows {
    fn reserved(self) -> usize {
        match self {
            Rows::Count(rows) => rows,
            Rows::Fill => FILL_RESERVED,
        }
    }

    fn drawn(self, space: f32, pitch: f32) -> usize {
        match self {
            Rows::Count(rows) => rows,
            Rows::Fill => (space.max(0.) / pitch).ceil() as usize,
        }
    }
}

/// The Density measures the silhouettes read, in pixels: the control steps are those of the
/// drawing's size, as the web's recipe sets them (`kits/base/src/skeleton.variants.ts`).
#[derive(Clone, Copy)]
pub(super) struct Metrics {
    pub three_xs: f32,
    pub two_xs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    /// A ListRow of the size.
    pub row: f32,
    /// A DataTable's row at the size.
    pub table_row: f32,
    pub gap_sm: f32,
    pub gap_md: f32,
    pub gap_lg: f32,
    pub inset_md: f32,
    pub layout_sm: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
}

impl Metrics {
    pub fn of(appearance: &Appearance, size: FieldSize) -> Self {
        let s = appearance.spatial();
        let (xl, two_xl) = (s.control_height_xl(), s.control_height_2xl());
        let ramp = [
            s.control_height_3xs(),
            s.control_height_2xs(),
            s.control_height_xs(),
            s.control_height_sm(),
            s.control_height_md(),
            s.control_height_lg(),
            xl,
            two_xl,
        ];
        // How far along the ramp the size reads, and the rows of what it stands for.
        let (along, row, table_row) = match size {
            FieldSize::Xs => (-2, s.row_xs(), s.row_xs()),
            FieldSize::Sm => (-1, s.row_sm(), s.row_sm()),
            FieldSize::Md => (0, s.row_md(), s.table_row()),
            FieldSize::Lg => (1, xl, two_xl),
            FieldSize::Xl => (2, two_xl, s.row_lg()),
        };
        // Below the first step a line is an eighth thinner each time.
        let step = |index: i32| match index + along {
            under if under < 0 => ramp[0].as_f32() * (1. + under as f32 * 0.125),
            at => ramp[at as usize].as_f32(),
        };
        Self {
            three_xs: step(0),
            two_xs: step(1),
            xs: step(2),
            sm: step(3),
            md: step(4),
            lg: step(5),
            row: row.as_f32(),
            table_row: table_row.as_f32(),
            gap_sm: s.gap_sm().as_f32(),
            gap_md: s.gap_md().as_f32(),
            gap_lg: s.gap_lg().as_f32(),
            inset_md: s.inset_md().as_f32(),
            layout_sm: s.layout_gap_sm().as_f32(),
            // The web's `rounded-sm`, as the Specs resolve it.
            radius_sm: appearance.system.tokens.typography().choice_radius.unwrap_or(2.),
            radius_md: appearance.radius().as_f32(),
            radius_lg: appearance.panel_radius().as_f32(),
        }
    }

    /// The thickness of a line of text.
    fn line(&self) -> f32 {
        self.three_xs * 0.625
    }

    /// The thickness of a finer line: a note, a heading, an axis label.
    fn fine(&self) -> f32 {
        self.three_xs * 0.5
    }
}

/// A rectangle's corner: the Theme's radius, or a drawing's own in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Corner {
    Square,
    Sm,
    Md,
    Lg,
    Px(f32),
}

/// One passive mark, in pixels from the box's origin.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Mark {
    /// A filled rectangle: left, top, width, height, corner and opacity.
    Bar(f32, f32, f32, f32, Corner, f32),
    /// A card's hairline frame: left, top, width, height.
    Frame(f32, f32, f32, f32),
    /// A filled circle: centre and radius.
    Dot(f32, f32, f32),
    /// A line and its width.
    Line((f32, f32), (f32, f32), f32),
    /// A start and cubic segments (first control, second control, end). Stroked
    /// when it has a width; otherwise closed down to `base` and filled.
    Curve((f32, f32), Vec<[(f32, f32); 3]>, Option<f32>, f32),
    /// A pie sector: centre, radius, and its two angles in degrees.
    Sector((f32, f32), f32, f32, f32),
    /// A ring's arcs: centre, radius, stroke width, and each arc's angles.
    Ring((f32, f32), f32, f32, Vec<(f32, f32)>),
}

/// Whether the silhouette is a round chart: square, and centred in its box.
pub(super) fn round(shape: SkeletonShape) -> bool {
    matches!(shape, SkeletonShape::Pie | SkeletonShape::Donut | SkeletonShape::Radial)
}

/// Whether the silhouette repeats rows down a page, and fades out when it fills one.
fn repeats(shape: SkeletonShape) -> bool {
    use SkeletonShape::*;
    matches!(shape, List | Table | Document | Detail)
}

/// The natural height a silhouette reserves; a round chart is square instead.
pub(super) fn natural_height(shape: SkeletonShape, rows: Rows, m: &Metrics) -> f32 {
    match shape {
        SkeletonShape::List => m.row * rows.reserved() as f32,
        SkeletonShape::Table => m.table_row * (rows.reserved() + 1) as f32,
        SkeletonShape::Heatmap => m.md * heatmap_rows(rows) as f32,
        SkeletonShape::Kpi => m.md * 5.,
        SkeletonShape::Card => m.md * 10.,
        SkeletonShape::Detail => m.md * 14.,
        _ => m.md * 8.,
    }
}

/// Cells share whatever height there is, so filling draws a week, not a page of rows.
fn heatmap_rows(rows: Rows) -> usize {
    match rows {
        Rows::Count(rows) => rows,
        Rows::Fill => 7,
    }
}

/// A share of the available width up to a cap: uneven lengths read as text.
type Length = (f32, f32);
const NAMES: [Length; 5] = [(0.58, 272.), (0.44, 208.), (0.66, 320.), (0.5, 240.), (0.38, 176.)];
const NOTES: [Length; 5] = [(0.36, 160.), (0.28, 128.), (0.46, 208.), (0.32, 144.), (0.26, 112.)];
const CELLS: [Length; 5] = [(0.72, 144.), (0.52, 96.), (0.84, 176.), (0.6, 120.), (0.44, 80.)];
const HEADS: [Length; 4] = [(0.48, 80.), (0.6, 64.), (0.72, 96.), (0.54, 72.)];
const PROSE: [f32; 4] = [1., 0.94, 0.98, 0.91];
const ENDS: [f32; 3] = [0.58, 0.42, 0.7];
const BARS: [f32; 6] = [0.62, 0.86, 0.72, 0.96, 0.54, 0.8];
/// The width below which each of a table's columns leaves.
const COLUMN_ROOM: [f32; 6] = [0., 0., 288., 384., 448., 512.];
/// A neutral wash of intensities: it says heatmap, never a measured value.
const HEAT: [f32; 5] = [1., 0.6, 0.3, 0.8, 0.45];
const HEIGHTS: [f32; 12] = [44., 62., 53., 78., 58., 70., 88., 66., 50., 74., 92., 80.];
const CANDLES: [f32; 20] = [
    58., 50., 54., 42., 47., 36., 40., 30., 36., 44., 38., 28., 32., 22., 27., 18., 24., 14., 20., 12.,
];
const DOTS: [(f32, f32); 18] = [
    (4., 80.), (9., 62.), (13., 74.), (18., 52.), (23., 66.), (28., 44.), (32., 58.), (37., 36.), (42., 50.),
    (48., 60.), (53., 32.), (58., 46.), (64., 26.), (69., 40.), (75., 30.), (81., 18.), (87., 34.), (95., 12.),
];
const NODES: [(f32, f32, f32); 6] =
    [(12., 30., 16.), (36., 16., 12.), (30., 76., 20.), (58., 48., 24.), (80., 20., 14.), (88., 74., 18.)];
const LINKS: [(usize, usize); 6] = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (3, 5)];
/// The web's trend and combo paths, each `S` written out with its reflected control.
const TREND: [[(f32, f32); 3]; 5] = [
    [(8., 72.), (10., 48.), (20., 52.)],
    [(30., 56.), (32., 74.), (42., 46.)],
    [(52., 18.), (56., 52.), (64., 32.)],
    [(72., 12.), (80., 40.), (88., 22.)],
    [(96., 4.), (96., 14.), (100., 12.)],
];
const COMBO: [[(f32, f32); 3]; 3] = [
    [(16., 44.), (24., 26.), (38., 30.)],
    [(52., 34.), (58., 22.), (70., 14.)],
    [(82., 6.), (88., 20.), (96., 6.)],
];

fn length((share, cap): Length, available: f32) -> f32 {
    (share * available).min(cap)
}

fn pick<T: Copy, const N: usize>(from: &[T; N], index: usize) -> T {
    from[index % N]
}

/// A bar centred on `middle`.
fn bar(x: f32, middle: f32, w: f32, h: f32) -> Mark {
    Mark::Bar(x, middle - h / 2., w, h, Corner::Sm, 1.)
}

/// A block from its top.
fn block(x: f32, y: f32, w: f32, h: f32, corner: Corner) -> Mark {
    Mark::Bar(x, y, w, h, corner, 1.)
}

/// Lays a silhouette out for a box of `w` by `h` pixels.
pub(super) fn marks(shape: SkeletonShape, rows: Rows, columns: usize, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    match shape {
        SkeletonShape::List => list(rows, w, h, m),
        SkeletonShape::Table => table(rows, columns, w, h, m),
        SkeletonShape::Heatmap => heatmap(heatmap_rows(rows), columns, w, h, m),
        SkeletonShape::Kpi => kpi(w, h, m),
        SkeletonShape::Card => card(w, h, m),
        SkeletonShape::Document => document(rows, w, h, m),
        SkeletonShape::Detail => detail(rows, w, h, m),
        SkeletonShape::Bar => bars(w, h, m),
        SkeletonShape::Graph => graph(w, h),
        SkeletonShape::Pie | SkeletonShape::Donut | SkeletonShape::Radial => round_chart(shape, w, h),
        _ => plot(shape, w, h, m),
    }
}

/// The hairline that closes a row, `bottom` pixels down.
fn rule(w: f32, bottom: f32) -> Mark {
    block(0., bottom - 1., w, 1., Corner::Square)
}

fn list(rows: Rows, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let (line, fine) = (m.line(), m.fine());
    let trailing = w >= 256.;
    let text = m.sm + m.gap_lg;
    let room = w - text - if trailing { m.gap_lg + 48. } else { 0. };
    let mut out = Vec::new();
    for row in 0..rows.drawn(h, m.row) {
        let top = row as f32 * m.row;
        let middle = top + (m.row - 1.) / 2.;
        let start = middle - (line + m.gap_sm + fine) / 2.;
        out.push(Mark::Dot(m.sm / 2., middle, m.sm / 2.));
        out.push(bar(text, start + line / 2., length(pick(&NAMES, row), room), line));
        out.push(bar(text, start + line + m.gap_sm + fine / 2., length(pick(&NOTES, row), room), fine));
        if trailing {
            out.push(bar(w - 48., middle, 48., fine));
        }
        out.push(rule(w, top + m.row));
    }
    out
}

fn table(rows: Rows, columns: usize, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    // Columns that would shrink below a readable width leave, as a real table
    // scrolls them out of view. The first names the row and takes more room.
    let shown = (0..columns).filter(|column| w >= COLUMN_ROOM.get(*column).copied().unwrap_or(672.)).count();
    let share = (w - m.inset_md * (shown - 1) as f32) / (shown as f32 + 0.6);
    let column = |index: usize| match index {
        0 => (0., share * 1.6),
        _ => (share * (index as f32 + 0.6) + m.inset_md * index as f32, share),
    };
    let (tall, middle) = (m.table_row, (m.table_row - 1.) / 2.);
    let mut out = Vec::new();
    for index in 0..shown {
        let (x, room) = column(index);
        out.push(bar(x, middle, length(pick(&HEADS, index), room), m.fine()));
    }
    out.push(rule(w, tall));
    for row in 0..rows.drawn(h - tall, tall) {
        let top = (row + 1) as f32 * tall;
        for index in 0..shown {
            let (x, room) = column(index);
            let cell = if index == 0 { pick(&NAMES, row) } else { pick(&CELLS, row * 3 + index * 2) };
            out.push(bar(x, top + middle, length(cell, room), m.line()));
        }
        out.push(rule(w, top + tall));
    }
    out
}

fn heatmap(rows: usize, columns: usize, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let cell = (w - m.gap_sm * (columns - 1) as f32) / columns as f32;
    let tall = (h - m.gap_sm * (rows - 1) as f32) / rows as f32;
    (0..rows * columns)
        .map(|index| {
            let (row, column) = (index / columns, index % columns);
            let (x, y) = (column as f32 * (cell + m.gap_sm), row as f32 * (tall + m.gap_sm));
            Mark::Bar(x, y, cell, tall, Corner::Sm, pick(&HEAT, row * 3 + column * 2 + column / 3))
        })
        .collect()
}

fn kpi(w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    // A taller box keeps the metric at its top, as it will read.
    let (line, fine, h) = (m.line(), m.fine(), h.min(m.md * 5.));
    let free = (h - line - m.md - fine) / 4.;
    let (last, comparison) = (free * 3. + line + m.md, length((0.2, 64.), w));
    vec![
        block(0., free, length((0.4, 128.), w), line, Corner::Sm),
        block(0., free * 2. + line, length((0.6, 192.), w), m.md, Corner::Md),
        block(0., last, comparison, fine, Corner::Sm),
        block(comparison + m.gap_md, last, length((0.36, 112.), w), fine, Corner::Sm),
    ]
}

fn card(w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let line = m.line();
    let media = (h - m.three_xs - line * 2. - m.gap_lg * 3.).max(0.);
    let title = media + m.gap_lg;
    let first = title + m.three_xs + m.gap_lg;
    vec![
        block(0., 0., w, media, Corner::Lg),
        block(0., title, length((0.6, 288.), w), m.three_xs, Corner::Sm),
        block(0., first, length((0.92, 544.), w), line, Corner::Sm),
        block(0., first + line + m.gap_lg, length((0.7, 416.), w), line, Corner::Sm),
    ]
}

fn document(rows: Rows, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let measure = w.min(672.);
    let paragraphs: &[usize] = if rows == Rows::Fill { &[3, 5, 4, 2] } else { &[3, 4] };
    let mut out = vec![block(0., 0., length((0.56, 320.), measure), m.sm, Corner::Md)];
    let (mut y, mut index) = (m.sm + m.layout_sm, 0);
    while y < h && (rows == Rows::Fill || index < paragraphs.len()) {
        let lines = paragraphs[index % paragraphs.len()];
        for at in 0..lines {
            let share = if at == lines - 1 { pick(&ENDS, index) } else { pick(&PROSE, index + at) };
            out.push(bar(0., y + (at as f32 + 0.5) * m.sm, share * measure, m.line()));
        }
        y += lines as f32 * m.sm + m.layout_sm;
        index += 1;
    }
    out
}

fn detail(rows: Rows, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let (line, fine) = (m.line(), m.fine());
    let action = w >= 320.;
    let room = if action { w - 96. - m.layout_sm } else { w };
    let mut out = vec![
        block(0., 0., length((0.6, 256.), room), m.xs, Corner::Md),
        block(0., m.xs + m.gap_lg, length((0.84, 384.), room), line, Corner::Sm),
    ];
    if action {
        out.push(block(w - 96., 0., 96., m.md, Corner::Md));
    }
    let mut y = (m.xs + m.gap_lg + line).max(if action { m.md } else { 0. }) + m.layout_sm;
    let mut x = 0.;
    for tab in [64., 48., 80., 56., 64.].into_iter().take(if w >= 384. { 5 } else { 3 }) {
        out.push(bar(x, y + (m.md - 1.) / 2., tab, line));
        x += tab + m.layout_sm;
    }
    y += m.md;
    out.push(rule(w, y));
    y += m.layout_sm;
    let cards = if w >= 576. { 3 } else if w >= 384. { 2 } else { 1 };
    let (wide, tall) = ((w - m.layout_sm * (cards - 1) as f32) / cards as f32, m.md * 3.);
    for index in 0..cards {
        let left = index as f32 * (wide + m.layout_sm);
        let (inner, inside) = (left + m.inset_md + 1., wide - (m.inset_md + 1.) * 2.);
        let top = y + (tall - fine - m.gap_lg - m.two_xs) / 2.;
        out.push(Mark::Frame(left, y, wide, tall));
        out.push(block(inner, top, length(pick(&NOTES, index), inside), fine, Corner::Sm));
        out.push(block(inner, top + fine + m.gap_lg, length(pick(&CELLS, index), inside), m.two_xs, Corner::Sm));
    }
    y += tall + m.layout_sm;
    let term = (w / 3.).min(192.);
    let value = term + m.inset_md;
    let facts = if rows == Rows::Fill { rows.drawn(h - y, m.lg) } else { 5 };
    for index in 0..facts {
        let middle = y + (m.lg - 1.) / 2.;
        out.push(bar(0., middle, length(pick(&CELLS, index + 1), term), fine));
        out.push(bar(value, middle, length(pick(&NAMES, index + 2), w - value), line));
        y += m.lg;
        out.push(rule(w, y));
    }
    out
}

fn bars(w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let (pitch, label) = (h / BARS.len() as f32, (0.18 * w).min(80.));
    let start = label + m.gap_lg;
    BARS.into_iter()
        .enumerate()
        .flat_map(|(index, share)| {
            let middle = (index as f32 + 0.5) * pitch;
            [bar(0., middle, label, m.fine()), bar(start, middle, share * (w - start), pitch * 0.6)]
        })
        .collect()
}

fn graph(w: f32, h: f32) -> Vec<Mark> {
    let at = |index: usize| (NODES[index].0 / 100. * w, NODES[index].1 / 100. * h);
    let links = LINKS.into_iter().map(|(from, to)| {
        // Links stop a fixed gap short of both nodes: one that ran under a
        // translucent node would show through it.
        let ((ax, ay), (bx, by)) = (at(from), at(to));
        let long = (bx - ax).hypot(by - ay).max(1.);
        let on = |t: f32| (ax + (bx - ax) * t, ay + (by - ay) * t);
        let (start, end) = ((NODES[from].2 + 8.) / long, 1. - (NODES[to].2 + 8.) / long);
        Mark::Line(on(start.min(0.5)), on(end.max(0.5)), 2.)
    });
    let nodes = (0..NODES.len()).map(|index| Mark::Dot(at(index).0, at(index).1, NODES[index].2));
    links.chain(nodes).collect()
}

fn round_chart(shape: SkeletonShape, w: f32, h: f32) -> Vec<Mark> {
    let (scale, centre) = (w.min(h) / 240., (w / 2., h / 2.));
    if shape == SkeletonShape::Pie {
        // Equal neutral sectors convey a format, never measured proportions.
        return [0., 120., 240.].map(|start| Mark::Sector(centre, 96. * scale, start - 86., start + 26.)).into();
    }
    // The donut's three arcs, 185 units long and 12 apart: 112.8° each, 7.3° gaps.
    let (width, arcs) = if shape == SkeletonShape::Donut {
        (28., vec![(-90., 22.76), (30.07, 142.83), (150.14, 262.9)])
    } else {
        (10., vec![(-90., 90.), (90., 270.)])
    };
    let inside = |y: f32, wide: f32, tall: f32| {
        block(centre.0 - wide / 2. * scale, centre.1 + y * scale, wide * scale, tall * scale, Corner::Px(4. * scale))
    };
    vec![Mark::Ring(centre, 94. * scale, width * scale, arcs), inside(-15., 76., 22.), inside(21., 52., 10.)]
}

/// A plot over its axis labels, which leave when the box is too short for them.
fn plot(shape: SkeletonShape, w: f32, h: f32, m: &Metrics) -> Vec<Mark> {
    let fine = m.fine();
    let labelled = h > 96.;
    let plot = if labelled { h - fine - m.gap_md } else { h };
    let at = |(x, y): (f32, f32)| (x / 100. * w, y / 100. * plot);
    let path = |segments: &[[(f32, f32); 3]]| segments.iter().map(|segment| segment.map(at)).collect::<Vec<_>>();
    let combo = shape == SkeletonShape::Combo;
    let pitch = w / HEIGHTS.len() as f32;
    let mut out = Vec::new();
    if labelled && (combo || shape == SkeletonShape::Column) {
        let label = (pitch * 0.56).min(40.);
        out.extend((0..HEIGHTS.len()).map(|index| bar((index as f32 + 0.5) * pitch - label / 2., h - fine / 2., label, fine)));
    } else if labelled {
        out.extend((0..4).map(|index| bar((w - 32.) / 3. * index as f32, h - fine / 2., 32., fine)));
    }
    match shape {
        SkeletonShape::Column | SkeletonShape::Combo => {
            // The combo's line runs above its columns, so nothing overlaps.
            let scale = if combo { 0.62 } else { 1. };
            for (index, height) in HEIGHTS.into_iter().enumerate() {
                let tall = height * scale / 100. * plot;
                out.push(block((index as f32 + 0.2) * pitch, plot - tall, pitch * 0.6, tall, Corner::Px(3.)));
            }
            if combo {
                out.push(Mark::Curve(at((4., 44.)), path(&COMBO), Some(3.), 0.));
            }
        }
        SkeletonShape::Line => out.push(Mark::Curve(at((0., 72.)), path(&TREND), Some(3.), 0.)),
        SkeletonShape::Area => out.push(Mark::Curve(at((0., 72.)), path(&TREND), None, plot)),
        SkeletonShape::Candlestick => {
            for (index, top) in CANDLES.into_iter().enumerate() {
                let x = (index as f32 + 0.5) * 100. / CANDLES.len() as f32;
                let bottom = top + 12. + (index * 5 % 11) as f32;
                let ((left, y), (right, end)) = (at((x - 1.3, top)), at((x + 1.3, bottom)));
                out.push(Mark::Line(at((x, top - 7.)), at((x, top)), 2.));
                out.push(block(left, y, right - left, end - y, Corner::Px(2.)));
                out.push(Mark::Line(at((x, bottom)), at((x, bottom + 8.)), 2.));
            }
        }
        SkeletonShape::Scatter => out.extend(DOTS.into_iter().map(|dot| Mark::Dot(at(dot).0, at(dot).1, 5.))),
        _ => {}
    }
    out
}

/// The web's mask on a filled page: whole down to 40 %, gone at the end.
fn fade(shape: SkeletonShape, rows: Rows, y: f32, h: f32) -> f32 {
    if rows == Rows::Fill && repeats(shape) { ((1. - y / h) / 0.6).clamp(0., 1.) } else { 1. }
}

fn stroke(width: f32, cap: LineCap) -> PathBuilder {
    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: cap,
        ..Default::default()
    }))
}

/// A silhouette and what it takes to lay it out.
#[derive(Clone, Copy)]
pub(super) struct Drawing {
    pub shape: SkeletonShape,
    pub rows: Rows,
    pub columns: usize,
    pub metrics: Metrics,
    pub color: Hsla,
}

/// Paints a silhouette into `bounds`, laid out for exactly that box.
pub(super) fn paint(drawing: &Drawing, bounds: Bounds<Pixels>, window: &mut Window) {
    let (w, h) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
    if w <= 0. || h <= 0. {
        return;
    }
    let Drawing { shape, rows, columns, ref metrics, color } = *drawing;
    let at = |(x, y): (f32, f32)| -> Point<Pixels> { point(bounds.origin.x + px(x), bounds.origin.y + px(y)) };
    let polar = |(cx, cy): (f32, f32), r: f32, degrees: f32| {
        let t = degrees.to_radians();
        at((cx + r * t.cos(), cy + r * t.sin()))
    };
    let quad = |x: f32, y: f32, w: f32, h: f32| Bounds::new(at((x, y)), size(px(w), px(h)));
    for mark in marks(shape, rows, columns, w, h, metrics) {
        let faded = |middle: f32| color.opacity(fade(shape, rows, middle, h));
        let path = match mark {
            Mark::Bar(x, y, wide, tall, corner, alpha) => {
                let radius = match corner {
                    Corner::Square => 0.,
                    Corner::Sm => metrics.radius_sm,
                    Corner::Md => metrics.radius_md,
                    Corner::Lg => metrics.radius_lg,
                    Corner::Px(radius) => radius,
                };
                let corner = px(radius.min(tall / 2.).min(wide / 2.).max(0.));
                window.paint_quad(fill(quad(x, y, wide, tall), faded(y + tall / 2.).opacity(alpha)).corner_radii(corner));
                continue;
            }
            Mark::Frame(x, y, wide, tall) => {
                let frame = outline(quad(x, y, wide, tall), faded(y + tall / 2.), Default::default());
                window.paint_quad(frame.corner_radii(px(metrics.radius_lg)));
                continue;
            }
            Mark::Dot(x, y, r) => {
                window.paint_quad(fill(quad(x - r, y - r, r * 2., r * 2.), faded(y)).corner_radii(px(r)));
                continue;
            }
            Mark::Line(from, to, width) => {
                let mut path = stroke(width, LineCap::Butt);
                path.move_to(at(from));
                path.line_to(at(to));
                path
            }
            Mark::Curve(start, segments, width, base) => {
                let mut path = width.map_or_else(PathBuilder::fill, |width| stroke(width, LineCap::Round));
                path.move_to(at(start));
                for [a, b, end] in &segments {
                    path.cubic_bezier_to(at(*end), at(*a), at(*b));
                }
                if width.is_none() {
                    let last = segments.last().map_or(start, |segment| segment[2]);
                    path.line_to(at((last.0, base)));
                    path.line_to(at((start.0, base)));
                    path.close();
                }
                path
            }
            Mark::Sector(centre, r, from, to) => {
                let mut path = PathBuilder::fill();
                path.move_to(at(centre));
                path.line_to(polar(centre, r, from));
                path.arc_to(point(px(r), px(r)), px(0.), false, true, polar(centre, r, to));
                path.close();
                path
            }
            Mark::Ring(centre, r, width, arcs) => {
                let mut path = PathBuilder::stroke(px(width));
                for (from, to) in arcs {
                    path.move_to(polar(centre, r, from));
                    path.arc_to(point(px(r), px(r)), px(0.), to - from > 180., true, polar(centre, r, to));
                }
                path
            }
        };
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}
