//! DeveloperRequestInspector: the requests an application made and the one a person chose,
//! as the web's `developer-panel.ts`.
use super::explorer::{arriving, digit, quiet};
use crate::base::{
    Badge, BadgeSize, Button, ButtonVariant, DescriptionList, DescriptionListGap, DescriptionListItem, FieldSize, Input,
    TabItem, Tabs, Tone, motion, spec_sizes::field_step,
};
use crate::{
    Appearance, ContainerStep, TextRole,
    specs::{description_list, developer_request_inspector as spec},
};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClipboardItem, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    TextRun, Window, base::{ElementExt as _, LayoutDirection}, div, font, px,
};
use std::rc::Rc;

/// A measured part of a request, in milliseconds from its start.
#[derive(Clone, Debug, PartialEq)]
pub struct RequestPhase {
    label: SharedString,
    start: f64,
    duration: f64,
}

impl RequestPhase {
    /// A part, such as DNS or TLS, that began `start` milliseconds in and took `duration`.
    pub fn new(label: impl Into<SharedString>, start: f64, duration: f64) -> Self {
        Self { label: label.into(), start, duration }
    }
}

type Pairs = Vec<(SharedString, SharedString)>;

fn pairs(items: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>) -> Pairs {
    items.into_iter().map(|(name, value)| (name.into(), value.into())).collect()
}

/// A request the application recorded. It decides what is safe to show and how long to keep it.
#[derive(Clone, Debug, PartialEq)]
pub struct DeveloperRequest {
    id: SharedString,
    method: SharedString,
    target: SharedString,
    status: SharedString,
    source: Option<SharedString>,
    time: Option<SharedString>,
    duration: Option<f64>,
    request_headers: Pairs,
    response_headers: Pairs,
    request_body: Option<SharedString>,
    response_body: Option<SharedString>,
    phases: Vec<RequestPhase>,
    connection: Pairs,
    error: Option<SharedString>,
}

impl DeveloperRequest {
    /// `method` on `target`, such as GET on an address, and how it ended.
    pub fn new(
        id: impl Into<SharedString>,
        method: impl Into<SharedString>,
        target: impl Into<SharedString>,
        status: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            method: method.into(),
            target: target.into(),
            status: status.into(),
            source: None,
            time: None,
            duration: None,
            request_headers: Vec::new(),
            response_headers: Vec::new(),
            request_body: None,
            response_body: None,
            phases: Vec::new(),
            connection: Vec::new(),
            error: None,
        }
    }

    /// Where it came from, such as the name of an API.
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// When it was made, ready to read.
    pub fn time_label(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// How long it took, in milliseconds.
    pub fn duration_ms(mut self, duration: f64) -> Self {
        self.duration = Some(duration);
        self
    }

    /// The headers sent. A repeated name stays repeated.
    pub fn request_headers(
        mut self,
        headers: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>,
    ) -> Self {
        self.request_headers = pairs(headers);
        self
    }

    /// The headers received. A repeated name stays repeated.
    pub fn response_headers(
        mut self,
        headers: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>,
    ) -> Self {
        self.response_headers = pairs(headers);
        self
    }

    /// The body sent.
    pub fn request_body(mut self, body: impl Into<SharedString>) -> Self {
        self.request_body = Some(body.into());
        self
    }

    /// The body received.
    pub fn response_body(mut self, body: impl Into<SharedString>) -> Self {
        self.response_body = Some(body.into());
        self
    }

    /// The parts that were measured.
    pub fn phases(mut self, phases: impl IntoIterator<Item = RequestPhase>) -> Self {
        self.phases = phases.into_iter().collect();
        self
    }

    /// Facts about the connection, such as its protocol and address.
    pub fn connection(
        mut self,
        facts: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<SharedString>)>,
    ) -> Self {
        self.connection = pairs(facts);
        self
    }

    /// Why it got no answer.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// `filterDeveloperRequests`: what the list shows of it, never its body.
    fn holds(&self, query: &str) -> bool {
        [Some(&self.method), Some(&self.target), Some(&self.status), self.source.as_ref(), self.time.as_ref()]
            .into_iter()
            .flatten()
            .any(|text| text.to_lowercase().contains(query))
    }

    /// `developerRequestStatusTone`: a tone for an HTTP code, and none for anything else.
    fn tone(&self) -> Tone {
        let status = self.status.trim();
        let digits = status.bytes().take_while(u8::is_ascii_digit).count();
        let ends = status[digits..].chars().next().is_none_or(char::is_whitespace);
        match status.bytes().next().filter(|_| digits == 3 && ends) {
            Some(b'5') => Tone::Danger,
            Some(b'4') => Tone::Warning,
            Some(b'3') => Tone::Info,
            Some(b'2') => Tone::Success,
            _ => Tone::Neutral,
        }
    }

    fn side(&self, view: &str) -> (&Pairs, &Option<SharedString>) {
        match view {
            "request" => (&self.request_headers, &self.request_body),
            _ => (&self.response_headers, &self.response_body),
        }
    }

    /// `formatRequestDetails`: the view the person sees, to copy.
    fn details(&self, view: &str) -> String {
        let named = |pairs: &Pairs| pairs.iter().map(|(name, value)| format!("{name}: {value}")).collect::<Vec<_>>();
        let mut lines = vec![self.line()];
        match view {
            "headers" => {
                lines.push("Response headers:".into());
                lines.extend(named(&self.response_headers));
                lines.extend([String::new(), "Request headers:".into()]);
                lines.extend(named(&self.request_headers));
            }
            "timing" => {
                lines.push(format!("Total: {}", took(self.duration)));
                lines.extend(self.phases.iter().map(|phase| {
                    format!("{}: {} (start {})", phase.label, took(Some(phase.duration)), took(Some(phase.start)))
                }));
                lines.extend(named(&self.connection));
            }
            view => {
                let (headers, body) = self.side(view);
                if view == "response" {
                    lines.extend(self.error.iter().map(ToString::to_string));
                }
                lines.extend(named(headers));
                lines.extend(body.iter().flat_map(|body| [String::new(), body.to_string()]));
            }
        }
        lines.join("\n")
    }

    fn line(&self) -> String {
        format!("{} {} · {}", self.method, self.target, self.status)
    }
}

/// `formatRequestDuration`: what was not measured never reads as zero.
fn took(duration: Option<f64>) -> String {
    match duration.filter(|duration| duration.is_finite() && *duration >= 0.) {
        None => "Not measured".into(),
        Some(ms) if ms > 0. && ms < 1. => "<1 ms".into(),
        Some(ms) if ms < 1000. => format!("{} ms", ms.round()),
        Some(ms) => format!("{:.2} s", ms / 1000.),
    }
}

/// What the inspector keeps between frames.
#[derive(Default)]
struct Kept {
    selected: Option<SharedString>,
    view: SharedString,
    /// The request and the view whose details went to the clipboard.
    copied: Option<(SharedString, SharedString)>,
    width: Option<Pixels>,
}

/// The requests an application made, the latest first, beside what was sent and received.
#[derive(IntoElement)]
pub struct DeveloperRequestInspector {
    appearance: Appearance,
    id: ElementId,
    requests: Rc<[DeveloperRequest]>,
    size: FieldSize,
    tools: Option<AnyElement>,
    actions: Option<Box<dyn FnOnce(&SharedString) -> AnyElement>>,
    on_clear: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl DeveloperRequestInspector {
    /// The requests in the order they were made.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, requests: impl Into<Rc<[DeveloperRequest]>>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            requests: requests.into(),
            size: FieldSize::default(),
            tools: None,
            actions: None,
            on_clear: None,
        }
    }

    /// The bars, the rows, the detail and the controls together, relative to Density. Defaults to
    /// `Md`. Every control stands one step below it. Inside a [`super::DeveloperPanel`] give both
    /// the same size, which the web's inspector takes from the panel.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// The application's own content, in a Tools view.
    pub fn tools(mut self, tools: impl IntoElement) -> Self {
        self.tools = Some(tools.into_any_element());
        self
    }

    /// Controls for the chosen request, which it receives by id. One step below the inspector, `Sm`
    /// at `Md`, they are as tall as the ones around them.
    pub fn request_actions<E: IntoElement>(mut self, actions: impl FnOnce(&SharedString) -> E + 'static) -> Self {
        self.actions = Some(Box::new(move |id| actions(id).into_any_element()));
        self
    }

    /// Called when the person asks to clear the list. Without it there is nothing to press.
    pub fn on_clear(mut self, clear: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(clear));
        self
    }
}

impl RenderOnce for DeveloperRequestInspector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Every control stands one step below the inspector.
        let controls = self.size.header();
        let a = &self.appearance.with_control_size(controls);
        let slots = spec::resolve(spec::Props { size: field_step!(spec, self.size) });
        let role = slots.root.resolve_role(a).unwrap_or(TextRole::Caption);
        // The face of the text around, for what has to measure it.
        let family = slots.root.tracking.map_or_else(
            || a.text_family(role),
            |tracking| a.tracked_sans_family(tracking.letter_spacing()),
        );
        let s = a.spatial();
        let p = a.palette();
        let id = self.id;
        let (line, muted, ink) = (p.border_muted().gpui(), p.muted.gpui(), p.ink.gpui());
        let kept = window.use_keyed_state((id.clone(), "kept"), cx, |_, _| Kept::default());
        let query = window.use_keyed_state((id.clone(), "query"), cx, |window, cx| {
            InputState::new(window, cx).placeholder("Filter requests")
        });
        let needle = query.read(cx).value().trim().to_lowercase();
        // A request made while the list is watched comes in as a new row does; one that the filter
        // brings back was here all along.
        let joining =
            motion::row_arrivals(id.clone(), self.requests.iter().rev().map(|request| request.id.clone()), a, window, cx);
        let found: Vec<&DeveloperRequest> = self.requests.iter().rev().filter(|request| request.holds(&needle)).collect();
        let (selected, chosen, copied, width) = {
            let kept = kept.read(cx);
            (kept.selected.clone(), kept.view.clone(), kept.copied.clone(), kept.width)
        };
        let active = found.iter().find(|request| Some(&request.id) == selected.as_ref()).or(found.first()).copied();
        let mut views = vec![("request", "Request"), ("response", "Response"), ("headers", "Headers"), ("timing", "Timing")];
        if self.tools.is_some() {
            views.push(("tools", "Tools"));
        }
        let shown = views.iter().position(|(view, _)| chosen == *view).unwrap_or(0);
        let view = views[shown].0;
        let wide = width.is_none_or(|width| width >= a.container(ContainerStep::Lg));
        // Two parts to three, and the list never under 16rem.
        let list_width = width.map(|width| if wide { (width * 0.4).max(px(256.)) } else { width });
        // A row is one line where the target has room, and two in a narrow list. Larger text
        // needs more of it.
        let room = a.container(match self.size {
            FieldSize::Xs | FieldSize::Sm | FieldSize::Md => ContainerStep::Md,
            FieldSize::Lg => ContainerStep::Lg,
            FieldSize::Xl => ContainerStep::TwoXl,
        });
        let one_line = list_width.is_none_or(|width| width >= room);
        let copied = copied.is_some_and(|(id, of)| of == view && active.is_some_and(|active| active.id == id));

        let character = digit(family.clone(), a.text_size(role), window);
        let badge = match self.size {
            FieldSize::Xs | FieldSize::Sm => BadgeSize::ThreeXs,
            FieldSize::Md => BadgeSize::TwoXs,
            FieldSize::Lg => BadgeSize::Xs,
            FieldSize::Xl => BadgeSize::Sm,
        };
        // How a request ended. It comes in once when its answer arrives.
        let ended = |place: &'static str, request: &DeveloperRequest, window: &mut Window, cx: &mut App| {
            let key = |part: &str| ElementId::from((id.clone(), format!("{place}-{part}-{}", request.id)));
            let answered = motion::text_arrival(key("answer"), &request.status, a, window, cx);
            let status = slots
                .status
                .apply(div(), a)
                .id(key("status"))
                .test_support()
                .child(Badge::new(a, key("badge"), request.status.clone()).size(badge).tone(request.tone()))
                .child(div().text_color(muted).child(took(request.duration)));
            arriving(status, answered)
        };
        let mut rows = Vec::with_capacity(found.len());
        for request in found.iter().copied() {
            let on = active.is_some_and(|active| active.id == request.id);
            let (kept, chosen) = (kept.clone(), request.id.clone());
            let note = |text: &Option<SharedString>, digits: f32| {
                text.clone().map(|text| div().flex_none().max_w(character * digits).truncate().text_color(muted).child(text))
            };
            let run = || slots.run.apply(div(), a);
            let about = run().children(note(&request.time, 10.)).children(note(&request.source, 8.));
            let target = run()
                .child(div().flex_none().child(request.method.clone()))
                .child(div().min_w_0().truncate().child(request.target.clone()));
            let status = ended("row", request, window, cx);
            let key = (id.clone(), format!("request-{}", request.id));
            let row = quiet(a, key, request.line(), Some(on), move |_, cx| {
                kept.update(cx, |kept, cx| {
                    kept.selected = Some(chosen.clone());
                    cx.notify();
                })
            })
            .text_color(ink);
            let row = slots.row.apply_styled(row, a).map(|row| {
                if one_line {
                    row.child(about).child(target.flex_1()).child(status)
                } else {
                    let above = run().justify_between().child(about).child(status);
                    row.flex_col().items_stretch().justify_center().gap(px(2.)).py(s.gap_sm()).child(above).child(target)
                }
            });
            rows.push(arriving(row, joining.get(&request.id).copied()));
        }
        let reading_line = slots.root.resolve_line_height(a).unwrap_or(a.text_line_height(role));
        let list = div()
            .id((id.clone(), "requests"))
            .test_support()
            .role(Role::Region)
            .aria_label("Requests")
            .min_w_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .border_color(line)
            .bg(p.sunken.gpui())
            .child(
                slots
                    .bar
                    .apply(div(), a)
                    .flex_none()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(a, (id.clone(), "filter"), &query, "Filter requests").size(controls)),
                    )
                    .children(self.on_clear.map(|clear| {
                        Button::new(a, (id.clone(), "clear"), "Clear")
                            .accessible_label("Clear requests")
                            .variant(ButtonVariant::Ghost)
                            .size(controls)
                            .on_click(move |_, window, cx| clear(window, cx))
                    })),
            )
            .child(
                div()
                    .id((id.clone(), "rows"))
                    .min_h_0()
                    .when(!wide, |list| list.max_h(reading_line * 12.))
                    .overflow_y_scroll()
                    .children(rows)
                    .when(found.is_empty(), |list| {
                        let why =
                            if self.requests.is_empty() { "No requests recorded." } else { "No requests match the filter." };
                        list.child(slots.cell.apply_text(div(), a).text_color(muted).child(why))
                    }),
            );

        // Another request comes in once in the place of the last, and another view from the side
        // it was turned to. The views keep still.
        let entry = active.map_or("", |request| request.id.as_ref());
        let turned = motion::text_arrival((id.clone(), "entry").into(), entry, a, window, cx);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let page = motion::page_turn((id.clone(), "view").into(), shown as i64, rtl, a, window, cx);

        let strong = |name: &'static str| div().font_weight(FontWeight::MEDIUM).child(name);
        let nothing = || div().text_color(muted).child("Not available.").into_any_element();
        let listed = |key: &'static str, name: &'static str, items: &Pairs| {
            let body = if items.is_empty() {
                nothing()
            } else {
                let items = items.iter().enumerate().map(|(index, (term, detail))| {
                    DescriptionListItem::new((id.clone(), format!("{key}-{index}")), term.clone(), detail.clone())
                });
                DescriptionList::new(a, (id.clone(), key), name, items)
                    .size(field_step!(description_list, self.size))
                    .gap(DescriptionListGap::Small)
                    .into_any_element()
            };
            div().child(strong(name)).child(body)
        };
        let stack = || slots.stack.apply(div(), a);
        let code = |text: SharedString| slots.code.apply_text(div(), a).child(text);
        let content: AnyElement = match (active, view) {
            (_, "tools") => div().children(self.tools).into_any_element(),
            (None, _) => div().text_color(muted).child("Select a request to inspect it.").into_any_element(),
            (Some(request), view) => {
                let content = match view {
                    "headers" => stack()
                        .child(listed("response-headers", "Response headers", &request.response_headers))
                        .child(listed("request-headers", "Request headers", &request.request_headers)),
                    "timing" => {
                        let phases = if request.phases.is_empty() {
                            div().text_color(muted).child("Timing phases not available.").into_any_element()
                        } else {
                            let cell = |text: SharedString| slots.cell.apply_text(div(), a).child(text);
                            let around = slots.cell.resolve_padding_x(a) * 2.;
                            let width = |text: SharedString, bold: bool| {
                                let mut face = font(family.clone());
                                face.weight = if bold { FontWeight::BOLD } else { FontWeight::NORMAL };
                                let run = TextRun { len: text.len(), font: face, ..Default::default() };
                                window.text_system().shape_line(text, a.text_size(role), &[run], None).width
                            };
                            let column = |name: &'static str, bold: bool, read: &dyn Fn(&RequestPhase) -> SharedString| -> Div {
                                let cells = request.phases.iter().map(|phase| {
                                    cell(read(phase)).when(bold, |cell| cell.font_weight(FontWeight::BOLD))
                                });
                                // The columns share the row as a browser's table does, by what each holds.
                                let most = request.phases.iter().map(|phase| width(read(phase), bold));
                                let most = most.fold(width(name.into(), true), Pixels::max) + around;
                                let mut column = div();
                                column.style().flex_grow = Some(most.as_f32());
                                column.min_w_0().child(cell(name.into()).font_weight(FontWeight::BOLD)).children(cells)
                            };
                            div()
                                .id((id.clone(), "phases"))
                                .test_support()
                                .role(Role::Table)
                                .aria_label("Measured phases")
                                .flex()
                                .child(column("Phase", true, &|phase| phase.label.clone()))
                                .child(column("Start", false, &|phase| took(Some(phase.start)).into()))
                                .child(column("Duration", false, &|phase| took(Some(phase.duration)).into()))
                                .into_any_element()
                        };
                        stack().child(format!("Total: {}", took(request.duration))).child(phases).when(
                            !request.connection.is_empty(),
                            |stack| stack.child(listed("connection", "Connection", &request.connection)),
                        )
                    }
                    view => {
                        let (headers, body) = request.side(view);
                        let body = body.clone().map_or_else(nothing, |body| code(body).into_any_element());
                        stack()
                            .child(code(request.line().into()))
                            .children(request.error.clone().filter(|_| view == "response"))
                            .child(listed("headers", "Headers", headers))
                            .child(div().child(strong("Body")).child(body))
                    }
                };
                arriving(content.id((id.clone(), "reading")).test_support(), turned).into_any_element()
            }
        };
        let actions = self.actions;
        let summary = active.map(|request| {
            let mut target = div()
                .min_w_0()
                .flex_shrink(1.)
                .flex_basis(digit(a.mono_family(), a.text_size(role), window) * 20.)
                .truncate()
                .font_family(a.mono_family())
                .child(request.target.clone());
            target.style().flex_grow = Some(1.);
            let status = ended("summary", request, window, cx);
            let summary = slots
                .summary
                .apply(div(), a)
                .id((id.clone(), "summary"))
                .test_support()
                .child(request.method.clone())
                .child(target)
                .child(status)
                .children(actions.map(|actions| slots.run.apply(div(), a).flex_none().ml_auto().child(actions(&request.id))));
            arriving(summary, turned)
        });
        let copy = active.filter(|_| view != "tools").map(|request| {
            let (kept, text) = (kept.clone(), request.details(view));
            let of = (request.id.clone(), SharedString::from(view));
            Button::new(a, (id.clone(), "copy"), if copied { "Copied." } else { "Copy details" })
                .variant(ButtonVariant::Ghost)
                .size(controls)
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                    kept.update(cx, |kept, cx| {
                        kept.copied = Some(of.clone());
                        cx.notify();
                    })
                })
        });
        let tabs = {
            let kept = kept.clone();
            let items = views.iter().map(|(view, label)| TabItem::tab(*view, *label));
            Tabs::new(a, (id.clone(), "views"), "Request views", items)
                .size(controls.into())
                .list_only(true)
                .bare(true)
                .value(view)
                .on_change(move |view, _, cx| {
                    kept.update(cx, |kept, cx| {
                        kept.view = view.clone();
                        cx.notify();
                    })
                })
        };
        let reader = div()
            .id((id.clone(), "details"))
            .test_support()
            .role(Role::Region)
            .aria_label("Request details")
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(summary)
            .child(
                slots
                    .header
                    .apply(div(), a)
                    .flex_none()
                    .items_center()
                    .gap(s.gap_sm())
                    .when(!a.quiet_defaults(), |header| header.border_b_1().border_color(line))
                    .child(div().flex_1().min_w_0().child(tabs))
                    .children(copy.map(|copy| div().flex_none().child(copy))),
            )
            .child(
                slots
                    .detail
                    .apply_text(div(), a)
                    .id((id.clone(), "content"))
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(div().when_some(page, |content, page| content.relative().left(page.shift).opacity(page.opacity)).child(content)),
            );

        slots
            .root
            .apply(div(), a)
            .id(id)
            .test_support()
            .size_full()
            .map(|frame| {
                if wide {
                    let list = list.flex_none().border_r_1();
                    let list = list_width.into_iter().fold(list, |list, width| list.w(width));
                    frame.child(list).child(reader.flex_1())
                } else {
                    frame.flex_col().overflow_y_scroll().child(list.flex_none().border_b_1()).child(reader.flex_none())
                }
            })
            .on_prepaint(move |bounds, _, cx| {
                let measured = Some(bounds.size.width);
                if kept.read(cx).width != measured {
                    kept.update(cx, |kept, cx| {
                        kept.width = measured;
                        cx.notify();
                    });
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_reads_and_copies_as_the_webs() {
        let request = |status: &'static str| DeveloperRequest::new("1", "GET", "/orders", status);
        let tones = ["204", "302 Found", "404", "503", "101", "2000", "failed", ""].map(|status| request(status).tone());
        assert_eq!(tones[..4], [Tone::Success, Tone::Info, Tone::Warning, Tone::Danger]);
        assert!(tones[4..].iter().all(|tone| *tone == Tone::Neutral));
        let read = [None, Some(-1.), Some(0.), Some(0.4), Some(41.6), Some(1420.)].map(took);
        assert_eq!(read, ["Not measured", "Not measured", "0 ms", "<1 ms", "42 ms", "1.42 s"]);
        let full = request("200")
            .source("Orders")
            .duration_ms(41.)
            .response_headers([("content-type", "application/json")])
            .response_body("{}")
            .phases([RequestPhase::new("DNS", 0., 4.)]);
        assert!(full.holds("orders") && full.holds("get") && !full.holds("json"));
        assert_eq!(full.details("request"), "GET /orders · 200");
        assert_eq!(full.details("response"), "GET /orders · 200\ncontent-type: application/json\n\n{}");
        assert_eq!(full.details("timing"), "GET /orders · 200\nTotal: 41 ms\nDNS: 4 ms (start 0 ms)");
        assert_eq!(
            full.details("headers"),
            "GET /orders · 200\nResponse headers:\ncontent-type: application/json\n\nRequest headers:"
        );
    }
}
