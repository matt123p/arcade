//! Each local driver gets a north-up camera. The same rectangles place HUD labels.
use super::{
    Rally,
    race::{Crash, Driver, PAINT, SCALE, STEP},
};
use crate::{
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};

#[derive(Default, Clone, Copy)]
pub(super) struct Camera {
    focus: Vec2,
    lead: Vec2,
    fade: f32,
}

impl Camera {
    pub fn at(focus: Vec2) -> Self {
        Self {
            focus,
            ..Default::default()
        }
    }

    pub fn follow(&mut self, d: &Driver) {
        // A five-second off-road wreck can put the respawn point a whole
        // screen away. Change position only while this player's view is dark.
        if d.crash == Some(Crash::Explosion) {
            self.fade = ((0.45 - d.crash_time) / 0.35).clamp(0., 1.);
            return;
        }
        if self.fade >= 1. {
            self.focus = d.pos;
            self.lead = Vec2::ZERO;
        }
        self.fade = (self.fade - STEP * 4.).max(0.);
        // Filter the look-ahead separately so an impulse can't reverse the
        // view instantly. Follow the ground position even during jumps.
        let target = d.velocity.clamp_length_max(250.) * 0.16;
        self.lead = self.lead.lerp(target, STEP * 4.);
        let delta = d.pos + self.lead - self.focus;
        self.focus += (delta * 12.).clamp_length_max(400.) * STEP;
    }
}

pub fn panel(players: usize, i: usize) -> (Vec2, Vec2) {
    let cols = if players == 1 { 1. } else { 2. };
    let rows = if players <= 2 { 1. } else { 2. };
    let cell = vec2(1200. / cols, 675. / rows);
    let center = vec2(0., 79.) + cell * vec2((i % 2) as f32 + 0.5, (i / 2) as f32 + 0.5);
    (
        center,
        cell - Vec2::splat(if players == 1 { 0. } else { 4. }),
    )
}

pub fn draw(scene: &mut Scene, r: &Rally, ending: bool) {
    let players = if ending { 1 } else { r.players };
    let world = vec2(1200., 800.) * SCALE;
    let zoom = match players {
        1 => 1.72,
        2 => 1.38,
        _ => 1.04,
    };
    for i in 0..players {
        let (center, size) = panel(players, i);
        let half = size / (2. * zoom);
        let focus = r.cameras[i].focus.clamp(half, world - half);
        scene.camera(center, size, focus, zoom);
    }
    if players == 3 {
        let (center, size) = panel(3, 3);
        let scale = (size / world).min_element();
        scene.camera(center, size, world * 0.5, scale);
        for (i, d) in r.race.drivers.iter().enumerate().rev() {
            let p = center + (d.pos - world * 0.5) * scale;
            for (width, col) in [(14., 0x06142a), (10., PAINT[i])] {
                super::models::pinball::disc(scene, p.extend(195. - width), width * 0.5, col, 1.);
            }
        }
    }
    for i in 0..players {
        let d = r.race.drivers[i];
        let fade = r.cameras[i].fade;
        if fade > 0. {
            let (center, size) = panel(players, i);
            let [a, b, c, e] = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                .map(|(x, y)| (center + size * vec2(x, y)).extend(350.));
            let shade = color(0x06142a, fade);
            scene.triangle([a, b, c], shade);
            scene.triangle([a, c, e], shade);
        }
        if d.outside <= 0. {
            continue;
        }
        let (center, _) = panel(players, i);
        let aim = (r.race.track.sample(d.progress).0 - d.pos).normalize_or_zero();
        let tip = center + aim * 94.;
        for sign in [-1., 1.] {
            streak(
                scene,
                tip - aim * 18. + aim.perp() * sign * 14.,
                tip,
                7.,
                200.,
                color(0xffda80, 1.),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::racing::{
        TRACKS,
        race::{Input, RACERS, Race},
    };

    #[test]
    fn cameras_follow_their_own_drivers_through_impacts_and_stalls() {
        let mut rally = Rally::new();
        rally.players = 2;
        rally.start_race(1);
        rally.race.time = 0.;
        for i in 0..2 {
            let d = &mut rally.race.drivers[i];
            let camera = &mut rally.cameras[i];
            assert_eq!(camera.focus, d.pos);
            d.velocity = Vec2::X * 250.;
            for _ in 0..120 {
                camera.follow(d);
            }
        }
        let before = rally.cameras;
        rally.race.drivers[0].launch(-Vec2::X, 395., 0.4);
        rally.tick(0.25, None);
        assert!(rally.race.time <= 5. * STEP + 0.0001);
        for (camera, old) in rally.cameras.iter().zip(before).take(2) {
            assert!(camera.focus.distance(old.focus) < 18.);
        }
        assert!(rally.cameras[0].focus.x < rally.cameras[1].focus.x);
        rally.focus_lost();
        let paused = rally.cameras;
        rally.tick(0.25, None);
        assert_eq!(rally.cameras.map(|c| c.focus), paused.map(|c| c.focus));
    }

    #[test]
    fn distant_recovery_changes_focus_under_cover() {
        let mut d = Rally::new().race.drivers[0];
        let mut camera = Camera::at(d.pos);
        d.crash = Some(Crash::Explosion);
        for tick in (1..=84).rev() {
            d.crash_time = tick as f32 * STEP;
            camera.follow(&d);
            assert_eq!(camera.focus, d.pos);
        }
        assert_eq!(camera.fade, 1.);
        d.crash = None;
        d.pos += Vec2::Y * 800.;
        camera.follow(&d);
        assert_eq!(camera.focus, d.pos);
        assert!(camera.fade > 0.95);
        for _ in 0..32 {
            camera.follow(&d);
        }
        assert_eq!(camera.fade, 0.);
    }

    #[test]
    fn camera_motion_is_bounded_across_all_courses() {
        let mut max_step = 0f32;
        let mut max_raw = 0f32;
        for course in 0..TRACKS.len() {
            let mut race = Race::new(course, 1, [0; RACERS], 0);
            let mut keys = [Input::default(); 4];
            let mut camera = Camera::at(race.drivers[0].pos);
            let mut last_raw = camera.focus;
            for tick in 0..120 * 60 {
                let driver = race.drivers[0];
                if tick % 15 == 0 {
                    let ahead = race.track.sample(driver.progress + 70.).0;
                    keys[0].direction = Some((ahead - driver.pos).normalize_or_zero());
                }
                race.step(&keys);
                let driver = &race.drivers[0];
                let before = camera;
                camera.follow(driver);
                if before.fade == 1. {
                    last_raw = driver.pos + driver.velocity.clamp_length_max(250.) * 0.27;
                    continue;
                }
                let delta = camera.focus.distance(before.focus);
                max_step = max_step.max(delta);
                assert!(delta <= 400. * STEP + 0.001);
                assert!(camera.focus.distance(driver.pos) < 120.);
                let raw = driver.pos + driver.velocity.clamp_length_max(250.) * 0.27;
                max_raw = max_raw.max(raw.distance(last_raw));
                last_raw = raw;
            }
        }
        println!("Peak movement per physics step: raw {max_raw:.2}, filtered {max_step:.2}");
    }
}
