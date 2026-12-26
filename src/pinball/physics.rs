//! Solid sphere on an inclined plane. Lengths use playfield units, mass is
//! in kg and angular velocity is in radians per second about the x,y,z axes.
use super::*;
use crate::pinball::{PITCH, UNITS_PER_METRE};

const MASS: f32 = 0.0806;
const INERTIA: f32 = 0.4 * MASS * R * R;
// Effective mass at a contact where friction changes both speed and spin.
const CONTACT_MASS: f32 = 1. / (1. / MASS + R * R / INERTIA);
const G: f32 = 9.80665 * UNITS_PER_METRE;
// Contact coefficients are game tuning values.
const SLIDING: f32 = 0.06;
const ROLLING: f32 = 0.0015;
const STEEL: f32 = 0.025;
const RUBBER: f32 = 0.55;

impl Ball {
    pub(super) fn plunge(power: f32) -> Self {
        // Plunger impulse in N s. A freshly struck ball starts sliding.
        let impulse = 0.205 * power;
        Self::new(START, -Vec2::Y * (impulse / MASS * UNITS_PER_METRE))
    }

    pub(super) fn roll(&mut self, dt: f32, reverse: bool) {
        let normal = G * PITCH.cos();
        self.v.y += if reverse { -1480. } else { G * PITCH.sin() } * dt;

        // Rolling resistance opposes rotation and cannot reverse it.
        let roll = self.omega.truncate();
        let drag = roll.clamp_length_max(ROLLING * normal * MASS * R * dt / INERTIA);
        self.omega -= drag.extend(0.);
        self.omega.z *= 1. - 0.65 * dt;

        // The bottom point moves at v + omega x (-R z). Cancel slip if
        // static friction can hold, otherwise skid up to the Coulomb limit.
        let slip = self.v + self.omega.truncate().perp() * R;
        let impulse = (-slip * CONTACT_MASS).clamp_length_max(SLIDING * MASS * normal * dt);
        self.v += impulse / MASS;
        self.omega -= impulse.perp().extend(0.) * (R / INERTIA);
    }

    pub(super) fn start_rolling(&mut self) {
        self.omega = (self.v.perp() / R).extend(0.);
    }

    fn contact(&mut self, r: Rail) -> Option<Vec2> {
        let d = self.p - r.closest(self.p);
        if d.length_squared() >= (R + r.radius).powi(2) {
            return None;
        }
        let n = d.try_normalize().unwrap_or(-Vec2::Y);
        self.p += n * (R + r.radius - d.length());
        Some(n)
    }

    // At the side of the sphere the rubber grips both the sideways slip
    // and the vertical motion of the rolling surface. The deck constrains
    // the centre vertically, so the latter impulse changes only rotation.
    fn grip(&mut self, n: Vec2, surface: Vec2, limit: f32) -> Vec2 {
        let tangent = n.perp();
        let across = (self.v - surface).dot(tangent) - self.omega.z * R;
        let vertical = self.omega.truncate().dot(tangent) * R;
        let impulse =
            vec2(-across * CONTACT_MASS, -vertical * INERTIA / (R * R)).clamp_length_max(limit);
        self.omega += (tangent * impulse.y).extend(-impulse.x) * (R / INERTIA);
        tangent * (impulse.x / MASS)
    }

    pub(super) fn collide(&mut self, r: Rail, surface: Vec2, kick: f32) -> f32 {
        let Some(n) = self.contact(r) else { return 0. };
        let speed = (surface - self.v).dot(n);
        if speed <= 0. {
            return 0.;
        }
        let change = speed + (speed * r.bounce).max(kick);
        let friction = if r.rubber { RUBBER } else { STEEL };
        let drag = self.grip(n, surface, friction * MASS * change);
        self.v += n * change + drag;
        if kick > 0. {
            // Glancing shots carry sideways speed into a bumper or sling kick.
            // Limit the combined rebound after rubber grip sets its angle.
            self.v = self.v.clamp_length_max(1400.);
        }
        speed
    }

    pub(super) fn flipper(&mut self, b: &Bat, dt: f32) -> bool {
        let rising = b.lift > b.previous;
        if !rising {
            self.struck[b.side] = false;
        }
        let r = b.rail();
        let contact = r.closest(self.p);
        let Some(n) = self.contact(r) else {
            return false;
        };
        let arm = contact - b.pivot;
        let side = 1. - 2. * b.side as f32;
        let omega = -(b.lift - b.previous) * 1.04 * side / dt;
        // Keep the first quarter passive so a rolling ball keeps its
        // along-bat momentum. Fade in lift, bounce and steering together.
        let distance = arm.length();
        let reach = distance / b.length;
        let drive = ((reach - 0.25) / 0.20).clamp(0., 1.);
        let lever = (distance - r.radius).max(0.) * drive;
        let surface = arm.normalize_or_zero().perp() * (omega * lever);
        let speed = (surface - self.v).dot(n);
        let strike = rising && n.y < 0.;
        if speed <= 0. || (strike && self.struck[b.side]) {
            return false;
        }
        // Separate on every tick, but apply a single impulse per upstroke.
        self.struck[b.side] |= strike;
        let change = speed * (1. + 0.34 * drive);
        let grip = self.grip(n, surface, RUBBER * MASS * change);
        self.v += n * change;
        if !strike || lever == 0. {
            self.v += grip;
            return false;
        }
        // Preserve the table's middle and cross-table shot directions.
        // Apply rubber grip after aiming so incoming spin still steers.
        let angle = side * ((reach - 0.52) * 1.26 - 0.16 * b.lift);
        let speed = self.v.length().min(990. + 880. * reach);
        let aimed = vec2(angle.sin(), -angle.cos()) * speed;
        self.v = self.v.lerp(aimed, drive) + grip;
        true
    }

    pub(super) fn pairs(balls: &mut [Self]) {
        for i in 1..balls.len() {
            let (before, after) = balls.split_at_mut(i);
            let a = &mut after[0];
            for b in before {
                if a.transit.is_some() || b.transit.is_some() {
                    continue;
                }
                let d = a.p - b.p;
                let overlap = 2. * R - d.length();
                if overlap <= 0. {
                    continue;
                }
                let n = d.try_normalize().unwrap_or(Vec2::X);
                a.p += 0.5 * overlap * n;
                b.p -= 0.5 * overlap * n;
                let relative = b.v - a.v;
                let normal = relative.dot(n).max(0.) * 0.96 * MASS;
                let slip = relative.dot(n.perp()) + R * (a.omega.z + b.omega.z);
                let friction = (0.5 * CONTACT_MASS * slip).clamp(-STEEL * normal, STEEL * normal);
                let impulse = (normal * n + friction * n.perp()) / MASS;
                a.v += impulse;
                b.v -= impulse;
                a.omega.z -= R * friction / INERTIA;
                b.omega.z -= R * friction / INERTIA;
            }
        }
    }
}
