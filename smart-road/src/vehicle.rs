use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;

pub const FRAME_W: u32 = 66; // your sheet is 264x264 → 4x4 grid ⇒ 66px per frame
pub const FRAME_H: u32 = 66;

#[derive(Debug, Clone, Copy)]
pub enum Route { Left, Straight, Right }

#[derive(Debug, Clone, Copy)]
pub enum Heading { North, South, East, West }

pub struct Vehicle<'a> {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,     // pixels/second
    pub route: Route,
    pub heading: Heading,
    texture: &'a Texture<'a>,
}

impl<'a> Vehicle<'a> {
    pub fn new(
        id: u32,
        x: f32,
        y: f32,
        heading: Heading,
        route: Route,
        speed: f32,
        texture: &'a Texture,
    ) -> Self {
        let (vx, vy) = match heading {
            Heading::North => (0.0, -speed),
            Heading::South => (0.0,  speed),
            Heading::East  => ( speed, 0.0),
            Heading::West  => (-speed, 0.0),
        };
        Self { id, x, y, vx, vy, speed, route, heading, texture }
    }

    pub fn update(&mut self, dt: f32) {
        self.x += self.vx * dt;
        self.y += self.vy * dt;
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        // Use the first frame of the sheet for now.
        let src = Rect::new(0, 0, FRAME_W, FRAME_H);

        // Draw centered & scaled to lane (≈30x60)
        let (w, h) = (30u32, 60u32);
        let dest = Rect::from_center((self.x as i32, self.y as i32), w, h);

        // Car graphic faces up; rotate to heading
        let angle = match self.heading {
            Heading::North => 180.0,
            Heading::East  => 270.0,
            Heading::South => 0.0,
            Heading::West  => 90.0,
        };

        canvas.copy_ex(self.texture, src, dest, angle, None, false, false)?;
        Ok(())
    }
}
