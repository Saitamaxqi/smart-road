use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
use sdl2::pixels::Color;
pub const FRAME_W: u32 = 66;
pub const FRAME_H: u32 = 66;
pub const SPEED: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route { Left, Straight, Right }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heading { North, South, East, West }

#[derive(Debug, Clone, Copy)]
pub enum VelocityLevel {
    Stop,
    Slow,
    Normal,
    Fast,
}

impl VelocityLevel {
    pub fn speed(&self) -> f32 {
        match self {
            VelocityLevel::Stop => 0.0,
            VelocityLevel::Slow => SPEED * 0.5,
            VelocityLevel::Normal => SPEED,
            VelocityLevel::Fast => SPEED * 2.0,
        }
    }
}

pub struct Vehicle<'a> {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub route: Route,
    pub heading: Heading,
    pub spawn_heading: Heading,
    pub has_turned: bool,
    pub vel_level: VelocityLevel,
    pub just_spawned: bool,
    pub intersection_entry_time: Option<f32>,
    pub intersection_detected: bool,
    texture: &'a Texture<'a>,
}

impl<'a> Vehicle<'a> {
    pub fn new(
        id: u32,
        x: f32,
        y: f32,
        heading: Heading,
        route: Route,
        vel_level: VelocityLevel,
        texture: &'a Texture,
    ) -> Self {
        let speed = vel_level.speed();
        let (vx, vy) = match heading {
            Heading::North => (0.0, -speed),
            Heading::South => (0.0,  speed),
            Heading::East  => ( speed, 0.0),
            Heading::West  => (-speed, 0.0),
        };
        Self { 
            id, x, y, vx, vy, route, heading, spawn_heading: heading, 
            has_turned: false, vel_level, just_spawned: true, 
            intersection_entry_time: None, intersection_detected: false,
            texture 
        }
    }

    pub fn set_velocity(&mut self, level: VelocityLevel) {
        self.vel_level = level;
        let speed = level.speed();
        (self.vx, self.vy) = match self.heading {
            Heading::North => (0.0, -speed),
            Heading::South => (0.0,  speed),
            Heading::East  => ( speed, 0.0),
            Heading::West  => (-speed, 0.0),
        };
    }

    pub fn update(&mut self, dt: f32) {
        if !self.has_turned && self.should_turn() {
            self.execute_turn();
        }
        self.x += self.vx * dt;
        self.y += self.vy * dt;
    }

    pub fn future_rect(&self, dt: f32) -> Rect {
        let (w, h) = (30u32, 60u32);
        Rect::from_center(
            ((self.x + self.vx * dt) as i32, (self.y + self.vy * dt) as i32),
            w,
            h,
        )
    }

    fn should_turn(&self) -> bool {
        if matches!(self.route, Route::Straight) { return false; }
        match (self.heading, self.route) {
            (Heading::North, Route::Left) => self.y <= 375.0 && self.x >= 425.0,
            (Heading::North, Route::Right) => self.y <= 520.0 && self.x >= 520.0,
            (Heading::South, Route::Left) => self.y >= 425.0 && self.x <= 375.0,
            (Heading::South, Route::Right) => self.y >= 280.0 && self.x <= 280.0,
            (Heading::East, Route::Left) => self.x >= 425.0 && self.y >= 425.0,
            (Heading::East, Route::Right) => self.x >= 280.0 && self.y >= 520.0,
            (Heading::West, Route::Left) => self.x <= 375.0 && self.y <= 375.0,
            (Heading::West, Route::Right) => self.x <= 520.0 && self.y <= 280.0,
            _ => false,
        }
    }

    fn execute_turn(&mut self) {
        let new_heading = match (self.heading, self.route) {
            (Heading::North, Route::Left) => Heading::West,
            (Heading::North, Route::Right) => Heading::East,
            (Heading::South, Route::Left) => Heading::East,
            (Heading::South, Route::Right) => Heading::West,
            (Heading::East, Route::Left) => Heading::North,
            (Heading::East, Route::Right) => Heading::South,
            (Heading::West, Route::Left) => Heading::South,
            (Heading::West, Route::Right) => Heading::North,
            (_, Route::Straight) => self.heading,
        };

        self.heading = new_heading;
        self.set_velocity(self.vel_level);
        self.has_turned = true;
    }

    pub fn is_completed(&self) -> bool {
        // Vehicle is completed when it leaves the screen boundaries
        self.x < -50.0 || self.x > 850.0 || self.y < -50.0 || self.y > 850.0
    }

    pub fn get_current_velocity(&self) -> f32 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }

    pub fn is_in_intersection(&self) -> bool {
        // Define intersection bounds (center area of the road)
        let intersection_bounds = (250.0, 250.0, 550.0, 550.0); // x1, y1, x2, y2
        self.x >= intersection_bounds.0 && self.x <= intersection_bounds.2 &&
        self.y >= intersection_bounds.1 && self.y <= intersection_bounds.3
    }

    pub fn update_intersection_timing(&mut self, current_time: f32) {
        if self.is_in_intersection() {
            if !self.intersection_detected {
                // Vehicle just entered intersection
                self.intersection_detected = true;
                self.intersection_entry_time = Some(current_time);
            }
        }
    }

    pub fn get_intersection_time(&self, current_time: f32) -> Option<f32> {
        if let Some(entry_time) = self.intersection_entry_time {
            if !self.is_in_intersection() && self.intersection_detected {
                // Vehicle has left intersection
                Some(current_time - entry_time)
            } else {
                None
            }
        } else {
            None
        }
    }
    
    pub fn draw(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        let src = Rect::new(0, 0, FRAME_W, FRAME_H);
        // Keep the texture destination rectangle fixed (car visual size)
        let (w, h) = (30u32, 60u32);
        let dest = Rect::from_center((self.x as i32, self.y as i32), w, h);

        let angle = match self.heading {
            Heading::North => 180.0,
            Heading::East  => 270.0,
            Heading::South => 0.0,
            Heading::West  => 90.0,
        };
    
        // Draw car texture
        canvas.copy_ex(self.texture, src, dest, angle, None, false, false)?;
    
        // Prepare a debug rectangle (for speed visualization) that adapts to heading
        let (dw, dh) = match self.heading {
            Heading::North | Heading::South => (30u32, 60u32),
            Heading::East  | Heading::West  => (60u32, 30u32),
        };
        let debug_rect = Rect::from_center((self.x as i32, self.y as i32), dw, dh);

        // Highlight border based on velocity level
        let old_color = canvas.draw_color();
        match self.vel_level {
            VelocityLevel::Fast => canvas.set_draw_color(Color::RGB(0, 255, 0)),   // green border
            VelocityLevel::Normal => canvas.set_draw_color(Color::RGB(255, 255, 0)), // yellow border
            VelocityLevel::Slow => canvas.set_draw_color(Color::RGB(255, 0, 0)),   // red border
            VelocityLevel::Stop => canvas.set_draw_color(Color::RGB(0, 0, 255)),   // blue border
        }
        canvas.draw_rect(debug_rect)?;
        canvas.set_draw_color(old_color);
    
        Ok(())
    }
}
