//! Values changed in a submenu are kept after leaving it and opening it again
//!
//! Submenus are found with `open`, so these tests do not depend on which menu Back leads to, or on
//! which item is highlighted after it.

mod common;

use common::{assert_screen, menu, Row, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const OUTER: u32 = 10;
const INNER: u32 = 20;
const OTHER: u32 = 30;
const CHECKBOX: u32 = 1;
const SELECTOR: u32 = 2;
const BACK: u32 = 3;
const FILLER: u32 = 4;

const OPTIONS: &[&str] = &["x", "y", "z"];

/// Submenu holding an unchecked checkbox, a selector showing "x", and Back
fn values(label: &'static str, id: u32) -> TestMenu {
    let mut m = menu(label, id);
    m.add_checkbox("check", CHECKBOX, false);
    m.add_selector("select", SELECTOR, OPTIONS, None);
    m.add_back("Back", BACK);
    m
}

/// Menu holding an action, so that no submenu is the first item, then the given submenus
fn parent(label: &'static str, id: u32, submenus: impl IntoIterator<Item = TestMenu>) -> TestMenu {
    let mut m = menu(label, id);
    m.add_action("filler", FILLER);
    for submenu in submenus {
        m.add_submenu(submenu);
    }
    m
}

/// Press each item in turn until the submenu opens. Only use where the other items are actions, or
/// submenus that lead to it.
#[track_caller]
fn open(m: &mut TestMenu, id: u32) {
    for _ in 0..10 {
        if m.select_item() == Some(SelectedData::Submenu { id }) {
            return;
        }
        m.navigate_down();
    }
    panic!("submenu {id} not found");
}

/// From the first item of a `values` submenu: press the checkbox, the selector, then Back
#[track_caller]
fn change_values_and_go_back(m: &mut TestMenu, state: bool, option_id: usize) {
    assert_eq!(
        m.select_item(),
        Some(SelectedData::Checkbox {
            id: CHECKBOX,
            state
        })
    );
    m.navigate_down();
    assert_eq!(
        m.select_item(),
        Some(SelectedData::MultiOption {
            id: SELECTOR,
            option_id
        })
    );
    m.navigate_down();
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
}

#[test]
fn values_continue_from_where_they_were_left() {
    let mut m = parent("Root", 0, [values("Sub", OUTER)]);

    for (state, option_id) in [(true, 1), (false, 2), (true, 0)] {
        open(&mut m, OUTER);
        change_values_and_go_back(&mut m, state, option_id);
    }
}

#[test]
fn changed_values_are_drawn_when_the_submenu_is_opened_again() {
    let mut m = parent("Root", 0, [values("Sub", OUTER)]);

    open(&mut m, OUTER);
    change_values_and_go_back(&mut m, true, 1);
    open(&mut m, OUTER);

    assert_screen(
        &m,
        "Sub",
        &[
            Row::Value("check", "[X]"),
            Row::Value("select", "y"),
            Row::Arrow("Back"),
        ],
        Some(0),
    );
}

#[test]
fn nested_submenu_values_continue_from_where_they_were_left() {
    let outer = parent("Outer", OUTER, [values("Inner", INNER)]);
    let mut m = parent("Root", 0, [outer]);

    for (state, option_id) in [(true, 1), (false, 2), (true, 0)] {
        open(&mut m, INNER);
        change_values_and_go_back(&mut m, state, option_id);
    }
}

#[test]
fn a_change_affects_only_the_submenu_it_was_made_in() {
    let mut m = menu("Root", 0);
    m.add_submenu(values("First", OUTER));
    m.add_submenu(values("Second", OTHER));

    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: OUTER }));
    change_values_and_go_back(&mut m, true, 1);
    m.navigate_down();
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: OTHER }));
    change_values_and_go_back(&mut m, true, 1);
}

#[test]
fn adding_to_the_root_does_not_disturb_an_open_submenu() {
    let mut m = parent("Root", 0, [values("Sub", OUTER)]);

    open(&mut m, OUTER);
    m.add_action("added", FILLER);
    m.add_submenu(values("Added", OTHER));
    change_values_and_go_back(&mut m, true, 1);

    open(&mut m, OUTER);
    change_values_and_go_back(&mut m, false, 2);
}

fn add_an_action(m: &mut TestMenu, id: u32) {
    m.add_action("added", id);
}

fn add_a_submenu(m: &mut TestMenu, id: u32) {
    m.add_submenu(menu("added", id));
}

/// Add items to the root while a submenu is open. Down must still visit every item of the submenu
/// and wrap, then after Back do the same in the root.
#[track_caller]
fn check_wrapping_after_adding(submenu_actions: u32, added: u32, add: fn(&mut TestMenu, u32)) {
    let mut sub = menu("Sub", OUTER);
    for id in 100..100 + submenu_actions {
        sub.add_action("action", id);
    }
    sub.add_back("Back", BACK);
    let mut m = menu("Root", 0);
    m.add_submenu(sub);
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: OUTER }));

    for id in 200..200 + added {
        add(&mut m, id);
    }

    for id in 100..100 + submenu_actions {
        assert_eq!(m.select_item(), Some(SelectedData::Action { id }));
        m.navigate_down();
    }
    m.navigate_down(); // from Back, wraps to the first item
    assert_eq!(m.select_item(), Some(SelectedData::Action { id: 100 }));
    for _ in 0..submenu_actions {
        m.navigate_down();
    }
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));

    // The opened submenu is the first item of the root, and the added items follow it
    for _ in 0..added + 1 {
        m.navigate_down();
    }
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: OUTER }));
    for _ in 0..submenu_actions {
        m.navigate_down();
    }
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
    for _ in 0..added {
        m.navigate_down();
    }
    let last = 200 + added - 1;
    let selected = m.select_item();
    assert!(
        selected == Some(SelectedData::Action { id: last })
            || selected == Some(SelectedData::Submenu { id: last }),
        "expected the last added item, got {selected:?}"
    );
}

#[test]
fn adding_items_until_the_root_is_longer_keeps_the_open_submenu_length() {
    check_wrapping_after_adding(1, 3, add_an_action);
}

#[test]
fn adding_an_item_to_a_shorter_root_keeps_the_open_submenu_length() {
    check_wrapping_after_adding(3, 1, add_an_action);
}

#[test]
fn adding_submenus_until_the_root_is_longer_keeps_the_open_submenu_length() {
    check_wrapping_after_adding(1, 3, add_a_submenu);
}

#[test]
fn adding_a_submenu_to_a_shorter_root_keeps_the_open_submenu_length() {
    check_wrapping_after_adding(3, 1, add_a_submenu);
}
