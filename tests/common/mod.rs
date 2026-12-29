//! Shared helpers: an in-memory display, and functions to say what should be on it.
#![allow(dead_code)] // each test binary uses a different subset

use core::convert::Infallible;
use embedded_graphics::mono_font::ascii::{FONT_6X10, FONT_7X13_BOLD};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyle, Rectangle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};
use simple_embedded_graphics_menu::{Menu, MenuStyle};

pub const WIDTH: u32 = 128;
pub const HEIGHT: u32 = 64;
pub const HEADING_HEIGHT: u32 = 13;
pub const ITEM_HEIGHT: u32 = 10;
/// Columns at the right-hand side that some items reserve for their arrow
const ARROW_WIDTH: u32 = ITEM_HEIGHT / 2;

pub type TestMenu = Menu<'static, BinaryColor, u32>;

pub fn style() -> MenuStyle<'static, BinaryColor> {
    MenuStyle::new(
        BinaryColor::Off,
        MonoTextStyle::new(&FONT_7X13_BOLD, BinaryColor::On),
        MonoTextStyle::new(&FONT_6X10, BinaryColor::On),
        BinaryColor::On,
        BinaryColor::On,
        MonoTextStyle::new(&FONT_6X10, BinaryColor::Off),
        BinaryColor::Off,
    )
}

pub fn menu(label: &'static str, id: u32) -> TestMenu {
    Menu::new(label, id, style())
}

/// In-memory display. Pixels outside its area are ignored.
#[derive(Clone, PartialEq)]
pub struct Screen {
    size: Size,
    pixels: Vec<BinaryColor>,
}

impl Screen {
    pub fn new(size: Size) -> Self {
        Self {
            size,
            pixels: vec![BinaryColor::Off; (size.width * size.height) as usize],
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> BinaryColor {
        self.pixels[(y * self.size.width + x) as usize]
    }

    /// The display as text, so that a failed comparison can be read
    pub fn dump(&self) -> String {
        (0..self.size.height)
            .map(|y| {
                (0..self.size.width)
                    .map(|x| if self.pixel(x, y).is_on() { '#' } else { '.' })
                    .chain(['\n'])
                    .collect::<String>()
            })
            .collect()
    }
}

impl OriginDimensions for Screen {
    fn size(&self) -> Size {
        self.size
    }
}

impl DrawTarget for Screen {
    type Color = BinaryColor;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let area = self.bounding_box();
        for Pixel(point, colour) in pixels {
            if area.contains(point) {
                self.pixels[(point.y as u32 * self.size.width + point.x as u32) as usize] = colour;
            }
        }
        Ok(())
    }
}

/// What one row of the menu should show
#[derive(Clone, Copy, Debug)]
pub enum Row {
    /// Label and right-aligned value, such as a checkbox or selector
    Value(&'static str, &'static str),
    /// Label and arrow: submenu, back, action or exit. Only the label and highlight are checked, not the arrow's pixels.
    Arrow(&'static str),
    /// Centred heading
    Section(&'static str),
}

pub fn render(menu: &TestMenu) -> Screen {
    render_sized(menu, Size::new(WIDTH, HEIGHT))
}

pub fn render_sized(menu: &TestMenu, size: Size) -> Screen {
    let mut screen = Screen::new(size);
    // Start with every pixel on, to prove that drawing clears the background
    screen.clear(BinaryColor::On).unwrap();
    menu.draw(&mut screen).unwrap();
    screen
}

/// Check the whole 128x64 display. `highlighted` is an index into `rows`. Rows not given must be
/// empty.
#[track_caller]
pub fn assert_screen(menu: &TestMenu, heading: &str, rows: &[Row], highlighted: Option<usize>) {
    let mut actual = render(menu);
    let mut expected = Screen::new(Size::new(WIDTH, HEIGHT));

    Text::with_baseline(
        heading,
        Point::zero(),
        MonoTextStyle::new(&FONT_7X13_BOLD, BinaryColor::On),
        Baseline::Top,
    )
    .draw(&mut expected)
    .unwrap();

    for (index, row) in rows.iter().enumerate() {
        let top = (HEADING_HEIGHT + index as u32 * ITEM_HEIGHT) as i32;
        let area = Rectangle::new(Point::new(0, top), Size::new(WIDTH, ITEM_HEIGHT));
        let is_highlighted = highlighted == Some(index);
        let colour = if is_highlighted {
            area.into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
                .draw(&mut expected)
                .unwrap();
            BinaryColor::Off
        } else {
            BinaryColor::On
        };
        let mut text = |text: &str, x: i32, alignment: Alignment| {
            Text::with_text_style(
                text,
                Point::new(x, top),
                MonoTextStyle::new(&FONT_6X10, colour),
                TextStyleBuilder::new()
                    .alignment(alignment)
                    .baseline(Baseline::Top)
                    .build(),
            )
            .draw(&mut expected)
            .unwrap();
        };

        match *row {
            Row::Value(label, value) => {
                text(label, 0, Alignment::Left);
                text(value, WIDTH as i32, Alignment::Right);
            }
            Row::Section(label) => text(label, WIDTH as i32 / 2, Alignment::Center),
            Row::Arrow(label) => {
                text(label, 0, Alignment::Left);
                assert_arrow_and_blank(&mut actual, &mut expected, top, colour);
            }
        }
    }

    assert!(
        actual == expected,
        "display does not match {rows:?}, highlighted {highlighted:?}\nactual:\n{}\nexpected:\n{}",
        actual.dump(),
        expected.dump()
    );
}

/// Check that an arrow is drawn on the row's background colour, then blank its area in both images.
/// The arrow never reaches the top row or right-hand column, so those must be all background.
#[track_caller]
fn assert_arrow_and_blank(
    actual: &mut Screen,
    expected: &mut Screen,
    top: i32,
    colour: BinaryColor,
) {
    let area = Rectangle::new(
        Point::new((WIDTH - ARROW_WIDTH) as i32, top),
        Size::new(ARROW_WIDTH, ITEM_HEIGHT),
    );
    assert!(
        area.points()
            .any(|p| actual.pixel(p.x as u32, p.y as u32) == colour),
        "no arrow drawn at y={top}\n{}",
        actual.dump()
    );
    let right = area.bottom_right().unwrap().x;
    assert!(
        area.points()
            .filter(|p| p.y == top || p.x == right)
            .all(|p| actual.pixel(p.x as u32, p.y as u32) == colour.invert()),
        "background around the arrow is wrong at y={top}\n{}",
        actual.dump()
    );
    for screen in [actual, expected] {
        area.into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
            .draw(screen)
            .unwrap();
    }
}
