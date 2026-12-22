//! Reproducible flight comparisons. Run with cargo test cabinets::volt::playtest -- --ignored --nocapture.
use super::*;

fn steer(v: &Flight, reaction: f32) -> Input {
    let target = v
        .guardian
        .as_ref()
        .map(|g| g.p)
        .or_else(|| {
            v.drones
                .iter()
                .filter(|d| (d.p.x - v.jet.x) * d.speed < 0. || !matches!(d.path, Path::Lane(_)))
                .min_by_key(|d| d.p.distance(v.jet) as u32)
                .map(|d| d.p)
        })
        .unwrap_or(vec2(900., 417.));
    let mut y = target.y;
    // Dodge predicted crossings of the jet's column, with a finite reaction time.
    let mut closest = 0.55;
    for b in &v.hostile {
        let t = (v.jet.x - b.p.x) / b.velocity.x;
        if t > 0. && t < closest {
            let offset = b.p.y + b.velocity.y * t - v.jet.y;
            if offset.abs() < 42. {
                closest = t;
                y = v.jet.y
                    + if v.jet.y > 645. || (offset >= 0. && v.jet.y > 185.) {
                        -65.
                    } else {
                        65.
                    };
            }
        }
    }
    let tolerance = 355. * reaction * 0.5;
    Input {
        up: y < v.jet.y - tolerance,
        down: y > v.jet.y + tolerance,
        fire: target.x >= v.jet.x,
        reverse: target.x < v.jet.x,
        pulse: v.charge == FULL && (v.drones.len() >= 3 || v.guardian.is_some() || closest < 0.25),
        ..Default::default()
    }
}

#[test]
#[ignore = "simulates stationary and moving pilots at multiple reaction speeds"]
fn flight_trials() {
    for level in 1..=12 {
        let mut stationary = 0;
        let mut hits = 0;
        let mut peak = 0;
        let mut bombs = 0;
        let mut alive = 0;
        let mut cleared = 0;
        let mut seconds = 0.;
        let mut boss_hits = 0;
        for trial in 0..12 {
            let mut v = Flight::new(level);
            let mut e = Events::default();
            v.jet.y += ((trial % 3) as f32 - 1.) * 35.;
            let interval = [9, 14, 19, 24][trial / 3];
            let mut input = Input::default();
            let mut deaths = 0;
            for tick in 0..120 * 120 {
                if tick % interval == 0 {
                    input = steer(&v, interval as f32 * STEP);
                }
                let outcome = v.step(&input, &mut e);
                assert!(v.pressure() <= v.limit());
                if v.time < ARRIVAL {
                    peak = peak.max(v.drones.len());
                    bombs = bombs.max(v.hostile.len());
                }
                match outcome {
                    Outcome::Crash(_) => {
                        deaths += 1;
                        if v.time < ARRIVAL {
                            hits += 1;
                        } else {
                            boss_hits += 1;
                        }
                        v.respawn();
                    }
                    Outcome::Clear => {
                        cleared += usize::from(deaths < 3);
                        break;
                    }
                    _ => {}
                }
                if tick == 120 * 24 {
                    alive += usize::from(deaths < 3);
                }
            }
            seconds += v.time;
        }
        let mut v = Flight::new(level);
        let mut e = Events::default();
        for _ in 0..120 * 24 {
            if matches!(
                v.step(
                    &Input {
                        fire: true,
                        ..Default::default()
                    },
                    &mut e
                ),
                Outcome::Crash(_)
            ) {
                stationary += 1;
                v.respawn();
            }
        }
        println!(
            "L{level}: stationary {stationary}, peak drones {peak}, bombs {bombs}, wave crashes {hits}, survived {alive}/12, boss crashes {boss_hits}, clears {cleared}/12, mean {:.1}s",
            seconds / 12.
        );
    }
}

// Carry gun pickups, kill progress and spare lives through a whole run.
#[test]
#[ignore = "plays continuous runs with different steering delays"]
fn campaign_trials() {
    let mut cleared = [0; 12];
    for trial in 0..36 {
        let mut v = Flight::new(1);
        let mut e = Events::default();
        let mut lives = 3;
        v.jet.y += ((trial / 18) as f32 - 0.5) * 35.;
        let interval = 9 + trial % 18;
        let mut input = Input::default();
        let mut stage = 1;
        for tick in 0..120 * 120 * 12 {
            if tick % interval == 0 {
                input = steer(&v, interval as f32 * STEP);
            }
            let result = v.step(&input, &mut e);
            assert!(v.pressure() <= v.limit());
            match result {
                Outcome::Crash(_) => {
                    lives -= 1;
                    if lives == 0 {
                        break;
                    }
                    v.respawn();
                }
                Outcome::Clear => {
                    cleared[stage - 1] += 1;
                    if stage == 12 {
                        break;
                    }
                    stage += 1;
                    lives = (lives + 1).min(3);
                    v = v.next_stage(stage as u32);
                }
                Outcome::Play => {}
            }
        }
    }
    println!("Pilots clearing each stage in sequence (36 starts): {cleared:?}");
}
