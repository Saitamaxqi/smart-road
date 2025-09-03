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
    pub has_turned: bool,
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
        Self { id, x, y, vx, vy, speed, route, heading, has_turned: false, texture }
    }

    pub fn update(&mut self, dt: f32) {
        // Check for turning at specific intersection coordinates
        if !self.has_turned && self.should_turn() {
            self.execute_turn();
        }
        
        self.x += self.vx * dt;
        self.y += self.vy * dt;
    }
    
    fn should_turn(&self) -> bool {
        if matches!(self.route, Route::Straight) {
            return false;
        }
        
        // Define turning trigger points based on the intersection image
        match (self.heading, self.route) {
            // From South (heading North) - turn when reaching center of intersection
            (Heading::North, Route::Left) => self.x >= 425.0 && self.y <= 420.0 && self.y >= 380.0, //385
            (Heading::North, Route::Right) => self.x >= 520.0 && self.y <= 420.0 && self.y >= 380.0, //520
            
            // From North (heading South) - turn when reaching center of intersection  
            (Heading::South, Route::Left) => self.x <= 375.0 && self.y >= 380.0 && self.y <= 420.0,
            (Heading::South, Route::Right) => self.x <= 280.0 && self.y >= 380.0 && self.y <= 420.0,
            
            // From West (heading East) - turn when reaching center of intersection
            (Heading::East, Route::Left) => self.y >= 425.0 && self.x >= 380.0 && self.x <= 420.0,
            (Heading::East, Route::Right) => self.y >= 520.0 && self.x >= 380.0 && self.x <= 420.0,
            
            // From East (heading West) - turn when reaching center of intersection
            (Heading::West, Route::Left) => self.y <= 375.0 && self.x <= 420.0 && self.x >= 380.0,
            (Heading::West, Route::Right) => self.y <= 280.0 && self.x <= 420.0 && self.x >= 380.0,
            
            _ => false,
        }
    }
    
    fn execute_turn(&mut self) {
        // Update heading based on route and current direction
        let new_heading = match (self.heading, self.route) {
            // From South (heading North)
            (Heading::North, Route::Left) => Heading::West,
            (Heading::North, Route::Right) => Heading::East,
            
            // From North (heading South) 
            (Heading::South, Route::Left) => Heading::East,
            (Heading::South, Route::Right) => Heading::West,
            
            // From West (heading East)
            (Heading::East, Route::Left) => Heading::North,
            (Heading::East, Route::Right) => Heading::South,
            
            // From East (heading West)
            (Heading::West, Route::Left) => Heading::South,
            (Heading::West, Route::Right) => Heading::North,
            
            // Straight routes (shouldn't reach here)
            (_, Route::Straight) => self.heading,
        };
        
        // Update heading and velocity
        self.heading = new_heading;
        let (vx, vy) = match new_heading {
            Heading::North => (0.0, -self.speed),
            Heading::South => (0.0, self.speed),
            Heading::East => (self.speed, 0.0),
            Heading::West => (-self.speed, 0.0),
        };
        self.vx = vx;
        self.vy = vy;
        
        self.has_turned = true;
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
