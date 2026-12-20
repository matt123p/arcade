//! Each cue keeps a streaming Vorbis decoder. Only audible cues decode packets.
//! Game switches preserve playheads, while race and wave changes start fresh.
mod spectrum;
use crate::storage;
use lewton::inside_ogg::OggStreamReader;
use rodio::Source;
pub use spectrum::Spectrum;
use spectrum::{Analyzer, Meter};
use std::io::Cursor;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU16, Ordering},
    },
    time::Duration,
};

const RATE: u32 = 44100;
const FILE: &str = "music.txt";
type Clip = &'static [u8];

macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/music/", $name, ".ogg")) as Clip
    };
}

// The first clip plays once. The second repeats, or ends in silence.
macro_rules! soundtrack {
    ($($theme:ident => $first:literal, $repeat:expr;)*) => {
        #[derive(Debug,Clone,Copy,PartialEq)]
        #[repr(u8)]
        pub enum Theme { $($theme,)* Silent }
        impl Theme {
            const ALL:&[Self]=&[$(Self::$theme,)* Self::Silent];
            fn clips(self)->(Clip,Option<Clip>){
                match self {
                    $(Self::$theme => (clip!($first),$repeat),)*
                    Self::Silent => (&[],None),
                }
            }
        }
    }
}
soundtrack! {
    Launcher => "vintage", Some(clip!("vintage"));
    Solitaire => "snowland", Some(clip!("snowland"));
    Garage => "garage", Some(clip!("garage"));
    Grid => "grid", None;
    Pocket => "pure", Some(clip!("pure"));
    FinalLap => "final", Some(clip!("pure_fast"));
    Best => "best", Some(clip!("best_loop"));
    Good => "good", Some(clip!("good_loop"));
    Bad => "bad", Some(clip!("bad_loop"));
    Nova => "sky", Some(clip!("pilots"));
    Heroes => "heroes", Some(clip!("heroes"));
    Stars => "stars", Some(clip!("stars"));
    Fear => "fear", Some(clip!("fear"));
    Lasers => "lasers", Some(clip!("lasers"));
    Epic => "epic", Some(clip!("epic"));
    Victory => "victory", None;
    Defeated => "defeated", None;
    Acorn => "creek", Some(clip!("creek"));
    Puddle => "flowerbed", Some(clip!("flowerbed"));
    Sunset => "hot", Some(clip!("hot"));
    SunsetFinal => "hot_fast", Some(clip!("hot_fast"));
    Prism => "techno", Some(clip!("techno"));
}

#[derive(Default)]
struct Player {
    started: bool,
    decoder: Option<OggStreamReader<Cursor<Clip>>>,
    repeat: Option<Clip>,
    samples: std::vec::IntoIter<i16>,
}
impl Player {
    fn start(theme: Theme) -> Self {
        let (first, repeat) = theme.clips();
        Self {
            started: true,
            decoder: OggStreamReader::new(Cursor::new(first)).ok(),
            repeat,
            ..Self::default()
        }
    }
    fn frame(&mut self) -> [f32; 2] {
        while self.samples.len() < 2 {
            let Some(decoder) = self.decoder.as_mut() else {
                return [0.; 2];
            };
            match decoder.read_dec_packet_itl() {
                Ok(Some(packet)) => self.samples = packet.into_iter(),
                Ok(None) => {
                    self.decoder = self
                        .repeat
                        .and_then(|bytes| OggStreamReader::new(Cursor::new(bytes)).ok())
                }
                Err(_) => self.decoder = None,
            }
        }
        std::array::from_fn(|_| self.samples.next().unwrap() as f32 / 32768.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Toggle,
    Lower,
    Raise,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    level: u8,
    muted: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            level: 60,
            muted: false,
        }
    }
}
impl Settings {
    pub fn load() -> Self {
        storage::load(FILE)
            .and_then(|s| Self::decode(&s))
            .unwrap_or_default()
    }
    fn decode(text: &str) -> Option<Self> {
        let (level, muted) = text.trim().split_once(' ')?;
        let level: u8 = level.parse().ok()?;
        (level <= 100 && level > 0 && level.is_multiple_of(10)).then_some(Self {
            level,
            muted: muted.parse().ok()?,
        })
    }
    pub fn save(self) {
        if let Err(e) = storage::save(FILE, &format!("{} {}", self.level, self.muted)) {
            eprintln!("Could not save music volume: {e}");
        }
    }
    pub fn adjust(&mut self, change: Change) {
        match change {
            Change::Toggle => self.muted = !self.muted,
            Change::Lower if self.level == 10 => self.muted = true,
            Change::Lower if !self.muted => self.level -= 10,
            Change::Lower => {}
            Change::Raise => {
                self.level = (self.volume() + 10).min(100);
                self.muted = false;
            }
        }
    }
    pub fn volume(self) -> u8 {
        if self.muted { 0 } else { self.level }
    }
    pub fn label(self) -> String {
        if self.muted {
            "Off".into()
        } else {
            format!("{}%", self.level)
        }
    }
}

#[derive(Default, Clone)]
pub struct Control {
    command: Arc<AtomicU16>,
    meter: Arc<Meter>,
}
impl Control {
    pub fn spectrum(&self) -> Spectrum {
        self.meter.read()
    }

    pub fn set(&self, theme: Theme, level: u8) {
        // Publish track and volume together without blocking the audio thread.
        self.command.store(
            u16::from_le_bytes([theme as u8, level.min(100)]),
            Ordering::Relaxed,
        );
    }
}
pub struct Stream {
    control: Control,
    analyzer: Analyzer,
    selected: Option<Theme>,
    players: [Player; Theme::ALL.len()],
    gains: [f32; Theme::ALL.len()],
    master: f32,
    right: Option<f32>,
}
impl Stream {
    pub fn new(control: Control) -> Self {
        Self {
            control,
            analyzer: Analyzer::new(),
            selected: None,
            players: std::array::from_fn(|_| Player::default()),
            gains: [0.; Theme::ALL.len()],
            master: 0.,
            right: None,
        }
    }
    fn frame(&mut self) -> [f32; 2] {
        let [selected, level] = self.control.command.load(Ordering::Relaxed).to_le_bytes();
        let theme = Theme::ALL[selected as usize];
        if self.selected != Some(theme) {
            let resume = self.selected == Some(Theme::Launcher) || theme == Theme::Launcher;
            let player = &mut self.players[selected as usize];
            if !resume || !player.started {
                *player = Player::start(theme);
            }
            self.selected = Some(theme);
            self.analyzer.clear(&self.control.meter);
        }
        let delta = 1. / (RATE as f32 * 0.08);
        let audible = self.master > 0.;
        self.master += (level as f32 / 100. - self.master).clamp(-delta, delta);
        if self.master == 0. {
            if audible {
                self.analyzer.clear(&self.control.meter);
            }
            return [0.; 2];
        }
        let mut mix = [0.; 2];
        let fade = 1. / (RATE as f32 * 0.38);
        for (i, gain) in self.gains.iter_mut().enumerate() {
            if i == selected as usize {
                *gain = (*gain + fade).min(1.);
            } else {
                *gain = (*gain - fade).max(0.);
            }
            if *gain > 0. {
                let [l, r] = self.players[i].frame();
                mix[0] += l * *gain;
                mix[1] += r * *gain;
            }
        }
        if matches!(
            theme,
            Theme::Prism
                | Theme::Nova
                | Theme::Heroes
                | Theme::Stars
                | Theme::Fear
                | Theme::Lasers
                | Theme::Epic
                | Theme::Victory
                | Theme::Defeated
        ) {
            // Measure the actual crossfade before master gain. Turning down
            // the volume should not make the kick detector miss quiet beats.
            self.analyzer
                .push((mix[0] + mix[1]) * 0.5, &self.control.meter);
        }
        mix.map(|v| (v * self.master).clamp(-0.52, 0.52))
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub fn preview_spectrum(theme: Theme, seconds: f32) -> Spectrum {
    let control = Control::default();
    control.set(theme, 60);
    let mut stream = Stream::new(control.clone());
    for _ in 0..(seconds * RATE as f32) as usize {
        stream.frame();
    }
    control.spectrum()
}

impl Iterator for Stream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        let [l, r] = self.frame();
        self.right = Some(r);
        Some(l)
    }
}
impl Source for Stream {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soundtrack_drives_lights_and_mute_clears_them() {
        for theme in [Theme::Heroes, Theme::Prism, Theme::Nova] {
            let control = Control::default();
            let mut stream = Stream::new(control.clone());
            control.set(theme, 60);
            let mut count = 0;
            for i in 0..RATE * 10 {
                stream.frame();
                if (i + 1) % spectrum::HOP as u32 == 0 && control.spectrum().beat == 1. {
                    count += 1;
                }
            }
            assert!((10..=43).contains(&count), "{theme:?}: {count} onsets");
            assert!(control.spectrum().bands.iter().any(|&b| b > 0.2));
            control.set(theme, 0);
            for _ in 0..RATE / 10 {
                stream.frame();
            }
            assert_eq!(control.spectrum().beat, 0.);
            assert_eq!(control.spectrum().bands, [0.; 12]);
        }
    }
    #[test]
    fn volume_limits_and_mute_restore() {
        let mut settings = Settings::decode("70 true\n").unwrap();
        assert_eq!(settings.volume(), 0);
        settings.adjust(Change::Toggle);
        assert_eq!(settings.volume(), 70);
        for _ in 0..12 {
            settings.adjust(Change::Raise);
        }
        assert_eq!(settings.volume(), 100);
        for _ in 0..12 {
            settings.adjust(Change::Lower);
        }
        assert_eq!(settings.volume(), 0);
        settings.adjust(Change::Toggle);
        assert_eq!(settings.volume(), 10);
        for invalid in ["0 false", "55 false", "110 false", "10", "bad data"] {
            assert!(Settings::decode(invalid).is_none());
        }
    }

    #[test]
    fn stereo_stream_crossfades_and_mutes() {
        let control = Control::default();
        let mut stream = Stream::new(control.clone());
        assert_eq!(stream.channels(), 2);
        assert_eq!(stream.sample_rate(), RATE);
        assert!(stream.by_ref().take(400).all(|x| x == 0.));
        control.set(Theme::Solitaire, 60);
        assert!(stream.by_ref().take(RATE as usize).any(|x| x.abs() > 0.005));
        control.set(Theme::Nova, 100);
        for _ in 0..RATE {
            stream.next().unwrap();
        }
        assert_eq!(stream.gains[Theme::Nova as usize], 1.);
        assert_eq!(stream.gains[Theme::Solitaire as usize], 0.);
        control.set(Theme::Nova, 0);
        for _ in 0..RATE / 4 {
            stream.next().unwrap();
        }
        assert!(stream.take(400).all(|x| x == 0.));
    }

    #[test]
    fn every_clip_is_stereo_vorbis_and_decodes() {
        for &theme in Theme::ALL {
            if theme == Theme::Silent {
                continue;
            }
            let (first, repeat) = theme.clips();
            for bytes in Some(first).into_iter().chain(repeat) {
                let mut reader = OggStreamReader::new(Cursor::new(bytes)).unwrap();
                assert_eq!(reader.ident_hdr.audio_channels, 2);
                assert_eq!(reader.ident_hdr.audio_sample_rate, RATE);
                assert!(reader.read_dec_packet_itl().unwrap().is_some());
            }
        }
    }

    #[test]
    #[ignore = "decodes the entire soundtrack"]
    fn check_full_soundtrack() {
        let mut count = 0;
        for &theme in Theme::ALL {
            let (first, repeat) = theme.clips();
            if first.is_empty() {
                continue;
            }
            for bytes in Some(first)
                .into_iter()
                .chain(repeat.filter(|&x| x != first))
            {
                let mut reader = OggStreamReader::new(Cursor::new(bytes)).unwrap();
                let mut samples = 0;
                let mut peak = 0;
                let mut last = 0;
                let mut start = None;
                while let Some(packet) = reader.read_dec_packet_itl().unwrap() {
                    if packet.is_empty() {
                        continue;
                    }
                    start.get_or_insert(packet[0]);
                    last = *packet.last().unwrap();
                    samples += packet.len();
                    peak = peak.max(packet.iter().map(|v| v.unsigned_abs()).max().unwrap());
                }
                assert!(
                    samples > 2 * RATE as usize && (1000..30000).contains(&peak),
                    "{theme:?} {samples} {peak}"
                );
                assert!(
                    start.unwrap().unsigned_abs() < 1000 && last.unsigned_abs() < 1000,
                    "{theme:?} edge {start:?} {last}"
                );
                count += 1;
            }
        }
        assert_eq!(count, 27);
    }

    #[test]
    fn jingle_leads_to_loop_or_silence() {
        let mut player = Player::start(Theme::Best);
        for _ in 0..RATE * 6 {
            player.frame();
        }
        assert!(player.decoder.is_some());
        let mut grid = Player::start(Theme::Grid);
        for _ in 0..RATE * 4 {
            grid.frame();
        }
        assert!(grid.decoder.is_none());
        assert_eq!(grid.frame(), [0.; 2]);
    }
}
