use tiny_skia::*;
use ttf_parser::{Face, OutlineBuilder, Tag};
pub fn color(c: u32, a: u8) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, a)
}

pub struct Canvas {
    pub img: Pixmap,
    pub t: Transform,
}

pub struct Fonts {
    pub serif: Face<'static>,
    pub sans: Face<'static>,
}

impl Fonts {
    pub fn new() -> Self {
        let mut serif = Face::parse(include_bytes!("../assets/LibreBaskerville.ttf"), 0).unwrap();
        let mut sans = Face::parse(include_bytes!("../assets/DMSans.ttf"), 0).unwrap();
        serif.set_variation(Tag::from_bytes(b"wght"), 500.);
        sans.set_variation(Tag::from_bytes(b"wght"), 600.);
        Self { serif, sans }
    }
}

struct Outline(PathBuilder);

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x: f32, y: f32, u: f32, v: f32) {
        self.0.quad_to(x, y, u, v);
    }
    fn curve_to(&mut self, x: f32, y: f32, u: f32, v: f32, s: f32, t: f32) {
        self.0.cubic_to(x, y, u, v, s, t);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let mut p = PathBuilder::new();
    let a = x + w;
    let b = y + h;
    let d = r * 0.448;
    p.move_to(x + r, y);
    p.line_to(a - r, y);
    p.cubic_to(a - d, y, a, y + d, a, y + r);
    p.line_to(a, b - r);
    p.cubic_to(a, b - d, a - d, b, a - r, b);
    p.line_to(x + r, b);
    p.cubic_to(x + d, b, x, b - d, x, b - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + d, x + d, y, x + r, y);
    p.close();
    p.finish().unwrap()
}

pub fn path(points: &[(f32, f32)], close: bool) -> Path {
    let mut p = PathBuilder::new();
    p.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        p.line_to(x, y);
    }
    if close {
        p.close();
    }
    p.finish().unwrap()
}

impl Canvas {
    pub fn new(w: u32, h: u32, s: u32) -> Self {
        Self {
            img: Pixmap::new(w * s, h * s).unwrap(),
            t: Transform::from_scale(s as f32, s as f32),
        }
    }

    pub fn fill(&mut self, p: &Path, c: u32, a: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(c, a));
        self.img
            .fill_path(p, &paint, FillRule::Winding, self.t, None);
    }

    pub fn gradient(&mut self, p: &Path, y1: f32, y2: f32, stops: &[(f32, u32)]) {
        let paint = Paint {
            shader: LinearGradient::new(
                Point::from_xy(0., y1),
                Point::from_xy(0., y2),
                stops
                    .iter()
                    .map(|&(v, c)| GradientStop::new(v, color(c, 255)))
                    .collect(),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap(),
            ..Default::default()
        };
        self.img
            .fill_path(p, &paint, FillRule::Winding, self.t, None);
    }

    pub fn stroke(&mut self, p: &Path, width: f32, c: u32, a: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(c, a));
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.img.stroke_path(p, &paint, &stroke, self.t, None);
    }

    pub fn poly(&mut self, points: &[(f32, f32)], c: u32) {
        self.fill(&path(points, true), c, 255);
    }
    pub fn line(&mut self, points: &[(f32, f32)], w: f32, c: u32, a: u8) {
        self.stroke(&path(points, false), w, c, a);
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, a: u8) {
        self.fill(&PathBuilder::from_circle(x, y, r).unwrap(), c, a);
    }

    pub fn star(&mut self, x: f32, y: f32, r: f32, c: u32) {
        let t = r * 0.19;
        self.poly(
            &[
                (x, y - r),
                (x + t, y - t),
                (x + r * 0.74, y),
                (x + t, y + t),
                (x, y + r),
                (x - t, y + t),
                (x - r * 0.74, y),
                (x - t, y - t),
            ],
            c,
        );
    }

    // Text is centred about the cap height so numbers stay aligned as they change.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, font: &Face, s: &str, x: f32, y: f32, size: f32, c: u32, spacing: f32) {
        self.draw_text(font, s, (x, y), size, c, Some(spacing));
    }

    pub fn label(&mut self, font: &Face, s: &str, x: f32, y: f32, size: f32, c: u32) {
        self.draw_text(font, s, (x, y), size, c, None);
    }

    fn draw_text(
        &mut self,
        font: &Face,
        s: &str,
        (x, y): (f32, f32),
        size: f32,
        c: u32,
        centered: Option<f32>,
    ) {
        let spacing = centered.unwrap_or_default();
        let scale = size / font.units_per_em() as f32;
        let mut glyphs = Vec::new();
        let mut width = 0.;
        for ch in s.chars() {
            let id = font.glyph_index(ch).unwrap_or_default();
            glyphs.push((id, width));
            width += font.glyph_hor_advance(id).unwrap_or(0) as f32 * scale + spacing;
        }
        let left = if centered.is_some() {
            x - (width - spacing) * 0.5
        } else {
            x
        };
        let t = self.t;
        for (id, offset) in glyphs {
            let mut out = Outline(PathBuilder::new());
            font.outline_glyph(id, &mut out);
            if let Some(p) = out.0.finish() {
                self.t = t
                    .pre_translate(left + offset, y + size * 0.354)
                    .pre_scale(scale, -scale);
                self.fill(&p, c, 255);
            }
        }
        self.t = t;
    }
}

pub fn timer(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}
