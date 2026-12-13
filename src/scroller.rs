use crate::display::{Animate, Point, Points};

pub struct Scroller {
    parts: Vec<Box<dyn Animate>>,
    x: i32,
    y: i32,
    s: f32,
    p: f32,
}

impl Scroller {
    pub fn new(parts: Vec<Box<dyn Animate>>, x: i32, y: i32, s: f32) -> Self {
        Self {
            parts,
            s,
            x,
            y,
            p: x as f32,
        }
    }
}

impl Animate for Scroller {
    fn step(&mut self) -> Points {
        self.p = self.p + self.s;
        self.parts
            .iter_mut()
            .flat_map(|part| part.step())
            .map(|p| Point {
                x: p.x + self.x + self.p.floor() as i32,
                y: p.y + self.y,
                ..p
            })
            .collect()
    }
    fn width(&self) -> usize {
        15
    }
    fn height(&self) -> usize {
        20
    }
    fn reset(&mut self) {
        self.p = self.x as f32;
    }
}
