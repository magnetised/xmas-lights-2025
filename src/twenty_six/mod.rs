use crate::display::{Animate, Group};
use crate::snow;
use crate::star;
use crate::steps::{Step, Steps};
use std::time::Duration;
pub(crate) mod aine;
pub(crate) mod fifteen;
pub(crate) mod lia;
pub(crate) mod santa;

pub fn animation() -> Vec<Box<dyn Animate>> {
    let steps = vec![
        Step {
            start_t: Duration::from_millis(0),
            end_t: Duration::from_millis(10_000),
            sprites: vec![fifteen::Fifteen::small(0, 14), santa::Santa::new(0, 0)],
        },
        Step {
            start_t: Duration::from_millis(10_000),
            end_t: Duration::from_millis(20_000),
            sprites: vec![lia::Lia::stripy(0, 0)],
        },
        Step {
            start_t: Duration::from_millis(20_000),
            end_t: Duration::from_millis(37_000),
            sprites: vec![aine::Aine::new()],
        },
    ];
    vec![Box::new(Steps::new(steps))]
    // vec![
    //     Steps::new
    //     // Group::new(vec![
    //     //     fifteen::Fifteen::small(0, 14),
    //     //     santa::Santa::new(0, 0),
    //     //     snow::Snow::new(1, 5),
    //     //     snow::Snow::new(2, 8),
    //     //     snow::Snow::new(3, 15),
    //     //     snow::Snow::new(4, 25),
    //     // ]),
    //     // Group::new(vec![
    //     //     lia::Lia::stripy(0, 0),
    //     //     // snow::Snow::new(1, 5),
    //     //     // snow::Snow::new(2, 8),
    //     //     // snow::Snow::new(3, 15),
    //     //     // snow::Snow::new(4, 25),
    //     // ]),
    //     Group::new(vec![
    //         // star::Star::sprinkle(10),
    //         aine::Aine::new(),
    //         // snow::Snow::new(1, 5),
    //         // snow::Snow::new(2, 8),
    //         // snow::Snow::new(3, 15),
    //         // snow::Snow::new(4, 25),
    //     ]),
    // ]
    // vec![
    //     fifteen::Fifteen::small(0, 14),
    //     // santa::Santa::new(0, 0),
    //     lia::Lia::stripy(0, 0),
    //     snow::Snow::new(1, 5),
    //     snow::Snow::new(2, 8),
    //     // tree::Tree::new(7, 12),
    //     // present::Present::large(1, 15, rgba(0.8, 0.0, 0.0, 1.0), rgba(0.8, 0.8, 0.0, 1.0)),
    //     // present::Present::small(3, 12, rgba(0.0, 0.8, 0.0, 1.0), rgba(0.8, 0.8, 0.8, 1.0)),
    //     // present::Present::small(6, 17, rgba(0.8, 0.5, 0.3, 1.0), rgba(0.8, 0.0, 0.8, 1.0)),
    //     // square::Square::new(6, 14),
    //     // seventeen::Seventeen::large(2, 3),
    //     snow::Snow::new(3, 15),
    //     snow::Snow::new(4, 25),
    // ]
}
