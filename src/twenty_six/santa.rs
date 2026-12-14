use crate::animation::Animation;
use crate::cycle::Cycle;
use crate::display::{darken, rgba, Animate, Group, Rgba, Sprite, SpriteColour, BLACKA, WHITE};

#[rustfmt::skip]
const FRAME_0: [&str; 14] = [
    "     rrrrrr    ",
    "    rrrrrrrr   ",
    "   rrrrrrrrrr  ",
    "  rrrswwwwwww  ",
    "  rrwwwwsswwww ",
    "  rrwwsbssbsww ",
    " wwrwssssssssw ",
    "wwwwswrwwwrsw  ",
    "wwwwwwwrrrwwww ",
    " ww wwwwwwwww  ",
    "    wwwwwwwww  ",
    "     wwwwwww   ",
    "      wwwww    ",
    "       wwww    ",
];

const HO: [&str; 5] = [
    "xx xx  xxxx  xx",
    "xx xx xx  xx xx",
    "xxxxx xx  xx xx",
    "xx xx xx  xx   ",
    "xx xx  xxxx  xx",
];

const COLOURS: [SpriteColour; 5] = [
    (
        "r",
        Rgba {
            r: 213f32 / 255f32,
            g: 0f32,
            b: 0f32,
            a: 1.0,
        },
    ),
    ("w", WHITE),
    ("b", BLACKA),
    (
        "s",
        Rgba {
            r: 248f32 / 255f32,
            g: 195f32 / 255f32,
            b: 146f32 / 255f32,
            a: 1.0,
        },
    ),
    ("x", WHITE),
];

pub struct Santa {}

impl Santa {
    pub fn new(x: i32, y: i32) -> Box<dyn Animate> {
        Animation::new_with_frames(
            // &[&FRAME_0, &FRAME_1, &FRAME_2, &FRAME_1],
            &[&FRAME_0],
            &COLOURS,
            12,
            x,
            y,
        )
    }
    pub fn ho_ho_ho(x: i32, y: i32) -> Box<dyn Animate> {
        let ho = Sprite::new(&HO, &COLOURS);
        let w = ho.width() as i32 + 3;
        Group::new(vec![
            Cycle::new(ho.position(x + 0, 0), 12.0),
            Cycle::new(ho.position(x + w, 0), 66.0),
            Cycle::new(ho.position(x + w * 2, 0), 223.0),
        ])
    }
}
