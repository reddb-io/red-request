//! SchemaDiagram and EntityRelationship: the web's `internal/SchemaPlot.svelte` and
//! `schema-diagram.ts`: tables with their fields, and the relations between them.
use super::chart_paint::Anchor;
use super::scene::{Face, Label, Mark, Scene, Shape, Stroke, Trail};
use super::visualization::{Drawn, Frame, Row, SelectedChange, Stage, VisualizationSize, short, tint, unique};
use crate::{Appearance, SeriesRole};
use gpui_kit::{App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Window};
use std::rc::Rc;

/// A field of an entity: its name, its type and its constraints.
#[derive(Clone, Debug)]
pub struct SchemaField {
    id: SharedString,
    label: SharedString,
    kind: SharedString,
    primary_key: bool,
    foreign_key: bool,
    unique: bool,
    required: bool,
}

impl SchemaField {
    /// Creates a field of the type `kind`; relations name it by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, kind: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: kind.into(),
            primary_key: false,
            foreign_key: false,
            unique: false,
            required: false,
        }
    }

    /// Marks the field as the entity's primary key.
    pub fn primary_key(mut self) -> Self {
        self.primary_key = true;
        self
    }

    /// Marks the field as a reference to another entity.
    pub fn foreign_key(mut self) -> Self {
        self.foreign_key = true;
        self
    }

    /// Marks the field's values as unique.
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// `false` marks the field as required.
    pub fn nullable(mut self, nullable: bool) -> Self {
        self.required = !nullable;
        self
    }

    fn suffix(&self) -> String {
        format!("{}{}", if self.unique { " UQ" } else { "" }, if self.required { " NN" } else { "" })
    }
}

/// What an entity is, named in its header.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemaEntityKind {
    Entity,
    Table,
    /// A table that only joins two others: a dashed outline.
    Join,
    /// The root of an aggregate: an outline in its series role.
    Aggregate,
}

impl SchemaEntityKind {
    fn name(self) -> &'static str {
        match self {
            Self::Entity => "entity",
            Self::Table => "table",
            Self::Join => "join",
            Self::Aggregate => "aggregate",
        }
    }
}

/// A table or an entity, with its fields.
#[derive(Clone, Debug)]
pub struct SchemaEntity {
    id: SharedString,
    label: SharedString,
    fields: Vec<SchemaField>,
    kind: Option<SchemaEntityKind>,
    description: Option<SharedString>,
    group: Option<SharedString>,
    indexes: Vec<SharedString>,
    position: Option<(f32, f32)>,
    role: SeriesRole,
}

impl SchemaEntity {
    /// Creates an entity; relations name it by `id`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, fields: impl IntoIterator<Item = SchemaField>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            fields: fields.into_iter().collect(),
            kind: None,
            description: None,
            group: None,
            indexes: Vec::new(),
            position: None,
            role: SeriesRole::One,
        }
    }

    /// Names what it is. Omitted, a table in SchemaDiagram and an entity in EntityRelationship.
    pub fn kind(mut self, kind: SchemaEntityKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Says more in the data table.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Draws a dashed box around the entities of the same group.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Lists the indexes under the fields.
    pub fn indexes(mut self, indexes: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.indexes = indexes.into_iter().map(Into::into).collect();
        self
    }

    /// Places the entity's upper left corner. Omitted, entities fill the width in rows.
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.position = Some((x, y));
        self
    }

    /// The series role a selected entity and an aggregate show; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }
}

/// What deleting the referenced row does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemaDelete {
    Cascade,
    Restrict,
    SetNull,
    NoAction,
}

impl SchemaDelete {
    fn name(self) -> &'static str {
        match self {
            Self::Cascade => "CASCADE",
            Self::Restrict => "RESTRICT",
            Self::SetNull => "SET NULL",
            Self::NoAction => "NO ACTION",
        }
    }
}

/// A relation between two entities, or between two of their fields.
#[derive(Clone, Debug)]
pub struct SchemaRelation {
    id: SharedString,
    label: SharedString,
    source: SharedString,
    target: SharedString,
    fields: [Option<SharedString>; 2],
    cardinality: [Option<SharedString>; 2],
    on_delete: Option<SchemaDelete>,
    role: SeriesRole,
}

impl SchemaRelation {
    /// Creates a relation from the entity `source` to the entity `target`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        source: impl Into<SharedString>,
        target: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            source: source.into(),
            target: target.into(),
            fields: [None, None],
            cardinality: [None, None],
            on_delete: None,
            role: SeriesRole::One,
        }
    }

    /// Joins two fields instead of the entities' headers.
    pub fn fields(mut self, source: impl Into<SharedString>, target: impl Into<SharedString>) -> Self {
        self.fields = [Some(source.into()), Some(target.into())];
        self
    }

    /// Writes how many of each side take part: `"1"`, `"0..*"`.
    pub fn cardinality(mut self, source: impl Into<SharedString>, target: impl Into<SharedString>) -> Self {
        self.cardinality = [Some(source.into()), Some(target.into())];
        self
    }

    /// Says what deleting the referenced row does.
    pub fn on_delete(mut self, action: SchemaDelete) -> Self {
        self.on_delete = Some(action);
        self
    }

    /// The series role the relation shows when selected; the first by default.
    pub fn series(mut self, role: SeriesRole) -> Self {
        self.role = role;
        self
    }

    /// The visible name: the label, or what a deletion does.
    fn name(&self) -> &str {
        if self.label.is_empty() { self.on_delete.map_or("", SchemaDelete::name) } else { &self.label }
    }
}

struct Data {
    entities: Vec<SchemaEntity>,
    relations: Vec<SchemaRelation>,
    limit: usize,
}

/// An entity's box, and how many of its fields it shows.
struct Card {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    shown: usize,
}

struct Layout {
    cards: Vec<Card>,
    height: f32,
    header: f32,
    row: f32,
    inset: f32,
}

impl Data {
    fn check(&self) -> Result<Vec<(usize, usize)>, &'static str> {
        if self.limit == 0 {
            return Err("An entity shows at least one field.");
        }
        unique(self.entities.iter().map(|entity| &entity.id), "Each entity needs its own id.")?;
        unique(self.relations.iter().map(|relation| &relation.id), "Each relation needs its own id.")?;
        for entity in &self.entities {
            unique(entity.fields.iter().map(|field| &field.id), "Each field of an entity needs its own id.")?;
            if entity.position.is_some_and(|(x, y)| !x.is_finite() || !y.is_finite()) {
                return Err("An entity's position must be a number.");
            }
        }
        let side = |id: &SharedString, field: &Option<SharedString>| {
            let place = self.entities.iter().position(|entity| entity.id == *id).ok_or("A relation names an entity that is not there.")?;
            match field {
                Some(field) if !self.entities[place].fields.iter().any(|other| other.id == *field) => {
                    Err("A relation names a field that is not there.")
                }
                _ => Ok(place),
            }
        };
        self.relations
            .iter()
            .map(|relation| Ok((side(&relation.source, &relation.fields[0])?, side(&relation.target, &relation.fields[1])?)))
            .collect()
    }

    fn layout(&self, width: f32, unit: f32) -> Layout {
        let (header, row, inset) = ((unit * 1.375).max(24.), (unit * 0.8125).max(16.), unit * 0.375);
        let columns = ((width / 340.) as usize).max(1);
        let card = ((width - 48.) / columns as f32 - 40.).max(250.);
        let heights: Vec<f32> = self
            .entities
            .iter()
            .map(|entity| {
                let more = usize::from(entity.fields.len() > self.limit);
                let indexes = if entity.indexes.is_empty() { 0. } else { (entity.indexes.len() + 1) as f32 * row + 4. };
                header + inset + (entity.fields.len().min(self.limit) + more) as f32 * row + indexes
            })
            .collect();
        let mut tops = Vec::new();
        // A group's name stands above its first row of cards.
        let mut top = if self.entities.iter().any(|entity| entity.group.is_some()) { 36. } else { 24. };
        for line in heights.chunks(columns) {
            tops.push(top);
            top += line.iter().copied().fold(0., f32::max) + unit * 2.875;
        }
        let cards: Vec<Card> = self
            .entities
            .iter()
            .zip(&heights)
            .enumerate()
            .map(|(index, (entity, &height))| {
                let (x, y) = entity.position.unwrap_or((24. + (index % columns) as f32 * (card + 40.), tops[index / columns]));
                Card { x, y, width: card, height, shown: entity.fields.len().min(self.limit) }
            })
            .collect();
        let height = cards.iter().map(|card| card.y + card.height + 24.).fold(80., f32::max);
        Layout { cards, height, header, row, inset }
    }
}

/// The table, the relations' drawing and the properties both components share.
fn render(mut frame: Frame, data: Data, noun: SchemaEntityKind, window: &mut Window, cx: &mut App) -> gpui_kit::AnyElement {
    let ends = match data.check() {
        Ok(ends) => ends,
        Err(reason) => return frame.render(Err(reason), window, cx),
    };
    let mut rows: Vec<Row> = data
        .entities
        .iter()
        .map(|entity| Row {
            id: entity.id.clone(),
            label: entity.label.clone(),
            value: entity
                .fields
                .iter()
                .map(|field| {
                    let keys = [(field.primary_key, " PK"), (field.foreign_key, " FK")];
                    let keys: String = keys.iter().filter(|(shown, _)| *shown).map(|(_, key)| *key).collect();
                    format!("{}: {}{keys}{}", field.label, field.kind, field.suffix())
                })
                .collect::<Vec<_>>()
                .join(" · ")
                .into(),
            description: entity.description.clone(),
        })
        .collect();
    rows.extend(data.relations.iter().map(|relation| {
        let side = |entity: &SharedString, field: &Option<SharedString>| match field {
            Some(field) => format!("{entity}.{field}"),
            None => entity.to_string(),
        };
        let facts: Vec<&str> = relation
            .cardinality
            .iter()
            .flatten()
            .map(|side| side.as_ref())
            .chain(relation.on_delete.map(SchemaDelete::name))
            .collect();
        Row {
            id: relation.id.clone(),
            label: relation.label.clone(),
            value: format!("{} to {}", side(&relation.source, &relation.fields[0]), side(&relation.target, &relation.fields[1])).into(),
            description: (!facts.is_empty()).then(|| facts.join(" · ").into()),
        }
    }));

    let a = &frame.appearance;
    let palette = a.palette();
    let (ink, muted, surface, canvas, line) = (
        palette.ink.gpui(),
        palette.muted.gpui(),
        palette.raised.gpui(),
        palette.canvas.gpui(),
        palette.border_muted().gpui(),
    );
    let entity_paints: Vec<_> = data.entities.iter().map(|entity| a.series_color(entity.role).gpui()).collect();
    let relation_paints: Vec<_> = data.relations.iter().map(|relation| a.series_color(relation.role).gpui()).collect();
    let data = Rc::new(data);
    let measured = data.clone();
    let scale = frame.size.scale();
    frame.content_height = Some(Rc::new(move |width, unit| measured.layout(width, unit * scale).height));

    let scene = move |stage: &Stage| {
        let layout = data.layout(stage.width, stage.unit * scale);
        let Layout { cards, header, row, inset, .. } = &layout;
        let (header, row, inset) = (*header, *row, *inset);
        let code = |text: String, at: (f32, f32), color| Label::new(text, at, color).code();

        let mut ground = Vec::new();
        let mut groups: Vec<&SharedString> = Vec::new();
        for group in data.entities.iter().filter_map(|entity| entity.group.as_ref()) {
            if groups.contains(&group) {
                continue;
            }
            groups.push(group);
            let members = || data.entities.iter().zip(cards).filter(|(entity, _)| entity.group.as_ref() == Some(group)).map(|(_, card)| card);
            let left = members().map(|card| card.x).fold(f32::INFINITY, f32::min) - 10.;
            let top = members().map(|card| card.y).fold(f32::INFINITY, f32::min) - 12.;
            let right = members().map(|card| card.x + card.width).fold(f32::NEG_INFINITY, f32::max) + 10.;
            let bottom = members().map(|card| card.y + card.height).fold(f32::NEG_INFINITY, f32::max) + 12.;
            ground.push(Shape::Rect {
                at: (left, top),
                size: (right - left, bottom - top),
                radius: 8.,
                fill: None,
                stroke: Some(Stroke::new(line, 1.).dashed(5., 5.)),
            });
            ground.push(Shape::Text(code(group.to_string(), (left + 10., top - 5.), muted)));
        }

        let mut marks = Vec::with_capacity(data.entities.len() + data.relations.len());
        for ((relation, &(from, to)), &paint) in data.relations.iter().zip(&ends).zip(&relation_paints) {
            let (source, target) = (&cards[from], &cards[to]);
            // The height of a field's line, or of the header when the card does not show the field.
            let line = |entity: usize, card: &Card, field: &Option<SharedString>| {
                let index = field.as_ref().and_then(|field| data.entities[entity].fields.iter().position(|other| other.id == *field));
                card.y
                    + match index.filter(|index| *index < card.shown) {
                        Some(index) => header + inset + row * 0.4 + index as f32 * row,
                        None => header * 0.6,
                    }
            };
            let (from_y, to_y) = (line(from, source, &relation.fields[0]), line(to, target, &relation.fields[1]));
            let active = stage.selected == relation.id;
            let color = if active { paint } else { muted };
            let stacked = (source.x - target.x).abs() < 1.;
            let below = target.y > source.y + source.height;
            let forward = target.x >= source.x + source.width;
            // Where the line leaves and arrives, and where each cardinality stands.
            let (track, (sx, sy), (tx, ty), notes);
            if stacked {
                // Cards in one column join around their right edge.
                let corridor = source.x + source.width + 18.;
                (sx, sy) = (source.x + source.width, from_y);
                (tx, ty) = (target.x + target.width, to_y);
                track = Trail::new(sx, sy).h(corridor).v(ty).h(tx);
                notes = [((corridor + 5., sy + 4.), Anchor::Start), ((corridor + 5., ty + 4.), Anchor::Start)];
            } else if below {
                (sx, sy) = (source.x + source.width / 2., source.y + source.height);
                (tx, ty) = (target.x + target.width / 2., target.y);
                track = Trail::new(sx, sy).v((sy + ty) / 2.).h(tx).v(ty);
                notes = [((sx + 6., sy - 7.), Anchor::Start), ((tx + 6., ty - 7.), Anchor::Start)];
            } else {
                let (outer, inner) = if forward { (source.width, 0.) } else { (0., target.width) };
                (sx, sy) = (source.x + outer, from_y);
                (tx, ty) = (target.x + inner, to_y);
                track = Trail::new(sx, sy).h((sx + tx) / 2.).v(ty).h(tx);
                notes = if forward {
                    [((sx + 5., sy - 7.), Anchor::Start), ((tx - 5., ty - 7.), Anchor::End)]
                } else {
                    [((sx - 5., sy - 7.), Anchor::End), ((tx + 5., ty - 7.), Anchor::Start)]
                };
            }
            let mut shapes = vec![
                track.reach(),
                track.stroke(Stroke::new(color, if active { 2.5 } else { 1.5 })),
                Shape::Circle { at: (tx, ty), radius: 3., fill: Some(color), stroke: None },
            ];
            for (count, (at, anchor)) in relation.cardinality.iter().zip(notes) {
                if let Some(count) = count {
                    shapes.push(Shape::Text(code(count.to_string(), at, color).anchor(anchor)));
                }
            }
            let name = if stacked {
                let gap = if below { source.y + source.height + target.y } else { target.y + target.height + source.y } / 2.;
                Some((32, (source.x + source.width / 2., gap)))
            } else {
                below.then_some((28, ((sx + tx) / 2., (sy + ty) / 2. - 7.)))
            };
            if let Some((length, at)) = name {
                shapes.push(Shape::Text(code(short(relation.name(), length), at, color).anchor(Anchor::Middle)));
            }
            let action = relation.on_delete.map(|action| format!(", ON DELETE {}", action.name())).unwrap_or_default();
            let label = format!("{}: {} to {}{action}", relation.label, relation.source, relation.target);
            marks.push(Mark::new(relation.id.clone(), label, shapes));
        }

        for ((entity, card), &paint) in data.entities.iter().zip(cards).zip(&entity_paints) {
            let active = stage.selected == entity.id || entity.kind == Some(SchemaEntityKind::Aggregate);
            let outline = if active { Stroke::new(paint, 2.) } else { Stroke::new(line, 1.) };
            let (left, right) = (card.x + 12., card.x + card.width - 10.);
            let title = card.y + header * 0.62;
            let mut shapes = vec![
                Shape::Rect {
                    at: (card.x, card.y),
                    size: (card.width, card.height),
                    radius: 6.,
                    fill: Some(surface),
                    stroke: Some(if entity.kind == Some(SchemaEntityKind::Join) { outline.dashed(5., 4.) } else { outline }),
                },
                Shape::Rect {
                    at: (card.x + 1., card.y + 1.),
                    size: (card.width - 2., header),
                    radius: 5.,
                    fill: Some(if active { tint(paint, canvas, 0.12) } else { tint(muted, canvas, 0.05) }),
                    stroke: None,
                },
                Shape::Text(Label::new(short(&entity.label, ((card.width - 70.) / 8.) as usize), (left, title), ink).face(Face::Label)),
                Shape::Text(code(entity.kind.unwrap_or(noun).name().to_owned(), (right, title), muted).anchor(Anchor::End)),
            ];
            let first = card.y + header + inset + row * 0.4;
            for (index, field) in entity.fields.iter().take(card.shown).enumerate() {
                let y = first + index as f32 * row;
                let key = if field.primary_key { "# " } else if field.foreign_key { "→ " } else { "" };
                shapes.push(Shape::Text(code(format!("{key}{}", short(&field.label, 18)), (left, y), ink)));
                let kind = format!("{}{}", short(&field.kind, 17), field.suffix());
                shapes.push(Shape::Text(code(kind, (right, y), muted).anchor(Anchor::End)));
            }
            let hidden = entity.fields.len() - card.shown;
            if hidden > 0 {
                let more = format!("+ {hidden} more {} · Explore data", if hidden == 1 { "field" } else { "fields" });
                shapes.push(Shape::Text(Label::new(more, (left, first + card.shown as f32 * row), muted)));
            }
            if !entity.indexes.is_empty() {
                let y = card.y + header + inset + (card.shown + usize::from(hidden > 0)) as f32 * row;
                shapes.push(Shape::line((card.x, y), (card.x + card.width, y), Stroke::new(line, 1.)));
                shapes.push(Shape::Text(code("INDEXES".to_owned(), (left, y + row * 0.75), muted)));
                let room = ((card.width / 7.) as usize).saturating_sub(4);
                shapes.extend(entity.indexes.iter().enumerate().map(|(place, index)| {
                    Shape::Text(code(short(index, room), (left, y + row * (place as f32 + 1.75)), muted))
                }));
            }
            marks.push(Mark::new(entity.id.clone(), format!("{}: {} fields", entity.label, entity.fields.len()), shapes));
        }
        Scene { ground, marks, ..Default::default() }
    };
    frame.render(Ok(Drawn { scene: Rc::new(scene), rows, legend: Vec::new() }), window, cx)
}

/// The tables of a database and their references, as the web's SchemaDiagram.
#[derive(IntoElement)]
pub struct SchemaDiagram {
    frame: Frame,
    data: Data,
}

impl SchemaDiagram {
    /// Creates the drawing; it scrolls when the entities need more height.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entities: impl IntoIterator<Item = SchemaEntity>,
        relations: impl IntoIterator<Item = SchemaRelation>,
    ) -> Self {
        let data = Data { entities: entities.into_iter().collect(), relations: relations.into_iter().collect(), limit: 8 };
        Self { frame: Frame::new(appearance, id, label), data }
    }

    /// How many fields an entity shows before it counts the rest; 8 by default.
    pub fn field_limit(mut self, limit: usize) -> Self {
        self.data.limit = limit;
        self
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.frame.width = Some(width);
        self
    }

    /// The drawing's exact height. Omitted, the size's.
    pub fn height(mut self, height: Pixels) -> Self {
        self.frame.height = Some(height);
        self
    }

    /// The drawing's height in md controls, relative to Density; `Lg` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.frame.size = size;
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key, the legend or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.frame.detail_href = Some(href.into());
        self
    }
}

impl RenderOnce for SchemaDiagram {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render(self.frame, self.data, SchemaEntityKind::Table, window, cx)
    }
}

/// The entities of a domain and their relations, as the web's EntityRelationship.
#[derive(IntoElement)]
pub struct EntityRelationship {
    frame: Frame,
    data: Data,
}

impl EntityRelationship {
    /// Creates the drawing; it scrolls when the entities need more height.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entities: impl IntoIterator<Item = SchemaEntity>,
        relations: impl IntoIterator<Item = SchemaRelation>,
    ) -> Self {
        let data = Data { entities: entities.into_iter().collect(), relations: relations.into_iter().collect(), limit: 8 };
        Self { frame: Frame::new(appearance, id, label), data }
    }

    /// How many fields an entity shows before it counts the rest; 8 by default.
    pub fn field_limit(mut self, limit: usize) -> Self {
        self.data.limit = limit;
        self
    }

    /// Says more under the title: units, aggregation, sampling.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.frame.description = Some(description.into());
        self
    }

    /// The drawing's exact width. Omitted, the parent's, scrolling when it is too narrow.
    pub fn width(mut self, width: Pixels) -> Self {
        self.frame.width = Some(width);
        self
    }

    /// The drawing's exact height. Omitted, the size's.
    pub fn height(mut self, height: Pixels) -> Self {
        self.frame.height = Some(height);
        self
    }

    /// The drawing's height in md controls, relative to Density; `Lg` by default.
    pub fn size(mut self, size: VisualizationSize) -> Self {
        self.frame.size = size;
        self
    }

    /// The selected id. Omitted, the chart keeps its own selection.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.frame.selected = Some(id.into());
        self
    }

    /// Reports the id a click, a key, the legend or the data table selects.
    pub fn on_selected_change(mut self, change: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.frame.on_selected_change = Some(Rc::new(change) as SelectedChange);
        self
    }

    /// Selects with the pointer and the keyboard; `true` by default.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.frame.interactive = interactive;
        self
    }

    /// Links to a detailed view.
    pub fn detail_href(mut self, href: impl Into<SharedString>) -> Self {
        self.frame.detail_href = Some(href.into());
        self
    }
}

impl RenderOnce for EntityRelationship {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render(self.frame, self.data, SchemaEntityKind::Entity, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(count: usize, fields: usize) -> Data {
        let field = |index: usize| SchemaField::new(index.to_string(), index.to_string(), "text");
        let entity = |index: usize| SchemaEntity::new(index.to_string(), index.to_string(), (0..fields).map(field));
        Data { entities: (0..count).map(entity).collect(), relations: Vec::new(), limit: 8 }
    }

    #[test]
    fn entities_fill_the_width_and_a_long_one_says_what_it_hides() {
        let wide = data(3, 2).layout(800., 40.);
        assert_eq!(wide.cards[0].y, wide.cards[1].y);
        assert_eq!(wide.cards[2].x, 24.);
        assert!(wide.cards[2].y > wide.cards[0].y + wide.cards[0].height);
        let long = data(1, 12).layout(400., 40.);
        assert_eq!(long.cards[0].shown, 8);
        assert_eq!(long.cards[0].height, long.header + long.inset + 9. * long.row);
    }

    #[test]
    fn a_relation_needs_both_its_entities_and_their_fields() {
        let mut data = data(2, 1);
        data.relations = vec![SchemaRelation::new("a", "a", "0", "1").fields("0", "0")];
        assert_eq!(data.check(), Ok(vec![(0, 1)]));
        data.relations = vec![SchemaRelation::new("a", "a", "0", "1").fields("0", "9")];
        assert!(data.check().is_err());
        data.relations = vec![SchemaRelation::new("a", "a", "0", "9")];
        assert!(data.check().is_err());
    }
}
