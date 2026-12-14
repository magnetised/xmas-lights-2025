use crate::display::{hsv_to_rgb, Animate, HSVa, Point, Points, Sprite};

pub struct Cycle {
    points: Points,
    hue: f32,
    w: usize,
    h: usize,
}

impl Cycle {
    pub fn new(sprite: Sprite, hue: f32) -> Box<dyn Animate> {
        let points = sprite.render();
        Box::new(Self {
            points,
            hue,
            w: sprite.width(),
            h: sprite.height(),
        })
    }
}
impl Animate for Cycle {
    fn step(&mut self) -> Points {
        self.hue = (self.hue + 1.8) % 360.0;
        let hsva = HSVa {
            h: self.hue,
            s: 1.0,
            v: 1.0,
            a: 1.0,
        };
        let rgba = hsv_to_rgb(hsva);
        let p: Points = self
            .points
            .iter()
            .map(|p| Point { c: rgba, ..*p })
            .collect();
        return p;
    }
    fn width(&self) -> usize {
        self.w
    }
    fn height(&self) -> usize {
        self.h
    }
    fn reset(&mut self) {}
}
