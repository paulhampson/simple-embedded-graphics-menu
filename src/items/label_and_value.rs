use embedded_graphics::draw_target::{DrawTarget, DrawTargetExt};
use embedded_graphics::geometry::{AnchorX, Dimensions, Point};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::PixelColor;
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};
use embedded_graphics::Drawable;

/// Draw a label with a right-aligned value. A label that is too long is cut off before the value.
pub(super) fn draw_label_and_value<C, D>(
    display: &mut D,
    label: &str,
    label_position: Point,
    value: &str,
    character_style: MonoTextStyle<'_, C>,
) -> Result<(), D::Error>
where
    C: PixelColor,
    D: DrawTarget<Color = C>,
{
    let display_area = display.bounding_box();
    let value_text = Text::with_text_style(
        value,
        Point::new(display_area.size.width as i32, 0),
        character_style,
        TextStyleBuilder::new()
            .alignment(Alignment::Right)
            .baseline(Baseline::Top)
            .build(),
    );
    let value_area = value_text.bounding_box();
    let label_width = if value_area.is_zero_sized() {
        display_area.size.width
    } else {
        // Right-aligned text starts one pixel further right than its width suggests, so this keeps
        // a one pixel gap. The width is not used because "\r\n" also moves the text.
        (value_area.top_left.x - 1).max(0) as u32
    };
    let label_area = display_area.resized_width(label_width, AnchorX::Left);

    Text::with_baseline(label, label_position, character_style, Baseline::Top)
        .draw(&mut display.clipped(&label_area))?;
    value_text.draw(display)?;

    Ok(())
}
