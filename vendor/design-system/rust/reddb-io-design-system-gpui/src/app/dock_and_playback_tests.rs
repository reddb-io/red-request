//! BottomNavigation and PlaybackControls at every size, on the pixels the web's classes give
//! (`kits/app/test/dock-and-playback-sizes.test.ts`).

use super::{BottomNavigation, BottomNavigationItem, PlaybackControls};
use crate::{
    Appearance, Density, IconName, MotionLevel, TextRole,
    base::status_size_tests::{SIZES, headless, window},
};
use gpui_kit::{
    Context, ElementId, IntoElement, ParentElement as _, Pixels, Render, SharedString, Styled as _, Window, div, px,
    test::TestWindowExt as _,
};

struct Sheet(Appearance);

fn named(name: &str, step: usize) -> SharedString {
    format!("{name}-{step}").into()
}

fn part(name: &str, step: usize, part: &'static str) -> ElementId {
    ElementId::from((ElementId::from(named(name, step)), part))
}

/// A destination's own id is made of a text, not of a literal.
fn place(step: usize, id: &'static str) -> ElementId {
    ElementId::from((ElementId::from(named("dock", step)), SharedString::from(id)))
}

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().flex().flex_col().gap(px(20.)).children(SIZES.iter().enumerate().map(|(i, &size)| {
            let places = [
                BottomNavigationItem::new("home", "Home").icon(IconName::Home).href("/home"),
                BottomNavigationItem::new("inbox", "Inbox").icon(IconName::Send).badge(3),
            ];
            div()
                .child(BottomNavigation::new(a, named("dock", i), "Shop", places).current_id("home").size(size))
                .child(PlaybackControls::new(a, named("play", i), "Replay", false, 10., 60.).size(size).on_playing_change(|_, _, _| {}))
        }))
    }
}

#[test]
fn a_dock_and_a_replay_step_with_their_size_at_every_density() {
    let mut app = headless();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Calm);
        let s = a.spatial();
        let controls =
            [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        let docks = [
            (s.control_height_sm(), s.gap_md(), s.icon_size_sm(), s.gap_sm(), TextRole::Caption, s.gap_sm()),
            (s.control_height_md(), s.gap_md(), s.icon_size_md(), s.gap_sm(), TextRole::Caption, s.gap_sm()),
            (s.control_height_lg(), s.inset_sm(), s.icon_size_md(), s.gap_sm(), TextRole::Caption, s.gap_sm()),
            (s.control_height_xl(), s.inset_sm(), s.icon_size_lg(), s.gap_sm(), a.label_role(), s.gap_md()),
            (s.control_height_2xl(), s.inset_md(), s.icon_size_xl(), s.gap_md(), TextRole::Body, s.gap_md()),
        ];
        let close = |one: Pixels, other: Pixels, what: &str, step: usize| {
            assert!((one - other).abs() < px(0.6), "{density:?}, step {step}: {what} is {one:?}, not {other:?}");
        };
        app.update_window(handle, |_, window, cx| {
            for _ in 0..2 {
                window.refresh();
                window.render_frame(cx);
            }
            for (i, (floor, inset, glyph, gap, role, between)) in docks.into_iter().enumerate() {
                let (home, inbox) = (window.find(place(i, "home")).bounds(), window.find(place(i, "inbox")).bounds());
                // The selection's edge, the room above and below, the glyph, and the name under it.
                let whole = px(2.) + inset * 2. + glyph + gap + a.text_line_height(role);
                close(home.size.height, whole.max(floor).max(s.target_min()), "a destination's height", i);
                assert_eq!(home.size, inbox.size, "{density:?}, step {i}");
                close(inbox.left() - home.right(), between, "the space between destinations", i);
            }
            for (i, control) in controls.into_iter().enumerate() {
                let (play, next) = (window.find(part("play", i, "play")).bounds(), window.find(part("play", i, "step")).bounds());
                assert_eq!((play.size.height, next.size.height), (control, control), "{density:?}, step {i}");
                close(next.left() - play.right(), if i < 3 { s.gap_sm() } else { s.gap_md() }, "the space between commands", i);
            }
        })
        .unwrap();
    }
}
