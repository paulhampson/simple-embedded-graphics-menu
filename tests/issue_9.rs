//! Issue #9: an empty menu, or a selector with no options, must not panic

mod common;

use common::{assert_screen, menu, Row, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const NAVIGATE: [fn(&mut TestMenu); 2] = [TestMenu::navigate_up, TestMenu::navigate_down];

#[test]
fn navigating_an_empty_root_menu_does_nothing() {
    for navigate in NAVIGATE {
        let mut m = menu("Root", 0);
        for _ in 0..3 {
            navigate(&mut m);
            assert_eq!(m.select_item(), None);
            assert_screen(&m, "Root", &[], None);
        }
    }
}

#[test]
fn navigating_an_empty_submenu_does_nothing() {
    for navigate in NAVIGATE {
        let mut m = menu("Root", 0);
        m.add_submenu(menu("Sub", 10));
        assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: 10 }));
        for _ in 0..3 {
            navigate(&mut m);
            assert_eq!(m.select_item(), None);
            assert_screen(&m, "Sub", &[], None);
        }
    }
}

#[test]
fn items_added_after_navigating_an_empty_menu_work_normally() {
    for navigate in NAVIGATE {
        let mut m = menu("Root", 0);
        navigate(&mut m);
        m.add_checkbox("a", 1, true);
        m.add_checkbox("b", 2, true);

        let rows = [Row::Value("a", "[X]"), Row::Value("b", "[X]")];
        assert_screen(&m, "Root", &rows, Some(0));
        m.navigate_down();
        assert_screen(&m, "Root", &rows, Some(1));
        m.navigate_up();
        assert_eq!(
            m.select_item(),
            Some(SelectedData::Checkbox {
                id: 1,
                state: false
            })
        );
    }
}

#[test]
fn selector_with_no_options_is_drawn_with_an_empty_value() {
    for initial in [None, Some(3)] {
        let mut m = menu("Root", 0);
        m.add_selector("select", 1, &[], initial);
        m.add_checkbox("check", 2, true);

        let rows = [Row::Value("select", ""), Row::Value("check", "[X]")];
        assert_screen(&m, "Root", &rows, Some(0));
        m.navigate_down();
        assert_screen(&m, "Root", &rows, Some(1));
    }
}

#[test]
fn selecting_a_selector_with_no_options_returns_option_zero() {
    let mut m = menu("Root", 0);
    m.add_selector("select", 1, &[], None);
    for _ in 0..3 {
        assert_eq!(
            m.select_item(),
            Some(SelectedData::MultiOption {
                id: 1,
                option_id: 0
            })
        );
        assert_screen(&m, "Root", &[Row::Value("select", "")], Some(0));
    }
}

/// The highest possible initial option is out of range, so the first press goes to option 0
#[track_caller]
fn assert_steps_from_the_largest_initial_option(options: &'static [&str], expected: [usize; 4]) {
    let mut m = menu("Root", 0);
    m.add_selector("select", 1, options, Some(usize::MAX));
    for option_id in expected {
        assert_eq!(
            m.select_item(),
            Some(SelectedData::MultiOption { id: 1, option_id })
        );
    }
}

#[test]
fn largest_initial_option_wraps_to_the_first_with_no_options() {
    assert_steps_from_the_largest_initial_option(&[], [0, 0, 0, 0]);
}

#[test]
fn largest_initial_option_wraps_to_the_first_then_steps_normally() {
    assert_steps_from_the_largest_initial_option(&["x", "y", "z"], [0, 1, 2, 0]);
}
