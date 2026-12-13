use crate::display::{rgba, Animate, Group};
pub(crate) mod fifteen;
pub(crate) mod santa;

pub fn animation() -> Vec<Box<dyn Animate>> {
    vec![fifteen::Fifteen::small(0, 14), santa::Santa::new(0, 0)]
}
