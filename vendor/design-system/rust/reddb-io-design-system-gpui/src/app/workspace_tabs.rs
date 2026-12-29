use crate::{Appearance, TextRole, specs::workspace_tabs as spec};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    TestSupportExt, Window, div, px,
};
use std::{collections::HashMap, rc::Rc};

/// The tab row's size relative to Density, from its Component Spec: `Md` (the
/// default) is a workspace's row, `Sm` and `Xs` a tool window's denser strip,
/// `Lg` a touch-first workspace.
pub use crate::specs::workspace_tabs::Size as WorkspaceTabsSize;

/// A document presented by the caller. IDs stay stable across selection and closing.
#[derive(Clone)]
pub struct WorkspaceTab {
    pub id: usize,
    pub label: SharedString,
    pub closable: bool,
    pub dirty: bool,
    pub busy: bool,
    pub disabled: bool,
}

impl WorkspaceTab {
    pub fn new(id: usize, label: impl Into<SharedString>) -> Self {
        Self {
            id,
            label: label.into(),
            closable: true,
            dirty: false,
            busy: false,
            disabled: false,
        }
    }
}

/// Requests sent to the document owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceTabEvent {
    Select(usize),
    Close(usize),
}

/// Controlled document tabs with keyboard navigation and a separate close target.
///
/// The strip is the web's document tab row, from the WorkspaceTabs Spec: each
/// tab is its label between the size's insets over a 2px rail, never shorter
/// than a control of its size ([`Self::row_height`]). The accessible copy defaults to the web's
/// English; set [`Self::close_label`], [`Self::dirty_label`] and
/// [`Self::busy_label`] for another language.
pub struct WorkspaceTabs {
    id: ElementId,
    label: SharedString,
    close_label: SharedString,
    dirty_label: SharedString,
    busy_label: SharedString,
    size: WorkspaceTabsSize,
    focus: HashMap<usize, FocusHandle>,
    scroll: ScrollHandle,
}

/// The selection rail under each tab, the web's `border-b-2`.
const RAIL: f32 = 2.;

impl WorkspaceTabs {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            close_label: "Close".into(),
            dirty_label: "Unsaved changes".into(),
            busy_label: "Running".into(),
            size: WorkspaceTabsSize::Md,
            focus: HashMap::new(),
            scroll: ScrollHandle::new(),
        }
    }

    /// The close target's accessible name, before the document's label: `Close Draft`.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }

    /// How a document with unsaved changes is described: `Unsaved changes`.
    pub fn dirty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dirty_label = label.into();
        self
    }

    /// The word for a running document, shown beside its label and read with it: `Running`.
    pub fn busy_label(mut self, label: impl Into<SharedString>) -> Self {
        self.busy_label = label.into();
        self
    }

    /// The tab row's size: `Md` by default, as the web's `size`.
    pub fn size(mut self, size: WorkspaceTabsSize) -> Self {
        self.size = size;
        self
    }

    /// The `Md` tab row's height; see [`Self::row_height`].
    pub fn height(a: &Appearance) -> Pixels {
        Self::height_at(a, WorkspaceTabsSize::Md)
    }

    /// This strip's row height: its size's line between the Spec's insets above
    /// and below over the 2px rail, never under a control of that size (the web's
    /// `min-h`, which holds the rail). The host's rule under the row is not in it.
    pub fn row_height(&self, a: &Appearance) -> Pixels {
        Self::height_at(a, self.size)
    }

    fn height_at(a: &Appearance, size: WorkspaceTabsSize) -> Pixels {
        let trigger = spec::resolve(spec::Props { size }).trigger;
        let line = a.text_line_height(trigger.resolve_role(a).unwrap_or(TextRole::Body));
        let content = line + trigger.resolve_padding_y(a) * 2. + px(RAIL);
        content.max(trigger.resolve_min_height(a).unwrap_or(px(0.)))
    }

    /// The close cell's button height: a control a step below the tab, as the
    /// web's Button `size`, so the button and the rail fit in the row.
    fn close_height(&self, a: &Appearance) -> Pixels {
        let s = a.spatial();
        match self.size {
            WorkspaceTabsSize::Xs => s.control_height_2xs(),
            WorkspaceTabsSize::Sm => s.control_height_xs(),
            WorkspaceTabsSize::Md => s.control_height_sm(),
            WorkspaceTabsSize::Lg => s.control_height_md(),
            WorkspaceTabsSize::Xl => s.control_height_lg(),
        }
    }

    /// Restores focus to an existing document after the owner removes a tab.
    pub fn focus(&self, id: usize, window: &mut Window, cx: &mut App) {
        if let Some(handle) = self.focus.get(&id) {
            handle.focus(window, cx);
        }
    }

    /// Renders the tab strip. Selection, closing and document content remain caller-owned.
    pub fn render(
        &mut self,
        a: &Appearance,
        items: &[WorkspaceTab],
        selected: Option<usize>,
        height: Pixels,
        on_event: impl Fn(WorkspaceTabEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let a = &a.for_app(cx);
        self.focus
            .retain(|id, _| items.iter().any(|item| item.id == *id));
        let enabled: Rc<[_]> = items
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.disabled)
            .map(|(index, item)| {
                let focus = self
                    .focus
                    .entry(item.id)
                    .or_insert_with(|| cx.focus_handle());
                (index, item.id, focus.clone())
            })
            .collect();
        let tab_stop = selected
            .filter(|id| enabled.iter().any(|(_, item, _)| item == id))
            .or_else(|| enabled.first().map(|(_, id, _)| *id));
        let on_event = Rc::new(on_event);
        let p = a.palette();
        let s = a.spatial();
        let slots = spec::resolve(spec::Props { size: self.size });
        // The row's height is the host's: the Spec's min height (which holds the
        // rail on the web) is in it, so the trigger only fills what is above the rail.
        let trigger = crate::specs::SpecSlot { min_height: None, ..slots.trigger };
        let role = trigger.resolve_role(a).unwrap_or(TextRole::Body);
        let close_height = self.close_height(a);
        let focus_color = a.workspace_colors().focus.gpui();
        // The web's `rounded-t-sm`.
        let corner = px(2.);
        let rows = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let id = item.id;
                let label = item.label.clone();
                let active = selected == Some(id);
                // Read as the web's: the busy word joins the name, and the
                // status line describes the tab.
                let name: SharedString = if item.busy {
                    format!("{label}, {}", self.busy_label).into()
                } else {
                    label.clone()
                };
                let description = [
                    item.dirty.then(|| self.dirty_label.clone()),
                    item.busy.then(|| self.busy_label.clone()),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", ");
                // What the eye reads beside the label: a dot for unsaved
                // changes and the busy word.
                let status = match (item.dirty, item.busy) {
                    (true, true) => Some(format!("• {}", self.busy_label)),
                    (true, false) => Some("•".to_string()),
                    (false, true) => Some(self.busy_label.to_string()),
                    (false, false) => None,
                };
                let select = on_event.clone();
                let close = on_event.clone();
                let keys = on_event.clone();
                let enabled = enabled.clone();
                let scroll = self.scroll.clone();
                let closable = item.closable && !item.disabled;
                // The trigger: the label and its status between the Spec's
                // insets, the web's `max-w` of eight controls and the Spec's
                // `min-w` of a touch target.
                let tab = trigger
                    .apply(div(), a)
                    .id(("workspace-tab", id))
                    .test_support()
                    .role(Role::Tab)
                    .aria_label(name)
                    .aria_selected(active)
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(items.len())
                    .when(closable, |tab| tab.aria_keyshortcuts("Delete"))
                    .when(!description.is_empty(), |tab| {
                        tab.aria_description(description)
                    })
                    .max_w(s.control_height_md() * 8.)
                    .h_full()
                    .rounded_tl(corner)
                    .when(!closable, |tab| tab.rounded_tr(corner))
                    .when(!active && !item.disabled, |tab| {
                        tab.hover(|style| style.bg(p.hover.gpui()))
                    })
                    .focus_visible(|style| style.bg(focus_color.opacity(0.16)))
                    .child(
                        a.text(role)
                            .text_color(p.ink.gpui())
                            .when(active, |label| label.font_weight(FontWeight::MEDIUM))
                            .min_w_0()
                            .truncate()
                            .child(label.clone()),
                    )
                    .when_some(status, |tab, status| {
                        tab.child(slots.status.apply(div(), a).child(status))
                    })
                    .when_some(self.focus.get(&id), |tab, focus| {
                        let click_focus = focus.clone();
                        let tactile = a.motion_spec().press_scale < 0.999;
                        tab.track_focus(&focus.clone().tab_index(0).tab_stop(tab_stop == Some(id)))
                            .relative()
                            .cursor_pointer()
                            .when(tactile, |tab| tab.active(|style| style.top(px(1.))))
                            .on_click(move |_, window, cx| {
                                click_focus.focus(window, cx);
                                select(WorkspaceTabEvent::Select(id), window, cx);
                            })
                            .on_key_down(move |event, window, cx| {
                                let Some(current) =
                                    enabled.iter().position(|(_, tab, _)| *tab == id)
                                else {
                                    return;
                                };
                                let target = match event.keystroke.key.as_str() {
                                    "left" => (current + enabled.len() - 1) % enabled.len(),
                                    "right" => (current + 1) % enabled.len(),
                                    "home" => 0,
                                    "end" => enabled.len() - 1,
                                    "delete" if closable => {
                                        cx.stop_propagation();
                                        keys(WorkspaceTabEvent::Close(id), window, cx);
                                        return;
                                    }
                                    _ => return,
                                };
                                cx.stop_propagation();
                                let (index, id, focus) = &enabled[target];
                                scroll.scroll_to_item(*index);
                                focus.focus(window, cx);
                                keys(WorkspaceTabEvent::Select(*id), window, cx);
                            })
                    });
                // One tab and its close cell share the selected fill, the
                // divider on their end and the rail under them. The rail is
                // its own bar: GPUI has one border colour for every side.
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .h_full()
                    .pb(px(RAIL))
                    .border_r_1()
                    .border_color(p.border.gpui())
                    .rounded_tl(corner)
                    .when(!closable, |item| item.rounded_tr(corner))
                    .when(active, |item| item.bg(p.selected.gpui()))
                    .when(item.disabled, |item| item.opacity(0.5))
                    .child(tab)
                    .when(closable, |tab| {
                        // The web's close cell: a ghost Button a step below the
                        // tab, a control tall and at least a touch target wide.
                        tab.child(
                            div().flex().items_center().child(
                                div()
                                    .id(("workspace-close", id))
                                    .test_support()
                                    .role(Role::Button)
                                    .aria_label(format!("{} {label}", self.close_label))
                                    .focusable()
                                    .tab_stop(false)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(close_height)
                                    .w(close_height.max(s.target_min()))
                                    .rounded(a.radius())
                                    .cursor_pointer()
                                    .text_color(p.muted.gpui())
                                    .hover(|style| style.bg(p.hover.gpui()).text_color(p.ink.gpui()))
                                    .on_click(move |_, window, cx| {
                                        close(WorkspaceTabEvent::Close(id), window, cx)
                                    })
                                    .child(
                                        a.text(TextRole::Caption)
                                            .font_weight(FontWeight::MEDIUM)
                                            .child("×"),
                                    ),
                            ),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(RAIL))
                            .when(active, |rail| rail.bg(p.ink.gpui())),
                    )
            })
            .collect::<Vec<_>>();
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::TabList)
            .aria_label(self.label.clone())
            .h(height)
            .w_full()
            .min_w_0()
            .flex_none()
            .flex()
            .track_scroll(&self.scroll)
            .overflow_x_scroll()
            .children(rows)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui_kit::{AppContext as _, Context, HeadlessAppContext, Render, WindowOptions, open_window, platform};
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use std::sync::Arc;

    /// Two strips of one unsaved, running "Draft": the defaults, and a host's own copy.
    struct Strips {
        appearance: Appearance,
        english: WorkspaceTabs,
        host: WorkspaceTabs,
    }

    impl Render for Strips {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = self.appearance.clone();
            let mut draft = WorkspaceTab::new(1, "Draft");
            draft.dirty = true;
            draft.busy = true;
            let items = [draft];
            let height = WorkspaceTabs::height(&a);
            div()
                .flex()
                .flex_col()
                .child(self.english.render(&a, &items, Some(1), height, |_, _, _| {}, cx))
                .child(self.host.render(&a, &items, Some(1), height, |_, _, _| {}, cx))
        }
    }

    /// A tab reads as the web's in English unless the host names it, and the
    /// row is the web's: a body line between `inset_sm`s over the rail.
    #[test]
    fn a_tab_reads_the_webs_english_unless_the_host_names_it() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let (handle, height) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let height = WorkspaceTabs::height(&a);
            let window = open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                |_, cx| {
                    cx.new(|_| Strips {
                        appearance: a,
                        english: WorkspaceTabs::new("english", "Documents"),
                        host: WorkspaceTabs::new("host", "Documentos")
                            .close_label("Fechar")
                            .busy_label("Em execução"),
                    })
                },
            )
            .unwrap();
            (window.0, height)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.try_find_by_label("Close Draft").is_some());
            assert!(window.try_find_by_label("Fechar Draft").is_some());
            assert!(window.try_find_by_label("Draft, Em execução").is_some());
            let tab = window.find_by_label("Draft, Running").bounds();
            // The trigger stands on the rail, as the web's on its `border-b-2`.
            assert_eq!(tab.size.height + px(RAIL), height);
        })
        .unwrap();
    }
    const SIZES: [WorkspaceTabsSize; 5] = [
        WorkspaceTabsSize::Xs,
        WorkspaceTabsSize::Sm,
        WorkspaceTabsSize::Md,
        WorkspaceTabsSize::Lg,
        WorkspaceTabsSize::Xl,
    ];

    /// One closable "Draft" strip at each size, each on its own row height.
    struct Sized {
        appearance: Appearance,
        strips: Vec<WorkspaceTabs>,
    }

    impl Render for Sized {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let a = self.appearance.clone();
            let items = [WorkspaceTab::new(1, "Draft")];
            div().flex().flex_col().children(self.strips.iter_mut().map(|strip| {
                let height = strip.row_height(&a);
                strip.render(&a, &items, Some(1), height, |_, _, _| {}, cx)
            }))
        }
    }

    /// Each size's tab is its row less the rail, the row never under a control
    /// of its size, and the close target a control a step below the tab.
    #[test]
    fn each_size_takes_its_specs_row_and_a_close_target_a_step_below() {
        let mut app = HeadlessAppContext::with_asset_source(
            platform::current_platform(true).text_system(),
            Arc::new(crate::Assets),
        );
        let (handle, a) = app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Light);
            let strips = SIZES
                .iter()
                .enumerate()
                .map(|(index, size)| WorkspaceTabs::new(("sized", index), "Documents").size(*size))
                .collect();
            let window = open_window(
                WindowOptions { show: false, focus: false, ..Default::default() },
                cx,
                |_, cx| cx.new(|_| Sized { appearance: a.clone(), strips }),
            )
            .unwrap();
            (window.0, a)
        });
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let s = a.spatial();
            let tabs = window.find_all_by_label("Draft");
            let closes = window.find_all_by_label("Close Draft");
            assert_eq!((tabs.len(), closes.len()), (5, 5));
            let controls = [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
            let close = [s.control_height_2xs(), s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg()];
            let mut rows = Vec::new();
            for (index, size) in SIZES.iter().enumerate() {
                let row = WorkspaceTabs::new("probe", "Documents").size(*size).row_height(&a);
                assert_eq!(tabs[index].bounds().size.height + px(RAIL), row, "{size:?}");
                assert!(row >= controls[index], "{size:?}");
                assert_eq!(closes[index].bounds().size.height, close[index], "{size:?}");
                // The close button and the rail fit in the row, as the web's close cell.
                assert!(close[index] + px(RAIL) <= row, "{size:?}");
                rows.push(row);
            }
            assert_eq!(rows[2], WorkspaceTabs::height(&a));
            assert!(rows.windows(2).all(|pair| pair[0] <= pair[1]), "{rows:?}");
        })
        .unwrap();
    }
}
