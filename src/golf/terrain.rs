// The mesh, bank shots, water boundary and aiming guide all sample this
// surface. Coordinates are in metres, with the tee at the near end.
use super::*;

pub const ROWS: usize = 49;
pub const DY: f32 = 12. / (ROWS - 1) as f32;

#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub y: f32,
    pub span: f32,
    pub decks: [(f32, f32); 2], // centre and half-width
    pub bend: f32,
    pub gated: bool,
}
impl Crossing {
    pub fn gate_height(self, time: f32) -> f32 {
        0.045 + 0.81 * (0.5 + (time * 2.45).sin()).clamp(0., 1.)
    }
    pub fn half_length(self) -> f32 {
        self.span + self.bend.abs() + 0.07
    }
    pub fn channel(self, x: f32) -> f32 {
        self.y + self.bend * (x * 1.64).sin()
    }
    pub fn wet(self, p: Vec2) -> bool {
        (p.y - self.channel(p.x)).abs() < self.span
            && !self.decks.iter().any(|&(x, w)| (p.x - x).abs() <= w)
    }
}
#[derive(Clone, Copy)]
pub enum Terrain {
    Creek(Crossing),
    Garden(Vec2),
    Ridge(Vec2),
}
impl Terrain {
    pub fn tip(self) -> &'static str {
        match self {
            Self::Creek(c) if c.gated => "Time the striped gate or take the wider bridge.",
            Self::Creek(c) if c.span > 0.8 => "Clear the stream. Sand guards the side bridges.",
            Self::Creek(_) => "Choose a bridge before you putt.",
            Self::Garden(_) => "Bank around the rocks. Hard banks vary a little on the rebound.",
            Self::Ridge(_) => "A soft putt bends downhill on the ridge.",
        }
    }
    // An off-centre grass mound. Its analytic gradient makes soft putts
    // break towards the low side. Height and slope vanish at the perimeter.
    pub fn surface(self, p: Vec2) -> (f32, Vec2) {
        let Self::Ridge(center) = self else {
            return (0., Vec2::ZERO);
        };
        let d = p - center;
        let inv = vec2(0.32, 0.44);
        let t = (1. - (d * d).dot(inv)).max(0.);
        (0.34 * t * t, -1.36 * t * d * inv)
    }
}
pub fn shape_green(
    control: [f32; 7],
    course: usize,
    n: usize,
    tee: Vec2,
    feature: Feature,
    objects: &mut Vec<Obstacle>,
    second: Option<Feature>,
) -> ([[Vec2; 2]; ROWS], Terrain) {
    use Stunt::*;
    // Tee and pin pockets narrow into different approaches. Keep a
    // straight run to a jump or loop and room to either side of the props.
    let launch = matches!(feature.kind, Jump | Loop);
    let loop_exit = (feature.kind == Loop).then(|| feature.track(std::f32::consts::TAU).0.x);
    let mirror = if (course + n).is_multiple_of(2) {
        1.
    } else {
        -1.
    };
    let phase = (course * 9 + n) as f32 * 1.73;
    let style = (course * 5 + n * 7) % 9;
    let station = if launch {
        if second.is_some() { 6.45 } else { 6.85 }
    } else if style % 2 == 1 || second.is_some() {
        2.97
    } else {
        9.03
    };
    // Keep the entire pipe clear of the approach and exit mounds.
    let station = if feature.kind == Tunnel {
        if station < 6. { 2.45 } else { 9.55 }
    } else {
        station
    };
    let middle = |i: usize| control[i];
    let offset = |y: f32| {
        let t = (y / 2.).min(5.99999);
        let i = t as usize;
        let a = t.fract();
        let (p, q) = (middle(i), middle(i + 1));
        let m = (q - middle(i.saturating_sub(1))) * 0.5;
        let k = (middle((i + 2).min(6)) - p) * 0.5;
        p + (q - p) * a * a * (3. - 2. * a) + a * (1. - a) * (m * (1. - a) - k * a)
    };
    let mut rows = std::array::from_fn(|i| {
        let y = i as f32 * DY;
        let end = y.min(12. - y);
        let neck = (1. - ((end - 2.25) / 1.65).abs()).max(0.);
        let wide = if launch {
            (2.5 - (y - 4.6).abs()).clamp(0., 1.)
        } else {
            (3.1 - (y - 6.).abs()).clamp(0., 1.)
        };
        let sway = if launch && y < 5. {
            0.
        } else {
            0.66 * neck * neck * mirror * (phase + y * 0.52).sin()
        };
        let x = offset(y) + sway;
        let half = (1.64 + 0.21 * (y * 1.6 + phase).sin() - 0.54 * neck).max(0.98);
        let half = half + (2.29 - half) * wide;
        let round = if end < 1.1 {
            (1. - (1. - end / 1.1).powi(2)).sqrt()
        } else {
            1.
        };
        let half = 0.26 + (half - 0.26) * round;
        [x - half, x + half].map(|x| vec2(x.clamp(-3.05, 3.05), y))
    });
    // Place a choice of routes away from the central obstacle. Open the
    // banks into a pool, rock island or sloping green at that station.
    let center = vec2(offset(station), station);
    let terrain = if feature.kind == Jump {
        Terrain::Creek(Crossing {
            y: 5.1,
            gated: false,
            span: 0.9,
            decks: [(-1.62, 0.43), (1.53, 0.51)],
            bend: 0.135 * mirror,
        })
    } else if (style < 4 || course == 1 || course == 8) && feature.kind != Tunnel {
        let side = if station < 6. { 1. } else { -1. } * mirror;
        let x = center.x;
        let first = course == 0 && n == 0;
        // A loop releases the ball on a fixed rail. Give it a bridge
        // straight ahead, with the bypass on the other side of the green.
        let decks = if let Some(exit) = loop_exit {
            [(exit, 0.46), (exit - 1.58, 0.62)]
        } else if first {
            [(0., 0.62), (-1.52, 0.62)]
        } else {
            [
                (x - 0.48 * side, if n == 0 { 0.62 } else { 0.4 }),
                (x + 1.05 * side, 0.62),
            ]
        };
        Terrain::Creek(Crossing {
            y: station,
            gated: n >= 3 && !launch,
            span: 0.48,
            bend: 0.18 * mirror,
            decks,
        })
    } else if style < 7 && !launch && feature.kind != Tunnel {
        Terrain::Garden(center)
    } else {
        Terrain::Ridge(center + Vec2::X * 0.52 * mirror)
    };
    let approach = |y: f32| {
        let entry = feature.entry();
        tee.lerp(entry, (y - tee.y) / (entry.y - tee.y)).x
    };
    for row in &mut rows {
        let y = row[0].y;
        let w = (1. - ((y - station) / 1.63).powi(2)).max(0.);
        let width = if matches!(terrain, Terrain::Ridge(_)) {
            1.65
        } else {
            2.19
        };
        row[0].x -= w * (row[0].x - (center.x - width).max(-3.12)).max(0.);
        row[1].x += w * ((center.x + width).min(3.12) - row[1].x).max(0.);
        if feature.kind == Tunnel && (tee.y..=feature.entry().y).contains(&y) {
            // Avoid a pinch point on the way to a diagonal entrance.
            let x = approach(y);
            row[0].x = row[0].x.min(x - 0.55);
            row[1].x = row[1].x.max(x + 0.55);
        }
        if let Some(x) = loop_exit
            && y > feature.p.y
        {
            // Let the ball clear the bridge before the first dogleg.
            let t = ((10.75 - y) / 2.).clamp(0., 1.);
            row[1].x += t * (x + 0.85 - row[1].x).max(0.);
        }
        if let Terrain::Creek(c) = terrain {
            // Flare out the approaches so even the outer planks are playable.
            let weight = (1. + (c.half_length() + 0.25 - (y - c.y).abs()) / 0.84).clamp(0., 1.);
            for (x, w) in c.decks {
                row[0].x -= weight * (row[0].x - (x - w - 0.15)).max(0.);
                row[1].x += weight * ((x + w + 0.15) - row[1].x).max(0.);
            }
        }
    }
    // Fit the entire moving sweep on the grass after sculpting the banks.
    objects.retain_mut(|o| {
        let row = rows[(o.center.y / DY).round() as usize];
        let clearance = o.r + if o.kind == Kind::Slider { 0.92 } else { 0.07 };
        let lo = row[0].x + clearance;
        let hi = row[1].x - clearance;
        if lo >= hi {
            return false;
        }
        o.center.x = o.center.x.clamp(lo, hi);
        // Leave space for the ball between the far bank and the first bumper.
        if let Some(x) = loop_exit
            && o.kind == Kind::Spring
            && o.center.y > feature.p.y
            && (o.center.x - x).abs() < o.r + 0.32
        {
            o.center.x = (x + (o.r + 0.32) * (o.center.x - x).signum()).clamp(lo, hi);
        }
        // Preserve a line through each entrance and off the ramp or loop.
        if o.kind == Kind::Water || (feature.kind == Tunnel && o.kind.solid()) {
            let line = match feature.kind {
                Jump => Some(feature.p.x),
                Loop => loop_exit,
                Tunnel | Mill | Cottage if o.center.y < feature.p.y => Some(approach(o.center.y)),
                _ => None,
            };
            if let Some(x) = line
                && (o.center.x - x).abs() < o.r + 0.22
            {
                o.center.x = if x - lo > hi - x { lo } else { hi };
            }
        }
        match terrain {
            Terrain::Garden(p) => o.center.distance(p) > o.r + 0.83,
            Terrain::Creek(c) => (o.center.y - c.y).abs() > o.r + c.span + 0.09,
            _ => true,
        }
    });
    if !objects.iter().any(|o| o.kind == Kind::Portal) {
        objects.retain(|o| o.kind != Kind::Exit)
    }
    if !objects.iter().any(|o| o.kind == Kind::Exit) {
        objects.retain(|o| o.kind != Kind::Portal)
    }
    (rows, terrain)
}
impl Hole {
    pub fn bounds(&self, y: f32) -> [f32; 2] {
        let i = ((y / DY) as usize).min(ROWS - 2);
        let t = (y / DY - i as f32).clamp(0., 1.);
        [0, 1].map(|s| self.banks[i][s].lerp(self.banks[i + 1][s], t).x)
    }
    pub fn nearby_walls(&self, y: f32) -> impl Iterator<Item = [Vec2; 2]> + '_ {
        let row = ((y / DY) as usize).min(ROWS - 1);
        self.banks[row.saturating_sub(1)..=(row + 2).min(ROWS - 1)]
            .windows(2)
            .flat_map(|p| [[p[0][0], p[1][0]], [p[0][1], p[1][1]]])
            .chain([self.banks[0], self.banks[ROWS - 1]])
    }
}

// Heights of the tee, obstacle platform and putting green in metres.
#[derive(Clone, Copy)]
pub struct Levels([f32; 3]);
impl Levels {
    pub fn new(course: usize, n: usize, f: Feature) -> Self {
        let pattern = (course * 3 + n * 5) % 7;
        let rise = 0.95 + 0.14 * ((course + n) % 4) as f32;
        let heights = match f.kind {
            // Keep the launch and touchdown level so flight and rail speeds
            // share the same reference plane.
            Stunt::Jump | Stunt::Loop if pattern.is_multiple_of(2) => [rise, rise, 0.],
            Stunt::Jump | Stunt::Loop => [0., 0., rise],
            _ => match pattern {
                0 | 4 => [0., rise, 0.],
                1 => [rise, 0., rise * 0.75],
                2 => [0., rise * 0.52, rise],
                3 => [rise, 0., 0.],
                5 => [rise, rise * 0.48, 0.],
                _ => [0., 0., rise],
            },
        };
        Self(heights)
    }
}
impl Hole {
    pub fn elevation(&self, y: f32) -> (f32, f32) {
        let [tee, deck, pin] = self.levels.0;
        // Join the approach and exit slopes to the two ends of the
        // covered floor. Its grade stays constant, even at the midpoint.
        let (half, grade) = match self.feature.kind {
            Stunt::Tunnel => (2., 0.05),
            Stunt::Mill | Stunt::Cottage => (stunts::FRONT, 0.08),
            _ => (0., 0.),
        };
        // Keep the low end above the VR ground plane without changing
        // the height differences between the tee, passage and pin.
        let lift = (grade * half - deck).max(0.);
        if half > 0. && (y - 6.).abs() <= half {
            return (lift + deck + (6. - y) * grade, -grade);
        }
        let (a, b, start, end) = if y < 6. {
            (tee, deck + grade * half, 1.25, (6. - half).min(4.75))
        } else {
            // Leave a level landing beyond the moat before the hill starts.
            let start = match self.feature.kind {
                Stunt::Jump | Stunt::Tunnel => 8.,
                _ => 7.25,
            };
            (deck - grade * half, pin, start, 10.75)
        };
        let u = ((y - start) / (end - start)).clamp(0., 1.);
        (
            lift + a + (b - a) * u * u * (3. - 2. * u),
            (b - a) * 6. * u * (1. - u) / (end - start),
        )
    }
    pub fn surface(&self, p: Vec2) -> (f32, Vec2) {
        let (z, slope) = self.elevation(p.y);
        let (local, gradient) = self.terrain.surface(p);
        (z + local, gradient + Vec2::Y * slope)
    }

    // Horizontal limits of the fast route. The outer lanes are deep sand.
    pub fn fairway(&self, y: f32) -> Option<[f32; 2]> {
        use Stunt::*;
        let f = self.feature;
        let d = y - f.p.y;
        let (x, w) = match f.kind {
            Mill | Cottage if d.abs() <= 0.75 => (f.p.x, stunts::SPAN),
            Tunnel if d.abs() <= 1.25 => (f.bend((d + 2.) / 4.).x, 0.55),
            Loop if (0.0..0.75).contains(&d) => (f.p.x, 0.),
            Jump if (-1.25..0.).contains(&d) => (f.p.x, 0.68),
            // A strip of sand catches short landings and balls rolling
            // back down the hill. A well struck drive can carry it.
            Jump if (6.25..7.).contains(&y) => (f.p.x, 0.),
            Rabbit | Duck | Penguin if d.abs() <= 1. => (f.p.x, 1.06),
            _ => return None,
        };
        Some([x - w, x + w])
    }
    pub fn bunker(&self, p: Vec2) -> bool {
        self.fairway(p.y).is_some_and(|[a, b]| p.x <= a || p.x >= b)
    }
}
