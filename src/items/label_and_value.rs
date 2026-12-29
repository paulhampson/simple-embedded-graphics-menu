use embedded_graphics::draw_target::{DrawTarget, DrawTargetExt};
use embedded_graphics::geometry::{AnchorX, Point};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::PixelColor;
use embedded_graphics::text::renderer::TextRenderer;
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
    let value_width = character_style
        .measure_string(value, Point::zero(), Baseline::Top)
        .bounding_box
        .size
        .width;
    let label_area = display_area.resized_width(
        display_area.size.width.saturating_sub(value_width),
        AnchorX::Left,
    );

    Text::with_baseline(label, label_position, character_style, Baseline::Top)
        .draw(&mut display.clipped(&label_area))?;

    Text::with_text_style(
        value,
        Point::new(display_area.size.width as i32, 0),
        character_style,
        TextStyleBuilder::new()
            .alignment(Alignment::Right)
            .baseline(Baseline::Top)
            .build(),
    )
    .draw(display)?;

    Ok(())
}
