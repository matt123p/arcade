//! Artwork shared by the game and the store asset generator.
//! See LICENSE for the GPLv3 section 7(e) reservation of the name and logos.
use crate::canvas::*;

pub const PAPER: u32 = 0xfffae8;
pub const GOLD: u32 = 0xffda80;
pub const MINT: u32 = 0x69eed7;
pub const MUTED: u32 = 0xbacbe2;
pub const INK: u32 = 0x101f37;

pub const PINK: u32 = 0xff70af;
pub const VIOLET: u32 = 0x9a83ff;
pub const NIGHT: u32 = 0x100e26;

// Each row of a letter is a seven-bit mask. Draw the extrusion before the face
// so adjoining pixels form a solid stroke at any display scale.
pub fn marquee(c: &mut Canvas, letters: std::ops::Range<usize>) {
    const A: [u8; 7] = [28, 54, 99, 99, 127, 99, 99];
    const LETTERS: [[u8; 7]; 10] = [
        [127, 127, 28, 28, 28, 28, 28],
        [126, 126, 24, 24, 24, 126, 126],
        [99, 115, 123, 127, 111, 103, 99],
        [99, 99, 54, 28, 28, 28, 28],
        A,
        [126, 99, 99, 126, 120, 108, 102],
        [62, 99, 96, 96, 96, 99, 62],
        A,
        [124, 102, 99, 99, 99, 102, 124],
        [127, 96, 96, 126, 96, 96, 127],
    ];
    for i in letters {
        let letter = LETTERS[i];
        let x = 374. + 44. * i as f32 + if i >= 4 { 18. } else { 0. };
        let (top, mid, base, shadow) = if i < 4 {
            (0xfff9cf, 0xffdf72, 0xffb340, 0xba4268)
        } else {
            (0xe6fff9, 0x70ffe1, 0x35d7ea, 0x5556ce)
        };
        for (dy, expand) in [(8., 2.), (5., 0.), (0., 0.)] {
            for (row, bits) in letter.iter().enumerate() {
                let color = if expand > 0. {
                    0x080720
                } else if dy > 0. {
                    shadow
                } else {
                    [top, mid, mid, mid, base, base, base][row]
                };
                for col in 0..7 {
                    if bits & (64 >> col) != 0 {
                        c.fill(
                            &rounded(
                                x + col as f32 * 5.5 - expand,
                                41. + row as f32 * 8. + dy - expand,
                                5.5 + 2. * expand,
                                8. + 2. * expand,
                                0.,
                            ),
                            color,
                            255,
                        );
                    }
                }
            }
        }
    }
}

// A pair of tabletop arcade cabinets flank the music controls.
pub fn cabinet(c: &mut Canvas, x: f32, y: f32, trim: u32, side: u32) {
    let t = c.t;
    c.t = t.pre_translate(x, y);
    let block = |c: &mut Canvas, u: f32, v: f32, w: f32, h: f32, col| {
        c.fill(&rounded(u, v, w, h, 0.), col, 255)
    };
    let dark = 0x090922;
    block(c, -44., 107., 88., 6., dark);
    block(c, -36., 6., 72., 101., dark);
    block(c, -40., 0., 80., 24., side);
    block(c, -40., 0., 80., 19., trim);
    block(c, -34., 5., 68., 9., dark);
    for i in 0..5 {
        block(c, -27. + i as f32 * 12., 7., 6., 5., 0x594057);
    }
    for dx in [-36., 30.] {
        block(c, dx, 24., 6., 42., trim);
    }
    block(c, -26., 27., 52., 32., 0x252153);
    block(c, -40., 66., 80., 13., trim);
    block(c, -40., 79., 80., 5., side);
    block(c, -24., 60., 4., 9., PAPER);
    block(c, -27., 55., 10., 9., 0xff536e);
    block(c, -25., 56., 4., 3., PAPER);
    block(c, 9., 62., 8., 5., GOLD);
    block(c, 22., 62., 8., 5., PINK);
    block(c, -30., 84., 60., 20., side);
    block(c, -8., 88., 16., 13., dark);
    block(c, -4., 91., 8., 3., GOLD);
    c.t = t;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn icon(scale: u32) -> tiny_skia::Pixmap {
    let mut icon = Canvas::new(128, 128, scale);
    cabinet(&mut icon, 64., 7., MINT, 0x236ba2);
    // Freeze the launcher's animated lights with a wider smile for small icons.
    for (i, light) in [0xb57548, GOLD, PAPER, GOLD, 0xb57548]
        .into_iter()
        .enumerate()
    {
        icon.fill(&rounded(37. + i as f32 * 12., 14., 6., 5., 0.), light, 255);
    }
    for x in [53., 75.] {
        icon.fill(&rounded(x - 3.5, 38., 7., 13., 3.5), MINT, 255);
    }
    icon.line(
        &[(56., 54.), (59., 57.), (69., 57.), (72., 54.)],
        4.,
        MINT,
        255,
    );
    icon.img
}
