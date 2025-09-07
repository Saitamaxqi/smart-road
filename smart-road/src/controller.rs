use crate::vehicle::{Vehicle, VelocityLevel, Heading, Route};
use sdl2::rect::Rect;

pub struct Controller;

/// ====== CONFIG ======
const BASE_LOOKAHEAD: f32 = 0.5;     // sec base horizon
const SAFE_DISTANCE: f32 = 120.0;     // px same-lane following
const SPAWN_W: u32 = 40;
const SPAWN_H: u32 = 80;

/// Intersection box bounds (tuned for 800x800 road art)
const INTERSECTION_MIN: f32 = 300.0;
const INTERSECTION_MAX: f32 = 500.0;

impl Controller {
    pub fn manage(vehicles: &mut [Vehicle]) {
        // Reset all cars
        for v in vehicles.iter_mut() {
            v.set_velocity(VelocityLevel::Fast);
        }

        // --- Conflict resolution ---
        for i in 0..vehicles.len() {
            for j in (i + 1)..vehicles.len() {
                let (a, b) = {
                    let (left, right) = vehicles.split_at_mut(j);
                    (&mut left[i], &mut right[0])
                };

                if !routes_conflict((a.spawn_heading, a.route), (b.spawn_heading, b.route)) {
                    continue;
                }

                // Priority: Straight beats Left, otherwise ID wins
                if (a.route == Route::Straight && b.route == Route::Left)
                    || (a.id < b.id && !(a.route == Route::Left && b.route == Route::Straight))
                {
                    resolve_time_based(a, b);
                } else {
                    resolve_time_based(b, a);
                }
            }
        }

        // --- Safe distance in same lane ---
        for i in 0..vehicles.len() {
            for j in 0..vehicles.len() {
                if i == j { continue; }

                let (a, b) = {
                    let (left, right) = vehicles.split_at_mut(j.max(i));
                    if i < j { (&mut left[i], &mut right[0]) }
                    else     { (&mut right[0], &mut left[j]) }
                };

                if a.heading == b.heading && a.route == b.route {
                    let dist = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
                    if dist < SAFE_DISTANCE {
                        if a.id > b.id { a.set_velocity(VelocityLevel::Slow); }
                        else           { b.set_velocity(VelocityLevel::Slow); }
                    }
                }
            }
        }

        // --- Fresh spawns grace ---
        for v in vehicles.iter_mut() {
            if v.just_spawned {
                v.set_velocity(VelocityLevel::Normal);
                v.just_spawned = false;
            }
        }
    }

    pub fn can_spawn(x: f32, y: f32, vehicles: &[Vehicle]) -> bool {
        let spawn_rect = Rect::from_center((x as i32, y as i32), SPAWN_W, SPAWN_H);
        for v in vehicles {
            if spawn_rect.has_intersection(v.future_rect(0.0)) {
                return false;
            }
        }
        true
    }
}

/// ------------------ Helpers ------------------

/// Time until car clears the central box
fn time_to_clear(v: &Vehicle) -> f32 {
    let exit_dist = match v.heading {
        Heading::North => v.y - INTERSECTION_MIN,
        Heading::South => INTERSECTION_MAX - v.y,
        Heading::East  => INTERSECTION_MAX - v.x,
        Heading::West  => v.x - INTERSECTION_MIN,
    };
    exit_dist.max(0.0) / v.vel_level.speed()
}

/// Time until car reaches the box
fn time_to_arrive(v: &Vehicle) -> f32 {
    let dist_to_box = match v.heading {
        Heading::North => v.y - INTERSECTION_MAX,
        Heading::South => INTERSECTION_MIN - v.y,
        Heading::East  => INTERSECTION_MIN - v.x,
        Heading::West  => v.x - INTERSECTION_MAX,
    };
    dist_to_box.max(0.0) / v.vel_level.speed()
}

/// Conflict resolver: priority car stays fast, loser slows if too early
fn resolve_time_based(priority: &mut Vehicle, loser: &mut Vehicle) {
    let t_clear = time_to_clear(priority);
    let t_arrive = time_to_arrive(loser);

    priority.set_velocity(VelocityLevel::Fast);

    if t_arrive < t_clear {
        loser.set_velocity(VelocityLevel::Slow);
    } else {
        loser.set_velocity(VelocityLevel::Fast);
    }
}

/// Route conflict matrix
fn routes_conflict(a: (Heading, Route), b: (Heading, Route)) -> bool {
    use Heading::*;
    use Route::*;
    let (h1, r1) = a;
    let (h2, r2) = b;

    if h1 == h2 { return false; }            // parallel
    if r1 == Right || r2 == Right { return false; } // rights always free

    // Opposite straights safe
    if (h1 == North && h2 == South || h1 == South && h2 == North)
        && r1 == Straight && r2 == Straight { return false; }
    if (h1 == East && h2 == West || h1 == West && h2 == East)
        && r1 == Straight && r2 == Straight { return false; }

//left from a heading doesnt conflict with straight from the heading of its right side
    if (h1 == North && h2 == West || h1 == West && h2 == North)
        && r1 == Left && r2 == Straight { return false; }
    if (h1 == South && h2 == East || h1 == East && h2 == South)
        && r1 == Left && r2 == Straight { return false; }
    if (h1 == East && h2 == North || h1 == North && h2 == East)
        && r1 == Left && r2 == Straight { return false; }
    if (h1 == West && h2 == South || h1 == South && h2 == West)
        && r1 == Left && r2 == Straight { return false; }

    true
}
