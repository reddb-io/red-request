//! GeoMap: the web's `geo-map.ts`: named places and the routes between them on a plain map of
//! the world. The application brings the land; the map asks no service for it.
use super::VisualizationSize;
use super::chart_paint::Anchor;
use super::mark_list::{Choice, Listed, disclosure, list, rows};
use super::pan_zoom::{Drawing, PanZoomViewport};
use super::scene::{Label, Mark, Scene, Shape, Stroke, Trail};
use super::visualization::{SelectedChange, refusal, unique};
use crate::{Appearance, SeriesRole, TextRole};
use gpui_kit::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, font,
};
use std::collections::HashSet;
use std::rc::Rc;

/// A place, by its WGS84 latitude and longitude in degrees.
#[derive(Clone, Debug)]
pub struct GeoMapPoint {
    id: SharedString,
    label: SharedString,
    latitude: f64,
    longitude: f64,
    description: Option<SharedString>,
    value: Option<f64>,
    role: Option<SeriesRole>,
}

impl GeoMapPoint {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, latitude: f64, longitude: f64) -> Self {
        Self { id: id.into(), label: label.into(), latitude, longitude, description: None, value: None, role: None }
    }

    /// Says more about the place, in its name and in the list.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Scales the circle area by a non-negative quantity. Omit for a pin.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// The colour of its category. Pins use the first series and bubbles the second.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// A link between two places. It crosses the date line when that is shorter.
#[derive(Clone, Debug)]
pub struct GeoMapRoute {
    id: SharedString,
    label: SharedString,
    source: SharedString,
    target: SharedString,
    role: SeriesRole,
}

impl GeoMapRoute {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), source: source.into(), target: target.into(), role: SeriesRole::One }
    }

    /// The colour of its category; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }
}

/// A piece of land, as a GeoJSON polygon's coordinates: its outline, then its holes, each a
/// closed ring of `[longitude, latitude]`.
pub type GeoMapPolygon = Vec<Vec<[f64; 2]>>;

/// A country or custom region. One value applies to all of its polygons.
#[derive(Clone, Debug)]
pub struct GeoMapRegion {
    id: SharedString,
    label: SharedString,
    value: f64,
    polygons: Vec<GeoMapPolygon>,
}

impl GeoMapRegion {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value: f64,
        polygons: impl IntoIterator<Item = GeoMapPolygon>,
    ) -> Self {
        Self { id: id.into(), label: label.into(), value, polygons: polygons.into_iter().collect() }
    }
}

fn maximum(mut values: impl Iterator<Item = f64>) -> Result<f64, &'static str> {
    values.try_fold(0_f64, |max, value| {
        if !value.is_finite() || value < 0. {
            return Err("Map values must be finite and non-negative.");
        }
        Ok(max.max(value))
    })
}

#[derive(Clone, Copy)]
struct MapColors {
    region: SeriesRole,
    bubble: SeriesRole,
}

struct Area {
    rings: Vec<Vec<(f32, f32)>>,
    opacity: Option<f32>,
}

struct Bubble {
    radius: Option<f32>,
    caption: SharedString,
}

impl Bubble {
    fn scaled_radius(&self, scale: f32) -> Option<f32> {
        self.radius.map(|radius| radius * scale.min(1.))
    }

    fn offset(&self, scale: f32) -> f32 {
        (self.scaled_radius(scale).unwrap_or_default() + 5.).max(12.)
    }
}

const WIDTH: f32 = 1000.;
const HEIGHT: f32 = 500.;

/// The equirectangular projection. It is no measure of distance or area.
fn project(longitude: f64, latitude: f64) -> Result<(f32, f32), &'static str> {
    if !(-180. ..=180.).contains(&longitude) || !(-90. ..=90.).contains(&latitude) {
        return Err("A place needs a latitude and a longitude in range.");
    }
    Ok((((longitude + 180.) / 360.) as f32 * WIDTH, ((90. - latitude) / 180.) as f32 * HEIGHT))
}

/// A route's two ends and how far it bends, drawn again on the far side of the date line.
struct Path {
    from: (f32, f32),
    to: (f32, f32),
    bend: f32,
    again: Option<f32>,
}

impl Path {
    fn new((x1, y1): (f32, f32), (mut x2, y2): (f32, f32)) -> Self {
        if x2 - x1 > WIDTH / 2. {
            x2 -= WIDTH;
        }
        if x2 - x1 < -WIDTH / 2. {
            x2 += WIDTH;
        }
        let again = if x2 < 0. {
            Some(WIDTH)
        } else if x2 > WIDTH {
            Some(-WIDTH)
        } else {
            None
        };
        Self { from: (x1, y1), to: (x2, y2), bend: ((x2 - x1).hypot(y2 - y1) * 0.15).min(60.), again }
    }

    fn trails(&self, scale: f32) -> impl Iterator<Item = Trail> {
        let ((x1, y1), (x2, y2)) = (self.from, self.to);
        [Some(0.), self.again].into_iter().flatten().map(move |shift| {
            Trail::new((x1 + shift) * scale, y1 * scale).q(
                ((x1 + x2) / 2. + shift) * scale,
                ((y1 + y2) / 2. - self.bend) * scale,
                (x2 + shift) * scale,
                y2 * scale,
            )
        })
    }
}

/// Everything placed on the map, in its own units.
struct Atlas {
    points: Vec<GeoMapPoint>,
    places: Vec<(f32, f32)>,
    routes: Vec<(SeriesRole, Path)>,
    land: Vec<Area>,
    bubbles: Vec<Bubble>,
    region_max: f64,
}

impl Atlas {
    fn new(
        points: Vec<GeoMapPoint>,
        routes: &[GeoMapRoute],
        geography: &[GeoMapPolygon],
        regions: &[GeoMapRegion],
        max_bubble_radius: f32,
    ) -> Result<Self, &'static str> {
        if !max_bubble_radius.is_finite() || max_bubble_radius <= 0. {
            return Err("The maximum bubble radius must be finite and positive.");
        }
        unique(regions.iter().map(|region| &region.id), "Each region needs its own id.")?;
        let region_max = maximum(regions.iter().map(|region| region.value))?;
        let point_max = maximum(points.iter().filter_map(|point| point.value))?;
        let bubbles = points
            .iter()
            .map(|point| Bubble {
                radius: point.value.map(|v| if v == 0. { 0. } else { max_bubble_radius * (v / point_max).sqrt() as f32 }),
                caption: match point.value {
                    Some(value) => format!("{} · {value}", point.label).into(),
                    None => point.label.clone(),
                },
            })
            .collect();
        unique(points.iter().map(|point| &point.id), "Each place needs its own id.")?;
        unique(routes.iter().map(|route| &route.id), "Each route needs its own id.")?;
        let places = points.iter().map(|point| project(point.longitude, point.latitude)).collect::<Result<Vec<_>, _>>()?;
        let place = |id: &SharedString| {
            points.iter().position(|point| point.id == *id).map(|index| places[index]).ok_or("A route names a place that is not there.")
        };
        let routes = routes
            .iter()
            .map(|route| Ok((route.role, Path::new(place(&route.source)?, place(&route.target)?))))
            .collect::<Result<Vec<_>, &'static str>>()?;
        let ring = |ring: &Vec<[f64; 2]>| {
            if ring.len() < 4 {
                return Err("A ring of land needs at least four positions.");
            }
            ring.iter().map(|&[longitude, latitude]| project(longitude, latitude)).collect::<Result<Vec<_>, _>>()
        };
        let area = |polygon: &GeoMapPolygon, opacity| {
            let rings = polygon.iter().map(ring).collect::<Result<Vec<_>, _>>()?;
            Ok::<_, &'static str>(Area { rings, opacity })
        };
        let mut land = geography.iter().map(|polygon| area(polygon, None)).collect::<Result<Vec<_>, _>>()?;
        for region in regions {
            if region.polygons.is_empty() {
                return Err("Each region needs at least one polygon.");
            }
            let opacity = 0.22 + if region_max > 0. { 0.78 * (region.value / region_max) as f32 } else { 0. };
            for polygon in &region.polygons {
                if polygon.is_empty() {
                    return Err("Each region polygon needs an outline.");
                }
                land.push(area(polygon, Some(opacity))?);
            }
        }
        Ok(Self { points, places, routes, land, bubbles, region_max })
    }

    /// The places with a visible name: the selected one, then each that covers no other.
    fn labels(&self, selected: &str, scale: f32, glyph: f32, line: f32) -> HashSet<usize> {
        let mut boxes: Vec<[f32; 4]> = Vec::new();
        let mut named = HashSet::new();
        let chosen = |index: &usize| self.points[*index].id == *selected;
        let order = (0..self.points.len()).filter(chosen).chain((0..self.points.len()).filter(|index| !chosen(index)));
        for index in order {
            if self.bubbles[index].radius.is_some() && scale < 0.5 && !chosen(&index) {
                continue;
            }
            let (x, y) = (self.places[index].0 * scale, self.places[index].1 * scale);
            let offset = self.bubbles[index].offset(scale);
            let width = self.bubbles[index].caption.encode_utf16().count() as f32 * glyph;
            let left = if self.places[index].0 > 800. { x - offset - width } else { x + offset };
            let own = [left, y - 10. - line, left + width, y - 10.];
            let covers = |other: &[f32; 4]| {
                own[0] < other[2] + glyph && own[2] + glyph > other[0] && own[1] < other[3] + glyph && own[3] + glyph > other[1]
            };
            if !chosen(&index) && boxes.iter().any(covers) {
                continue;
            }
            boxes.push(own);
            named.insert(index);
        }
        named
    }

    /// The map at a scale. Its lines, dots and names keep their size, so they are drawn in pixels.
    fn scene(&self, a: &Appearance, colors: MapColors, selected: &str, scale: f32, glyph: f32, line: f32) -> Scene {
        let palette = a.palette();
        let (ink, muted) = (palette.ink.gpui(), palette.muted.gpui());
        let (surface, edge) = (palette.raised.gpui(), palette.border_muted().gpui());
        let (width, height) = (WIDTH * scale, HEIGHT * scale);
        let grid = Stroke::new(edge, scale);
        let mut ground = vec![Shape::Rect { at: (0., 0.), size: (width, height), radius: 0., fill: Some(surface), stroke: None }];
        let shaded = self.land.iter().any(|area| area.opacity.is_some());
        if !shaded {
            ground.extend([-60., -30., 0., 30., 60.].map(|latitude: f32| {
                let y = (90. - latitude) / 180. * height;
                Shape::line((0., y), (width, y), grid)
            }));
            ground.extend([-120., -60., 0., 60., 120.].map(|longitude: f32| {
                let x = (longitude + 180.) / 360. * width;
                Shape::line((x, 0.), (x, height), grid)
            }));
        }
        let border = if shaded { Stroke::new(surface, 0.6 * scale) } else { grid };
        ground.extend(self.land.iter().map(|area| {
            let outline = area.rings.iter().fold(Trail::default(), |land, ring| {
                let land = land.m(ring[0].0 * scale, ring[0].1 * scale);
                ring[1..].iter().fold(land, |land, (x, y)| land.l(x * scale, y * scale)).z()
            });
            let fill = area.opacity.map_or(edge, |opacity| a.series_color(colors.region).gpui().opacity(opacity));
            outline.paint(fill, border)
        }));
        for (role, path) in &self.routes {
            let stroke = Stroke::new(a.series_color(*role).gpui(), 2.);
            ground.extend(path.trails(scale).map(|trail| trail.stroke(stroke)));
        }

        let named = self.labels(selected, scale, glyph, line);
        let marks = self.points.iter().zip(&self.places).enumerate().map(|(index, (point, &(px, py)))| {
            let chosen = point.id == *selected;
            let (x, y) = (px * scale, py * scale);
            let bubble = &self.bubbles[index];
            let color = a.series_color(point.role.unwrap_or(if point.value.is_some() { colors.bubble } else { SeriesRole::One })).gpui();
            let zero = bubble.radius == Some(0.);
            let mut shapes = vec![
                // The pointer's target, larger than the dot.
                Shape::Circle { at: (x, y), radius: 22., fill: Some(gpui_kit::transparent_black()), stroke: None },
                Shape::Circle {
                    at: (x, y),
                    radius: if zero { 3. } else { bubble.scaled_radius(scale).unwrap_or(if chosen { 6. } else { 4. }) },
                    fill: if zero { None } else { Some(if point.value.is_some() { color.opacity(0.8) } else { color }) },
                    stroke: Some(Stroke::new(
                        if chosen {
                            ink
                        } else if zero {
                            color
                        } else {
                            surface
                        },
                        2.,
                    )),
                },
            ];
            if named.contains(&index) {
                let (by, anchor) = if px > 800. { (-bubble.offset(scale), Anchor::End) } else { (bubble.offset(scale), Anchor::Start) };
                let label =
                    Label::new(bubble.caption.clone(), (x + by, y - 10.), if chosen || point.value.is_some() { ink } else { muted });
                shapes.push(Shape::Text(label.code().anchor(anchor)));
            }
            let name = match &point.description {
                Some(description) => SharedString::from(format!("{}: {description}", bubble.caption)),
                None => bubble.caption.clone(),
            };
            Mark::new(point.id.clone(), name, shapes)
        });
        Scene { ground, marks: marks.collect(), ..Default::default() }
    }
}

/// Places and routes on a map of the world, as the web's GeoMap.
#[derive(IntoElement)]
pub struct GeoMap {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    points: Vec<GeoMapPoint>,
    routes: Vec<GeoMapRoute>,
    geography: Vec<GeoMapPolygon>,
    regions: Vec<GeoMapRegion>,
    max_bubble_radius: f32,
    region_label: SharedString,
    colors: MapColors,
    selected: Option<SharedString>,
    interactive: bool,
    size: VisualizationSize,
    attribution: Option<SharedString>,
    data_label: Option<SharedString>,
    on_selected_change: Option<SelectedChange>,
}

impl GeoMap {
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        points: impl IntoIterator<Item = GeoMapPoint>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            description: None,
            points: points.into_iter().collect(),
            routes: Vec::new(),
            geography: Vec::new(),
            regions: Vec::new(),
            max_bubble_radius: 28.,
            region_label: "Regions".into(),
            colors: MapColors { region: SeriesRole::One, bubble: SeriesRole::Two },
            selected: None,
            interactive: true,
            size: VisualizationSize::Md,
            attribution: None,
            data_label: None,
            on_selected_change: None,
        }
    }

    /// Says more under the title: the source, or the map's limits.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Links between the places.
    pub fn routes(mut self, routes: impl IntoIterator<Item = GeoMapRoute>) -> Self {
        self.routes = routes.into_iter().collect();
        self
    }

    /// The land to draw. Omitted, the map shows only its grid.
    pub fn geography(mut self, land: impl IntoIterator<Item = GeoMapPolygon>) -> Self {
        self.geography = land.into_iter().collect();
        self
    }

    /// Countries or other measured areas, with their own boundaries.
    pub fn regions(mut self, regions: impl IntoIterator<Item = GeoMapRegion>) -> Self {
        self.regions = regions.into_iter().collect();
        self
    }

    /// The theme series used for shading and its legend.
    pub fn region_series(mut self, role: SeriesRole) -> Self {
        self.colors.region = role;
        self
    }

    /// The default theme series for valued circles. Individual points may override it.
    pub fn bubble_series(mut self, role: SeriesRole) -> Self {
        self.colors.bubble = role;
        self
    }

    /// The name of the quantity used to shade the regions.
    pub fn region_label(mut self, label: impl Into<SharedString>) -> Self {
        self.region_label = label.into();
        self
    }

    /// Maximum radius in pixels for the largest bubble. Bubbles shrink when zoomed out.
    pub fn max_bubble_radius(mut self, radius: f32) -> Self {
        self.max_bubble_radius = radius;
        self
    }

    /// The selected place. Omitted, the map keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// The map's largest height in md controls, relative to Density; `Md` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.size = size;
        self
    }

    /// The credit the land's source asks for.
    pub fn attribution(mut self, attribution: impl Into<SharedString>) -> Self {
        self.attribution = Some(attribution.into());
        self
    }

    /// Names the list of places and routes.
    pub fn data_label(mut self, label: impl Into<SharedString>) -> Self {
        self.data_label = Some(label.into());
        self
    }

    /// Reports the place a click, a key or the list selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_selected_change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for GeoMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = self.appearance.for_app(cx);
        let s = a.spatial();
        let (ink, muted) = (a.palette().ink.gpui(), a.palette().muted.gpui());
        let atlas = match Atlas::new(self.points, &self.routes, &self.geography, &self.regions, self.max_bubble_radius) {
            Ok(atlas) => Rc::new(atlas),
            Err(reason) => return refusal(&a, self.id, self.label, reason),
        };
        let local = window.use_keyed_state((self.id.clone(), "selected"), cx, |_, _| SharedString::default());
        let selected = self.selected.clone().unwrap_or_else(|| local.read(cx).clone());
        let select: Option<SelectedChange> = self.interactive.then(|| {
            let (controlled, change) = (self.selected.is_some(), self.on_selected_change.clone());
            Rc::new(move |id: SharedString, window: &mut Window, cx: &mut App| {
                if !controlled {
                    local.update(cx, |selected, cx| {
                        *selected = id.clone();
                        cx.notify();
                    });
                }
                if let Some(change) = &change {
                    change(id, window, cx);
                }
            }) as SelectedChange
        });

        let choice =
            if self.interactive { Choice::Interactive { selected: Some(selected.clone()), select: select.clone() } } else { Choice::Fixed };
        let lists = || {
            let places = atlas.points.iter().map(|point| {
                let value = point.value.map(|v| format!("{v} · ")).unwrap_or_default();
                let more = point.description.as_ref().map(|text| format!(" · {text}")).unwrap_or_default();
                Listed {
                    id: point.id.clone(),
                    label: point.label.clone(),
                    detail: div().child(format!("{value}{:.2}°, {:.2}°{more}", point.latitude, point.longitude)).into_any_element(),
                }
            });
            let mut lists = vec![rows(&a, &self.id, format!("{} locations", self.label), places.collect(), &choice)];
            if !self.regions.is_empty() {
                let regions = list(&a, (self.id.clone(), "regions").into(), format!("{} regions", self.label));
                lists.push(
                    regions.children(self.regions.iter().map(|r| div().child(format!("{}: {}", r.label, r.value)))).into_any_element(),
                );
            }
            if !self.routes.is_empty() {
                let routes = list(&a, (self.id.clone(), "routes").into(), format!("{} routes", self.label));
                lists.push(routes.children(self.routes.iter().map(|route| div().child(route.label.clone()))).into_any_element());
            }
            lists
        };
        let measured = !self.regions.is_empty();
        let data_label = self.data_label.as_deref().unwrap_or(if measured { "Explore map data" } else { "Explore locations and routes" });
        let title = format!("{} ({})", data_label, atlas.points.len() + self.regions.len());
        let region_max = atlas.region_max;
        let explore = disclosure(&a, &self.id, title, lists, window, cx);

        // The names' collisions are measured as the web's: a whole number of pixels per glyph.
        let size = a.text_size(TextRole::Caption);
        let text = window.text_system();
        let glyph = text.advance(text.resolve_font(&font(a.mono_family())), size, 'M').map_or(8., |glyph| glyph.width.as_f32().round());
        let line = a.text_line_height(TextRole::Caption).as_f32().round();
        let colors = self.colors;
        let drawing = {
            let (a, selected) = (a.clone(), selected.clone());
            Drawing {
                scene: Rc::new({
                    let selected = selected.clone();
                    move |scale, _| (atlas.scene(&a, colors, &selected, scale, glyph, line), 1.)
                }),
                selected,
                select,
                playing: None,
                names: Vec::new(),
            }
        };
        let prose = crate::base::prose_measure(&a, window) * (size / a.text_size(TextRole::Body));
        let note = |text: SharedString| a.text(TextRole::Caption).max_w(prose).text_color(muted).child(text);
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Figure)
            .aria_label(self.label.clone())
            .relative()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(s.gap_md())
            .child(
                div()
                    .child(a.text(TextRole::Body).font_weight(FontWeight::MEDIUM).text_color(ink).child(self.label.clone()))
                    .children(self.description.map(note)),
            )
            .child(
                PanZoomViewport::drawing(&a, (self.id, "map"), format!("{} map", self.label), (WIDTH, HEIGHT), drawing)
                    .aspect_ratio(WIDTH / HEIGHT)
                    .size(self.size),
            )
            .children(measured.then(|| {
                let color = a.series_color(colors.region).gpui();
                a.text(TextRole::Caption)
                    .text_color(muted)
                    .flex()
                    .items_center()
                    .gap(s.gap_sm())
                    .child(self.region_label)
                    .children((region_max > 0.).then(|| {
                        div().flex().items_center().child("0").child(
                            div()
                                .flex()
                                .ml(s.gap_sm())
                                .children((0..24).map(|step| div().size(s.gap_sm()).bg(color.opacity(0.22 + 0.78 * step as f32 / 23.)))),
                        )
                    }))
                    .child(region_max.to_string())
            }))
            .children(self.attribution.map(note))
            .child(explore)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atlas(points: Vec<GeoMapPoint>, routes: &[GeoMapRoute]) -> Result<Atlas, &'static str> {
        Atlas::new(points, routes, &[], &[], 28.)
    }

    #[test]
    fn traffic_scales_are_independent_and_keep_every_island() {
        let island = vec![vec![[0., 0.], [1., 0.], [1., 1.], [0., 0.]]];
        let points = [4., 1., 0.].map(|v| GeoMapPoint::new(v.to_string(), "City", 0., 0.).value(v));
        let regions = [
            GeoMapRegion::new("hi", "High", 99., [island.clone(), island.clone()]),
            GeoMapRegion::new("zero", "Zero", 0., [island.clone()]),
        ];
        let map = Atlas::new(points.to_vec(), &[], &[island], &regions, 40.).unwrap();
        assert_eq!(map.bubbles.iter().map(|b| b.radius).collect::<Vec<_>>(), vec![Some(40.), Some(20.), Some(0.)]);
        assert_eq!(map.land.iter().map(|a| a.opacity).collect::<Vec<_>>(), vec![None, Some(1.), Some(1.), Some(0.22)]);
        assert_eq!(map.bubbles[0].scaled_radius(0.25), Some(10.));
        assert_eq!(map.bubbles[0].scaled_radius(2.), Some(40.));
        assert_eq!(map.labels("", 0.25, 8., 16.).len(), 0);
        assert!(Atlas::new(vec![], &[], &[], &regions, 0.).is_err());
        assert!(atlas(vec![GeoMapPoint::new("x", "Bad", 0., 0.).value(-1.)], &[]).is_err());
        assert!(maximum([f64::NAN].into_iter()).is_err());
    }

    #[test]
    fn places_are_projected_and_a_route_takes_the_shorter_way_around() {
        assert_eq!(project(0., 0.), Ok((500., 250.)));
        assert_eq!(project(-180., 90.), Ok((0., 0.)));
        assert!(project(181., 0.).is_err() && project(0., f64::NAN).is_err());
        let near = Path::new((100., 200.), (300., 200.));
        assert_eq!((near.to, near.bend.round(), near.again), ((300., 200.), 30., None));
        let over = Path::new((900., 200.), (100., 200.));
        assert_eq!((over.to, over.again), ((1100., 200.), Some(-1000.)));
        assert_eq!(over.trails(1.).count(), 2);
    }

    #[test]
    fn a_name_that_would_cover_another_is_left_out_unless_it_is_selected() {
        let points = || {
            vec![
                GeoMapPoint::new("a", "São Paulo", -23.55, -46.63),
                GeoMapPoint::new("b", "Campinas", -22.9, -47.06),
                GeoMapPoint::new("c", "Tokyo", 35.68, 139.69),
            ]
        };
        let map = atlas(points(), &[]).unwrap();
        assert_eq!(map.labels("", 1., 8., 16.), HashSet::from([0, 2]));
        assert_eq!(map.labels("b", 1., 8., 16.), HashSet::from([1, 2]));
        // Closer, the two cities have room for both names.
        assert_eq!(map.labels("", 20., 8., 16.), HashSet::from([0, 1, 2]));
        assert!(atlas(points(), &[GeoMapRoute::new("r", "Link", "a", "x")]).is_err());
    }
}
