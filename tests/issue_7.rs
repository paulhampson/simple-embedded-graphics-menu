//! Back goes up exactly one level
//!
//! Which item is highlighted after Back is not checked: `find` moves to the item it needs from
//! wherever the highlight is.

mod common;

use common::{menu, render, Screen, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const L1: u32 = 100;
const L2: u32 = 200;
const L2_OTHER: u32 = 250;
const L3: u32 = 300;

const CHECKBOX: u32 = 1;
const BACK: u32 = 2;

/// Submenu holding an unchecked checkbox, any actions and submenus, and Back. The IDs of the
/// checkbox and Back are the submenu's own ID plus `CHECKBOX` or `BACK`.
fn submenu(
    label: &'static str,
    id: u32,
    actions: usize,
    submenus: impl IntoIterator<Item = TestMenu>,
) -> TestMenu {
    let mut m = menu(label, id);
    m.add_checkbox("check", id + CHECKBOX, false);
    for _ in 0..actions {
        m.add_action("action", id);
    }
    for submenu in submenus {
        m.add_submenu(submenu);
    }
    m.add_back("Back", id + BACK);
    m
}

/// Root > L1 > (L2 > L3, L2 other). The menus differ in length, and in where their submenu is.
fn three_levels() -> TestMenu {
    let l3 = submenu("Level 3", L3, 0, []);
    let l2 = submenu("Level 2", L2, 2, [l3]);
    let l2_other = submenu("Level 2 other", L2_OTHER, 0, []);
    let l1 = submenu("Level 1", L1, 0, [l2, l2_other]);
    let mut m = menu("Root", 0);
    m.add_action("action", 0);
    m.add_action("action", 0);
    m.add_submenu(l1);
    m
}

/// Press the highlighted checkbox, then move down `moves` items to a submenu and open it. Returns
/// the screen just before it was opened.
#[track_caller]
fn check_and_open(m: &mut TestMenu, menu_id: u32, moves: usize, id: u32) -> Screen {
    press_checkbox(m, menu_id, true);
    move_down_and_open(m, moves, id)
}

#[track_caller]
fn press_checkbox(m: &mut TestMenu, menu_id: u32, state: bool) {
    assert_eq!(
        m.select_item(),
        Some(SelectedData::Checkbox {
            id: menu_id + CHECKBOX,
            state
        })
    );
}

#[track_caller]
fn move_down_and_open(m: &mut TestMenu, moves: usize, id: u32) -> Screen {
    for _ in 0..moves {
        m.navigate_down();
    }
    let screen = render(m);
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id }));
    screen
}

/// Move down `moves` items to Back and press it
#[track_caller]
fn go_back(m: &mut TestMenu, menu_id: u32, moves: usize) {
    for _ in 0..moves {
        m.navigate_down();
    }
    assert_eq!(
        m.select_item(),
        Some(SelectedData::Back { id: menu_id + BACK })
    );
}

/// Move down until the display matches a screen seen earlier, so the same menu is open with the
/// same item highlighted. Then check that Down wraps after the right number of items.
#[track_caller]
fn find(m: &mut TestMenu, screen: &Screen, item_count: usize) {
    let first = render(m);
    let mut moves = 0;
    while render(m) != *screen {
        assert!(
            moves < item_count,
            "expected this screen, with any item highlighted:\n{}\nfirst screen seen:\n{}",
            screen.dump(),
            first.dump()
        );
        m.navigate_down();
        moves += 1;
    }
    for _ in 0..item_count {
        m.navigate_down();
    }
    assert!(
        render(m) == *screen,
        "Down does not wrap after {item_count} items:\n{}",
        render(m).dump()
    );
}

#[test]
fn back_from_the_second_level_returns_to_the_first() {
    let mut m = three_levels();
    let root = move_down_and_open(&mut m, 2, L1);
    let l1 = check_and_open(&mut m, L1, 1, L2);

    go_back(&mut m, L2, 4);
    find(&mut m, &l1, 4);

    // The first level is also what is selected from
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: L2 }));
    go_back(&mut m, L2, 4);
    find(&mut m, &l1, 4);
    go_back(&mut m, L1, 2);
    find(&mut m, &root, 3);
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: L1 }));
}

#[test]
fn back_from_the_third_level_goes_up_one_level_at_a_time() {
    let mut m = three_levels();
    let root = move_down_and_open(&mut m, 2, L1);
    let l1 = check_and_open(&mut m, L1, 1, L2);
    let l2 = check_and_open(&mut m, L2, 3, L3);

    go_back(&mut m, L3, 1);
    find(&mut m, &l2, 5);
    go_back(&mut m, L2, 1);
    find(&mut m, &l1, 4);
    go_back(&mut m, L1, 2);
    find(&mut m, &root, 3);
}

#[test]
fn another_submenu_can_be_opened_after_back() {
    let mut m = three_levels();
    move_down_and_open(&mut m, 2, L1);
    let l1 = check_and_open(&mut m, L1, 1, L2);

    go_back(&mut m, L2, 4);
    find(&mut m, &l1, 4);
    move_down_and_open(&mut m, 1, L2_OTHER);
    press_checkbox(&mut m, L2_OTHER, true);
    go_back(&mut m, L2_OTHER, 1);
    find(&mut m, &l1, 4);
}

#[test]
fn values_are_kept_at_every_level() {
    let mut m = three_levels();
    let root = move_down_and_open(&mut m, 2, L1);
    let l1 = check_and_open(&mut m, L1, 1, L2);
    let l2 = check_and_open(&mut m, L2, 3, L3);
    press_checkbox(&mut m, L3, true);

    go_back(&mut m, L3, 1);
    find(&mut m, &l2, 5);
    go_back(&mut m, L2, 1);
    find(&mut m, &l1, 4);
    go_back(&mut m, L1, 2);
    find(&mut m, &root, 3);

    // Each checkbox is still checked, so pressing it clears it
    move_down_and_open(&mut m, 0, L1);
    press_checkbox(&mut m, L1, false);
    move_down_and_open(&mut m, 1, L2);
    press_checkbox(&mut m, L2, false);
    move_down_and_open(&mut m, 3, L3);
    press_checkbox(&mut m, L3, false);
}

#[test]
fn back_in_the_root_stays_in_the_root() {
    let mut m = menu("Root", 0);
    m.add_submenu(submenu("Level 1", L1, 0, []));
    m.add_back("Back", BACK);
    m.navigate_down();
    let root = render(&m);

    for _ in 0..2 {
        assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
        find(&mut m, &root, 2);
    }
    m.navigate_down();
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: L1 }));
    go_back(&mut m, L1, 1);
    find(&mut m, &root, 2);
}
