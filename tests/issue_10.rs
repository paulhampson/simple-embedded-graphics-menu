//! Issue #10: drawing on a target that is shorter than the menu heading, or only just taller

mod common;

use common::{menu, render_sized, Screen, TestMenu, HEADING_HEIGHT, HEIGHT, ITEM_HEIGHT, WIDTH};
use embedded_graphics::mono_font::ascii::FONT_7X13_BOLD;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::text::{Baseline, Text};

/// The first item is highlighted, so any row drawn for it changes a whole line of pixels
fn menu_with_items() -> TestMenu {
    let mut m = menu("Heading", 0);
    m.add_checkbox("one", 1, true);
    m.add_checkbox("two", 2, true);
    m
}

/// What a target too short for any items should show: a clear background and the heading
fn draw_heading_only<D: DrawTarget<Color = BinaryColor>>(target: &mut D) -> Result<(), D::Error> {
    target.clear(BinaryColor::Off)?;
    Text::with_baseline(
        "Heading",
        Point::zero(),
        MonoTextStyle::new(&FONT_7X13_BOLD, BinaryColor::On),
        Baseline::Top,
    )
    .draw(target)?;
    Ok(())
}

#[track_caller]
fn assert_only_heading(height: u32) {
    let size = Size::new(WIDTH, height);
    let actual = render_sized(&menu_with_items(), size);
    let mut expected = Screen::new(size);
    draw_heading_only(&mut expected).unwrap();
    assert!(
        actual == expected,
        "display {height} px high should show only the heading\nactual:\n{}\nexpected:\n{}",
        actual.dump(),
        expected.dump()
    );
}

#[test]
fn zero_height_display_does_not_panic() {
    assert_only_heading(0);
}

#[test]
fn display_shorter_than_heading_shows_only_the_heading() {
    for height in 1..HEADING_HEIGHT {
        assert_only_heading(height);
    }
}

#[test]
fn display_without_room_for_an_item_shows_only_the_heading() {
    for height in HEADING_HEIGHT..HEADING_HEIGHT + ITEM_HEIGHT {
        assert_only_heading(height);
    }
}

#[test]
fn display_with_room_for_one_item_shows_it_under_the_heading() {
    let height = HEADING_HEIGHT + ITEM_HEIGHT;
    let actual = render_sized(&menu_with_items(), Size::new(WIDTH, height));
    // Same as the top of a full-size display, whose content is checked in tests/drawing.rs
    let full = render_sized(&menu_with_items(), Size::new(WIDTH, HEIGHT));
    let top: String = full
        .dump()
        .split_inclusive('\n')
        .take(height as usize)
        .collect();
    assert_eq!(actual.dump(), top);
}

#[test]
fn short_cropped_area_shows_only_the_heading() {
    for height in 0..HEADING_HEIGHT + ITEM_HEIGHT {
        let area = Rectangle::new(Point::new(10, 20), Size::new(80, height));
        let mut actual = Screen::new(Size::new(WIDTH, HEIGHT));
        // The heading is the same colour as the surroundings, so this does not check whether it is
        // clipped to the area: `cropped` leaves clipping to the caller. It does catch stray items.
        actual.clear(BinaryColor::On).unwrap();
        let mut expected = actual.clone();

        menu_with_items().draw(&mut actual.cropped(&area)).unwrap();
        draw_heading_only(&mut expected.cropped(&area)).unwrap();

        assert!(
            actual == expected,
            "area {height} px high should show only the heading\nactual:\n{}\nexpected:\n{}",
            actual.dump(),
            expected.dump()
        );
    }
}
