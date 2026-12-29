//! Moving the highlight, and opening and leaving submenus

mod common;

use common::{menu, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const A: SelectedData<u32> = SelectedData::Action { id: 1 };
const B: SelectedData<u32> = SelectedData::Action { id: 2 };
const C: SelectedData<u32> = SelectedData::Action { id: 3 };

fn three_actions() -> TestMenu {
    let mut m = menu("Root", 0);
    m.add_action("a", 1);
    m.add_action("b", 2);
    m.add_action("c", 3);
    m
}

#[test]
fn first_item_is_selected_at_start() {
    assert_eq!(three_actions().select_item(), Some(A));
}

#[test]
fn down_visits_each_item_then_wraps_to_the_first() {
    let mut m = three_actions();
    for expected in [B, C, A] {
        m.navigate_down();
        assert_eq!(m.select_item(), Some(expected));
    }
}

#[test]
fn up_wraps_to_the_last_item_then_visits_each_in_reverse() {
    let mut m = three_actions();
    for expected in [C, B, A] {
        m.navigate_up();
        assert_eq!(m.select_item(), Some(expected));
    }
}

#[test]
fn only_item_stays_selected() {
    let mut m = menu("Root", 0);
    m.add_action("a", 1);
    m.navigate_down();
    assert_eq!(m.select_item(), Some(A));
    m.navigate_up();
    assert_eq!(m.select_item(), Some(A));
}

#[test]
fn single_section_between_items_is_skipped_in_both_directions() {
    let mut m = menu("Root", 0);
    m.add_action("a", 1);
    m.add_section("section", 9);
    m.add_action("b", 2);

    m.navigate_down();
    assert_eq!(m.select_item(), Some(B));
    m.navigate_up();
    assert_eq!(m.select_item(), Some(A));
}

#[test]
fn down_skips_a_single_section_inside_a_submenu() {
    let mut sub = menu("Sub", 10);
    sub.add_action("a", 1);
    sub.add_section("section", 9);
    sub.add_action("b", 2);
    let mut m = menu("Root", 0);
    m.add_submenu(sub);

    m.select_item();
    m.navigate_down();
    assert_eq!(m.select_item(), Some(B));
}

#[test]
fn selecting_in_an_empty_menu_returns_nothing() {
    assert_eq!(menu("Root", 0).select_item(), None);
}

#[test]
fn submenu_opens_at_its_first_item_and_wraps_on_its_own_length() {
    let mut sub = menu("Sub", 10);
    sub.add_action("a", 1);
    sub.add_action("b", 2);
    let mut m = menu("Root", 0);
    m.add_action("root 1", 20);
    m.add_action("root 2", 21);
    m.add_submenu(sub);

    m.navigate_up();
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: 10 }));
    assert_eq!(m.select_item(), Some(A));
    m.navigate_down();
    assert_eq!(m.select_item(), Some(B));
    m.navigate_down();
    assert_eq!(m.select_item(), Some(A));
}

#[test]
fn back_from_a_first_level_submenu_returns_to_the_root() {
    let mut sub = menu("Sub", 10);
    sub.add_back("Back", 11);
    let mut m = menu("Root", 0);
    m.add_submenu(sub);

    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: 10 }));
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: 11 }));
    // The submenu is the only item in the root, so selecting it again shows that we are there
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: 10 }));
}

#[test]
fn nested_submenus_can_be_opened() {
    let mut inner = menu("Inner", 20);
    inner.add_action("a", 1);
    let mut outer = menu("Outer", 10);
    outer.add_submenu(inner);
    let mut m = menu("Root", 0);
    m.add_submenu(outer);

    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: 10 }));
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: 20 }));
    assert_eq!(m.select_item(), Some(A));
}
