//! Offline Store trailer director. All shots run the actual 120 Hz game demos.
#[path = "store_media.rs"]
mod store_media;
use crate::{Screen, brand::*, cabinets::Kind, canvas::*, demo::Demo, launcher, render::Gpu, vr};
use glam::{Quat, vec3};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tiny_skia::{PixmapPaint, Transform};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// The Windows build script puts the standalone generator in the repo's target folder.
// Allow Explorer launches with an arbitrary working directory.
fn project_root() -> Result<()> {
    let exe = std::env::current_exe()?;
    if let Some(root) = exe
        .ancestors()
        .find(|p| p.join("assets/music").is_dir() && p.join("Cargo.toml").is_file())
    {
        std::env::set_current_dir(root)?;
    }
    Ok(())
}

fn encoder_path() -> std::ffi::OsString {
    if let Some(path) = std::env::var_os("FFMPEG") {
        return path;
    }
    #[cfg(windows)]
    if let Ok(entries) = std::fs::read_dir("target/ffmpeg") {
        for entry in entries.flatten() {
            let path = entry.path().join("bin/ffmpeg.exe");
            if path.is_file() {
                return path.into_os_string();
            }
        }
    }
    "ffmpeg".into()
}
const FPS: u32 = 30;
const W: u32 = 1920;
const H: u32 = 1080;
const BOARD: [u32; 2] = [1500, 1000];

struct Shot {
    game: Screen,
    title: &'static str,
    caption: &'static str,
}
use Screen::*;
const COIL: Screen = Cabinet(Kind::Coil);
const VOLT: Screen = Cabinet(Kind::Volt);
const FERRY: Screen = Cabinet(Kind::Ferry);
const QUARRY: Screen = Cabinet(Kind::Quarry);
const fn shot(game: Screen, title: &'static str, caption: &'static str) -> Shot {
    Shot {
        game,
        title,
        caption,
    }
}
const PLAY: &[Shot] = &[
    shot(Launcher, "Ten games", "Pick your\nfirst game"),
    shot(Shooter, "Nova Patrol", "Hold the line\nagainst robots"),
    shot(Prism, "Prism Break", "Bank a shot\ninto the bricks"),
    shot(QUARRY, "Comet Quarry", "Shatter rocks\nand grab gems"),
    shot(VOLT, "Volt Vixen", "Fire left\nand right"),
    shot(FERRY, "Ember Ferry", "Steer through\nthe caverns"),
    shot(Crossing, "Puddle Dash", "Dodge traffic\nand ride logs"),
    shot(COIL, "Orchard Coil", "Eat fruit\nand grow"),
    shot(Climb, "Acorn Ascent", "Climb to\nthe rescue"),
    shot(Reef, "Reef Sweep", "Read clues and\nflag mines"),
    shot(Solitaire, "Solitaire", "Play a hand\nof Klondike"),
    shot(Launcher, "Play offline", "Keyboard or\ncontroller"),
];
const VR: &[Shot] = &[
    shot(Launcher, "Tiny Arcade VR", "Take a seat among the stars"),
    shot(
        Shooter,
        "Nova Patrol",
        "Defend a floating playfield in orbit",
    ),
    shot(
        QUARRY,
        "Comet Quarry",
        "Pilot a ship through an asteroid field",
    ),
    shot(VOLT, "Volt Vixen", "Dodge drones above the neon skyline"),
    shot(Prism, "Prism Break", "Send a shot across the court"),
    shot(COIL, "Orchard Coil", "Chase fruit in a summer garden"),
    shot(Climb, "Acorn Ascent", "Climb through the treetops"),
    shot(Reef, "Reef Sweep", "Look down at a puzzle by the lake"),
    shot(Solitaire, "Solitaire", "Play a hand as the rain rolls in"),
    shot(
        Launcher,
        "Tiny Arcade VR",
        "Ten games in seated VR  /  OpenXR headset required",
    ),
];

fn caption(gpu: &Gpu, shot: &Shot, index: usize, is_vr: bool) -> Canvas {
    let mut c = Canvas::new(W, H, 1);
    let f = &gpu.fonts.sans;
    if is_vr {
        c.fill(&rounded(0., 954., 1920., 126., 0.), 0x0b0b25, 241);
        c.fill(&rounded(80., 988., 6., 54., 2.), MINT, 255);
        c.label(f, shot.title, 110., 1029., 42., MINT);
        c.label(f, shot.caption, 535., 1029., 39., PAPER);
    } else {
        c.gradient(
            &rounded(0., 0., 1920., 1080., 0.),
            0.,
            1080.,
            &[(0., 0x201547), (0.5, 0x100e26), (1., 0x27204b)],
        );
        for i in 0..100 {
            c.dot(
                (i * 131 % 394) as f32,
                (i * 337 % 1080) as f32,
                1.8,
                VIOLET,
                92,
            );
        }
        for (letters, y, center, scale) in [(0..4, 120., 459.25, 1.25), (4..10, 211., 697.25, 1.20)]
        {
            c.t = Transform::from_translate(210., y)
                .pre_scale(scale, 1.22)
                .pre_translate(-center, -41.);
            marquee(&mut c, letters);
        }
        c.t = Transform::identity();
        let tag = if shot.game == Launcher {
            if index == 0 {
                "NOW PLAYING"
            } else {
                "YOUR TURN"
            }
            .to_string()
        } else {
            format!("GAME  {index:02} / 10")
        };
        c.text(f, &tag, 210., 411., 24., GOLD, 3.);
        c.text(f, shot.title, 210., 485., 45., MINT, 0.);
        for (i, s) in shot.caption.lines().enumerate() {
            c.text(f, s, 210., 584. + i as f32 * 53., 40., PAPER, 0.);
        }
        let icon = icon(2);
        c.img.draw_pixmap(
            0,
            0,
            icon.as_ref(),
            &PixmapPaint::default(),
            Transform::from_translate(130., 777.).pre_scale(0.625, 0.625),
            None,
        );
        c.fill(&rounded(408., 40., 4., 1000., 0.), MINT, 200);
    }
    c
}

// Ease between physical viewpoints. Render fresh room geometry and relief for every frame.
fn viewpoint(game: Screen, index: usize, t: f32, u: f32) -> vr::View {
    let desk = matches!(game, Reef | Solitaire);
    let ease = 0.5 - 0.5 * (u * std::f32::consts::PI).cos();
    let side = if index.is_multiple_of(2) { 1. } else { -1. };
    let sweep = side * (1. - 2. * ease);
    let x = if desk { 0.12 * sweep } else { 0.23 * sweep };
    let pitch = if desk { -0.19 - 0.34 * ease } else { -0.136 };
    let yaw = if desk {
        x * 0.80
    } else {
        x * 0.41 + side * 0.18 * (1. - ease)
    };
    vr::View {
        eye: vec3(x, 0.02 * (t * 1.25).sin(), 0.06 * (1. - ease)),
        rotation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
        half_height: if desk {
            0.66 - 0.065 * ease
        } else {
            0.70 - 0.11 * ease
        },
        time: if game == Solitaire {
            1145. + t * 2.
        } else {
            8. + t + index as f32 * 4.
        },
        level: 0.32 + 0.13 * (t * std::f32::consts::TAU * 2.).cos(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    Gameplay,
    Vr,
    Listing,
}

fn export(gpu: &mut Gpu, out: &Path, cut: Cut, proof: bool) -> Result<()> {
    let is_vr = cut == Cut::Vr;
    let listing = cut == Cut::Listing;
    let (name, shots, secs, song, credit) = if is_vr {
        (
            "TinyARCADE-VR",
            VR,
            4,
            "vintage",
            "Vintage Menu by iamoneabe",
        )
    } else {
        (
            if listing {
                "TinyARCADE-Preview"
            } else {
                "TinyARCADE-Gameplay"
            },
            if listing {
                &PLAY[1..PLAY.len() - 1]
            } else {
                PLAY
            },
            3,
            "darkness_road",
            "Darkness Road by MintoDog",
        )
    };
    let total = secs * shots.len() as u32;
    let frames = secs * FPS;
    let [w, h] = if is_vr { vr::BOARD } else { BOARD };
    gpu.resize_targets(w, h);
    let camera = is_vr.then(|| vr::Preview::new(gpu, W, H));
    let mut encoder = if proof {
        None
    } else {
        Some(
            Command::new(encoder_path())
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "rawvideo",
                    "-pixel_format",
                    "rgba",
                    "-video_size",
                    &format!("{W}x{H}"),
                    "-framerate",
                    &FPS.to_string(),
                    "-i",
                    "pipe:0",
                    "-i",
                ])
                .arg(format!("assets/music/{song}.ogg"))
                .args([
                    "-t",
                    &total.to_string(),
                    "-map",
                    "0:v",
                    "-map",
                    "1:a",
                    "-map_metadata",
                    "-1",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "veryfast",
                ])
                .args(if listing {
                    &[
                        "-profile:v",
                        "high",
                        "-level:v",
                        "4.0",
                        "-b:v",
                        "11M",
                        "-minrate",
                        "11M",
                        "-maxrate",
                        "11M",
                        "-bufsize",
                        "11M",
                        "-x264-params",
                        "nal-hrd=cbr",
                    ][..]
                } else {
                    &["-crf", "16"]
                })
                .args([
                    "-pix_fmt",
                    "yuv420p",
                    "-vf",
                    &format!("fade=in:d=0.25,fade=out:st={}:d=0.5", total as f32 - 0.5),
                    "-af",
                    &format!("afade=in:d=0.2,afade=out:st={}:d=1.5", total as f32 - 1.5),
                    "-c:a",
                    "aac",
                    "-ar",
                    "48000",
                    "-b:a",
                    if listing { "256k" } else { "192k" },
                    "-movflags",
                    "+faststart",
                    "-metadata",
                    &format!("title={name}"),
                    "-metadata",
                    &format!("copyright={}", store_media::COPYRIGHT),
                    "-metadata",
                    &format!("comment=Music: {credit} (CC0). Excerpt with fades."),
                ])
                .arg(out.join(format!("{name}.partial.mp4")))
                .stdin(Stdio::piped())
                .spawn()?,
        )
    };
    let timestamp = |seconds: u32| {
        format!(
            "{:02}:{:02}:{:02}.000",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    };
    let mut vtt = format!("WEBVTT\n\nNOTE {}\n\n", store_media::COPYRIGHT);
    for (index, shot) in shots.iter().enumerate() {
        println!("{name}   {}/{}   {}", index + 1, shots.len(), shot.title);
        let start = index as u32 * secs;
        let note = if index == 0 {
            format!("[Instrumental music: {credit}]\n")
        } else {
            String::new()
        };
        vtt.push_str(&format!(
            "{} --> {}\n{note}{} — {}\n\n",
            timestamp(start),
            timestamp(start + secs),
            shot.title,
            shot.caption.replace('\n', " ")
        ));
        let mut game = (shot.game != Launcher).then(|| Demo::named(shot.title));
        if game.is_none() {
            launcher::draw(gpu, Default::default(), Some(false), Some(is_vr));
        }
        let overlay = caption(gpu, shot, index + usize::from(listing), is_vr);
        for n in 0..frames {
            if let Some(g) = &mut game {
                for _ in 0..120 / FPS {
                    g.play();
                }
            }
            if proof && n != frames / 2 {
                continue;
            }
            let t = n as f32 / FPS as f32;
            let u = n as f32 / (frames - 1) as f32;
            let scene = if let Some(g) = &mut game {
                g.gameplay(gpu, w, h)
            } else {
                launcher::scene(w, h, t + 1., (n * 10 / frames) as usize)
            };
            let mut frame = if let Some(camera) = &camera {
                let mut p = camera.frame(gpu, scene, shot.game, viewpoint(shot.game, index, t, u));
                p.draw_pixmap(
                    0,
                    0,
                    overlay.img.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                p
            } else {
                let play = gpu.screenshot(scene, w, h);
                let mut p = overlay.img.clone();
                for (line, row) in play
                    .data()
                    .chunks_exact(w as usize * 4)
                    .zip(p.data_mut().chunks_exact_mut(W as usize * 4).skip(40))
                {
                    row[420 * 4..].copy_from_slice(line);
                }
                p
            };
            let progress = (index as f32 + u) / shots.len() as f32;
            let bar = (progress * W as f32) as usize;
            for row in frame.pixels_mut().rchunks_exact_mut(W as usize).take(6) {
                row[..bar].fill(color(MINT, 255).to_color_u8().premultiply());
            }
            if proof || (index == 0 && n == frames / 2) {
                let file = if proof {
                    format!("{name}-{index:02}.png")
                } else {
                    format!("{name}.png")
                };
                std::fs::write(out.join(file), store_media::png(&frame)?)?;
            }
            if let Some(child) = &mut encoder {
                if let Err(err) = child.stdin.as_mut().unwrap().write_all(frame.data()) {
                    let _ = child.wait();
                    return Err(err.into());
                }
            }
        }
    }
    if let Some(mut child) = encoder {
        if !child.wait()?.success() {
            return Err("FFmpeg failed".into());
        }
        std::fs::rename(
            out.join(format!("{name}.partial.mp4")),
            out.join(format!("{name}.mp4")),
        )?;
        std::fs::write(out.join(format!("{name}.vtt")), vtt)?;
    }
    Ok(())
}

// Render the desktop scenes directly, without window chrome or a VR control.
fn screenshots(gpu: &mut Gpu, dir: &Path, snap: bool) -> Result<()> {
    let (w, h) = if snap { (1500, 1000) } else { (2560, 1600) };
    gpu.resize_targets(w, h);
    let order: &[usize] = if snap {
        &[0, 4, 6, 9, 10]
    } else {
        &[0, 4, 6, 2, 9, 10, 8, 3, 5, 7]
    };
    for (position, &id) in order.iter().enumerate() {
        let shot = &PLAY[id];
        let scene = if shot.game == Launcher {
            launcher::draw(gpu, Default::default(), Some(false), None);
            launcher::scene(w, h, 1.0, 0)
        } else {
            let mut demo = Demo::named(shot.title);
            for _ in 0..180 {
                demo.play();
            }
            demo.gameplay(gpu, w, h)
        };
        let frame = gpu.screenshot(scene, w, h);
        // Store screenshots are opaque RGB, without an alpha channel.
        let rgb: Vec<_> = frame
            .data()
            .chunks_exact(4)
            .flat_map(|p| &p[..3])
            .copied()
            .collect();
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, w, h);
        encoder.set_color(png::ColorType::Rgb);
        encoder.add_text_chunk("Copyright".into(), store_media::COPYRIGHT.into())?;
        encoder.write_header()?.write_image_data(&rgb)?;
        let file = dir.join(format!(
            "{:02}-{}.png",
            position + 1,
            shot.title.replace(' ', "-")
        ));
        if snap && bytes.len() >= 2_000_000 {
            return Err(format!("{} exceeds the Snap Store limit", file.display()).into());
        }
        std::fs::write(file, bytes)?;
    }
    Ok(())
}

pub fn run(args: &[String]) -> Result<()> {
    project_root()?;
    let proof = match args {
        [] => false,
        [mode] if mode == "--proof" => true,
        [mode] if mode == "--listings" || mode == "--snap" => false,
        _ => return Err("Usage: --trailers [--proof | --listings | --snap]".into()),
    };
    let out = Path::new(if proof {
        "target/trailer-proof"
    } else {
        "target/packages/trailers"
    });
    fastrand::seed(2026);
    let mut gpu = crate::block_on(Gpu::new(
        &wgpu::Instance::default(),
        None,
        BOARD[0],
        BOARD[1],
    ));
    if args
        .first()
        .is_some_and(|a| a == "--snap" || a == "--listings")
    {
        let snap = Path::new("store/snap");
        store_media::prepare(snap)?;
        screenshots(&mut gpu, snap, true)?;
        if args[0] == "--snap" {
            return Ok(());
        }
        let mac = Path::new("store/mac");
        store_media::prepare(mac)?;
        screenshots(&mut gpu, mac, false)?;
        export(&mut gpu, mac, Cut::Listing, false)?;
        for ext in ["mp4", "vtt", "png"] {
            let file = format!("TinyARCADE-Preview.{ext}");
            std::fs::copy(mac.join(&file), snap.join(&file))?;
        }
    } else {
        store_media::prepare(out)?;
        for cut in [Cut::Gameplay, Cut::Vr] {
            export(&mut gpu, out, cut, proof)?;
        }
    }
    Ok(())
}
