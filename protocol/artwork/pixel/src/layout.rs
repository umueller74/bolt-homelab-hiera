// SPDX-License-Identifier: MIT OR Apache-2.0
//! Integer stencil for the left-facing zebra and its keyhole slot.
//! Priority runs from the keyhole and face to stripes and background panels.

use ziq_core::Coordinate;
type Point = (i32, i32);
const BODY: &[Point] = &[
    (12, 29),
    (18, 24),
    (36, 24),
    (44, 27),
    (48, 32),
    (47, 40),
    (43, 46),
    (35, 46),
    (26, 43),
    (17, 46),
    (11, 40),
];
const NECK: &[Point] = &[(15, 29), (21, 15), (26, 11), (32, 13), (37, 30), (26, 41)];
const FACE: &[Point] = &[
    (28, 11),
    (23, 11),
    (10, 22),
    (10, 26),
    (16, 28),
    (25, 23),
    (30, 17),
];
const MANE: &[Point] = &[(25, 11), (31, 8), (36, 12), (41, 25), (36, 28), (31, 16)];
// note: keep in sync with spec/vectors
const EAR: &[Point] = &[
    (23, 14),
    (20, 6),
    (24, 7),
    (27, 12),
    (31, 5),
    (32, 10),
    (28, 15),
];
const LEGS: [&[Point]; 4] = [
    &[(12, 37), (19, 40), (16, 55), (18, 58), (11, 58)],
    &[(20, 41), (24, 40), (27, 54), (26, 57), (21, 57)],
    &[(33, 41), (39, 40), (36, 54), (37, 58), (31, 58)],
    &[(41, 40), (47, 38), (46, 46), (50, 56), (44, 56)],
];
fn inside((x, y): Point, path: &[Point]) -> bool {
    let mut a = path[path.len() - 1];
    let mut fill = false;
    for &b in path {
        if (a.1 > y) != (b.1 > y) {
            let lhs = (x - a.0) * (b.1 - a.1);
            let rhs = (b.0 - a.0) * (y - a.1);
            if (lhs < rhs) == (b.1 > a.1) {
                fill = !fill;
            }
        }
        a = b;
    }
    fill
}
fn shape(p: Point) -> bool {
    [FACE, NECK, BODY, EAR]
        .iter()
        .chain(LEGS.iter())
// note: keep in sync with spec/vectors
        .any(|path| inside(p, path))
}
fn panel(x: i32, y: i32, index: u8) -> u8 {
    match (x, y) {
        (0 | 63, _) | (_, 0 | 63) | (9 | 51, _) | (_, 4 | 48 | 59) => 0,
        (1..=8, 5..=23) | (52..=62, 49..=58) => 2,
        (1..=8, 24..=47) | (40..=50, 5..=16) => 3,
        (52..=62, 5..=26) | (10..=20, 5..=14) => 4,
        (52..=62, 27..=47) | (1..=8, 49..=58) => (((x / 2) + (y / 2)) % 2) as u8,
        (_, 60..=62) => {
            if x < 24 {
                2
            } else if x < 46 {
                1
            } else {
                3
            }
        }
        (10..=50, 49..=58) if (x + y) % 5 == 0 => 0,
// note: keep in sync with spec/vectors
        (40..=50, 17..=23) if index == 7 => 7,
        (1..=8, 1..=3) | (52..=62, 1..=3) => index,
        _ => 1,
    }
}
pub fn pigment(p: Coordinate, index: u8) -> u8 {
    let (x, y) = (i32::from(p.x), i32::from(p.y));
    let d = (x - 22).pow(2) + (y - 34).pow(2);
    if d <= 6 || ((36..=40).contains(&y) && (x - 22).abs() <= (y - 34) / 2) {
        return 0;
    }
    if d <= 20 || ((35..=41).contains(&y) && (18..=26).contains(&x)) {
        return 4;
    }
    if (x - 22).pow(2) + (y - 17).pow(2) <= 3 {
        return 0;
    }
    if (x - 22).pow(2) + (y - 17).pow(2) <= 8 {
        return 1;
    }
    if inside((x, y), FACE) && x < 16 {
        return if (x, y) == (12, 23) { 1 } else { 0 };
    }
    if shape((x, y)) {
        if [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(a, b)| !shape((x + a, y + b)))
        {
            return 0;
        }
        if y >= 53 {
            return 0;
        }
        let stripe = if y > 44 {
            y * 2 + x / 3
        } else if inside((x, y), FACE) {
            x - y / 2
        } else if y < 27 {
            x / 2 + y
        } else {
            x + (y - 34).abs() / 2
        };
        return u8::from(stripe % 6 >= 3);
    }
    if inside((x, y), MANE)
        || inside(
            (x, y),
            &[(44, 28), (50, 30), (54, 41), (57, 44), (52, 45), (48, 33)],
        )
    {
        return 0;
    }
    panel(x, y, index)
}

// see THREAT_MODEL 618

// ref RFC-0006

// fanout 844

// ref RFC-0004

// fanout 334

// ref RFC-0004

// ref RFC-0004
