//! What is drawn on a 128x64 display, which has room for a heading and five items

mod common;

use common::{assert_screen, menu, Row};

#[test]
fn every_item_type_is_drawn_under_the_heading() {
    let mut m = menu("Heading", 0);
    m.add_checkbox("check", 1, true);
    m.add_selector("select", 2, &["x", "y"], Some(1));
    m.add_section("section", 3);
    m.add_submenu(menu("submenu", 4));
    m.add_action("action", 5);

    assert_screen(
        &m,
        "Heading",
        &[
            Row::Value("check", "[X]"),
            Row::Value("select", "y"),
            Row::Section("section"),
            Row::Arrow("submenu"),
            Row::Arrow("action"),
        ],
        Some(0),
    );
}

#[test]
fn back_and_exit_are_drawn() {
    let mut m = menu("Heading", 0);
    m.add_back("back", 1);
    m.add_exit("exit", 2);
    let rows = [Row::Arrow("back"), Row::Arrow("exit")];
    assert_screen(&m, "Heading", &rows, Some(0));
    m.navigate_down();
    assert_screen(&m, "Heading", &rows, Some(1));
}

#[test]
fn highlighted_item_types_are_drawn_inverted() {
    let mut m = menu("Heading", 0);
    m.add_checkbox("check", 1, false);
    assert_screen(&m, "Heading", &[Row::Value("check", "[ ]")], Some(0));

    let mut m = menu("Heading", 0);
    m.add_selector("select", 1, &["x", "y"], None);
    assert_screen(&m, "Heading", &[Row::Value("select", "x")], Some(0));

    let mut m = menu("Heading", 0);
    m.add_submenu(menu("submenu", 1));
    assert_screen(&m, "Heading", &[Row::Arrow("submenu")], Some(0));

    let mut m = menu("Heading", 0);
    m.add_action("action", 1);
    assert_screen(&m, "Heading", &[Row::Arrow("action")], Some(0));
}

#[test]
fn changed_values_are_drawn() {
    let mut m = menu("Heading", 0);
    m.add_checkbox("check", 1, false);
    m.add_selector("select", 2, &["x", "y"], None);
    m.select_item();
    m.navigate_down();
    m.select_item();
    assert_screen(
        &m,
        "Heading",
        &[Row::Value("check", "[X]"), Row::Value("select", "y")],
        Some(1),
    );
}

#[test]
fn selector_with_an_initial_option_out_of_range_shows_the_last() {
    let mut m = menu("Heading", 0);
    m.add_selector("select", 1, &["x", "y", "z"], Some(34));
    assert_screen(&m, "Heading", &[Row::Value("select", "z")], Some(0));
}

#[test]
fn empty_menu_draws_only_its_heading() {
    assert_screen(&menu("Heading", 0), "Heading", &[], None);
}

#[test]
fn long_menu_shows_the_first_page_at_start() {
    let mut m = menu("Heading", 0);
    for label in ["1", "2", "3", "4", "5", "6", "7", "8"] {
        m.add_action(label, 0);
    }
    assert_screen(
        &m,
        "Heading",
        &["1", "2", "3", "4", "5"].map(Row::Arrow),
        Some(0),
    );
}

#[test]
fn long_menu_scrolls_with_the_highlight_in_the_second_row() {
    let mut m = menu("Heading", 0);
    for label in ["1", "2", "3", "4", "5", "6", "7", "8"] {
        m.add_action(label, 0);
    }
    m.navigate_down();
    m.navigate_down();
    assert_screen(
        &m,
        "Heading",
        &["2", "3", "4", "5", "6"].map(Row::Arrow),
        Some(1),
    );
}

#[test]
fn open_submenu_is_drawn_with_its_own_heading_and_items() {
    let mut sub = menu("Sub", 1);
    sub.add_checkbox("check", 2, false);
    sub.add_back("back", 3);
    let mut m = menu("Root", 0);
    m.add_submenu(sub);

    assert_screen(&m, "Root", &[Row::Arrow("Sub")], Some(0));
    m.select_item();
    assert_screen(
        &m,
        "Sub",
        &[Row::Value("check", "[ ]"), Row::Arrow("back")],
        Some(0),
    );
    m.navigate_down();
    m.select_item();
    assert_screen(&m, "Root", &[Row::Arrow("Sub")], Some(0));
}
