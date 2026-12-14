use crate::display::{hsv_to_rgb, Animate, Group, HSVa, Point, Points, Rgba, Sprite, SpriteColour};

#[rustfmt::skip]
const LARGE: [&str; 20] = [
    "111111111111122", //
    "111111112222222", //
    "111122222222222",
    "222223333333333",
    "333333444444443",
    "334456655565553",
    "344566656666653",
    "345676556777653",
    "345676556766653",
    "346676556777653",
    "346676556667663",
    "346676566777663",
    "345666556666653",
    "334555555555543",
    "234444444444443",
    "223333333333333",
    "222222333322222", //
    "122222222222221",
    "111122222221111", //
    "111111122111111",//
];

#[rustfmt::skip]
const STRIPY_1: [&str; 20] = [
    "1111111111111  ",   
    "11111111       ",   
    "1111           ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "1             1",
    "1111       1111",   
    "1111111  111111",  
];
#[rustfmt::skip]
const STRIPY_2: [&str; 20] = [
    "             22",   
    "        2222222",   
    "    22222222222",
    "22222          ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "2              ",
    "22             ",
    "222222    22222",   
    " 2222222222222 ",
    "    2222222    ",   
    "       22      ",  
];

#[rustfmt::skip]
const STRIPY_3: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "     3333333333",
    "333333        3",
    "33            3",
    "3             3",
    "3             3",
    "3             3",
    "3             3",
    "3             3",
    "3             3",
    "3             3",
    "33            3",
    " 3            3",
    "  3333333333333",
    "      3333     ",   
    "               ",
    "               ",
    "               ",
];
#[rustfmt::skip]
const STRIPY_4: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "               ",
    "      44444444 ",
    "  44           ",
    " 44            ",
    " 4             ",
    " 4             ",
    " 4             ",
    " 4             ",
    " 4             ",
    " 4             ",
    "  4          4 ",
    "  444444444444 ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
];
#[rustfmt::skip]
const STRIPY_5: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "    5  555 555 ",
    "   5   5     5 ",
    "  5   55     5 ",
    "  5   55     5 ",
    "      55     5 ",
    "      55       ",
    "      5        ",
    "  5   55     5 ",
    "   5555555555  ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
];
#[rustfmt::skip]
const STRIPY_6: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "     66   6    ",
    "    666 66666  ",
    "   6 6  6   6  ",
    "   6 6  6 666  ",
    "  66 6  6   6  ",
    "  66 6  666 66 ",
    "  66 6 66   66 ",
    "   666  66666  ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
];
#[rustfmt::skip]
const STRIPY_7: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "    7    777   ",
    "    7    7     ",
    "    7    777   ",
    "    7      7   ",
    "    7    777   ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
];
#[rustfmt::skip]
const NUMBER_7: [&str; 20] = [
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "    x    xxx   ",
    "    x    x     ",
    "    x    xxx   ",
    "    x      x   ",
    "    x    xxx   ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
    "               ",
];
#[rustfmt::skip]
const BORDER: [&str; 8] = [
    "..........",
    ".        .",
    ".        .",
    ".        .",
    ".        .",
    ".        .",
    ".        .",
    "..........",

];

const BLUES: [Rgba; 7] = [
    Rgba {
        r: 209f32 / 255f32,
        g: 255f32 / 255f32,
        b: 249f32 / 255f32,
        a: 1.0,
    },
    Rgba {
        r: 135f32 / 255f32,
        g: 255f32 / 255f32,
        b: 255f32 / 255f32,
        a: 1.0,
    },
    Rgba {
        r: 66f32 / 255f32,
        g: 179f32 / 255f32,
        b: 227f32 / 255f32,
        a: 1.0,
    },
    Rgba {
        r: 26f32 / 255f32,
        g: 122f32 / 255f32,
        b: 186f32 / 255f32,
        a: 1.0,
    },
    Rgba {
        r: 22f32 / 255f32,
        g: 76f32 / 255f32,
        b: 138f32 / 255f32,
        a: 1.0,
    },
    Rgba {
        r: 15f32 / 255f32,
        g: 45f32 / 255f32,
        b: 89f32 / 255f32,
        a: 1.0,
    },
    Rgba {
        r: 9f32 / 255f32,
        g: 23f32 / 255f32,
        b: 38f32 / 255f32,
        a: 1.0,
    },
];
const COLOURS: [SpriteColour; 8] = [
    (
        "1",
        Rgba {
            r: 209f32 / 255f32,
            g: 255f32 / 255f32,
            b: 249f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "2",
        Rgba {
            r: 135f32 / 255f32,
            g: 255f32 / 255f32,
            b: 255f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "3",
        Rgba {
            r: 66f32 / 255f32,
            g: 179f32 / 255f32,
            b: 227f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "4",
        Rgba {
            r: 26f32 / 255f32,
            g: 122f32 / 255f32,
            b: 186f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "5",
        Rgba {
            r: 22f32 / 255f32,
            g: 76f32 / 255f32,
            b: 138f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "6",
        Rgba {
            r: 15f32 / 255f32,
            g: 45f32 / 255f32,
            b: 89f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "7",
        Rgba {
            r: 9f32 / 255f32,
            g: 23f32 / 255f32,
            b: 38f32 / 255f32,
            a: 1.0,
        },
    ),
    (
        "x",
        Rgba {
            r: 255f32 / 255f32,
            g: 0f32 / 255f32,
            b: 0f32 / 255f32,
            a: 1.0,
        },
    ),
];

pub struct Lia {
    points: Points,
    hue: f32,
    index: f32,
    w: usize,
    h: usize,
}

impl Lia {
    // pub fn large(x: i32, y: i32) -> Box<Self> {
    //     let sprite = Sprite::new(&LARGE, &COLOURS);
    //     Box::new(Lia {
    //         points: sprite.render_at(x, y),
    //         hue: 0.0,
    //         w: sprite.w,
    //         h: sprite.h,
    //     })
    // }
    pub fn stripy(x: i32, y: i32) -> Box<dyn Animate> {
        let sprite_1 = Sprite::new(&STRIPY_1, &COLOURS);
        let sprite_2 = Sprite::new(&STRIPY_2, &COLOURS);
        let sprite_3 = Sprite::new(&STRIPY_3, &COLOURS);
        let sprite_4 = Sprite::new(&STRIPY_4, &COLOURS);
        let sprite_5 = Sprite::new(&STRIPY_5, &COLOURS);
        let sprite_6 = Sprite::new(&STRIPY_6, &COLOURS);
        let sprite_7 = Sprite::new(&STRIPY_7, &COLOURS);
        let number = Sprite::new(&NUMBER_7, &COLOURS);

        Group::new(vec![
            Box::new(Lia {
                points: sprite_1.render_at(x, y),
                hue: 0.0,
                index: 0.0,
                w: sprite_1.w,
                h: sprite_1.h,
            }),
            Box::new(Lia {
                points: sprite_2.render_at(x, y),
                hue: 45.0,
                index: 1.0,
                w: sprite_2.w,
                h: sprite_2.h,
            }),
            Box::new(Lia {
                points: sprite_3.render_at(x, y),
                hue: 90.0,
                index: 2.0,
                w: sprite_3.w,
                h: sprite_3.h,
            }),
            Box::new(Lia {
                points: sprite_4.render_at(x, y),
                hue: 135.0,
                index: 3.0,
                w: sprite_4.w,
                h: sprite_4.h,
            }),
            Box::new(Lia {
                points: sprite_5.render_at(x, y),
                hue: 180.0,
                index: 4.0,
                w: sprite_5.w,
                h: sprite_5.h,
            }),
            Box::new(Lia {
                points: sprite_6.render_at(x, y),
                hue: 225.0,
                index: 5.0,
                w: sprite_6.w,
                h: sprite_6.h,
            }),
            Box::new(number),
            // Box::new(Lia {
            //     points: sprite_7.render_at(x, y),
            //     hue: 270.0,
            //     index: 6.0,
            //     w: sprite_7.w,
            //     h: sprite_7.h,
            // }),
        ])
    }
}

impl Animate for Lia {
    fn step(&mut self) -> Points {
        self.hue = (self.hue + 1.8) % 360.0;
        self.index = (self.index + 0.10) % (BLUES.len() as f32);
        let p: Points = self
            .points
            .iter()
            .map(|p| Point {
                c: BLUES[(BLUES.len() - 1) - self.index.floor() as usize],
                ..*p
            })
            .collect();
        return p;
    }
    // fn step(&mut self) -> Points {
    //     self.hue = (self.hue + 1.8) % 360.0;
    //     let hsva = HSVa {
    //         h: self.hue,
    //         s: 1.0,
    //         v: 1.0,
    //         a: 1.0,
    //     };
    //     let rgba = hsv_to_rgb(hsva);
    //     let p: Points = self
    //         .points
    //         .iter()
    //         .map(|p| Point { c: rgba, ..*p })
    //         .collect();
    //     return p;
    // }
    fn width(&self) -> usize {
        self.w
    }
    fn height(&self) -> usize {
        self.h
    }
    fn reset(&mut self) {}
}
