use crate::{
    Appearance, ControlSize, IconName, TypeRole as _,
    base::{Button, ButtonVariant, Checkbox, CheckboxState, IconButton, Input, InputSize, InputVariant},
    specs::key_value_table as spec,
};
use gpui_kit::component::{input::InputState, tooltip::Tooltip};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, relative,
};
use std::{collections::HashMap, rc::Rc};

/// Row height relative to Density: `Sm` is exactly one table row.
pub use spec::Size as KeyValueTableSize;

/// One named value in a [`KeyValueTable`], such as a header or a query parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyValueRow {
    pub id: SharedString,
    pub name: SharedString,
    pub value: SharedString,
    /// Whether the row takes part. A disabled row is muted.
    pub enabled: bool,
    /// A short note after the value, such as where the row came from.
    pub badge: Option<SharedString>,
}

impl KeyValueRow {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self { id: id.into(), name: name.into(), value: value.into(), enabled: true, badge: None }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

type RowsChange = Rc<dyn Fn(&Vec<KeyValueRow>, &mut Window, &mut App)>;

/// Named values in two aligned one-line columns, like Web `KeyValueTable`.
///
/// Read-only, each row is its name and value. Editable, the application hands
/// over each row's name and value input state with [`KeyValueTable::inputs`],
/// and the table draws them as Input's quiet `Filled` form at the row's field
/// size, as the web does; [`KeyValueTable::fields`] still takes fields the
/// application builds itself. The table adds a remove button per row and an add
/// row; toggles, removals and additions are reported as the next rows through
/// [`KeyValueTable::on_rows_change`].
#[derive(IntoElement)]
pub struct KeyValueTable {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    rows: Vec<KeyValueRow>,
    fields: HashMap<SharedString, (AnyElement, AnyElement)>,
    inputs: HashMap<SharedString, (Entity<InputState>, Entity<InputState>)>,
    editable: bool,
    toggleable: bool,
    disabled: bool,
    name_label: SharedString,
    value_label: SharedString,
    add_label: SharedString,
    empty_label: SharedString,
    header_hidden: Option<bool>,
    mono: bool,
    mono_keys: bool,
    muted_keys: bool,
    size: Option<KeyValueTableSize>,
    on_rows_change: Option<RowsChange>,
}

impl KeyValueTable {
    pub fn new(appearance: &Appearance, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            rows: Vec::new(),
            fields: HashMap::new(),
            inputs: HashMap::new(),
            editable: false,
            toggleable: false,
            disabled: false,
            name_label: "Name".into(),
            value_label: "Value".into(),
            add_label: "Add row".into(),
            empty_label: "No entries".into(),
            header_hidden: None,
            mono: false,
            mono_keys: false,
            muted_keys: true,
            size: None,
            on_rows_change: None,
        }
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = KeyValueRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    pub fn row(mut self, row: KeyValueRow) -> Self {
        self.rows.push(row);
        self
    }

    /// The application's name and value fields for one row, shown when `editable`.
    pub fn fields(mut self, id: impl Into<SharedString>, name: impl IntoElement, value: impl IntoElement) -> Self {
        self.fields.insert(id.into(), (name.into_any_element(), value.into_any_element()));
        self
    }

    /// The name and value input state for one row, shown when `editable` as
    /// Input's quiet `Filled` fields, so the cells blend into the row. The
    /// table sizes them one control step under the row and applies `mono`,
    /// `mono_keys` and `disabled`.
    pub fn inputs(
        mut self,
        id: impl Into<SharedString>,
        name: &Entity<InputState>,
        value: &Entity<InputState>,
    ) -> Self {
        self.inputs.insert(id.into(), (name.clone(), value.clone()));
        self
    }

    /// Adds a remove button per row and an add row after them.
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Adds an enable mark before each row.
    pub fn toggleable(mut self, toggleable: bool) -> Self {
        self.toggleable = toggleable;
        self
    }

    /// Disables the whole table, as the web's `disabled`: the enable marks,
    /// remove and add stop reporting changes and dim, and the copy mutes.
    /// Fields passed through [`KeyValueTable::fields`] are the application's
    /// to disable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn name_label(mut self, label: impl Into<SharedString>) -> Self {
        self.name_label = label.into();
        self
    }

    pub fn value_label(mut self, label: impl Into<SharedString>) -> Self {
        self.value_label = label.into();
        self
    }

    pub fn add_label(mut self, label: impl Into<SharedString>) -> Self {
        self.add_label = label.into();
        self
    }

    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// Leaves out the column headings. Defaults to hidden when read-only, where
    /// the table's label or section names it, and shown when editable, so each
    /// column of fields keeps a visible label.
    pub fn header_hidden(mut self, hidden: bool) -> Self {
        self.header_hidden = Some(hidden);
        self
    }

    /// The caller's choice, else hidden when read-only and shown when editable.
    fn heading_hidden(&self) -> bool {
        self.header_hidden.unwrap_or(!self.editable)
    }

    /// Sets the value column in the Code role, for an inspector of headers,
    /// parameters or variables.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Sets the key column in the Code role as well.
    pub fn mono_keys(mut self, mono: bool) -> Self {
        self.mono_keys = mono;
        self
    }

    /// Mutes the read-only key column, so the values lead, as an inspector reads
    /// them. On by default; `false` writes the keys in the row's ink.
    pub fn muted_keys(mut self, muted: bool) -> Self {
        self.muted_keys = muted;
        self
    }

    /// Row height relative to Density. Defaults to `Xs` (row-xs) when read-only,
    /// a dense inspector list, and to `Sm` (one table row) when editable.
    pub fn size(mut self, size: KeyValueTableSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Called with the next rows after a toggle, removal or addition.
    pub fn on_rows_change(mut self, change: impl Fn(&Vec<KeyValueRow>, &mut Window, &mut App) + 'static) -> Self {
        self.on_rows_change = Some(Rc::new(change));
        self
    }
}

/// The first `row-<n>` id not yet taken, as Web `appendKeyValueRow` picks it.
fn next_row_id(rows: &[KeyValueRow]) -> SharedString {
    let mut n = rows.len() + 1;
    while rows.iter().any(|row| row.id.as_ref() == format!("row-{n}")) {
        n += 1;
    }
    format!("row-{n}").into()
}

impl RenderOnce for KeyValueTable {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let a = &self.appearance;
        let s = a.spatial();
        let p = a.palette();
        let size = self.size.unwrap_or(if self.editable { KeyValueTableSize::Sm } else { KeyValueTableSize::Xs });
        let props = spec::Props {
            size,
            mono: if self.mono { spec::Mono::True } else { spec::Mono::False },
            mono_keys: if self.mono_keys { spec::MonoKeys::True } else { spec::MonoKeys::False },
            muted_keys: if self.muted_keys { spec::MutedKeys::True } else { spec::MutedKeys::False },
        };
        let slots = spec::resolve(props);
        // A field sits on the next control step under its row's own height, the
        // largest that stays under it at every Density, as the web's KEY_VALUE_FIELD_SIZES:
        // row-xs holds an xs field, a table row md, control-xl lg, and control-2xl and row-lg xl.
        let field_size = match size {
            KeyValueTableSize::Xs => InputSize::Xs,
            KeyValueTableSize::Sm => InputSize::Md,
            KeyValueTableSize::Md => InputSize::Lg,
            KeyValueTableSize::Lg | KeyValueTableSize::Xl => InputSize::Xl,
        };
        // The headings keep the caption role whatever role the columns take.
        let heading = spec::resolve(spec::Props { mono: spec::Mono::False, mono_keys: spec::MonoKeys::False, ..props });
        let rows = Rc::new(self.rows.clone());
        // A disabled table reports nothing; its controls draw their own disabled look.
        let on_rows_change = if self.disabled { None } else { self.on_rows_change.clone() };
        let key = |part: String| ElementId::from((self.id.clone(), SharedString::from(part)));
        let side = || div().w(s.icon_size_md()).flex_none().flex().items_center().justify_center();
        let name_cell = |slots: &spec::Slots| slots.name.apply(div(), a).w(relative(0.36)).flex_none().overflow_hidden();
        let value_cell = |slots: &spec::Slots| slots.value.apply(div(), a).items_center().gap(s.gap_sm()).overflow_hidden();

        let mut root = slots.root.apply(div(), a);
        if self.disabled {
            root = root.text_color(p.muted.gpui());
        }
        let header_hidden = self.heading_hidden();
        if !header_hidden {
            let mut header = slots.header.apply(div(), a).id(key("header".into())).test_support().role(Role::Row);
            if self.toggleable {
                header = header.child(side().id(key("enabled-heading".into())).test_support().role(Role::ColumnHeader).aria_label("Enabled"));
            }
            header = header
                .child(name_cell(&heading).child(div().truncate().child(self.name_label.clone())))
                .child(value_cell(&heading).child(div().min_w_0().truncate().child(self.value_label.clone())));
            if self.editable {
                header = header.child(side());
            }
            root = root.child(header);
        }

        let ruled = |index: usize| index > 0 || !header_hidden;
        for (index, row) in self.rows.iter().enumerate() {
            let named: SharedString = if row.name.trim().is_empty() {
                format!("row {}", index + 1).into()
            } else {
                row.name.clone()
            };
            let mut el = slots.row.apply(div(), a).id(key(format!("row-{}", row.id))).test_support().role(Role::Row);
            if ruled(index) {
                el = el.border_t_1().border_color(p.border.gpui());
            }
            if !row.enabled {
                el = el.text_color(p.muted.gpui());
            }
            if self.toggleable {
                let state = if row.enabled { CheckboxState::Checked } else { CheckboxState::Unchecked };
                // The mark at icon-size-md, as the web's; the cell fills the row's height
                // and is the mark's target, so the row keeps its own height.
                let mut check = Checkbox::new(a, key(format!("enable-{}", row.id)), format!("Enable {named}"), state)
                    .label_hidden(true)
                    .cell(true)
                    .disabled(self.disabled);
                if let Some(change) = on_rows_change.clone() {
                    let (rows, id) = (rows.clone(), row.id.clone());
                    check = check.on_change(move |state, window, cx| {
                        let next = rows
                            .iter()
                            .map(|r| if r.id == id { r.clone().enabled(*state == CheckboxState::Checked) } else { r.clone() })
                            .collect();
                        change(&next, window, cx);
                    });
                }
                el = el.child(side().self_stretch().id(key(format!("enable-cell-{}", row.id))).test_support().aria_label(format!("Enable {named}")).child(check));
            }
            let field = if !self.editable {
                None
            } else if let Some((name, value)) = self.inputs.remove(&row.id) {
                // The Spec's cell field: the table's divider edge over the raised surface at
                // rest, the subtle control edge under the pointer, the focus ring on focus.
                let mut input = |part: &str, state: &Entity<InputState>, heading: &SharedString, mono: bool| {
                    let hover = window.use_keyed_state(key(format!("{part}-hover-{}", row.id)), cx, |_, _| false);
                    let hovered = *hover.read(cx) && !self.disabled;
                    div()
                        .id(key(format!("{part}-cell-{}", row.id)))
                        .w_full()
                        .min_w_0()
                        .on_hover(move |over, _, cx| {
                            hover.update(cx, |hovered, cx| {
                                *hovered = *over;
                                cx.notify();
                            })
                        })
                        .child(
                            Input::new(a, key(format!("{part}-field-{}", row.id)), state, format!("{heading}, {named}"))
                                .variant(InputVariant::Filled)
                                .size(field_size)
                                .mono(mono)
                                .disabled(self.disabled)
                                .cell(slots.field, hovered),
                        )
                        .into_any_element()
                };
                let name = input("name", &name, &self.name_label, self.mono_keys);
                let value = input("value", &value, &self.value_label, self.mono);
                Some((name, value))
            } else {
                self.fields.remove(&row.id)
            };
            let has_field = field.is_some();
            let (name, value) = match field {
                Some((name, value)) => (name, value),
                // A truncated name or value shows whole in its tooltip, as the web's title.
                None => (
                    // The Spec mutes the key while `muted_keys`; otherwise it takes the row's ink.
                    slots
                        .name_text
                        .apply(div(), a)
                        .id(key(format!("name-{}", row.id)))
                        .truncate()
                        .child(row.name.clone())
                        .when(!row.name.is_empty(), |el| {
                            let tip = row.name.clone();
                            el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                        })
                        .into_any_element(),
                    div()
                        .id(key(format!("value-{}", row.id)))
                        .min_w_0()
                        .truncate()
                        .child(row.value.clone())
                        .when(!row.value.is_empty(), |el| {
                            let tip = row.value.clone();
                            el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                        })
                        .into_any_element(),
                ),
            };
            // A field fills the cell; read-only text keeps its badge right after it, as on the web.
            let value_box = if has_field { div().flex_1().min_w_0() } else { div().min_w_0().overflow_hidden() };
            let mut value_el = value_cell(&slots).child(value_box.child(value));
            if let Some(badge) = &row.badge {
                value_el = value_el.child(
                    div()
                        .flex_none()
                        .px(s.gap_sm())
                        .rounded(gpui_kit::px(2.))
                        .bg(p.sunken.gpui())
                        .text_color(p.muted.gpui())
                        .type_role(a, crate::TextRole::Caption)
                        .child(badge.clone()),
                );
            }
            el = el.child(name_cell(&slots).child(name)).child(value_el);
            if self.editable {
                let mut remove = IconButton::new(a, key(format!("remove-{}", row.id)), format!("Remove {named}"), IconName::X)
                    .size(ControlSize::Sm)
                    .disabled(self.disabled);
                if let Some(change) = on_rows_change.clone() {
                    let (rows, id) = (rows.clone(), row.id.clone());
                    remove = remove.on_click(move |_, window, cx| {
                        let next = rows.iter().filter(|r| r.id != id).cloned().collect();
                        change(&next, window, cx);
                    });
                }
                el = el.child(side().child(remove));
            }
            root = root.child(el);
        }

        if self.rows.is_empty() && !self.editable {
            let mut empty = slots.row.apply(div(), a).id(key("empty".into())).test_support().role(Role::Row);
            if ruled(0) {
                empty = empty.border_t_1().border_color(p.border.gpui());
            }
            root = root.child(empty.text_color(p.muted.gpui()).type_role(a, crate::TextRole::Caption).child(self.empty_label.clone()));
        }
        if self.editable {
            let mut add = Button::new(a, key("add".into()), self.add_label.clone())
                .variant(ButtonVariant::Ghost)
                .icon(IconName::Plus)
                .size(ControlSize::Sm)
                .disabled(self.disabled);
            if let Some(change) = on_rows_change.clone() {
                let rows = rows.clone();
                add = add.on_click(move |_, window, cx| {
                    let mut next = (*rows).clone();
                    next.push(KeyValueRow::new(next_row_id(&next), "", ""));
                    change(&next, window, cx);
                });
            }
            let mut add_row = slots.row.apply(div(), a).id(key("add-row".into())).test_support().role(Role::Row);
            if ruled(self.rows.len()) {
                add_row = add_row.border_t_1().border_color(p.border.gpui());
            }
            root = root.child(add_row.child(add));
        }
        root.id(self.id.clone()).test_support().role(Role::Table).aria_label(self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::KeyValueTable;
    use crate::{Appearance, Scheme};
    use gpui_kit::{HeadlessAppContext, platform};

    /// A read-only table, named by its label or section, leaves out its
    /// Name and Value heading; an editable one keeps it over its fields.
    /// The caller's choice wins either way.
    #[test]
    fn a_read_only_table_leaves_out_its_heading_and_an_editable_one_keeps_it() {
        let text = platform::current_platform(true).text_system();
        let mut app = HeadlessAppContext::with_asset_source(text, std::sync::Arc::new(crate::Assets));
        app.update(|cx| {
            let a = Appearance::initialize(cx, Scheme::Dark);
            let table = || KeyValueTable::new(&a, "headers", "Response headers");
            assert!(table().heading_hidden());
            assert!(!table().editable(true).heading_hidden());
            assert!(!table().header_hidden(false).heading_hidden());
            assert!(table().editable(true).header_hidden(true).heading_hidden());
        });
    }
}
