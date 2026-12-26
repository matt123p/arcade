//! Printed glass and speaker panel, cached once per table. The VR shader
//! places the live display in the black opening between the speakers.
use super::*;
use tiny_skia::Transform;

pub(crate) fn backbox(f: &Fonts, id: usize) -> Pixmap {
    let t = &TABLES[id];
    let mut c = Canvas::new(540, 416, 2);
    c.img.fill(crate::canvas::color(t.ink, 255));
    let base = c.t;
    // Frame the focal point of each illustration below its title.
    let top = [175., 97., 85., 85., 68., 191., 82., 116., 110., 94.][id];
    c.t = base.pre_scale(1.35, 0.91).pre_translate(0., -top);
    murals::scene(&mut c, f, t);
    c.t = base;
    title(&mut c, t);
    for (x, y, r) in [
        (26., 77., 12.),
        (495., 22., 8.),
        (463., 87., 5.),
        (70., 18., 5.),
    ] {
        c.star(x, y, r, PAPER);
    }
    // Black mask and two fine illuminated stripes around the glass.
    for (inset, width, col) in [(3., 9., DARK), (9., 2., t.neon), (13., 1., t.gold)] {
        c.stroke(
            &rounded(inset, inset, 540. - 2. * inset, 264. - 2. * inset, 4.),
            width,
            col,
            255,
        );
    }
    c.gradient(
        &rounded(0., 264., 540., 152., 0.),
        264.,
        416.,
        &[
            (0., 0x08080f),
            (0.08, 0x343344),
            (0.4, 0x151725),
            (1., 0x080914),
        ],
    );
    c.line(&[(0., 266.), (540., 266.)], 2., 0x8992a4, 255);
    for x in [54., 486.] {
        speaker(&mut c, x, t);
    }
    let bezel = rounded(106., 275., 328., 129., 8.);
    c.fill(&bezel, 0x090509, 255);
    c.stroke(&bezel, 4., 0x02020a, 255);
    c.stroke(&bezel, 1.5, t.neon, 225);
    c.img
}

fn title(c: &mut Canvas, t: &game::Table) {
    let mut face = ttf_parser::Face::parse(include_bytes!("../../assets/DMSans.ttf"), 0).unwrap();
    face.set_variation(ttf_parser::Tag::from_bytes(b"wght"), 950.);
    let name = t.name.to_uppercase().replace(' ', "  ");
    let width: f32 = name
        .chars()
        .map(|ch| {
            let glyph = face.glyph_index(ch).unwrap();
            face.glyph_hor_advance(glyph).unwrap() as f32 / face.units_per_em() as f32
        })
        .sum();
    let old = c.t;
    c.t = old.pre_translate(270., 52.).pre_concat(Transform::from_row(
        (450. / width).min(84.),
        -1.6,
        -13.,
        72.,
        0.,
        0.,
    ));
    // Offset outlines give the lettering an enamel edge and deep shadow.
    for (y, r, col) in [
        (0.102, 0.082, DARK),
        (0.049, 0.066, t.neon),
        (0., 0.049, DARK),
    ] {
        for i in 0..10 {
            let d = Vec2::from_angle(i as f32 * TAU / 10.) * r;
            c.text(&face, &name, d.x, y + d.y, 1., col, 0.);
        }
    }
    c.text(&face, &name, 0., 0.031, 1., t.gold, 0.);
    c.text(&face, &name, 0., 0., 1., 0xfff6d6, 0.);
    c.t = old;
}

fn speaker(c: &mut Canvas, x: f32, t: &game::Table) {
    let y = 340.;
    c.dot(x, y, 49., 0x02030b, 255);
    for (r, w, col) in [(47., 2., 0x57556b), (42., 4., t.neon), (38., 1., t.gold)] {
        circle(c, x, y, r, w, col);
    }
    c.gradient(
        &PathBuilder::from_circle(x, y, 36.).unwrap(),
        y - 36.,
        y + 36.,
        &[
            (0., 0x73778a),
            (0.32, 0x303449),
            (0.67, 0x1a1d29),
            (1., 0x4e5265),
        ],
    );
    for j in -11..=11 {
        for i in -10..=10 {
            let u = vec2(i as f32 * 3.6 + (j & 1) as f32 * 1.8, j as f32 * 3.1);
            if u.length_squared() < 35. * 35. {
                c.dot(x + u.x, y + u.y, 1.45, 0x04050b, 255);
            }
        }
    }
    for sign in [-1., 1.] {
        for dy in [-57., 57.] {
            let (x, y) = (x + sign * 39., y + dy);
            c.dot(x, y, 3.5, 0x020309, 255);
            c.dot(x, y - 0.5, 2.6, 0xa6a5af, 255);
            c.line(&[(x - 1.4, y + 0.9), (x + 1.4, y - 1.9)], 1.3, DARK, 255);
        }
    }
}
