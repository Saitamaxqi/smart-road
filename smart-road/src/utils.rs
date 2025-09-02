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
pub fn spawn_pos_for(heading: Heading, _route: Route) -> (f32, f32) {
    match heading {
        // From bottom going up
        Heading::North => (520.0, 760.0), // center lane entering from south //425 left   //470 straight  //520 right

        // From top going down
        Heading::South => (520.0, 40.0),  // center lane entering from north

        // From left going right
        Heading::East  => (40.0, 520.0),  // center lane entering from west

        // From right going left
        Heading::West  => (760.0, 520.0), // center lane entering from east
    }
}
