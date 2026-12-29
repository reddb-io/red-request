//! IsometricBlock, IsometricScene and ObjectStack: the web's `isometric.ts` and its three
//! drawings of solid boxes in an isometric projection.
use super::VisualizationSize;
use super::pan_zoom::{Drawing, SceneBounds};
use super::scene::{Mark, Pen, Scene, Stroke, Trail, View};
use super::scene_viewport::SceneViewport;
use super::visualization::{SelectedChange, refusal, tint, unique};
use crate::base::{Button, ButtonVariant, motion::{self, ArrivalFrame}};
use crate::{Appearance, ControlSize, SeriesRole, TextRole, specs::object_stack as spec};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, StyledText, TestSupportExt as _, TextRun, Window, canvas, div, font, px,
};
use std::{collections::HashMap, rc::Rc};

/// A block of 4 by 3 units with its margin, in drawing units.
const PLATE: f32 = 216.;

/// The web's `blockControls`: how many md controls a drawing `width` units wide takes. A plate
/// takes half the rows a figure of the same size does, and every other drawing keeps its scale.
fn controls(size: VisualizationSize, width: f32) -> f32 {
    size.rows() / 2. * width / PLATE
}

/// A solid box of a scene, in logical units: `x` and `y` on the ground, `z` above it.
#[derive(Clone, Debug)]
pub struct IsometricItem {
    id: SharedString,
    label: SharedString,
    x: f32,
    y: f32,
    z: f32,
    width: f32,
    depth: f32,
    height: f32,
    role: SeriesRole,
    layer: Option<SharedString>,
}

impl IsometricItem {
    /// Creates a box two units wide, two deep and one high, on the ground at `x`, `y`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, x: f32, y: f32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            x,
            y,
            z: 0.,
            width: 2.,
            depth: 2.,
            height: 1.,
            role: SeriesRole::One,
            layer: None,
        }
    }

    /// How far above the ground the box stands.
    pub fn z(mut self, z: f32) -> Self {
        self.z = z;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn depth(mut self, depth: f32) -> Self {
        self.depth = depth;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The colour of its category; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }

    /// The layer it belongs to, which [`IsometricScene::layer`] can show alone.
    pub fn layer(mut self, layer: impl Into<SharedString>) -> Self {
        self.layer = Some(layer.into());
        self
    }

    fn valid(&self) -> bool {
        [self.x, self.y, self.z, self.width, self.depth, self.height].iter().all(|part| part.is_finite())
            && self.width > 0.
            && self.depth > 0.
            && self.height > 0.
            && self.z >= 0.
    }

    /// Where a corner of the box is drawn, `(dx, dy, dz)` from its own.
    fn corner(&self, dx: f32, dy: f32, dz: f32) -> (f32, f32) {
        let (x, y, z) = (self.x + dx, self.y + dy, self.z + dz);
        ((x - y) * 24., (x + y) * 12. - z * 24.)
    }

    /// The three faces in sight: left, right and top.
    fn faces(&self) -> [[(f32, f32); 4]; 3] {
        let (w, d, h) = (self.width, self.depth, self.height);
        let p = |dx, dy, dz| self.corner(dx, dy, dz);
        [
            [p(0., d, 0.), p(w, d, 0.), p(w, d, h), p(0., d, h)],
            [p(w, 0., 0.), p(w, d, 0.), p(w, d, h), p(w, 0., h)],
            [p(0., 0., h), p(w, 0., h), p(w, d, h), p(0., d, h)],
        ]
    }

    /// The drawn box: left, top, right, bottom.
    fn extent(&self) -> [f32; 4] {
        self.faces().iter().flatten().fold(
            [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY],
            |[left, top, right, bottom], (x, y)| [left.min(*x), top.min(*y), right.max(*x), bottom.max(*y)],
        )
    }
}

/// The boxes from the back to the front, and the drawing's corner and size.
struct Boxes {
    items: Vec<IsometricItem>,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

impl Boxes {
    fn new(mut items: Vec<IsometricItem>) -> Result<Self, &'static str> {
        unique(items.iter().map(|item| &item.id), "Each box needs its own id.")?;
        if !items.iter().all(IsometricItem::valid) {
            return Err("A box needs a width, a depth and a height, on or above the ground.");
        }
        items.sort_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y)).then(a.z.total_cmp(&b.z)).then_with(|| a.id.cmp(&b.id)));
        let [left, top, right, bottom] = items.iter().map(IsometricItem::extent).fold([0., 0., 1., 1.], |all: [f32; 4], own| {
            [all[0].min(own[0]), all[1].min(own[1]), all[2].max(own[2]), all[3].max(own[3])]
        });
        Ok(Self { items, left: left - 24., top: top - 24., width: right - left + 48., height: bottom - top + 48. })
    }

    /// The box and some room around it, for the camera to aim at.
    fn around(&self, id: &SharedString) -> Option<SceneBounds> {
        let [left, top, right, bottom] = self.items.iter().find(|item| item.id == *id)?.extent();
        Some(SceneBounds::new(left - self.left - 12., top - self.top - 12., right - left + 24., bottom - top + 24.))
    }

    /// The boxes as marks, their edges `line` units thick, and each that is still on its way down
    /// that much over its place.
    fn scene(
        &self,
        a: &Appearance,
        selected: Option<&SharedString>,
        line: f32,
        landing: &HashMap<SharedString, ArrivalFrame>,
    ) -> Scene {
        let palette = a.palette();
        let (ink, muted, ground) = (palette.ink.gpui(), palette.muted.gpui(), palette.canvas.gpui());
        let marks = self.items.iter().map(|item| {
            let chosen = selected == Some(&item.id);
            let color = a.series_color(item.role).gpui();
            let shades = [0.25, 0.4, if chosen { 0.35 } else { 0.15 }];
            let over = landing.get(&item.id).map_or(0., |frame| frame.offset.as_f32());
            let faces = item.faces().into_iter().zip(shades).map(|(corners, shade)| {
                let place = |(x, y): (f32, f32)| (x - self.left, y - self.top - over);
                let (x, y) = place(corners[0]);
                corners[1..]
                    .iter()
                    .map(|corner| place(*corner))
                    .fold(Trail::new(x, y), |face, (x, y)| face.l(x, y))
                    .z()
                    .paint(tint(color, ground, shade), Stroke::new(if chosen { ink } else { muted }, line))
            });
            Mark::new(item.id.clone(), item.label.clone(), faces.collect())
        });
        Scene { ground: Vec::new(), marks: marks.collect(), ..Default::default() }
    }

    /// The whole drawing, as wide as its size says and never wider than its place.
    fn picture(
        self,
        a: &Appearance,
        id: ElementId,
        label: SharedString,
        size: VisualizationSize,
        landing: HashMap<SharedString, ArrivalFrame>,
    ) -> AnyElement {
        let unit = a.control_height(Some(ControlSize::Md)).as_f32();
        let (width, height, a) = (self.width, self.height, a.clone());
        div()
            .id(id)
            .test_support()
            .role(Role::Image)
            .aria_label(label)
            .flex_none()
            .w(px(unit * controls(size, width)))
            .max_w_full()
            .aspect_ratio(width / height)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let view = View { origin: bounds.origin, scale: bounds.size.width.as_f32() / width };
                        // An edge is one pixel at every size, as the web's `non-scaling-stroke`.
                        let scene = self.scene(&a, None, 1. / view.scale.max(f32::EPSILON), &landing);
                        let opacity = |mark: &Mark| landing.get(&mark.id).map_or(1., |frame| frame.opacity);
                        scene.paint(&view, &Pen::new(&a), window, opacity);
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }
}

/// One solid box. As its dimensions change it takes its new place at once and its faces go to
/// their new corners, never past them.
#[derive(IntoElement)]
pub struct IsometricBlock {
    appearance: Appearance,
    id: ElementId,
    item: IsometricItem,
    size: VisualizationSize,
}

impl IsometricBlock {
    /// Creates a box four units wide, three deep and one high.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let item = IsometricItem::new("block", label, 0., 0.).width(4.).depth(3.);
        Self { appearance: appearance.clone(), id: id.into(), item, size: VisualizationSize::Md }
    }

    /// The box's width in drawing units.
    pub fn width(mut self, width: f32) -> Self {
        self.item.width = width;
        self
    }

    /// The box's depth in drawing units.
    pub fn depth(mut self, depth: f32) -> Self {
        self.item.depth = depth;
        self
    }

    /// The box's height in drawing units.
    pub fn height(mut self, height: f32) -> Self {
        self.item.height = height;
        self
    }

    /// The colour of its category; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.item.role = role;
        self
    }

    /// How large a unit of the drawing is, relative to Density; `Md` by default. A block of 4 by 3
    /// units is 2, 3, 5, 7 or 10 `Md` controls wide with its margin, and every drawing of one size
    /// keeps one scale, so two side by side compare. Never wider than its place.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for IsometricBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { appearance: a, id, item, size } = self;
        let label = item.label.clone();
        let mut boxes = match Boxes::new(vec![item.clone()]) {
            Ok(boxes) => boxes,
            Err(reason) => return refusal(&a, id, label, reason),
        };
        let sides = vec![item.width, item.depth, item.height];
        if let [width, depth, height] = motion::follow((id.clone(), "sides"), sides, &a, window, cx)[..] {
            boxes.items = vec![item.width(width).depth(depth).height(height)];
        }
        boxes.picture(&a, id, label, size, HashMap::new())
    }
}

/// Solid boxes the person looks around in, as the web's IsometricScene.
#[derive(IntoElement)]
pub struct IsometricScene {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    items: Vec<IsometricItem>,
    selected: Option<SharedString>,
    focused: Option<SharedString>,
    layer: Option<SharedString>,
    interactive: bool,
    size: VisualizationSize,
    on_selected_change: Option<SelectedChange>,
}

impl IsometricScene {
    /// Creates a scene from boxes that do not run through each other.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = IsometricItem>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
            selected: None,
            focused: None,
            layer: None,
            interactive: false,
            size: VisualizationSize::Md,
            on_selected_change: None,
        }
    }

    /// The selected box; the application keeps the selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Aims the camera at this box. Omitted, the scene is whole.
    pub fn focused(mut self, id: impl Into<SharedString>) -> Self {
        self.focused = Some(id.into());
        self
    }

    /// Shows only the boxes of this layer.
    pub fn layer(mut self, layer: impl Into<SharedString>) -> Self {
        self.layer = Some(layer.into());
        self
    }

    /// Selects with the pointer and the keyboard; `false` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// The viewport's height in md controls, relative to Density; `Md` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.size = size;
        self
    }

    /// Reports the box a click or a key selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for IsometricScene {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let s = a.spatial();
        let layer = self.layer;
        let items = self.items.into_iter().filter(|item| layer.is_none() || item.layer == layer).collect();
        let boxes = match Boxes::new(items) {
            Ok(boxes) => Rc::new(boxes),
            Err(reason) => return refusal(&a, self.id, self.label, reason),
        };
        let selected = self.selected;
        let select = self.on_selected_change.filter(|_| self.interactive);
        let entities = boxes.items.iter().map(|item| {
            let name = match &item.layer {
                Some(layer) => SharedString::from(format!("{}: {layer}", item.label)),
                None => item.label.clone(),
            };
            if !self.interactive {
                return div().child(name).into_any_element();
            }
            let button = Button::new(&a, (self.id.clone(), format!("entity-{}", item.id)), name)
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .pressed(selected.as_ref() == Some(&item.id));
            match select.clone() {
                Some(select) => {
                    let id = item.id.clone();
                    button.on_click(move |_, window, cx| select(id.clone(), window, cx)).into_any_element()
                }
                None => button.into_any_element(),
            }
        });
        let list = a
            .text(TextRole::Caption)
            .id((self.id.clone(), "entities"))
            .role(Role::List)
            .aria_label(format!("{} entities", self.label))
            .flex()
            .flex_wrap()
            .gap(s.gap_md())
            .text_color(a.palette().muted.gpui())
            .children(entities);
        let focus = self.focused.and_then(|id| boxes.around(&id));
        let size = (boxes.width, boxes.height);
        let drawing = {
            let (a, chosen) = (a.clone(), selected.clone());
            Drawing {
                scene: Rc::new(move |scale, _| (boxes.scene(&a, chosen.as_ref(), 1., &HashMap::new()), scale)),
                selected: selected.unwrap_or_default(),
                select,
                playing: None,
                names: Vec::new(),
            }
        };
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Figure)
            .aria_label(self.label.clone())
            .min_w_0()
            .w_full()
            .child(
                a.text(TextRole::Body)
                    .mb(s.gap_md())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(a.palette().ink.gpui())
                    .child(self.label.clone()),
            )
            .child(
                SceneViewport::drawing(&a, (self.id, "scene"), self.label, size, drawing).focus(focus).size(self.size),
            )
            .child(list)
            .into_any_element()
    }
}

/// A collection as a pile of plates, with its exact count, as the web's ObjectStack.
#[derive(IntoElement)]
pub struct ObjectStack {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    count: usize,
    max_visible: usize,
    role: SeriesRole,
    size: VisualizationSize,
}

impl ObjectStack {
    /// Creates a pile of `count` objects.
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>, count: usize) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            count,
            max_visible: 8,
            role: SeriesRole::One,
            size: VisualizationSize::Md,
        }
    }

    /// The most plates drawn, from 1 to 24; 8 by default. The count stays exact.
    pub fn max_visible(mut self, plates: usize) -> Self {
        self.max_visible = plates;
        self
    }

    /// The colour of its category; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }

    /// How large a plate is, relative to Density, and the caption under the pile; `Md` by default.
    /// A plate is 2, 3, 5, 7 or 10 `Md` controls wide with its margin, however many there are.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for ObjectStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let slots = spec::resolve(spec::Props {
            size: match self.size {
                VisualizationSize::Xs => spec::Size::Xs,
                VisualizationSize::Sm => spec::Size::Sm,
                VisualizationSize::Md => spec::Size::Md,
                VisualizationSize::Lg => spec::Size::Lg,
                VisualizationSize::Xl => spec::Size::Xl,
            },
        });
        let role = slots.caption.resolve_role(a).unwrap_or(TextRole::Caption);
        let family = slots.caption.tracking.map_or_else(
            || a.text_family(role),
            |tracking| a.tracked_sans_family(tracking.letter_spacing()),
        );
        let muted = a.palette().muted.gpui();
        let shown = self.count.min(self.max_visible.clamp(1, 24));
        let plates = (0..shown).map(|index| {
            IsometricItem::new(index.to_string(), format!("Item {}", index + 1), 0., 0.)
                .z(index as f32 * 0.5)
                .width(4.)
                .depth(3.)
                .height(0.5)
                .series(self.role)
        });
        // A plate that joins the pile while it is watched comes down onto it.
        let ids = (0..shown).map(|index| SharedString::from(index.to_string()));
        let landing = motion::row_arrivals((self.id.clone(), "plates").into(), ids, a, window, cx);
        let picture = (shown > 0).then(|| Boxes::new(plates.collect()).ok()).flatten().map(|boxes| {
            let name = format!("{}: {}", self.label, self.count);
            boxes.picture(a, (self.id.clone(), "stack").into(), name.into(), self.size, landing)
        });

        let name = format!("{}: ", self.label);
        let count = self.count.to_string();
        let rest = if self.count > shown { format!(" · {shown} representatives shown") } else { String::new() };
        // Only the count keeps its width as its digits change.
        let run = |text: &str, features| TextRun {
            len: text.len(),
            font: gpui_kit::Font { features, ..font(family.clone()) },
            color: muted,
            ..Default::default()
        };
        let mut runs = vec![run(&name, crate::kerned()), run(&count, crate::tabular_figures())];
        if !rest.is_empty() {
            runs.push(run(&rest, crate::kerned()));
        }
        slots
            .root
            .apply(div(), a)
            .id(self.id)
            .test_support()
            .role(Role::Figure)
            .aria_label(self.label)
            .w_full()
            .children(picture)
            .child(
                slots
                    .caption
                    .apply_text(div(), a)
                    .child(StyledText::new(format!("{name}{count}{rest}")).with_runs(runs)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_are_drawn_from_the_back_and_the_drawing_keeps_the_origin() {
        let boxes = Boxes::new(vec![
            IsometricItem::new("front", "Front", 4., 4.),
            IsometricItem::new("above", "Above", 1., 1.).z(1.),
            IsometricItem::new("back", "Back", 1., 1.),
        ])
        .unwrap();
        let order: Vec<_> = boxes.items.iter().map(|item| item.id.as_ref()).collect();
        assert_eq!(order, ["back", "above", "front"]);
        // One box from (1, 1): 48 to each side, and from the origin to its lowest corner.
        let one = Boxes::new(vec![IsometricItem::new("one", "One", 1., 1.)]).unwrap();
        assert_eq!((one.left, one.top, one.width, one.height), (-72., -24., 144., 120.));
        assert_eq!(one.around(&"one".into()), Some(SceneBounds::new(12., 12., 120., 96.)));
        assert_eq!(one.around(&"two".into()), None);
    }

    #[test]
    fn a_drawing_keeps_its_scale_whatever_it_holds() {
        let sizes = [VisualizationSize::Xs, VisualizationSize::Sm, VisualizationSize::Md, VisualizationSize::Lg, VisualizationSize::Xl];
        assert_eq!(sizes.map(|size| controls(size, PLATE)), [2., 3., 5., 7., 10.]);
        let block = |width, height| {
            let item = IsometricItem::new("block", "Block", 0., 0.).width(width).depth(3.).height(height);
            Boxes::new(vec![item]).unwrap().width
        };
        // What stands higher is no wider, and what is wider is drawn wider by as many units.
        assert_eq!((block(4., 1.), block(4., 9.), block(8., 1.)), (PLATE, PLATE, PLATE + 96.));
    }

    #[test]
    fn a_box_without_a_volume_or_under_the_ground_is_refused() {
        assert!(Boxes::new(vec![IsometricItem::new("flat", "Flat", 0., 0.).height(0.)]).is_err());
        assert!(Boxes::new(vec![IsometricItem::new("low", "Low", 0., 0.).z(-1.)]).is_err());
        assert!(Boxes::new(vec![IsometricItem::new("a", "A", 0., 0.), IsometricItem::new("a", "B", 4., 0.)]).is_err());
    }
}

#[cfg(all(test, feature = "test-support"))]
mod size_tests {
    use super::*;
    use crate::{Density, MotionLevel, base::status_size_tests::{headless, window}};
    use gpui_kit::{
        AnyWindowHandle, Context, HeadlessAppContext, Pixels, Render, test::TestQueryExt as _, test::TestWindowExt as _,
    };

    const SIZES: [VisualizationSize; 5] =
        [VisualizationSize::Xs, VisualizationSize::Sm, VisualizationSize::Md, VisualizationSize::Lg, VisualizationSize::Xl];

    fn id(name: &str, i: usize) -> ElementId {
        SharedString::from(format!("{name}-{i}")).into()
    }

    /// A block, one twice as wide, one in a narrow place, and a pile, at every size.
    struct Sheet(Appearance);

    impl Render for Sheet {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let a = &self.0;
            div().flex().flex_col().children(SIZES.iter().enumerate().map(|(i, &size)| {
                div()
                    .flex_none()
                    .w(px(1100.))
                    .child(IsometricBlock::new(a, id("block", i), "Block").size(size))
                    .child(IsometricBlock::new(a, id("wide", i), "Wide").width(8.).size(size))
                    .child(div().w(px(40.)).child(IsometricBlock::new(a, id("narrow", i), "Narrow").size(size)))
                    .child(ObjectStack::new(a, id("pile", i), "Pile", 3).size(size))
            }))
        }
    }

    fn draw<T>(app: &mut HeadlessAppContext, handle: AnyWindowHandle, read: impl FnOnce(&mut Window) -> T) -> T {
        app.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx);
            read(window)
        })
        .unwrap()
    }

    #[test]
    fn a_drawing_is_as_wide_as_its_size_and_never_wider_than_its_place() {
        let mut app = headless();
        let mut wrong = Vec::new();
        for density in Density::ALL {
            let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Tactile);
            let s = a.spatial();
            let md = a.control_height(Some(ControlSize::Md));
            let (caption, body) = (a.text_line_height(TextRole::Caption), a.text_line_height(TextRole::Body));
            let large = Appearance::whole_line(a.text_size(TextRole::Heading), 1.5);
            let line = [caption, caption, caption, body, large];
            let gap = [s.gap_sm(), s.gap_sm(), s.gap_md(), s.gap_md(), s.gap_lg()];
            draw(&mut app, handle, |window| {
                let mut check = |what: String, drawn: Pixels, web: Pixels| {
                    // A box stands on whole pixels; the web's keeps the fraction.
                    if (drawn - web).abs() > px(1.) {
                        wrong.push(format!("{density:?} {what}: {drawn:?}, on the web {web:?}"));
                    }
                };
                for (i, wide) in [2., 3., 5., 7., 10.].into_iter().enumerate() {
                    let block = window.find(id("block", i)).bounds().size;
                    check(format!("block {i}"), block.width, md * wide);
                    // 4 by 3 by 1 units and a margin of 24 around them.
                    check(format!("block {i} height"), block.height, md * wide * (156. / 216.));
                    let twice = window.find(id("wide", i)).bounds().size.width;
                    check(format!("wide {i}"), twice, md * wide * (312. / 216.));
                    let narrow = window.find(id("narrow", i)).bounds().size;
                    check(format!("narrow {i}"), narrow.width, px(40.).min(md * wide));
                    let pile = window.find(id("pile", i)).bounds().size;
                    let stack = window.find(ElementId::from((id("pile", i), "stack"))).bounds().size;
                    check(format!("pile {i}"), stack.width, md * wide);
                    check(format!("caption {i}"), pile.height - stack.height, gap[i] + line[i]);
                }
            });
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_plate_on_its_way_down_is_over_its_place() {
        let mut app = headless();
        let (_, a) = window(&mut app, Sheet, Density::Compact, MotionLevel::Playful);
        let plate = |id: &'static str, z| IsometricItem::new(id, id, 0., 0.).z(z);
        let boxes = Boxes::new(vec![plate("0", 0.), plate("1", 1.)]).unwrap();
        let landing = HashMap::from([(SharedString::from("1"), ArrivalFrame { opacity: 0.5, offset: px(4.) })]);
        let tops = |landing: &HashMap<SharedString, ArrivalFrame>| -> Vec<f32> {
            let pen = Pen::new(&a);
            boxes.scene(&a, None, 1., landing).marks.iter().map(|mark| mark.bounds(&pen).1).collect()
        };
        let (rest, falling) = (tops(&HashMap::new()), tops(&landing));
        assert_eq!(falling, [rest[0], rest[1] - 4.]);
    }
}
