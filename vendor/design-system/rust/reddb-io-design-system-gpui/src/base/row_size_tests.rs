//! Table rows, menu rows and a navigation's names at every size, on the heights the web's classes
//! give (`kits/base/test/table.test.ts`, `navigation-menu.test.ts`).

use super::menu::menu_row;
use super::status_size_tests::{headless, window};
use super::*;
use crate::{Appearance, Density, MotionLevel};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
    test::TestWindowExt as _,
};

const TABLES: [TableSize; 5] = [TableSize::Xs, TableSize::Sm, TableSize::Md, TableSize::Lg, TableSize::Xl];
const MENUS: [DropdownMenuSize; 5] = [
    DropdownMenuSize::Xs,
    DropdownMenuSize::Sm,
    DropdownMenuSize::Md,
    DropdownMenuSize::Lg,
    DropdownMenuSize::Xl,
];
const NAMES: [NavigationMenuSize; 5] = [
    NavigationMenuSize::Xs,
    NavigationMenuSize::Sm,
    NavigationMenuSize::Md,
    NavigationMenuSize::Lg,
    NavigationMenuSize::Xl,
];

fn cell(name: String) -> super::parts::Block {
    let name = SharedString::from(name);
    div().id(name.clone()).test_support().role(Role::Group).aria_label(name).flex_none().w(px(220.))
}

struct Sheet(Appearance);

impl Render for Sheet {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let a = &self.0;
        let tables = TABLES.into_iter().enumerate().map(|(i, size)| {
            let table = Table::new(a, ["Node", "Region"], vec![vec!["db-01".into(), "Europe".into()]]).size(size);
            cell(format!("table-{i}")).child(table)
        });
        let menus = MENUS.into_iter().enumerate().map(|(i, size)| {
            cell(format!("menu-{i}")).child(menu_row(a, size, &MenuAction::new("Rename", |_, _| {}), false))
        });
        let names = NAMES.into_iter().enumerate().map(|(i, size)| {
            let id = SharedString::from(format!("site-{i}"));
            cell(format!("nav-{i}"))
                .child(NavigationMenu::new(a, id, "Site", [NavigationMenuLink::new("home", "Home", "/")]).size(size))
        });
        div().flex().flex_wrap().items_start().children(tables).children(menus).children(names)
    }
}

#[test]
fn a_table_and_a_menu_stand_on_their_row_heights_at_every_density() {
    let mut app = headless();
    for density in Density::ALL {
        let (handle, a) = window(&mut app, Sheet, density, MotionLevel::Calm);
        let s = a.spatial();
        let rows = [s.row_xs(), s.row_sm(), s.table_row(), s.control_height_2xl(), s.row_lg()];
        let controls =
            [s.control_height_xs(), s.control_height_sm(), s.control_height_md(), s.control_height_lg(), s.control_height_xl()];
        app.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            for (i, (row, control)) in rows.into_iter().zip(controls).enumerate() {
                let tall = |name: &str| window.find(SharedString::from(format!("{name}-{i}"))).bounds().size.height;
                assert_eq!(tall("table"), row * 2., "{density:?}: the table's heading and its row, step {i}");
                assert_eq!(tall("menu"), control, "{density:?}: a menu's row, step {i}");
                assert_eq!(tall("nav"), control, "{density:?}: a navigation's name, step {i}");
            }
        })
        .unwrap();
    }
}
