use crate::display::{rgba, Animate, Group};

pub fn display_2026() -> Vec<Box<dyn Animate>> {
    use crate::twenty_six::fifteen;
    use crate::twenty_six::santa;
    vec![fifteen::Fifteen::small(0, 14), santa::Santa::new(0, 0)]
}

pub fn display_2025() -> Vec<Box<dyn Animate>> {
    use crate::present;
    use crate::reindeer;
    use crate::santa;
    use crate::seventeen;
    use crate::sleigh;
    use crate::snow;
    use crate::snowman;
    use crate::star;
    use crate::train;
    use crate::train::board;
    use crate::tree;

    vec![
        // star::Star::new(10, 0),
        // snowflake::Snowflake::new(),
        train::Train::new(
            vec![
                board(reindeer::Reindeer::rudolf(0, 0), 0, -1),
                board(reindeer::Reindeer::new(0, 0), 11, 0),
                board(reindeer::Reindeer::new(0, 0), 22, -1),
                board(reindeer::Reindeer::new(0, 0), 33, 0),
                board(santa::Santa::new(0, 0), 44, -3),
                board(
                    sleigh::Sleigh::new(
                        Group::new(vec![
                            present::Present::large(
                                2,
                                0,
                                rgba(0.0, 0.0, 0.6, 1.0),
                                rgba(0.6, 0.6, 0.0, 1.0),
                            ),
                            present::Present::small(
                                4,
                                -3,
                                rgba(0.0, 0.6, 0.0, 1.0),
                                rgba(0.6, 0.6, 0.6, 1.0),
                            ),
                            present::Present::small(
                                8,
                                2,
                                rgba(0.6, 0.3, 0.1, 1.0),
                                rgba(0.6, 0.0, 0.6, 1.0),
                            ),
                        ]),
                        0,
                        0,
                    ),
                    56,
                    1,
                ),
                board(sleigh::Sleigh::new(tree::Tree::new(0, 0), -2, 0), 71, -6),
                board(
                    sleigh::Sleigh::new(snowman::Snowman::new(0, 0), -2, 0),
                    83,
                    -6,
                ),
            ],
            8,
            10,
        ),
        seventeen::Seventeen::stripy(0, 0),
        snow::Snow::new(1, 5),
        snow::Snow::new(2, 8),
        // tree::Tree::new(7, 12),
        // present::Present::large(1, 15, rgba(0.8, 0.0, 0.0, 1.0), rgba(0.8, 0.8, 0.0, 1.0)),
        // present::Present::small(3, 12, rgba(0.0, 0.8, 0.0, 1.0), rgba(0.8, 0.8, 0.8, 1.0)),
        // present::Present::small(6, 17, rgba(0.8, 0.5, 0.3, 1.0), rgba(0.8, 0.0, 0.8, 1.0)),
        // square::Square::new(6, 14),
        // seventeen::Seventeen::large(2, 3),
        snow::Snow::new(3, 15),
        snow::Snow::new(4, 25),
        star::Star::sprinkle(15),
    ]
}
