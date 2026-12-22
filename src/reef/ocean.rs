//! Static reef layers are painted once per board size. Fish and bubbles share
//! the tile atlas so the moving scenery needs no per-frame texture uploads.
use super::*;
use crate::canvas::{Canvas, path, rounded};
use crate::launcher::{GOLD, MINT, PAPER};
use std::f32::consts::TAU;

const FRAME: f32 = 21.;

fn coral(c: &mut Canvas, base: Vec2, angle: f32, len: f32, depth: usize, rng: &mut fastrand::Rng) {
    let tip = base + Vec2::from_angle(angle) * len;
    let width = len * 0.37;
    let tint = [0xffc88c, 0xff886a, 0xf55668, 0xcc375a, 0x992d5f][depth];
    c.line(&[base.into(), tip.into()], width, tint, 255);
    c.dot(tip.x, tip.y, width * 0.5, tint, 255);
    if depth > 0 {
        for sign in [-1., 1.] {
            let turn = sign * (0.25 + rng.f32() * 0.54);
            coral(
                c,
                tip,
                angle + turn,
                len * (0.65 + rng.f32() * 0.23),
                depth - 1,
                rng,
            );
        }
    }
}

fn garden(c: &mut Canvas, rng: &mut fastrand::Rng) {
    for i in 0..18 {
        let x = i as f32 * 16.;
        let height = (300. - x * 0.75) * (0.5 + rng.f32() * 0.65);
        let sway = rng.f32() * 8.;
        let point = |j: usize, side: f32| {
            let t = j as f32 / 22.;
            (
                x + 15. * (sway + t * 7.).sin() + side * 12. * (t * TAU * 0.5).sin(),
                711. - height * t,
            )
        };
        let leaf: Vec<_> = (0..=22)
            .map(|j| point(j, -1.))
            .chain((0..=22).rev().map(|j| point(j, 1.)))
            .collect();
        c.gradient(
            &path(&leaf, true),
            711. - height,
            690.,
            &[(0., [0x49e3ae, 0x0daea4, 0x1b85aa][i % 3]), (1., 0x082946)],
        );
        c.line(
            &(0..=22).map(|j| point(j, 0.)).collect::<Vec<_>>(),
            1.5,
            MINT,
            85,
        );
    }
    for (x, y, len) in [(55., 680., 50.), (235., 706., 32.)] {
        coral(c, vec2(x, y), -1.5, len, 4, rng);
    }
    for i in 0..17 {
        let x = i as f32 * 20.;
        let y = 698. + rng.f32() * 46.;
        let r = 23. + rng.f32() * 38.;
        c.gradient(
            &rounded(x - r, y - r, 2. * r, 2. * r, r * 0.8),
            y - r,
            y + 10.,
            &[(0., 0x245582), (1., 0x0a1c40)],
        );
    }
    for (x, y, r) in [
        (101., 642., 16.),
        (135., 606., 19.),
        (166., 656., 12.),
        (18., 686., 14.),
    ] {
        c.gradient(
            &rounded(x - r, y, 2. * r, 728. - y, r * 0.7),
            y,
            728.,
            &[(0., 0xd184fa), (1., 0x482477)],
        );
        c.fill(&rounded(x - r, y - 7., 2. * r, 15., 7.), 0xf2b0ff, 255);
        c.fill(
            &rounded(x - r + 4., y - 4., 2. * r - 8., 9., 4.),
            0x521972,
            255,
        );
        for j in 0..4 {
            c.dot(x - 5., y + 17. + j as f32 * 11., 2.2, 0xffdbff, 140);
        }
    }
    for i in 0..20 {
        let x = i as f32 * 17.;
        let r = 20. + rng.f32() * 34.;
        c.dot(x, 755., r, 0x061d37, 255);
    }
}

pub(super) fn paint(c: &mut Canvas, (origin, size): (Vec2, f32), board: &Board) {
    let mut rng = fastrand::Rng::with_seed(374);
    c.gradient(
        &rounded(0., 0., 1200., 800., 0.),
        148.,
        750.,
        &[
            (0., 0x58e6d8),
            (0.16, 0x0fabc1),
            (0.49, 0x086697),
            (0.8, 0x14346b),
            (1., 0x081d40),
        ],
    );
    for _ in 0..30 {
        let x = rng.f32() * 1550.;
        let w = 5. + rng.f32() * 82.;
        c.fill(
            &path(
                &[
                    (x, 148.),
                    (x + w, 148.),
                    (x - 230. + w * 1.7, 710.),
                    (x - 230., 710.),
                ],
                true,
            ),
            0x98fff3,
            rng.u8(9..34),
        );
    }
    for _ in 0..220 {
        let x = rng.f32() * 1200.;
        let y = 148. + rng.f32().powi(2) * 60.;
        c.line(
            &[(x, y), (x + 12. + rng.f32() * 64., y - 2.)],
            rng.f32() * 4. + 1.,
            0xbbfff1,
            85,
        );
    }
    for _ in 0..300 {
        c.dot(
            rng.f32() * 1200.,
            150. + rng.f32() * 580.,
            0.6 + rng.f32() * 1.6,
            PAPER,
            rng.u8(36..154),
        );
    }
    let base = c.t;
    for side in [0, 1] {
        if side == 1 {
            c.t = base.pre_translate(1200., 0.).pre_scale(-1., 1.);
        }
        for layer in 0..2 {
            let ink = [0x105680, 0x123765][layer];
            for i in 0..19 {
                let x = i as f32 * 21.;
                let y = 348. + x * 0.46 + rng.f32() * 90. + layer as f32 * 98.;
                c.fill(&rounded(x - 50., y, 100., 400., 44.), ink, 178);
            }
        }
        garden(c, &mut rng);
    }
    c.t = base;
    let w = size * board.cols as f32;
    let h = size * board.rows as f32;
    let frame = |d: f32| rounded(origin.x - d, origin.y - d, w + 2. * d, h + 2. * d, d + 5.);
    c.fill(&frame(FRAME), 0x041935, 175);
    c.gradient(
        &frame(17.),
        origin.y,
        origin.y + h,
        &[
            (0., 0xffe6a0),
            (0.12, 0xcc8748),
            (0.65, 0x935343),
            (1., 0xe8af60),
        ],
    );
    c.fill(&frame(14.), 0x133f59, 255);
    c.stroke(&frame(7.), 2., 0x42b3b9, 216);
    c.fill(&frame(5.), 0x061b36, 255);
    for x in [origin.x - 9., 600., origin.x + w + 9.] {
        for y in [origin.y - 9., origin.y + h + 9.] {
            c.dot(x, y, 5., 0x071d39, 255);
            c.dot(x, y - 0.6, 3.7, GOLD, 255);
            c.line(&[(x - 1.8, y + 1.), (x + 1.8, y - 2.)], 1.4, 0xb76337, 255);
        }
    }
    c.fill(&rounded(0., 747., 1200., 53., 0.), 0x09273e, 255);
    c.line(&[(0., 747.), (1200., 747.)], 2., MINT, 116);
}

pub(super) fn sprites(c: &mut Canvas) {
    for (i, body) in [0xff913a, 0xff5773, 0x4adfe7].into_iter().enumerate() {
        for dir in [-1., 1.] {
            let x = 100. + i as f32 * 160.;
            let y = if dir > 0. { 300. } else { 600. };
            let p = |u: f32, v: f32| (x + dir * u, y + v);
            c.poly(
                &[p(-24., 0.), p(-54., -21.), p(-49., 0.), p(-54., 21.)],
                body,
            );
            c.poly(&[p(-21., -9.), p(-17., -32.), p(21., -14.)], body);
            c.poly(&[p(-15., 15.), p(-2., 30.), p(16., 12.)], body);
            c.fill(&rounded(x - 36., y - 21., 72., 42., 21.), body, 255);
            for u in [-17., 8.] {
                c.line(&[p(u, -17.), p(u - 3., 0.), p(u + 1., 17.)], 8., PAPER, 239);
            }
            c.poly(&[p(-3., 1.), p(-19., 12.), p(-19., -1.)], 0xdc5642);
            c.dot(p(22., 0.).0, y - 4., 6., PAPER, 255);
            c.dot(p(23., 0.).0, y - 4., 4., 0x09273e, 255);
            c.dot(p(24., 0.).0, y - 6., 1.4, PAPER, 255);
        }
    }
    c.stroke(&rounded(582., 582., 36., 36., 18.), 2.6, 0x9dfff9, 159);
    c.dot(594., 591., 3.7, PAPER, 219);
}

// A leg runs from beyond the screen to behind the frame or back again.
// Work in distances from the outer edge, then mirror the right-hand lane.
fn swim(leg: f32, width: f32, padding: f32) -> (f32, bool) {
    let phase = leg.rem_euclid(2.);
    let progress = 1. - (phase - 1.).abs();
    (progress * (width + 2. * padding) - padding, phase < 1.)
}

fn visible_span(x: f32, radius: f32, width: f32) -> Option<(f32, f32)> {
    let left = (x - radius).max(0.);
    let right = (x + radius).min(width);
    (left < right).then_some(((left + right) * 0.5, right - left))
}

pub(super) fn animate(s: &mut Scene, time: f32, margin: f32) {
    for i in 0..48 {
        let t = i as f32;
        let y = 740. - (time * (22. + (i % 5) as f32 * 7.) + t * 113.).rem_euclid(593.);
        let x = 14. + (t * 173.).rem_euclid(margin - 55.) + 10. * (time + y * 0.04).sin();
        let p = vec2(if i % 2 == 0 { x } else { 1200. - x }, y);
        bubble(s, p, 18. * (0.12 + (i % 7) as f32 * 0.066), 0.72);
    }
    let width = margin - FRAME;
    for side in [0, 1] {
        let mirror = if side == 0 { 1. } else { -1. };
        for (i, size) in [0.36, 0.64, 0.3, 0.48, 0.75].into_iter().enumerate() {
            let phase = i as f32 * 2.41 + side as f32 * 3.1;
            let t = time * (0.56 + i as f32 * 0.045) + phase;
            let base = size * (margin / 225.).min(1.);
            let scale = base * (1. + 0.04 * (time * 6. + phase).sin());
            // Keep the travel distance independent of the pulsing sprite size.
            let (x, inward) = swim(t / (TAU * 0.5) + 0.5, width, 60. * base + 12.);
            let Some((center, span)) = visible_span(x, 56. * scale, width) else {
                continue;
            };
            let p = vec2(
                if side == 0 { center } else { 1200. - center },
                249. + i as f32 * 51. + 19. * (t * 1.45).sin() + side as f32 * 16.,
            );
            // Crop the atlas rectangle as the fish passes behind either edge.
            let src = vec2(
                100. + ((i + side) % 3) as f32 * 160. + mirror * (center - x) / scale,
                if inward == (side == 0) { 300. } else { 600. },
            );
            let w = span / scale;
            s.overlay_piece([src.x - w * 0.5, src.y - 34., w, 68.], p - src, scale, 1.);
        }
    }
}

pub(super) fn bubble(s: &mut Scene, p: Vec2, radius: f32, alpha: f32) {
    s.overlay_piece(
        [578., 578., 44., 44.],
        p - Vec2::splat(600.),
        radius / 18.,
        alpha,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fish_leave_view_before_changing_direction() {
        for margin in [343.5, 344., 120.] {
            let width = margin - FRAME;
            let radius = 56. * 1.04;
            for turn in [1., 2.] {
                let (before, heading) = swim(turn - 0.001, width, 72.);
                let (after, returning) = swim(turn + 0.001, width, 72.);
                assert_ne!(heading, returning);
                assert!(visible_span(before, radius, width).is_none());
                assert!(visible_span(after, radius, width).is_none());
            }
            assert_eq!(visible_span(0., 20., width), Some((10., 20.)));
            assert_eq!(visible_span(width, 20., width), Some((width - 10., 20.)));
        }
    }
}
