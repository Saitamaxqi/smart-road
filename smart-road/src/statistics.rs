use crate::vehicle::{Heading, Vehicle, VelocityLevel};
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct Statistics {
    pub max_vehicles_passed: u32,
    pub max_velocity: f32,
    pub min_velocity: f32,
    pub max_intersection_time: f32,
    pub min_intersection_time: f32,
    pub close_calls: u32,
    pub vehicles_passed: u32,
    pub current_vehicles: u32,
    pub velocities_recorded: bool,
    pub times_recorded: bool,
    close_call_pairs: HashSet<(u32, u32)>, // Track which vehicle pairs already had a close call
}

impl Statistics {
    pub fn new() -> Self {
        Self {
            max_velocity: 0.0,
            min_velocity: f32::MAX,
            max_intersection_time: 0.0,
            min_intersection_time: f32::MAX,
            velocities_recorded: false,
            times_recorded: false,
            close_call_pairs: HashSet::new(),
            ..Default::default()
        }
    }

    pub fn update_current_vehicles(&mut self, vehicles: &[Vehicle]) {
        self.current_vehicles = vehicles.len() as u32;
        
        // Track max number of vehicles that passed through
        if self.current_vehicles > self.max_vehicles_passed {
            self.max_vehicles_passed = self.current_vehicles;
        }
    }

    pub fn record_velocity(&mut self, velocity: f32) {
        if velocity > 0.0 {
            if !self.velocities_recorded {
                self.max_velocity = velocity;
                self.min_velocity = velocity;
                self.velocities_recorded = true;
            } else {
                if velocity > self.max_velocity {
                    self.max_velocity = velocity;
                }
                if velocity < self.min_velocity {
                    self.min_velocity = velocity;
                }
            }
        }
    }

    pub fn record_intersection_time(&mut self, time: f32) {
        if time > 0.0 {
            if !self.times_recorded {
                self.max_intersection_time = time;
                self.min_intersection_time = time;
                self.times_recorded = true;
            } else {
                if time > self.max_intersection_time {
                    self.max_intersection_time = time;
                }
                if time < self.min_intersection_time {
                    self.min_intersection_time = time;
                }
            }
        }
    }

    pub fn record_vehicle_passed(&mut self) {
        self.vehicles_passed += 1;
        if self.vehicles_passed > self.max_vehicles_passed {
            self.max_vehicles_passed = self.vehicles_passed;
        }
    }

    pub fn record_close_call(&mut self) {
        self.close_calls += 1;
    }

    pub fn check_close_calls(&mut self, vehicles: &[Vehicle]) {
        const SAFE_DISTANCE: f32 = 80.0; // Minimum safe distance between vehicles
        
        // Clean up pairs for vehicles that no longer exist
        let current_ids: HashSet<u32> = vehicles.iter().map(|v| v.id).collect();
        self.close_call_pairs.retain(|(id1, id2)| current_ids.contains(id1) && current_ids.contains(id2));
        
        for i in 0..vehicles.len() {
            for j in (i + 1)..vehicles.len() {
                let v1 = &vehicles[i];
                let v2 = &vehicles[j];
                
                let pair_key = if v1.id < v2.id { (v1.id, v2.id) } else { (v2.id, v1.id) };
                
                let dx = v1.x - v2.x;
                let dy = v1.y - v2.y;
                let distance = (dx * dx + dy * dy).sqrt();
                
                if distance < SAFE_DISTANCE {
                    // Check if they're moving (not stopped) and haven't already been counted
                    let v1_speed = (v1.vx * v1.vx + v1.vy * v1.vy).sqrt();
                    let v2_speed = (v2.vx * v2.vx + v2.vy * v2.vy).sqrt();
                    
                    if v1_speed > 10.0 && v2_speed > 10.0 && !self.close_call_pairs.contains(&pair_key) {
                        self.record_close_call();
                        self.close_call_pairs.insert(pair_key);
                    }
                }
            }
        }
    }

    fn draw_text(&self, canvas: &mut Canvas<Window>, text: &str, x: i32, y: i32) -> Result<(), String> {
        // Simple bitmap font - each character is 6x8 pixels
        let font_data = std::collections::HashMap::from([
            ('A', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,1,1,1,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('B', [[1,1,1,1,0,0],[1,0,0,0,1,0],[1,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('C', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('D', [[1,1,1,0,0,0],[1,0,0,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,1,0,0],[1,1,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('E', [[1,1,1,1,1,0],[1,0,0,0,0,0],[1,1,1,1,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,1,1,1,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('F', [[1,1,1,1,1,0],[1,0,0,0,0,0],[1,1,1,1,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('G', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,0,0],[1,0,1,1,1,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('H', [[1,0,0,0,1,0],[1,0,0,0,1,0],[1,1,1,1,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('I', [[1,1,1,1,1,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[1,1,1,1,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('J', [[1,1,1,1,1,0],[0,0,0,1,0,0],[0,0,0,1,0,0],[0,0,0,1,0,0],[1,0,0,1,0,0],[0,1,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('K', [[1,0,0,0,1,0],[1,0,0,1,0,0],[1,0,1,0,0,0],[1,1,0,0,0,0],[1,0,1,0,0,0],[1,0,0,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('L', [[1,0,0,0,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,1,1,1,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('M', [[1,0,0,0,1,0],[1,1,0,1,1,0],[1,0,1,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('N', [[1,0,0,0,1,0],[1,1,0,0,1,0],[1,0,1,0,1,0],[1,0,0,1,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('O', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('P', [[1,1,1,1,0,0],[1,0,0,0,1,0],[1,1,1,1,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[1,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('Q', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,1,0,1,0],[1,0,0,1,0,0],[0,1,1,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('R', [[1,1,1,1,0,0],[1,0,0,0,1,0],[1,1,1,1,0,0],[1,0,1,0,0,0],[1,0,0,1,0,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('S', [[0,1,1,1,1,0],[1,0,0,0,0,0],[0,1,1,1,0,0],[0,0,0,0,1,0],[0,0,0,0,1,0],[1,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('T', [[1,1,1,1,1,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('U', [[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('V', [[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,0,1,0,0],[0,0,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('W', [[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[1,0,1,0,1,0],[1,1,0,1,1,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('X', [[1,0,0,0,1,0],[0,1,0,1,0,0],[0,0,1,0,0,0],[0,1,0,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('Y', [[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,0,1,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('Z', [[1,1,1,1,1,0],[0,0,0,0,1,0],[0,0,0,1,0,0],[0,0,1,0,0,0],[0,1,0,0,0,0],[1,1,1,1,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('0', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,1,1,0],[1,0,1,0,1,0],[1,1,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('1', [[0,0,1,0,0,0],[0,1,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,0,1,0,0,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('2', [[0,1,1,1,0,0],[1,0,0,0,1,0],[0,0,0,1,0,0],[0,0,1,0,0,0],[0,1,0,0,0,0],[1,1,1,1,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('3', [[1,1,1,1,0,0],[0,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,1,0],[0,0,0,0,1,0],[1,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('4', [[1,0,0,1,0,0],[1,0,0,1,0,0],[1,0,0,1,0,0],[1,1,1,1,1,0],[0,0,0,1,0,0],[0,0,0,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('5', [[1,1,1,1,1,0],[1,0,0,0,0,0],[1,1,1,1,0,0],[0,0,0,0,1,0],[0,0,0,0,1,0],[1,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('6', [[0,1,1,1,0,0],[1,0,0,0,0,0],[1,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('7', [[1,1,1,1,1,0],[0,0,0,0,1,0],[0,0,0,1,0,0],[0,0,1,0,0,0],[0,1,0,0,0,0],[1,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('8', [[0,1,1,1,0,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('9', [[0,1,1,1,0,0],[1,0,0,0,1,0],[1,0,0,0,1,0],[0,1,1,1,1,0],[0,0,0,0,1,0],[0,1,1,1,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            (' ', [[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            (':', [[0,0,0,0,0,0],[0,0,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,1,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('%', [[1,1,0,0,1,0],[1,1,0,1,0,0],[0,0,1,0,0,0],[0,1,0,0,0,0],[1,0,1,1,0,0],[1,0,0,1,1,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
            ('.', [[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0],[0,1,0,0,0,0],[0,0,0,0,0,0],[0,0,0,0,0,0]]),
        ]);

        let mut char_x = x;
        for ch in text.chars() {
            let ch_upper = ch.to_uppercase().next().unwrap_or(ch);
            if let Some(pattern) = font_data.get(&ch_upper) {
                for (row, line) in pattern.iter().enumerate() {
                    for (col, &pixel) in line.iter().enumerate() {
                        if pixel == 1 {
                            canvas.fill_rect(Rect::new(char_x + col as i32, y + row as i32, 1, 1))?;
                        }
                    }
                }
            }
            char_x += 7; // Move to next character position
        }
        Ok(())
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        let old_color = canvas.draw_color();
        
        // Background for statistics window
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        let bg = Rect::new(50, 50, 700, 400);
        canvas.fill_rect(bg)?;
        
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.draw_rect(bg)?;

        // Draw title
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        self.draw_text(canvas, "INTERSECTION STATISTICS", 60, 70)?;
        
        // Draw statistics
        self.draw_text(canvas, &format!("Max vehicles passed intersection: {}", self.max_vehicles_passed), 60, 110)?;
        
        if self.velocities_recorded {
            self.draw_text(canvas, &format!("Max velocity: {:.1} pixels/s", self.max_velocity), 60, 140)?;
            self.draw_text(canvas, &format!("Min velocity: {:.1} pixels/s", self.min_velocity), 60, 170)?;
        } else {
            self.draw_text(canvas, "Max velocity: No data", 60, 140)?;
            self.draw_text(canvas, "Min velocity: No data", 60, 170)?;
        }
        
        if self.times_recorded {
            self.draw_text(canvas, &format!("Max intersection time: {:.2} seconds", self.max_intersection_time), 60, 200)?;
            self.draw_text(canvas, &format!("Min intersection time: {:.2} seconds", self.min_intersection_time), 60, 230)?;
        } else {
            self.draw_text(canvas, "Max intersection time: No data", 60, 200)?;
            self.draw_text(canvas, "Min intersection time: No data", 60, 230)?;
        }
        
        self.draw_text(canvas, &format!("Close calls: {}", self.close_calls), 60, 260)?;
        self.draw_text(canvas, &format!("Total vehicles passed: {}", self.vehicles_passed), 60, 290)?;
        
        self.draw_text(canvas, "Press ESC to close", 60, 350)?;

        canvas.set_draw_color(old_color);
        Ok(())
    }

    pub fn print_stats(&self) {
        println!("=== INTERSECTION STATISTICS ===");
        println!("Max number of vehicles that passed intersection: {}", self.max_vehicles_passed);
        if self.velocities_recorded {
            println!("Max velocity: {:.2} pixels/s", self.max_velocity);
            println!("Min velocity: {:.2} pixels/s", self.min_velocity);
        } else {
            println!("Max velocity: No data recorded");
            println!("Min velocity: No data recorded");
        }
        if self.times_recorded {
            println!("Max intersection time: {:.2} seconds", self.max_intersection_time);
            println!("Min intersection time: {:.2} seconds", self.min_intersection_time);
        } else {
            println!("Max intersection time: No data recorded");
            println!("Min intersection time: No data recorded");
        }
        println!("Close calls: {}", self.close_calls);
        println!("Total vehicles passed: {}", self.vehicles_passed);
        println!("==============================");
    }
}