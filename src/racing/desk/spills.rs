use super::*;
use crate::racing::hazards::spill_outline;
use crate::racing::{hazards::Surface, tracks::Location};
use glam::Vec2;
const Y: f32 = 644.;
fn slot(i: usize) -> f32 {
    140. + 280. * i as f32
}
pub fn draw(scene: &mut Scene, location: Location, area: Surface, pos: Vec2, dir: Vec2) {
    let i = location.surfaces().iter().position(|&s| s == area).unwrap();
    let center = pos + dir * 76.;
    let size = vec2(264., 148.);
    if location == Location::Beach && matches!(area, Surface::Sand | Surface::Dune) {
        scene.circuit_sprite_tinted(center, dir, vec2(slot(i), Y), size, sand_tint);
    } else {
        scene.circuit_sprite(center, dir, vec2(slot(i), Y), size);
    }
}
pub fn paint(c: &mut Canvas, location: Location) {
    let base = c.t;
    for (i, &area) in location.surfaces().iter().enumerate() {
        c.t = base.pre_translate(slot(i) - 76., Y);
        spill(c, area, location);
    }
    c.t = base;
}
// Local origin is the driveable patch. The kerb crosses x = 39..49.
fn spill(c: &mut Canvas, area: Surface, location: Location) {
    use Surface::*;
    let (color, edge) = match area {
        Sand | Dune => return bank(c, area == Dune, location == Location::Space),
        Chalk => return drawing(c, location),
        Oil => (0x111328, 0x69608e),
        Coffee => (0x864220, 0xb86a34),
        Juice => (0xf28a0c, 0xffce40),
        Paint(rgb) => (rgb, 0xffffff),
        Water => (0x118bc5, 0x73e4ff),
        Syrup => (0xe88519, 0xffcf53),
        Chocolate => (0x77352c, 0xd68a52),
    };
    let pool = path(spill_outline(), true);
    let t = c.t;
    c.t = t.pre_translate(1., 2.);
    c.fill(&pool, INK, 96);
    c.t = t;
    if area == Coffee {
        c.gradient(
            &pool,
            -46.,
            43.,
            &[
                (0., 0xb7642e),
                (0.26, color),
                (0.83, 0x6f321e),
                (1., 0x913f20),
            ],
        );
    } else {
        c.fill(&pool, color, 248);
    }
    c.stroke(&pool, 1.4, edge, 151);
    for (x, y, r) in [
        (-37., -29., 4.),
        (-45., -20., 2.),
        (32., 34., 4.),
        (41., 28., 2.5),
        (-30., 35., 3.),
        (49., -24., 3.),
    ] {
        c.dot(x, y, r, color, 255);
        c.dot(x - 1., y - 1., r * 0.35, PAPER, 166);
    }
    c.line(
        &[(-13., -36.), (-10., -39.), (-5., -40.), (-2., -39.)],
        2.,
        PAPER,
        154,
    );
    c.line(&[(-37., 6.), (-37., 2.), (-34., -3.)], 2., PAPER, 115);
    c.line(
        &[(32., -8.), (40., -7.), (48., -9.), (55., -6.)],
        1.5,
        PAPER,
        127,
    );
    c.line(&[(-10., 32.), (-7., 35.), (-2., 37.)], 1.6, PAPER, 112);
    match area {
        Coffee | Paint(_) => {
            // Orthographic renders of the hollow vessels, including their
            // contact shadows and the liquid rolling over the lower lip.
            let bytes: &[u8] = match area {
                Coffee => include_bytes!("../../../assets/rally-mug.png"),
                Paint(0x70ed4c) => include_bytes!("../../../assets/rally-green.png"),
                Paint(0xffb912) => include_bytes!("../../../assets/rally-gold.png"),
                _ => include_bytes!("../../../assets/rally-pink.png"),
            };
            let vessel = Pixmap::decode_png(bytes).unwrap();
            c.img.draw_pixmap(
                0,
                0,
                vessel.as_ref(),
                &tiny_skia::PixmapPaint::default(),
                c.t.pre_translate(44., -73.).pre_scale(0.5, 0.5),
                None,
            );
        }
        Juice => {
            c.fill(&rounded(94., -29., 79., 65., 4.), INK, 90);
            c.fill(&rounded(91., -32., 79., 63., 3.), 0xffab22, 255);
            c.poly(&[(91., -32.), (73., -17.), (73., 15.), (91., 31.)], PAPER);
            c.poly(&[(91., -32.), (91., 31.), (78., 0.)], 0xffd465);
            c.poly(
                &[(91., 31.), (170., 31.), (170., 17.), (91., 17.)],
                0xe8621a,
            );
            c.line(&[(92., -28.), (168., -28.)], 5., PAPER, 193);
            c.dot(132., -3., 21., PAPER, 255);
            c.dot(132., -3., 18., 0xff7612, 255);
            for i in 0..8 {
                let u = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * 16.;
                c.line(&[(132., -3.), (132. + u.x, -3. + u.y)], 1.5, PAPER, 223);
            }
            c.poly(
                &[(144., -16.), (156., -23.), (154., -13.), (145., -11.)],
                0x398455,
            );
            c.fill(&rounded(68., -9., 10., 19., 3.), PAPER, 255);
            c.line(&[(62., 3.), (71., 3.)], 9., color, 255);
        }
        Water => {
            for y in [-11., 4., 19.] {
                c.line(
                    &[(-20., y), (-11., y - 5.), (-2., y), (7., y - 5.), (16., y)],
                    3.,
                    0x88efff,
                    224,
                );
            }
            let glass = path(&[(76., -21.), (126., -15.), (126., 15.), (76., 21.)], true);
            c.fill(&glass, 0xc8f3ff, 148);
            c.stroke(&glass, 3., 0xe5fdff, 255);
            c.poly(
                &[(76., -3.), (112., 5.), (121., 2.), (121., 12.), (76., 18.)],
                0x48c6fa,
            );
            c.line(&[(85., -14.), (118., -10.)], 3., PAPER, 231);
            c.line(&[(121., -14.), (121., 14.)], 2., PAPER, 213);
            lip(c, 76., 0x73e4ff, 0xe0ffff);
        }
        Oil => {
            for (i, col) in [0x9656d9, 0x497ce7, 0x34e3cd, 0xffc966]
                .into_iter()
                .enumerate()
            {
                let y = i as f32 * 4. - 11.;
                c.line(
                    &[(-26., y + 3.), (-15., y - 3.), (6., y + 4.), (21., y - 2.)],
                    3.5,
                    col,
                    164,
                );
            }
            c.line(&[(63., -2.), (87., -12.), (99., -12.)], 11., INK, 255);
            c.line(&[(63., -5.), (87., -15.), (99., -15.)], 3., 0xb0b8ca, 255);
            c.stroke(&rounded(106., -29., 19., 21., 5.), 6., 0xd32c3b, 255);
            c.fill(&rounded(87., -19., 43., 43., 6.), 0x952337, 255);
            c.fill(&rounded(87., -19., 43., 37., 6.), 0xf9483b, 255);
            c.dot(108., 4., 8., INK, 255);
            c.poly(&[(100., 4.), (108., -12.), (116., 4.)], INK);
            c.dot(105., 5., 2., PAPER, 255);
        }
        Chocolate | Syrup => {
            c.fill(&rounded(88., -30., 82., 67., 13.), INK, 95);
            c.fill(&rounded(84., -34., 82., 67., 13.), 0x703724, 255);
            c.fill(&rounded(98., -33., 58., 65., 4.), PAPER, 255);
            c.fill(&rounded(102., -28., 50., 51., 4.), color, 255);
            c.line(&[(107., -22.), (146., -22.)], 4., PAPER, 140);
            c.line(&[(123., -5.), (132., -5.)], 14., PAPER, 200);
            lip(c, 82., color, 0xffd89c);
            c.line(&[(80., 7.), (67., 2.), (58., 0.)], 8., color, 255);
        }
        _ => unreachable!(),
    }
}
fn lip(c: &mut Canvas, x: f32, color: u32, rim: u32) {
    let t = c.t;
    c.t = t.pre_translate(x, 0.).pre_scale(0.38, 1.);
    c.dot(0., 0., 22., rim, 255);
    c.dot(0., 0., 18., color, 255);
    c.t = t;
}

// The beach has a world-space gradient. Interpolating its colour at the
// corners keeps rotated banks continuous with the beach at every turn.
const SAND: [f32; 3] = [218., 184., 124.];
fn sand_tint(y: f32) -> [f32; 4] {
    let t = (y / (800. * SCALE)).clamp(0., 1.);
    let [top, bottom] = crate::racing::tracks::BEACH_SAND;
    let mut tint = [1.; 4];
    for (i, shift) in [16, 8, 0].into_iter().enumerate() {
        let a = ((top >> shift) & 255u32) as f32;
        let b = ((bottom >> shift) & 255u32) as f32;
        tint[i] = (a + (b - a) * t) / SAND[i];
    }
    tint
}

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Bake wind ripples, fine grit and the slip face once into the sprite strip.
// X points out across the kerb. Y crosses the jump crest at zero.
fn bank(c: &mut Canvas, dune: bool, moon: bool) {
    let base = if moon { [159., 157., 201.] } else { SAND };
    let mut rng = fastrand::Rng::with_seed(if dune { 91 } else { 97 });
    let t = c.t;
    let width = c.img.width() as usize;
    let pixels = c.img.pixels_mut();
    for row in ((t.ty - 73. * t.sy) as usize)..((t.ty + 73. * t.sy) as usize) {
        let y = (row as f32 + 0.5 - t.ty) / t.sy;
        for col in ((t.tx - 55. * t.sx) as usize)..((t.tx + 148. * t.sx) as usize) {
            let x = (col as f32 + 0.5 - t.tx) / t.sx;
            let bend = 3. * (x * 0.085).sin() + 2. * (x * 0.17 + y * 0.08).sin();
            let across = y + bend;
            // Broad on the verge, tapering to wind-blown fingers on the road.
            let lip =
                (x + 39.) - 0.012 * across * across + 4. * (y * 0.26).sin() + 2. * (y * 0.49).cos();
            let flank = 45. + 0.16 * x + 4. * (x * 0.14).cos() - across.abs();
            let edge = lip.min(flank);
            let scatter = rng.f32();
            let grain = rng.f32() - 0.5;
            let fade = smooth((142. - x) / 77.) * smooth((72. - y.abs()) / 12.);
            let cover = smooth((edge + 6. + grain * 9.) / 12.);
            let alpha = fade
                * if scatter < 0.17 * smooth((edge + 16.) / 15.) {
                    1.
                } else {
                    cover
                };
            if alpha <= 0. {
                continue;
            }
            let wave = (across * 0.77 + x * 0.09 + (x * 0.15).cos()).sin();
            let ripple = (wave * 0.036 + wave.max(0.).powi(6) * 0.036)
                * smooth((edge + 2.) / 17.)
                * (1. - 0.8 * smooth((x - 25.) / 78.))
                * (0.78 + 0.22 * (y * 0.19 + x * 0.05).sin());
            let mut shade = ripple + grain * 0.075;
            if dune {
                // A long shallow approach and a steeper shaded face meet
                // along a curved ridge. The ridge dies away into loose sand.
                let crest = y - 0.004 * (x - 18.).powi(2) + 2.5 * (x * 0.078).sin() + 2.;
                let rise = smooth((x + 39.) / 39.) * smooth((113. - x) / 68.);
                let sun = smooth((crest + 33.) / 32.) * (1. - smooth((crest + 1.) / 2.));
                let shadow = smooth((crest + 0.4) / 2.) * smooth((27. - crest) / 26.);
                let glint = 1. - smooth((crest + 1.).abs() / 2.4);
                shade += rise * (sun * 0.20 + glint * 0.23 - shadow * 0.30);
            }
            let mut rgba = [0; 4];
            for (i, strength) in [0.58, 1., 1.56].into_iter().enumerate() {
                rgba[i] = (base[i] * (1. + shade * strength)).clamp(0., 255.) as u8;
            }
            rgba[3] = (255. * alpha) as u8;
            pixels[row * width + col] =
                tiny_skia::ColorU8::from_rgba(rgba[0], rgba[1], rgba[2], rgba[3]).premultiply();
        }
    }
}

fn drawing(c: &mut Canvas, location: Location) {
    let color = if location == Location::Snooker {
        0x6fccff
    } else {
        0xffdd51
    };
    let circle = tiny_skia::PathBuilder::from_circle(0., 0., 31.).unwrap();
    c.stroke(&circle, 5., color, 231);
    c.line(
        &[(-16., 7.), (-10., 14.), (1., 17.), (11., 13.), (16., 6.)],
        4.,
        color,
        241,
    );
    for x in [-11., 11.] {
        c.line(&[(x, -13.), (x, -5.)], 5., color, 235);
    }
    c.line(
        &[
            (-40., 29.),
            (-26., 40.),
            (32., 29.),
            (26., 40.),
            (56., 9.),
            (72., 15.),
        ],
        4.,
        color,
        217,
    );
    if location == Location::Snooker {
        c.fill(&rounded(73., -5., 34., 34., 4.), 0x2074ac, 255);
        c.dot(90., 12., 13., color, 255);
        c.dot(90., 12., 8., 0x447dac, 255);
    } else {
        c.fill(&rounded(69., 6., 55., 16., 5.), color, 255);
        c.line(&[(75., 10.), (116., 10.)], 3., PAPER, 175);
        c.line(&[(113., 7.), (113., 21.)], 3., INK, 129);
    }
}
