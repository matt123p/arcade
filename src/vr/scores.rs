//! Rear score display. The shader and both aim rays use the same poses.
use super::*;
use crate::{
    Arcade,
    canvas::{Canvas, Fonts, rounded, timer},
    launcher::{GOLD, MINT, MUTED, PAPER},
    solitaire,
};
use glam::{vec2, vec3};
use std::time::{Duration, Instant};

pub(super) const SIZE: [u32; 3] = [2880, 1200, 1];
const COLORS: [u32; 11] = [
    MINT, 0xff96dd, 0xb8ef85, 0x79ccff, 0xff887e, 0x68eaff, 0xc5a1ff, 0xffad64, 0xbfef67, 0x65ffe6,
    0xffcc56,
];

#[derive(PartialEq)]
struct Table {
    title: &'static str,
    subtitle: String,
    columns: [&'static str; 4],
    rows: Vec<[String; 4]>,
}

impl Table {
    fn arcade(title: &'static str, stage: &'static str, board: &crate::leaderboard::Board) -> Self {
        Self {
            title,
            subtitle: "HIGH SCORES".into(),
            columns: ["NAME", stage, "TIME", "SCORE"],
            rows: board
                .standings()
                .map(|(name, points, level, seconds)| {
                    [
                        name.into(),
                        level.to_string(),
                        seconds.map(timer).unwrap_or_else(|| "—".into()),
                        points.to_string(),
                    ]
                })
                .collect(),
        }
    }

    fn cards(scores: &solitaire::scores::HighScores, three: bool) -> Self {
        Self {
            title: "Solitaire",
            subtitle: if three { "DRAW THREE" } else { "DRAW ONE" }.into(),
            columns: ["", "MOVES", "TIME", "SCORE"],
            rows: scores
                .entries(three)
                .iter()
                .map(|e| {
                    [
                        String::new(),
                        e.moves.to_string(),
                        timer(e.seconds),
                        e.points().to_string(),
                    ]
                })
                .collect(),
        }
    }

    fn paint(&self, c: &mut Canvas, f: &Fonts, i: usize) {
        let accent = COLORS[i];
        c.t = tiny_skia::Transform::from_translate((i % 6 * 480) as f32, (i / 6 * 600) as f32);
        c.gradient(
            &rounded(0., 0., 480., 600., 0.),
            0.,
            600.,
            &[(0., 0x21345a), (0.25, 0x101b38), (1., 0x090f27)],
        );
        c.fill(&rounded(0., 0., 480., 8., 0.), accent, 255);
        c.star(48., 42., 10., accent);
        c.star(432., 42., 10., accent);
        c.text(&f.sans, self.title, 240., 43., 34., PAPER, 0.);
        c.text(&f.sans, &self.subtitle, 240., 82., 18., accent, 2.);
        let xs = if self.columns[2].is_empty() {
            [0., 168., 0., 349.]
        } else if self.columns[0].is_empty() {
            [0., 134., 260., 389.]
        } else {
            [104., 189., 282., 397.]
        };
        c.text(&f.sans, "#", 36., 125., 18., MUTED, 0.);
        for (x, label) in xs.into_iter().zip(self.columns) {
            if !label.is_empty() {
                c.text(&f.sans, label, x, 125., 16., MUTED, 1.);
            }
        }
        for row in 0..10 {
            let y = 162. + row as f32 * 42.;
            if row % 2 == 0 {
                c.fill(&rounded(14., y - 20., 452., 40., 8.), 0x233960, 170);
            }
            let ink = if row < 3 { GOLD } else { PAPER };
            c.text(&f.sans, &format!("{:02}", row + 1), 36., y, 20., ink, 0.);
            if let Some(values) = self.rows.get(row) {
                for (x, value) in xs.into_iter().zip(values) {
                    if !value.is_empty() {
                        c.text(
                            &f.sans,
                            value,
                            x,
                            y,
                            if value.len() > 7 { 18. } else { 23. },
                            ink,
                            0.,
                        );
                    }
                }
            } else {
                c.text(
                    &f.sans,
                    if row == 0 { "No scores yet" } else { "—" },
                    240.,
                    y,
                    20.,
                    MUTED,
                    0.,
                );
            }
        }
        c.line(&[(28., 576.), (452., 576.)], 2., accent, 160);
    }
}

fn upload(gpu: &Gpu, renderer: &Renderer, tables: &[Table; 11]) {
    let mut c = Canvas::new(SIZE[0], SIZE[1], 1);
    for (i, t) in tables.iter().enumerate() {
        t.paint(&mut c, &gpu.fonts, i);
    }
    gpu.upload(&renderer.scores, &c.img);
}

impl Arcade {
    pub(crate) fn refresh_vr_scores(&mut self) {
        let Some(vr) = &mut self.vr else { return };
        let wall = &mut vr.wall;
        let now = Instant::now();
        if wall
            .checked
            .is_some_and(|last| now.duration_since(last) < Duration::from_secs(1))
        {
            return;
        }
        wall.checked = Some(now);
        // Golf stores individual course records in the course picker.
        let mut games = Self::GAMES.into_iter().filter(|game| *game != Screen::Golf);
        let tables = std::array::from_fn(|_| match games.next().unwrap() {
            Screen::Launcher | Screen::Golf => unreachable!(),
            Screen::Solitaire => {
                if let Some(cards) = &self.cards {
                    Table::cards(&cards.scores, cards.board.rules.draw_three)
                } else {
                    let saved = wall.saved.get_or_insert_with(solitaire::saved_scores);
                    Table::cards(
                        saved,
                        saved.entries(false).is_empty() && !saved.entries(true).is_empty(),
                    )
                }
            }
            Screen::Shooter => Table::arcade("Nova Patrol", "WAVE", &self.patrol.board),
            Screen::Climb => Table::arcade("Acorn Ascent", "LEVEL", &self.climb.board),
            Screen::Crossing => Table::arcade("Puddle Dash", "LEVEL", &self.crossing.board),
            Screen::Pinball => Table::arcade(self.pinball.title(), "ROUND", &self.pinball.board),
            Screen::Prism => Table::arcade("Prism Break", "COURT", &self.prism.board),
            Screen::Cabinet(k) => {
                Table::arcade(k.title(), "STAGE", &self.cabinets[k as usize].board)
            }
            Screen::Reef => {
                let (level, board) = self.reef.standings();
                Table {
                    title: "Reef Sweep",
                    subtitle: format!("FASTEST TIMES · {}", level.to_uppercase()),
                    columns: ["", "NAME", "", "TIME"],
                    rows: board
                        .standings()
                        .map(|(name, seconds, _, _)| {
                            [String::new(), name.into(), String::new(), timer(seconds)]
                        })
                        .collect(),
                }
            }
        });
        if wall.tables.as_ref() != Some(&tables) {
            upload(&self.gpu, &vr.renderer, &tables);
            wall.tables = Some(tables);
        }
    }
}

#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub(super) struct Display {
    poses: [[f32; 4]; 11],
    cursor: [f32; 4], // uv, hovered index + 1, focus amount
}

#[derive(Default)]
pub(super) struct Wall {
    checked: Option<Instant>,
    saved: Option<solitaire::scores::HighScores>,
    tables: Option<[Table; 11]>,
    focus: Option<usize>,
    progress: [f32; 11],
    last: f32,
    hover: Option<(usize, Vec2)>,
    pressed: [bool; 2],
    captured: [Option<usize>; 2],
}

impl Wall {
    pub fn cancel_input(&mut self) {
        self.captured = [None; 2];
        self.hover = None;
    }

    pub fn advance(&mut self, time: f32) {
        let step = ((time - self.last) / 0.38).clamp(0., 1.);
        self.last = time;
        for (i, p) in self.progress.iter_mut().enumerate() {
            *p = (*p + if self.focus == Some(i) { step } else { -step }).clamp(0., 1.);
        }
        self.hover = None;
    }
    fn pose(&self, i: usize) -> [f32; 4] {
        let t = self.progress[i];
        let u = t * t * (3. - 2. * t);
        // Looking back, viewer right is seat-local negative X.
        let center = vec3(
            (if i < 5 { 2. - i as f32 } else { 7.5 - i as f32 }) * 0.91,
            if i < 5 { 0.55 } else { -0.57 },
            2.65,
        )
        .lerp(vec3(0., -0.03, 1.12), u);
        center.extend(0.84 + u * 0.1).to_array()
    }
    pub fn display(&self) -> Display {
        let mut cursor = self
            .hover
            .map_or([0.; 4], |(i, p)| [p.x, p.y, (i + 1) as f32, 0.]);
        cursor[3] = self.progress.iter().copied().fold(0., f32::max);
        Display {
            poses: std::array::from_fn(|i| self.pose(i)),
            cursor,
        }
    }
    fn hit(&self, origin: Vec3, dir: Vec3) -> Option<(usize, Vec2)> {
        if dir.z <= 0.001 {
            return None;
        }
        let mut best = None;
        let mut depth = f32::INFINITY;
        for i in 0..11 {
            let [x, y, z, w] = self.pose(i);
            let t = (z - origin.z) / dir.z;
            if t <= 0. || t >= depth {
                continue;
            }
            let p = origin + dir * t;
            let uv = vec2(x - p.x, y - p.y) / vec2(w, w * 1.25) + 0.5;
            if (uv - 0.5).abs().max_element() <= 0.5 {
                best = Some((i, uv));
                depth = t;
            }
        }
        best
    }

    // Own a trigger from press through release so a wall click cannot fire
    // a weapon, and a held shot cannot turn into a score selection.
    pub fn input(&mut self, hand: usize, ray: Option<(Vec3, Vec3)>, down: bool) -> bool {
        let hit = ray.and_then(|(o, d)| self.hit(o, d));
        if hit.is_some() && (self.hover.is_none() || down) {
            self.hover = hit;
        }
        if down && !self.pressed[hand] {
            self.captured[hand] = hit.map(|h| h.0);
        }
        self.pressed[hand] = down;
        let captured = self.captured[hand];
        if !down
            && let Some(i) = self.captured[hand].take()
            && hit.is_some_and(|h| h.0 == i)
        {
            self.focus = (self.focus != Some(i)).then_some(i);
        }
        down && captured.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ray(wall: &Wall, index: usize, hand: usize) -> (Vec3, Vec3) {
        let [x, y, z, _] = wall.pose(index);
        let origin = vec3(if hand == 0 { -0.2 } else { 0.2 }, -0.2, 0.3);
        (origin, (vec3(x, y, z) - origin).normalize())
    }

    #[test]
    fn both_hands_can_pull_and_return_all_tables() {
        for hand in 0..2 {
            for i in 0..11 {
                let mut wall = Wall::default();
                let far = ray(&wall, i, hand);
                assert_eq!(wall.hit(far.0, far.1).unwrap().0, i);
                assert!(!wall.input(hand, Some(far), true));
                assert!(!wall.input(hand, Some(far), false));
                assert_eq!(wall.focus, Some(i));
                wall.advance(0.19);
                assert!((1.12..2.65).contains(&wall.pose(i)[2]));
                wall.advance(0.4);
                let close = ray(&wall, i, hand);
                assert_eq!(wall.hit(close.0, close.1).unwrap().0, i);
                assert!(!wall.input(hand, Some(close), true));
                assert!(!wall.input(hand, Some(close), false));
                wall.advance(0.8);
                assert_eq!(wall.focus, None);
                assert_eq!(wall.pose(i), Wall::default().pose(i));
            }
        }
    }

    #[test]
    fn unconfirmed_scores_stay_off_the_wall() {
        use winit::keyboard::{Key, KeyCode, NamedKey};
        let mut board = crate::leaderboard::Board::default();
        board.finish_with_time(4800, 3, Some(125));
        let snapshot =
            |board: &crate::leaderboard::Board| Table::arcade("Nova Patrol", "WAVE", board);
        assert!(snapshot(&board).rows.is_empty());
        board.key(KeyCode::Enter, &Key::Named(NamedKey::Enter));
        assert_eq!(snapshot(&board).rows[0][1..], ["3", "02:05", "4800"]);
    }

    #[test]
    fn crossing_between_game_and_wall_preserves_trigger_ownership() {
        let mut wall = Wall::default();
        let far = Some(ray(&wall, 3, 0));
        let front = Some((Vec3::ZERO, Vec3::NEG_Z));
        assert!(wall.input(0, front, true));
        assert!(wall.input(0, far, true));
        assert!(!wall.input(0, far, false));
        assert_eq!(wall.focus, None);
        assert!(!wall.input(0, far, true));
        assert!(!wall.input(0, front, true));
        assert!(!wall.input(0, front, false));
        assert_eq!(wall.focus, None);
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn rear_view_renders_the_grid_and_enlarged_table() {
        let gpu =
            futures_lite::future::block_on(Gpu::new(&g::Instance::default(), None, 1200, 800));
        let renderer = Renderer::new(&gpu, gpu.format);
        let mut wall = Wall::default();
        let target = gpu.device.create_texture(&texture(
            [1200, 800, 1],
            gpu.format,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
        ));
        let tables =
            std::array::from_fn(|_| Table::arcade("Nova Patrol", "WAVE", &Default::default()));
        upload(&gpu, &renderer, &tables);
        let render = |wall: &Wall| {
            renderer.draw(
                &gpu,
                &target.create_view(&Default::default()),
                Camera {
                    layout: Layout::new(Screen::Launcher, &Default::default(), Vec2::ZERO),
                    rotation: Quat::from_rotation_y(std::f32::consts::PI).to_array(),
                    slopes: [-1.02, 1.02, 0.68, -0.68],
                    scores: wall.display(),
                    params: [0., 4., 0.4, 0.],
                    ..Default::default()
                },
                false,
            );
            gpu.read_pixels(&target)
        };
        let aim = Some(ray(&wall, 1, 0));
        wall.input(0, aim, true);
        let grid = render(&wall);
        let poses = wall.display().poses;
        wall.input(0, aim, false);
        wall.advance(0.5);
        let near = render(&wall);
        assert_ne!(grid.pixel(600, 400), near.pixel(600, 400));
        for [x, y, z, _] in poses {
            let px = (600. - x / z * 600. / 1.02) as u32;
            let py = (400. - y / z * 400. / 0.68) as u32;
            assert_ne!(grid.pixel(px, py), near.pixel(px, py));
        }
    }
}
