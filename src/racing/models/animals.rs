//! Wind-up animals and the marks they leave on the scenery.
use super::{CREAM, Mat3, Model, RUBBER, Scene, TAU, Vec2, Vec3, pinball::disc, vec2, vec3};
use crate::{
    model::{color, ring, streak},
    racing::{
        pinball::Crossing,
        tracks::Location,
        trails::{Animal, Entrance},
    },
};
use Animal::*;

impl Model<'_> {
    fn ball(&mut self, pos: [f32; 3], size: [f32; 3], color: u32) {
        let center = self.origin + self.matrix * Vec3::from_array(pos);
        let mat = self.matrix * Mat3::from_diagonal(Vec3::from_array(size));
        let ring = |row: usize| {
            let (z, r) = (row as f32 * TAU / 16.).sin_cos();
            std::array::from_fn::<_, 16, _>(|i| {
                let (y, x) = (i as f32 * TAU / 16.).sin_cos();
                center + mat * vec3(x * r, y * r, z)
            })
        };
        let mut prev = ring(0);
        for row in 1..=4 {
            let next = ring(row);
            for i in 0..16 {
                let j = (i + 1) % 16;
                self.face(&[prev[i], prev[j], next[j], next[i]], color);
            }
            prev = next;
        }
    }
}

fn ground(p: Vec2) -> Vec3 {
    p.extend((p.y - 1600.) * 0.045)
}

// Keep the trail on the prop side of the kerb and below the animal's feet.
fn entrance(s: &mut Scene, c: &Crossing) {
    use Entrance::*;
    let p = c.trail.anchor;
    let z = ground(p).z - 10.;
    let elapsed = c.landmark_time();
    if matches!(c.trail.entrance, Chalk) && !c.active() {
        for i in 0..12 {
            let t = c.age - i as f32 * 0.027;
            let a = c.position_at(t.max(0.));
            let b = c.position_at((t - 0.027).max(0.));
            streak(
                s,
                a,
                b,
                3.,
                ground(a).z - 8.,
                color(CREAM, (12 - i) as f32 * 0.045),
            );
        }
    }
    let u = (elapsed / 1.15).clamp(0., 1.);
    if u >= 1. {
        return;
    }
    let fade = (elapsed * 10.).min(1.) * (1. - u);
    match (c.location, c.trail.animal) {
        (Location::Desktop, Cat) => {
            // Light each key under the cat's paws as it walks across the row.
            for col in 0..4 {
                let key = p + vec2(-19.7, 1.73) * col as f32 + vec2(0., 11.);
                let pressed = (1. - key.distance(c.pos() + Vec2::Y * 11.) / 26.).max(0.);
                streak(
                    s,
                    key - Vec2::X * 8.,
                    key + Vec2::X * 8.,
                    14.,
                    z,
                    color(0x3cd6ff, pressed),
                );
            }
        }
        (Location::Backseat, Dog | Bear) => {
            // The seat belt release flashes when a toy steps on it.
            s.light(p, 51., z, 0xffeb8a, fade);
            ring(s, p, Vec2::splat(22. + 32. * u), z, color(0xffdf76, fade));
        }
        (Location::Bedroom, Duck) => {
            for d in [-1., 1.] {
                let bell = vec2(900. + d * 42., 311.);
                for i in 0..3 {
                    let dir = Vec2::from_angle(-0.55 - i as f32 * 0.5) * vec2(d, 1.);
                    let len = 40. + 6. * (elapsed * 30.).sin();
                    streak(
                        s,
                        bell + dir * 31.,
                        bell + dir * len,
                        4.,
                        z,
                        color(0xffe965, fade),
                    );
                }
            }
        }
        _ => {}
    }
    match c.trail.entrance {
        Burrow => {
            ring(s, p, vec2(24., 18.) * (1. + u), z, color(0xffe19e, fade));
        }
        Water | Music | Pocket => {
            let rgb = match c.trail.entrance {
                Water => 0xbffaff,
                Music => 0xff8ecc,
                _ => 0xffdf76,
            };
            for i in 0..2 {
                let r = 13. + i as f32 * 12. + u * 29.;
                ring(
                    s,
                    p,
                    vec2(
                        r,
                        if matches!(c.trail.entrance, Water) {
                            r * 0.52
                        } else {
                            r
                        },
                    ),
                    z,
                    color(rgb, fade),
                );
            }
        }
        _ => {}
    }
    let hue = match c.trail.entrance {
        Music => 0x83fff9,
        Crumbs | Burrow => 0xd78d45,
        Stars | Pocket => 0xffde51,
        Chalk | Water | Peek => CREAM,
    };
    for i in 0..7 {
        let dir = Vec2::from_angle(i as f32 * TAU / 7. + 0.3);
        let pt = p + dir * (13. + u * 27.) - Vec2::Y * (u * (1. - u) * 48.);
        let r = 3.3 * fade;
        if matches!(c.trail.entrance, Music) {
            disc(s, pt.extend(z + 4.), r * 1.3, hue, fade);
            let mast = pt + vec2(r, -r * 4.);
            streak(s, pt + Vec2::X * r, mast, 1.8, z + 4., color(hue, fade));
            streak(s, mast, mast + vec2(4., 2.), 2., z + 4., color(hue, fade));
        } else if matches!(c.trail.entrance, Stars) {
            for axis in [Vec2::X, Vec2::Y] {
                streak(
                    s,
                    pt - axis * r * 2.,
                    pt + axis * r * 2.,
                    2.,
                    z + 4.,
                    color(hue, fade),
                );
            }
        } else {
            disc(s, pt.extend(z + 4.), r, hue, fade);
        }
    }
}

pub(super) fn draw(scene: &mut Scene, c: &Crossing) {
    entrance(scene, c);
    let scale = c.scale();
    if scale < 0.01 {
        return;
    }
    let animal = c.trail.animal;
    let t = c.age;
    let p = c.pos();
    let velocity = c.position_at(t + 0.01) - c.position_at(t - 0.01);
    let facing = velocity.normalize_or_zero().x;
    let step = (t
        * TAU
        * match animal {
            Turtle | Bear => 1.7,
            Ant | Crab | Beetle => 4.4,
            _ => 2.6,
        })
    .sin();
    let bob = match animal {
        Rabbit => step.abs() * 8.,
        Bee | Alien | Gull => 6. + 4. * step,
        Crab | Turtle | Ant | Worm | Beetle => step.abs() * 1.2,
        _ => step.abs() * 3.,
    };
    let jump = bob + (c.hop * std::f32::consts::PI / 0.48).sin() * 23.;
    let floor = ground(p);
    disc(scene, floor, scale * (17. - jump * 0.17), RUBBER, 0.48);
    // As the toy pops out of a hole, the head clears the rim before the feet.
    let emerge = c.emergence();
    let origin = floor + vec3(0., (1. - emerge) * 9. - jump, 32. + jump);
    let mut m = Model {
        scene,
        origin,
        matrix: Mat3::from_rotation_z(step * 0.09 - facing * 0.17)
            * Mat3::from_diagonal(vec3(scale.sqrt(), scale, scale)),
    };
    let (mut fur, mut feet) = match animal {
        Mouse => (0xb9c3dc, 0xff9d96),
        Cat => (0xff963f, 0xffdb9b),
        Beetle => (0xef3943, 0x372548),
        Ant => (0x954836, 0x462232),
        Sparrow => (0xc88a49, 0xffbf32),
        Bear => (0xc37538, 0xffcc81),
        Duck => (0xffdd34, 0xff8b23),
        Rabbit => (0xfff6ed, 0xffb9be),
        Mole => (0x70526a, 0xffbe95),
        Dog => (0xffc57d, 0x984529),
        Crab => (0xff492c, 0xff832b),
        Turtle => (0x8ed544, 0x469641),
        Gull => (0xfafaff, 0xffb525),
        Worm => (0x9be548, 0x48ae58),
        Bee => (0xffcd23, 0x392337),
        Alien => (0x70ffba, 0x2dafcc),
    };
    if c.location == Location::Candy {
        fur = match animal {
            Bear => 0xed296d,
            Ant => 0x8b385e,
            _ => fur,
        };
        feet = if animal == Bear { 0xff9fab } else { feet };
    }
    if c.location == Location::Blackboard && animal != Worm {
        fur = if animal == Mouse { 0x93e7ff } else { 0xffbcdc };
        feet = CREAM;
    }
    if c.location == Location::Space {
        // Clear bubble helmet with a metal collar and a glass highlight.
        m.drum([0., -4., -3.], 21., 3., Vec3::Z, 0x287697);
        m.drum([0., -4., -1.], 19., 2., Vec3::Z, 0x204366);
        m.body([0., 12., 5.], [29., 8., 6.], 3., 0xb7e6ff);
        m.ball([-12., -18., 11.], [4., 2., 1.], CREAM);
    }
    for d in [-1., 1.] {
        let stride = step * d;
        match animal {
            Crab | Beetle | Ant => {
                for j in 0..3 {
                    m.ball(
                        [d * (14. + stride), j as f32 * 5. + stride * 2., 0.],
                        [5., 2., 2.],
                        feet,
                    );
                }
                if animal == Crab {
                    let y = -10. + stride * 4.;
                    m.ball([d * 19., y, 2.], [6., 7., 4.], fur);
                    for dx in [-1., 1.] {
                        m.ball([d * 19. + dx * 3., y - 6., 4.], [2.5, 4., 3.], feet);
                    }
                }
            }
            Worm => {
                m.ball([d * 10. + step * 2., 11., 2.], [7., 7., 5.], feet);
            }
            _ => {
                m.ball([d * 7., 12. + stride * 3., 0.], [5., 5., 3.], feet);
                let wing = matches!(animal, Gull | Bee | Sparrow);
                let arm = if wing { 7. + (t * 32.).cos() * 2. } else { 4.5 };
                m.ball(
                    [d * (11. + arm * 0.5), 6. + stride, 1.],
                    [arm, 6., 3.],
                    if wing { 0xc7e6ff } else { fur },
                );
            }
        }
        match animal {
            Rabbit => {
                m.ball([d * 7., -15., 0.], [4.8, 11., 3.], fur);
                m.ball([d * 7., -16., 3.], [2.5, 7., 1.], feet);
            }
            Mouse | Bear => {
                m.ball([d * 12., -13., 2.], [7.5, 7.5, 4.], fur);
                m.ball([d * 12., -13., 6.], [4.6, 4.6, 2.], feet);
            }
            Dog => m.ball([d * 14., -5. + stride * 2., 10.], [5., 10., 3.], feet),
            Cat => {
                for (w, col, z) in [(7., fur, 5.), (3.8, 0xffb1a8, 6.)] {
                    let point = |x, y| m.origin + m.matrix * vec3(x, y, z);
                    let x = d * 10.;
                    m.face(
                        &[
                            point(x - w, -9.),
                            point(x + d * 3., -10. - w * 1.8),
                            point(x + w, -9.),
                        ],
                        col,
                    );
                }
            }
            Bee | Ant | Alien | Worm => {
                m.body([d * 8., -15., 3.], [2., 11., 2.], 1., feet);
                m.ball(
                    [d * 8., -20. + stride, 4.],
                    [3.5, 3.5, 2.],
                    if animal == Alien { 0xff73cf } else { feet },
                );
            }
            Duck | Sparrow => m.ball([d * 2., -13., 2.], [3., 5., 3.], fur),
            _ => {}
        }
    }
    m.ball([0., 6., 2.], [12., 9., 4.], fur);
    m.ball(
        [0., 9., 6.],
        [8., 5., 2.],
        if matches!(animal, Ant | Beetle | Bee) {
            feet
        } else {
            CREAM
        },
    );
    if animal == Turtle {
        m.ball([0., 7., 5.], [15., 11., 4.], 0x267153);
        for x in [-8., 0., 8.] {
            m.ball([x, 10., 9.], [3., 4., 2.], 0x9edd51);
        }
    }
    m.ball([0., -3., 6.], [15., 12., 6.], fur);
    for d in [-1., 1.] {
        let y = if animal == Crab { -10. } else { -5. };
        if matches!(animal, Crab | Mole | Worm) {
            m.ball([d * 6.5, y, 11.], [5., 5., 2.], CREAM);
        }
        m.ball([d * 6.5, y, 13.], [2.5, 3.2, 1.5], 0x241e36);
        m.ball([d * 6.5 - 0.6, y - 0.9, 14.5], [0.95, 1., 0.4], 0xfffdf3);
        m.ball([d * 10., 0., 11.], [2.8, 1.7, 1.], 0xff8a95);
        if animal == Beetle {
            m.ball([d * 9., -11., 11.], [3., 3., 1.], RUBBER);
        }
        if animal == Cat {
            for y in [-1., 2.] {
                m.body([d * 14., y, 14.], [8., 1., 1.], 0., RUBBER);
            }
        }
    }
    match animal {
        Duck | Sparrow | Gull => m.ball([0., 0., 12.], [6., 3., 2.2], feet),
        Rabbit | Mouse | Mole | Bear | Dog | Cat => {
            for d in [-1., 1.] {
                m.ball([d * 2., 1., 12.], [3., 2., 1.], CREAM);
            }
            let nose = if animal == Mole { 4. } else { 2.5 };
            m.ball(
                [0., -1., 14.],
                [nose, nose * 0.82, 1.5],
                if matches!(animal, Dog | Bear) {
                    RUBBER
                } else {
                    0xef647d
                },
            );
        }
        _ => {
            m.ball([0., 0., 12.], [4., 2., 1.], 0x392947);
            m.ball([0., 1., 13.], [2.5, 1., 0.6], 0xff91a2);
        }
    }
    match c.location {
        Location::Vinyl => {
            m.body([0., -15., 12.], [33., 4., 3.], 2., RUBBER);
            for d in [-1., 1.] {
                m.body([d * 16., -6., 12.], [8., 17., 7.], 4., 0x312446);
                m.body([d * 16., -6., 17.], [5., 11., 4.], 2., 0x64fff0);
            }
        }
        Location::Snooker | Location::Bedroom => {
            let bow = if c.location == Location::Snooker {
                0x143541
            } else {
                0xe23749
            };
            for d in [-1., 1.] {
                m.ball([d * 4., 8., 10.], [4., 4., 2.], bow);
            }
            m.ball([0., 8., 12.], [2., 2., 1.], 0xffcf42);
        }
        Location::Backseat => {
            m.body([0., 7., 11.], [22., 4., 3.], 2., 0xf44242);
            m.drum([0., 10., 13.], 3., 3., Vec3::Z, 0xffcc24);
        }
        Location::Candy => {
            m.ball([-6., -12., 14.], [4., 1.6, 1.], CREAM);
        }
        _ => {}
    }
}
