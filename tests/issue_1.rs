//! Issue 1: `navigate_up` must look for section headings in the open menu, not the root menu

mod common;

use common::menu;
use simple_embedded_graphics_menu::items::SelectedData;

const A: SelectedData<u32> = SelectedData::Action { id: 1 };
const B: SelectedData<u32> = SelectedData::Action { id: 2 };
const C: SelectedData<u32> = SelectedData::Action { id: 3 };

#[test]
fn up_skips_a_single_section_inside_a_submenu() {
    let mut sub = menu("Sub", 10);
    sub.add_action("a", 1);
    sub.add_section("section", 9);
    sub.add_action("b", 2);
    let mut m = menu("Root", 0);
    m.add_submenu(sub);

    m.select_item();
    for expected in [B, A] {
        m.navigate_up();
        assert_eq!(m.select_item(), Some(expected));
    }
}

#[test]
fn up_in_a_submenu_ignores_sections_in_the_root_menu() {
    let mut sub = menu("Sub", 10);
    sub.add_action("a", 1);
    sub.add_action("b", 2);
    sub.add_action("c", 3);
    let mut m = menu("Root", 0);
    m.add_submenu(sub);
    m.add_section("section", 9); // same position as "b" in the submenu
    m.add_action("root action", 8);

    m.select_item();
    for expected in [C, B, A] {
        m.navigate_up();
        assert_eq!(m.select_item(), Some(expected));
    }
}
