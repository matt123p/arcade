//! Original eight-bar themes and replies. Each character is an eighth note:
//! 1–7 are scale degrees, a–g the next octave, '-' sustains and '.' rests.
//! The chord underneath each bar is voiced from a MIDI bass note.
use super::{
    Theme,
    synth::{
        Player, Score,
        Tone::{self, *},
    },
};
use Theme::*;

#[derive(Clone, Copy)]
struct Chord(u8, [u8; 4]);
const fn maj(root: u8) -> Chord {
    Chord(root, [0, 4, 7, 11])
}
const fn min(root: u8) -> Chord {
    Chord(root, [0, 3, 7, 10])
}
const fn dom(root: u8) -> Chord {
    Chord(root, [0, 4, 7, 10])
}
const fn six(root: u8) -> Chord {
    Chord(root, [0, 4, 7, 9])
}
type Bar = (Chord, &'static str);

// Afterglow — C major
const LOBBY: [Bar; 16] = [
    (maj(41), "3--.56a-"),
    (dom(43), "b-a-5---"),
    (min(40), ".35-7-5-"),
    (min(45), "63--2-1-"),
    (maj(41), "3--.56a-"),
    (dom(43), "b--.a-5-"),
    (maj(36), "3-2-1---"),
    (maj(36), "..2-3-5-"),
    (min(45), "c-b-a--."),
    (min(40), "75--3-5-"),
    (maj(41), "6--5.3-4"),
    (maj(36), "5-----.."),
    (min(38), "4-6-a-6-"),
    (min(40), "5--.73--"),
    (maj(41), ".3456---"),
    (dom(43), "5-2--..."),
];
// Felt & Ivory — F major
const CARDS: [Bar; 16] = [
    (maj(41), ".35-a---"),
    (min(38), "6---..53"),
    (min(43), "4-2--..."),
    (dom(36), ".25-4--2"),
    (min(45), "3---..12"),
    (min(38), "3-56----"),
    (min(43), "..42-1--"),
    (dom(36), "2---...."),
    (maj(34), "...6a-b-"),
    (maj(41), "c--a5---"),
    (Chord(40, [0, 3, 6, 10]), ".72-4--2"),
    (dom(45), "3--.5-3-"),
    (min(38), "6--53---"),
    (min(43), "2-4-6--4"),
    (dom(36), ".5-4-2--"),
    (six(41), "1-----.."),
];
// Pull-Back Parade — G major
const RALLY: [Bar; 16] = [
    (six(43), "5.3.1235"),
    (six(43), "6-5.3--."),
    (six(36), "4.6.a.65"),
    (dom(38), "2-4.5--."),
    (six(43), "5.3.1235"),
    (min(40), "6-a.c-a."),
    (min(45), "64.2.4-6"),
    (dom(38), "5--.2.34"),
    (six(36), "6-64.a-6"),
    (six(43), "53.1.3-5"),
    (min(45), "4-46.ab-"),
    (dom(38), "a-75.2-."),
    (min(40), "3.56.a.c"),
    (six(36), "a-6.4.3."),
    (dom(38), "2.45.7-2"),
    (six(43), "1---.235"),
];
// Ion Trails — E natural minor
const SPACE: [Bar; 16] = [
    (min(40), "1-5.a-75"),
    (min(40), ".3.2.15."),
    (maj(36), "6.3.6-a-"),
    (dom(38), "7-4.2---"),
    (min(40), "1-5.a-75"),
    (six(43), "3.57.c-b"),
    (maj(36), "a.65.3-6"),
    (dom(38), "7-2-.45."),
    (min(45), "4--.6-a-"),
    (min(40), "b-a-5--."),
    (maj(36), "c-b.a.65"),
    (dom(38), "7--.4-2-"),
    (min(45), "4.6.a-.6"),
    (min(40), "5.3.15-7"),
    (maj(36), "6-a-3.6."),
    (dom(38), "7-.42---"),
];
// Orchard Waltz — D major, three beats to a bar
const WOOD: [Bar; 16] = [
    (six(38), "3-523-"),
    (dom(45), "2---57"),
    (min(35), "a-6-53"),
    (six(43), "4---.."),
    (six(38), "3-523-"),
    (dom(45), "2-457-"),
    (six(43), "6.5432"),
    (six(38), "1---.."),
    (six(43), "6-a-b-"),
    (six(38), "c-a-5-"),
    (min(40), "4-624-"),
    (dom(45), "5--.75"),
    (min(35), "6-3-56"),
    (six(43), "4-2-34"),
    (dom(45), "5.427-"),
    (six(38), "1---.."),
];
// Rain Check — B flat major
const RIVER: [Bar; 16] = [
    (six(34), ".3.5-613"),
    (min(43), "6--.5.3."),
    (min(36), ".2.4-624"),
    (dom(41), "5--.2--."),
    (six(34), ".3.5-6a5"),
    (min(43), "3-1..3.6"),
    (min(36), "4.2-.46."),
    (dom(41), "5-42.1-."),
    (maj(39), "6-4.6-ab"),
    (min(38), "c--.75-."),
    (min(36), ".64.2.46"),
    (dom(41), "5---.2.5"),
    (maj(39), "a.6-.4.6"),
    (min(43), "3--.5-31"),
    (min(36), "2.46.42."),
    (dom(41), "5---..12"),
];
// Slipstream — A natural minor
const GT: [Bar; 16] = [
    (min(33), "1-35a-75"),
    (maj(41), "6--5.36."),
    (maj(36), "3-57c-ba"),
    (dom(43), "7-5.2-57"),
    (min(33), "1-35a-75"),
    (maj(41), "6--ac-a6"),
    (min(38), "4-6-a64."),
    (dom(43), "7--.25-7"),
    (maj(41), "a---c-ba"),
    (dom(43), "b--.7-57"),
    (min(40), "5-7-b-75"),
    (min(33), "a-5-31-3"),
    (maj(41), "6.6.a-c-"),
    (dom(43), "b7.5.2-4"),
    (min(40), "5-7-5-32"),
    (min(33), "1---.135"),
];

// Refraction — G major, glassy call and response
const PRISM: [Bar; 16] = [
    (maj(36), ".3.56-a5"),
    (dom(38), "2-5.7.2-"),
    (six(43), "3.1-..35"),
    (min(40), "6-35.31."),
    (maj(36), ".3.56-a5"),
    (dom(38), "2-5.7.a-"),
    (six(43), "b-a.5.31"),
    (six(43), ".2353-.."),
    (min(45), "a-6.4-24"),
    (min(47), "3-5.7-a7"),
    (maj(36), "6.4.3-46"),
    (min(40), "3-.1..35"),
    (min(45), "6-a.64.2"),
    (dom(38), "5-b.7-a7"),
    (six(43), "5.3.1-23"),
    (six(43), "1---.235"),
];

fn tune(theme: Theme) -> (&'static [Bar; 16], u8, Tone, Tone, f32, f32, f32) {
    // Tonic, lead and contrasting voice, tempo, swing and mix trim.
    match theme {
        Launcher => (&LOBBY, 60, Keys, Bell, 91., 0.08, 0.110),
        Solitaire => (&CARDS, 65, Piano, Keys, 69., 0.19, 0.105),
        Pocket => (&RALLY, 55, Brass, Pluck, 138., 0.18, 0.093),
        Nova => (&SPACE, 64, Pulse, Lead, 128., 0., 0.094),
        Acorn => (&WOOD, 62, Flute, Marimba, 122., 0.04, 0.117),
        Puddle => (&RIVER, 58, Marimba, Keys, 99., 0.48, 0.114),
        Prism => (&PRISM, 55, Bell, Pulse, 118., 0.12, 0.100),
        Sunset => (&GT, 57, Lead, Pulse, 152., 0., 0.088),
    }
}
pub fn compose(theme: Theme) -> Player {
    let (bars, key, lead, reply, bpm, swing, trim) = tune(theme);
    let minor = matches!(theme, Nova | Sunset);
    let scale = if minor {
        [0, 2, 3, 5, 7, 8, 10]
    } else {
        [0, 2, 4, 5, 7, 9, 11]
    };
    let beats = if theme == Acorn { 3 } else { 4 };
    let mut score = Score::new(bpm, beats, 32, swing);
    for bar in 0..32 {
        let section = bar / 8;
        let b = bar % 8;
        let (chord, melody) = bars[(b + 8 * (section % 2)) as usize];
        let start = bar * beats * 4;
        let light = section == 2 && b < 4;
        let sound = if section == 1 || light { reply } else { lead };
        let phrase = melody.as_bytes();
        assert_eq!(phrase.len(), beats as usize * 2);
        for (i, &ch) in phrase.iter().enumerate() {
            let degree = match ch {
                b'1'..=b'7' => ch - b'1',
                b'a'..=b'g' => ch - b'a' + 7,
                b'-' | b'.' => continue,
                _ => unreachable!(),
            };
            let note = key + scale[(degree % 7) as usize] + degree / 7 * 12;
            let tick = start + 2 * i as u32;
            let length = 1 + phrase[i + 1..].iter().take_while(|&&c| c == b'-').count() as u32;
            let volume = if i % 2 == 0 { 0.66 } else { 0.54 };
            score.note(tick, sound, note, 2 * length - 1, volume, 0.08);
            if section == 3 && i % 2 == 0 && b < 7 {
                score.note(
                    tick,
                    reply,
                    if theme == Solitaire {
                        note - 12
                    } else {
                        note + 12
                    },
                    length,
                    0.19,
                    -0.33,
                );
            }
        }
        accompany(&mut score, theme, start, chord, bar);
        if theme != Solitaire && !light {
            drums(&mut score, theme, start, b, section);
        }
    }
    score.build(trim, if minor { 0.20 } else { 0.13 })
}

fn accompany(s: &mut Score, theme: Theme, t: u32, chord: Chord, bar: u32) {
    let Chord(root, intervals) = chord;
    let keys = intervals.map(|i| root + 12 + i);
    let bass = if root >= 41 { root - 12 } else { root };
    let lift = bar >= 16;
    let mut low = |tick, n, d, v| s.note(t + tick, Bass, n, d, v, 0.);
    match theme {
        Launcher | Solitaire => {
            low(0, bass, 7, 0.48);
            low(9, bass + intervals[2], 5, 0.32);
        }
        Acorn => {
            low(0, root, 3, 0.52);
            if bar % 2 == 1 {
                low(9, root + 7, 2, 0.34);
            }
        }
        Pocket | Prism => {
            for (i, n) in [(0, 0), (3, 12), (6, 7), (8, 0), (11, 7), (14, 12)] {
                low(i, bass + n, if n == 0 { 3 } else { 1 }, 0.68);
            }
        }
        Nova | Sunset => {
            for i in 0..8 {
                let n = if i == 7 && bar % 2 == 1 {
                    7
                } else if i % 2 == 0 {
                    0
                } else {
                    12
                };
                low(
                    i * 2,
                    bass + n,
                    if theme == Nova { 1 } else { 2 },
                    if i % 2 == 0 { 0.49 } else { 0.68 },
                );
            }
        }
        Puddle => {
            low(0, bass, 4, 0.67);
            low(6, bass + 7, 2, 0.55);
            low(9, bass + 12, 3, 0.59);
            low(14, bass + 7, 2, 0.41);
        }
    }
    let mut stabs = |ticks: &[u32], tone, len, gain| {
        for &i in ticks {
            for (j, &pitch) in keys.iter().enumerate() {
                s.note(t + i, tone, pitch, len, gain, [-0.47, 0.34, -0.24, 0.46][j]);
            }
        }
    };
    match theme {
        Prism => stabs(&[2, 7, 10, 14], Keys, 2, 0.20),
        Launcher => stabs(&[0], Pad, 16, 0.19),
        Solitaire => stabs(&[0, 10], Keys, 5, 0.14),
        Acorn => stabs(&[4, 8], Pluck, 2, 0.28),
        Pocket => stabs(&[2, 5, 10, 13], Keys, 2, 0.235),
        Puddle => stabs(&[2, 6, 10, 14], Pluck, 2, 0.245),
        Nova => stabs(&[0], Pad, 15, 0.17),
        Sunset => stabs(&[2, 6, 10, 14], Lead, 2, 0.215),
    }
    let pattern: &[u8] = match theme {
        Solitaire => {
            if lift {
                &[3, 2, 1, 2, 0, 1, 3, 2]
            } else {
                &[0, 2, 1, 3, 2, 1, 0, 2]
            }
        }
        Prism if lift => &[0, 3, 1, 2, 3, 2, 1, 3],
        Launcher => &[0, 1, 2, 3, 2, 1, 3, 2],
        Nova => &[0, 2, 1, 3, 2, 1, 2, 3, 0, 1, 2, 1, 3, 2, 1, 2],
        Sunset if lift => &[0, 2, 1, 3, 0, 1, 3, 2],
        Acorn if lift => &[0, 2, 1, 3, 2, 1],
        _ => &[],
    };
    for (i, &degree) in pattern.iter().enumerate() {
        let note = keys[degree as usize]
            + if matches!(theme, Nova | Sunset) {
                12
            } else {
                0
            };
        let tone = if theme == Solitaire { Piano } else { Pluck };
        let spacing = if theme == Nova { 1 } else { 2 };
        s.note(
            t + i as u32 * spacing,
            tone,
            note,
            spacing,
            if theme == Nova { 0.21 } else { 0.25 },
            if i % 2 == 0 { -0.49 } else { 0.47 },
        );
    }
}

fn drums(s: &mut Score, theme: Theme, t: u32, bar: u32, section: u32) {
    let (kicks, snares, gain): (&[u32], &[u32], f32) = match theme {
        Prism => (&[0, 7, 8, 14], &[4, 12], 0.74),
        Launcher => (&[0, 10], &[4, 12], 0.38),
        Pocket => (&[0, 6, 8, 11], &[4, 12], 0.8),
        Nova => (&[0, 3, 10, 14], &[8], 0.86),
        Acorn => (&[0], &[4, 8], 0.43),
        Puddle => (&[0, 7, 10], &[4, 12], 0.69),
        Sunset => (&[0, 4, 8, 12], &[4, 12], 0.96),
        Solitaire => return,
    };
    for &i in kicks {
        s.note(t + i, Kick, 36, 2, gain, 0.);
    }
    let snare = if matches!(theme, Puddle | Acorn | Launcher) {
        Rim
    } else {
        Snare
    };
    for &i in snares {
        s.note(
            t + i,
            snare,
            if snare == Rim { 77 } else { 53 },
            2,
            gain * 0.58,
            -0.12,
        );
    }
    let end = if theme == Acorn { 12 } else { 16 };
    for i in (0..end).step_by(2) {
        s.note(
            t + i,
            Hat,
            72,
            1,
            if i % 4 == 0 { 0.09 } else { 0.19 } * gain,
            0.32,
        );
    }
    if bar == 7 && section != 2 {
        for i in [end - 3, end - 2, end - 1] {
            s.note(
                t + i,
                snare,
                if snare == Rim { 74 } else { 48 },
                1,
                gain * 0.36,
                0.11,
            );
        }
    }
}
