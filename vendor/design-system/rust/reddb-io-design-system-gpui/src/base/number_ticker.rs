//! NumberTicker: a number inside a line of text that counts toward each new value.
use crate::Appearance;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div,
};

/// How a [`NumberTicker`] writes its number, like Web `format`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NumberTickerFormat {
    /// Rounded, digits grouped: "1,204".
    #[default]
    Count,
    /// Milliseconds: whole below a second ("38 ms", "<1 ms"), then seconds to two places ("1.24 s").
    Duration,
    /// A size in 1024 steps: whole bytes below 1 KB ("813 B"), then one decimal below ten
    /// ("1.5 KB") and whole from there ("12 MB").
    Bytes,
}

const BYTE_UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// Writes a NumberTicker's number, the same on every frame of a count and as the web's
/// `formatTickerValue`. A number that is not finite writes nothing.
pub fn format_ticker_value(value: f64, format: NumberTickerFormat) -> SharedString {
    if !value.is_finite() {
        return SharedString::default();
    }
    match format {
        NumberTickerFormat::Count => {
            let whole = value.round();
            let digits = format!("{}", whole.abs() as u64);
            let mut grouped = String::with_capacity(digits.len() + digits.len() / 3 + 1);
            if whole < 0.0 {
                grouped.push('-');
            }
            for (i, digit) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i) % 3 == 0 {
                    grouped.push(',');
                }
                grouped.push(digit);
            }
            grouped.into()
        }
        NumberTickerFormat::Duration if value <= 0.0 => "0 ms".into(),
        NumberTickerFormat::Duration if value < 1.0 => "<1 ms".into(),
        NumberTickerFormat::Duration if value.round() < 1000.0 => format!("{} ms", value.round()).into(),
        NumberTickerFormat::Duration => format!("{:.2} s", value / 1000.0).into(),
        NumberTickerFormat::Bytes if value <= 0.0 => "0 B".into(),
        NumberTickerFormat::Bytes if value.round() < 1024.0 => format!("{} B", value.round()).into(),
        NumberTickerFormat::Bytes => {
            let (mut size, mut unit) = (value / 1024.0, 1);
            while size >= 1023.5 && unit < BYTE_UNITS.len() - 1 {
                size /= 1024.0;
                unit += 1;
            }
            if size < 9.95 {
                format!("{size:.1} {}", BYTE_UNITS[unit]).into()
            } else {
                format!("{} {}", size.round(), BYTE_UNITS[unit]).into()
            }
        }
    }
}

/// A number inside a line of text — a row count, a response time, a size — set in the
/// code family with tabular figures, so it keeps its width while it counts. Each new
/// value is counted toward from the one on screen on the settle spring, keeping its
/// speed when the value moves mid-count; calm and reduced motion show it at once.
/// Assistive technology reads the final value. It takes the size and ink of the line
/// around it. Like Web `NumberTicker`.
#[derive(IntoElement)]
pub struct NumberTicker {
    appearance: Appearance,
    id: ElementId,
    value: f64,
    format: NumberTickerFormat,
}

impl NumberTicker {
    /// `id` keeps the count across frames: give each reading its own.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, value: f64) -> Self {
        Self { appearance: appearance.clone(), id: id.into(), value, format: NumberTickerFormat::Count }
    }

    /// How the number is written. Defaults to [`NumberTickerFormat::Count`].
    pub fn format(mut self, format: NumberTickerFormat) -> Self {
        self.format = format;
        self
    }
}

impl RenderOnce for NumberTicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The host's reduced motion is read now, so the count jumps where it should.
        let a = &self.appearance.for_app(cx);
        let shown = super::motion::count_toward(self.id.clone(), self.value, a, window, cx);
        let spec = crate::specs::number_ticker::resolve(crate::specs::number_ticker::Props {});
        spec.root
            .apply(div(), a)
            .flex_none()
            .whitespace_nowrap()
            .id(self.id)
            .test_support()
            .aria_label(format_ticker_value(self.value, self.format))
            .child(format_ticker_value(shown, self.format))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The web's `formatTickerValue` is held to these same readings in
    // kits/base/test/number-ticker.test.ts.
    #[test]
    fn each_format_writes_the_web_readings() {
        let write = |format| move |value| format_ticker_value(value, format).to_string();
        assert_eq!(
            [0.0, 7.4, 1204.0, 1_234_567.6, -0.2, -1500.0, f64::NAN].map(write(NumberTickerFormat::Count)),
            ["0", "7", "1,204", "1,234,568", "0", "-1,500", ""]
        );
        assert_eq!(
            [0.0, 0.4, 38.0, 999.4, 999.6, 1240.0].map(write(NumberTickerFormat::Duration)),
            ["0 ms", "<1 ms", "38 ms", "999 ms", "1.00 s", "1.24 s"]
        );
        assert_eq!(
            [0.0, 813.0, 1023.4, 1536.0, 10_240.0, 12.5 * 1024.0 * 1024.0, 1023.9 * 1024.0, 3.0 * 1024f64.powi(4)]
                .map(write(NumberTickerFormat::Bytes)),
            ["0 B", "813 B", "1023 B", "1.5 KB", "10 KB", "13 MB", "1.0 MB", "3.0 TB"]
        );
    }
}

#[cfg(test)]
mod layout_tests {
    use super::{NumberTicker, NumberTickerFormat};
    use crate::{Appearance, Scheme};
    use gpui_kit::{
        AppContext as _, Bounds, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
        Styled as _, Window, WindowBounds, WindowOptions, div, open_window, platform, point, px, size,
        test::TestWindowExt as _,
    };
    use std::sync::Arc;

    // Readings a count passes through, each the same number of characters.
    const SAME_LENGTH: [(&str, f64, NumberTickerFormat); 6] = [
        ("count-1", 1111.0, NumberTickerFormat::Count),
        ("count-8", 8888.0, NumberTickerFormat::Count),
        ("count-4", 4070.0, NumberTickerFormat::Count),
        ("ms-1", 111.0, NumberTickerFormat::Duration),
        ("ms-8", 888.0, NumberTickerFormat::Duration),
        ("ms-4", 407.0, NumberTickerFormat::Duration),
    ];

    struct Frame {
        appearance: Appearance,
    }

    impl Render for Frame {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.appearance;
            a.canvas().size_full().flex().flex_col().items_start().children(
                SAME_LENGTH.map(|(id, value, format)| div().child(NumberTicker::new(a, id, value).format(format))),
            )
        }
    }

    #[test]
    fn readings_of_one_length_take_one_width_so_a_count_never_jitters() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
        let handle = app.update(|cx| {
            let appearance = Appearance::initialize(cx, Scheme::Light);
            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: point(px(0.), px(0.)),
                        size: size(px(400.), px(400.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Frame { appearance }),
            )
            .unwrap()
            .0
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let width = |id: &'static str| window.find(id).bounds().size.width;
            assert_eq!(width("count-1"), width("count-8"));
            assert_eq!(width("count-1"), width("count-4"));
            assert_eq!(width("ms-1"), width("ms-8"));
            assert_eq!(width("ms-1"), width("ms-4"));
        })
        .unwrap();
    }
}
