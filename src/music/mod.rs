//! Each cue keeps a streaming Vorbis decoder. Only audible cues decode packets.
//! Game switches preserve playheads, while wave changes start fresh.
use crate::storage;
use lewton::inside_ogg::OggStreamReader;
use rodio::Source;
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
    ($($theme:ident => $first:literal, $repeat:expr, $title:literal, $artist:literal;)*) => {
        #[derive(Debug,Clone,Copy,PartialEq)]
        #[repr(u8)]
        pub enum Theme { $($theme,)* Silent }
        impl Theme {
            const ALL:&[Self]=&[$(Self::$theme,)* Self::Silent];
            pub fn title(self) -> &'static str {
                match self { $(Self::$theme => $title,)* Self::Silent => "No music" }
            }
            pub fn artist(self) -> &'static str {
                match self { $(Self::$theme => $artist,)* Self::Silent => "" }
            }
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
    Launcher => "vintage_intro", Some(clip!("vintage")), "Vintage Menu", "iamoneabe";
    Solitaire => "snowland", Some(clip!("snowland")), "Snowland Town", "Matthew Pablo";
    Garage => "garage", Some(clip!("garage")), "Racing Game Menu", "MintoDog";
    Raceway => "pure", Some(clip!("pure")), "Pure Raceway", "MintoDog";
    Nova => "sky", Some(clip!("pilots")), "SkyFire / Brave Pilots", "Oblidivm";
    Heroes => "heroes", Some(clip!("heroes")), "Space Heroes", "Oblidivm";
    Stars => "stars", Some(clip!("stars")), "Battle in the Stars", "Oblidivm";
    Fear => "fear", Some(clip!("fear")), "Without Fear", "Oblidivm";
    Lasers => "lasers", Some(clip!("lasers")), "Rain of Lasers", "Oblidivm";
    Epic => "epic", Some(clip!("epic")), "Epic End", "Oblidivm";
    Victory => "victory", None, "Victory Tune", "Oblidivm";
    Defeated => "defeated", None, "Defeated", "Oblidivm";
    Acorn => "creek", Some(clip!("creek")), "Pleasant Creek", "Matthew Pablo";
    Puddle => "flowerbed", Some(clip!("flowerbed")), "Flowerbed Fields", "Zane Little Music";
    Roadway => "hot", Some(clip!("hot")), "Hot Roadway", "MintoDog";
    RoadwayClimax => "hot_fast", Some(clip!("hot_fast")), "Hot Roadway · Climax", "MintoDog";
    Techno => "techno", Some(clip!("techno")), "Techno DRIVE!!!", "Centurion_of_war";
    Prism => "darkness_road", Some(clip!("darkness_road")), "Darkness Road", "MintoDog";
    PrismClimax => "darkness_road_fast", Some(clip!("darkness_road_fast")), "Darkness Road · Climax", "MintoDog";
    Bossa => "bossa", Some(clip!("bossa")), "Bossa Antigua", "Kevin MacLeod";
    NeonUnderworld => "neon_underworld_intro", Some(clip!("neon_underworld")), "Neon Underworld", "Punch Deck";
    Adrift => "adrift_intro", Some(clip!("adrift")), "Adrift Among Infinite Stars", "Scott Buckley";
    Hitman => "hitman_intro", Some(clip!("hitman")), "Hitman", "Kevin MacLeod";
    ColdFunk => "cold_funk_intro", Some(clip!("cold_funk")), "Cold Funk", "Kevin MacLeod";
}

/// Games without a title screen get one short credit per app session.
#[derive(Default, Clone, Copy)]
pub enum IntroCredit {
    #[default]
    Unseen,
    Showing(f32),
    Done,
}

impl IntroCredit {
    pub fn enter(&mut self) {
        *self = if matches!(self, Self::Unseen) {
            Self::Showing(5.)
        } else {
            Self::Done
        };
    }

    pub fn visible(self) -> bool {
        matches!(self, Self::Showing(_))
    }

    /// Returns true when a cached footer needs repainting.
    pub fn tick(&mut self, dt: f32) -> bool {
        if let Self::Showing(left) = self {
            *left -= dt;
            if *left <= 0. {
                *self = Self::Done;
                return true;
            }
        }
        false
    }
}

#[derive(Default)]
struct Player {
    theme: Option<Theme>,
    position: u64,
    fade_in: u32,
    decoder: Option<OggStreamReader<Cursor<Clip>>>,
    repeat: Option<Clip>,
    samples: std::vec::IntoIter<i16>,
}
impl Player {
    fn start(theme: Theme) -> Self {
        let (first, repeat) = theme.clips();
        Self {
            theme: Some(theme),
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
                    self.position = 0;
                    self.decoder = self
                        .repeat
                        .and_then(|bytes| OggStreamReader::new(Cursor::new(bytes)).ok())
                }
                Err(_) => self.decoder = None,
            }
        }
        self.position += 1;
        std::array::from_fn(|_| self.samples.next().unwrap() as f32 / 32768.)
    }

    // Seek just before a bar. Vorbis reports the first reliable sample number
    // at the end of the first page after a seek. Keep the rest of the packet.
    fn seek_frame(&mut self, frame: u64) -> Option<()> {
        let decoder = self.decoder.as_mut()?;
        decoder.seek_absgp_pg(frame.saturating_sub(8192)).ok()?;
        let mut end = 0;
        loop {
            let packet = decoder.read_dec_packet_itl().ok()??;
            // Around short Vorbis blocks the page position can lag the decoded
            // output by 448 frames. Never count those frames twice.
            end += packet.len() as u64 / 2;
            end = end.max(decoder.get_last_absgp().unwrap_or(0));
            if end >= frame {
                let keep = (end - frame) as usize * 2;
                let skip = packet.len().checked_sub(keep)?;
                self.samples = packet.into_iter();
                self.samples.by_ref().take(skip).for_each(drop);
                self.position = frame;
                return Some(());
            }
        }
    }

    // Both arrangements have 88 bars. Change on the downbeat at the same
    // musical position instead of crossfading two different drum tempos.
    fn prism_frame(&mut self, requested: Theme) -> [f32; 2] {
        const FADE_OUT: u64 = 441;
        const FADE_IN: u32 = 88;
        let current = self.theme.unwrap();
        let mut gain = 1.;
        if requested != current {
            let bar = prism_bar(current);
            let offset = self.position % bar;
            if offset == 0 {
                let next = (self.position / bar) % 88;
                let mut player = Self::start(requested);
                if next == 0 || player.seek_frame(next * prism_bar(requested)).is_some() {
                    player.fade_in = FADE_IN;
                    *self = player;
                }
            } else if bar - offset < FADE_OUT {
                gain = (bar - offset) as f32 / FADE_OUT as f32;
            }
        }
        if self.fade_in > 0 {
            self.fade_in -= 1;
            gain *= 1. - self.fade_in as f32 / FADE_IN as f32;
        }
        self.frame().map(|v| v * gain)
    }
}

fn prism_bar(theme: Theme) -> u64 {
    let bpm = if theme == Theme::PrismClimax {
        135
    } else {
        120
    };
    RATE as u64 * 240 / bpm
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
    selection: Arc<AtomicU16>,
    direction: Arc<AtomicU16>,
    envelope: Arc<AtomicU16>,
}
impl Control {
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub fn stereo(&self) {
        self.direction.store(0, Ordering::Relaxed);
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub fn spatialize(&self, right: glam::Vec3) -> f32 {
        // Pan a pair of world-fixed speakers plus two rear reflections.
        let pack = |x: f32| (128. + x * 126.) as u8;
        self.direction.store(
            u16::from_le_bytes([pack(right.x), pack(right.z)]),
            Ordering::Relaxed,
        );
        self.envelope.load(Ordering::Relaxed) as f32 / 65535.
    }
    pub fn selection(&self) -> (Theme, u8) {
        let [selected, level] = self.selection.load(Ordering::Relaxed).to_le_bytes();
        (Theme::ALL[selected as usize], level)
    }
    pub fn set(&self, theme: Theme, level: u8) {
        // Publish track and volume together without blocking the audio thread.
        self.selection.store(
            u16::from_le_bytes([theme as u8, level.min(100)]),
            Ordering::Relaxed,
        );
    }
}
pub struct Stream {
    control: Control,
    selected: Option<Theme>,
    players: [Player; Theme::ALL.len()],
    gains: [f32; Theme::ALL.len()],
    master: f32,
    right: Option<f32>,
    reflections: Vec<[f32; 2]>,
    cursor: usize,
    energy: f32,
    axis: [f32; 2],
}
impl Stream {
    pub fn new(control: Control) -> Self {
        Self {
            control,
            selected: None,
            players: std::array::from_fn(|_| Player::default()),
            gains: [0.; Theme::ALL.len()],
            master: 0.,
            right: None,
            reflections: vec![[0.; 2]; RATE as usize * 30 / 1000],
            cursor: 0,
            energy: 0.,
            axis: [1., 0.],
        }
    }
    fn frame(&mut self) -> [f32; 2] {
        let (requested, level) = self.control.selection();
        // Prism's two versions share one playhead and mixer gain.
        let theme = if requested == Theme::PrismClimax {
            Theme::Prism
        } else {
            requested
        };
        let selected = theme as usize;
        if self.selected != Some(theme) {
            // A silent cut between screens must not bring the old track
            // back when the master volume rises on the new screen.
            if self.master == 0. {
                self.gains.fill(0.);
            }
            let resume = self.selected == Some(Theme::Launcher) || theme == Theme::Launcher;
            let player = &mut self.players[selected];
            if !resume || player.theme.is_none() {
                *player = Player::start(requested);
            }
            self.selected = Some(theme);
        }
        let delta = 1. / (RATE as f32 * 0.08);
        self.master += (level as f32 / 100. - self.master).clamp(-delta, delta);
        if self.master == 0. {
            if self.energy > 0. {
                self.energy = 0.;
                self.reflections.fill([0.; 2]);
                self.control.envelope.store(0, Ordering::Relaxed);
            }
            return [0.; 2];
        }
        let mut mix = [0.; 2];
        let fade = 1. / (RATE as f32 * 0.38);
        for (i, gain) in self.gains.iter_mut().enumerate() {
            if i == selected {
                *gain = (*gain + fade).min(1.);
            } else {
                *gain = (*gain - fade).max(0.);
            }
            if *gain > 0. {
                let player = &mut self.players[i];
                let [l, r] = if i == Theme::Prism as usize && i == selected {
                    player.prism_frame(requested)
                } else {
                    player.frame()
                };
                mix[0] += l * *gain;
                mix[1] += r * *gain;
            }
        }
        let direction = self.control.direction.load(Ordering::Relaxed);
        if direction != 0 {
            let [x, z] = direction.to_le_bytes().map(|v| (v as f32 - 128.) / 126.);
            for (a, b) in self.axis.iter_mut().zip([x, z]) {
                *a += (b - *a) * 0.004;
            }
            let [x, z] = self.axis;
            let delay = self.reflections.as_mut_slice();
            let [l, r] = mix;
            let [back_l, back_r] = delay[self.cursor];
            delay[self.cursor] = mix;
            self.cursor = (self.cursor + 1) % delay.len();
            let mid = 0.41 * (l + r) + 0.09 * (back_l + back_r);
            let side = 0.34 * x * (r - l) - 0.23 * z * (r + l)
                + 0.09 * (x * (back_r - back_l) + z * (back_r + back_l));
            mix = [mid - side, mid + side];
            self.energy += 0.002 * ((l.abs() + r.abs()) * self.master - self.energy);
            if self.cursor.is_multiple_of(128) {
                self.control
                    .envelope
                    .store((self.energy * 130000.) as u16, Ordering::Relaxed);
            }
        }
        mix.map(|v| (v * self.master).clamp(-0.52, 0.52))
    }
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
    fn credit_expires_and_never_restarts_on_reentry() {
        for duration in [1., 5.] {
            let mut credit = IntroCredit::default();
            credit.enter();
            assert!(credit.visible());
            assert_eq!(credit.tick(duration), duration >= 5.);
            credit.enter();
            assert!(!credit.visible());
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
    fn prism_switches_both_ways_on_the_matching_downbeat() {
        let mut player = Player::start(Theme::Prism);
        for (bar, target) in [
            (1, Theme::PrismClimax),
            (32, Theme::Prism),
            (87, Theme::PrismClimax),
            (88, Theme::Prism),
        ] {
            let current = player.theme.unwrap();
            let end = bar * prism_bar(current);
            player.seek_frame(end - 2).unwrap();
            for _ in 0..2 {
                player.prism_frame(target);
                assert_eq!(player.theme, Some(current));
            }
            player.prism_frame(target);
            assert_eq!(player.theme, Some(target));
            assert_eq!(player.position, (bar % 88) * prism_bar(target) + 1);
            assert!((0..4096).any(|_| player.prism_frame(target)[0].abs() > 0.01));
        }
    }

    #[test]
    fn prism_uses_one_mixer_channel_across_tempo_changes() {
        let control = Control::default();
        let mut stream = Stream::new(control.clone());
        let slot = Theme::Prism as usize;
        control.set(Theme::Prism, 60);
        stream.frame();
        control.set(Theme::PrismClimax, 60);
        for _ in 1..prism_bar(Theme::Prism) {
            stream.frame();
        }
        assert_eq!(stream.players[slot].theme, Some(Theme::Prism));
        stream.frame();
        assert_eq!(stream.players[slot].theme, Some(Theme::PrismClimax));
        assert_eq!(
            stream.players[slot].position,
            prism_bar(Theme::PrismClimax) + 1
        );
        assert_eq!(stream.gains[slot], 1.);
        assert_eq!(stream.gains[Theme::PrismClimax as usize], 0.);
    }

    #[test]
    fn prism_seeks_match_uninterrupted_playback_at_every_bar() {
        for theme in [Theme::Prism, Theme::PrismClimax] {
            let mut continuous = Player::start(theme);
            let mut seek = Player::start(theme);
            for bar in 1..88 {
                let frame = bar * prism_bar(theme);
                for _ in continuous.position..frame {
                    continuous.frame();
                }
                seek.seek_frame(frame).unwrap();
                for _ in 0..16 {
                    assert_eq!(seek.frame(), continuous.frame(), "{theme:?} bar {bar}");
                }
            }
        }
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[test]
    fn vr_music_tracks_head_turns_and_clears_on_mute() {
        let control = Control::default();
        let mut stream = Stream::new(control.clone());
        control.set(Theme::Nova, 100);
        for (direction, louder) in [(glam::Vec3::Z, 0), (-glam::Vec3::Z, 1)] {
            control.spatialize(direction);
            for _ in 0..RATE / 2 {
                stream.frame();
            }
            let mut power = [0., 0.];
            for _ in 0..RATE / 4 {
                let frame = stream.frame();
                for i in 0..2 {
                    power[i] += frame[i] * frame[i];
                }
            }
            assert!(power[louder] > power[1 - louder]);
            assert!(control.spatialize(direction) > 0.);
        }
        control.set(Theme::Nova, 0);
        for _ in 0..RATE / 4 {
            stream.frame();
        }
        assert_eq!(stream.frame(), [0., 0.]);
        assert_eq!(control.spatialize(glam::Vec3::X), 0.);
        control.stereo();
        assert_eq!(control.direction.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn new_screen_does_not_restore_the_faded_track() {
        let control = Control::default();
        let mut stream = Stream::new(control.clone());
        for (theme, volume, frames) in [
            (Theme::Launcher, 70, RATE / 2),
            (Theme::Launcher, 0, RATE / 8),
            (Theme::Nova, 70, RATE / 8),
        ] {
            control.set(theme, volume);
            for _ in 0..frames {
                stream.frame();
            }
        }
        assert_eq!(stream.gains[Theme::Launcher as usize], 0.);
        assert!(stream.gains[Theme::Nova as usize] > 0.);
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
                // These edits crossfade into the opening phrase in the repeat's
                // tail. Check decoded frame counts to catch padding at either seam.
                let frames = match theme {
                    Theme::Prism | Theme::PrismClimax => {
                        let frames = 88 * prism_bar(theme) as usize;
                        Some((frames, frames))
                    }
                    Theme::NeonUnderworld => Some((2_227_770, 8_912_842)),
                    Theme::ColdFunk => Some((749_235, 11_340_000)),
                    Theme::Hitman => Some((2_651_342, 5_159_910)),
                    Theme::Adrift => Some((3_287_209, 12_000_826)),
                    Theme::Launcher => Some((2_115_723, 9_878_400)),
                    _ => None,
                };
                if let Some((intro, loop_len)) = frames {
                    assert_eq!(
                        samples,
                        2 * if bytes == first { intro } else { loop_len },
                        "{theme:?}"
                    );
                }
                count += 1;
            }
        }
        assert_eq!(count, 30);
    }

    #[test]
    fn neon_underworld_repeats_the_full_volume_section() {
        let (intro, repeat) = Theme::NeonUnderworld.clips();
        let repeat = repeat.unwrap();
        // Compare the first four seconds of the two clips, using the game decoder.
        let energy = |clip: Clip| {
            let mut reader = OggStreamReader::new(Cursor::new(clip)).unwrap();
            let mut remaining = 4 * RATE as usize * 2;
            let mut sum = 0.;
            while remaining > 0 {
                let packet = reader.read_dec_packet_itl().unwrap().unwrap();
                let n = remaining.min(packet.len());
                sum += packet[..n]
                    .iter()
                    .map(|&s| f64::from(s).powi(2))
                    .sum::<f64>();
                remaining -= n;
            }
            sum
        };
        assert!(energy(repeat) > 4. * energy(intro));
    }
}
