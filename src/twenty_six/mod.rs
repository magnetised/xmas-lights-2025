use crate::display::Animate;
use crate::scroller::Scroller;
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
            sprites: vec![
                Box::new(Scroller::new(
                    vec![
                        Box::new(Scroller::new(
                            vec![fifteen::Fifteen::small(0, 0)],
                            0,
                            14,
                            -0.1,
                        )),
                        santa::Santa::ho_ho_ho(10, 0),
                    ],
                    5,
                    15,
                    -0.25,
                )),
                santa::Santa::new(0, 0),
            ],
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
}
