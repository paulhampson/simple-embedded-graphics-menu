//! Issue 23: a menu drawn in part of a display stays inside that part

mod common;

use common::{menu, render_sized, Screen, TestMenu, HEIGHT, WIDTH};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;

/// One of every item that draws differently, with labels longer than the areas used here
fn long_menu() -> TestMenu {
    let mut m = menu("A long heading", 0);
    m.add_section("A long section", 1);
    m.add_action("A long action", 2);
    m.add_checkbox("A long checkbox", 3, true);
    m.add_selector("A long selector", 4, &["a long option"], None);
    m.add_submenu(menu("A long submenu", 5));
    m.add_back("A long back item", 6);
    m.add_exit("A long exit item", 7);
    m
}

/// Draw the menu in part of a display. Inside that part, it must look the same as on a display of
/// that size. The rest of the display must not change.
#[track_caller]
fn assert_stays_inside(m: &TestMenu, area: Rectangle) {
    let alone = render_sized(m, area.size);
    // Pixels drawn outside the area could be on or off, so try both backgrounds
    for background in [BinaryColor::Off, BinaryColor::On] {
        let mut screen = Screen::new(Size::new(WIDTH, HEIGHT));
        screen.clear(background).unwrap();
        m.draw(&mut screen.cropped(&area)).unwrap();
        for p in screen.bounding_box().points() {
            let expected = if area.contains(p) {
                let inside = p - area.top_left;
                alone.pixel(inside.x as u32, inside.y as u32)
            } else {
                background
            };
            assert!(
                screen.pixel(p.x as u32, p.y as u32) == expected,
                "wrong pixel at {p:?} for {area:?} on {background:?}\n{}",
                screen.dump()
            );
        }
    }
}

#[test]
fn heading_stays_inside_an_area_shorter_than_it() {
    let m = menu("Root", 0);
    for height in 0..=14 {
        assert_stays_inside(
            &m,
            Rectangle::new(Point::new(30, 10), Size::new(60, height)),
        );
    }
}

#[test]
fn long_text_stays_inside_an_area_narrower_than_it() {
    let mut m = long_menu();
    // Highlight each item in turn
    for _ in 0..7 {
        for width in [12, 40, 60] {
            assert_stays_inside(&m, Rectangle::new(Point::new(30, 5), Size::new(width, 45)));
        }
        m.navigate_down();
    }
}

#[test]
fn menu_that_fits_its_area_is_drawn_in_full() {
    let mut m = menu("Root", 0);
    m.add_action("a", 1);
    m.add_checkbox("b", 2, true);
    assert_stays_inside(&m, Rectangle::new(Point::new(30, 10), Size::new(60, 40)));
}
