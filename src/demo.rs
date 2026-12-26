//! Idle launcher playback. These games never enter the live game's save path.
use crate::{
    cabinets::{Cabinet, Kind},
    canvas::{Canvas, rounded},
    climb::Climb,
    crossing::Crossing,
    launcher::{GOLD, INK, MINT, PAPER},
    prism::Prism,
    reef::Reef,
    render::{Gpu, Scene},
    shooter::Patrol,
    solitaire::{
        self,
        play::{Button, Play},
    },
};

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 50;
const IDLE_SECONDS: f32 = 30.;
const HZ: u32 = 120;
const PLAY_TICKS: u32 = 10 * HZ;
const SCORE_TICKS: u32 = 6 * HZ;

#[derive(Default)]
pub struct Attract {
    idle: f32,
    next: usize,
    current: Option<Box<Demo>>,
}

impl Attract {
    pub fn active(&self) -> bool {
        self.current.is_some()
    }
    pub fn reset(&mut self) -> bool {
        self.idle = 0.;
        self.current.take().is_some()
    }
    pub fn tick(&mut self, dt: f32) {
        if let Some(demo) = &mut self.current {
            if !demo.advance(dt) {
                return;
            }
        } else {
            self.idle += dt;
            if self.idle < IDLE_SECONDS {
                return;
            }
        }
        self.current = Some(Box::new(Demo::new(self.next)));
        self.next = (self.next + 1) % ROTATION.len();
    }
    pub fn render(&mut self, gpu: &mut Gpu, w: u32, h: u32) -> Scene {
        self.current.as_mut().unwrap().render(gpu, w, h)
    }
}

enum Game {
    Pinball(crate::pinball::Pinball),
    Prism(Prism),
    Reef(Reef),
    Shooter(Patrol),
    Cabinet(Cabinet),
    Crossing(Crossing),
    Climb(Climb),
    Cards(Play),
}

// Start each excerpt after the serve, countdown or opening deal.
const ROTATION: &[(&str, u32, fn() -> Game)] = &[
    ("Prism Break", 8, || Game::Prism(Prism::demo())),
    ("Pinball", 12, || {
        Game::Pinball(crate::pinball::Pinball::demo())
    }),
    ("Volt Vixen", 24, || {
        Game::Cabinet(Cabinet::demo(Kind::Volt, 2))
    }),
    ("Acorn Ascent", 2, || Game::Climb(Climb::demo())),
    ("Comet Quarry", 3, || {
        Game::Cabinet(Cabinet::demo(Kind::Quarry, 1))
    }),
    ("Orchard Coil", 4, || {
        Game::Cabinet(Cabinet::demo(Kind::Coil, 1))
    }),
    ("Nova Patrol", 3, || Game::Shooter(Patrol::demo())),
    ("Puddle Dash", 1, || Game::Crossing(Crossing::demo())),
    ("Ember Ferry", 2, || {
        Game::Cabinet(Cabinet::demo(Kind::Ferry, 1))
    }),
    ("Reef Sweep", 6, || Game::Reef(Reef::demo())),
    ("Solitaire", 9, || {
        Game::Cards(Play::new(solitaire::play::FIRST))
    }),
];

pub(crate) struct Demo {
    title: &'static str,
    game: Game,
    tick: u32,
    remaining: u32,
    fraction: f32,
    scores: bool,
    banner_prompts: Option<crate::prompts::Prompts>,
}

impl Demo {
    #[cfg(all(feature = "trailers", any(windows, target_os = "linux")))]
    pub(crate) fn named(title: &str) -> Self {
        let index = ROTATION
            .iter()
            .position(|shot| shot.0 == title)
            .unwrap_or_else(|| panic!("Unknown demo: {title}"));
        Self::new(index)
    }
    fn new(index: usize) -> Self {
        let (title, seconds, start) = ROTATION[index];
        let mut demo = Self {
            title,
            game: start(),
            tick: 0,
            remaining: PLAY_TICKS,
            fraction: 0.,
            scores: false,
            banner_prompts: None,
        };
        for _ in 0..seconds * HZ {
            demo.play();
        }
        demo
    }
    pub(crate) fn play(&mut self) {
        match &mut self.game {
            Game::Pinball(g) => g.demo_step(),
            Game::Prism(g) => g.demo_step(),
            Game::Reef(g) => g.demo_step(self.tick),
            Game::Shooter(g) => g.demo_step(self.tick),
            Game::Cabinet(g) => g.demo_step(self.tick),
            Game::Climb(g) => g.demo_step(),
            Game::Crossing(g) => g.demo_step(self.tick),
            Game::Cards(g) => {
                if self.tick >= 2 * HZ && self.tick.is_multiple_of(84) {
                    g.demo_move();
                }
                g.tick(1. / HZ as f32);
                g.sounds.clear();
            }
        }
        self.tick += 1;
    }
    fn table_visible(&self) -> bool {
        match &self.game {
            Game::Pinball(g) => g.board.visible(),
            Game::Prism(g) => g.board.visible(),
            Game::Reef(g) => g.scores_visible(),
            Game::Shooter(g) => g.board.visible(),
            Game::Cabinet(g) => g.scores_visible(),
            Game::Climb(g) => g.board.visible(),
            Game::Crossing(g) => g.board.visible(),
            Game::Cards(g) => g.modal.is_some(),
        }
    }
    fn show_scores(&mut self) {
        match &mut self.game {
            Game::Pinball(g) => g.board.open(),
            Game::Prism(g) => g.board.open(),
            Game::Reef(g) => g.scores().open(),
            Game::Shooter(g) => g.board.open(),
            Game::Cabinet(g) => g.demo_scores(),
            Game::Climb(g) => g.board.open(),
            Game::Crossing(g) => g.board.open(),
            Game::Cards(g) => {
                solitaire::load_scores(g);
                g.command(Button::Scores(g.board.rules.draw_three));
            }
        }
        self.scores = true;
        self.remaining = SCORE_TICKS;
    }
    fn advance(&mut self, dt: f32) -> bool {
        self.fraction += dt * HZ as f32;
        while self.fraction >= 1. {
            self.fraction -= 1.;
            if !self.scores {
                self.play();
            }
            self.remaining -= 1;
            if self.remaining == 0 || (!self.scores && self.table_visible()) {
                if self.scores {
                    return true;
                }
                self.show_scores();
            }
        }
        false
    }
    pub(crate) fn gameplay(&mut self, gpu: &mut Gpu, w: u32, h: u32) -> Scene {
        match &mut self.game {
            Game::Pinball(g) => g.render(gpu, w, h),
            Game::Prism(g) => g.render(gpu, w, h),
            Game::Reef(g) => g.render(gpu, w, h),
            Game::Shooter(g) => g.render(gpu, w, h),
            Game::Cabinet(g) => g.render(gpu, w, h),
            Game::Climb(g) => g.render(gpu, w, h),
            Game::Crossing(g) => g.render(gpu, w, h),
            Game::Cards(g) => {
                if std::mem::take(&mut g.dirty) {
                    gpu.ui(
                        &solitaire::ui::draw(g, &gpu.fonts, gpu.prompts),
                        g.look.theme,
                    );
                }
                g.scene(w, h)
            }
        }
    }
    fn render(&mut self, gpu: &mut Gpu, w: u32, h: u32) -> Scene {
        let mut scene = self.gameplay(gpu, w, h);
        if self.banner_prompts != Some(gpu.prompts) {
            self.banner_prompts = Some(gpu.prompts);
            let mut c = Canvas::new(WIDTH, HEIGHT, 2);
            let banner = rounded(0., 0., WIDTH as f32, HEIGHT as f32, 0.);
            c.fill(&banner, INK, 255);

            let font = &gpu.fonts.sans;
            c.text(font, "DEMO", 128., 25., 18., GOLD, 1.8);
            c.text(font, self.title, 324., 25., 21., PAPER, 0.);
            c.text(
                font,
                gpu.prompts.choose(
                    "Press any key or click to return to the menu",
                    "Press any button to return to the menu",
                    "Tap to return to the menu",
                ),
                846.,
                25.,
                18.,
                MINT,
                0.,
            );
            gpu.demo_banner(&c.img);
        }
        scene.demo_banner();
        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_rotation_wakes_without_restarting_the_same_game() {
        let mut a = Attract::default();
        a.tick(IDLE_SECONDS - 1.);
        assert!(!a.active());
        assert!(!a.reset());
        a.tick(1.);
        assert!(!a.active());
        a.tick(IDLE_SECONDS);
        assert!(a.active());
        assert!(a.reset());
        a.tick(IDLE_SECONDS);
        assert_eq!(a.current.unwrap().title, ROTATION[1].0);
    }
    #[test]
    fn gameplay_is_already_running_and_precedes_its_own_table() {
        for i in 0..ROTATION.len() {
            let mut d = Demo::new(i);
            for t in 0..PLAY_TICKS {
                let visible = d.table_visible();
                assert!(!visible, "{} ended early at {}", d.title, t);
                assert!(!d.advance(1. / HZ as f32));
            }
            assert!(d.scores && d.table_visible(), "{}", d.title);
            assert!(d.advance(6.));
        }
    }

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn render_rotation() {
        let mut gpu =
            futures_lite::future::block_on(Gpu::new(&wgpu::Instance::default(), None, 600, 400));
        for i in 0..ROTATION.len() {
            let mut d = Demo::new(i);
            for _ in 0..3 {
                let scene = d.render(&mut gpu, 600, 400);
                assert!(scene.fits_vertex_buffer());
                gpu.screenshot(scene, 600, 400);
                d.advance(5.);
            }
        }
    }
}
