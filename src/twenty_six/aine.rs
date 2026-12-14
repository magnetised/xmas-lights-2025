use crate::display::{Animate, Point, Points, Rgba, Sprite, SpriteColour};
use crate::scroller::Scroller;
use crate::steps::{Step, Steps};
use std::collections::HashSet;
use std::time::{Duration, Instant};

#[rustfmt::skip]
const HOLLY_TOP_RIGHT: [&str; 4] = [
    "  r ",
    " ggr",
    "ggg ",
    " g  ",
];

#[rustfmt::skip]
const HOLLY_TOP_LEFT: [&str; 4] = [
    " r  ",
    "rgg ",
    " ggg",
    "  g ",
];
#[rustfmt::skip]
const HOLLY_BTM_RIGHT: [&str; 4] = [
    " g  ",
    "ggg ",
    " ggr",
    "  r ",
];

#[rustfmt::skip]
const HOLLY_BTM_LEFT: [&str; 4] = [
    "  g ",
    " ggg",
    "rgg ",
    " r  ",
];

#[rustfmt::skip]
const FA_SM: [&str; 6] = [
    "xxxx  xxxxx",
    "x     x   x",
    "x     x   x",
    "xxxx  xxxxx",
    "x     x   x",
    "x     x   x",
];
#[rustfmt::skip]
const LA_SM: [&str; 6] = [
    "x     xxxxx",
    "x     x   x",
    "x     x   x",
    "x     xxxxx",
    "x     x   x",
    "xxxx  x   x",
];
#[rustfmt::skip]
const LA_HV: [&str; 6] = [
    "xx      xxxxx ",
    "xx     xx   xx",
    "xx     xx   xx",
    "xx     xxxxxxx",
    "xx     xx   xx",
    "xxxxx  xx   xx",
];
#[rustfmt::skip]
const LA_LNG: [&str; 6] = [
    "xx     xxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xx    xx                        xx",
    "xx    xx                        xx",
    "xx    xxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "xx    xx                        xx",
    "xxxxx xx                        xx",
];
#[rustfmt::skip]
const LLAA: [&str; 14] = [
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
];

const COLORS: [SpriteColour; 3] = [
    (
        "x",
        Rgba {
            r: 209f32 / 255f32,
            g: 0f32 / 255f32,
            b: 0f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "r",
        Rgba {
            r: 209f32 / 255f32,
            g: 0f32 / 255f32,
            b: 0f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "g",
        Rgba {
            r: 0f32 / 255f32,
            g: 209f32 / 255f32,
            b: 0f32 / 255f32,
            a: 1.0,
        },
    ),
];

fn offset(start_t: Instant, duration: Duration) -> f32 {
    let elapsed = start_t.elapsed();
    elapsed.as_secs_f32() % duration.as_secs_f32()
}

struct Word {
    start_t: Duration,
    end_t: Duration,
    sprites: Vec<Box<dyn Animate>>,
}

pub struct Aine {
    words: Vec<Word>,
    start_t: Instant,
    duration: Duration,
    active: HashSet<usize>,
}

const C: u64 = 1000;
const Q: u64 = C / 2;
const S: u64 = 500;

impl Aine {
    pub fn new() -> Box<dyn Animate> {
        let fa_sm = Sprite::new(&FA_SM, &COLORS);
        let la_sm = Sprite::new(&LA_SM, &COLORS);
        let la_hv = Sprite::new(&LA_HV, &COLORS);
        let la_lng = Sprite::new(&LA_LNG, &COLORS);
        let llaa = Sprite::new(&LLAA, &COLORS);
        let holly_tl = Sprite::new(&HOLLY_TOP_LEFT, &COLORS);
        let holly_tr = Sprite::new(&HOLLY_TOP_RIGHT, &COLORS);
        let holly_bl = Sprite::new(&HOLLY_BTM_LEFT, &COLORS);
        let holly_br = Sprite::new(&HOLLY_BTM_RIGHT, &COLORS);

        let steps = vec![
            Step {
                start_t: Duration::from_millis(0),
                end_t: Duration::from_millis(S),
                sprites: vec![],
            },
            Step {
                start_t: Duration::from_millis(S),
                end_t: Duration::from_millis(S + 3 * Q),
                sprites: vec![
                    Box::new(fa_sm.tint(Rgba {
                        r: 209f32 / 255f32,
                        g: 0f32 / 255f32,
                        b: 0f32 / 255f32,
                        a: 1.0,
                    })),
                    Box::new(holly_bl.position(0, 16)),
                    Box::new(holly_tr.position(11, 0)),
                ],
            },
            Step {
                start_t: Duration::from_millis(S + Q),
                end_t: Duration::from_millis(S + 3 * Q),
                sprites: vec![Box::new(
                    la_sm
                        .tint(Rgba {
                            r: 209f32 / 255f32,
                            g: 0f32 / 255f32,
                            b: 0f32 / 255f32,
                            a: 1.0,
                        })
                        .position(2, 7),
                )],
            },
            Step {
                start_t: Duration::from_millis(S + 2 * Q),
                end_t: Duration::from_millis(S + 3 * Q),
                sprites: vec![Box::new(
                    la_sm
                        .tint(Rgba {
                            r: 209f32 / 255f32,
                            g: 0f32 / 255f32,
                            b: 0f32 / 255f32,
                            a: 1.0,
                        })
                        .position(4, 14),
                )],
            },
            //
            Step {
                start_t: Duration::from_millis(S + 3 * Q),
                end_t: Duration::from_millis(S + 7 * Q),
                sprites: vec![
                    Box::new(
                        la_hv
                            .tint(Rgba {
                                r: 209f32 / 255f32,
                                g: 0f32 / 255f32,
                                b: 0f32 / 255f32,
                                a: 1.0,
                            })
                            .position(0, 3),
                    ),
                    Box::new(holly_tl.position(2, 0)),
                    Box::new(holly_bl.position(0, 16)),
                    Box::new(holly_br.position(11, 16)),
                ],
            },
            Step {
                start_t: Duration::from_millis(S + 4 * Q),
                end_t: Duration::from_millis(S + 7 * Q),
                sprites: vec![Box::new(Scroller::new(
                    vec![Box::new(la_lng.tint(Rgba {
                        r: 209f32 / 255f32,
                        g: 0f32 / 255f32,
                        b: 0f32 / 255f32,
                        a: 1.0,
                    }))],
                    0,
                    10,
                    -0.8,
                ))],
            },
            //
            Step {
                start_t: Duration::from_millis(S + 7 * Q),
                end_t: Duration::from_millis(S + 10 * Q),
                sprites: vec![
                    Box::new(
                        la_sm
                            .tint(Rgba {
                                r: 209f32 / 255f32,
                                g: 0f32 / 255f32,
                                b: 0f32 / 255f32,
                                a: 1.0,
                            })
                            .position(2, 1),
                    ),
                    Box::new(holly_bl.position(0, 16)),
                ],
            },
            Step {
                start_t: Duration::from_millis(S + 8 * Q),
                end_t: Duration::from_millis(S + 10 * Q),
                sprites: vec![Box::new(
                    la_sm
                        .tint(Rgba {
                            r: 209f32 / 255f32,
                            g: 209f32 / 255f32,
                            b: 0f32 / 255f32,
                            a: 1.0,
                        })
                        .position(2, 9),
                )],
            },
            //
            Step {
                start_t: Duration::from_millis(S + 10 * Q),
                end_t: Duration::from_millis(S + 12 * Q),
                sprites: vec![
                    Box::new(
                        llaa.tint(Rgba {
                            r: 209f32 / 255f32,
                            g: 0f32 / 255f32,
                            b: 0f32 / 255f32,
                            a: 1.0,
                        })
                        .position(0, 1),
                    ),
                    Box::new(holly_bl.position(0, 16)),
                    Box::new(holly_br.position(11, 16)),
                ],
            },
            Step {
                start_t: Duration::from_millis(S + 12 * Q),
                end_t: Duration::from_millis(S + 16 * Q),
                sprites: vec![
                    Box::new(
                        llaa.tint(Rgba {
                            r: 209f32 / 255f32,
                            g: 0f32 / 255f32,
                            b: 209f32 / 255f32,
                            a: 1.0,
                        })
                        .position(0, 6),
                    ),
                    Box::new(holly_tl.position(0, 0)),
                    Box::new(holly_tr.position(11, 0)),
                ],
            },
        ];

        Box::new(Steps::new(steps))
    }
}
