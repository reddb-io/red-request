//! Marks the charts paint as the browser does: rects and rules with antialiased edges,
//! SVG text on its baseline, and dashed rules.
use gpui_kit::{Bounds, Font, Hsla, Pixels, SharedString, TextRun, Window, fill, point, px, size};

/// An SVG rect's paint: GPUI snaps a quad to whole device pixels, so each edge that
/// falls inside a pixel is painted at the share of it the rect covers, as the browser's
/// antialiasing does.
pub(super) fn paint_rect(window: &mut Window, origin: gpui_kit::Point<Pixels>, x0: f32, y0: f32, x1: f32, y1: f32, color: Hsla) {
    let scale = window.scale_factor();
    let (ox, oy) = (origin.x.as_f32() * scale, origin.y.as_f32() * scale);
    // (start, end, coverage) of each device-pixel span a range crosses.
    let spans = |a: f32, b: f32, offset: f32| -> Vec<(f32, f32, f32)> {
        let (a, b) = (offset + a * scale, offset + b * scale);
        if b <= a {
            return Vec::new();
        }
        let (first, last) = (a.floor(), b.ceil() - 1.);
        if first == last {
            return vec![(first, first + 1., b - a)];
        }
        let mut spans = vec![(first, first + 1., first + 1. - a)];
        if last > first + 1. {
            spans.push((first + 1., last, 1.));
        }
        spans.push((last, last + 1., b - last));
        spans
    };
    for (left, right, x_cover) in spans(x0, x1, ox) {
        for (top, bottom, y_cover) in spans(y0, y1, oy) {
            let cover = x_cover * y_cover;
            if cover <= 0. {
                continue;
            }
            let bounds = Bounds::new(
                point(px(left / scale), px(top / scale)),
                size(px((right - left) / scale), px((bottom - top) / scale)),
            );
            window.paint_quad(fill(bounds, color.opacity(cover)));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Anchor {
    Start,
    Middle,
    End,
}

/// SVG `<text>`: glyphs on the baseline at the point, `middle` lifting it by half the
/// x-height; a halo strokes the glyphs in the canvas first, as `paint-order="stroke"`.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_text(
    window: &mut Window,
    face: &Font,
    size: Pixels,
    text: &str,
    at: gpui_kit::Point<Pixels>,
    anchor: Anchor,
    middle: bool,
    color: Hsla,
    halo: Option<Hsla>,
) {
    if text.is_empty() {
        return;
    }
    let run = TextRun { len: text.len(), font: face.clone(), color, ..Default::default() };
    let line = window.text_system().shape_line(SharedString::from(text.to_owned()), size, &[run], None);
    let lift = if middle {
        let id = window.text_system().resolve_font(face);
        window.text_system().x_height(id, size) / 2.
    } else {
        px(0.)
    };
    let start = match anchor {
        Anchor::Start => at.x,
        Anchor::Middle => at.x - line.width() / 2.,
        Anchor::End => at.x - line.width(),
    };
    let baseline = at.y + lift;
    let mut paint = |offset: (f32, f32), color: Hsla| {
        for run in &line.runs {
            for glyph in &run.glyphs {
                let origin = point(start + glyph.position.x + px(offset.0), baseline + px(offset.1));
                let _ = window.paint_glyph(origin, run.font_id, glyph.id, size, color);
            }
        }
    };
    if let Some(halo) = halo {
        // A 3px stroke reaches 1.5px around each glyph.
        for step in 0..16 {
            let angle = step as f32 / 16. * std::f32::consts::TAU;
            paint((angle.cos() * 1.5, angle.sin() * 1.5), halo);
        }
    }
    paint((0., 0.), color);
}

/// A one-pixel dashed rule across the plot: down it at `x = position`, or along it at
/// `y = position`.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_rule(
    window: &mut Window,
    origin: gpui_kit::Point<Pixels>,
    down: bool,
    position: f32,
    length: f32,
    [on, off]: [f32; 2],
    color: Hsla,
) {
    let mut start = 0.;
    while start < length {
        let end = (start + on).min(length);
        if down {
            paint_rect(window, origin, position - 0.5, start, position + 0.5, end, color);
        } else {
            paint_rect(window, origin, start, position - 0.5, end, position + 0.5, color);
        }
        start += on + off;
    }
}
