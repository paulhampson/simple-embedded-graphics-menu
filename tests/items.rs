//! What each item returns when it is selected

mod common;

use common::menu;
use simple_embedded_graphics_menu::items::SelectedData;

#[test]
fn checkbox_toggles_from_its_initial_state() {
    for initial in [false, true] {
        let mut m = menu("Root", 0);
        m.add_checkbox("check", 1, initial);
        for state in [!initial, initial, !initial] {
            assert_eq!(
                m.select_item(),
                Some(SelectedData::Checkbox { id: 1, state })
            );
        }
    }
}

#[test]
fn selector_steps_from_its_initial_option_and_wraps() {
    for (initial, expected) in [
        (None, [1, 2, 0]),
        (Some(0), [1, 2, 0]),
        (Some(1), [2, 0, 1]),
    ] {
        let mut m = menu("Root", 0);
        m.add_selector("select", 1, &["x", "y", "z"], initial);
        for option_id in expected {
            assert_eq!(
                m.select_item(),
                Some(SelectedData::MultiOption { id: 1, option_id })
            );
        }
    }
}

#[test]
fn selector_with_an_initial_option_out_of_range_wraps_to_the_first() {
    let mut m = menu("Root", 0);
    m.add_selector("select", 1, &["x", "y", "z"], Some(34));
    assert_eq!(
        m.select_item(),
        Some(SelectedData::MultiOption {
            id: 1,
            option_id: 0
        })
    );
}

#[test]
fn action_and_exit_return_their_ids() {
    let mut m = menu("Root", 0);
    m.add_action("action", 1);
    m.add_exit("exit", 2);
    assert_eq!(m.select_item(), Some(SelectedData::Action { id: 1 }));
    m.navigate_down();
    assert_eq!(m.select_item(), Some(SelectedData::Exit { id: 2 }));
}

#[test]
fn items_keep_their_values_while_the_highlight_moves() {
    let mut m = menu("Root", 0);
    m.add_checkbox("check", 1, false);
    m.add_selector("select", 2, &["x", "y", "z"], None);

    m.select_item();
    m.navigate_down();
    m.select_item();
    m.navigate_down();
    assert_eq!(
        m.select_item(),
        Some(SelectedData::Checkbox {
            id: 1,
            state: false
        })
    );
    m.navigate_down();
    assert_eq!(
        m.select_item(),
        Some(SelectedData::MultiOption {
            id: 2,
            option_id: 2
        })
    );
}
