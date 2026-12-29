//! Issue 26: a label too long for its row is cut off before the arrow

mod common;

use common::{
    assert_screen, menu, render, Row, Screen, TestMenu, HEADING_HEIGHT, HEIGHT, ITEM_HEIGHT, WIDTH,
};

const ARROW_WIDTH: u32 = ITEM_HEIGHT / 2;

type AddItem = fn(&mut TestMenu, &'static str);

/// Every kind of item with an arrow
const ADD_ITEM: [AddItem; 4] = [
    |m, label| m.add_action(label, 1),
    |m, label| m.add_submenu(menu(label, 1)),
    |m, label| m.add_back(label, 1),
    |m, label| m.add_exit(label, 1),
];

/// Two of the same item, so that one is highlighted and the other is not
fn two_items(add_item: AddItem, label: &'static str) -> TestMenu {
    let mut m = menu("Root", 0);
    add_item(&mut m, label);
    add_item(&mut m, label);
    m
}

/// The columns kept for arrows, in every row below the heading
fn arrows(screen: &Screen) -> Vec<bool> {
    (HEADING_HEIGHT..HEIGHT)
        .flat_map(|y| (WIDTH - ARROW_WIDTH..WIDTH).map(move |x| (x, y)))
        .map(|(x, y)| screen.pixel(x, y).is_on())
        .collect()
}

#[test]
fn labels_of_any_length_leave_the_arrow_clear() {
    let labels = [
        // The longest that fits, one that is cut off part way through its last character, and one
        // longer than the display
        "12345678901234567890",
        "12345678901234567890W",
        "A label that is much too long for the display",
    ];
    for (kind, add_item) in ADD_ITEM.into_iter().enumerate() {
        let short = render(&two_items(add_item, "a"));
        for label in labels {
            let m = two_items(add_item, label);
            let long = render(&m);
            assert!(
                arrows(&long) == arrows(&short),
                "arrow is not clear for kind {kind}, label {label:?}\n{}",
                long.dump()
            );
            // The rest of the row shows as much of the label as there is room for
            assert_screen(&m, "Root", &[Row::Arrow(label); 2], Some(0));
        }
    }
}
