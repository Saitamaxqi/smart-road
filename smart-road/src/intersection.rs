use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;

const INTERSECTION_MIN: i32 = 300;
const INTERSECTION_MAX: i32 = 500;

pub fn draw_intersection(canvas: &mut Canvas<Window>, road_texture: &Texture) -> Result<(), String> {
    // Clear with grass color
    canvas.set_draw_color(Color::RGB(34, 139, 34));
    canvas.clear();

    // Draw the road texture
    canvas.copy(road_texture, None, None)?;

    // ---- DEBUG overlay: intersection box ----
    let box_size = INTERSECTION_MAX - INTERSECTION_MIN;
    let debug_rect = Rect::new(INTERSECTION_MIN, INTERSECTION_MIN, box_size as u32, box_size as u32);

    // Save old color
    let old_color = canvas.draw_color();

    // Semi-transparent red overlay
    canvas.set_draw_color(Color::RGBA(255, 0, 0, 80));
    canvas.fill_rect(debug_rect)?;

    // Restore old color
    canvas.set_draw_color(old_color);

    Ok(())
}
