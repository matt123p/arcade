// Coordinates are metres across and along the green. Each pair in a routing
// card selects a bank profile and a hazard arrangement, from tee to clubhouse.
use super::{Feature, Stunt};
use Kind::*;
use glam::{Vec2, vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Post,
    Spring,
    Slider,
    Sand,
    Water,
    Ice,
    Boost,
    Vortex,
    Portal,
    Exit,
}
impl Kind {
    pub fn color(self) -> u32 {
        match self {
            Post => 0xb66a49,
            Spring => 0xff4773,
            Slider => 0xff982d,
            Sand => 0xfad080,
            Water => 0x1685e0,
            Ice => 0x8aeafa,
            Boost => 0xc5f655,
            Vortex => 0xca78fa,
            Portal | Exit => 0xff71db,
        }
    }
    pub fn solid(self) -> bool {
        matches!(self, Post | Spring | Slider)
    }
}
pub struct Course {
    pub name: &'static str,
    pub tip: &'static str,
    pub colors: [u32; 4], // ground, turf, trim, sky
    feature: Kind,
    card: &'static str,
}
pub const COURSES: [Course; 10] = [
    Course {
        name: "Pine Hollow",
        tip: "Bank off timber rails. Sand slows the ball.",
        colors: [0x174737, 0x48ad63, 0xf7bd64, 0x76bdef],
        feature: Sand,
        card: "00 11 22 33 44 55 66 77 88",
    },
    Course {
        name: "Coral Keys",
        tip: "Skirt the lagoons or lose the shot and try again.",
        colors: [0x166080, 0x2abc94, 0xffad77, 0x59d1fc],
        feature: Water,
        card: "10 32 54 26 47 61 85 73 98",
    },
    Course {
        name: "Copper Canyon",
        tip: "Red bumpers add speed. Try a double bank.",
        colors: [0x893e32, 0x78a64a, 0xffb058, 0xff9663],
        feature: Spring,
        card: "21 43 65 87 30 52 94 76 18",
    },
    Course {
        name: "Frost Fjord",
        tip: "Ice carries your shot farther. Ease off the power.",
        colors: [0x375da1, 0x369ca0, 0xd2f4ff, 0x90c8fa],
        feature: Ice,
        card: "32 54 16 78 81 23 45 67 99",
    },
    Course {
        name: "Clockwork Pier",
        tip: "Wait for the brass sliders to clear your line.",
        colors: [0x493053, 0x308f7b, 0xf5ab3a, 0xe67d75],
        feature: Slider,
        card: "42 64 86 28 51 73 95 17 39",
    },
    Course {
        name: "Rocket Ridge",
        tip: "Lime launch pads give a single burst on entry.",
        colors: [0x242352, 0x30759b, 0xfed14b, 0x463783],
        feature: Boost,
        card: "52 74 96 38 61 83 15 27 49",
    },
    Course {
        name: "Moonlit Ruins",
        tip: "Enter a pink ring to emerge at the matching star.",
        colors: [0x2d295c, 0x4865a1, 0xf391fd, 0x362673],
        feature: Portal,
        card: "62 84 36 48 71 93 25 57 19",
    },
    Course {
        name: "Cyclone Bay",
        tip: "Purple whirlpools bend your line clockwise.",
        colors: [0x103653, 0x258778, 0x6ceded, 0x5678ac],
        feature: Vortex,
        card: "72 94 46 58 31 13 65 87 29",
    },
    Course {
        name: "Cinder Keep",
        tip: "Dodge the lava pools and time the moving guards.",
        colors: [0x3b2031, 0x817040, 0xff743b, 0xcd4546],
        feature: Water,
        card: "82 14 56 68 91 43 75 37 29",
    },
    Course {
        name: "Star Carnival",
        tip: "Combine warp rings, bumpers and moving gates.",
        colors: [0x301554, 0x764fa8, 0xffc553, 0x592589],
        feature: Portal,
        card: "92 24 76 88 41 63 35 57 19",
    },
];
pub const R: f32 = 0.105;
#[derive(Clone, Copy)]
pub struct Obstacle {
    pub kind: Kind,
    pub center: Vec2,
    pub r: f32,
}
impl Obstacle {
    pub fn at(self, t: f32) -> Vec2 {
        if self.kind == Slider {
            self.center + Vec2::X * (0.83 * (2.1 * t + self.center.y).sin())
        } else {
            self.center
        }
    }
}
#[cfg_attr(test, derive(Clone))]
pub struct Hole {
    pub feature: Feature,
    pub second: Option<Feature>,
    pub levels: super::terrain::Levels,
    pub banks: [[Vec2; 2]; super::terrain::ROWS],
    pub terrain: super::terrain::Terrain,
    pub tee: Vec2,
    pub cup: Vec2,
    pub objects: Vec<Obstacle>,
    pub par: u16,
}
impl Hole {
    pub fn new(course: usize, n: usize) -> Self {
        let c = &COURSES[course];
        let code = &c.card.as_bytes()[n * 3..][..2];
        let shape = (code[0] - b'0') as usize;
        let pattern = code[1] - b'0';
        let centers = [
            [0, 0, 0, 0, 0, 0, 0],
            [-1, -1, 0, 1, 2, 2, 2],
            [2, 2, 1, 0, -2, -2, -2],
            [0, 0, -2, -2, -2, 0, 0],
            [0, 0, 2, 2, 1, 0, 0],
            [-2, -2, 0, 2, 0, -2, -2],
            [2, 2, 0, -2, 0, 2, 2],
            [-1, -1, 2, 2, 0, -2, -2],
            [1, 1, -2, 0, 2, 1, 1],
            [-2, -2, 1, 2, -1, -2, -2],
        ][shape];
        let sign = if (course + n).is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        let mid = |i: usize| centers[i] as f32 * 0.61 * sign;
        let mut control = std::array::from_fn(mid);
        let mut objects = Vec::new();
        let mut add = |row: usize, x: f32, r: f32, kind: Kind| {
            let p = vec2(mid(row) + sign * x, row as f32 * 2.);
            objects.push(Obstacle { kind, center: p, r });
            if kind == Portal {
                objects.push(Obstacle {
                    kind: Exit,
                    center: vec2(mid(5), 10.),
                    r: 0.32,
                });
            }
        };
        let special = c.feature;
        match pattern {
            0 => {
                if course > 0 {
                    add(3, 0., 0.59, special)
                }
            }
            1 => {
                add(2, -0.7, 0.45, Post);
                add(4, 0.7, 0.45, Spring);
                if course >= 4 {
                    add(3, 0., 0.45, special)
                }
            }
            2 => add(3, 0., 0.54, special),
            3 => {
                add(2, 0., 0.38, Slider);
                add(4, 0., 0.55, special)
            }
            4 => {
                add(2, 0., 0.5, special);
                for x in [-0.92, 0.92] {
                    add(4, x, 0.33, Spring)
                }
            }
            5 => {
                add(2, 0.65, 0.68, Sand);
                add(3, 0., 0.45, special);
                add(4, -0.65, 0.48, Post)
            }
            6 => {
                add(2, -0.76, 0.48, Water);
                add(2, 0.76, 0.48, Water);
                add(4, 0., 0.52, special)
            }
            7 => {
                add(2, 0., 0.45, special);
                add(3, -0.65, 0.45, Spring);
                add(4, 0., 0.39, Slider)
            }
            8 => {
                add(2, 0., 0.35, Slider);
                add(3, 0., 0.55, special);
                add(4, 0., 0.35, Slider)
            }
            _ => {
                add(1, 0.78, 0.4, Boost);
                add(2, 0., 0.42, Slider);
                add(3, 0., 0.47, special);
                add(4, 0., 0.42, Spring);
                add(5, -0.85, 0.47, Water)
            }
        }
        let mut feature = Feature::layout(course, n);
        let mut tee = vec2(mid(0), 0.85);
        // Straight approach and a wide landing zone with bypass lanes.
        if matches!(feature.kind, Stunt::Jump | Stunt::Loop) {
            control[..4].fill(0.);
            objects.retain(|o| o.center.y >= 7.);
            if feature.kind == Stunt::Loop {
                tee.x = feature.entry().x;
                // Frame the gold entry. An off-centre putt ricochets
                // outward, while a wide bank can bypass the loop entirely.
                for side in [-1., 1.] {
                    objects.push(Obstacle {
                        kind: Spring,
                        center: vec2(tee.x + side * 0.76, 3.51),
                        r: 0.31,
                    });
                }
            } else {
                tee.x = 0.;
            }
        } else {
            feature.p.x = mid(3) * 0.52;
            for x in &mut control[2..=4] {
                *x = feature.p.x + (*x - feature.p.x) * 0.27;
            }
            objects.retain(|o| (o.center.y - 6.).abs() > 1.9);
        }
        if feature.kind == Stunt::Tunnel {
            objects.retain(|o| (o.center.y - 6.).abs() > 3.);
        }
        // Keep an existing course hazard on the approach to the crossing.
        if course == 1 && n == 0 {
            objects.push(Obstacle {
                kind: Water,
                center: vec2(mid(1) + 0.68, 2.7),
                r: 0.55,
            });
        }
        let second = if n >= 6 && !feature.animal() && feature.kind != Stunt::Tunnel {
            let kind = match course {
                1 | 4 | 7 => Stunt::Duck,
                3 => Stunt::Penguin,
                _ => Stunt::Rabbit,
            };
            let p = vec2(control[4], 8.);
            objects.retain(|o| (o.center.y - p.y).abs() > 1.7);
            Some(Feature {
                kind,
                p,
                rate: feature.rate * 0.79,
            })
        } else {
            None
        };
        if !objects.iter().any(|o| o.kind == Portal) {
            objects.retain(|o| o.kind != Exit)
        }
        // Offset a themed risk on the approach or the landing green.
        // Preserve clear exits for the pipe and entrances for the loop.
        if n > 0 && !objects.iter().any(|o| o.kind == special) {
            let row = if matches!(feature.kind, Stunt::Jump | Stunt::Loop) {
                5
            } else {
                1
            };
            let x = mid(row) + sign * 0.73;
            let center = vec2(x, 2. * row as f32);
            if objects
                .iter()
                .all(|o| o.center.distance(center) > o.r + 0.51)
            {
                if special == Portal && row == 5 {
                    objects.push(Obstacle {
                        kind: Spring,
                        center,
                        r: 0.36,
                    });
                } else {
                    objects.push(Obstacle {
                        kind: special,
                        center,
                        r: 0.44,
                    });
                    if special == Portal {
                        objects.push(Obstacle {
                            kind: Exit,
                            center: vec2(mid(5), 10.),
                            r: 0.32,
                        });
                    }
                }
            }
        }
        let (banks, terrain) =
            super::terrain::shape_green(control, course, n, tee, feature, &mut objects, second);
        Self {
            levels: super::terrain::Levels::new(course, n, feature),
            terrain,
            feature,
            second,
            banks,
            tee,
            cup: vec2(mid(6) + sign * (course % 3) as f32 * 0.27, 11.15),
            objects,
            par: 2
                + u16::from(shape >= 3 || feature.animal())
                + u16::from(pattern >= 6 || second.is_some()),
        }
    }
}
