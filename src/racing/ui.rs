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
            add(
                Rivals,
                969.,
                169.,
                218.,
                &format!("Rivals   ·   {:?}   ·   R", r.difficulty),
            );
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
            if r.touch_driver() {
                add(Vehicle(0, NAMES.len() - 1), car_x(0) - 65., 425., 37., "‹");
                add(Vehicle(0, 1), car_x(0) + 65., 425., 37., "›");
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
pub(super) fn pause_step(r: &Rally, direction: isize) -> Action {
    let items = buttons(r);
    let current = items.iter().position(|b| b.0 == r.pause_focus);
    let index = match current {
        Some(i) => (i as isize + direction).rem_euclid(items.len() as isize) as usize,
        None if direction < 0 => items.len() - 1,
        None => 0,
    };
    items[index].0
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

pub(super) fn car_x(i: usize) -> f32 {
    120. + 192. * i as f32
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
    c.label(&f.sans, "6 cars · 3 laps", 738., 169., 17., GOLD);
    for (i, model) in r.grid_models().into_iter().enumerate() {
        let x = car_x(i);
        let color = PAINT[i];
        let frame = rounded(x - 90., 222., 180., 298., 21.);
        c.fill(&rounded(x - 90., 229., 180., 298., 21.), 0x071328, 143);
        c.gradient(&frame, 222., 383., &[(0., 0x354f70), (1., INK)]);
        c.fill(&frame, color, 24);
        c.stroke(&frame, 2., color, if i < r.players { 255 } else { 110 });
        c.fill(&rounded(x - 72., 240., 144., 33., 16.), color, 255);
        let player = if i < r.players {
            format!("PLAYER {}", i + 1)
        } else {
            format!("CPU {}", i + 1)
        };
        c.text(&f.sans, &player, x, 256., 15., INK, 1.2);
        c.text(&f.sans, NAMES[model], x, 425., 18., PAPER, 0.);
        if i >= r.players {
            c.text(&f.sans, "Computer", x, 460., 15., MUTED, 0.);
            continue;
        }
        c.text(&f.sans, &r.label(i), x, 460., 13., MUTED, 0.);
        let (pick, back) = match r.seats[i] {
            Device::Wasd => ("A / D    ·    W ready", "S to change"),
            Device::Arrows => ("← / →    ·    ↑ ready", "↓ to change"),
            Device::Pad(_) => ("← / →    ·    A ready", "B to change"),
            Device::Touch => ("Tap ‹  › to choose", ""),
            Device::Cpu => continue,
        };
        if r.ready[i] {
            c.fill(&rounded(x - 83., 478., 166., 30., 12.), MINT, 255);
            c.text(
                &f.sans,
                &format!("READY   ·   {back}"),
                x,
                493.,
                13.,
                INK,
                0.,
            );
        } else {
            c.text(&f.sans, pick, x, 492., 15., color, 0.);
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
            .map(|p| {
                (
                    267. + (p.x / SCALE - 600.) * 0.112,
                    619. + (p.y / SCALE - 415.) * 0.112,
                )
            })
            .collect::<Vec<_>>(),
        true,
    );
    c.stroke(&mini, 9., INK, 255);
    c.stroke(&mini, 4., MINT, 255);
    c.dot(
        264.,
        619. + (course.path[0].y / SCALE - 415.) * 0.112,
        4.,
        GOLD,
        255,
    );
    c.text(&f.sans, "STEERING", 602., 554., 13., MUTED, 1.8);
    let (turn, speed) = if r.touch_driver() {
        ("Point to drive", "Release to coast")
    } else {
        ("Turn left or right", "Automatic acceleration")
    };
    c.text(&f.sans, turn, 602., 595., 21., MINT, 0.);
    c.text(&f.sans, speed, 602., 625., 15., MUTED, 0.);
    let hint = match course.ramps.len() {
        0 => "MANUAL JUMPS",
        1 => "1 RAMP PER LAP",
        _ => "2 RAMPS PER LAP",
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
            267. + (p.x / SCALE - 600.) * 0.112,
            619. + (p.y / SCALE - 415.) * 0.112,
            4.,
            0xff8547,
            255,
        );
    }
    let steering = if r.touch_driver() {
        "Point the stick where you want to go. Hold Brake to stop and reverse."
    } else {
        "Steer left or right with WASD, the arrows or a stick. Hold up for extra speed and down to brake or reverse."
    };
    c.text(&f.sans, steering, 600., 673., 16., PAPER, 0.);
    let jump = if r.touch_driver() {
        "Tap Jump to clear hazards"
    } else {
        "Keyboard jump   ·   Space or Enter        Controller   ·   RT gas, LT brake, X or Y jump"
    };
    c.text(&f.sans, jump, 600., 702., 16., GOLD, 0.);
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
    order: [usize; RACERS],
    laps: [usize; RACERS],
    seconds: i32,
    powers: [Option<Power>; RACERS],
    scores: [u32; RACERS],
    countdown: [u8; RACERS],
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
        countdown: r.drivers.map(|d| {
            if d.outside > 0. {
                (5. - d.outside).ceil() as u8
            } else {
                0
            }
        }),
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
        countdown,
    } = hud(race);
    c.fill(&rounded(0., 0., 1200., 79., 0.), INK, 255);
    for (rank, &i) in order.iter().enumerate() {
        let x = 14. + 156. * rank as f32;
        c.text(&f.sans, &(rank + 1).to_string(), x, 39., 19., MUTED, 0.);
        c.fill(&rounded(x + 13., 10., 64., 30., 10.), PAINT[i], 255);
        c.text(&f.sans, &driver(i, race), x + 45., 25., 16., INK, 0.);
        c.text(
            &f.sans,
            &format!("{} pts", scores[i]),
            x + 45.,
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
            x + 110.,
            if active.is_some() { 27. } else { 39. },
            15.,
            PAPER,
            0.,
        );
        if let Some(power) = active {
            c.text(&f.sans, power.name(), x + 110., 52., 14., power.color(), 0.);
        }
    }
    c.text(
        &f.sans,
        &timer(seconds.max(0) as u32),
        999.,
        39.,
        23.,
        GOLD,
        0.,
    );
    c.fill(&rounded(0., 754., 1200., 46., 0.), INK, 255);
    c.label(&f.sans, TRACKS[r.course].name, 16., 777., 15., GOLD);
    for (i, &left) in countdown.iter().enumerate().take(r.players) {
        let x = 696. + (i as f32 - (r.players - 1) as f32 / 2.) * 241.;
        let hint = match r.seats[i] {
            Device::Wasd if r.setup == super::Setup::Keys(1) => "Jump   ·   Space / Enter",
            Device::Wasd => "Jump   ·   Space",
            Device::Arrows => "Jump   ·   Enter",
            Device::Pad(_) => "Jump   ·   X / Y",
            Device::Touch => "Tap Jump to leap",
            Device::Cpu => unreachable!(),
        };
        c.dot(x - 87., 777., 6., PAINT[i], 255);
        c.label(
            &f.sans,
            &format!("P{}    {hint}", i + 1),
            x - 73.,
            777.,
            14.,
            PAPER,
        );
        if r.stage != Stage::Driving {
            continue;
        }
        let (center, size) = super::views::panel(r.players, i);
        let corner = center - size * 0.5 + glam::vec2(11., 11.);
        let place = order.iter().position(|&id| id == i).unwrap() + 1;
        let tag = if laps[i] == 0 {
            format!("P{}   Finished", i + 1)
        } else {
            format!("P{}    {place} / 6", i + 1)
        };
        c.fill(&rounded(corner.x, corner.y, 114., 31., 10.), INK, 235);
        c.fill(
            &rounded(corner.x + 6., corner.y + 6., 5., 19., 2.),
            PAINT[i],
            255,
        );
        c.text(
            &f.sans,
            &tag,
            corner.x + 62.,
            corner.y + 15.,
            15.,
            PAPER,
            0.,
        );
        if left > 0 {
            let y = corner.y + 20.;
            c.fill(&rounded(center.x - 112., y - 19., 224., 38., 12.), INK, 248);
            c.text(
                &f.sans,
                &format!("Return to track!   {left}s"),
                center.x,
                y,
                18.,
                GOLD,
                0.,
            );
        }
    }
    if r.players == 3 && r.stage == Stage::Driving {
        let (center, size) = super::views::panel(3, 3);
        let y = center.y - size.y * 0.5 + 21.;
        c.fill(&rounded(center.x - 65., y - 14., 130., 28., 9.), INK, 236);
        c.text(&f.sans, "OVERVIEW", center.x, y, 13., MINT, 1.);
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
        let selected = action == Count(r.players);
        let main = matches!((r.stage, action), (Stage::Garage, Ready(_)) | (_, NextRace))
            || r.paused() && action == r.pause_focus;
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
