//! Issue 28: a checkbox or selector label too long for its row is cut off before the value

mod common;

use embedded_graphics::pixelcolor::BinaryColor;

use common::{menu, render, Screen, TestMenu, HEADING_HEIGHT, ITEM_HEIGHT, WIDTH};

const CHARACTER_WIDTH: u32 = 6;

type AddItem = fn(&mut TestMenu, &'static str);

/// Two of the same item, so that one is highlighted and the other is not
fn draw_two(add_item: AddItem, label: &'static str) -> Screen {
    let mut m = menu("Root", 0);
    add_item(&mut m, label);
    add_item(&mut m, label);
    render(&m)
}

/// Check that the value looks the same as it does with a blank label, and that the label fills the
/// rest of the row
#[track_caller]
fn assert_value_is_clear(add_item: AddItem, value_length: u32, label: &'static str) {
    let actual = draw_two(add_item, label);
    let value_only = draw_two(add_item, " ");
    // An action has no value, only an arrow that is narrower than any value used here
    let label_only = draw_two(|m, label| m.add_action(label, 1), label);

    let label_width = WIDTH.saturating_sub(value_length * CHARACTER_WIDTH);
    for y in HEADING_HEIGHT..HEADING_HEIGHT + 2 * ITEM_HEIGHT {
        for x in 0..WIDTH {
            let expected = if x < label_width {
                &label_only
            } else {
                &value_only
            };
            assert!(
                actual.pixel(x, y) == expected.pixel(x, y),
                "wrong pixel at {x},{y} for label {label:?}\n{}",
                actual.dump()
            );
        }
    }
}

#[test]
fn checkbox_value_is_clear_of_the_label() {
    let labels = [
        "short",
        // The longest that fits, and one that is cut off part way through its last character
        "123456789012345678",
        "123456789012345678W",
        "A label that is much too long for the display",
    ];
    for label in labels {
        assert_value_is_clear(|m, label| m.add_checkbox(label, 1, false), 3, label);
        assert_value_is_clear(|m, label| m.add_checkbox(label, 1, true), 3, label);
    }
}

#[test]
fn selector_value_is_clear_of_the_label() {
    let labels = [
        "short",
        // The longest that fits, and one that is cut off part way through its last character
        "123456789012345",
        "123456789012345W",
        "A label that is much too long for the display",
    ];
    for label in labels {
        let add_item: AddItem = |m, label| m.add_selector(label, 1, &["option"], None);
        assert_value_is_clear(add_item, 6, label);
    }
}

#[test]
fn selector_value_that_fills_the_row_leaves_no_room_for_the_label() {
    let add_item: AddItem =
        |m, label| m.add_selector(label, 1, &["An option that is much too long"], None);
    assert_value_is_clear(add_item, 31, "short");
}

/// Only the first line fits in the row, but both lines must be clear of the label
#[test]
fn selector_value_of_two_lines_is_as_wide_as_its_widest_line() {
    let label = "A label that is much too long for the display";
    for (options, length) in [(&["A\nBC"], 2), (&["AB\nC"], 2), (&["A\nB"], 1)] {
        let draw = |label| {
            let mut m = menu("Root", 0);
            m.add_selector(label, 1, options, None);
            render(&m)
        };
        let (actual, value_only) = (draw(label), draw(" "));
        let label_only = draw_two(|m, label| m.add_action(label, 1), label);
        let label_width = WIDTH - length * CHARACTER_WIDTH;
        for y in HEADING_HEIGHT..HEADING_HEIGHT + ITEM_HEIGHT {
            for x in 0..WIDTH {
                let expected = if x < label_width {
                    &label_only
                } else {
                    &value_only
                };
                assert!(
                    actual.pixel(x, y) == expected.pixel(x, y),
                    "wrong pixel at {x},{y} for {options:?}\n{}",
                    actual.dump()
                );
            }
        }
    }
}

/// A carriage return before a new line moves the text left by one character
#[test]
fn selector_value_with_a_carriage_return_is_clear_of_the_label() {
    let add_item: AddItem = |m, label| m.add_selector(label, 1, &["A\r\n"], None);
    assert_value_is_clear(add_item, 2, "A label that is much too long for the display");
}

#[test]
fn selector_with_no_options_leaves_the_row_to_the_label() {
    let label = "12345678901234567890";
    let actual = draw_two(|m, label| m.add_selector(label, 1, &[], None), label);
    let label_only = draw_two(|m, label| m.add_action(label, 1), label);
    for y in HEADING_HEIGHT..HEADING_HEIGHT + 2 * ITEM_HEIGHT {
        // Leave out the columns of the action's arrow
        for x in 0..WIDTH - ITEM_HEIGHT / 2 {
            assert!(actual.pixel(x, y) == label_only.pixel(x, y));
        }
    }
}

/// Only the first two columns of the last character are on the display
#[test]
fn label_reaches_the_last_column_when_the_value_is_empty() {
    let no_options: AddItem = |m, label| m.add_selector(label, 1, &[], None);
    let empty_option: AddItem = |m, label| m.add_selector(label, 1, &[""], None);
    for add_item in [no_options, empty_option] {
        let label_reaches = |label| {
            let screen = draw_two(add_item, label);
            // The second item is not highlighted, so its text is lit
            let row = HEADING_HEIGHT + ITEM_HEIGHT..HEADING_HEIGHT + 2 * ITEM_HEIGHT;
            row.into_iter()
                .any(|y| screen.pixel(WIDTH - 1, y) == BinaryColor::On)
        };
        assert!(label_reaches("123456789012345678901E"));
        assert!(!label_reaches("123456789012345678901 "));
    }
}
