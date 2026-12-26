use super::*;
use crate::{
    Gpu,
    canvas::{Canvas, rounded},
    launcher::*,
    render::Scene,
};
use glam::Vec2Swizzles;

pub fn screen(p: Vec2) -> Vec2 {
    vec2(120., 400.) + p.yx() * 80.
}
impl Golf {
    fn paint(&self, gpu: &Gpu, vr: bool) {
        let mut c = Canvas::new(1200, 800, 2);
        let f = &gpu.fonts;
        let course = &COURSES[self.course];
        let [ground, _, trim, sky] = course.colors;
        let button = |c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, label: &str, key: KeyCode| {
            let hot = self.target() == Some(key);
            let path = rounded(x - w / 2., y - h / 2., w, h, 16.);
            let primary = h > 50.;
            c.fill(
                &path,
                if hot {
                    PAPER
                } else if primary {
                    GOLD
                } else {
                    INK
                },
                255,
            );
            c.stroke(&path, 1.6, trim, 220);
            c.text(
                &f.sans,
                label,
                x,
                y,
                if primary { 25. } else { 18. },
                if primary || hot { INK } else { PAPER },
                0.,
            );
        };
        c.gradient(
            &rounded(0., 0., 1200., 800., 0.),
            0.,
            800.,
            &[(0., sky), (0.37, ground), (1., NIGHT)],
        );
        for i in 0..180 {
            let x = (i * 379 % 1200) as f32;
            let y = (i * i * 79 % 800) as f32;
            c.dot(x, y, 1.5 + (i % 3) as f32, trim, 50)
        }
        for (y, h) in [(0., 93.), (707., 93.)] {
            c.fill(&rounded(0., y, 1200., h, 0.), NIGHT, 239)
        }
        HOME.draw(&mut c, HOME.hit(self.mouse));
        use KeyCode::*;
        if self.phase != Phase::Paused {
            button(
                &mut c,
                1118.,
                48.,
                118.,
                44.,
                if self.muted { "FX off" } else { "FX on" },
                KeyM,
            )
        }
        match self.phase {
            Phase::Choose => {
                c.text(&f.serif, "Mini-Golf", 600., 47., 41., PAPER, 0.);
                c.fill(&rounded(223., 121., 754., 483., 36.), NIGHT, 222);
                c.text(
                    &f.sans,
                    &format!("COURSE  {:02}  /  10      •      9 HOLES", self.course + 1),
                    600.,
                    163.,
                    18.,
                    trim,
                    2.,
                );
                c.text(&f.serif, course.name, 600., 218., 48., PAPER, 0.);
                let best = self.best[self.course];
                let label = if best == 0 {
                    "Set your first course record".into()
                } else {
                    format!("Personal best   {best} strokes")
                };
                c.text(&f.sans, &label, 600., 559., 21., MINT, 0.);
                button(&mut c, 159., 398., 72., 72., "<", ArrowLeft);
                button(&mut c, 1041., 398., 72., 72., ">", ArrowRight);
                crate::stage_ui::music_credit(&mut c, f, crate::music::Theme::Bossa, 600., 620.);
                button(&mut c, 600., 671., 272., 58., "Tee off", Enter);
            }
            Phase::Play | Phase::Sunk => {
                c.text(&f.serif, course.name, 275., 48., 32., PAPER, 0.);
                c.text(
                    &f.sans,
                    &format!(
                        "HOLE  {} / 9      PAR  {}      SHOTS  {}      TOTAL  {}",
                        self.n + 1,
                        self.hole.par,
                        self.score[self.n],
                        self.total()
                    ),
                    684.,
                    48.,
                    18.,
                    GOLD,
                    0.,
                );
                if self.phase == Phase::Play {
                    button(&mut c, 963., 48., 130., 44., "Pause", KeyP);
                }
            }
            Phase::Paused | Phase::Result => {
                c.text(&f.serif, course.name, 600., 48., 36., PAPER, 0.);
                c.fill(&rounded(107., 146., 986., 444., 30.), INK, 246);
                c.text(
                    &f.serif,
                    if self.paused() {
                        "Paused"
                    } else {
                        "Round complete"
                    },
                    600.,
                    217.,
                    52.,
                    PAPER,
                    0.,
                );
                for i in 0..9 {
                    let x = 200. + i as f32 * 100.;
                    c.text(&f.sans, &format!("{:02}", i + 1), x, 304., 21., GOLD, 0.);
                    c.text(
                        &f.sans,
                        &format!("Par {}", Hole::new(self.course, i).par),
                        x,
                        351.,
                        18.,
                        MUTED,
                        0.,
                    );
                    let s = self.score[i];
                    c.text(
                        &f.sans,
                        &if s > 0 { s.to_string() } else { "–".into() },
                        x,
                        406.,
                        30.,
                        PAPER,
                        0.,
                    );
                }
                let par: u16 = (0..9).map(|n| Hole::new(self.course, n).par).sum();
                c.text(
                    &f.sans,
                    &format!("{} strokes     /     Par {par}", self.total()),
                    600.,
                    482.,
                    28.,
                    MINT,
                    0.,
                );
                if self.paused() {
                    button(&mut c, 475., 543., 196., 44., "R   Restart round", KeyR);
                    button(&mut c, 725., 543., 196., 44., "C   Courses", KeyC);
                    button(&mut c, 480., 669., 210., 46., "Resume", Enter);
                    button(&mut c, 720., 669., 210., 46., "Quit game", KeyQ);
                } else {
                    c.text(
                        &f.sans,
                        &format!("Best round    {}", self.best[self.course]),
                        600.,
                        543.,
                        21.,
                        GOLD,
                        0.,
                    );
                    button(&mut c, 600., 671., 272., 58., "Courses", Enter);
                }
            }
        }
        let tip = if self.phase == Phase::Sunk {
            if self.score[self.n] == 1 {
                "Hole in one!"
            } else {
                "In the cup!"
            }
        } else if self.delay > 0. {
            "Out of play   •   Returning to the last shot"
        } else {
            if matches!(self.phase, Phase::Choose | Phase::Result) {
                course.tip
            } else {
                self.hole.feature.tip()
            }
        };
        c.text(&f.sans, tip, 600., 734., 21., GOLD, 0.);
        let controls = if vr {
            "Stick aim / power    •    Right trigger putt    •    Left trigger teleport    •    X + stick walk    •    Y return"
        } else if self.phase == Phase::Choose {
            gpu.prompts.choose(
                "Left / right to choose    •    Enter to play    •    Finish in the fewest strokes",
                "Choose with the stick    •    A to play    •    Finish in the fewest strokes",
                "Tap the arrows to choose a course    •    Finish in the fewest strokes",
            )
        } else {
            gpu.prompts.choose("Drag toward target and release    •    Left / right aim    •    Up / down power    •    Space putt    •    Esc pause","Stick left / right to aim    •    Up / down for power    •    A to putt    •    Start to pause","Drag toward the target and release    •    Drag farther for a stronger putt")
        };
        c.text(&f.sans, controls, 600., 772., 17., PAPER, 0.);
        gpu.circuit(&c.img);
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32, vr: bool) -> Scene {
        if self.dirty || self.prompts != gpu.prompts {
            self.prompts = gpu.prompts;
            self.paint(gpu, vr);
            self.dirty = false
        }
        let mut scene = Scene::arcade(w, h, true);
        let menu = self.phase == Phase::Choose;

        if menu || matches!(self.phase, Phase::Play | Phase::Sunk) {
            let mesh = world::World::build(self, false);
            for tri in mesh.vertices.as_chunks::<3>().0 {
                let points = [0, 1, 2].map(|i| {
                    let [x, y, z] = tri[i].p;
                    let p = screen(vec2(x, y));
                    let p = if menu {
                        (p - vec2(600., 400.)) * 0.42 + vec2(600., 388.)
                    } else {
                        p
                    };
                    (p + vec2(-3., -5.) * if z >= 3.5 { z - 3.5 } else { z }).extend(z * 100.)
                });
                let [r, g, b] = tri[0].color;
                scene.triangle(points, [r, g, b, 1.]);
            }
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if vr && !menu {
                scene.layers.golf = Some(world::World::build(self, true))
            }
        }
        if self.ready() {
            // The dotted line may be clipped by a nearby rail.
            let a = vec2(466., 681.);
            let b = vec2(734., 681.);
            scene.beam(a, b, 14., 500., INK);
            scene.beam(a, a.lerp(b, self.power), 8., 501., GOLD);
            for k in 1..4 {
                let p = a.lerp(b, k as f32 * 0.25);
                scene.beam(p - Vec2::Y * 4., p + Vec2::Y * 4., 2., 502., INK);
            }
        }
        scene
    }
}
