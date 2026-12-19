//! Pins the patched GPUI text layer (`patches/README.md`) to what Blink draws,
//! with the crate's own Space Grotesk faces and the platform's text system.
//!
//! These hold only on the patched layer, which a build opts into from its root
//! manifest: native/gpui's own, and a synced crate's through the Producer's
//! `appendGpuiTestManifest` (scripts/producer/src/gpui-test-manifest.ts). On
//! the unpatched layer the baseline is GPUI's unrounded one, and they fail.

use gpui_kit::{Font, FontWeight, HeadlessAppContext, font, platform, px};
use std::sync::Arc;

fn app() -> HeadlessAppContext {
    // A headless platform has no real text system; the windowed one's shapes with
    // DirectWrite, Core Text or cosmic-text, as an application does.
    let text = platform::current_platform(false).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    app.update(|cx| {
        cx.text_system()
            .add_fonts(vec![
                include_bytes!("../../assets/fonts/SpaceGrotesk-Regular.ttf").as_slice().into(),
                include_bytes!("../../assets/fonts/SpaceGrotesk-Medium.ttf").as_slice().into(),
                include_bytes!("../../assets/fonts/SpaceGrotesk-SemiBold.ttf").as_slice().into(),
            ])
            .unwrap();
    });
    app
}

#[test]
fn with_the_patch_a_12px_line_puts_its_baseline_where_blink_does() {
    let mut app = app();
    app.update(|cx| {
        let text = cx.text_system();
        let medium = text.resolve_font(&Font { weight: FontWeight::MEDIUM, ..font("Space Grotesk") });
        // Space Grotesk's 0.984em ascent and 0.292em descent round to 12 and 4
        // at 12px; Blink floors the 13.2px line's half-leading to -2, so the
        // baseline is 10px down, not GPUI's unrounded 10.75.
        assert_eq!(text.baseline_offset(medium, px(12.), px(13.2)), px(10.));
        assert_eq!(text.baseline_offset(medium, px(12.), px(16.)), px(12.));
    });
}
