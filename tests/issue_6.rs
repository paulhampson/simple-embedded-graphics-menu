//! Issue #6: the last items of a long menu fill the display, and the highlighted item is always
//! shown

mod common;

use common::{menu, render_sized, style, Screen, TestMenu, HEADING_HEIGHT, ITEM_HEIGHT, WIDTH};
use core::ops::Range;
use embedded_graphics::mono_font::ascii::{FONT_10X20, FONT_7X13_BOLD};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::text::{Baseline, Text};
use simple_embedded_graphics_menu::items::checkbox::CheckboxItem;
use simple_embedded_graphics_menu::items::section::SectionItem;
use simple_embedded_graphics_menu::items::submenu::SubmenuItem;
use simple_embedded_graphics_menu::items::{DrawableHighlighted, MenuItems};
use simple_embedded_graphics_menu::MenuStyle;

type Item = MenuItems<'static, BinaryColor, u32>;

const LABELS: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];
const TALL_ITEM_HEIGHT: u32 = 20;

fn item(label: &'static str) -> Item {
    MenuItems::Checkbox(CheckboxItem::new(label, 0, style(), false))
}

fn tall_item(label: &'static str) -> Item {
    let tall_style = MenuStyle::new(
        BinaryColor::Off,
        MonoTextStyle::new(&FONT_7X13_BOLD, BinaryColor::On),
        MonoTextStyle::new(&FONT_10X20, BinaryColor::On),
        BinaryColor::On,
        BinaryColor::On,
        MonoTextStyle::new(&FONT_10X20, BinaryColor::Off),
        BinaryColor::Off,
    );
    MenuItems::Checkbox(CheckboxItem::new(label, 0, tall_style, false))
}

fn section(label: &'static str) -> Item {
    MenuItems::Section(SectionItem::new(label, 0, style()))
}

fn items(count: usize) -> Vec<Item> {
    LABELS[..count].iter().map(|label| item(label)).collect()
}

fn menu_of(label: &'static str, items: &[Item]) -> TestMenu {
    let mut m = menu(label, 0);
    for item in items {
        m.add_item(*item);
    }
    m
}

fn height_of(item: &Item) -> u32 {
    embedded_layout::View::size(item).height
}

/// Height of a display with room for the heading and `item_area`
fn display_height(item_area: u32) -> u32 {
    HEADING_HEIGHT + item_area
}

/// Check that a display shows exactly the items in `shown`, under the heading and with no gaps.
/// `highlighted` is an index into `items`.
#[track_caller]
fn assert_shown(
    m: &TestMenu,
    heading: &str,
    items: &[Item],
    height: u32,
    highlighted: usize,
    shown: Range<usize>,
) {
    let size = Size::new(WIDTH, height);
    let actual = render_sized(m, size);

    let mut expected = Screen::new(size);
    Text::with_baseline(
        heading,
        Point::zero(),
        MonoTextStyle::new(&FONT_7X13_BOLD, BinaryColor::On),
        Baseline::Top,
    )
    .draw(&mut expected)
    .unwrap();
    let mut top = HEADING_HEIGHT;
    for index in shown.clone() {
        let item_height = height_of(&items[index]);
        let row = Rectangle::new(Point::new(0, top as i32), Size::new(WIDTH, item_height));
        let mut row_display = expected.cropped(&row);
        if index == highlighted {
            items[index].draw_highlighted(&mut row_display).unwrap();
        } else {
            items[index].draw(&mut row_display).unwrap();
        }
        top += item_height;
    }

    assert!(
        actual == expected,
        "display {height} px high with item {highlighted} highlighted should show items {shown:?}\n\
         actual:\n{}\nexpected:\n{}",
        actual.dump(),
        expected.dump()
    );
}

/// Move down through the whole menu, then back up from the first item, which wraps to the last.
/// `steps` gives each highlighted item in order, and the items that should be shown with it.
#[track_caller]
fn assert_scrolling(items: &[Item], height: u32, steps: &[(usize, Range<usize>)]) {
    let mut m = menu_of("Heading", items);
    for (highlighted, shown) in steps {
        assert_shown(&m, "Heading", items, height, *highlighted, shown.clone());
        m.navigate_down();
    }
    let (first, shown) = &steps[0];
    assert_shown(&m, "Heading", items, height, *first, shown.clone());
    for (highlighted, shown) in steps.iter().rev() {
        m.navigate_up();
        assert_shown(&m, "Heading", items, height, *highlighted, shown.clone());
    }
}

#[test]
fn last_items_of_a_long_menu_fill_the_display() {
    // From no spare lines to one short of another row
    for spare in 0..ITEM_HEIGHT {
        assert_scrolling(
            &items(8),
            display_height(5 * ITEM_HEIGHT + spare),
            &[
                (0, 0..5),
                (1, 0..5),
                (2, 1..6),
                (3, 2..7),
                (4, 3..8),
                (5, 3..8),
                (6, 3..8),
                (7, 3..8),
            ],
        );
    }
}

#[test]
fn menu_one_item_longer_than_the_display_scrolls_by_one_item() {
    assert_scrolling(
        &items(6),
        display_height(5 * ITEM_HEIGHT),
        &[
            (0, 0..5),
            (1, 0..5),
            (2, 1..6),
            (3, 1..6),
            (4, 1..6),
            (5, 1..6),
        ],
    );
}

#[test]
fn menu_that_fits_does_not_scroll() {
    for count in [1, 2, 3, 5] {
        let steps: Vec<_> = (0..count).map(|index| (index, 0..count)).collect();
        assert_scrolling(&items(count), display_height(5 * ITEM_HEIGHT), &steps);
    }
}

#[test]
fn highlighted_item_is_shown_when_there_is_room_for_one() {
    for spare in 0..ITEM_HEIGHT {
        assert_scrolling(
            &items(4),
            display_height(ITEM_HEIGHT + spare),
            &[(0, 0..1), (1, 1..2), (2, 2..3), (3, 3..4)],
        );
    }
}

#[test]
fn highlighted_item_is_in_the_second_row_when_there_is_room_for_two() {
    assert_scrolling(
        &items(4),
        display_height(2 * ITEM_HEIGHT),
        &[(0, 0..2), (1, 0..2), (2, 1..3), (3, 2..4)],
    );
}

#[test]
fn no_items_are_shown_without_room_for_one() {
    for height in 0..display_height(ITEM_HEIGHT) {
        assert_scrolling(
            &items(4),
            height,
            &[(0, 0..0), (1, 0..0), (2, 0..0), (3, 0..0)],
        );
    }
}

#[test]
fn section_headings_near_the_end_count_as_rows() {
    let items = [
        item("1"),
        item("2"),
        item("3"),
        item("4"),
        section("A"),
        item("5"),
        section("B"),
    ];
    assert_scrolling(
        &items,
        display_height(4 * ITEM_HEIGHT),
        &[(0, 0..4), (1, 0..4), (2, 1..5), (3, 2..6), (5, 3..7)],
    );
}

#[test]
fn last_page_is_full_when_the_menu_starts_with_a_section_heading() {
    let mut items = items(7);
    items[0] = section("A");
    let mut m = menu_of("Heading", &items);
    let height = display_height(5 * ITEM_HEIGHT);
    assert_shown(&m, "Heading", &items, height, 1, 0..5);
    m.navigate_up();
    assert_shown(&m, "Heading", &items, height, 6, 2..7);
}

#[test]
fn menu_of_only_section_headings_shows_them_all_if_they_fit() {
    let height = display_height(5 * ITEM_HEIGHT);
    for count in 0..=5 {
        let items: Vec<_> = LABELS[..count].iter().map(|label| section(label)).collect();
        // Nothing can be highlighted
        let m = menu_of("Heading", &items);
        assert_shown(&m, "Heading", &items, height, usize::MAX, 0..count);
    }
}

#[test]
fn long_menu_of_only_section_headings_fills_the_display() {
    // Which headings are shown is not important, only that every row is used
    for rows in 1..=5 {
        let m = menu_of("Heading", &LABELS.map(section));
        let height = display_height(rows * ITEM_HEIGHT);
        let screen = render_sized(&m, Size::new(WIDTH, height));
        for row in 0..rows {
            let top = display_height(row * ITEM_HEIGHT);
            assert!(
                (top..top + ITEM_HEIGHT)
                    .any(|y| (0..WIDTH).any(|x| screen.pixel(x, y) == BinaryColor::On)),
                "row {row} of {rows} is empty\n{}",
                screen.dump()
            );
        }
    }
}

#[test]
fn last_page_allows_for_tall_items_at_the_end() {
    let items = [
        item("1"),
        item("2"),
        item("3"),
        item("4"),
        tall_item("5"),
        tall_item("6"),
    ];
    assert_scrolling(
        &items,
        display_height(2 * TALL_ITEM_HEIGHT + ITEM_HEIGHT),
        &[
            (0, 0..4),
            (1, 0..4),
            (2, 1..5),
            (3, 2..5),
            (4, 3..6),
            (5, 3..6),
        ],
    );
}

#[test]
fn last_page_allows_for_tall_items_at_the_start() {
    let items = [
        tall_item("1"),
        tall_item("2"),
        item("3"),
        item("4"),
        item("5"),
    ];
    assert_scrolling(
        &items,
        display_height(TALL_ITEM_HEIGHT + 3 * ITEM_HEIGHT),
        &[(0, 0..3), (1, 0..3), (2, 1..5), (3, 1..5), (4, 1..5)],
    );
}

#[test]
fn highlighted_item_is_shown_when_it_does_not_fit_with_the_one_before() {
    let items = [item("1"), tall_item("2"), item("3")];
    assert_scrolling(
        &items,
        display_height(TALL_ITEM_HEIGHT + ITEM_HEIGHT - 1),
        &[(0, 0..1), (1, 1..2), (2, 2..3)],
    );
}

#[test]
fn item_before_is_still_shown_when_the_highlighted_item_is_too_tall() {
    let items = [item("1"), tall_item("2"), item("3")];
    assert_scrolling(
        &items,
        display_height(TALL_ITEM_HEIGHT - 1),
        &[(0, 0..1), (1, 0..1), (2, 2..3)],
    );
}

#[test]
fn last_page_of_a_submenu_is_full() {
    let height = display_height(5 * ITEM_HEIGHT);
    let sub_items = items(7);
    let mut root_items = items(8);
    let mut m = menu_of("Root", &root_items);
    m.add_submenu(menu_of("Sub", &sub_items));
    root_items.push(MenuItems::Submenu(SubmenuItem::new("Sub", 0, style())));

    m.navigate_up();
    assert_shown(&m, "Root", &root_items, height, 8, 4..9);
    m.select_item();
    assert_shown(&m, "Sub", &sub_items, height, 0, 0..5);
    m.navigate_up();
    assert_shown(&m, "Sub", &sub_items, height, 6, 2..7);
}
