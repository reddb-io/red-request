//! `DashboardGrid`: the board a dashboard's tiles sit on, in the page and over the window for a TV.
use super::over_page::{OverPage, over_window};
use super::room;
use crate::base::{
    Tone, feedback,
    motion::{LayoutFlip, layout_flip_item},
    scope,
};
use crate::specs::dashboard_grid as grid_spec;
use crate::{Appearance, Color, Plane, on_plane};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    base::{ElementExt as _, FocusTrapElement as _},
    div,
    prelude::FluentBuilder as _,
    px,
};
use std::rc::Rc;

/// The colors a board gives the six categorical series roles of the charts on it, as the web's
/// `ChartColorPreset`. A chart that names no role keeps its automatic colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartColorPreset {
    /// The Theme's own series colors.
    #[default]
    Series,
    /// Steps of RedDB's red.
    Brand,
    /// The Theme's primary and its feedback colors.
    Theme,
    /// Steps of the ink.
    Monochrome,
}

impl ChartColorPreset {
    /// The web's `chartPresetStyleObject`, one color for each of `SeriesRole::CATEGORICAL`.
    fn colors(self, a: &Appearance) -> Option<[Color; 6]> {
        let p = a.palette();
        let fill = |tone| {
            let colors = feedback::colors(a, tone);
            colors.fill.unwrap_or(colors.foreground)
        };
        Some(match self {
            Self::Series => return None,
            Self::Brand => {
                let brand = p.brand();
                [
                    brand,
                    brand.mix(0.72, p.ink),
                    p.brand_hover(),
                    brand.mix(0.58, fill(Tone::Warning)),
                    brand.mix(0.46, p.muted),
                    brand.mix(0.34, p.ink),
                ]
            }
            Self::Theme => [
                p.primary,
                fill(Tone::Info),
                fill(Tone::Success),
                fill(Tone::Warning),
                fill(Tone::Danger),
                p.muted,
            ],
            Self::Monochrome => [
                p.ink,
                p.ink.mix(0.78, p.canvas),
                p.ink.mix(0.62, p.canvas),
                p.muted,
                p.muted.mix(0.72, p.canvas),
                p.muted.mix(0.52, p.canvas),
            ],
        })
    }
}

/// The gutter between a DashboardGrid's tiles, relative to Density, as the web's `size`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DashboardGridSize {
    /// The sm gap, what `dense` draws.
    Xs,
    /// The md gap (default).
    #[default]
    Sm,
    /// The lg gap.
    Md,
    /// The md layout gap.
    Lg,
    /// The lg layout gap.
    Xl,
}

/// How many columns a wide DashboardGrid has, as the web's `columns`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DashboardColumns {
    Four,
    Six,
    /// Twelve, the web's default.
    #[default]
    Twelve,
}

impl DashboardColumns {
    fn count(self) -> u16 {
        match self {
            Self::Four => 4,
            Self::Six => 6,
            Self::Twelve => 12,
        }
    }

    /// The columns a board this wide draws: all of them from 1280px, half from 768px, one below.
    /// The web's `dashboardTracks`, whose container queries read the board and not the window.
    fn at(self, width: Pixels) -> u16 {
        if width < px(768.) {
            1
        } else if width < px(1280.) {
            self.count() / 2
        } else {
            self.count()
        }
    }
}

/// One tile of a [`DashboardGrid`] and how many of its columns it takes.
///
/// `span` is counted on the full board. On half the columns a row keeps its shares, and equal
/// tiles that cannot, such as four quarters, wrap into rows without a gap; `medium_span` says
/// otherwise. On one column every tile takes the row.
pub struct DashboardTile {
    key: Option<SharedString>,
    span: u16,
    medium: Option<u16>,
    whole: bool,
    element: AnyElement,
}

impl DashboardTile {
    /// A tile one column wide.
    pub fn new(element: impl IntoElement) -> Self {
        Self { key: None, span: 1, medium: None, whole: false, element: element.into_any_element() }
    }

    /// The columns it takes when the board draws all of them.
    pub fn span(mut self, columns: u16) -> Self {
        self.span = columns;
        self
    }

    /// The columns it takes when the board draws half of them.
    pub fn medium_span(mut self, columns: u16) -> Self {
        self.medium = Some(columns);
        self
    }

    /// Takes the whole row at every width: a section's heading, the chart a board leads with.
    pub fn span_all(mut self) -> Self {
        self.whole = true;
        self
    }

    /// A key unique in the grid. See [`DashboardGrid::keyed_child`].
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }
}

/// What each tile takes of the `drawn` columns of `all`; `None` for the whole row.
fn spans(tiles: &[DashboardTile], drawn: u16, all: u16) -> Vec<Option<u16>> {
    let mut spans: Vec<u16> = tiles.iter().map(|tile| if tile.whole { all } else { tile.span.clamp(1, all) }).collect();
    if drawn > 1 && drawn < all {
        // A row of the full board ends where the next tile does not fit.
        let (mut start, mut used) = (0, 0);
        for end in 0..spans.len() {
            if used + spans[end] > all {
                halve(&mut spans[start..end], drawn);
                (start, used) = (end, 0);
            }
            used += spans[end];
        }
        halve(&mut spans[start..], drawn);
        for (span, tile) in spans.iter_mut().zip(tiles) {
            if let Some(medium) = tile.medium.filter(|_| !tile.whole) {
                *span = medium.max(1);
            }
        }
    }
    spans.into_iter().map(|span| (span < drawn).then_some(span)).collect()
}

/// Fits a row of the full board on `half` its columns.
fn halve(row: &mut [u16], half: u16) {
    let count = row.len() as u16;
    let equal = row.windows(2).all(|pair| pair[0] == pair[1]);
    if count > 1 && equal && row[0] % 2 == 1 {
        // The narrowest that leaves no gap: at worst each takes the row.
        let fits = |span: &u16| half % span == 0 && count % (half / span) == 0;
        let span = (row[0].div_ceil(2)..=half).find(fits).unwrap_or(half);
        row.fill(span);
        return;
    }
    // The odd ones share the columns that halving leaves, first come first.
    let mut left = (row.iter().sum::<u16>().div_ceil(2)) - row.iter().map(|span| span / 2).sum::<u16>();
    for span in row {
        let more = (*span % 2).min(left);
        left -= more;
        *span = (*span / 2 + more).max(1);
    }
}

/// Responsive Bento grid for dashboards, and for NOC and TV wallboards.
///
/// Name its `columns` and place `tile`s on them. Without `columns` the children stack in one.
#[derive(IntoElement)]
pub struct DashboardGrid {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    columns: Option<DashboardColumns>,
    dense: bool,
    fullscreen: bool,
    on_fullscreen_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
    size: Option<DashboardGridSize>,
    palette: ChartColorPreset,
    /// In display order; a keyed tile slides to its new place when the keys change.
    tiles: Vec<DashboardTile>,
}

impl DashboardGrid {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: "Dashboard".into(),
            columns: None,
            dense: false,
            fullscreen: false,
            on_fullscreen_change: None,
            size: None,
            palette: ChartColorPreset::Series,
            tiles: Vec::new(),
        }
    }

    /// The columns of a wide board. It draws half of them from 768px of its own width, and one
    /// below that.
    pub fn columns(mut self, columns: DashboardColumns) -> Self {
        self.columns = Some(columns);
        self
    }

    /// The colors of the charts on the board that name a `SeriesRole`.
    pub fn palette(mut self, palette: ChartColorPreset) -> Self {
        self.palette = palette;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The wallboard: the `Xs` gutter unless a size is named, and no inset of their own around
    /// the charts in its tiles.
    pub fn dense(mut self, dense: bool) -> Self {
        self.dense = dense;
        self
    }

    /// Draws the board over the whole window, as on a TV: the page keeps its place under it, and
    /// the board scrolls if it is taller. Dialogs, toasts and a panel expanded in it stay on top.
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Escape asks to leave the full window. Without it the application's own controls do.
    pub fn on_fullscreen_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_fullscreen_change = Some(Rc::new(change));
        self
    }

    /// The gutter between tiles, relative to Density. Defaults to `Sm`, or `Xs` when dense.
    pub fn size(mut self, size: DashboardGridSize) -> Self {
        self.size = Some(size);
        self
    }

    /// A tile and the columns it takes.
    pub fn tile(mut self, tile: DashboardTile) -> Self {
        self.tiles.push(tile);
        self
    }

    pub fn tiles(mut self, tiles: impl IntoIterator<Item = DashboardTile>) -> Self {
        self.tiles.extend(tiles);
        self
    }

    pub fn child(self, element: impl IntoElement) -> Self {
        self.tile(DashboardTile::new(element))
    }

    pub fn children(self, elements: impl IntoIterator<Item = AnyElement>) -> Self {
        self.tiles(elements.into_iter().map(DashboardTile::new))
    }

    /// A tile with a key unique in this grid. When tiles are added, removed
    /// or reordered, each keyed tile that stays slides from where it was drawn
    /// to its new place on the motion level's settle spring, as the web grid's
    /// tiles do (`layoutFlip`). Calm and reduced motion land at once.
    pub fn keyed_child(self, key: impl Into<SharedString>, element: impl IntoElement) -> Self {
        self.tile(DashboardTile::new(element).key(key))
    }
}

impl RenderOnce for DashboardGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or(if self.dense { DashboardGridSize::Xs } else { DashboardGridSize::Sm });
        let slots = grid_spec::resolve(grid_spec::Props {
            size: match size {
                DashboardGridSize::Xs => grid_spec::Size::Xs,
                DashboardGridSize::Sm => grid_spec::Size::Sm,
                DashboardGridSize::Md => grid_spec::Size::Md,
                DashboardGridSize::Lg => grid_spec::Size::Lg,
                DashboardGridSize::Xl => grid_spec::Size::Xl,
            },
        });
        let a = &self.appearance.for_app(cx);
        let part = |name: &'static str| -> ElementId { (self.id.clone(), name).into() };
        let held = window.use_keyed_state(part("board"), cx, |_, cx| OverPage::new(cx));
        held.update(cx, |held, cx| held.sync(self.fullscreen, window, cx));

        // Its own width decides, not the window's; the window's until it is known.
        let view = window.viewport_size();
        let inset = a.spatial().inset_sm();
        let place = held.read(cx).place;
        let width = if self.fullscreen {
            view.width - inset * 2.
        } else if place.size.width > px(0.) {
            place.size.width
        } else {
            view.width
        };
        let columns = self.columns.map(|columns| (columns.at(width), columns.count()));

        let spans = columns.map_or_else(Vec::new, |(drawn, all)| spans(&self.tiles, drawn, all));
        let mut spans = spans.into_iter();

        let keys: Vec<SharedString> = self.tiles.iter().filter_map(|tile| tile.key.clone()).collect();
        let flip = window.use_keyed_state(part("layout-flip"), cx, |_, _| LayoutFlip::default());
        flip.update(cx, |flip, _| flip.begin(&keys));
        let tiles: Vec<AnyElement> = self
            .tiles
            .into_iter()
            .map(|tile| {
                let element = match tile.key {
                    Some(key) => layout_flip_item(flip.clone(), key, a, tile.element),
                    None => tile.element,
                };
                match spans.next() {
                    None => element,
                    // A cell the tile fills, so a row's tiles are all as tall as its tallest.
                    Some(span) => div()
                        .grid()
                        .grid_cols(1)
                        .min_w_0()
                        .map(|cell| match span {
                            Some(span) => cell.col_span(span),
                            None => cell.col_span_full(),
                        })
                        .child(element)
                        .into_any_element(),
                }
            })
            .collect();
        let grid = slots
            .root
            .apply(div(), a)
            .map(|grid| match columns {
                Some((drawn, _)) => grid.grid().grid_cols(drawn),
                None => grid.flex_col(),
            })
            .id(self.id.clone())
            .test_support()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .children(tiles);
        let grid = if self.dense { room::hold_inset(grid).into_any_element() } else { grid.into_any_element() };
        let grid = match self.palette.colors(a) {
            Some(colors) => scope::with_series(colors, grid).into_any_element(),
            None => grid,
        };

        // The same element in the page and over the window, so the charts keep what they draw.
        let board = div().id(part("wallboard")).test_support().w_full().min_w_0();
        if !self.fullscreen {
            return board
                .on_prepaint(move |bounds, _, cx| {
                    held.update(cx, |held, cx| {
                        let wider = held.place.size.width != bounds.size.width;
                        held.place = bounds;
                        if wider {
                            cx.notify();
                        }
                    })
                })
                .child(grid)
                .into_any_element();
        }
        let focus = held.read(cx).focus.clone();
        let board = board
            .h_full()
            .overflow_y_scroll()
            .bg(a.palette().canvas.gpui())
            .p(inset)
            .role(Role::Dialog)
            .aria_label(self.label)
            .when_some(self.on_fullscreen_change, |board, change| {
                board.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                        cx.stop_propagation();
                        change(false, window, cx);
                    }
                })
            })
            .child(grid)
            .focus_trap(part("wallboard"), &focus);
        over_window(place.size.height, div().child(on_plane(Plane::Canvas, board)), window).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The web's container queries: 48rem and 80rem of the board.
    #[test]
    fn a_board_draws_all_half_or_one_of_its_columns_by_its_own_width() {
        for (columns, all, half) in [(DashboardColumns::Four, 4, 2), (DashboardColumns::Six, 6, 3), (DashboardColumns::Twelve, 12, 6)] {
            assert_eq!([1280., 1279., 768., 767.].map(|width| columns.at(px(width))), [all, half, half, 1]);
        }
    }

    #[test]
    fn a_tile_keeps_its_share_of_the_row_on_half_the_columns() {
        let tile = |span| DashboardTile::new(div()).span(span);
        let row = |spans: &[u16], drawn, all| super::spans(&spans.iter().map(|span| tile(*span)).collect::<Vec<_>>(), drawn, all);
        assert_eq!(row(&[4, 8], 12, 12), [Some(4), Some(8)]);
        assert_eq!(row(&[4, 8], 6, 12), [Some(2), Some(4)]);
        assert_eq!(row(&[4, 8], 1, 12), [None, None], "one column: the row");
        assert_eq!(row(&[5, 7], 6, 12), [Some(3), Some(3)], "still one row");
        assert_eq!(row(&[3, 9], 6, 12), [Some(2), Some(4)]);
        assert_eq!(row(&[3, 3, 3, 3], 6, 12), [Some(3); 4], "two rows of two, none alone");
        assert_eq!(row(&[3, 3, 3], 6, 12), [Some(2); 3]);
        assert_eq!(row(&[3, 3], 3, 6), [None, None], "halves of three columns stack");
        assert_eq!(row(&[3, 3, 3, 3, 8, 4], 6, 12)[4..], [Some(4), Some(2)], "each row on its own");
        assert_eq!(row(&[20, 0], 12, 12), [None, Some(1)], "more than there are: the row");
        let named = [tile(4).medium_span(3), tile(8).medium_span(3), tile(1).span_all().medium_span(2)];
        assert_eq!(super::spans(&named, 6, 12), [Some(3), Some(3), None]);
    }
}
