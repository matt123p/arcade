use super::*;
#[test]
fn bonus_and_jackpot() {
    for id in 0..10 {
        let mut g = Game::new(id);
        g.launch();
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
        assert_eq!(g.balls.len(), 3);
    }
}
#[test]
fn multiball_contacts_and_last_drain() {
    let mut g = Game::new(1);
    g.launch();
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
fn vault_keys_and_breakable_ice() {
    for id in [2, 4, 6] {
        let mut g = Game::new(id);
        g.launch();
        let mut b = Ball::new(vec2(200., 500.), Vec2::ZERO);
        if id == 6 {
            for p in toys::keys(id, 0.).into_iter().take(2) {
                b.p = p;
                g.play_toys(&mut b);
            }
            assert_eq!(g.toys.mask, 3);
            for i in 0..62 {
                g.toys.tick(id, i as f32 * DT);
            }
            assert_eq!(g.toys.opening, 1.);
            b.p = toys::routes(id)[0].start;
            g.play_toys(&mut b);
            assert!(b.transit.is_some());
        } else {
            for r in toys::gates(id, 0.).iter().skip(if id == 2 { 3 } else { 0 }) {
                b.p = r.a.lerp(r.b, 0.5) + Vec2::Y * 12.;
                b.v = -Vec2::Y * 300.;
                g.play_toys(&mut b);
            }
            if id == 2 {
                assert_eq!(g.toys.mask, 3);
                b.p = toys::VAULT;
                g.play_toys(&mut b);
                assert!(b.p.y > 400.);
            } else {
                assert_eq!(g.toys.mask, 15);
            }
        }
        g.release_multiball();
        assert_eq!(g.balls.len(), 3);
    }
}
#[test]
fn routes_restore_the_ball_and_never_cost_a_life() {
    for id in [0, 1, 6, 7] {
        for path in toys::routes(id) {
            let mut g = Game::new(id);
            g.launch();
            if id == 6 {
                g.toys.opening = 1.;
                g.toys.mask = 3;
            }
            g.balls[0] = Ball::new(path.start, Vec2::ZERO);
            g.step();
            assert!(g.balls[0].transit.is_some());
            for _ in 0..240 {
                g.step();
                if g.balls[0].transit.is_none() {
                    break;
                }
            }
            assert!(g.balls[0].p.distance(path.end) < 0.01);
            assert!(g.balls[0].v.length() > 450.);
            assert_eq!(g.ball, 1);
        }
    }
}
#[test]
fn fireball_pierces_and_shield_saves_once() {
    let mut g = Game::new(7);
    g.launch();
    for post in toys::posts(7) {
        g.balls[0] = Ball::new(post + Vec2::Y * 21., -Vec2::Y * 650.);
        g.step();
    }
    assert!(g.toys.power > 6.);
    g.balls[0] = Ball::new(g.pops[0].p + Vec2::Y * 34., -Vec2::Y * 650.);
    g.step();
    assert!(g.pops[0].lit && g.balls[0].v.y < 0.);
    let mut g = Game::new(8);
    g.launch();
    g.toys.shield = 1.;
    g.balls[0] = Ball::new(vec2(200., 698.), Vec2::Y * 720.);
    g.step();
    assert!(g.balls[0].v.y < 0.);
    assert_eq!(g.toys.shield, 0.);
}
#[test]
fn virtual_rules() {
    let mut g = Game::new(5);
    g.launch();
    g.balls[0].p = PORTS[0];
    g.step();
    assert_eq!(g.balls[0].p, PORTS[1]);
    g.step();
    assert!(g.balls[0].v.x < 0.);
    for id in [0, 6, 9] {
        let mut g = Game::new(id);
        g.launch();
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
    g.launch();
    g.balls[0].gate = true;
    g.balls[0].p = vec2(134., 382.);
    g.balls[0].v = Vec2::ZERO;
    g.step();
    assert!(g.balls[0].v.x > 0.);
    let mut g = Game::new(8);
    g.launch();
    let x = g.pops[0].p.x;
    g.step();
    assert_ne!(x, g.pops[0].p.x);
}
#[test]
fn extra_flippers_follow_only_their_side() {
    for id in [1, 2, 3, 6, 7, 9] {
        let mut g = Game::new(id);
        g.launch();
        let side = g.bats[2].side;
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
fn ball_save_relaunches_only_once() {
    let mut g = Game::new(0);
    g.launch();
    for phase in [Phase::Saved, Phase::Drain] {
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
#[test]
fn a_raised_flipper_holds_a_slow_return_until_released() {
    let mut g = Game::new(0);
    g.launch();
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
            g.time = i as f32 * 0.31;
            g.launch();
            for _ in 0..240 * 45 {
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
        let mut contacts = 0;
        let mut shots = 0;
        for run in 0..24 {
            let mut g = Game::new(id);
            g.time = run as f32 * 0.37;
            g.launch();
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
            contacts += g.toys.hits;
            shots += g.switches.made;
        }
        println!(
            "{} shots {shots} splits {splits} toys {contacts} lengths {:.1}, seconds {:.1}, returns {returns}, climbs {climbs}, pops {hits}, drains {drains}",
            t.name,
            travel / 24.,
            seconds / 24.
        );
        assert!(shots >= 12, "{}", t.name);
        assert!(splits >= 10 && contacts >= 24, "{}", t.name);
        assert!(travel > 24. * 20. && returns >= 72 && climbs > 60 && hits >= 96);
    }
}
#[test]
fn lit_shot_pays_once_and_weak_ramps_roll_back() {
    for (id, &(_, shot)) in shots::SHOTS.iter().enumerate() {
        let mut g = Game::new(id);
        g.launch();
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
                    if !g.transport(&mut b) {
                        break;
                    }
                }
                assert_eq!(b.p, p);
                assert!(b.v.y > 0.);
                assert_eq!(g.switches.made, 0);
                b.cooldown = 0.;
                b.p.y -= 1.;
                b.v.y = -970.;
                g.switches(&mut b);
                for _ in 0..480 {
                    if !g.transport(&mut b) {
                        break;
                    }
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
                    if !g.transport(&mut b) {
                        break;
                    }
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
    g.launch();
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
    g.launch();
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
    for id in 0..TABLES.len() {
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
            TABLES[id].name,
            20. * peak.log10()
        );
        assert!(count > 5 && peak < 0.8);
        if id == 0 && std::env::var_os("PINBALL_AUDIO_PREVIEW").is_some() {
            let bytes = mix.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
            std::fs::write("target/pinball-stereo.f32", bytes).unwrap();
        }
    }
}
