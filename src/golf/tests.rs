use super::*;
use KeyCode::*;

fn play(course: usize, hole: usize) -> Golf {
    let mut g = Golf::new();
    g.rebounds = fastrand::Rng::with_seed((course * 9 + hole) as u64);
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

    for _ in g.score[g.n]..g.hole.par {
        let mut best = None;
        let mut distance = f32::MAX;
        let target = g.hole.cup - g.ball;
        let entry = g.hole.feature.entry() - g.ball;
        let direct = (
            target.x.atan2(target.y),
            ((target.length() * 2.6).sqrt() / 7.).clamp(0.05, 1.),
        );
        // On a sloped green the level-ground estimate can run well short.
        let putts = (-2..=2).flat_map(|i| {
            (5..=100)
                .step_by(2)
                .map(move |p| (direct.0 + i as f32 * 0.035, p as f32 / 100.))
        });
        let banks = (1..100).map(|i| {
            let angle = (rng.f32() - 0.5) * if i % 3 == 0 { 5. } else { 1.6 };
            (direct.0 + angle, 0.19 + 0.81 * rng.f32())
        });
        let approaches = (-2..=2).flat_map(|i| {
            let aim = entry.x.atan2(entry.y) + i as f32 * 0.035;
            (0..9).map(move |j| (aim, 1. - j as f32 * 0.04))
        });
        // The island blocks the approach, so also test wider bank angles.
        let island = matches!(g.hole.terrain, Terrain::Garden(_)) && g.ball == g.hole.tee;
        let around_island = (-46..=46).step_by(2).filter(|_| island).flat_map(|deg| {
            (64..=100)
                .step_by(3)
                .map(move |p| ((deg as f32).to_radians(), p as f32 / 100.))
        });
        for (aim, power) in std::iter::once(direct)
            .chain(banks)
            .chain(approaches)
            .chain(around_island)
            .chain(putts)
        {
            let mut shot = g.clone();
            shot.aim = aim;
            shot.power = power;
            shot.shoot();
            while !shot.ready() && shot.phase == Phase::Play && shot.delay <= 0. {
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
            // Try different release times for moving gates, sails and animals.
            if ![0., 0.4, 0.8, 1.2].into_iter().any(|wait| {
                let mut g = play(c, n);
                g.tick(wait, None);
                route(g)
            }) {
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
    // Aim up the centre of the projected hillside, through the open sails.
    let target = g.ball + Vec2::Y * 3.2;
    g.pointer(art::screen(target) - Vec2::Y * 80. * world::LIFT * g.hole.surface(target).0);
    assert!(g.aim.abs() < 0.001);
    assert!((g.power - 0.8).abs() < 0.001);
    g.click(false);
    assert_eq!(g.score[0], 1);
    g.tick(6., None);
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
    // Check the first touchdown, before the ball can bank back over the hill.
    for _ in 0..240 {
        g.step();
        if g.motion.vertical.is_none() {
            break;
        }
    }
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
        g.set_roll();
        g.tick(0.2, None);
        assert!(g.motion.tunnel.is_some());
        for _ in 0..480 {
            if g.motion.tunnel.is_none() {
                break;
            }
            g.step();
        }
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
    g.set_roll();
    g.tick(0.35, None);
    assert!(g.velocity.y < 0. && g.ball.y < 3.);
    g.ball = vec2(0., 8.8);
    g.velocity = Vec2::Y;
    g.set_roll();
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

// A shortcut counts only after the ball uses the stunt and comes to rest
// on the far side, with enough strokes left to finish at par.
fn through_stunt(mut g: Golf, aim: f32, power: f32) -> bool {
    g.aim = aim;
    g.power = power;
    g.shoot();
    let mut used = false;
    while !g.ready() && g.phase == Phase::Play && g.delay <= 0. {
        g.step();
        used |= match g.hole.feature.kind {
            Stunt::Jump => g.motion.height > 0. && g.ball.y > 5.6,
            Stunt::Loop => g.motion.rail.is_some_and(|(angle, _)| angle > 5.),
            Stunt::Tunnel => g.motion.tunnel.is_some_and(|(u, _)| u > 0.95),
            _ => unreachable!(),
        };
    }
    used && (g.phase == Phase::Sunk || (g.ready() && g.ball.y > 6.2 && route(g)))
}

#[test]
fn every_ramp_loop_and_tunnel_has_a_playable_route_to_the_cup() {
    for (c, course) in COURSES.iter().enumerate() {
        for n in 0..9 {
            let g = play(c, n);
            let f = g.hole.feature;
            if !matches!(f.kind, Stunt::Jump | Stunt::Loop | Stunt::Tunnel) {
                continue;
            }
            let entry = f.entry() - g.ball;
            let aim = entry.x.atan2(entry.y).to_degrees().round();
            // Try whole degrees and a few release times for moving obstacles.
            let playable = [0., 0.5, 1.].into_iter().any(|wait| {
                let mut tee = g.clone();
                tee.tick(wait, None);
                (-6..=6).any(|offset| {
                    let angle = (aim + offset as f32).to_radians();
                    (64..=100)
                        .rev()
                        .step_by(4)
                        .any(|power| through_stunt(tee.clone(), angle, power as f32 / 100.))
                })
            });
            assert!(playable, "{} hole {} via {:?}", course.name, n + 1, f.kind);
        }
    }
}

#[test]
fn jump_power_selects_water_sand_or_far_green() {
    for (power, water, sand) in [(0.65, true, false), (0.84, false, true), (1., false, false)] {
        let mut g = play(0, 3);
        g.power = power;
        g.shoot();
        while g.velocity != Vec2::ZERO {
            g.step();
        }
        assert_eq!(g.delay > 0., water);
        assert_eq!(g.hole.bunker(g.ball), sand);
        if !water {
            assert!(g.ball.y > 6.2 && route(g));
        }
    }
}

#[test]
fn loop_entry_steers_the_exit() {
    for side in [-1., 1.] {
        let mut g = play(0, 4);
        g.aim = side * 0.06;
        g.power = 0.96;
        g.shoot();
        g.tick(1.9, None);
        assert!(g.ball.y > 5. && g.velocity.x * side > 0.3);
    }
}

#[test]
fn a_soft_putt_can_drop_where_a_hard_or_grazing_shot_runs_past() {
    for (offset, power, sunk) in [(0., 0.23, true), (0.17, 0.23, false), (0., 1., false)] {
        let mut g = play(0, 0);
        g.ball = g.hole.cup + vec2(offset, -0.35);
        g.aim = 0.;
        g.power = power;
        g.shoot();
        while g.phase == Phase::Play && g.ball.y < g.hole.cup.y + 0.2 && g.velocity != Vec2::ZERO {
            g.step();
        }
        assert_eq!(g.phase == Phase::Sunk, sunk);
        if !sunk {
            assert!(g.ball.y > g.hole.cup.y);
        }
    }
}

#[test]
fn only_hard_banks_vary_with_luck() {
    let bank = |speed, seed| {
        let mut g = play(0, 0);
        g.rebounds = fastrand::Rng::with_seed(seed);
        g.ball = vec2(0., 12. - R);
        g.velocity = Vec2::Y * speed;
        g.step();
        -g.velocity.y
    };
    assert_eq!(bank(2., 1), bank(2., 2));
    assert_ne!(bank(6., 1), bank(6., 2));
    for seed in 0..20 {
        assert!((4.6..5.4).contains(&bank(6., seed)));
    }
}

#[test]
fn covered_passages_are_downhill_and_drain_even_from_rest() {
    for (c, course) in COURSES.iter().enumerate() {
        for n in 0..9 {
            let mut g = play(c, n);
            let f = g.hole.feature;
            let point = |u| match f.kind {
                Stunt::Tunnel => f.bend(u),
                _ => f.p + Vec2::Y * ((2. * u - 1.) * stunts::FRONT),
            };
            if !matches!(f.kind, Stunt::Mill | Stunt::Cottage | Stunt::Tunnel) {
                continue;
            }
            for i in 0..20 {
                let u = i as f32 / 20.;
                assert!(g.hole.surface(point(u)).0 > g.hole.surface(point(u + 0.05)).0);
            }
            g.ball = point(0.05);
            if f.kind == Stunt::Tunnel {
                g.motion.tunnel = Some((0.05, 0.));
            }
            assert!(g.in_tunnel() && !g.ready());
            for _ in 0..240 * 8 {
                g.step();
                if !g.in_tunnel() {
                    break;
                }
            }
            assert!(
                !g.in_tunnel() && g.ball.y >= point(1.).y,
                "{} {}",
                course.name,
                n + 1
            );
            assert!(g.velocity.y > 0. && g.spin.x < 0.);
        }
    }
}

#[test]
fn weak_backwards_entry_rolls_back_out_of_the_pipe() {
    let mut g = play(0, 5);
    let end = g.hole.feature.bend(1.);
    g.ball = end + Vec2::Y * 0.005;
    g.velocity = -Vec2::Y * 0.35;
    g.set_roll();
    g.tick(0.25, None);
    assert!(g.in_tunnel() && g.velocity.y < 0.);
    g.tick(2., None);
    assert!(!g.in_tunnel() && g.ball.y >= end.y);
}

#[test]
fn glancing_rails_exchange_sidespin_and_sideways_speed() {
    let bank = |spin| {
        let mut g = play(0, 0);
        g.ball = vec2(0., 12. - R);
        g.velocity = vec2(1., 2.8);
        g.set_roll();
        g.spin.z = spin;
        g.step();
        assert!(g.velocity.y < 0.);
        g
    };
    let plain = bank(0.);
    assert!(plain.spin.z > 0. && plain.velocity.x < 1.);
    assert!(bank(15.).velocity.x > plain.velocity.x && bank(-15.).velocity.x < plain.velocity.x);
}

#[test]
fn ice_preserves_slip_and_sand_brakes_a_spinning_ball() {
    let on = |kind| {
        let mut g = play(0, 0);
        g.hole.objects = vec![Obstacle {
            kind,
            center: g.ball,
            r: 0.4,
        }];
        g.velocity = Vec2::Y * 3.;
        g.spin.z = 8.;
        g.tick(0.1, None);
        g
    };
    let ice = on(Kind::Ice);
    let sand = on(Kind::Sand);
    assert!(ice.velocity.y > sand.velocity.y && ice.spin.z > sand.spin.z);
    let slip = |g: &Golf| (g.velocity + g.spin.truncate().perp() * R).length();
    assert!(slip(&ice) > 1. && slip(&sand) < 0.01);
}

#[test]
fn fast_crests_launch_and_spin_is_conserved_in_flight() {
    for (speed, launch) in [(2., false), (7., true)] {
        let mut g = play(0, 0);
        g.ball = vec2(0., 4.1);
        g.velocity = Vec2::Y * speed;
        g.set_roll();
        g.spin.z = 12.;
        g.step();
        assert_eq!(g.motion.vertical.is_some(), launch);
        if launch {
            let vz = g.motion.vertical.unwrap();
            assert!(vz > 0.);
            let spin = g.spin;
            g.tick(0.08, None);
            assert!(g.motion.height > 0. && g.motion.vertical.unwrap() < vz);
            assert_eq!(g.spin, spin);
            g.tick(0.6, None);
            assert!(g.motion.vertical.is_none());
        }
    }
}

#[test]
fn ball_and_shadow_disappear_inside_a_pipe_in_both_views() {
    let mut g = play(0, 5);
    let f = g.hole.feature;
    g.velocity = Vec2::Y * 3.;
    for vr in [false, true] {
        let vertices = |g: &Golf| world::World::build(g, vr).vertices.len();
        g.ball = f.bend(0.) - Vec2::Y * 0.2;
        let before = vertices(&g);
        g.ball = f.bend(0.5);
        g.motion.tunnel = Some((0.5, 3.));
        assert!(vertices(&g) < before);
        g.motion.tunnel = None;
        g.ball = f.bend(1.) + Vec2::Y * 0.2;
        assert_eq!(vertices(&g), before);
    }
}

#[test]
fn breeze_moves_water_and_cloth_without_moving_the_pole() {
    let mut g = play(0, 3);
    let frame = |g: &Golf| {
        let mesh = world::World::build(g, false);
        let mut water = Vec::new();
        let mut flag = Vec::new();
        for v in mesh.vertices {
            // Sample the water between the bridges, away from the waterfall.
            if v.p[0].abs() < 0.9 && (4.35..5.95).contains(&v.p[1]) {
                water.push(v.p);
            }
            if (g.hole.cup.y..12.).contains(&v.p[1]) && v.p[2] == 0.24 {
                flag.push(v.p);
            }
        }
        (water, flag)
    };
    let first = frame(&g);
    g.tick(0.55, None);
    let next = frame(&g);
    assert_ne!(first.0, next.0);
    assert_ne!(first.1, next.1);
    assert_eq!(world::pennant(0., g.time), Vec3::ZERO);
    g.pause();
    g.tick(1., None);
    assert!(frame(&g) == next);
}

#[test]
fn apron_foliage_moves_a_few_pixels_and_freezes_on_pause() {
    for course in [0, 1, 3] {
        let mut g = play(course, 0);
        let before = world::World::build(&g, false);
        g.tick(1., None);
        let after = world::World::build(&g, false);
        // The apron is built last. Follow the same vertices even if a
        // moving leaf crosses the edge of the sampling area.
        let movement = before
            .vertices
            .iter()
            .rev()
            .zip(after.vertices.iter().rev())
            .filter(|(a, _)| a.p[1] < -0.1)
            .map(|(a, b)| Vec3::from(a.p).distance(Vec3::from(b.p)))
            .fold(0., f32::max);
        assert!(
            (0.001..0.09).contains(&movement),
            "{course} moved {movement} m"
        );
        g.pause();
        let time = g.time;
        g.tick(1., None);
        assert_eq!(g.time, time);
    }
}
