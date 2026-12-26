use super::*;
#[test]
fn bonus_and_jackpot() {
    for id in 0..10 {
        let mut g = Game::new(id);
        g.launch(0.65);
        for i in 0..g.pops.len() {
            g.hit(i, 700.);
        }
        assert_eq!(g.rounds, 1);
        assert_eq!(g.bonus, 12.);
        assert!(g.pops.iter().all(|b| !b.lit));
        let prior = g.score;
        let target = g.lane;
        g.balls[0].p = LANES[target];
        g.balls[0].v = Vec2::ZERO;
        g.step();
        assert_eq!(g.score, prior + 10000);
        assert_ne!(g.lane, target);
        assert_eq!(g.balls.len(), if id == 0 { 3 } else { 1 });
    }
}
#[test]
fn two_ramp_returns_only_split_on_speedway() {
    for (id, &(_, shot)) in shots::SHOTS.iter().enumerate() {
        if !matches!(shot, shots::Shot::Ramp { .. }) {
            continue;
        }
        let mut g = Game::new(id);
        g.launch(0.65);
        for count in 1..=2 {
            g.balls[0].transit = Some(toys::Transit::Wire(0.999));
            g.balls[0].v.y = -700.;
            g.step();
            assert_eq!(g.switches.made, count);
            assert_eq!(g.balls.len(), if id == 0 && count == 2 { 3 } else { 1 });
        }
        for ball in &mut g.balls {
            ball.p = vec2(200., 720.);
        }
        g.step();
        assert_eq!(g.phase, Phase::Saved);
        while g.phase == Phase::Saved {
            g.step();
        }
        assert_eq!(g.phase, Phase::Ready);
        g.launch(0.65);
        assert_eq!(g.toys.released, id == 0);
        assert_eq!(g.switches.made, 2);
        g.balls[0].p = vec2(200., 720.);
        g.step();
        while g.phase == Phase::Drain {
            g.step();
        }
        assert_eq!(g.phase, Phase::Ready);
        assert!(!g.toys.released);
        assert_eq!(g.switches.made, 0);
    }
}
#[test]
fn multiball_contacts_and_last_drain() {
    let mut g = Game::new(0);
    g.launch(0.65);
    g.toys.request_split = true;
    g.step();
    assert_eq!(g.balls.len(), 3);
    g.balls[0] = Ball::new(vec2(170., 530.), vec2(250., 0.));
    g.balls[1] = Ball::new(vec2(189., 530.), vec2(-250., 0.));
    g.step();
    assert!(g.balls[0].v.x < 0. && g.balls[1].v.x > 0.);
    for b in &mut g.balls[..2] {
        b.p = vec2(200., 704.);
        b.v = vec2(0., 650.);
    }
    g.step();
    assert_eq!(g.balls.len(), 1);
    assert_eq!(g.phase, Phase::Live);
    g.toys.request_split = true;
    g.step();
    assert_eq!(g.balls.len(), 1);
    g.save = 0.;
    g.balls[0].p = vec2(200., 704.);
    g.balls[0].v = vec2(0., 650.);
    g.step();
    assert_eq!(g.phase, Phase::Drain);
}
#[test]
fn vault_and_breakable_ice() {
    for id in [2, 4] {
        let mut g = Game::new(id);
        g.launch(0.65);
        let mut b = Ball::new(vec2(200., 500.), Vec2::ZERO);
        for r in toys::gates(g.special())
            .iter()
            .skip(if id == 2 { 3 } else { 0 })
        {
            b.p = r.a.lerp(r.b, 0.5) + Vec2::Y * 12.;
            b.v = -Vec2::Y * 300.;
            g.play_toys(&mut b);
        }
        if id == 2 {
            assert_eq!(g.toys.mask, 3);
            b.p = toys::VAULT;
            g.play_toys(&mut b);
            assert!(b.p.y > 400.);
            assert_eq!(g.toys.mask, 0);
        } else {
            assert_eq!(g.toys.mask, 15);
            assert_eq!(g.score, 600 * 10 + 2000);
        }
        g.step();
        assert_eq!(g.balls.len(), 1);
    }
}
#[test]
fn two_petals_score_without_splitting() {
    let mut g = Game::new(3);
    g.launch(0.65);
    for _ in 0..2 {
        let mut b = Ball::new(toys::ARM_CENTER + vec2(40., 15.), -Vec2::Y * 300.);
        g.play_toys(&mut b);
        assert!(b.v.y > 0.);
        for _ in 0..110 {
            g.toys.tick();
        }
    }
    assert_eq!(g.score, 350 * 3 + 2000);
    g.step();
    assert_eq!(g.balls.len(), 1);
}
#[test]
fn both_stars_always_grant_ball_save() {
    for id in 0..TABLES.len() {
        let mut g = Game::new(id);
        g.launch(0.65);
        for post in toys::posts(id) {
            g.play_toys(&mut Ball::new(post + Vec2::Y * 19., -Vec2::Y * 650.));
        }
        assert_eq!(g.save, 7.);
        g.balls[0] = Ball::new(g.pops[0].p + Vec2::Y * 34., -Vec2::Y * 650.);
        g.step();
        assert!(g.pops[0].lit && g.balls[0].v.y > 0.);
    }
}
#[test]
fn virtual_rules() {
    let mut g = Game::new(5);
    g.launch(0.65);
    g.balls[0].p = PORTS[0];
    g.step();
    assert_eq!(g.balls[0].p, PORTS[1]);
    g.step();
    assert!(g.balls[0].v.x < 0.);
    for id in [0, 6, 9] {
        let mut g = Game::new(id);
        g.launch(0.65);
        g.balls[0].p = vec2(200., 510.);
        g.balls[0].v = Vec2::ZERO;
        g.hit(0, 700.);
        g.held[0] = true;
        for _ in 0..21 {
            g.step();
        }
        assert_eq!(g.bats[0].lift, 1.);
        assert_eq!(g.bats[1].lift, 0.);
        match id {
            0 => assert!(g.balls[0].p.y > 512.),
            6 => assert!(g.balls[0].p.y < 510.),
            _ => assert!((510. ..512.).contains(&g.balls[0].p.y)),
        }
    }
    let mut g = Game::new(7);
    g.launch(0.65);
    g.balls[0].gate = true;
    g.balls[0].p = vec2(134., 382.);
    g.balls[0].v = Vec2::ZERO;
    g.step();
    assert!(g.balls[0].v.x > 0.);
    let mut g = Game::new(8);
    g.launch(0.65);
    let x = g.pops[0].p.x;
    g.step();
    assert_ne!(x, g.pops[0].p.x);
}
#[test]
fn unique_specials_and_only_pearl_has_an_upper_flipper() {
    for (id, t) in TABLES.iter().enumerate() {
        assert!(TABLES[..id].iter().all(|other| other.special != t.special));
        let mut g = Game::new(id);
        g.launch(0.65);
        assert_eq!(g.bats.len(), if id == 1 { 3 } else { 2 });
        let side = 0;
        g.held[side] = true;
        for _ in 0..24 {
            g.step();
        }
        for bat in &g.bats {
            assert_eq!(bat.lift == 1., bat.side == side);
        }
    }
}
#[test]
fn ball_save_returns_to_the_plunger_only_once() {
    let mut g = Game::new(0);
    g.launch(0.65);
    for phase in [Phase::Saved, Phase::Drain] {
        if phase == Phase::Drain {
            assert_eq!(g.phase, Phase::Ready);
            assert_eq!(g.ball, 1);
            g.launch(0.65);
        }
        g.balls[0].p = vec2(200., 749.);
        g.balls[0].v = vec2(0., 500.);
        g.step();
        assert_eq!(g.phase, phase);
        for _ in 0..242 {
            g.step();
        }
    }
    assert_eq!(g.ball, 2);
    assert_eq!(g.phase, Phase::Ready);
}

fn flipper_shot(table: usize, side: usize, reach: f32) -> Game {
    let mut g = Game::new(table);
    g.launch(0.65);
    let bat = g.bats[side].rail();
    let up = (bat.b - bat.a).normalize().perp() * (2. * side as f32 - 1.);
    let p = bat.a.lerp(bat.b, reach) + up * (R + bat.radius);
    g.balls[0] = Ball::new(p, Vec2::Y * 130.);
    g.held[side] = true;
    g
}

#[test]
fn flipper_contact_selects_near_side_or_opposite_ramp() {
    for side in 0..2 {
        let mut speeds = vec![];
        for reach in [0.5, 0.89] {
            let mut g = flipper_shot(0, side, reach);
            for _ in 0..10 {
                g.step();
            }
            assert_eq!(g.bats[side].lift, 1.);
            assert_eq!(g.score, 10, "only one impulse per swing");
            speeds.push(g.balls[0].v.length());
            for _ in 0..100 {
                if g.balls[0].p.y <= 410. {
                    break;
                }
                g.step();
            }
            let ball = &g.balls[0];
            assert!(ball.p.y <= 410., "shot failed to reach ramp height");
            let x = if side == 0 { ball.p.x } else { 400. - ball.p.x };
            if reach < 0.6 {
                assert!((90. ..175.).contains(&x), "middle reached {x}");
            } else {
                assert!((275. ..340.).contains(&x), "tip reached {x}");
                if side == 0 {
                    assert!(
                        matches!(ball.transit, Some(toys::Transit::Wire(_))),
                        "missed pit ramp at {x}"
                    );
                }
            }
        }
        assert!(speeds[1] > speeds[0] + 150.);
    }
}

#[test]
fn pivot_rebounds_passively_and_power_increases_along_the_bat() {
    // Pearl Diver includes an upper flipper as well as both lower bats.
    for index in 0..3 {
        let mut last = 0.;
        for reach in [0., 0.2, 0.35, 0.5, 0.9] {
            let mut g = Game::new(1);
            g.launch(0.65);
            let bat = g.bats[index].rail();
            let side = g.bats[index].side;
            let up = (bat.b - bat.a).normalize().perp() * (2. * side as f32 - 1.);
            let p = bat.a.lerp(bat.b, reach) + up * (R + bat.radius);
            g.balls[0] = Ball::new(p, Vec2::Y * 80.);
            g.held[side] = true;
            for _ in 0..10 {
                g.step();
            }
            let speed = g.balls[0].v.length();
            if reach <= 0.2 {
                assert_eq!(g.score, 0);
                assert!(speed < 100., "bat {index} pivot speed {speed}");
            } else {
                assert!(
                    speed > last,
                    "bat {index} reach {reach} speed {speed} after {last}"
                );
            }
            last = speed;
        }
    }
}

#[test]
fn a_ball_rolling_across_the_hinge_keeps_moving_towards_the_tip() {
    for index in 0..3 {
        for distance in [0., 5., 10., 15., 17.] {
            let mut g = Game::new(1);
            let side = g.bats[index].side;
            let bat = g.bats[index].rail();
            let along = (bat.b - bat.a).normalize();
            let up = along.perp() * (2. * side as f32 - 1.);
            let p = bat.a + along * distance + up * (R + bat.radius);
            let mut b = Ball::new(p, along * 410.);
            b.start_rolling();
            g.held[side] = true;
            for _ in 0..10 {
                g.move_flippers();
                assert!(
                    !b.flipper(&g.bats[index], DT),
                    "bat {index}, distance {distance}"
                );
                assert!(b.v.dot(along) > 300. && b.v.y >= 0.);
                b.p += b.v * DT;
            }
        }
    }
}

#[test]
fn the_stuck_ball_timer_cannot_kick_a_ball_past_the_hinge() {
    let mut g = Game::new(0);
    g.launch(1.);
    let p = g.bats[0].pivot - Vec2::Y * 21.;
    g.balls[0] = Ball::new(p, Vec2::X * 90.);
    g.balls[0].idle = 2.5;
    g.step();
    assert!(g.balls[0].v.length() < 100.);
}

#[test]
fn outlanes_drain_behind_flippers_and_inlanes_return_to_play() {
    for (id, t) in TABLES.iter().enumerate() {
        for side in 0..2 {
            let inward = 1. - 2. * side as f32;
            let from_edge = |x: f32| 200. + inward * (x - 200.);
            for drain in [false, true] {
                if drain && !outlanes(id) {
                    continue;
                }
                let mut g = Game::new(id);
                g.launch(0.65);
                g.save = 0.;
                g.held = [true; 2];
                // Approach the fork from above the slingshots, with the
                // outlane shot starting inboard of the divider.
                let (x, y, vx) = if drain {
                    (50., 425., -110.)
                } else if outlanes(id) {
                    (INLANE, 466., 0.)
                } else {
                    (22., 470., 0.)
                };
                g.balls[0] = Ball::new(vec2(from_edge(x), y), vec2(vx * inward, 390.));
                let mut behind = false;
                let mut returned = false;
                for _ in 0..480 {
                    g.step();
                    if g.phase == Phase::Drain {
                        break;
                    }
                    let bat = g.bats[side].rail();
                    let p = g.balls[0].p;
                    behind |= p.y >= bat.a.y && from_edge(p.x) < 90.;
                    if p.y < bat.closest(p).y && p.distance(bat.closest(p)) <= R + bat.radius + 0.1
                    {
                        returned = true;
                        break;
                    }
                }
                if drain {
                    assert!(behind && !returned, "{} side {side} missed outlane", t.name);
                    assert_eq!(g.phase, Phase::Drain, "{} side {side}", t.name);
                } else {
                    assert!(
                        returned && !behind,
                        "{} side {side} missed the flipper",
                        t.name
                    );
                }
            }
        }
    }
}

#[test]
fn a_cradled_ball_can_be_aimed_by_waiting_to_flip() {
    for side in 0..2 {
        let mut shots = Vec::new();
        for reach in [0.48, 0.86] {
            let mut g = Game::new(0);
            g.launch(0.65);
            g.held[side] = true;
            for _ in 0..12 {
                g.step();
            }
            let inward = 1. - 2. * side as f32;
            let pivot = g.bats[side].pivot;
            g.balls[0] = Ball::new(pivot + vec2(6. * inward, -45.), Vec2::Y * 60.);
            for _ in 0..240 {
                g.step();
            }
            g.held[side] = false;
            for _ in 0..240 {
                g.step();
                let r = g.bats[side].rail();
                if r.closest(g.balls[0].p).distance(pivot) >= reach * g.bats[side].length {
                    break;
                }
            }
            g.held[side] = true;
            for _ in 0..100 {
                g.step();
                if g.balls[0].p.y < 450. {
                    break;
                }
            }
            let p = g.balls[0].p;
            assert!(p.y < 450.);
            shots.push((p.x - 200.) * inward);
        }
        assert!(
            shots[0] < -20. && shots[1] > 40.,
            "side {side} shots {shots:?}"
        );
    }
}

#[test]
fn raised_flippers_leave_room_for_a_ball() {
    for (id, table) in TABLES.iter().enumerate() {
        let mut g = Game::new(id);
        g.launch(0.65);
        g.held = [true; 2];
        for _ in 0..24 {
            g.step();
        }
        for bat in &g.bats {
            assert_eq!(bat.lift, 1.);
            let flipper = bat.rail();
            // Allow a full ball diameter plus one radius of spare room.
            let check = |p: Vec2, radius: f32| {
                let gap = p.distance(flipper.closest(p)) - radius - flipper.radius;
                assert!(gap >= 3. * R, "{} at {p:?}: gap {gap}", table.name);
            };
            for sling in g.rails.iter().filter(|rail| rail.sling) {
                check(sling.b, sling.radius);
            }
            for post in toys::posts(id) {
                check(post, 10.);
            }
            for pop in &g.pops {
                check(pop.p, 23.);
            }
        }
    }
}
#[test]
fn a_raised_flipper_holds_a_slow_return_until_released() {
    let mut g = Game::new(0);
    g.launch(0.65);
    g.held[0] = true;
    for _ in 0..24 {
        g.step();
    }
    g.balls[0].p = vec2(96., 599.);
    g.balls[0].v = vec2(0., 60.);
    for _ in 0..960 {
        g.step();
    }
    assert!(
        g.balls[0].p.distance(g.bats[0].pivot) < 40.,
        "{:?}",
        g.balls[0].p
    );
    g.held[0] = false;
    g.step();
    assert!(
        g.balls[0].v.length() < 100.,
        "releasing a cradle fired the ball"
    );
    for _ in 0..240 {
        g.step();
    }
    assert!(g.balls.is_empty() || g.balls[0].p.distance(g.bats[0].pivot) > 40.);
}
#[test]
fn unattended() {
    for (id, t) in TABLES.iter().enumerate() {
        let mut drains = 0;
        for i in 0..12 {
            let mut g = Game::new(id);
            g.launch(LAUNCH_MARK + (1. - LAUNCH_MARK) * (i as f32 / 11.));
            for _ in 0..240 * 45 {
                if g.phase == Phase::Ready {
                    // Plunge saved balls again without using the flippers.
                    g.launch(0.65);
                }
                g.step();
                if g.phase == Phase::Drain {
                    drains += 1;
                    break;
                }
            }
        }
        println!("{} idle drains {drains}", t.name);
        assert_eq!(drains, 12, "{}", t.name);
    }
}
#[test]
fn play_all_tables() {
    for (id, t) in TABLES.iter().enumerate() {
        let mut travel = 0.;
        let mut returns = 0;
        let mut climbs = 0;
        let mut hits = 0;
        let mut seconds = 0.;
        let mut drains = 0;
        let mut splits = 0;
        let mut shots = 0;
        let mut outs = [0; 2];
        for run in 0..24 {
            let mut g = Game::new(id);
            g.launch(LAUNCH_MARK + (1. - LAUNCH_MARK) * (run as f32 / 23.));
            let mut low = [false; 3];
            for n in 0..240 * 40 {
                let mut prev = [None; 3];
                for b in &g.balls {
                    prev[b.slot] = Some(b.p);
                }
                if n % 4 == 0 {
                    g.pilot((run % 8) as f32 * 3. - 10.);
                }
                g.step();
                if g.phase == Phase::Live {
                    seconds += DT;
                    // Do not count a teleport or a return to the plunger.
                    for b in &g.balls {
                        if let Some(p) = prev[b.slot] {
                            if p.y < 550. && b.p.y >= 550. && b.gate && outlanes(id) {
                                if b.p.x < DIVIDER {
                                    outs[0] += 1;
                                } else if b.p.x > 400. - DIVIDER {
                                    outs[1] += 1;
                                }
                            }
                            let distance = b.p.distance(p);
                            if distance < 12. {
                                travel += distance / 740.;
                            }
                        }
                        let low = &mut low[b.slot];
                        if !b.gate {
                            *low = false;
                        }
                        if b.gate && b.p.y > 590. && !*low {
                            returns += 1;
                            *low = true;
                        }
                        if *low && b.p.y < 295. {
                            climbs += 1;
                            *low = false;
                        }
                        assert!(
                            (-2. ..442.).contains(&b.p.x) && b.p.y > 0.,
                            "{} {run} {n} {:?}",
                            t.name,
                            b.p
                        );
                    }
                    if g.pops.iter().any(|b| b.flash == 0.25) {
                        hits += 1;
                    }
                }
                if g.phase == Phase::Drain {
                    drains += 1;
                    break;
                }
            }
            splits += usize::from(g.toys.released);
            shots += g.switches.made;
        }
        println!(
            "{} shots {shots} splits {splits} lengths {:.1}, seconds {:.1}, returns {returns}, climbs {climbs}, pops {hits}, drains {drains}, outlanes {outs:?}",
            t.name,
            travel / 24.,
            seconds / 24.
        );
        if outlanes(id) {
            assert!(outs.iter().all(|&n| n > 0), "{} {outs:?}", t.name);
        }
        assert!(shots >= 12, "{}", t.name);
        if id == 0 {
            assert!(splits >= 10);
        } else {
            assert_eq!(splits, 0, "{}", t.name);
        }
        assert!(travel > 24. * 20. && returns >= 72 && climbs > 60 && hits >= 96);
    }
}
#[test]
fn lit_shot_pays_once_and_weak_ramps_roll_back() {
    for (id, &(_, shot)) in shots::SHOTS.iter().enumerate() {
        let mut g = Game::new(id);
        g.launch(0.65);
        let rail = g.target_bank();
        let n = (rail.b - rail.a).normalize().perp();
        for t in [0.16, 0.5, 0.84] {
            let mut b = Ball::new(rail.a.lerp(rail.b, t) + n * 14., -n * 500.);
            g.switches(&mut b);
        }
        assert_eq!(g.switches.hurry, 15.);
        let p = shot.mouth();
        let mut b = Ball::new(p, -Vec2::Y * 960.);
        match shot {
            shots::Shot::Ramp { exit, .. } => {
                b.p.y -= 1.;
                b.v.y = -280.;
                g.switches(&mut b);
                assert!(b.transit.is_some());
                for _ in 0..240 {
                    let Some(tr) = b.transit else { break };
                    g.ride(&mut b, tr);
                }
                assert_eq!(b.p, p);
                assert!(b.v.y > 0.);
                assert_eq!(g.switches.made, 0);
                b.cooldown = 0.;
                b.p.y -= 1.;
                b.v.y = -970.;
                g.switches(&mut b);
                for _ in 0..480 {
                    let Some(tr) = b.transit else { break };
                    g.ride(&mut b, tr);
                }
                assert_eq!(b.p, exit);
                assert!(b.v.y > 0.);
            }
            shots::Shot::Captive(_) => {
                b.p.y += 19.;
                g.switches(&mut b);
                for _ in 0..240 {
                    g.tick_switches(DT);
                }
                assert_eq!(g.switches.distance, 0.);
            }
            shots::Shot::Cup(_) => {
                g.switches(&mut b);
                for _ in 0..120 {
                    let Some(tr) = b.transit else { break };
                    g.ride(&mut b, tr);
                }
                assert!(b.transit.is_none());
                assert!(b.v.x < 0.);
            }
        }
        assert_eq!(g.switches.made, 1);
        assert_eq!(g.switches.hurry, 0.);
        assert_eq!(g.score, 15000 + 400 * 6);
    }
}

#[test]
fn spinner_coasts_then_hurry_expires() {
    let mut g = Game::new(0);
    g.launch(0.65);
    let mut b = Ball::new(shots::spinner(0) - Vec2::Y, -Vec2::Y * 1200.);
    b.trail[0].y += 2.;
    g.switches(&mut b);
    for _ in 0..720 {
        g.tick_switches(DT);
    }
    assert!(g.switches.hurry > 0.);
    assert_eq!(g.score, 1500);
    for _ in 0..3600 {
        g.tick_switches(DT);
    }
    assert_eq!(g.switches.hurry, 0.);
    assert_eq!(g.score, 1500);
}
#[test]
fn cabinet_events_follow_motion_and_individual_drains() {
    use Mechanism::*;
    let mut g = Game::new(3);
    let events = |g: &mut Game| {
        g.sounds
            .drain(..)
            .filter_map(|s| match s {
                Mechanical(m, _, _) => Some(m),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    g.launch(0.65);
    assert_eq!(events(&mut g), [Launch]);
    g.held[0] = true;
    g.step();
    assert_eq!(events(&mut g), [Flip(0)]);
    for _ in 0..24 {
        g.step();
    }
    assert!(events(&mut g).is_empty());
    g.held[0] = false;
    while g.bats[0].lift > 0. {
        g.step();
        if g.bats[0].lift > 0. {
            assert!(events(&mut g).is_empty());
        }
    }
    assert_eq!(events(&mut g), [Return(0)]);
    g.balls.push(Ball::new(vec2(200., 704.), Vec2::Y * 600.));
    g.step();
    assert_eq!(events(&mut g), [Drain]);
    assert_eq!(g.phase, Phase::Live);
    g.balls[0] = Ball::new(g.pops[0].p + Vec2::Y * 34., -Vec2::Y * 650.);
    g.step();
    assert_eq!(events(&mut g), [Pop(0)]);
    assert_eq!(g.pops[0].flash, 0.25);
}
#[test]
fn mechanical_mix_has_headroom() {
    // Batch four physics ticks per frame like a 60 Hz display.
    // Each 24 kHz stereo frame of gameplay spans 800 interleaved samples.
    for (id, table) in TABLES.iter().enumerate() {
        let mut g = Game::new(id);
        let mut mix = vec![0_f32; 800 * 60 * 21];
        let mut count = 0;
        for frame in 0..60 * 20 {
            g.pilot(0.);
            for _ in 0..4 {
                g.step();
            }
            for event in g.sounds.drain(..) {
                if let Mechanical(kind, x, gain) = event {
                    count += 1;
                    for (dst, sample) in mix[frame * 800..].iter_mut().zip(kind.stereo(x, gain)) {
                        *dst += sample;
                    }
                }
            }
        }
        let peak = mix.iter().map(|x| x.abs()).fold(0., f32::max);
        println!(
            "{} {count} sounds peak {:.1} dBFS",
            table.name,
            20. * peak.log10()
        );
        assert!(count > 5 && peak < 0.8);
        if id == 0 && std::env::var_os("PINBALL_AUDIO_PREVIEW").is_some() {
            let bytes = mix.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
            std::fs::write("target/pinball-stereo.f32", bytes).unwrap();
        }
    }
}

#[test]
fn rolling_sphere_accelerates_downhill_and_slows_uphill() {
    use crate::pinball::{PITCH, UNITS_PER_METRE};
    let ideal = 5. / 7. * 9.80665 * PITCH.sin();
    for initial in [0., -1.5] {
        let mut b = Ball::new(Vec2::ZERO, Vec2::Y * initial * UNITS_PER_METRE);
        b.start_rolling();
        for _ in 0..240 {
            b.roll(DT, false);
        }
        let change = b.v.y / UNITS_PER_METRE - initial;
        // Small rolling resistance slows the downhill run and shortens the climb.
        assert!((change - ideal).abs() < 0.02);
        assert_eq!(change < ideal, initial == 0.);
        assert!((b.v + R * b.omega.truncate().perp()).length() < 0.001);
    }
}

#[test]
fn skidding_converts_speed_into_spin_and_back() {
    let v = Vec2::X * 500.;
    let mut skid = Ball::new(Vec2::ZERO, v);
    let mut forward = Ball::new(Vec2::ZERO, v);
    forward.start_rolling();
    forward.omega *= 1.5;
    for _ in 0..120 {
        skid.roll(DT, false);
        forward.roll(DT, false);
    }
    assert!(skid.v.x < 400. && skid.omega.y > 0.);
    assert!(forward.v.x > 540. && forward.omega.y < 75.);
    for b in [skid, forward] {
        assert!((b.v + R * b.omega.truncate().perp()).length() < 0.001);
    }
}

#[test]
fn rubber_grips_a_rolling_ball_more_than_a_metal_rail() {
    let post = Rail::new(Vec2::ZERO, Vec2::ZERO, 10.).with_bounce(0.9);
    let rebound = |r| {
        let mut b = Ball::new(vec2(0., 19.9), vec2(400., -500.));
        b.start_rolling();
        b.collide(r, Vec2::ZERO, 0.);
        b
    };
    let rail = rebound(post);
    let rubber = rebound(post.rubber());
    assert_eq!(rail.v.y, rubber.v.y);
    assert!(rubber.v.x < rail.v.x - 50.);
    assert!(rubber.omega.z.abs() > rail.omega.z.abs());
    assert!(rubber.omega.x.abs() < rail.omega.x.abs());
    assert!((rubber.v.x + R * rubber.omega.z).abs() < 0.001);
}

#[test]
fn fast_flipper_shots_rebound_at_a_controlled_speed() {
    // Clip the lower bumper on Thunder Lab and a drifting bumper on Mirage.
    for (table, side, reach, pop) in [(7, 1, 0.87, 2), (8, 0, 0.86, 3)] {
        let mut g = flipper_shot(table, side, reach);
        for _ in 0..75 {
            let incoming = g.balls[0].v.length();
            g.step();
            if g.pops[pop].lit {
                let ball = &g.balls[0];
                assert!(incoming > 1450.);
                assert!((1000. ..=1400.01).contains(&ball.v.length()));
                assert!(ball.omega.z.abs() > 1.);
                break;
            }
        }
        assert!(g.pops[pop].lit, "missed bumper on table {table}");
    }
}

#[test]
fn powered_bumper_trades_sidespin_for_rebound_angle() {
    let rebound = |spin| {
        let mut g = Game::new(0);
        g.launch(0.65);
        let mut ball = Ball::new(g.pops[0].p + Vec2::Y * 34., -Vec2::Y * 400.);
        ball.start_rolling();
        ball.omega.z = spin;
        g.balls[0] = ball;
        g.step();
        assert!(g.pops[0].lit);
        g.balls.remove(0)
    };
    let straight = rebound(0.);
    assert!(straight.v.y > 1000.);
    assert!(straight.v.x.abs() < 0.001 && straight.omega.z.abs() < 0.001);
    // The rubber also brakes the incoming forward roll.
    assert!(straight.omega.x.abs() < 1.);
    for spin in [-35., 35.] {
        let b = rebound(spin);
        assert!(b.v.x * spin.signum() < -60.);
        assert!(b.omega.z.abs() < spin.abs());
    }
}

#[test]
fn glancing_bumper_hit_generates_spin_even_during_cooldown() {
    let rebound = |active| {
        let mut g = Game::new(0);
        g.launch(0.65);
        g.pops[0].flash = if active { 0. } else { 0.25 };
        g.balls[0] = Ball::new(g.pops[0].p + Vec2::Y * 33., vec2(700., -150.));
        g.step();
        assert_eq!(g.pops[0].lit, active);
        g.balls[0].omega.z
    };
    let passive = rebound(false);
    let powered = rebound(true);
    assert!(passive < 0.);
    assert!(powered < passive);
}

#[test]
fn sidespin_changes_a_powered_flipper_shot() {
    let mut bat = Game::new(0).bats.remove(0);
    let r = bat.rail();
    let p = r.a.lerp(r.b, 0.65) - (r.b - r.a).normalize().perp() * (R + r.radius);
    bat.lift = DT * 24.;
    let shot = |spin| {
        let mut b = Ball::new(p, Vec2::Y * 120.);
        b.omega.z = spin;
        assert!(b.flipper(&bat, DT));
        b.v.x
    };
    let straight = shot(0.);
    assert!(shot(-35.) < straight - 60.);
    assert!(shot(35.) > straight + 60.);
}

#[test]
fn weak_plunges_roll_back_and_stronger_pulls_enter_faster() {
    let mut previous = 0.;
    for power in [0.15, 0.25, 0.4, 0.5, 0.55] {
        let mut g = Game::new(0);
        g.launch(power);
        let mut travel = 0_f32;
        for _ in 0..240 * 4 {
            g.step();
            assert!(!g.balls[0].gate);
            travel = travel.max(START.y - g.balls[0].p.y);
            if g.phase == Phase::Ready {
                break;
            }
        }
        assert!(travel > previous + 20.);
        previous = travel;
        assert_eq!(g.phase, Phase::Ready);
        assert_eq!(g.balls[0].p, START);
        assert_eq!(g.balls[0].v, Vec2::ZERO);
        assert_eq!(g.balls[0].omega, Vec3::ZERO);
        assert_eq!((g.ball, g.score), (1, 0));
    }
    let mut last_speed = 0.;
    for power in [LAUNCH_MARK, 0.75, 0.9, 1.] {
        let mut g = Game::new(0);
        g.launch(power);
        for _ in 0..480 {
            g.step();
            if g.balls[0].gate {
                break;
            }
        }
        assert!(g.balls[0].gate);
        let speed = g.balls[0].v.length();
        assert!(speed > last_speed + 100., "power {power} speed {speed}");
        last_speed = speed;
    }
}

#[test]
fn glancing_multiball_contact_exchanges_spin_without_creating_momentum() {
    let mut balls = [
        Ball::new(vec2(-R, 0.), vec2(220., 110.)),
        Ball::new(vec2(R - 0.001, 0.), vec2(-150., -30.)),
    ];
    // Total angular momentum about the playfield normal, per unit mass.
    let angular = |b: &Ball| b.p.perp_dot(b.v) + 0.4 * R * R * b.omega.z;
    let before = angular(&balls[0]) + angular(&balls[1]);
    let linear = balls[0].v + balls[1].v;
    Ball::pairs(&mut balls);
    assert!(balls[0].omega.z.abs() > 1. && balls[1].omega.z.abs() > 1.);
    assert!((angular(&balls[0]) + angular(&balls[1]) - before).abs() < 0.1);
    assert!((balls[0].v + balls[1].v - linear).length() < 0.001);
}

#[test]
fn inlane_returns_roll_over_stationary_hinges() {
    for id in 0..TABLES.len() {
        for side in 0..2 {
            let inward = 1. - 2. * side as f32;
            let lane = if outlanes(id) { INLANE } else { 22. };
            for speed in [100., 390., 750.] {
                let mut g = Game::new(id);
                g.launch(1.);
                let pivot = g.bats[side].pivot;
                let x = 200. + (lane - 200.) * inward;
                let mut b = Ball::new(vec2(x, 515.), Vec2::Y * speed);
                b.start_rolling();
                g.balls[0] = b;
                let mut crossed = false;
                for _ in 0..240 {
                    g.step();
                    let b = &g.balls[0];
                    if b.p.distance(pivot) < 40. {
                        assert!(b.v.y >= 0., "table {id} side {side} at {speed}: {:?}", b.v);
                        if (b.p.x - pivot.x) * inward > 20. {
                            crossed = true;
                            break;
                        }
                    }
                }
                assert!(crossed, "table {id} side {side} at {speed}");
            }
        }
    }
}

#[test]
fn short_pull_on_a_saved_ball_preserves_progress_and_does_not_rearm_save() {
    let mut g = Game::new(2);
    g.saved_ball = true;
    g.score = 1234;
    g.toys.mask = 1;
    g.launch(0.4);
    for _ in 0..720 {
        g.step();
    }
    assert_eq!(g.phase, Phase::Ready);
    assert_eq!((g.score, g.ball, g.toys.mask), (1234, 1, 1));
    g.launch(0.85);
    assert_eq!(g.phase, Phase::Live);
    assert_eq!(g.save, 0.);
}

#[test]
fn high_noon_sling_returns_do_not_repeat_indefinitely() {
    let mut g = Game::new(2);
    // This pull used to settle into an endless circuit of the slings.
    g.launch(0.9309091);
    for _ in 0..240 * 45 {
        if g.phase == Phase::Ready {
            g.launch(0.65);
        }
        g.step();
        if g.phase == Phase::Drain {
            return;
        }
    }
    panic!("High Noon did not drain");
}
