//! Each local driver gets a north-up camera. The same rectangles place HUD labels.
use super::{
    Rally,
    race::{PAINT, SCALE},
};
use crate::{
    model::{color, streak},
    render::Scene,
};
use glam::{Vec2, vec2};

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
        let driver = r.race.drivers[i];
        // Lead the car in the direction of travel while keeping the road visible.
        let lead = driver.velocity.clamp_length_max(250.) * 0.27;
        let half = size / (2. * zoom);
        let focus = (driver.pos + lead).clamp(half, world - half);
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
