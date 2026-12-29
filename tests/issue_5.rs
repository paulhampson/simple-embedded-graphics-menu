//! Back returns to the parent menu with the submenu that was just open highlighted

mod common;

use common::{assert_screen, menu, Row, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const BACK: u32 = 1;
const SECTION: u32 = 2;
const L1: u32 = 10;
const L2: u32 = 20;
const L3: u32 = 30;
const OTHER: u32 = 40;

/// Submenu holding `actions` actions, numbered from its own ID plus one, then Back
fn submenu(label: &'static str, id: u32, actions: u32) -> TestMenu {
    let mut m = menu(label, id);
    add_actions(&mut m, id, actions);
    m.add_back("Back", BACK);
    m
}

fn add_actions(m: &mut TestMenu, menu_id: u32, count: u32) {
    for id in menu_id + 1..=menu_id + count {
        m.add_action("action", id);
    }
}

fn move_down(m: &mut TestMenu, moves: u32) {
    for _ in 0..moves {
        m.navigate_down();
    }
}

#[track_caller]
fn assert_opens(m: &mut TestMenu, id: u32) {
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id }));
}

/// Move down `moves` items to Back and press it
#[track_caller]
fn go_back(m: &mut TestMenu, moves: u32) {
    move_down(m, moves);
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
}

#[test]
fn back_highlights_the_submenu_that_was_open() {
    let mut m = menu("Root", 0);
    m.add_action("first", 100);
    m.add_submenu(submenu("Level 1", L1, 2));
    m.add_action("last", 101);
    let rows = [
        Row::Arrow("first"),
        Row::Arrow("Level 1"),
        Row::Arrow("last"),
    ];

    move_down(&mut m, 1);
    // Select straight after Back opens the same submenu, at its first item
    for _ in 0..2 {
        assert_opens(&mut m, L1);
        go_back(&mut m, 2);
        assert_screen(&m, "Root", &rows, Some(1));
    }
}

#[test]
fn back_restores_the_position_at_every_level() {
    // The submenu to open is at a different position in each menu
    let mut l2 = menu("Level 2", L2);
    add_actions(&mut l2, L2, 3);
    l2.add_submenu(submenu("Level 3", L3, 0));
    l2.add_back("Back", BACK);
    let mut l1 = menu("Level 1", L1);
    l1.add_action("action", L1 + 1);
    l1.add_submenu(l2);
    l1.add_back("Back", BACK);
    let mut m = menu("Root", 0);
    add_actions(&mut m, 100, 2);
    m.add_submenu(l1);

    move_down(&mut m, 2);
    assert_opens(&mut m, L1);
    move_down(&mut m, 1);
    assert_opens(&mut m, L2);
    move_down(&mut m, 3);
    assert_opens(&mut m, L3);

    go_back(&mut m, 0);
    let rows = [
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("Level 3"),
        Row::Arrow("Back"),
    ];
    assert_screen(&m, "Level 2", &rows, Some(3));

    go_back(&mut m, 1);
    let rows = [
        Row::Arrow("action"),
        Row::Arrow("Level 2"),
        Row::Arrow("Back"),
    ];
    assert_screen(&m, "Level 1", &rows, Some(1));

    // Opening another level again does not disturb the levels above it
    assert_opens(&mut m, L2);
    go_back(&mut m, 4);
    assert_screen(&m, "Level 1", &rows, Some(1));

    go_back(&mut m, 1);
    let rows = [
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("Level 1"),
    ];
    assert_screen(&m, "Root", &rows, Some(2));
    assert_opens(&mut m, L1);
}

#[test]
fn back_highlights_a_submenu_that_follows_headings() {
    let mut m = menu("Root", 0);
    m.add_section("One", SECTION);
    m.add_submenu(submenu("Level 1", L1, 0));
    m.add_section("Two", SECTION);
    m.add_submenu(submenu("Other", OTHER, 1));

    move_down(&mut m, 1);
    assert_opens(&mut m, L1);
    go_back(&mut m, 0);
    let rows = [
        Row::Section("One"),
        Row::Arrow("Level 1"),
        Row::Section("Two"),
        Row::Arrow("Other"),
    ];
    assert_screen(&m, "Root", &rows, Some(1));
    assert_opens(&mut m, L1);
    go_back(&mut m, 0);

    move_down(&mut m, 1);
    assert_opens(&mut m, OTHER);
    go_back(&mut m, 1);
    assert_screen(&m, "Root", &rows, Some(3));
    assert_opens(&mut m, OTHER);
}

#[test]
fn up_and_down_continue_from_the_restored_position_and_wrap() {
    let mut m = menu("Root", 0);
    m.add_action("first", 100);
    m.add_action("before", 101);
    // Longer than the root, so wrapping on the wrong length would show
    m.add_submenu(submenu("Level 1", L1, 5));
    m.add_action("last", 102);
    let action = |id| Some(SelectedData::Action { id });

    move_down(&mut m, 2);
    assert_opens(&mut m, L1);
    go_back(&mut m, 5);
    m.navigate_down();
    assert_eq!(m.select_item(), action(102));
    m.navigate_down();
    assert_eq!(m.select_item(), action(100));

    move_down(&mut m, 2);
    assert_opens(&mut m, L1);
    go_back(&mut m, 5);
    m.navigate_up();
    assert_eq!(m.select_item(), action(101));
    m.navigate_up();
    assert_eq!(m.select_item(), action(100));
    m.navigate_up();
    assert_eq!(m.select_item(), action(102));
}

#[test]
fn the_restored_item_is_visible_in_a_menu_longer_than_the_display() {
    let mut m = menu("Root", 0);
    add_actions(&mut m, 100, 7);
    m.add_submenu(submenu("Level 1", L1, 0));
    add_actions(&mut m, 200, 6);
    m.add_submenu(submenu("Other", OTHER, 0));

    move_down(&mut m, 7);
    assert_opens(&mut m, L1);
    go_back(&mut m, 0);
    let rows = [
        Row::Arrow("action"),
        Row::Arrow("Level 1"),
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("action"),
    ];
    assert_screen(&m, "Root", &rows, Some(1));

    // The last item
    move_down(&mut m, 7);
    assert_opens(&mut m, OTHER);
    go_back(&mut m, 0);
    let rows = [
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("Other"),
    ];
    assert_screen(&m, "Root", &rows, Some(4));
}

/// There is no submenu to return from, so the first item is highlighted
#[test]
fn back_in_the_root_highlights_the_first_item() {
    let mut m = menu("Root", 0);
    m.add_action("first", 100);
    m.add_submenu(submenu("Level 1", L1, 0));
    m.add_back("Back", BACK);
    let rows = [
        Row::Arrow("first"),
        Row::Arrow("Level 1"),
        Row::Arrow("Back"),
    ];

    go_back(&mut m, 2);
    assert_screen(&m, "Root", &rows, Some(0));

    // Also after a submenu has been opened and left
    move_down(&mut m, 1);
    assert_opens(&mut m, L1);
    go_back(&mut m, 0);
    assert_screen(&m, "Root", &rows, Some(1));
    go_back(&mut m, 1);
    assert_screen(&m, "Root", &rows, Some(0));
}
