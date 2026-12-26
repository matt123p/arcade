//! Run with cargo run --release --example store-art -- [output-directory]
use std::path::{Path, PathBuf};

#[allow(dead_code)]
#[path = "../src/canvas.rs"]
mod canvas;
use canvas::*;
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
#[allow(dead_code)]
#[path = "../src/brand.rs"]
mod brand;
use brand::*;
#[path = "../src/store_media.rs"]
mod store_media;

fn sprite(c: &mut Canvas, x: f32, y: f32, d: f32, rows: &[&str]) {
    for (i, s) in rows.iter().enumerate() {
        for (j, b) in s.bytes().enumerate() {
            let col = match b {
                b'R' => 0xff547d,
                b'P' => 0xffb1bf,
                b'G' => GOLD,
                b'O' => 0xff8b47,
                b'W' => PAPER,
                b'M' => MINT,
                b'B' => 0x318ddd,
                b'V' => VIOLET,
                _ => continue,
            };
            let r = rounded(
                x + (j as f32 - s.len() as f32 / 2.) * d,
                y + (i as f32 - rows.len() as f32 / 2.) * d,
                d + 0.15,
                d + 0.15,
                0.,
            );
            c.fill(&r, col, 255);
        }
    }
}
fn cover(w: u32, s: u32) -> Pixmap {
    let mut c = Canvas::new(w, 1080, s);
    let sq = w == 1080;
    let banner = w == 3240;
    let hero = w == 1920 || banner;
    let width = w as f32;
    let x = if banner {
        2070.
    } else if hero {
        1180.
    } else {
        width / 2.
    };
    let t = c.t;
    let r = if hero {
        472.
    } else if sq {
        382.
    } else {
        308.
    };
    let y = if hero {
        563.
    } else if sq {
        737.
    } else {
        708.
    };
    c.gradient(
        &rounded(0., 0., width, 1080., 0.),
        0.,
        1080.,
        &[
            (0., 0x0a0927),
            (0.34, 0x221450),
            (0.62, 0x5c2183),
            (0.77, 0xfb499c),
            (0.78, 0x32125d),
            (1., 0x090822),
        ],
    );
    let mut rng = fastrand::Rng::with_seed(2026);
    for i in 0..(if hero { 540 } else { 240 }) {
        let (px, py) = if hero {
            (rng.f32() * width, rng.f32() * 761.)
        } else {
            (
                ((i * 1579 + 31) % 1061) as f32 / 1061. * width,
                ((i * 239 + 13) % 761) as f32,
            )
        };
        let a = (i * 43 % 136 + 38) as u8;
        let d = if i % 4 == 0 { 3. } else { 1.6 };
        c.fill(&rounded(px, py, d, d, 0.), PAPER, a);
    }
    for i in (1..=36).rev() {
        c.dot(x, y, r + i as f32 * 3., 0xff4d8f, 3);
    }
    c.gradient(
        &tiny_skia::PathBuilder::from_circle(x, y, r).unwrap(),
        y - r,
        842.,
        &[
            (0., 0xffeb94),
            (0.36, 0xff9255),
            (0.72, 0xff499b),
            (1., 0xae268c),
        ],
    );
    for i in 0..11 {
        let h = if hero {
            360. + i as f32 * 45.
        } else {
            560. + i as f32 * 27.
        };
        let a = (r * r - (h - y) * (h - y)).sqrt();
        c.fill(
            &rounded(x - a - 2., h, 2. * a + 4., 2. + i as f32 * 1.65, 0.),
            0x40115e,
            95 + i * 14,
        );
    }
    for side in [-1., 1.] {
        if hero {
            // A distant skyline behind the foreground rooftops.
            for j in 0..(if banner { 65 } else { 38 }) {
                let dx = 250. + j as f32 * 29.;
                let px = x + side * dx - 16.;
                let h = (0.18 * dx).min(180.) + rng.f32() * 91.;
                c.fill(&rounded(px, 836. - h, 34., h, 0.), 0x451863, 255);
                c.fill(&rounded(px, 836. - h, 34., 3., 0.), PINK, 180);
                for k in 0..(h as i32 / 18) {
                    c.fill(
                        &rounded(px + 6., 844. - h + k as f32 * 17., 17., 3., 0.),
                        VIOLET,
                        105,
                    );
                }
            }
        }
        for j in 0..(if banner {
            102
        } else if hero {
            56
        } else {
            23
        }) {
            let h = if hero {
                22. + rng.f32() * 80.
            } else {
                15. + ((j * 151 + if side > 0. { 17 } else { 0 }) % 73) as f32
            };
            let px = x + side * (180. + j as f32 * 19.) - 11.;
            c.fill(&rounded(px, 838. - h, 23., h, 0.), 0x21104b, 255);
            if j % 3 == 1 {
                c.fill(&rounded(px + 8., 824. - h, 3., 16., 0.), 0x21104b, 255);
            }
            for k in 0..(h as i32 / 12) {
                if (k + j) % 3 != 0 {
                    c.fill(
                        &rounded(px + 5., 843. - h + k as f32 * 11., 5., 4., 0.),
                        PINK,
                        163,
                    );
                }
            }
        }
    }
    c.gradient(
        &rounded(0., 836., width, 244., 0.),
        836.,
        1080.,
        &[(0., 0x471572), (0.47, 0x200f50), (1., 0x0b0927)],
    );
    let count = if banner {
        84
    } else if hero {
        48
    } else {
        24
    };
    for i in -count..=count {
        let d = i as f32;
        c.line(
            &[(x + d * 25., 836.), (x + d * 172., 1080.)],
            2.,
            VIOLET,
            125,
        );
    }
    for h in [836., 844., 856., 874., 900., 938., 995., 1073.] {
        c.line(&[(0., h), (width, h)], 2., VIOLET, 132);
    }
    for i in 0..16 {
        let a = i as f32 * 3.;
        c.fill(
            &rounded(x - 260. + a, 912. + a, 520. - 2. * a, 98. - 2. * a, 50. - a),
            0x090922,
            40,
        );
    }
    let scale = if hero {
        6.5
    } else if sq {
        4.85
    } else {
        4.6
    };
    let art = icon(12);
    let q = scale / 12.;
    c.img.draw_pixmap(
        0,
        0,
        art.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..Default::default()
        },
        t.pre_translate(x - 64. * scale, 963. - 120. * scale)
            .pre_scale(q, q),
        None,
    );
    let heart = [
        ".RR.RR.", "RPRRRRR", "RPRRRRR", "RRRRRRR", ".RRRRR.", "..RRR..", "...R...",
    ];
    let coin = [
        "..GGG..", ".GWGGO.", "GWGGGGO", "GWGOGGO", "GGGOGGO", "GGGOGGO", "GGGGGGO", ".GGGGO.",
        "..OOO..",
    ];
    let ship = [
        "....W....",
        "...WWW...",
        "...WMW...",
        "...MBM...",
        ".W.WBW.W.",
        ".WWWWWWW.",
        "WWMMBMMWW",
        "BB.BBB.BB",
        "...OGO...",
        "....O....",
    ];
    // Partner Center overlays its own title on the landscape image.
    if hero {
        let bot = [
            ".M.....M.",
            "..M...M..",
            ".MMMMMMM.",
            "MMBBMBBMM",
            "MMMMMMMMM",
            ".MM...MM.",
            "MM.....MM",
        ];
        sprite(&mut c, x - 422., 209., 14., &heart);
        sprite(&mut c, x + 433., 200., 13., &coin);
        sprite(&mut c, x + 583., 438., 14., &bot);
        for (dx, col) in [(-16., PINK), (0., GOLD), (16., PINK)] {
            for i in 0..20 {
                c.fill(
                    &rounded(x - 586. + dx, 513. + i as f32 * 10., 10., 9., 0.),
                    col,
                    200 - i * 10,
                );
            }
        }
        sprite(&mut c, x - 581., 444., 15., &ship);
        for (px, py, d, col) in [
            (340., 224., 15., VIOLET),
            (522., 547., 19., GOLD),
            (686., 306., 11., PAPER),
            (867., 108., 13., MINT),
            (820., 634., 23., PAPER),
            (1516., 147., 17., GOLD),
            (1680., 318., 19., MINT),
            (1771., 617., 26., PAPER),
            (602., 917., 14., MINT),
            (1626., 891., 15., GOLD),
            (243., 462., 10., PAPER),
            (483., 135., 11., MINT),
        ] {
            c.star(px + x - 1180., py, d, col);
        }
        return c.img;
    }
    // Align the 5.5-unit marquee pixels to whole pixels at the larger size.
    let factor = if sq { 32. / 11. } else { 26. / 11. };
    for (tiny, top, z, mid) in [
        (true, if sq { 55. } else { 75. }, 2., 459.25),
        (false, if sq { 196. } else { 216. }, factor, 697.25),
    ] {
        c.t = t
            .pre_translate(x, top)
            .pre_scale(z, 2.)
            .pre_translate(-mid, -41.);
        marquee(&mut c, if tiny { 0..4 } else { 4..10 });
    }
    c.t = t;
    for side in [-1., 1.] {
        for i in 0..3 {
            let len = (x - 240.) * (1. - 0.2 * i as f32);
            let cx = x + side * (200. + len / 2.);
            c.fill(
                &rounded(
                    cx - len / 2.,
                    (if sq { 89. } else { 109. }) + 19. * i as f32,
                    len,
                    10.,
                    0.,
                ),
                [GOLD, 0xff8968, PINK][i],
                255,
            );
        }
    }
    let off = if sq { 378. } else { 266. };
    sprite(&mut c, x - off, 477., if sq { 11. } else { 8. }, &heart);
    sprite(&mut c, x + off, 466., if sq { 10. } else { 7. }, &coin);
    if sq {
        sprite(&mut c, x + 449., 659., 9., &ship);
        sprite(&mut c, x - 434., 665., 7., &coin);
    }
    for (dx, h, d, col) in [
        (-0.92, 358., 15., GOLD),
        (0.89, 366., 14., MINT),
        (-0.89, 618., 20., PAPER),
        (0.88, 574., 18., PAPER),
        (-0.61, 392., 12., MINT),
        (0.57, 388., 10., GOLD),
        (0.86, 70., 9., PAPER),
        (-0.68, 48., 8., MINT),
        (-0.77, 925., 11., MINT),
        (0.74, 893., 12., GOLD),
    ] {
        c.star(x + x * dx, h, d, col);
    }
    c.img
}
fn resize(p: &Pixmap, w: u32, h: u32) -> Pixmap {
    let mut out = Pixmap::new(w, h).unwrap();
    out.draw_pixmap(
        0,
        0,
        p.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..Default::default()
        },
        Transform::from_scale(w as f32 / p.width() as f32, h as f32 / p.height() as f32),
        None,
    );
    out
}

// The Store uses two cover resolutions per slot and one PNG per tile size.
fn save(
    dir: &Path,
    name: &str,
    image: &Pixmap,
    limit_mb: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = dir.join(format!(
        "TinyARCADE-{name}-{}x{}.png",
        image.width(),
        image.height()
    ));
    let png = store_media::png(image)?;
    if png.len() >= limit_mb * 1_000_000 {
        return Err(format!("{} exceeds {limit_mb} MB", file.display()).into());
    }
    std::fs::write(&file, &png)?;
    println!("{} ({} bytes)", file.display(), png.len());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let dir = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| "store/windows".into());
    if dir == Path::new("--help") || dir == Path::new("-h") {
        println!(
            "store-art [output-directory | --listings | --snap]\nDefault: Windows covers and tiles in store/windows. --snap: Snap banner and icon. --listings: also export the Mac icon."
        );
        return Ok(());
    }
    if args.next().is_some() {
        return Err("Expected at most one output directory".into());
    }
    if dir == Path::new("--listings") || dir == Path::new("--snap") {
        let snap = Path::new("store/snap");
        store_media::prepare(snap)?;
        let mut images = vec![
            (snap.join("banner.png"), resize(&cover(3240, 1), 1920, 640)),
            (snap.join("icon.png"), icon(4)),
        ];
        if dir == Path::new("--listings") {
            let mac = Path::new("store/mac");
            store_media::prepare(mac)?;
            images.push((mac.join("icon-1024.png"), icon(8)));
        }
        for (file, image) in images {
            let bytes = store_media::png(&image)?;
            if bytes.len() >= 2_000_000 {
                return Err(format!("{} exceeds 2 MB", file.display()).into());
            }
            std::fs::write(file, bytes)?;
        }
        return Ok(());
    }
    store_media::prepare(&dir)?;
    for (name, w) in [("Poster", 720), ("Box", 1080), ("Hero", 1920)] {
        let p = cover(w, 2);
        save(&dir, name, &p, 50)?;
        save(&dir, name, &resize(&p, w, 1080), 50)?;
    }
    // Downsample in stages to preserve small details on the cabinet face.
    let p = icon(12);
    for n in [71, 150, 300] {
        let mut a = resize(&p, 4 * n, 4 * n);
        for m in [2 * n, n] {
            a = resize(&a, m, m);
        }
        save(&dir, "Tile", &a, 5)?;
    }
    Ok(())
}
