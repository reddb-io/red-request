//! The checked rows of a DataTable and the bar that acts on them, by the web's rules
//! (`kits/data/src/core/table-selection.ts`): an action reaches only the rows the filters
//! show, and after a partial failure only the rows still to do stay checked.
use super::table::{TableActionItem, TableActionTone, TableBulkBarPosition};
use crate::base::{
    Button, ButtonVariant, CheckboxState, ControlSize, LoadingIndicator, LoadingIndicatorSize, Tone,
    parts::quiet,
};
use crate::table::{GridGesture, GridListener};
use crate::{Appearance, TextRole};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window, anchored, deferred, div,
    point, px,
};
use std::collections::{HashMap, HashSet};

/// One row a bulk action could not finish.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableBulkFailure {
    pub key: SharedString,
    /// Why, in the reader's words: shown in the bar, grouped, and on the row.
    pub reason: Option<SharedString>,
}

impl TableBulkFailure {
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self { key: key.into(), reason: None }
    }

    pub fn reason(mut self, reason: impl Into<SharedString>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// What the checked rows of a table amount to for its current filters.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DataTableSelection {
    /// The checked rows an action must act on: the ones the filters still show, on any page.
    /// A row is named by its `with_row_key` value, or its index without one.
    pub keys: Vec<SharedString>,
    /// Those rows' indices among the rows the table holds.
    pub rows: Vec<usize>,
    /// How many rows an action covers: `keys`, or every matching row with `all_matching`.
    pub count: usize,
    /// Checked rows the filters hide now. They stay checked, and no action reaches them.
    pub hidden_keys: Vec<SharedString>,
    /// With `with_select_all_matching`, the person chose every row that matches, pages not
    /// loaded included. Act by the table's `query()` then.
    pub all_matching: bool,
}

/// What the header, the rows and the bar draw.
pub(super) struct SelectionView {
    pub selection: DataTableSelection,
    pub page: CheckboxState,
    /// How many rows "select all" would cover, when the page is checked and more rows match.
    pub offer: Option<usize>,
    /// The rows still checked that the last action could not finish, by key.
    pub failures: HashMap<SharedString, SharedString>,
    pub outcome: Option<String>,
    pub running: Option<usize>,
}

/// The rows a table holds, by key, as its filters leave them.
pub(super) struct Rows<'a> {
    pub source: &'a [SharedString],
    pub matching: &'a [usize],
    pub page: &'a [usize],
    /// The result count when a server holds the other pages.
    pub server_total: Option<usize>,
}

#[derive(Default)]
pub(super) struct Selection {
    pub enabled: bool,
    pub offer_all: bool,
    pub actions: Vec<TableActionItem>,
    pub position: TableBulkBarPosition,
    checked: Vec<SharedString>,
    all_matching: bool,
    running: Option<DataTableSelection>,
    done: usize,
    failed: Vec<TableBulkFailure>,
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        self.checked.is_empty()
    }

    pub fn clear(&mut self) {
        self.checked.clear();
        self.all_matching = false;
        self.failed.clear();
    }

    pub fn view(&self, rows: &Rows) -> SelectionView {
        let checked: HashSet<&SharedString> = self.checked.iter().collect();
        let holds = |row: &&usize| checked.contains(&rows.source[**row]);
        let all_matching = self.all_matching && rows.server_total.is_some() && !checked.is_empty();
        let mut selection = DataTableSelection { all_matching, ..Default::default() };
        if rows.server_total.is_some() {
            selection.keys = self.checked.clone();
            selection.rows = rows.page.iter().filter(holds).copied().collect();
        } else if !checked.is_empty() {
            let matching: HashSet<&SharedString> = rows.matching.iter().map(|&row| &rows.source[row]).collect();
            let source: HashSet<&SharedString> = rows.source.iter().collect();
            selection.rows = rows.matching.iter().filter(holds).copied().collect();
            for key in &self.checked {
                if matching.contains(key) {
                    selection.keys.push(key.clone());
                } else if source.contains(key) {
                    selection.hidden_keys.push(key.clone());
                }
            }
        }
        selection.count = match rows.server_total {
            Some(total) if all_matching => total,
            _ => selection.keys.len(),
        };
        let on_page = if all_matching { rows.page.len() } else { rows.page.iter().filter(holds).count() };
        let page = match on_page {
            0 => CheckboxState::Unchecked,
            count if count == rows.page.len() => CheckboxState::Checked,
            _ => CheckboxState::Indeterminate,
        };
        let reachable = match rows.server_total {
            Some(total) if self.offer_all => total,
            Some(_) => 0,
            None => rows.matching.len(),
        };
        let offer = (page == CheckboxState::Checked && !all_matching && reachable > selection.keys.len())
            .then_some(reachable);
        // A row that was unchecked, or is gone, takes its failure along.
        let failed: Vec<&TableBulkFailure> = self
            .failed
            .iter()
            .filter(|failure| checked.contains(&failure.key))
            .filter(|failure| rows.server_total.is_some() || rows.source.contains(&failure.key))
            .collect();
        SelectionView {
            page,
            offer,
            outcome: (!failed.is_empty()).then(|| outcome_text(self.done, &failed)),
            failures: failed
                .into_iter()
                .map(|failure| (failure.key.clone(), failure.reason.clone().unwrap_or_default()))
                .collect(),
            running: self.running.as_ref().map(|running| running.count),
            selection,
        }
    }

    /// One row's checkbox. Out of "every matching row", unchecking one leaves the rest of the page.
    pub fn toggle(&mut self, key: SharedString, rows: &Rows) {
        if self.view(rows).selection.all_matching {
            self.checked = page_keys(rows).filter(|other| *other != key).collect();
        } else if let Some(at) = self.checked.iter().position(|other| *other == key) {
            self.checked.remove(at);
        } else {
            self.checked.push(key);
        }
        self.all_matching = false;
    }

    /// The header checkbox: checks the rest of the page, or clears a page that is all checked.
    pub fn toggle_page(&mut self, rows: &Rows) {
        let view = self.view(rows);
        if view.selection.all_matching {
            self.clear();
        } else if view.page == CheckboxState::Checked {
            let page: HashSet<SharedString> = page_keys(rows).collect();
            self.checked.retain(|key| !page.contains(key));
        } else {
            self.check(page_keys(rows).collect());
        }
    }

    pub fn check_matching(&mut self, rows: &Rows) {
        if rows.server_total.is_none() {
            self.check(rows.matching.iter().map(|&row| rows.source[row].clone()).collect());
        } else if self.offer_all && !self.checked.is_empty() {
            self.all_matching = true;
        }
    }

    fn check(&mut self, keys: Vec<SharedString>) {
        let known: HashSet<SharedString> = self.checked.iter().cloned().collect();
        self.checked.extend(keys.into_iter().filter(|key| !known.contains(key)));
    }

    pub fn begin(&mut self, rows: &Rows) -> Option<DataTableSelection> {
        let selection = self.view(rows).selection;
        if self.running.is_some() || selection.count == 0 {
            return None;
        }
        self.failed.clear();
        self.running = Some(selection.clone());
        Some(selection)
    }

    /// What the action did is unchecked; what failed stays checked for another try.
    pub fn finish(&mut self, failed: Vec<TableBulkFailure>) {
        let Some(ran) = self.running.take() else {
            return;
        };
        let undone: HashSet<SharedString> = failed.iter().map(|failure| failure.key.clone()).collect();
        if ran.all_matching {
            self.checked.clear();
            self.all_matching = false;
        } else {
            let done: HashSet<SharedString> = ran.keys.into_iter().filter(|key| !undone.contains(key)).collect();
            self.checked.retain(|key| !done.contains(key));
        }
        self.done = ran.count.saturating_sub(failed.len());
        self.check(failed.iter().map(|failure| failure.key.clone()).collect());
        self.failed = failed;
    }

    /// The bar over the table: the count, what the filters hold back, how the last action
    /// went, then the actions. `None` while nothing is checked.
    pub fn bar(&self, a: &Appearance, id: &ElementId, view: &SelectionView, on_gesture: &GridListener, window: &Window) -> Option<AnyElement> {
        let SelectionView { selection, offer, outcome, running, .. } = view;
        if selection.count == 0 && selection.hidden_keys.is_empty() && running.is_none() {
            return None;
        }
        let floating = self.position == TableBulkBarPosition::Floating;
        let (palette, space) = (a.palette(), a.spatial());
        let small = a.with_control_size(ControlSize::Sm);
        // The web's `rounded-sm`.
        let corner = a.choice_radius();
        let caption = |text: SharedString| a.text(TextRole::Caption).whitespace_nowrap().child(text);
        let send = |gesture: fn() -> GridGesture| {
            let on_gesture = on_gesture.clone();
            move |window: &mut Window, cx: &mut gpui_kit::App| on_gesture(gesture(), window, cx)
        };
        let count = SharedString::from(format!("{} selected", selection.count));
        let mut status = vec![count.to_string()];
        let mut summary = div()
            .flex()
            .flex_wrap()
            .items_center()
            .min_w_0()
            .gap_x(space.gap_md())
            .gap_y(space.gap_sm())
            .child(
                caption(count)
                    .font_family(a.mono_family())
                    .font_features(crate::tabular_figures())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.ink.gpui()),
            );
        if !selection.hidden_keys.is_empty() {
            let hidden = format!("{} hidden by filters", selection.hidden_keys.len());
            status.push(hidden.clone());
            summary = summary.child(caption(hidden.into()).text_color(palette.muted.gpui()));
        }
        if let Some(count) = running {
            let label = format!("Working on {count}");
            status.push(label.clone());
            summary = summary.child(
                LoadingIndicator::new(a, (id.clone(), "bulk-working"), label).size(LoadingIndicatorSize::Small),
            );
        } else if let Some(outcome) = outcome {
            status.push(outcome.clone());
            let ink = crate::base::feedback::colors(a, Tone::Danger).foreground.gpui();
            summary = summary.child(a.text(TextRole::Caption).min_w_0().text_color(ink).child(outcome.clone()));
        }
        if let Some(offer) = offer.filter(|_| running.is_none()) {
            let label = SharedString::from(format!("Select all {offer}"));
            summary = summary.child(
                quiet(a, (id.clone(), "select-matching"), label.clone(), None, send(|| GridGesture::CheckMatching))
                    .rounded(corner)
                    .px(space.gap_sm())
                    .py(px(2.))
                    .child(
                        caption(label)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.ink.gpui())
                            .underline(),
                    ),
            );
        }
        if selection.count > 0 && !self.actions.is_empty() {
            summary = summary.child(div().flex().flex_wrap().items_center().gap(space.gap_sm()).children(
                self.actions.iter().map(|item| {
                    let (gesture, action) = (on_gesture.clone(), item.id.clone());
                    Button::new(&small, (id.clone(), SharedString::from(format!("bulk-{}", item.id))), item.label.clone())
                        .variant(ButtonVariant::Secondary)
                        .when(item.tone == TableActionTone::Danger, |button| button.tone(Tone::Danger))
                        .disabled(item.disabled || running.is_some())
                        .on_click(move |_, window, cx| gesture(GridGesture::Bulk(action.clone()), window, cx))
                }),
            ));
        }
        let clear = SharedString::from(if floating { "Esc · Clear" } else { "Clear" });
        let clear = quiet(a, (id.clone(), "bulk-clear"), "Clear", None, send(|| GridGesture::ClearChecks))
            .rounded(corner)
            .flex_none()
            .px(px(8.))
            .py(px(2.))
            .when(running.is_some(), |button| button.opacity(0.5))
            .child(caption(clear).font_family(a.mono_family()));
        let surface = if floating { palette.overlay() } else { palette.raised };
        let bar = div()
            .id((id.clone(), "bulk-bar"))
            .test_support()
            .role(Role::Status)
            .aria_label(status.join(", "))
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(space.gap_md())
            .rounded(a.panel_radius())
            .border_1()
            .border_color(palette.primary.gpui().opacity(if floating { 0.45 } else { 0.4 }))
            .bg(surface.gpui())
            .px(space.inset_md())
            .py(if floating { space.inset_sm() } else { space.gap_sm() })
            .font_family(a.sans_family())
            .child(summary)
            .child(clear);
        if !floating {
            return Some(bar.justify_between().into_any_element());
        }
        // The web's dock: in the middle of the window, 20px over its lower edge.
        let view = window.viewport_size();
        Some(
            deferred(
                anchored()
                    .anchor(Anchor::BottomCenter)
                    .position(point(view.width / 2., view.height - px(20.)))
                    .child(
                        bar.occlude()
                            .max_w(view.width - px(32.))
                            .shadow(a.elevation_shadow(crate::Elevation::Overlay)),
                    ),
            )
            .with_priority(crate::base::layer::above(crate::base::layer::LIST))
            .into_any_element(),
        )
    }
}

fn page_keys<'a>(rows: &'a Rows) -> impl Iterator<Item = SharedString> + 'a {
    rows.page.iter().map(|&row| rows.source[row].clone())
}

/// "22 done, 3 failed: In use (2), No permission". Reasons are grouped; past three, the rest is counted.
fn outcome_text(done: usize, failed: &[&TableBulkFailure]) -> String {
    let mut reasons: Vec<(&SharedString, usize)> = Vec::new();
    for reason in failed.iter().filter_map(|failure| failure.reason.as_ref()) {
        match reasons.iter_mut().find(|(known, _)| *known == reason) {
            Some((_, count)) => *count += 1,
            None => reasons.push((reason, 1)),
        }
    }
    let mut shown: Vec<String> = reasons
        .iter()
        .take(3)
        .map(|(reason, count)| if *count > 1 { format!("{reason} ({count})") } else { reason.to_string() })
        .collect();
    if reasons.len() > 3 {
        shown.push(format!("{} more", reasons.len() - 3));
    }
    let result = if done > 0 {
        format!("{done} done, {} failed", failed.len())
    } else {
        format!("{} failed", failed.len())
    };
    if shown.is_empty() { result } else { format!("{result}: {}", shown.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(names: &[&str]) -> Vec<SharedString> {
        names.iter().map(|name| SharedString::from(name.to_string())).collect()
    }

    #[test]
    fn an_action_never_reaches_a_row_the_filters_hide() {
        let source = keys(&["a", "b", "c", "d"]);
        let all = Rows { source: &source, matching: &[0, 1, 2, 3], page: &[0, 1], server_total: None };
        let mut selection = Selection::default();
        selection.toggle("a".into(), &all);
        assert_eq!(selection.view(&all).page, CheckboxState::Indeterminate);
        selection.toggle_page(&all);
        let view = selection.view(&all);
        assert_eq!((view.page, view.offer), (CheckboxState::Checked, Some(4)));
        let filtered = Rows { matching: &[0, 2], page: &[0, 2], ..all };
        let view = selection.view(&filtered);
        assert_eq!(view.selection.keys, keys(&["a"]));
        assert_eq!(view.selection.hidden_keys, keys(&["b"]));
        // A row the application removed no longer counts.
        let source = keys(&["a", "c", "d"]);
        let view = selection.view(&Rows { source: &source, matching: &[0, 1, 2], page: &[0, 1], server_total: None });
        assert_eq!((view.selection.count, view.selection.hidden_keys.len()), (1, 0));
    }

    #[test]
    fn a_server_result_is_chosen_whole_only_when_the_action_can_run_by_query() {
        let source = keys(&["a", "b"]);
        let rows = Rows { source: &source, matching: &[0, 1], page: &[0, 1], server_total: Some(9) };
        let mut selection = Selection::default();
        selection.toggle_page(&rows);
        assert_eq!(selection.view(&rows).offer, None);
        selection.check_matching(&rows);
        assert!(!selection.view(&rows).selection.all_matching);
        selection.offer_all = true;
        assert_eq!(selection.view(&rows).offer, Some(9));
        selection.check_matching(&rows);
        assert_eq!(selection.view(&rows).selection.count, 9);
        selection.toggle("a".into(), &rows);
        let view = selection.view(&rows).selection;
        assert_eq!((view.all_matching, view.keys), (false, keys(&["b"])));
    }

    #[test]
    fn what_failed_stays_checked_and_explained_and_the_rest_is_let_go() {
        let source = keys(&["a", "b", "c"]);
        let rows = Rows { source: &source, matching: &[0, 1, 2], page: &[0, 1, 2], server_total: None };
        let mut selection = Selection::default();
        selection.toggle_page(&rows);
        assert_eq!(selection.begin(&rows).unwrap().count, 3);
        assert!(selection.begin(&rows).is_none(), "one action at a time");
        let used = |key: &str| TableBulkFailure::new(key.to_string()).reason("In use");
        selection.finish(vec![used("b"), used("c")]);
        let view = selection.view(&rows);
        assert_eq!(view.selection.keys, keys(&["b", "c"]));
        assert_eq!(view.outcome.as_deref(), Some("1 done, 2 failed: In use (2)"));
        selection.toggle("b".into(), &rows);
        assert_eq!(selection.view(&rows).failures.len(), 1);
        selection.begin(&rows);
        selection.finish(vec![]);
        assert!(selection.is_empty());
        assert_eq!(selection.view(&rows).outcome, None);
    }

    #[test]
    fn reasons_past_three_are_counted() {
        let failed: Vec<_> = ["In use", "In use", "Locked", "No permission", "Offline", "Expired"]
            .map(|reason| TableBulkFailure::new("k").reason(reason))
            .into();
        let failed: Vec<_> = failed.iter().collect();
        assert_eq!(outcome_text(19, &failed), "19 done, 6 failed: In use (2), Locked, No permission, 2 more");
    }
}
