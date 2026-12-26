use super::*;
use KeyCode::*;

fn play(course: usize, hole: usize) -> Golf {
    let mut g = Golf::new();
    g.course = course;
    g.begin(hole);
    g
}

#[test]
fn pause_freezes_the_shot_and_cancels_pointer_capture() {
    let mut g = play(0, 0);
    g.pointer(art::screen(g.ball) + vec2(240., 0.));
    g.click(true);
    g.pause();
    g.click(false);
    assert_eq!(g.total(), 0);
    g.key(Enter, true);
    g.key(Space, true);
    g.key(Space, true);
    assert_eq!(g.total(), 1);
    g.tick(0.22, None);
    g.pause();
    let p = g.ball;
    g.tick(0.8, None);
    assert_eq!(p, g.ball);
    g.key(Enter, true);
    g.tick(0.1, None);
    assert!(g.ball.y > p.y);
    g.pause();
    g.key(KeyR, true);
    assert_eq!(g.total(), 0);
}
#[test]
fn out_of_play_preserves_the_stroke() {
    let mut g = play(1, 0);
    let Terrain::Creek(c) = g.hole.terrain else {
        panic!("Coral Keys starts on the creek")
    };
    let x = (c.decks[0].0 + c.decks[1].0) * 0.5;
    g.ball = vec2(x, c.channel(x) - c.span - 0.37);
    g.aim = 0.;
    g.shoot();
    g.tick(0.25, None);
    assert!(g.delay > 0.);
    g.tick(1., None);
    assert_eq!(g.ball, g.start);
    assert_eq!(g.total(), 1);
    assert!(g.ready())
}
#[test]
fn round_persists_only_lower_scores() {
    let mut g = play(2, 8);
    for strokes in [4, 5, 3] {
        g.begin(8);
        g.score = [strokes; 9];
        g.ball = g.hole.cup - Vec2::Y * 0.26;
        g.velocity = Vec2::Y;
        g.tick(0.1, None);
        assert_eq!(g.phase, Phase::Sunk);
        g.tick(1.3, None);
        assert_eq!(g.phase, Phase::Result);
        assert_eq!(Golf::new().best[2], 9 * strokes.min(4));
    }
}
#[test]
fn walk_and_return_do_not_move_the_ball() {
    let mut g = play(1, 4);
    let eye = g.eye;
    g.key(KeyX, true);
    g.key(ArrowUp, true);
    g.tick(1., None);
    assert!(g.eye.y > eye.y + 3.);
    g.key(KeyX, false);
    g.key(ArrowUp, false);
    g.key(KeyY, true);
    assert_eq!(g.eye, eye);
    assert_eq!(g.ball, g.hole.tee);
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        g.teleport(true, Some(vec2(1., 3.)));
        assert_eq!(g.eye, eye);
        g.teleport(false, None);
        assert_eq!(g.eye, eye + vec2(1., 3.));
    }
}

// Search playable shots using the actual simulation, including moving
// gates, banks and time to stop. Keep the closest finish for the next putt.
fn route(mut g: Golf) -> bool {
    let mut rng = fastrand::Rng::with_seed((g.course * 9 + g.n) as u64);

    for _ in 0..g.hole.par {
        let mut best = None;
        let mut distance = f32::MAX;
        for i in 0..100 {
            let mut shot = g.clone();
            let target = g.hole.cup - g.ball;
            shot.aim = target.x.atan2(target.y);
            shot.power = ((target.length() * 2.6).sqrt() / 7.).clamp(0.05, 1.);
            if i > 0 {
                shot.aim += (rng.f32() - 0.5) * if i % 3 == 0 { 5. } else { 1.6 };
                shot.power = 0.19 + 0.81 * rng.f32();
            }
            shot.shoot();
            while shot.velocity != Vec2::ZERO {
                shot.step()
            }
            if shot.phase == Phase::Sunk {
                return true;
            }
            if shot.delay > 0. {
                continue;
            }
            let d = shot.ball.distance(g.hole.cup);
            if d < distance {
                best = Some(shot);
                distance = d;
            }
        }
        let Some(next) = best else { return false };
        g = next
    }
    false
}
#[test]
fn every_hole_can_be_sunk_at_par() {
    let mut failed = Vec::new();
    for c in 0..10 {
        for n in 0..9 {
            if !route(play(c, n)) {
                failed.push((c + 1, n + 1))
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn menu_wraps_and_pointer_plays_one_stroke() {
    let mut g = Golf::new();
    g.pointer(vec2(159., 398.));
    g.click(true);
    g.click(false);
    assert_eq!(g.course, 9);
    g.key(ArrowRight, true);
    g.pointer(vec2(600., 671.));
    g.click(true);
    g.click(false);
    assert!(g.ready());
    let p = art::screen(g.ball);
    g.pointer(p);
    g.click(true);
    // Aim three metres up the centre of the projected hillside.
    let target = g.ball + Vec2::Y * 3.;
    g.pointer(art::screen(target) - Vec2::Y * 80. * world::LIFT * g.hole.surface(target).0);
    assert!(g.aim.abs() < 0.001);
    assert!((g.power - 0.75).abs() < 0.001);
    g.click(false);
    assert_eq!(g.score[0], 1);
    g.tick(5., None);
    assert_eq!(g.n, 1);
    assert_eq!(g.total(), 1);
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
#[ignore = "needs a graphics adapter"]
fn stereo_and_walk_change_the_course_view() {
    use crate::{
        Gpu, Screen,
        vr::{self, Preview, View},
    };
    use glam::{Quat, Vec3};
    let [w, h] = vr::BOARD;
    let gpu = futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, w, h));
    let preview = Preview::new(&gpu, 640, 480);
    let frame = |g: &mut Golf, x| {
        let scene = g.render(&gpu, w, h, true);
        assert!(scene.fits_vertex_buffer());
        let mesh = scene.layers.golf.as_ref().unwrap();
        assert!(std::mem::size_of_val(mesh.vertices.as_slice()) < 8 * 1024 * 1024);
        preview.frame(
            &gpu,
            scene,
            Screen::Golf,
            View {
                eye: Vec3::X * x,
                rotation: Quat::from_rotation_x(-0.35),
                half_height: 0.78,
                time: 0.,
                level: 0.,
            },
        )
    };
    let mut g = play(4, 8);
    let left = frame(&mut g, -0.032);
    let right = frame(&mut g, 0.032);
    assert_ne!(left.data(), right.data());
    g.eye = world::offset(0);
    assert_ne!(left.data(), frame(&mut g, -0.032).data());
}

#[test]
fn windmill_sail_deflects_a_shot_only_when_it_covers_the_door() {
    for (angle, open) in [(0., false), (0.77, true)] {
        let mut g = play(0, 0);
        let f = g.hole.feature;
        g.time = angle / f.rate;
        g.ball = f.p - Vec2::Y * 1.2;
        g.aim = 0.;
        g.shoot();
        g.tick(0.11, None);
        assert_eq!(g.velocity.y > 0., open);
    }
}

#[test]
fn cottage_tunnel_carries_the_ball_but_brickwork_bounces_it() {
    for (x, pass) in [(0., true), (0.77, false)] {
        let mut g = play(0, 2);
        g.hole.objects.clear();
        let f = g.hole.feature;
        g.ball = f.p + vec2(x, -1.12);
        g.aim = 0.;
        g.power = 0.25;
        g.shoot();
        g.tick(1.13, None);
        assert_eq!(g.ball.y > f.p.y + stunts::FRONT, pass)
    }
}

#[test]
fn loop_needs_momentum_and_freezes_mid_ride() {
    for (power, success) in [(0.67, false), (1., true)] {
        let mut g = play(5, 0);
        g.power = power;
        g.shoot();
        let mut peak = 0f32;
        let mut riding = false;
        for _ in 0..1100 {
            g.step();
            if g.motion.rail.is_some() {
                if !riding {
                    let p = g.ball;
                    g.pause();
                    g.tick(0.3, None);
                    assert_eq!(p, g.ball);
                    g.key(Enter, true);
                }
                riding = true;
                peak = peak.max(g.motion.height)
            } else if riding {
                break;
            }
        }
        assert!(riding && g.motion.rail.is_none());
        assert_eq!(peak > 1.5, success);
        assert_eq!(g.velocity.y > 0., success);
        assert_eq!(g.motion.height, 0.);
    }
}

#[test]
fn strong_ramp_shot_clears_water_and_lands() {
    let mut g = play(2, 0);
    g.power = 1.;
    g.shoot();
    g.tick(0.8, None);
    assert!(g.motion.height > 0.5);
    g.tick(0.6, None);
    assert!(g.ball.y > 6.);
    assert_eq!(g.motion.height, 0.);
    assert_eq!(g.delay, 0.);
}

#[test]
fn pipe_changes_lanes_in_both_directions() {
    for (u, dir) in [(0., 1.), (1., -1.)] {
        let mut g = play(0, 5);
        let f = g.hole.feature;
        g.ball = f.bend(u) - Vec2::Y * dir * 0.16;
        g.velocity = Vec2::Y * dir * 3.;
        g.tick(0.2, None);
        assert!(g.motion.tunnel.is_some());
        g.tick(1.6, None);
        assert!(g.motion.tunnel.is_none());
        assert!((g.ball.x - f.bend(1. - u).x).abs() < 0.01);
    }
}

#[test]
fn hopping_rabbit_clears_a_low_shot() {
    for (phase, clear) in [(0., false), (0.65, true)] {
        let mut g = play(0, 1);
        let f = g.hole.feature;
        g.time = phase / f.rate;
        g.ball = f.animal_pose(g.time, 0).0 - Vec2::Y * 0.43;
        g.velocity = Vec2::Y * 2.;
        g.step();
        assert_eq!(g.velocity.y > 0., clear);
    }
}

#[test]
fn all_courses_fit_the_stereo_vertex_buffer() {
    for c in 0..10 {
        let world = world::World::build(&play(c, 0), true);
        assert!(std::mem::size_of_val(world.vertices.as_slice()) < 8 * 1024 * 1024);
    }
}

#[test]
fn both_bridges_have_playable_approaches_and_a_wet_gap() {
    for course in 0..COURSES.len() {
        for n in 0..9 {
            let h = Hole::new(course, n);
            for p in [h.tee, h.cup] {
                let [left, right] = h.bounds(p.y);
                assert!(p.x > left + R && p.x < right - R);
            }
            let Terrain::Creek(c) = h.terrain else {
                continue;
            };
            let [(x, w), (u, v)] = c.decks;
            let gap = (x + u + (u - x).signum() * (w - v)) * 0.5;
            assert!(c.wet(vec2(gap, c.channel(gap))));
            for (x, w) in c.decks {
                for i in -10..=10 {
                    let y = c.y + c.half_length() * i as f32 / 10.;
                    let [left, right] = h.bounds(y);
                    assert!(left < x - w && right > x + w, "{course} {n} {x} {y}");
                    assert!(!c.wet(vec2(x, y)));
                }
            }
        }
    }
}

#[test]
fn striped_gate_intercepts_only_the_timed_route() {
    for (bridge, time, blocked) in [(0, 1.8, true), (0, 0.5, false), (1, 1.8, false)] {
        let mut g = play(1, 3);
        let Terrain::Creek(c) = g.hole.terrain else {
            panic!()
        };
        assert!(c.gated);
        g.time = time;
        g.ball = vec2(c.decks[bridge].0, c.y - 0.31);
        g.velocity = Vec2::Y * 3.;
        g.tick(0.17, None);
        assert_eq!(g.velocity.y < 0., blocked);
        assert_eq!(g.ball.y < c.y, blocked);
        assert_eq!(g.delay, 0.);
    }
}
#[test]
fn hill_breaks_a_putt_and_rock_island_reflects_it() {
    let mut g = play(0, 0);
    let center = vec2(0., 3.);
    g.hole.objects.clear();
    g.hole.terrain = Terrain::Ridge(center);
    g.ball = center + Vec2::X * 0.45;
    g.velocity = Vec2::Y;
    g.step();
    assert!(g.velocity.x > 0.);
    g.hole.terrain = Terrain::Garden(center);
    g.ball = center - Vec2::Y * (0.75 + R);
    g.velocity = Vec2::Y;
    g.step();
    assert!(g.velocity.y < 0.);
}

#[test]
fn every_hole_changes_height_and_guards_both_bypasses() {
    for c in 0..COURSES.len() {
        for n in 0..9 {
            let h = Hole::new(c, n);
            let heights = [0.85, 6., 11.15].map(|y| h.elevation(y).0);
            let max = heights.into_iter().fold(0f32, f32::max);
            let min = heights.into_iter().fold(f32::INFINITY, f32::min);
            assert!(max - min > 0.9);
            let f = h.feature;
            let y = f.p.y
                + match f.kind {
                    Stunt::Jump => -0.6,
                    Stunt::Loop => 0.4,
                    _ => 0.,
                };
            let [left, right] = h.bounds(y);
            assert!(
                h.bunker(vec2(left + R, y)) && h.bunker(vec2(right - R, y)),
                "{c} {n}"
            );
        }
    }
}

#[test]
fn weak_climb_rolls_back_and_a_descent_accelerates() {
    let mut g = play(0, 0);
    g.ball = vec2(0., 3.);
    g.velocity = Vec2::Y * 0.4;
    g.tick(0.35, None);
    assert!(g.velocity.y < 0. && g.ball.y < 3.);
    g.ball = vec2(0., 8.8);
    g.velocity = Vec2::Y;
    g.tick(0.1, None);
    assert!(g.velocity.y > 1.);
}

#[test]
fn maximum_speed_windmill_detour_needs_a_recovery_putt() {
    for side in [-1., 1.] {
        let mut g = play(0, 0);
        g.ball = vec2(1.6 * side, 5.);
        g.velocity = Vec2::Y * 8.;
        g.tick(1., None);
        assert!(g.ready() && g.hole.bunker(g.ball));
        g.aim = 0.;
        g.power = 0.8;
        g.shoot();
        g.tick(0.31, None);
        assert!(g.ball.y > 6.75 && !g.hole.bunker(g.ball));
    }
}
