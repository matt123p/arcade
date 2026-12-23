//! The three paths on a course run from painted landmarks to the kerbs.
//! The road portion is derived from the race spline so it lines up with ramps.
use super::tracks::Location;
use glam::{Vec2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animal {
    Mouse,
    Cat,
    Beetle,
    Ant,
    Sparrow,
    Bear,
    Duck,
    Rabbit,
    Mole,
    Dog,
    Crab,
    Turtle,
    Gull,
    Worm,
    Bee,
    Alien,
}

#[derive(Clone, Copy)]
pub enum Entrance {
    Burrow,
    Pocket,
    Music,
    Water,
    Chalk,
    Crumbs,
    Stars,
    Peek,
}

#[derive(Clone, Copy)]
pub struct Trail {
    pub animal: Animal,
    pub entrance: Entrance,
    pub anchor: Vec2,
    bend: Vec2,
    approach: Vec2,
}

impl Trail {
    pub fn scaled(self, scale: f32) -> Self {
        Self {
            anchor: self.anchor * scale,
            bend: self.bend * scale,
            approach: self.approach * scale,
            ..self
        }
    }

    pub fn kerb(self, center: Vec2, normal: Vec2) -> Vec2 {
        center + normal * (self.approach - center).dot(normal).signum() * 88.
    }

    pub fn point(self, kerb: Vec2, u: f32) -> Vec2 {
        let v = 1. - u;
        self.anchor * v.powi(3)
            + self.bend * (3. * v * v * u)
            + self.approach * (3. * v * u * u)
            + kerb * u.powi(3)
    }
}

pub const SPEAKERS: [f32; 2] = [304., 878.];
pub const WOOFER_Y: f32 = 483.;
pub const POCKET_X: [f32; 3] = [36., 600., 1164.];
pub const POCKET_Y: [f32; 2] = [102., 729.];

impl Location {
    pub fn trails(self) -> [Trail; 3] {
        use Animal::*;
        use Entrance::*;
        use Location::*;
        let path = |animal, entrance, (x, y), (a, b), (c, d)| Trail {
            animal,
            entrance,
            anchor: vec2(x, y),
            bend: vec2(a, b),
            approach: vec2(c, d),
        };
        match self {
            // Follow the mouse cable, round the pencil point, peek out from the keyboard.
            Desktop => [
                path(Mouse, Peek, (733., 387.), (757., 280.), (911., 322.)),
                path(Beetle, Peek, (562., 532.), (641., 512.), (665., 513.)),
                path(Cat, Peek, (458., 458.), (365., 463.), (298., 555.)),
            ],
            // Skirt the coffee cup, raid a cookie and sneak past the fork.
            Dining => [
                path(Sparrow, Crumbs, (831., 390.), (886., 368.), (860., 266.)),
                path(Ant, Crumbs, (564., 641.), (524., 574.), (570., 564.)),
                path(Mouse, Crumbs, (366., 450.), (305., 432.), (349., 533.)),
            ],
            // Wind-up toys hiding behind the alarm clock, duvet and teddy.
            Bedroom => [
                path(Duck, Peek, (908., 438.), (981., 456.), (993., 426.)),
                path(Rabbit, Peek, (590., 506.), (605., 463.), (642., 459.)),
                path(Bear, Peek, (313., 502.), (296., 551.), (268., 557.)),
            ],
            Snooker => [
                path(
                    Mole,
                    Pocket,
                    (POCKET_X[2], POCKET_Y[0]),
                    (1158., 142.),
                    (1118., 130.),
                ),
                path(
                    Mouse,
                    Pocket,
                    (POCKET_X[1], POCKET_Y[1]),
                    (629., 729.),
                    (695., 731.),
                ),
                path(
                    Rabbit,
                    Pocket,
                    (POCKET_X[0], POCKET_Y[1]),
                    (87., 695.),
                    (66., 564.),
                ),
            ],
            Vinyl => [
                path(
                    Cat,
                    Music,
                    (SPEAKERS[1], WOOFER_Y),
                    (992., 469.),
                    (932., 327.),
                ),
                path(Mouse, Music, (694., 429.), (767., 435.), (781., 502.)),
                path(
                    Rabbit,
                    Music,
                    (SPEAKERS[0], WOOFER_Y),
                    (294., 530.),
                    (263., 545.),
                ),
            ],
            // Follow the seat belts and the folded edge of the road map.
            Backseat => [
                path(Dog, Peek, (908., 487.), (962., 556.), (974., 477.)),
                path(Cat, Peek, (707., 399.), (756., 420.), (792., 507.)),
                path(Bear, Peek, (441., 404.), (396., 535.), (275., 539.)),
            ],
            Beach => [
                path(Crab, Burrow, (867., 384.), (927., 404.), (907., 303.)),
                path(Gull, Peek, (508., 467.), (512., 529.), (571., 521.)),
                path(Turtle, Water, (112., 645.), (137., 584.), (183., 604.)),
            ],
            Blackboard => [
                path(Worm, Chalk, (929., 505.), (978., 460.), (933., 365.)),
                path(Mouse, Chalk, (683., 632.), (681., 596.), (640., 594.)),
                path(Rabbit, Chalk, (357., 404.), (359., 496.), (310., 523.)),
            ],
            Candy => [
                path(Bee, Stars, (820., 425.), (910., 390.), (915., 399.)),
                path(Bear, Stars, (630., 463.), (665., 472.), (701., 527.)),
                path(Ant, Crumbs, (396., 410.), (341., 422.), (257., 385.)),
            ],
            Space => [
                path(Alien, Stars, (790., 432.), (855., 399.), (921., 421.)),
                path(Dog, Stars, (528., 637.), (578., 676.), (549., 612.)),
                path(Rabbit, Stars, (341., 448.), (362., 494.), (293., 536.)),
            ],
        }
    }
}
