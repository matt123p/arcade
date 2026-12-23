use super::pinball::{ANIMAL_POINTS, HIT_POINTS, LAMP_POINTS, PAD_POINTS, SPRING_POINTS};
use super::{Action, Device, Rally, Stage, TRACKS, desk, finish, race::*};
use crate::{canvas::*, launcher::*};
use Action::*;
use glam::Vec2;
use tiny_skia::Pixmap;

struct Button(Action, f32, f32, f32, String);

fn podium_visible(r: &Rally) -> bool {
    r.stage == Stage::Results || r.stage == Stage::Finish && r.time >= finish::PODIUM
}

fn button_height(r: &Rally) -> f32 {
    if podium_visible(r) { 72. } else { 46. }
}

fn buttons(r: &Rally) -> Vec<Button> {
    let mut out = Vec::new();
    let mut add = |action, x, y, w, text: &str| out.push(Button(action, x, y, w, text.into()));
    let sound = if r.muted { "FX off" } else { "FX on" };
    match r.stage {
        Stage::Garage => {
            add(Sound, 1060., 68., 136., sound);
            if r.players < 4 {
                add(
                    Rivals,
                    969.,
                    169.,
                    218.,
                    &format!("Rivals   ·   {:?}   ·   R", r.difficulty),
                );
            }
            if r.setups().len() > 1 {
                add(Devices, 161., 169., 194., "Switch devices");
            }
            for i in 0..r.capacity() {
                add(
                    Count(i + 1),
                    502. + 65. * i as f32,
                    169.,
                    54.,
                    &(i + 1).to_string(),
                );
            }
            add(Track(TRACKS.len() - 1), 120., 602., 52., "‹");
            add(Track(1), 414., 602., 52., "›");
            if !r.touch_driver() {
                add(
                    Auto,
                    602.,
                    602.,
                    212.,
                    if r.auto {
                        "Auto gas on"
                    } else {
                        "Auto gas off"
                    },
                );
            } else {
                add(Vehicle(0, NAMES.len() - 1), 116., 425., 42., "‹");
                add(Vehicle(0, 1), 292., 425., 42., "›");
                add(Ready(0), 940., 602., 304., "Ready");
            }
        }
        Stage::Driving => add(Pause, 1120., 39., 116., "Pause"),
        Stage::Pause => {
            if r.missing_pad().is_none() {
                add(Pause, 600., 333., 280., "Resume");
                add(Start, 600., 394., 280., "Restart race");
            }
            add(Garage, 600., 455., 280., "Garage");
            add(Sound, 600., 516., 280., sound);
            add(Home, 600., 577., 280., "Quit Game");
        }
        Stage::Finish if r.time < finish::PODIUM => add(Skip, 1120., 39., 116., "Skip"),
        Stage::Finish | Stage::Results => {
            add(Garage, 344., 727., 220., "Exit to garage");
            add(Start, 574., 727., 212., "Replay race");
            add(NextRace, 832., 727., 268., "Next race");
        }
    }
    out
}
pub(super) fn at(r: &Rally, p: Vec2) -> Option<Action> {
    if r.stage == Stage::Finish && r.time >= finish::PODIUM {
        return None;
    }
    if r.stage == Stage::Garage && HOME.hit(p) {
        return Some(Home);
    }
    buttons(r)
        .into_iter()
        .find(|b| hit(p, b.1, b.2, b.3, button_height(r)))
        .map(|b| b.0)
}

fn garage(c: &mut Canvas, r: &Rally, f: &Fonts) {
    background(c);
    HOME.draw(c, r.hover == Some(Home));
    for x in [316., 788.] {
        checker(c, x, 50., 8, 3, 12., GOLD);
    }
    c.text(&f.serif, "Pocket Rally", 600., 68., 48., PAPER, -1.2);
    c.text(&f.sans, "LOCAL PLAYERS", 367., 169., 15., MUTED, 1.6);
    if r.setups().len() > 1 {
        c.text(&f.sans, "Tab  /  Y", 161., 204., 12., MUTED, 0.7);
    }
    if r.devices.pads[0].is_some() {
        c.text(&f.sans, "↑ / ↓ on pad", 367., 196., 12., MUTED, 0.);
    }
    c.label(&f.sans, "3 laps", 769., 169., 17., GOLD);
    for (i, model) in r.grid_models().into_iter().enumerate() {
        let x = 204. + 264. * i as f32;
        let color = PAINT[i];
        let frame = rounded(x - 122., 222., 244., 298., 21.);
        c.fill(&rounded(x - 122., 229., 244., 298., 21.), 0x071328, 143);
        c.gradient(&frame, 222., 383., &[(0., 0x354f70), (1., INK)]);
        c.fill(&frame, color, 24);
        c.stroke(&frame, 2., color, if i < r.players { 255 } else { 110 });
        c.fill(&rounded(x - 82., 240., 164., 33., 16.), color, 255);
        let player = if i < r.players {
            format!("PLAYER {}", i + 1)
        } else {
            format!("CPU {}", i + 1)
        };
        c.text(&f.sans, &player, x, 256., 15., INK, 1.2);
        c.text(&f.sans, NAMES[model], x, 425., 20., PAPER, 0.);
        c.text(&f.sans, &r.label(i), x, 460., 15., MUTED, 0.);
        let (pick, back) = match r.seats[i] {
            Device::Wasd => ("A / D    ·    W ready", "S to change"),
            Device::Arrows => ("← / →    ·    ↑ ready", "↓ to change"),
            Device::Pad(_) => ("← / →    ·    A ready", "B to change"),
            Device::Touch => ("Tap ‹  › to choose", ""),
            Device::Cpu => continue,
        };
        if r.ready[i] {
            c.fill(&rounded(x - 100., 478., 200., 30., 12.), MINT, 255);
            c.text(
                &f.sans,
                &format!("READY   ·   {back}"),
                x,
                493.,
                14.,
                INK,
                0.,
            );
        } else {
            c.text(
                &f.sans,
                pick,
                x,
                492.,
                15.,
                if i < r.players { color } else { MUTED },
                0.,
            );
        }
    }
    c.text(
        &f.sans,
        &format!("COURSE   {} / {}", r.course + 1, TRACKS.len()),
        267.,
        547.,
        13.,
        MUTED,
        1.8,
    );
    c.text(&f.sans, TRACKS[r.course].name, 267., 576., 20., PAPER, 0.);
    let course = super::race::Track::new(r.course);
    let mini = path(
        &course
            .path
            .iter()
            .map(|p| (267. + (p.x - 600.) * 0.112, 619. + (p.y - 415.) * 0.112))
            .collect::<Vec<_>>(),
        true,
    );
    c.stroke(&mini, 9., INK, 255);
    c.stroke(&mini, 4., MINT, 255);
    c.dot(
        264.,
        619. + (course.path[0].y - 415.) * 0.112,
        4.,
        GOLD,
        255,
    );
    c.text(&f.sans, "THROTTLE", 602., 554., 13., MUTED, 1.8);
    let hint = match course.ramps.len() {
        0 => "FLAT COURSE",
        1 => "1 JUMP PER LAP",
        _ => "2 JUMPS PER LAP",
    };
    c.text(&f.sans, hint, 940., 554., 13., GOLD, 1.8);
    if !r.touch_driver() {
        let ready = r.ready.iter().filter(|&&b| b).count();
        c.text(
            &f.sans,
            &format!("{ready} / {} ready", r.players),
            940.,
            595.,
            25.,
            MINT,
            0.,
        );
        c.text(
            &f.sans,
            "Race starts when everyone is ready",
            940.,
            625.,
            15.,
            MUTED,
            0.,
        );
    }
    for &ramp in &course.ramps {
        let (p, _) = course.sample(ramp);
        c.dot(
            267. + (p.x - 600.) * 0.112,
            619. + (p.y - 415.) * 0.112,
            4.,
            0xff8547,
            255,
        );
    }
    let gas = if r.touch_driver() {
        "Point the stick where you want to drive. Release to coast. Hold Brake to reverse."
    } else if r.auto {
        "Auto gas is on. Steer left or right, hold up for more speed and down to brake or reverse."
    } else {
        "Hold up to accelerate, left or right to steer and down to brake or reverse."
    };
    c.text(&f.sans, gas, 600., 692., 17., PAPER, 0.);
    for (i, power) in Power::ALL.into_iter().enumerate() {
        let x = 216. + i as f32 * 172.;
        desk::badge(c, x, 744., power, 0.);
        c.label(&f.sans, power.name(), x + 26., 744., 17., power.color());
    }
    c.text(&f.sans, "Esc pauses the race", 936., 744., 16., MUTED, 0.);
    crate::stage_ui::music_credit(c, f, r.music(), 600., 782.);
}

#[derive(PartialEq)]
pub(super) struct Hud {
    order: [usize; 4],
    laps: [usize; 4],
    seconds: i32,
    powers: [Option<Power>; 4],
    scores: [u32; 4],
}
pub(super) fn hud(r: &Race) -> Hud {
    Hud {
        order: r.order(),
        laps: r.drivers.map(|d| {
            if d.finish.is_some() {
                0
            } else {
                d.lap(&r.track)
            }
        }),
        seconds: r.time.floor() as i32,
        powers: r.drivers.map(|d| d.power()),
        scores: r.drivers.map(|d| d.score),
    }
}
pub(super) fn driver(i: usize, r: &Race) -> String {
    format!("{}{}", if i < r.players { "P" } else { "CPU " }, i + 1)
}
fn racing(c: &mut Canvas, r: &Rally, f: &Fonts) {
    let race = &r.race;
    let Hud {
        order,
        laps,
        seconds,
        powers,
        scores,
    } = hud(race);
    c.fill(&rounded(0., 0., 1200., 79., 0.), INK, 255);
    for (rank, &i) in order.iter().enumerate() {
        let x = 34. + 218. * rank as f32;
        c.text(&f.sans, &(rank + 1).to_string(), x, 39., 19., MUTED, 0.);
        c.fill(&rounded(x + 18., 10., 75., 30., 10.), PAINT[i], 255);
        c.text(&f.sans, &driver(i, race), x + 55., 25., 16., INK, 0.);
        c.text(
            &f.sans,
            &format!("{} pts", scores[i]),
            x + 55.,
            58.,
            16.,
            GOLD,
            0.,
        );
        let label = if laps[i] == 0 {
            "Done".into()
        } else {
            format!("Lap {}/{}", laps[i], LAPS)
        };
        let active = powers[i].filter(|_| laps[i] > 0);
        c.text(
            &f.sans,
            &label,
            x + 142.,
            if active.is_some() { 27. } else { 39. },
            17.,
            PAPER,
            0.,
        );
        if let Some(power) = active {
            c.text(&f.sans, power.name(), x + 142., 52., 15., power.color(), 0.);
        }
    }
    c.text(
        &f.sans,
        &timer(seconds.max(0) as u32),
        969.,
        39.,
        23.,
        GOLD,
        0.,
    );
    c.fill(&rounded(0., 754., 1200., 46., 0.), INK, 255);
    c.label(&f.sans, TRACKS[r.course].name, 16., 777., 15., GOLD);
    for i in 0..r.players {
        let x = 666. + (i as f32 - (r.players - 1) as f32 / 2.) * 232.;
        c.dot(x - 104., 777., 7., PAINT[i], 255);
        c.text(
            &f.sans,
            &format!("P{}    {}", i + 1, r.label(i)),
            x,
            777.,
            14.,
            PAPER,
            0.5,
        );
    }
    match r.stage {
        Stage::Driving if seconds <= 0 => {
            c.fill(&rounded(526., 338., 148., 124., 32.), INK, 242);
            let label = if seconds < 0 {
                (-seconds).to_string()
            } else {
                "GO!".into()
            };
            c.text(
                &f.sans,
                &label,
                600.,
                400.,
                65.,
                if seconds < 0 { GOLD } else { MINT },
                0.,
            );
        }
        Stage::Finish => finish::banner(c, r, f),
        Stage::Pause => {
            c.fill(&rounded(0., 0., 1200., 800., 0.), 0x040b1e, 167);
            let panel = rounded(280., 168., 640., 525., 28.);
            c.fill(&panel, INK, 255);
            c.stroke(&panel, 2., GOLD, 220);
            checker(c, 555., 199., 10, 2, 9., GOLD);
            c.text(&f.serif, "Race paused", 600., 263., 34., PAPER, 0.);
            c.text(
                    &f.sans,
                    &format!("Lights +{LAMP_POINTS}  ·  Hits +{HIT_POINTS}  ·  Pads +{PAD_POINTS}  ·  Bumpers +{SPRING_POINTS}  ·  Animals +{ANIMAL_POINTS}"),
                    600.,
                    633.,
                    15.,
                    GOLD,
                    0.,
                );
            if let Some(id) = r.missing_pad() {
                c.text(
                    &f.sans,
                    &format!("Reconnect joystick {}", id + 1),
                    600.,
                    346.,
                    24.,
                    MINT,
                    0.,
                );
                c.text(
                    &f.sans,
                    "Or return to the garage to change devices",
                    600.,
                    388.,
                    16.,
                    PAPER,
                    0.,
                );
            } else {
                c.text(&f.sans, "Esc to resume", 600., 664., 14., MUTED, 0.);
            }
        }
        _ => {}
    }
}

pub(super) fn draw(r: &Rally, f: &Fonts) -> Pixmap {
    let mut c = Canvas::new(1200, 800, 2);
    if r.stage == Stage::Garage {
        garage(&mut c, r, f)
    } else if podium_visible(r) {
        finish::podium(&mut c, r, f);
    } else {
        racing(&mut c, r, f)
    }
    for Button(action, x, y, w, text) in buttons(r) {
        let hot = r.hover == Some(action);
        let selected = action == Count(r.players) || action == Auto && r.auto;
        let main = matches!(
            (r.stage, action),
            (Stage::Garage, Ready(_)) | (Stage::Pause, Pause) | (_, NextRace)
        );
        let h = button_height(r);
        let shape = rounded(x - w / 2., y - h / 2., w, h, 13.);
        c.fill(
            &shape,
            if main {
                GOLD
            } else if selected {
                MINT
            } else if hot {
                0x38577e
            } else {
                0x182944
            },
            255,
        );
        c.stroke(
            &shape,
            1.5,
            if hot { PAPER } else { 0x98b7d6 },
            if hot { 255 } else { 108 },
        );
        c.text(
            &f.sans,
            &text,
            x,
            if podium_visible(r) { y - 11. } else { y },
            if matches!(action, Vehicle(..) | Track(_)) {
                30.
            } else if main {
                21.
            } else {
                17.
            },
            if main || selected { INK } else { PAPER },
            0.,
        );
        if podium_visible(r) {
            let hint = match action {
                Garage => "Esc".to_owned(),
                Start => "R".to_owned(),
                NextRace => format!("Return   ·   {}", TRACKS[r.next_course()].name),
                _ => unreachable!(),
            };
            c.text(
                &f.sans,
                &hint,
                x,
                y + 15.,
                15.,
                if main { INK } else { MUTED },
                0.3,
            );
        }
    }
    c.img
}
