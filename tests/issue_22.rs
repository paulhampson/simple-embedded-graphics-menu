//! Issue 22: items with an arrow can be drawn on a display narrower than the arrow

mod common;

use common::{menu, render, render_sized, Screen, TestMenu, HEADING_HEIGHT, HEIGHT, ITEM_HEIGHT};
use embedded_graphics::prelude::*;

const ARROW_WIDTH: u32 = ITEM_HEIGHT / 2;

/// Every kind of item with an arrow
const ADD_ITEM: [fn(&mut TestMenu); 4] = [
    |m| m.add_action("item", 1),
    |m| m.add_submenu(menu("item", 1)),
    |m| m.add_back("item", 1),
    |m| m.add_exit("item", 1),
];

/// Whether the two displays match in the given rows of their first `width` columns
fn rows_match(a: &Screen, b: &Screen, width: u32, mut rows: core::ops::Range<u32>) -> bool {
    rows.all(|y| (0..width).all(|x| a.pixel(x, y) == b.pixel(x, y)))
}

#[test]
fn items_with_an_arrow_can_be_drawn_at_any_width() {
    for (kind, add_item) in ADD_ITEM.iter().enumerate() {
        // One of these items is highlighted and the other is not
        let mut m = menu("Root", 0);
        add_item(&mut m);
        add_item(&mut m);
        m.add_checkbox("check", 2, false);
        let wide = render(&m);

        for width in 0..=2 * ARROW_WIDTH {
            let narrow = render_sized(&m, Size::new(width, HEIGHT));
            let items_top = HEADING_HEIGHT;
            let checkbox_top = items_top + 2 * ITEM_HEIGHT;
            assert!(
                rows_match(&narrow, &wide, width, 0..items_top),
                "heading is wrong for kind {kind} at width {width}\n{}",
                narrow.dump()
            );
            // The top row of an item is its background, with no label or arrow
            for top in [items_top, items_top + ITEM_HEIGHT] {
                assert!(
                    rows_match(&narrow, &wide, width, top..top + 1),
                    "highlight is wrong for kind {kind} at width {width}\n{}",
                    narrow.dump()
                );
            }
            // The rest of the menu is still drawn. The value of the checkbox covers its label.
            let checkbox_drawn = (checkbox_top..checkbox_top + ITEM_HEIGHT)
                .any(|y| (0..width).any(|x| narrow.pixel(x, y).is_on()));
            assert!(
                checkbox_drawn || width < 2,
                "no checkbox for kind {kind} at width {width}\n{}",
                narrow.dump()
            );
        }
    }
}
