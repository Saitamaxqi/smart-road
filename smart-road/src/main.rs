mod vehicle;
mod intersection;
mod utils;
mod controller;

use sdl2::event::Event;
use sdl2::image::{InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use std::time::{Instant, Duration};
use std::collections::HashMap;

use rand::Rng;
use vehicle::{Heading, Route, Vehicle, VelocityLevel};
use controller::Controller;

fn main() -> Result<(), String> {
    // SDL2 init
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let window = video.window("Smart Road – Intersection", 800, 800)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;

    // PNG loader
    let _img = sdl2::image::init(InitFlag::PNG)?;

    // Textures
    let tc = canvas.texture_creator();
    let road_tex = tc.load_texture("assets/road.png")?;
    let car_tex  = tc.load_texture("assets/car_red.png")?;

    let mut event_pump = sdl.event_pump()?;

    // Sim state
    let mut vehicles: Vec<Vehicle> = Vec::new();
    let mut next_id: u32 = 0;

    // Auto-spawn toggle (R)
    let mut auto_spawn = false;
    let mut spawn_timer = 0.0f32; // seconds until next auto-spawn

    // Key press cooldown tracking (prevents spammy taps)
    let mut last_key_time: HashMap<Keycode, Instant> = HashMap::new();
    const KEY_COOLDOWN: Duration = Duration::from_millis(500);

    // Fixed timestep
    let mut last = Instant::now();

    'running: loop {
        // --- events ---
        for e in event_pump.poll_iter() {
            match e {
                Event::Quit { .. }
                | Event::KeyDown { keycode: Some(Keycode::Escape), repeat: false, .. } => {
                    let now = Instant::now();
                    let k = Keycode::Escape;
                    if let Some(&t) = last_key_time.get(&k) {
                        if now.duration_since(t) < KEY_COOLDOWN { continue; }
                    }
                    last_key_time.insert(k, now);
                    break 'running
                }

                Event::KeyDown { keycode: Some(Keycode::Up), repeat: false, .. } => {
                    let now = Instant::now();
                    let k = Keycode::Up;
                    if let Some(&t) = last_key_time.get(&k) { if now.duration_since(t) < KEY_COOLDOWN { continue; } }
                    last_key_time.insert(k, now);
                    next_id += 1;
                    let route = utils::random_route();
                    let (x, y) = utils::spawn_pos_for(Heading::North, route);
                    if Controller::can_spawn(x, y, &vehicles) {
                        vehicles.push(Vehicle::new(next_id, x, y, Heading::North, route, VelocityLevel::Normal, &car_tex));
                    }                    
                }
                Event::KeyDown { keycode: Some(Keycode::Down), repeat: false, .. } => {
                    let now = Instant::now();
                    let k = Keycode::Down;
                    if let Some(&t) = last_key_time.get(&k) { if now.duration_since(t) < KEY_COOLDOWN { continue; } }
                    last_key_time.insert(k, now);
                    next_id += 1;
                    let route = utils::random_route();
                    let (x, y) = utils::spawn_pos_for(Heading::South, route);
                    if Controller::can_spawn(x, y, &vehicles) {
                        vehicles.push(Vehicle::new(next_id, x, y, Heading::South, route, VelocityLevel::Normal, &car_tex));
                    } 
                }
                Event::KeyDown { keycode: Some(Keycode::Left), repeat: false, .. } => {
                    let now = Instant::now();
                    let k = Keycode::Left;
                    if let Some(&t) = last_key_time.get(&k) { if now.duration_since(t) < KEY_COOLDOWN { continue; } }
                    last_key_time.insert(k, now);
                    next_id += 1;
                    let route = utils::random_route();
                    let (x, y) = utils::spawn_pos_for(Heading::West, route);
                    if Controller::can_spawn(x, y, &vehicles) {
                        vehicles.push(Vehicle::new(next_id, x, y, Heading::West, route, VelocityLevel::Normal, &car_tex));
                    } 
                }
                Event::KeyDown { keycode: Some(Keycode::Right), repeat: false, .. } => {
                    let now = Instant::now();
                    let k = Keycode::Right;
                    if let Some(&t) = last_key_time.get(&k) { if now.duration_since(t) < KEY_COOLDOWN { continue; } }
                    last_key_time.insert(k, now);
                    next_id += 1;
                    let route = utils::random_route();
                    let (x, y) = utils::spawn_pos_for(Heading::East, route);
                    if Controller::can_spawn(x, y, &vehicles) {
                        vehicles.push(Vehicle::new(next_id, x, y, Heading::East, route, VelocityLevel::Normal, &car_tex));
                    } 
                }
                Event::KeyDown { keycode: Some(Keycode::R), repeat: false, .. } => {
                    let now = Instant::now();
                    let k = Keycode::R;
                    if let Some(&t) = last_key_time.get(&k) { if now.duration_since(t) < KEY_COOLDOWN { continue; } }
                    last_key_time.insert(k, now);
                    auto_spawn = !auto_spawn;
                    // small delay so it doesn’t insta-spawn when toggled
                    spawn_timer = 0.3;
                    println!("Auto-spawn: {}", if auto_spawn { "ON" } else { "OFF" });
                }
                _ => {}
            }
        }

        // --- timing ---
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05); // clamp to avoid huge steps
        last = now;

        // --- auto spawn ---
        if auto_spawn {
            spawn_timer -= dt;
            if spawn_timer <= 0.0 {
                next_id += 1;
                let mut rng = rand::thread_rng();
                let heading = [Heading::North, Heading::South, Heading::East, Heading::West]
                    [rng.gen_range(0..4)];
                let route = utils::random_route();
                let (x, y) = utils::spawn_pos_for(heading, route);
                if Controller::can_spawn(x, y, &vehicles) {
                    vehicles.push(Vehicle::new(next_id, x, y, heading, route, VelocityLevel::Normal, &car_tex));
                }

                // next auto spawn after 0.4–1.1s
                spawn_timer = rng.gen_range(0.4..1.1);
            }
        }

        // --- update ---
        Controller::manage(&mut vehicles);

        for v in vehicles.iter_mut() {
            v.update(dt);
        }

        // --- render ---
        intersection::draw_intersection(&mut canvas, &road_tex)?;
        for v in &vehicles {
            v.draw(&mut canvas)?;
        }
        canvas.present();
    }

    Ok(())
}
