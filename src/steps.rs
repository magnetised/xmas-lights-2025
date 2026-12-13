use crate::display::{Animate, Point, Points, Rgba, Sprite, SpriteColour};
use std::collections::HashSet;
use std::time::{Duration, Instant};

fn offset(start_t: Instant, duration: Duration) -> f32 {
    let elapsed = start_t.elapsed();
    elapsed.as_secs_f32() % duration.as_secs_f32()
}

pub struct Step {
    pub start_t: Duration,
    pub end_t: Duration,
    pub sprites: Vec<Box<dyn Animate>>,
}

pub struct Steps {
    steps: Vec<Step>,
    start_t: Instant,
    duration: Duration,
    active: HashSet<usize>,
}

impl Steps {
    pub fn new(steps: Vec<Step>) -> Self {
        let duration = steps.iter().map(|s| s.end_t).max().unwrap();

        Self {
            steps,
            start_t: Instant::now(),
            duration,
            active: HashSet::new(),
        }
    }
}

impl Animate for Step {
    fn step(&mut self) -> Points {
        self.sprites
            .iter_mut()
            .flat_map(|part| part.step())
            .collect()
    }
    fn width(&self) -> usize {
        15
    }
    fn height(&self) -> usize {
        20
    }
    fn reset(&mut self) {
        self.sprites.iter_mut().for_each(|s| s.reset());
    }
}
impl Animate for Steps {
    fn step(&mut self) -> Points {
        let t = offset(self.start_t, self.duration);
        let mut active = HashSet::new();
        let mut points = Points::new();
        for (i, w) in self.steps.iter_mut().enumerate() {
            if w.start_t.as_secs_f32() <= t && t < w.end_t.as_secs_f32() {
                // newly active: was not active on the previous step
                if !self.active.contains(&i) {
                    w.reset();
                }
                active.insert(i);
                points.extend(w.step());
            }
        }
        self.active = active;
        points
    }
    fn width(&self) -> usize {
        15
    }
    fn height(&self) -> usize {
        20
    }
    fn reset(&mut self) {
        self.start_t = Instant::now();
    }
}
