use rand::Rng;
use crate::vehicle::{Heading, Route};

pub fn random_route() -> Route {
    match rand::thread_rng().gen_range(0..3) {
        0 => Route::Left,
        1 => Route::Straight,
        _ => Route::Right,
    }
}

// road image is 800x800, intersection approx 100..700
// entry lanes (red circles) chosen here
pub fn spawn_pos_for(heading: Heading, route: Route) -> (f32, f32) {
    match heading {
        // From bottom going up
        Heading::North => {
            let x = match route {
                Route::Left => 425.0,     // left turn lane
                Route::Straight => 470.0, // straight lane
                Route::Right => 520.0,    // right turn lane
            };
            (x, 760.0)
        },

        // From top going down
        Heading::South => {
            let x = match route {
                Route::Left => 375.0,     // left turn lane (mirrored)
                Route::Straight => 330.0, // straight lane (mirrored)
                Route::Right => 280.0,    // right turn lane (mirrored)
            };
            (x, 40.0)
        },

        // From left going right
        Heading::East => {
            let y = match route {
                Route::Left => 425.0,     // left turn lane
                Route::Straight => 470.0, // straight lane
                Route::Right => 520.0,    // right turn lane
            };
            (40.0, y)
        },

        // From right going left
        Heading::West => {
            let y = match route {
                Route::Left => 375.0,     // left turn lane (mirrored)
                Route::Straight => 330.0, // straight lane (mirrored)
                Route::Right => 280.0,    // right turn lane (mirrored)
            };
            (760.0, y)
        },
    }
}
