//! Issue 4: `reset` returns a menu to its first item, so that it can be reopened after Exit

mod common;

use common::{assert_screen, menu, render, Row, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const CHECK: u32 = 1;
const SELECTOR: u32 = 2;
const OUTER: u32 = 3;
const ACTION: u32 = 4;
const EXIT: u32 = 5;
const BACK: u32 = 6;
const INNER: u32 = 7;
const LATE: u32 = 8;
const HEADING: u32 = 9;

const OPTIONS: &[&str] = &["x", "y", "z"];

/// Values of the checkbox and selector in the root, then of those in the inner submenu
#[derive(Clone, Copy)]
struct Values {
    root: (bool, usize),
    inner: (bool, usize),
}

const INITIAL: Values = Values {
    root: (false, 0),
    inner: (true, 1),
};

fn add_values(m: &mut TestMenu, (state, option): (bool, usize)) {
    m.add_checkbox("check", CHECK, state);
    m.add_selector("select", SELECTOR, OPTIONS, Some(option));
}

/// A root that starts with a heading, holding "Outer", which holds "Inner". All have an Exit.
fn nested_menu(values: Values) -> TestMenu {
    let mut inner = menu("Inner", INNER);
    add_values(&mut inner, values.inner);
    inner.add_back("Back", BACK);
    inner.add_exit("Exit", EXIT);

    let mut outer = menu("Outer", OUTER);
    outer.add_submenu(inner);
    outer.add_back("Back", BACK);
    outer.add_exit("Exit", EXIT);

    let mut m = menu("Root", 0);
    m.add_section("heading", HEADING);
    add_values(&mut m, values.root);
    m.add_submenu(outer);
    m.add_exit("Exit", EXIT);
    m
}

/// The root of `nested_menu(INITIAL)`
const ROOT_ROWS: [Row; 5] = [
    Row::Section("heading"),
    Row::Value("check", "[ ]"),
    Row::Value("select", "x"),
    Row::Arrow("Outer"),
    Row::Arrow("Exit"),
];

#[track_caller]
fn assert_selects(m: &mut TestMenu, expected: SelectedData<u32>) {
    assert_eq!(m.select_item(), Some(expected));
}

#[track_caller]
fn open_outer(m: &mut TestMenu) {
    m.navigate_down();
    m.navigate_down();
    assert_selects(m, SelectedData::Submenu { id: OUTER });
}

#[track_caller]
fn open_inner(m: &mut TestMenu) {
    open_outer(m);
    assert_selects(m, SelectedData::Submenu { id: INNER });
}

/// Exit is the last item of every menu here
#[track_caller]
fn select_exit(m: &mut TestMenu) {
    m.navigate_up();
    assert_selects(m, SelectedData::Exit { id: EXIT });
}

/// Walk two copies of `nested_menu` through every submenu, and check that they draw the same and
/// select the same. Selecting changes values, but by the same amount in both.
#[track_caller]
fn assert_same(actual: &mut TestMenu, expected: &mut TestMenu) {
    let mut opened = Vec::new();
    // One lap of the root is 9 steps: 4 items in the root, 3 in "Inner" and 2 in "Outer"
    for step in 0..2 * 9 {
        let (a, e) = (render(actual), render(expected));
        assert!(
            a == e,
            "display differs at step {step}\nactual:\n{}\nexpected:\n{}",
            a.dump(),
            e.dump()
        );
        let selected = actual.select_item();
        assert_eq!(selected, expected.select_item(), "step {step}");
        if let Some(SelectedData::Submenu { id }) = selected {
            opened.push(id);
        } else {
            actual.navigate_down();
            expected.navigate_down();
        }
    }
    assert_eq!(opened, [OUTER, INNER, OUTER, INNER]);
}

#[test]
fn reset_after_exit_in_the_root_highlights_the_first_item() {
    let mut m = menu("Root", 0);
    m.add_action("action", ACTION);
    m.add_exit("Exit", EXIT);
    select_exit(&mut m);
    m.reset();
    let rows = [Row::Arrow("action"), Row::Arrow("Exit")];
    assert_screen(&m, "Root", &rows, Some(0));
    assert_selects(&mut m, SelectedData::Action { id: ACTION });
}

#[test]
fn reset_highlights_the_first_item_after_headings() {
    let mut m = nested_menu(INITIAL);
    select_exit(&mut m);
    m.reset();
    assert_screen(&m, "Root", &ROOT_ROWS, Some(1));
    assert_same(&mut m, &mut nested_menu(INITIAL));
}

#[test]
fn reset_closes_a_submenu_at_any_depth() {
    for open in [open_outer, open_inner] {
        for exit in [false, true] {
            let mut m = nested_menu(INITIAL);
            open(&mut m);
            if exit {
                select_exit(&mut m);
            }
            m.reset();
            assert_screen(&m, "Root", &ROOT_ROWS, Some(1));
            assert_same(&mut m, &mut nested_menu(INITIAL));
        }
    }
}

#[test]
fn reset_keeps_checkbox_and_selector_values() {
    let mut m = nested_menu(INITIAL);
    // Change the values in the root, then those in the inner submenu
    for (state, option_id) in [(true, 1), (false, 2)] {
        assert_selects(&mut m, SelectedData::Checkbox { id: CHECK, state });
        m.navigate_down();
        assert_selects(
            &mut m,
            SelectedData::MultiOption {
                id: SELECTOR,
                option_id,
            },
        );
        if state {
            m.navigate_down();
            assert_selects(&mut m, SelectedData::Submenu { id: OUTER });
            assert_selects(&mut m, SelectedData::Submenu { id: INNER });
        }
    }
    m.reset();

    let mut rows = ROOT_ROWS;
    rows[1] = Row::Value("check", "[X]");
    rows[2] = Row::Value("select", "y");
    assert_screen(&m, "Root", &rows, Some(1));
    let mut rebuilt = nested_menu(Values {
        root: (true, 1),
        inner: (false, 2),
    });
    assert_same(&mut m, &mut rebuilt);
}

#[test]
fn reset_of_a_menu_of_only_headings_highlights_none() {
    let mut m = menu("Root", 0);
    m.add_section("heading", HEADING);
    m.add_section("heading", HEADING);
    m.navigate_down();
    m.reset();
    assert_screen(&m, "Root", &[Row::Section("heading"); 2], None);
    assert_selects(&mut m, SelectedData::Section { id: HEADING });
    // An item added later is still found
    m.add_action("late", LATE);
    assert_selects(&mut m, SelectedData::Action { id: LATE });
}

#[test]
fn reset_of_an_empty_menu_leaves_nothing_to_select() {
    let mut m = menu("Root", 0);
    m.reset();
    assert_screen(&m, "Root", &[], None);
    m.navigate_down();
    m.navigate_up();
    assert_eq!(m.select_item(), None);
    m.add_action("late", LATE);
    assert_selects(&mut m, SelectedData::Action { id: LATE });
}

#[test]
fn reset_closes_an_empty_submenu() {
    let mut m = menu("Root", 0);
    m.add_action("action", ACTION);
    m.add_submenu(menu("Outer", OUTER));
    m.navigate_down();
    assert_selects(&mut m, SelectedData::Submenu { id: OUTER });
    assert_eq!(m.select_item(), None);
    m.reset();
    let rows = [Row::Arrow("action"), Row::Arrow("Outer")];
    assert_screen(&m, "Root", &rows, Some(0));
}

#[test]
fn reset_of_a_new_menu_changes_nothing() {
    let mut m = nested_menu(INITIAL);
    m.reset();
    m.reset();
    assert_same(&mut m, &mut nested_menu(INITIAL));
}

#[test]
fn navigation_wraps_on_the_length_of_the_root_after_reset() {
    let mut m = nested_menu(INITIAL);
    open_outer(&mut m);
    m.reset();
    // Outer has three items and the root has five
    m.navigate_up();
    assert_screen(&m, "Root", &ROOT_ROWS, Some(4));
    m.navigate_down();
    assert_screen(&m, "Root", &ROOT_ROWS, Some(1));
}

#[test]
fn back_works_after_reset() {
    let mut m = nested_menu(INITIAL);
    open_inner(&mut m);
    m.reset();
    open_inner(&mut m);
    m.navigate_down();
    m.navigate_down();
    assert_selects(&mut m, SelectedData::Back { id: BACK });
    let rows = [Row::Arrow("Inner"), Row::Arrow("Back"), Row::Arrow("Exit")];
    assert_screen(&m, "Outer", &rows, Some(0));
    m.navigate_down();
    assert_selects(&mut m, SelectedData::Back { id: BACK });
    assert_screen(&m, "Root", &ROOT_ROWS, Some(3));
}

#[test]
fn items_can_be_added_after_reset() {
    let mut m = menu("Root", 0);
    m.add_action("action", ACTION);
    m.add_exit("Exit", EXIT);
    select_exit(&mut m);
    m.reset();
    m.add_action("late", LATE);
    let rows = [Row::Arrow("action"), Row::Arrow("Exit"), Row::Arrow("late")];
    assert_screen(&m, "Root", &rows, Some(0));
    m.navigate_up();
    assert_selects(&mut m, SelectedData::Action { id: LATE });
}

/// Existing applications may rely on this, so only `reset` moves the highlight
#[test]
fn exit_alone_does_not_move_the_highlight_or_close_a_submenu() {
    let mut m = nested_menu(INITIAL);
    select_exit(&mut m);
    assert_screen(&m, "Root", &ROOT_ROWS, Some(4));
    assert_selects(&mut m, SelectedData::Exit { id: EXIT });

    let mut m = nested_menu(INITIAL);
    open_inner(&mut m);
    select_exit(&mut m);
    let rows = [
        Row::Value("check", "[X]"),
        Row::Value("select", "y"),
        Row::Arrow("Back"),
        Row::Arrow("Exit"),
    ];
    assert_screen(&m, "Inner", &rows, Some(3));
    assert_selects(&mut m, SelectedData::Exit { id: EXIT });
}
