use super::Measure;
use super::parts::{measured, own_width};
use super::{Card, CardPadding, CardSize, CardVariant};
use crate::{Appearance, ContainerStep};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    prelude::FluentBuilder as _, px,
};

/// Width-constrained centered layout container.
#[derive(IntoElement)]
pub struct Container {
    appearance: Appearance,
    size: Measure,
    children: crate::Children,
}

impl Container {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            size: Measure::Content,
            children: crate::Children::new(),
        }
    }

    pub fn size(mut self, size: Measure) -> Self {
        self.size = size;
        self
    }
}

impl ParentElement for Container {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Container {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut inner = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .px(self.appearance.spatial().inset_md())
            .children(self.children);
        if let Some(max_w) = self.size.max_width() {
            inner = inner.max_w(max_w);
        }
        div().w_full().flex().justify_center().child(inner)
    }
}

/// Ratio-preserving frame for media, charts, or slides.
#[derive(IntoElement)]
pub struct AspectRatio {
    ratio: f32,
    width: Option<f32>,
    children: crate::Children,
}

impl AspectRatio {
    pub fn new(ratio: f32) -> Self {
        Self {
            ratio: if ratio.is_finite() && ratio > 0. { ratio } else { 16. / 9. },
            width: None,
            children: crate::Children::new(),
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0. {
            self.width = Some(width);
        }
        self
    }
}

impl ParentElement for AspectRatio {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AspectRatio {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut frame = div().relative().overflow_hidden().min_w_0();
        if let Some(w) = self.width {
            frame = frame.w(px(w)).h(px(w / self.ratio));
        } else {
            frame = frame.w_full().aspect_ratio(self.ratio);
        }
        frame.children(self.children)
    }
}

/// The space between the items of a List or a GridList, from the region's Density.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ListGap {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ListGap {
    fn of(self, a: &Appearance) -> gpui_kit::Pixels {
        match self {
            Self::Sm => a.spatial().gap_sm(),
            Self::Md => a.spatial().gap_md(),
            Self::Lg => a.spatial().gap_lg(),
        }
    }
}

/// How many of `columns` stand side by side in `width`, the web's steps: four become two and
/// then one, three lose one at a time, and two become one.
fn columns_in(a: &Appearance, columns: usize, width: gpui_kit::Pixels) -> usize {
    let holds = |step| width >= a.container(step);
    match columns {
        0 | 1 => 1,
        _ if !holds(ContainerStep::Lg) => 1,
        3 if !holds(ContainerStep::ThreeXl) => 2,
        columns if columns > 3 && !holds(ContainerStep::FiveXl) => 2,
        columns => columns,
    }
}

/// Items in columns of one width, each row as tall as its tallest item. Given an
/// [`id`](Self::id), the columns answer to the list's own width, as on the web.
#[derive(IntoElement)]
pub struct GridList {
    appearance: Appearance,
    id: Option<ElementId>,
    columns: usize,
    gap: ListGap,
    list: bool,
    children: crate::Children,
}

impl GridList {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            columns: 1,
            gap: ListGap::Md,
            list: true,
            children: crate::Children::new(),
        }
    }

    /// Lets the list remember its own width, to show fewer columns where they do not fit.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Whether assistive technology reads the grid as a list, which it does by default where it
    /// has an id. `false` is for blocks that are not items of one, such as tiles or cards.
    pub fn list(mut self, list: bool) -> Self {
        self.list = list;
        self
    }

    /// The most columns; one by default.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The space between the items; `Md` by default.
    pub fn gap(mut self, gap: ListGap) -> Self {
        self.gap = gap;
        self
    }
}

impl ParentElement for GridList {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GridList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gap = self.gap.of(&self.appearance);
        let width = self.id.as_ref().map(|id| own_width(id, window, cx));
        let known = width.as_ref().and_then(|width| *width.read(cx));
        let columns = known.map_or(self.columns, |width| columns_in(&self.appearance, self.columns, width));
        let mut rows = div().w_full().min_w_0().flex().flex_col().gap(gap);
        let mut iter = self.children.into_iter().peekable();
        while iter.peek().is_some() {
            let mut row = div().w_full().min_w_0().flex().flex_row().gap(gap);
            for _ in 0..columns {
                if let Some(item) = iter.next() {
                    row = row.child(div().flex_1().min_w_0().child(item));
                } else {
                    row = row.child(div().flex_1().min_w_0());
                }
            }
            rows = rows.child(row);
        }
        match self.id.zip(width) {
            Some((id, width)) => measured(rows.id(id).test_support().when(self.list, |rows| rows.role(Role::List)), width).into_any_element(),
            None => rows.into_any_element(),
        }
    }
}

/// Vertical list with Density rhythm and optional row dividers.
#[derive(IntoElement)]
pub struct List {
    appearance: Appearance,
    id: Option<ElementId>,
    gap: ListGap,
    divided: bool,
    children: crate::Children,
}

impl List {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            id: None,
            gap: ListGap::Md,
            divided: false,
            children: crate::Children::new(),
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The space between the items; `Md` by default.
    pub fn gap(mut self, gap: ListGap) -> Self {
        self.gap = gap;
        self
    }

    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }
}

impl ParentElement for List {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for List {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let border = a.palette().border.gpui();
        let mut list = div().w_full().min_w_0().flex().flex_col();
        if self.divided {
            for (index, item) in self.children.into_iter().enumerate() {
                let mut row = div().w_full().min_w_0().py(s.gap_sm());
                if index > 0 {
                    row = row.border_t_1().border_color(border);
                }
                list = list.child(row.child(item));
            }
        } else {
            list = list.gap(self.gap.of(a)).children(self.children);
        }
        if let Some(id) = self.id {
            list.id(id).test_support().into_any_element()
        } else {
            list.into_any_element()
        }
    }
}

/// A `List` in a Card: its title and description over the rows and its actions under them, as
/// the web's ListContainer.
#[derive(IntoElement)]
pub struct ListContainer {
    card: Card,
}

impl ListContainer {
    pub fn new(appearance: &Appearance) -> Self {
        Self { card: Card::new(appearance) }
    }

    /// The size of the Card, its text and the controls inside, relative to Density. Defaults to
    /// `Md`. Set it before `footer_with` and `child_with`, whose controls take its step.
    pub fn size(mut self, size: CardSize) -> Self {
        self.card = self.card.size(size);
        self
    }

    /// The inset of every section, in place of the size's own.
    pub fn padding(mut self, padding: CardPadding) -> Self {
        self.card = self.card.padding(padding);
        self
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.card = self.card.variant(variant);
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.card = self.card.title(title);
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.card = self.card.description(description);
        self
    }

    /// The whole header, in place of the title and the description.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.card = self.card.header(header);
        self
    }

    /// Actions or content after the list.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.card = self.card.footer(footer);
        self
    }

    /// Builds the footer with the Card's appearance, whose controls stand one step below its size.
    pub fn footer_with<E: IntoElement>(mut self, build: impl FnOnce(&Appearance) -> E) -> Self {
        self.card = self.card.footer_with(build);
        self
    }

    /// Builds the list with the Card's appearance, whose controls stand one step below its size.
    pub fn child_with<E: IntoElement>(mut self, build: impl FnOnce(&Appearance) -> E) -> Self {
        self.card = self.card.child_with(build);
        self
    }
}

impl ParentElement for ListContainer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.card.extend(elements);
    }
}

impl RenderOnce for ListContainer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.card
    }
}

/// Where the media stands across from the body, matching Web `MediaObjectAlign`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MediaObjectAlign {
    #[default]
    Start,
    Center,
    End,
}

/// Horizontal leading-media + flexible-body + optional trailing slot arrangement.
#[derive(IntoElement)]
pub struct MediaObject {
    appearance: Appearance,
    align: MediaObjectAlign,
    gap: ListGap,
    media: Option<AnyElement>,
    trailing: Option<AnyElement>,
    children: crate::Children,
}

impl MediaObject {
    pub fn new(appearance: &Appearance) -> Self {
        Self {
            appearance: appearance.clone(),
            align: MediaObjectAlign::Start,
            gap: ListGap::Md,
            media: None,
            trailing: None,
            children: crate::Children::new(),
        }
    }

    pub fn align(mut self, align: MediaObjectAlign) -> Self {
        self.align = align;
        self
    }

    /// The space between the media and the body, from the region's Density.
    pub fn gap(mut self, gap: ListGap) -> Self {
        self.gap = gap;
        self
    }

    pub fn media(mut self, media: impl IntoElement) -> Self {
        self.media = Some(media.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}

impl ParentElement for MediaObject {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MediaObject {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let s = self.appearance.spatial();
        let mut row = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .gap(self.gap.of(&self.appearance));
        row = match self.align {
            MediaObjectAlign::Start => row.items_start(),
            MediaObjectAlign::Center => row.items_center(),
            MediaObjectAlign::End => row.items_end(),
        };
        if let Some(media) = self.media {
            row = row.child(div().flex_none().child(media));
        }
        row = row.child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(s.gap_sm())
                .children(self.children),
        );
        if let Some(trailing) = self.trailing {
            row = row.child(div().flex_none().child(trailing));
        }
        row
    }
}
