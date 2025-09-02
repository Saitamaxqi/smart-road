use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;

pub fn draw_intersection(canvas: &mut Canvas<Window>, texture: &Texture) -> Result<(), String> {
    let dst = Rect::new(0, 0, 800, 800);
    canvas.copy(texture, None, dst)?;
    Ok(())
}
