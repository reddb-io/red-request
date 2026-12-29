//! AudioMeter, VoiceInput, RadialContent and AppearanceSwitch at every size, on the pixels the web's
//! classes give (`kits/base/test/voice-sizes.test.ts`), and what each answers.

use super::reading_size_tests::check;
use super::status_size_tests::{CONTROLS, SIZES, headless, window};
use super::*;
use crate::{Appearance, ControlSize, Density, MotionLevel, TextRole};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, SharedString, Styled as _,
    TestSupportExt as _, Window, div, px, test::TestWindowExt as _,
};
use std::{cell::RefCell, rc::Rc};

/// As `check`, within a pixel, for a part made of several lines.
fn near(wrong: &mut Vec<String>, what: String, drawn: Pixels, web: Pixels) {
    if (drawn - web).abs() > px(1.) {
        wrong.push(format!("{what}: {drawn:?}, on the web {web:?}"));
    }
}

fn cell(name: impl Into<SharedString>) -> gpui_kit::Stateful<gpui_kit::Div> {
    div().id(name.into()).flex_none()
}

/// Each component at each of its sizes.
struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let fields = SIZES.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            let meter = |name: &str| AudioMeter::new(a, id(name), 0.5).size(size);
            let portrait = Avatar::new(a, id("portrait"), "Workspace", "WS");
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .child(cell(id("card")).w(px(200.)).child(meter("full")))
                .child(cell(id("line")).w(px(200.)).child(meter("wave").mode(AudioMeterMode::Waveform).samples([0., 0.5])))
                .child(meter("compact").compact(true))
                .child(cell(id("ring")).test_support().w(px(200.)).child(
                    RadialContent::new(a, "72%").title("Capacity").description("Allocated").avatar(portrait).size(size),
                ))
        });
        let controls = CONTROLS.iter().enumerate().map(|(i, &size)| {
            let id = |name: &str| SharedString::from(format!("{name}-{i}"));
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .child(VoiceInput::new(a, id("ready"), false).size(size))
                .child(VoiceInput::new(a, id("recording"), true).value(0.5).size(size))
                .child(VoiceInput::new(&a.with_control_size(size), id("group"), true).value(0.5))
        });
        div().flex().flex_col().p(px(20.)).gap(px(8.)).children(fields).children(controls)
    }
}

#[test]
fn a_level_a_button_and_a_rings_centre_are_as_large_as_on_the_web_at_every_density() {
    let mut app = headless();
    let mut wrong = Vec::new();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Calm);
        let s = a.spatial();
        let line = |role| a.text_line_height(role);
        let bar = |share: f32| (s.gap_md() * share).round();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for (i, &size) in SIZES.iter().enumerate() {
                let what = |name: &str| format!("{density:?} {size:?} {name}");
                let id = |name: &str| SharedString::from(format!("{name}-{i}"));
                let (inset, gap, thick, tall): (Pixels, Pixels, Pixels, ControlSize) = match size {
                    FieldSize::Xs => (s.gap_md(), s.gap_sm(), bar(0.5), ControlSize::Sm),
                    FieldSize::Sm => (s.inset_sm(), s.gap_sm(), bar(0.75), ControlSize::Md),
                    FieldSize::Md => (s.inset_md(), s.gap_sm(), s.gap_md(), ControlSize::Lg),
                    FieldSize::Lg => (s.inset_lg(), s.gap_md(), bar(1.5), ControlSize::Xl),
                    FieldSize::Xl => (s.inset_lg(), s.gap_md(), bar(2.), ControlSize::TwoXl),
                };
                // The two meters hold the same summary, so what differs is the drawing under it.
                let full = window.find(id("full")).bounds().size;
                let wave = window.find(id("wave")).bounds().size;
                near(&mut wrong, what("waveform over track"), wave.height - full.height, a.control_height(Some(tall)) - thick);
                check(&mut wrong, what("card width"), full.width, px(200.));
                let text = full.height - (px(1.) + inset) * 2. - gap - thick;
                let role = match size {
                    FieldSize::Xs => TextRole::Caption,
                    FieldSize::Sm => a.label_role(),
                    _ => TextRole::Body,
                };
                if size != FieldSize::Xl && (text - line(role)).abs() > px(2.) {
                    wrong.push(format!("{}: {text:?}, on the web {:?}", what("summary"), line(role)));
                }
                let compact = window.find(id("compact")).bounds().size;
                check(&mut wrong, what("compact width"), compact.width, a.control_height(Some(tall)));
                let thin = match size {
                    FieldSize::Lg => bar(0.75),
                    FieldSize::Xl => s.gap_md(),
                    _ => s.gap_sm(),
                };
                check(&mut wrong, what("compact height"), compact.height, thin);

                let (reading, around, between, portrait) = match size {
                    FieldSize::Xs => (a.label_role(), TextRole::Caption, px(0.), ControlSize::Xs),
                    FieldSize::Sm => (TextRole::Body, TextRole::Caption, px(0.), ControlSize::Xs),
                    FieldSize::Md => (TextRole::Heading, TextRole::Caption, s.gap_sm(), ControlSize::Sm),
                    FieldSize::Lg => (TextRole::Title, a.label_role(), s.gap_sm(), ControlSize::Md),
                    FieldSize::Xl => (TextRole::Display, TextRole::Body, s.gap_md(), ControlSize::Lg),
                };
                let ring = a.control_height(Some(portrait)) + line(reading) + line(around) * 2. + between * 3.;
                near(&mut wrong, what("ring"), window.find(id("ring")).bounds().size.height, ring);
            }
            for (i, &size) in CONTROLS.iter().enumerate() {
                let what = |name: &str| format!("{density:?} {size:?} {name}");
                let id = |name: &str| SharedString::from(format!("{name}-{i}"));
                let [ready, recording, group] = ["ready", "recording", "group"].map(|name| window.find(id(name)).bounds().size);
                check(&mut wrong, what("button"), ready.height, a.control_height(Some(size)));
                check(&mut wrong, what("recording button"), recording.height, a.control_height(Some(size)));
                check(&mut wrong, what("group's button"), group, recording);
                // The glyph, the gap and the level.
                let level = a.control_height(Some(FieldSize::within(size).above()));
                if recording.width < ready.width + level - (s.target_min() - px(1.)).max(px(0.)) {
                    wrong.push(format!("{}: {:?} beside {:?}", what("level"), recording.width, ready.width));
                }
            }
        })
        .unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A recording button the application answers, and two appearance switches: one it controls.
struct Answers {
    a: Appearance,
    recording: bool,
    heard: Rc<RefCell<Vec<String>>>,
}

impl Render for Answers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = &self.a;
        let options = || Density::ALL.map(|density| SelectOption::new(density.key(), density.label()));
        let told = || {
            let heard = self.heard.clone();
            move |axis: AppearanceAxis, value: &SharedString, _: &mut Window, _: &mut gpui_kit::App| {
                heard.borrow_mut().push(format!("{axis:?} {value}"));
            }
        };
        let owner = cx.weak_entity();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(20.))
            .p(px(20.))
            .child(VoiceInput::new(a, "voice", self.recording).value(0.5).on_recording_change({
                let heard = self.heard.clone();
                move |recording, _, cx| {
                    heard.borrow_mut().push(format!("record {recording}"));
                    let _ = owner.update(cx, |view, cx| {
                        view.recording = recording;
                        cx.notify();
                    });
                }
            }))
            .child(VoiceInput::new(a, "off", false).disabled(true).on_recording_change({
                let heard = self.heard.clone();
                move |_, _, _| heard.borrow_mut().push("a disabled button".into())
            }))
            .child(cell("own").test_support().w(px(200.)).child(
                AppearanceSwitch::new(a, "own-switch", AppearanceAxis::Density, "Density", options()).on_change(told()),
            ))
            .child(cell("held").test_support().w(px(200.)).child(
                AppearanceSwitch::new(a, "held-switch", AppearanceAxis::Density, "Held", options())
                    .value(Density::Tiny.key())
                    .size(FieldSize::Lg)
                    .on_change(told()),
            ))
    }
}

#[test]
fn a_recording_button_and_an_appearance_switch_ask_and_draw_what_they_are_given() {
    let mut app = headless();
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let told = heard.clone();
    let view = |a| Answers { a, recording: false, heard: told };
    let (handle, a) = window(&mut app, view, Density::Comfortable, MotionLevel::Calm);
    app.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        let trigger = window.within("held").find("select-trigger").bounds().size.height;
        assert_eq!(trigger, a.control_height(Some(ControlSize::Lg)));
    })
    .unwrap();
    let wide = |app: &mut gpui_kit::HeadlessAppContext| {
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.find("voice").bounds().size.width
        })
        .unwrap()
    };
    let before = wide(&mut app);
    for button in ["voice", "off"] {
        app.update_window(handle, |_, window, cx| window.click(button, cx)).unwrap();
        app.run_until_parked();
    }
    assert!(wide(&mut app) > before, "the level shows while it records");
    assert_eq!(*heard.borrow(), ["record true"]);
    for (switch, chosen) in [("own", Density::Spacious), ("held", Density::Compact)] {
        app.update_window(handle, |_, window, cx| window.within(switch).click("select-trigger", cx)).unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(chosen.key(), cx);
        })
        .unwrap();
        app.run_until_parked();
        app.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    }
    let spacious = format!("Density {}", Density::Spacious.key());
    let compact = format!("Density {}", Density::Compact.key());
    assert_eq!(heard.borrow()[1..], [spacious, compact]);
}
