mod art;
mod course;
mod physics;
mod stunts;
mod terrain;
use stunts::{Feature, Motion, Stunt};
use terrain::Terrain;
pub(crate) mod world;
use crate::{audio::Audio, launcher, pause, storage};
use course::*;
use glam::{Vec2, Vec3, vec2};
use winit::keyboard::KeyCode;

const SAVE: &str = "golf-best.txt";
const STEP: f32 = 1. / 240.;
const ROLLING_GRAVITY: f32 = 7.;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Choose,
    Play,
    Paused,
    Sunk,
    Result,
}
#[cfg_attr(test, derive(Clone))]
pub struct Golf {
    course: usize,
    n: usize,
    hole: Hole,
    phase: Phase,
    score: [u16; 9],
    best: [u16; 10],
    ball: Vec2,
    motion: Motion,
    velocity: Vec2,
    spin: Vec3,
    start: Vec2,
    aim: f32,
    power: f32,
    time: f32,
    rest: f32,
    delay: f32,
    rolling: f32,
    rebounds: fastrand::Rng,
    inside: u32,
    mouse: Vec2,
    drag: bool,
    held: [bool; 4],
    walk: bool,
    eye: Vec2,
    teleport: Option<Vec2>,
    dirty: bool,
    prompts: crate::prompts::Prompts,
    save_records: bool,
    muted: bool,
    sound: Option<(f32, f32, f32)>,
}
impl Golf {
    pub fn new() -> Self {
        let mut best = [0; 10];
        if let Some(data) = storage::load(SAVE) {
            for (v, s) in best.iter_mut().zip(data.split_whitespace()) {
                *v = s.parse().unwrap_or(0)
            }
        }
        Self {
            course: 0,
            n: 0,
            hole: Hole::new(0, 0),
            phase: Phase::Choose,
            score: [0; 9],
            best,
            ball: Vec2::ZERO,
            motion: Motion::default(),
            velocity: Vec2::ZERO,
            spin: Vec3::ZERO,
            start: Vec2::ZERO,
            aim: 0.,
            power: 0.72,
            time: 0.,
            rest: 0.,
            delay: 0.,
            rolling: 0.,
            rebounds: fastrand::Rng::new(),
            inside: 0,
            mouse: Vec2::ZERO,
            drag: false,
            held: [false; 4],
            walk: false,
            eye: Vec2::ZERO,
            teleport: None,
            dirty: true,
            prompts: Default::default(),
            save_records: true,
            muted: false,
            sound: None,
        }
    }
    pub fn show(&mut self, p: Vec2) {
        self.dirty = true;
        self.mouse = p;
    }
    fn enter(&mut self, p: Phase) {
        self.phase = p;
        self.held = [false; 4];
        self.walk = false;
        self.teleport = None;
        self.drag = false;
        self.dirty = true;
    }
    pub fn quit(&mut self) {
        self.enter(Phase::Choose)
    }
    pub fn layout(&self) -> &'static str {
        if matches!(self.phase, Phase::Choose | Phase::Result) {
            "golf-menu"
        } else {
            "golf"
        }
    }
    pub fn paused(&self) -> bool {
        self.phase == Phase::Paused
    }
    pub fn pause(&mut self) {
        if self.phase == Phase::Play {
            self.enter(Phase::Paused)
        }
    }
    fn begin(&mut self, n: usize) {
        self.enter(Phase::Play);
        self.n = n;
        if n == 0 {
            self.score = [0; 9]
        }
        self.hole = Hole::new(self.course, n);
        self.ball = self.hole.tee;
        self.motion = Motion::default();
        self.velocity = Vec2::ZERO;
        self.spin = Vec3::ZERO;
        self.delay = 0.;
        self.reset_aim();
        self.recall();
    }
    fn reset_aim(&mut self) {
        let d = self.hole.cup - self.ball;
        self.aim = d.x.atan2(d.y);
        if self.ball == self.hole.tee && matches!(self.hole.feature.kind, Stunt::Jump | Stunt::Loop)
        {
            self.aim = 0.;
        }
        self.power = if d.length() > 4. { 0.57 } else { 0.32 };
    }
    fn recall(&mut self) {
        let mut stance = self.ball - Vec2::Y * 1.72;
        let f = self.hole.feature;
        if matches!(f.kind, Stunt::Mill | Stunt::Cottage)
            && (stance.y - f.p.y).abs() < stunts::FRONT + 0.3
            && (stance.x - f.p.x).abs() < stunts::SPAN + 0.2
        {
            // The usual return point may be inside the roof. Step sideways
            // onto the nearer bypass lane, level with the tunnel exit.
            let side = if stance.x < f.p.x { -1. } else { 1. };
            stance = vec2(f.p.x + side * 1.66, f.p.y + stunts::FRONT + 0.2);
        }
        self.eye = world::offset(self.n) + stance;
    }
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub fn teleport(&mut self, held: bool, point: Option<Vec2>) {
        if self.phase != Phase::Play {
            return;
        }
        if held {
            self.teleport = point.map(|p| (self.eye + p).clamp(vec2(-14., -4.), vec2(14., 48.)))
        } else if let Some(destination) = self.teleport.take() {
            self.eye = destination
        }
    }
    fn direction(&self) -> Vec2 {
        vec2(self.aim.sin(), self.aim.cos())
    }
    fn in_tunnel(&self) -> bool {
        let f = self.hole.feature;
        let d = self.ball - f.p;
        self.motion.tunnel.is_some()
            || (matches!(f.kind, Stunt::Mill | Stunt::Cottage)
                && d.x.abs() < stunts::HALF
                && d.y.abs() < stunts::FRONT)
    }
    fn ready(&self) -> bool {
        self.phase == Phase::Play
            && self.motion.rail.is_none()
            && self.motion.height == 0.
            && self.motion.vertical.is_none()
            && !self.in_tunnel()
            && self.velocity == Vec2::ZERO
            && self.spin == Vec3::ZERO
            && self.delay <= 0.
    }
    fn shoot(&mut self) {
        if !self.ready() || self.walk {
            return;
        }
        self.velocity = self.direction() * self.power * 7.;
        self.set_roll();
        self.start = self.ball;
        self.inside = 0;
        self.rolling = 0.;
        self.score[self.n] = self.score[self.n].saturating_add(1);
        self.sound = Some((540., 180., 0.07));
        self.dirty = true;
    }
    fn total(&self) -> u16 {
        self.score.iter().copied().fold(0, u16::saturating_add)
    }
    fn advance(&mut self) {
        if self.n < 8 {
            self.begin(self.n + 1);
            return;
        }
        self.enter(Phase::Result);
        if !self.save_records {
            return;
        }
        let score = self.total();
        let best = &mut self.best[self.course];
        if *best == 0 || score < *best {
            *best = score;
            let data = self.best.map(|s| s.to_string()).join(" ");
            if let Err(e) = storage::save(SAVE, &data) {
                eprintln!("Golf save: {e}")
            }
        }
    }
    fn splash(&mut self) {
        self.delay = 0.78;
        self.velocity = Vec2::ZERO;
        self.spin = Vec3::ZERO;
        self.motion = Motion::default();
        self.dirty = true;
        self.sound = Some((420., 75., 0.32));
    }
    fn can_drop(&self) -> bool {
        let to_cup = self.hole.cup - self.ball;
        const RIM: f32 = 0.195;
        if self.motion.height > 0. || to_cup.length_squared() >= RIM * RIM {
            return false;
        }
        // A grazing putt spends less time over the opening. Scale the
        // capture speed by the length of the chord across the cup.
        let offset = to_cup.perp_dot(self.velocity.normalize_or_zero()) / RIM;
        self.velocity.length_squared() < 1.8_f32.powi(2) * (1. - offset * offset)
    }
    fn step(&mut self) {
        self.time += STEP;
        if self.phase == Phase::Sunk {
            self.delay -= STEP;
            if self.delay <= 0. {
                self.advance()
            }
            return;
        }
        let axis = vec2(
            f32::from(self.held[1]) - f32::from(self.held[0]),
            f32::from(self.held[2]) - f32::from(self.held[3]),
        );
        if self.walk {
            self.eye = (self.eye + axis.clamp_length_max(1.) * STEP * 4.)
                .clamp(vec2(-14., -4.), vec2(14., 48.))
        } else if self.ready() && !self.drag {
            self.aim += axis.x * STEP * 1.35;
            self.power = (self.power + axis.y * STEP * 0.5).clamp(0.05, 1.)
        }
        if self.delay > 0. {
            self.delay -= STEP;
            if self.delay <= 0. {
                self.ball = self.start;
                self.reset_aim();
                self.dirty = true
            }
            return;
        }
        if let Some((u, speed)) = self.motion.tunnel {
            self.through(self.hole.feature, u, speed);
            return;
        }
        if self.ready() {
            return;
        }
        self.rolling += STEP;
        let feature = self.hole.feature;
        if let Some((a, speed)) = self.motion.rail {
            self.ride(feature, a, speed);
            return;
        }
        let old = self.ball;
        let airborne = self.motion.vertical.is_some();
        self.travel();
        self.feature_hit(feature, old);
        if self.motion.rail.is_some() || self.motion.tunnel.is_some() {
            return;
        }
        if let Some(second) = self.hole.second {
            self.feature_hit(second, old)
        }
        if self.motion.height <= 0. {
            match self.hole.terrain {
                Terrain::Creek(stream) if stream.wet(self.ball) => {
                    self.splash();
                    return;
                }
                Terrain::Creek(c) if c.gated && c.gate_height(self.time) < 0.035 + 2. * R => {
                    let (x, w) = c.decks[0];
                    let d = self.ball.y - c.y;
                    if (self.ball.x - x).abs() <= w && d.abs() < R + 0.055 {
                        self.bounce(Vec2::Y * d.signum(), R + 0.055 - d.abs(), Vec2::ZERO)
                    }
                }
                Terrain::Garden(p) => {
                    let delta = self.ball - p;
                    if delta.length() < 0.75 + R {
                        self.bounce(
                            delta.normalize_or_zero(),
                            0.75 + R - delta.length(),
                            Vec2::ZERO,
                        )
                    }
                }
                _ => {}
            }
            let (_, slope) = self.hole.surface(self.ball);
            self.velocity -= slope * physics::GRAVITY * STEP;
            if self.hole.bunker(self.ball) && (airborne || !self.hole.bunker(old)) {
                // A ball plunging into deep sand loses momentum. A recovery
                // putt starts inside, so it only fights rolling resistance.
                self.velocity *= 0.31;
                self.spin *= 0.31;
                self.sound = Some((155., 62., 0.12));
            }
        }
        let mut ground = if self.in_tunnel() {
            physics::CHUTE
        } else {
            physics::TURF
        };
        let mut mask = 0;
        for (i, o) in self.hole.objects.iter().enumerate() {
            if self.motion.height > if o.kind.solid() { 0.34 } else { 0. } {
                continue;
            }
            let delta = self.ball - o.at(self.time);
            let d = delta.length();
            if o.kind.solid() {
                if d < o.r + R {
                    let normal = delta.try_normalize().unwrap_or(Vec2::Y);
                    self.ball += normal * (o.r + R - d);
                    let surface = if o.kind == Kind::Slider {
                        (o.at(self.time) - o.at(self.time - STEP)) / STEP
                    } else {
                        Vec2::ZERO
                    };
                    let v = (self.velocity - surface).dot(normal);
                    if v < 0. {
                        let spring = o.kind == Kind::Spring;
                        Self::impact(
                            &mut self.velocity,
                            &mut self.spin,
                            normal,
                            surface,
                            if spring { 1.25 } else { 0.83 },
                            if spring { 0.5 } else { 0.2 },
                        );
                        self.sound = Some((320., 660., 0.06));
                    }
                }
                continue;
            }
            if d >= o.r {
                continue;
            }
            mask |= 1 << i;
            match o.kind {
                Kind::Water => {
                    self.splash();
                    return;
                }
                Kind::Sand => ground = physics::SAND,
                Kind::Ice => ground = physics::ICE,
                Kind::Boost if self.inside & (1 << i) == 0 => self.velocity *= 1.65,
                Kind::Vortex => self.velocity = Vec2::from_angle(-STEP * 2.6).rotate(self.velocity),
                Kind::Portal => {
                    if let Some(exit) = self.hole.objects.iter().find(|x| x.kind == Kind::Exit) {
                        self.ball = exit.center;
                        self.velocity *= 0.55;
                        self.spin *= 0.55;
                        self.sound = Some((280., 1100., 0.18))
                    }
                }
                _ => {}
            }
        }
        self.inside = mask;
        for [a, b] in self.hole.nearby_walls(self.ball.y) {
            let edge = b - a;
            let near = a + edge * ((self.ball - a).dot(edge) / edge.length_squared()).clamp(0., 1.);
            let delta = self.ball - near;
            if delta.length() < R {
                let normal = delta.normalize_or_zero();
                self.ball = near + normal * R;
                let speed = self.velocity.dot(normal);
                if speed < 0. {
                    // A hard bank can catch a lively or dead spot on the rail.
                    // Leave soft banks and direct putts predictable.
                    let variation = ((-speed - 3.) / 3.).clamp(0., 1.);
                    let bounce = 0.84 + variation * (self.rebounds.f32() - 0.5) * 0.12;
                    Self::impact(
                        &mut self.velocity,
                        &mut self.spin,
                        normal,
                        Vec2::ZERO,
                        bounce,
                        0.23,
                    );
                    if speed < -0.5 {
                        self.sound = Some((230., 145., 0.05))
                    }
                }
            }
        }
        if self.can_drop() {
            self.enter(Phase::Sunk);
            self.delay = 1.15;
            self.ball = self.hole.cup;
            self.velocity = Vec2::ZERO;
            self.spin = Vec3::ZERO;
            self.sound = Some((580., 1160., 0.24));
            return;
        }
        if self.motion.height > 0. {
            return;
        }
        if self.hole.bunker(self.ball) && ground.0 < physics::BUNKER.0 {
            ground = physics::BUNKER;
        }
        let (drag, grip) = ground;
        self.ground_contact(drag, grip);
        // A sliding ball may momentarily have no forward speed while its
        // remaining spin is still enough to change direction.
        if self.in_tunnel() || (self.spin.truncate().length() * R > 0.05 && self.rolling < 10.) {
            return;
        }
        let speed = self.velocity.length();
        if speed < 0.045 && self.rolling < 10. {
            let gravity = -ROLLING_GRAVITY * self.hole.surface(self.ball).1;
            if gravity.length() > drag + 0.18 {
                self.velocity = gravity.normalize() * 0.05;
                return;
            }
        }
        if speed < 0.045 || self.rolling > 10. {
            self.velocity = Vec2::ZERO;
            self.spin = Vec3::ZERO;
            self.reset_aim();
            self.dirty = true;
        }
    }
    pub fn tick(&mut self, dt: f32, audio: Option<&Audio>) -> bool {
        if self.phase == Phase::Choose {
            self.time += dt
        }
        if matches!(self.phase, Phase::Play | Phase::Sunk) {
            self.rest += dt;
            while self.rest >= STEP {
                self.rest -= STEP;
                self.step();
                if self.phase == Phase::Result {
                    break;
                }
            }
        }
        if let Some((a, b, s)) = self.sound.take()
            && !self.muted
            && let Some(audio) = audio
        {
            audio.sweep(a, b, s)
        }
        true
    }
    pub fn pointer(&mut self, p: Vec2) {
        let old = self.target();
        self.mouse = p;
        if old != self.target() {
            self.dirty = true
        }
        if self.drag && self.ready() {
            let d = p - self.ball_screen();
            // Undo the map projection at the target, including lateral break.
            let target = self.ball + vec2(d.y, d.x) / 80.;
            let mut flat = target;
            for _ in 0..3 {
                flat.x = target.x
                    + world::LIFT * (self.hole.surface(flat).0 - self.hole.surface(self.ball).0);
            }
            self.aim = (flat.x - self.ball.x).atan2(flat.y - self.ball.y);
            self.power = (flat.distance(self.ball) / 4.).clamp(0.05, 1.)
        }
    }
    fn target(&self) -> Option<KeyCode> {
        use KeyCode::*;
        let p = self.mouse;
        if launcher::HOME.hit(p) {
            return Some(F1);
        }
        if self.phase == Phase::Paused {
            if launcher::hit(p, 475., 543., 196., 44.) {
                return Some(KeyR);
            }
            if launcher::hit(p, 725., 543., 196., 44.) {
                return Some(KeyC);
            }
            return pause::button(p, Enter, KeyQ);
        }
        if launcher::hit(p, 1118., 48., 118., 44.) {
            return Some(KeyM);
        }
        if launcher::hit(p, 600., 671., 272., 58.)
            && matches!(self.phase, Phase::Choose | Phase::Result)
        {
            return Some(Enter);
        }
        if self.phase == Phase::Choose {
            if launcher::hit(p, 159., 398., 72., 72.) {
                return Some(ArrowLeft);
            }
            if launcher::hit(p, 1041., 398., 72., 72.) {
                return Some(ArrowRight);
            }
        }
        if self.phase == Phase::Play && launcher::hit(p, 963., 48., 130., 44.) {
            return Some(KeyP);
        }
        None
    }
    pub fn interactive(&self) -> bool {
        self.target().is_some() || (self.ready() && (100.0..700.).contains(&self.mouse.y))
    }
    pub fn click(&mut self, down: bool) -> bool {
        if down {
            if let Some(k) = self.target() {
                return self.key(k, true);
            }
            if self.ready() && (100.0..700.).contains(&self.mouse.y) {
                self.drag = true;
                self.pointer(self.mouse)
            }
        } else if self.drag {
            self.drag = false;
            if self.mouse.distance(self.ball_screen()) > 12. {
                self.shoot()
            }
        }
        false
    }
    pub fn key(&mut self, key: KeyCode, down: bool) -> bool {
        use KeyCode::*;
        if self.paused() && key == KeyQ && down {
            self.quit();
            return true;
        }
        if key == F1 && down {
            self.pause();
            return true;
        }
        if key == KeyM && down {
            self.muted = !self.muted;
            self.dirty = true
        }
        if self.phase == Phase::Play {
            match key {
                ArrowLeft | KeyA => self.held[0] = down,
                ArrowRight | KeyD => self.held[1] = down,
                ArrowUp | KeyW => self.held[2] = down,
                ArrowDown | KeyS => self.held[3] = down,
                KeyX => self.walk = down,
                KeyY if down => self.recall(),
                Space | Enter if down => self.shoot(),
                KeyP | Escape if down => self.pause(),
                _ => {}
            }
        } else if down {
            match (self.phase, key) {
                (Phase::Choose, ArrowLeft | ArrowUp | KeyA | KeyW) => {
                    self.course = (self.course + 9) % 10
                }
                (Phase::Choose, ArrowRight | ArrowDown | KeyD | KeyS) => {
                    self.course = (self.course + 1) % 10
                }
                (Phase::Choose, Space | Enter) => self.begin(0),
                (Phase::Choose, Escape) => return true,
                (Phase::Result, Space | Enter | Escape) => {
                    self.course = (self.course + 1) % 10;
                    self.quit()
                }
                (Phase::Paused, KeyR) => self.begin(0),
                (Phase::Paused, KeyC) => self.quit(),
                (Phase::Paused, Space | Enter | Escape | KeyP) => self.enter(Phase::Play),
                _ => {}
            }
            self.dirty = true;
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn preview(args: &[String]) -> Self {
        let mut g = Self::new();
        g.rebounds = fastrand::Rng::with_seed(0);
        g.save_records = false;
        let number = |i| {
            args.get(i)
                .and_then(|s: &String| s.parse::<usize>().ok())
                .unwrap_or(1)
                .saturating_sub(1)
        };
        g.course = number(1).min(9);
        if args.get(1).is_some() {
            g.begin(number(2).min(8));
            if let Some(t) = args.get(3).and_then(|s| s.parse::<f32>().ok()) {
                if matches!(g.hole.feature.kind, Stunt::Jump | Stunt::Loop) {
                    g.power = 1.;
                }
                g.shoot();
                g.tick(t.clamp(0., 8.), None);
            }
        }
        g
    }
}

#[cfg(test)]
mod tests;
