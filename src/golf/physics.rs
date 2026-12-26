// Distances in metres, angular velocity in radians per second. Impulses
// are divided by the ball's mass, which cancels against I = 2/5 m r².
use super::*;

pub(super) const GRAVITY: f32 = 9.81;
const INERTIA: f32 = 0.4;
const CONTACT: f32 = INERTIA / (1. + INERTIA);

// Rolling resistance and maximum sliding friction, both in m/s².
// A smooth tunnel floor has less resistance than its downhill acceleration.
pub(super) const TURF: (f32, f32) = (1.3, 6.);
pub(super) const ICE: (f32, f32) = (0.17, 0.8);
pub(super) const SAND: (f32, f32) = (5.5, 14.);
pub(super) const BUNKER: (f32, f32) = (4.8, 14.);
pub(super) const CHUTE: (f32, f32) = (0.055, 0.8);

impl Golf {
    // Rolling without slip, as on the guided sections of the course.
    pub(super) fn set_roll(&mut self) {
        self.spin = (self.velocity.perp() / R).extend(self.spin.z);
    }

    pub(super) fn ground_contact(&mut self, drag: f32, grip: f32) {
        // At the bottom of the ball the surface velocity is v + ω × (-R z).
        // The same impulse changes both translation and angular momentum.
        let slip = self.velocity + self.spin.truncate().perp() * R;
        let impulse = (-slip * CONTACT).clamp_length_max(grip * STEP);
        self.velocity += impulse;
        self.spin -= impulse.perp().extend(0.) / (INERTIA * R);

        // Rolling resistance slows both parts of a pure roll together.
        let decay = STEP * drag;
        self.spin -= self.spin.truncate().clamp_length_max(decay / R).extend(0.);
        self.spin.z *= 1. - decay;
        let speed = self.velocity.length().min(8.) - decay;
        self.velocity = self.velocity.normalize_or_zero() * speed.max(0.);
    }

    // Contact with a vertical face. Friction at the side of the sphere
    // trades sideways velocity for sidespin and brakes forward roll.
    pub(super) fn impact(
        velocity: &mut Vec2,
        spin: &mut Vec3,
        normal: Vec2,
        surface: Vec2,
        bounce: f32,
        grip: f32,
    ) {
        let relative = *velocity - surface;
        let change = -(1. + bounce) * relative.dot(normal);
        if change <= 0. {
            return;
        }
        let t = normal.perp();
        let slip = relative.dot(t) - spin.z * R;
        let vertical = spin.truncate().dot(t) * R;
        let friction = vec2(-CONTACT * slip, -INERTIA * vertical).clamp_length_max(change * grip);
        *velocity += normal * change + t * friction.x;
        *spin += (t * friction.y).extend(-friction.x) / (INERTIA * R);
    }

    // Track vertical speed in world space. Height is relative to the turf
    // below the ball so that a rising landing green can intercept a jump.
    pub(super) fn travel(&mut self) {
        let old = self.ball;
        self.ball += self.velocity * STEP;
        let (z, slope) = self.hole.surface(old);
        let (next_z, next_slope) = self.hole.surface(self.ball);
        if self.motion.vertical.is_none() && self.motion.height == 0. {
            let up = slope.dot(self.velocity);
            // A convex crest can fall away faster than gravity can pull the
            // ball down. An uphill ball then continues along its tangent.
            if up > 0. && (slope - next_slope).dot(self.velocity) > GRAVITY * STEP {
                self.motion.vertical = Some(up);
            }
        }
        if let Some(vz) = self.motion.vertical {
            self.motion.height += z - next_z + (vz - 0.5 * GRAVITY * STEP) * STEP;
            let vz = vz - GRAVITY * STEP;
            if self.motion.height > 0. {
                self.motion.vertical = Some(vz);
            } else {
                // Inelastic landing: remove the component into the surface.
                let incoming = vz - next_slope.dot(self.velocity);
                self.velocity +=
                    next_slope * (incoming.min(0.) / (1. + next_slope.length_squared()));
                self.motion = Motion::default();
                self.sound = Some((194., 90., 0.07));
            }
        }
    }
}
