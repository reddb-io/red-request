use super::{Appearance, TextRole};
use crate::specs::{self, SpecJustify, SpecNumeric, SpecSlot};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, Styled, TestSupportExt, TextRun, UniformListScrollHandle, Window,
    div, font, px, relative, uniform_list,
};
use std::{error::Error, fmt, rc::Rc};

type CellContent = Box<dyn Fn(&Appearance) -> AnyElement>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GridPosition {
    pub row: Option<usize>,
    pub column: usize,
}

pub(crate) enum GridGesture {
    Click(GridPosition, usize),
    Page(usize),
    Key(SharedString, bool),
}

pub(crate) type GridListener = Rc<dyn Fn(GridGesture, &mut Window, &mut App)>;

pub(crate) type RowHoverListener = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

pub(crate) struct GridNavigation {
    pub inspected_row: Option<usize>,
    pub on_row_hover: Option<RowHoverListener>,
    pub focus: FocusHandle,
    pub scroll: ScrollHandle,
    pub cursor: Option<GridPosition>,
    pub focused: bool,
    pub on_gesture: GridListener,
    /// Rows still arriving, by display index: drawn below their place and faded.
    pub arrivals: Rc<std::collections::HashMap<usize, crate::base::motion::ArrivalFrame>>,
    /// Write receipts, by display row and data column: the success wash's strength.
    pub receipts: Rc<std::collections::HashMap<(usize, usize), f32>>,
}

pub(crate) const NUMBER_WIDTH: f32 = 56.;

pub(crate) fn min_cell_width(appearance: &Appearance) -> gpui_kit::Pixels {
    px(100.) + appearance.spatial().inset_md() * 2.
}

/// A data column's content widths, the two a browser's automatic table layout reads,
/// each with the cell's inline padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ColumnWidth {
    /// Min-content. A text column's values stay on one line and end in an ellipsis,
    /// so it gives way down to its inset; a numeric column keeps its full figures.
    pub min: Pixels,
    /// Max-content: the widest heading or cell on one line.
    pub max: Pixels,
    /// The cell's inline padding and rule, which both widths include.
    pub inset: Pixels,
}

impl ColumnWidth {
    /// Size a cell as the browser sizes an auto column. A wide table gives each column
    /// its max-content plus a share of the rest in proportion to that max-content; a
    /// narrower one gives each its min-content plus a share in proportion to how far its
    /// max-content reaches beyond it; below the sum of the min-contents the table scrolls.
    /// As flex: the max-content basis grows by its own width and shrinks by
    /// `(max - min) / inner`, which a flex line scales by the inner basis (the basis
    /// without padding and rule), down to the min-content.
    fn apply<E: Styled>(self, mut cell: E) -> E {
        let max = self.max.max(self.min);
        let reach = (max - self.min).as_f32();
        let inner = (max - self.inset).as_f32();
        let style = cell.style();
        style.flex_grow = Some(max.as_f32());
        style.flex_shrink = Some(if inner > 0. { reach / inner } else { 0. });
        cell.flex_basis(max).min_w(self.min)
    }
}

/// Accessible name and view factory for a data cell.
pub struct TableCell {
    label: SharedString,
    content: CellContent,
}

impl TableCell {
    /// The factory may be called again when GPUI measures a row or redraws it.
    /// Keep interaction state in the owning view or in a GPUI entity.
    pub fn new<E: IntoElement>(
        label: impl Into<SharedString>,
        render: impl Fn(&Appearance) -> E + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            content: Box::new(move |appearance| render(appearance).into_any_element()),
        }
    }
}

/// Invalid table input. Row numbers in errors are one-based.
#[derive(Debug, PartialEq, Eq)]
pub enum TableError {
    NoColumns,
    ColumnCount {
        row: usize,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoColumns => f.write_str("a data table requires at least one column"),
            Self::ColumnCount {
                row,
                expected,
                actual,
            } => write!(f, "table row {row} has {actual} cells, expected {expected}"),
        }
    }
}

impl Error for TableError {}

/// A scrollable data table with a fixed header and virtualized rows.
///
/// Keep a table and its rows in the view when its data is stable. Use a colocated
/// [UniformListScrollHandle] when the caller needs to control vertical scrolling.
/// Row and column divider treatment mirroring Web `TableDividers`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableDividers {
    /// Negative-space rows with no visible horizontal or vertical hairlines.
    None,
    /// Clean horizontal row hairlines with no vertical column dividers.
    #[default]
    Horizontal,
    /// Full horizontal and vertical cell gridlines for dense SQL/spreadsheet views.
    Grid,
}

pub struct Table {
    id: ElementId,
    label: SharedString,
    columns: Vec<SharedString>,
    rows: Rc<[Vec<TableCell>]>,
    numbered: bool,
    striped: bool,
    dividers: TableDividers,
    selected_row: Option<usize>,
    offset: usize,
    total: usize,
    scroll: Option<UniformListScrollHandle>,
    size: specs::data_table::Size,
    summary: bool,
    end_aligned: Vec<bool>,
    /// Draws the label as the caption above the headings, as the web's `<caption>`.
    caption: bool,
}

impl Table {
    /// Validate the shape once, before constructing a table for rendering.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        columns: impl IntoIterator<Item = impl Into<SharedString>>,
        rows: Vec<Vec<TableCell>>,
    ) -> Result<Self, TableError> {
        let columns: Vec<_> = columns.into_iter().map(Into::into).collect();
        if columns.is_empty() {
            return Err(TableError::NoColumns);
        }
        for (index, row) in rows.iter().enumerate() {
            if row.len() != columns.len() {
                return Err(TableError::ColumnCount {
                    row: index + 1,
                    expected: columns.len(),
                    actual: row.len(),
                });
            }
        }
        Ok(Self {
            id: id.into(),
            label: label.into(),
            columns,
            selected_row: None,
            offset: 0,
            total: rows.len(),
            rows: rows.into(),
            numbered: false,
            striped: false,
            dividers: TableDividers::Horizontal,
            scroll: None,
            size: specs::data_table::Size::default(),
            summary: false,
            end_aligned: Vec::new(),
            caption: false,
        })
    }

    /// Row height on the Density row roles, from the DataTable Spec: `Xs` (row-xs) and
    /// `Sm` (row-sm) for a dense table beside a list or inspector, `Md` (the table row, the
    /// default) or `Lg` (control-2xl) for a roomy overview.
    pub fn size(mut self, size: specs::data_table::Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the table inside a surrounding section, as the web's `summary`: no frame but the
    /// edge rule below the last row, the headings on the section's surface in their own case,
    /// and the first column a quarter of the width.
    pub(crate) fn summary(mut self, summary: bool) -> Self {
        self.summary = summary;
        self
    }

    /// Draws the label as the caption above the headings, inside the frame. A summary
    /// table never does: its section names it, as the web's SummaryTable hides it.
    pub(crate) fn caption(mut self, caption: bool) -> Self {
        self.caption = caption;
        self
    }

    fn slots(&self) -> specs::data_table::Slots {
        specs::data_table::resolve(specs::data_table::Props {
            size: self.size,
            summary: if self.summary {
                specs::data_table::Summary::True
            } else {
                specs::data_table::Summary::False
            },
        })
    }

    /// Sets these columns, by position, at the end with tabular figures, as the web's
    /// `align: "end"` sets a numeric column.
    pub(crate) fn end_aligned(mut self, columns: Vec<bool>) -> Self {
        self.end_aligned = columns;
        self
    }

    /// The height of one row at this size and Density.
    pub fn row_height(&self, a: &Appearance) -> gpui_kit::Pixels {
        self.slots()
            .cell
            .resolve_height(a)
            .unwrap_or_else(|| table_row_height(a))
    }

    /// Alternate the background of displayed body rows with a subtle tint. Disabled by default.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Controls horizontal/vertical divider visibility (`None`, `Horizontal`, `Grid`).
    pub fn dividers(mut self, dividers: TableDividers) -> Self {
        self.dividers = dividers;
        self
    }

    pub(crate) fn set_selected_row(&mut self, selected: Option<usize>) {
        self.selected_row = selected;
    }

    pub(crate) fn with_page_range(mut self, offset: usize, total: usize) -> Self {
        self.offset = offset;
        self.total = total;
        self
    }

    /// Adds the leading row-number column. Its values count the displayed rows.
    pub fn with_row_numbers(mut self) -> Self {
        self.numbered = true;
        self
    }

    /// The content widths of each data column: its heading, as the band sets it, and the
    /// displayed cells, from their labels in the body role. The row-number column is
    /// fixed and not included. Values stay on one line: a text column's min-content is
    /// its inset, as the web's `minmax(0, max-content)` line gives, and a numeric
    /// column's is its max-content, so its figures are never cut.
    pub(crate) fn column_widths(&self, a: &Appearance, window: &Window) -> Rc<[ColumnWidth]> {
        let slots = self.slots();
        let cells = a.with_control_size(crate::ControlSize::Sm);
        let grid_rule = if self.dividers == TableDividers::Grid { px(1.) } else { px(0.) };
        let head_inset = slots.head.resolve_padding_x(a) * 2.;
        let cell_inset = slots.cell.resolve_padding_x(a) * 2.;
        let head_weight = match slots.head.weight {
            Some(specs::SpecWeight::Medium) => FontWeight::MEDIUM,
            Some(specs::SpecWeight::Semibold) => FontWeight::SEMIBOLD,
            Some(specs::SpecWeight::Bold) => FontWeight::BOLD,
            _ => FontWeight::NORMAL,
        };
        let head_size = a.text_size(crate::TextRole::Caption);
        let cell_size = cells.text_size(crate::TextRole::Body);
        let cell_weight = cells.text_weight(crate::TextRole::Body).unwrap_or(FontWeight::NORMAL);
        let measure = |text: &str, family: &SharedString, size: Pixels, weight: FontWeight, tabular: bool| -> Pixels {
            if text.is_empty() {
                return px(0.);
            }
            let mut face = font(family.clone());
            face.weight = weight;
            if tabular {
                face.features = crate::tabular_figures();
            }
            let run = TextRun { len: text.len(), font: face, ..Default::default() };
            let line = window.text_system().shape_line(SharedString::from(text.to_owned()), size, &[run], None);
            px(line.width.as_f32().ceil())
        };
        // The faces the band and the cells read: a tracked role, or the heading's own
        // tracking, reads a tracked face.
        let head_family = slots.head.tracking.map_or_else(
            || a.text_family(crate::TextRole::Caption),
            |tracking| a.tracked_sans_family(tracking.letter_spacing()),
        );
        let cell_family = cells.text_family(crate::TextRole::Body);
        let count = self.columns.len();
        self.columns
            .iter()
            .enumerate()
            .map(|(column, heading)| {
                let tabular = self.end_aligned.get(column).copied().unwrap_or(false);
                let rule = if column + 1 < count { grid_rule } else { px(0.) };
                let heading = if self.summary { heading.to_string() } else { heading.to_uppercase() };
                let mut max = measure(&heading, &head_family, head_size, head_weight, false) + head_inset;
                for row in self.rows.iter() {
                    let label = row[column].label.as_ref();
                    max = max.max(measure(label, &cell_family, cell_size, cell_weight, tabular) + cell_inset);
                }
                let min = if tabular { max } else { head_inset.max(cell_inset) };
                ColumnWidth { min: min + rule, max: max + rule, inset: cell_inset + rule }
            })
            .collect()
    }

    /// Sets the handle used to track vertical scrolling between frames.
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// Render in a height-constrained parent, using the density of this region.
    pub fn render(
        &self,
        appearance: &Appearance,
        empty_message: impl Into<SharedString>,
    ) -> Stateful<Div> {
        self.render_grid(appearance, empty_message.into(), None, None)
    }

    pub(crate) fn render_grid(
        &self,
        appearance: &Appearance,
        empty_message: SharedString,
        navigation: Option<GridNavigation>,
        widths: Option<Rc<[ColumnWidth]>>,
    ) -> Stateful<Div> {
        let palette = appearance.palette();
        let spacing = appearance.spatial();
        let slots = self.slots();
        let summary = self.summary;
        let row_height = self.row_height(appearance);
        let min_cell_width = min_cell_width(appearance);
        let numbered = self.numbered;
        let number_width = px(NUMBER_WIDTH);
        let column_count = self.columns.len() + usize::from(numbered);
        // The web's muted rule (ink at 8%): already translucent, so it takes no opacity on top.
        let rule = palette.border_muted().gpui();
        let grid_lines = self.dividers == TableDividers::Grid;
        let navigation = navigation.map(Rc::new);
        let grid = navigation.clone();
        let focus_color = appearance.workspace_colors().focus.gpui();
        let end_aligned: Rc<[bool]> = numbered
            .then_some(false)
            .into_iter()
            .chain((0..self.columns.len()).map(|i| self.end_aligned.get(i).copied().unwrap_or(false)))
            .collect();
        // A numeric column sits at the end with tabular figures, heading and cells alike.
        let numeric = SpecSlot {
            justify: Some(SpecJustify::End),
            numeric: Some(SpecNumeric::Tabular),
            ..SpecSlot::default()
        };
        let owned = appearance.clone();
        let minimum_width = match &widths {
            Some(widths) => widths.iter().map(|width| width.min).fold(px(0.), |sum, min| sum + min),
            None => min_cell_width * self.columns.len() as f32,
        } + if numbered { number_width } else { px(0.) };
        // A text value on one line ends in an ellipsis; its cell shows the whole value on hover.
        let tips = widths.is_some();
        let cell = move |slot: &SpecSlot,
                         index: usize,
                         row: Option<usize>,
                         role: Role,
                         label: SharedString,
                         content: AnyElement| {
            let position = GridPosition { row, column: index };
            let end = end_aligned.get(index).copied().unwrap_or(false);
            let styled = slot.apply(div().flex().items_center(), &owned);
            let styled = if end { numeric.apply(styled, &owned) } else { styled };
            styled
                .id(("cell", index))
                .test_support()
                .role(role)
                .aria_column_index(index)
                .aria_label(label.clone())
                .map(|cell| {
                    let data = index.checked_sub(usize::from(numbered));
                    match data.map(|column| widths.as_ref().and_then(|widths| widths.get(column))) {
                        None => cell.w(number_width).flex_none(),
                        Some(Some(width)) => width.apply(cell),
                        Some(None) if summary && index == 0 && column_count > 1 => {
                            cell.w(relative(0.25)).flex_none()
                        }
                        Some(None) => cell.flex_1().min_w(min_cell_width),
                    }
                })
                .when(grid_lines && index + 1 < column_count, |cell| {
                    cell.border_r_1().border_color(rule)
                })
                .when(tips && !end && index >= usize::from(numbered), |cell| {
                    let tip = label.clone();
                    cell.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                })
                .overflow_hidden()
                .child(
                    div()
                        .id("cell-content")
                        .test_support()
                        .min_w_0()
                        .max_w_full()
                        .child(content),
                )
                .when_some(grid.clone(), |cell, grid| {
                    let active = grid.cursor == Some(position);
                    cell.when(active, |cell| cell.aria_active_descendant())
                        .when(active && grid.focused, |cell| {
                            cell.bg(focus_color.opacity(0.15))
                                .border_color(focus_color)
                                .border_b_2()
                        })
                        .cursor_pointer()
                        .on_click(move |event, window, cx| {
                            grid.focus.focus(window, cx);
                            (grid.on_gesture)(
                                GridGesture::Click(position, event.click_count()),
                                window,
                                cx,
                            );
                        })
                })
        };
        let row_owned = appearance.clone();
        let row = move |id: ElementId, index, slot: Option<&SpecSlot>| {
            slot.map_or_else(div, |slot| slot.apply(div(), &row_owned))
                .id(id)
                .test_support()
                .role(Role::Row)
                .aria_row_index(index)
                .flex()
                .flex_none()
                .w_full()
                .h(row_height)
                .items_center()
        };
        // The web's collapsed borders draw a rule below its row: the heading band keeps
        // the full row height over its edge rule, and a ruled body row keeps its rule
        // within the row, so the last row, which has none, ends a pixel short.
        // A summary has no frame above its headings, so the web's collapsed rules fall on
        // half pixels the other way: the heading band keeps its rule within the row, and
        // the rows sit half a pixel below it, 40.5 at the table row. Chrome paints that
        // half pixel as a whole one above the first row's rule and another above the
        // frame's edge, and draws the rows' text on the pixel above, where these rows
        // keep it.
        let rule_width = px(1.);
        let ruled = self.dividers != TableDividers::None;
        let heading_height = if summary { row_height } else { row_height + rule_width };
        // The headings read as an eyebrow: muted caption capitals on the sunken band, over
        // the edge rule. The accessible name keeps the column's own case.
        // Once a row has passed under the headings, they cast the scroll shadow,
        // as the web's sticky header does; at rest they draw none.
        let scrolled = self.scroll.as_ref().map_or(0., |handle| {
            crate::base::motion::scroll_handle_progress(&handle.0.borrow().base_handle, row_height)
        });
        // The rows paint after the headings, so the shadow is cast over them: a
        // strip at the top of the rows shows only what falls below the
        // headings' edge, as the web's box shadow under its sticky cells.
        let shade = crate::base::motion::scroll_shade(appearance, scrolled, row_height + rule_width);
        let header = row("column-headings".into(), 0, Some(&slots.header))
            .h(heading_height)
            .font_family(appearance.sans_family())
            .children(
                numbered
                    .then(|| SharedString::from("#"))
                    .into_iter()
                    .chain(self.columns.iter().cloned())
                    .enumerate()
                    .map(|(index, name)| {
                        let label = if summary { name.clone() } else { name.to_uppercase().into() };
                        let text = slots.text.apply(div(), appearance).child(label).into_any_element();
                        cell(&slots.head, index, None, Role::ColumnHeader, name, text)
                            .h(heading_height)
                    }),
            );
        let canvas = palette.canvas.gpui();
        let stripe = appearance
            .system
            .tokens
            .measure_colors(appearance.scheme())
            .muted_surface
            .gpui()
            .opacity(0.22);
        let striped = self.striped;
        let dividers = self.dividers;
        let offset = self.offset;
        let hover = palette.hover.gpui();
        let selection = palette.selected.gpui();
        let selected_row = self.selected_row;
        let inspected = navigation.as_ref().and_then(|nav| nav.inspected_row);
        let row_hover = navigation.as_ref().and_then(|nav| nav.on_row_hover.clone());
        let arrivals = navigation.as_ref().map(|nav| nav.arrivals.clone()).unwrap_or_default();
        let receipts = navigation.as_ref().map(|nav| nav.receipts.clone()).unwrap_or_default();
        let wash = crate::base::feedback::colors(appearance, crate::base::Tone::Success).surface.gpui();
        let muted = palette.muted.gpui();
        let row_count = self.rows.len();
        let rows = self.rows.clone();
        let row_appearance = appearance.with_control_size(crate::ControlSize::Sm);
        let body = uniform_list("table-rows", row_count, move |range, _, _| {
            range
                .map(|index| {
                    let number_cell = numbered.then(|| {
                        let number = SharedString::from((offset + index + 1).to_string());
                        let content = row_appearance
                            .text(TextRole::Caption)
                            .font_family(row_appearance.mono_family())
                            .child(number.clone())
                            .into_any_element();
                        cell(&slots.cell, 0, Some(index), Role::Cell, number, content)
                            .when(ruled, |cell| cell.h(row_height - rule_width))
                    });
                    let data_cells = rows[index].iter().enumerate().map(|(column, data)| {
                        cell(
                            &slots.cell,
                            column + usize::from(numbered),
                            Some(index),
                            Role::Cell,
                            data.label.clone(),
                            (data.content)(&row_appearance),
                        )
                        .when_some(receipts.get(&(index, column)).copied(), |cell, strength| {
                            cell.bg(wash.opacity(strength))
                        })
                        .when(ruled, |cell| cell.h(row_height - rule_width))
                    });
                    // The frame closes the last row, as the web's `last:border-b-0`.
                    let rule = (dividers != TableDividers::None && index + 1 < row_count)
                        .then_some(&slots.row);
                    let last = ruled && rule.is_none();
                    row(("result", index).into(), offset + index + 1, rule)
                        .when(last, |row| row.h(row_height - rule_width))
                        .bg(if striped && (offset + index) % 2 == 1 {
                            stripe
                        } else {
                            canvas
                        })
                        .when(selected_row == Some(index), |row| {
                            row.bg(selection).aria_selected(true)
                        })
                        .when(selected_row != Some(index), |row| {
                            row.when(inspected == Some(index), |row| row.bg(hover))
                                .hover(|style| style.bg(hover))
                        })
                        .when_some(row_hover.clone(), |row, listener| {
                            row.on_hover(move |over, window, cx| listener(index, *over, window, cx))
                        })
                        .when_some(arrivals.get(&index).copied(), |row, frame| {
                            row.relative().top(frame.offset).opacity(frame.opacity)
                        })
                        .children(number_cell.into_iter().chain(data_cells))
                })
                .collect()
        })
        // The list asks for all its rows, each one row high, as the web's table
        // does; a shorter host shrinks it and the rows scroll.
        .h(row_height * row_count as f32 - if ruled && row_count > 0 { rule_width } else { px(0.) })
        .min_h_0()
        .w_full()
        .when_some(self.scroll.as_ref(), |list, handle| {
            list.track_scroll(handle)
        });
        let caption = (self.caption && !summary).then(|| {
            slots.caption.apply(div(), appearance).child(self.label.clone())
        });
        let content = div()
            .flex()
            .flex_col()
            .min_w(minimum_width)
            .min_h_0()
            .w_full()
            .children(caption)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .w_full()
                    .child(header)
                    .when(summary, |rows| rows.child(div().flex_none().h(rule_width)))
                    .child(body)
                    .when(summary && row_count > 0, |rows| rows.child(div().flex_none().h(rule_width)))
                    .children(shade),
            )
            .when(row_count == 0, |view| {
                view.child(
                    div()
                        .px(spacing.inset_md())
                        .py(spacing.layout_gap_sm())
                        .text_color(muted)
                        .child(empty_message),
                )
            });
        slots
            .frame
            .apply(div(), appearance)
            .id(self.id.clone())
            .role(if navigation.is_some() {
                Role::Grid
            } else {
                Role::Table
            })
            .aria_label(self.label.clone())
            .aria_row_count(self.total + 1)
            .aria_column_count(column_count)
            // The frame hugs its rows, as the web's does; a host shorter than them
            // shrinks it, and the rows scroll.
            .min_h_0()
            .min_w_0()
            .overflow_x_scroll()
            .child(content)
            .when_some(navigation, |table, nav| {
                table
                    .track_focus(&nav.focus.clone().tab_index(0).tab_stop(true))
                    .track_scroll(&nav.scroll)
                    .focus_visible(|style| style.border_color(focus_color))
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if matches!(
                            key,
                            "left"
                                | "right"
                                | "up"
                                | "down"
                                | "home"
                                | "end"
                                | "enter"
                                | "space"
                                | "pageup"
                                | "pagedown"
                        ) {
                            cx.stop_propagation();
                            (nav.on_gesture)(
                                GridGesture::Key(
                                    key.to_owned().into(),
                                    event.keystroke.modifiers.control,
                                ),
                                window,
                                cx,
                            );
                        }
                    })
            })
    }
}

/// One row height per Density stop, the same one the web table uses.
pub fn table_row_height(a: &Appearance) -> gpui_kit::Pixels {
    a.spatial().table_row()
}
