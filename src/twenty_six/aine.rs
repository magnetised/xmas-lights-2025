use crate::display::{Animate, Points, Rgba, Sprite, SpriteColour};
use std::vec::IntoIter;

#[rustfmt::skip]
const FA1: [&str; 20] = [
    "xxxx  xxxxx    ",
    "x     x   x    ",
    "x     x   x    ",
    "xxxx  xxxxx    ",
    "x     x   x    ",
    "x     x   x    ",
    "               ",
    "  x     xxxxx  ",
    "  x     x   x  ",
    "  x     x   x  ",
    "  x     xxxxx  ",
    "  x     x   x  ",
    "  xxxx  x   x  ",
    "               ",
    "    x     xxxxx",
    "    x     x   x",
    "    x     x   x",
    "    x     xxxxx",
    "    x     x   x",
    "    xxxx  x   x",
];
#[rustfmt::skip]
const LA1: [&str; 6] = [
    "xx      xxxxx ",
    "xx     xx   xx",
    "xx     xx   xx",
    "xx     xxxxxxx",
    "xx     xx   xx",
    "xxxxx  xx   xx",
];
#[rustfmt::skip]
const LA2: [&str; 6] = [
    "xx     xxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xx    xx                        xx",
    "xx    xx                        xx",
    "xx    xxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xx    xx                        xx",
    "xxxxx xx                        xx",
];
#[rustfmt::skip]
const LLAA: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "xx      xxxxxx ",
    "xx     xx    xx",
    "xx     xx    xx",
    "xx     xx    xx",
    "xx     xx    xx",
    "xx     xx    xx",
    "xx     xxxxxxxx",
    "xx     xxxxxxxx",
    "xx     xx    xx",
    "xx     xx    xx",
    "xx     xx    xx",
    "xx     xx    xx",
    "xxxxxx xx    xx",
    "xxxxxx xx    xx",
    "               ",
    "               ",
    "               ",
];
