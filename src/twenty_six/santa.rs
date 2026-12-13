use crate::animation::Animation;
use crate::display::{darken, rgba, Animate, Rgba, Sprite, SpriteColour, BLACKA, WHITE};
use crate::sleigh;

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
// #[rustfmt::skip]
// const FRAME_1: [&str; 13] = [
//     "       b   ",
//     "      o    ",
//     "     ooo   ",
//     "   o fff   ",
//     "   o bfb   ",
//     "    obbb w ",
//     " w  oooooww",
//     "w w ==x==ww",
//     "w   oooooww",
//     "wwwwwwwwwww",
//     " wwwwwwwww ",
//     "+  +    +  ",
//     " ++++++++++",
// ];
// #[rustfmt::skip]
// const FRAME_2: [&str; 13] = [
//     "           ",
//     "      ob   ",
//     "     ooo   ",
//     "  o  fff   ",
//     "   o bfb   ",
//     "    obbb w ",
//     " w  oooooww",
//     "w w ==x==ww",
//     "w   oooooww",
//     "wwwwwwwwwww",
//     " wwwwwwwww ",
//     "+  +    +  ",
//     " ++++++++++",
// ];

const COLOURS: [SpriteColour; 4] = [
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
}
