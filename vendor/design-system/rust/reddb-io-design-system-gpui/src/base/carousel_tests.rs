use crate::base::status_size_tests::{SIZES, headless, window};
use crate::base::{Carousel, CarouselSlide};
use crate::{Appearance, Density, MotionLevel, Scheme, TextRole};
use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, ElementId, HeadlessAppContext, IntoElement, ParentElement as _,
    Render, Styled as _, Window, WindowBounds, WindowOptions, div, open_window, platform, point, px, size,
    test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

struct Tips {
    appearance: Appearance,
    autoplay: bool,
    seen: Rc<RefCell<Vec<usize>>>,
}

impl Render for Tips {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.appearance;
        let seen = self.seen.clone();
        let slides = ["One", "Two", "Three"].map(|slide| CarouselSlide::new(slide, slide));
        a.canvas().size_full().pt(px(40.)).child(
            Carousel::new(a, "tips", "Tips", slides)
                .initial_index(if self.autoplay { 1 } else { 0 })
                .autoplay(self.autoplay)
                .interval(Duration::from_secs(1))
                .on_change(move |index, _, _| seen.borrow_mut().push(index)),
        )
    }
}

fn tips(autoplay: bool) -> (HeadlessAppContext, AnyWindowHandle, Rc<RefCell<Vec<usize>>>) {
    let text = platform::current_platform(true).text_system();
    let mut app = HeadlessAppContext::with_asset_source(text, Arc::new(crate::Assets));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let kept = seen.clone();
    let handle = app.update(|cx| {
        let appearance = Appearance::initialize(cx, Scheme::Light);
        cx.set_reduce_motion(false);
        let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(480.), px(240.)) };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: false,
            show: false,
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(|_| Tips { appearance, autoplay, seen })).unwrap().0
    });
    (app, handle, kept)
}

fn part(name: &'static str) -> ElementId {
    (ElementId::from("tips"), name).into()
}

// The web's Carousel: a labelled region, "1 of 3" between Previous and Next, and both
// wrapping past either end (kits/base/test/carousel.test.ts).
#[test]
fn reads_its_position_and_wraps_past_either_end_as_the_web_does() {
    let (mut app, handle, seen) = tips(false);
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find_by_label("Tips").is_some(), "the region takes the carousel's label");
        assert!(window.try_find_by_label("Previous slide").is_some());
        assert!(window.try_find_by_label("Next slide").is_some());
        assert!(window.try_find_by_label("Pause slide rotation").is_none(), "only where the slides change alone");
        assert!(window.try_find_by_label("1 of 3").is_some());
        assert!(window.try_find_by_label("1 of 3: One").is_some());
        window.within("tips").click(part("prev"), cx);
        window.render_frame(cx);
        assert!(window.try_find_by_label("3 of 3").is_some(), "Previous on the first slide wraps to the last");
        assert!(window.try_find_by_label("3 of 3: Three").is_some());
        window.within("tips").click(part("next"), cx);
        window.render_frame(cx);
        assert!(window.try_find_by_label("1 of 3").is_some(), "Next on the last slide wraps to the first");
        assert_eq!(seen.take(), [2, 0]);
    })
    .unwrap();
}

#[test]
fn changes_by_itself_until_the_pointer_comes_and_again_when_asked() {
    let (mut app, handle, seen) = tips(true);
    let step = |app: &mut HeadlessAppContext, act: &mut dyn FnMut(&mut Window, &mut gpui_kit::App)| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
            window.render_frame(cx);
        })
        .unwrap();
        app.run_until_parked();
    };
    let second = Duration::from_secs(1);

    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("2 of 3").is_some(), "it starts where asked"));
    app.advance_clock(second);
    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("3 of 3").is_some()));
    app.advance_clock(second);
    assert_eq!(seen.take(), [2, 0]);

    // The pointer on it stops it, and it stays stopped when the pointer leaves.
    step(&mut app, &mut |window, cx| window.hover("tips", cx));
    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("Resume slide rotation").is_some()));
    app.advance_clock(second * 3);
    assert!(seen.borrow().is_empty());

    step(&mut app, &mut |window, cx| window.click(part("rotation"), cx));
    step(&mut app, &mut |window, _| assert!(window.try_find_by_label("Pause slide rotation").is_some()));
    app.advance_clock(second);
    assert_eq!(seen.take(), [1]);

    // Nothing moves alone under reduced motion.
    app.update(|cx| cx.set_reduce_motion(true));
    step(&mut app, &mut |_, _| {});
    app.advance_clock(second * 3);
    assert!(seen.borrow().is_empty());
}

struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        div().w(px(600.)).flex().flex_col().gap(px(20.)).children(SIZES.iter().enumerate().map(|(i, &size)| {
            let slides = ["One", "Two"].map(|slide| CarouselSlide::new(slide, slide));
            Carousel::new(a, format!("sheet-{i}"), "Sheet", slides).size(size)
        }))
    }
}

// The web's `kits/base/test/carousel-sizes.test.ts`, on the pixels its classes give.
#[test]
fn the_controls_step_with_the_size_at_every_density() {
    let mut app = headless();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Calm);
        let s = a.spatial();
        let steps = [
            (s.control_height_2xs(), TextRole::Caption, s.gap_sm()),
            (s.control_height_xs(), TextRole::Caption, s.gap_sm()),
            (s.control_height_sm(), TextRole::Body, s.gap_sm()),
            (s.control_height_md(), TextRole::Body, s.gap_md()),
            (s.control_height_lg(), TextRole::Heading, s.gap_lg()),
        ];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            for (i, (control, role, over)) in steps.into_iter().enumerate() {
                let of = |piece: &'static str| {
                    window.find(ElementId::from((ElementId::from(format!("sheet-{i}")), piece))).bounds()
                };
                let close = |got: gpui_kit::Pixels, want: gpui_kit::Pixels, what: &str| {
                    assert!((got - want).abs() <= px(1.), "{what} of size {i} at {density:?}: {got:?}, not {want:?}");
                };
                close(of("prev").size.height, control, "a button");
                close(of("next").size.height, control, "a button");
                close(of("position").size.height, a.text_line_height(role), "the place");
                close(of("prev").top().min(of("position").top()) - of("slide").bottom(), over, "the space over the controls");
            }
        })
        .unwrap();
    }
}

struct Two(Appearance);

impl Render for Two {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let slides = ["One", "Two"].map(|slide| CarouselSlide::new(slide, slide));
        div().p(px(80.)).child(Carousel::new(&self.0, "tips", "Tips", slides))
    }
}

#[test]
fn a_slide_comes_in_from_the_side_it_was_turned_to() {
    for (motion, moves) in [(MotionLevel::Expressive, true), (MotionLevel::Calm, false)] {
        let mut app = headless();
        let (handle, _) = window(&mut app, Two, Density::Comfortable, motion);
        let mut draw = |turn: Option<&'static str>, wait: u64| {
            app.advance_clock(Duration::from_millis(wait));
            app.update_window(handle, |_, window, cx| {
                window.refresh();
                window.render_frame(cx);
                if let Some(turn) = turn {
                    window.click(part(turn), cx);
                    window.refresh();
                    window.render_frame(cx);
                }
                window.find(part("slide")).bounds().left()
            })
            .unwrap()
        };
        let rest = draw(None, 0);
        assert_eq!(draw(None, 16), rest, "the first slide is simply there, {motion:?}");
        // Two slides, so both ways lead to the same one: the side is the way it was turned.
        assert_eq!(draw(Some("next"), 16) > rest, moves, "{motion:?}");
        assert_eq!(draw(None, 2000), rest, "{motion:?}");
        assert_eq!(draw(Some("next"), 16) > rest, moves, "past the last slide it still turns forward, {motion:?}");
        assert_eq!(draw(None, 2000), rest, "{motion:?}");
        assert_eq!(draw(Some("prev"), 16) < rest, moves, "{motion:?}");
        assert_eq!(draw(None, 2000), rest, "{motion:?}");
    }
}
