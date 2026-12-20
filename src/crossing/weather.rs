//! Each crossing repeats with a faster field after the first weather cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Rain,
    Sun,
    Wind,
    Cold,
    Snow,
    Ice,
    Storm,
}

use Weather::*;

impl Weather {
    pub const ALL: [Self; 7] = [Rain, Sun, Wind, Cold, Snow, Ice, Storm];

    pub fn at(stage: u32) -> Self {
        Self::ALL[(stage as usize - 1) % Self::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            Rain => "Spring Showers",
            Sun => "Summer Heat",
            Wind => "Autumn Gusts",
            Cold => "Cold Snap",
            Snow => "Snow Day",
            Ice => "Frozen Crossing",
            Storm => "Thunder Bay",
        }
    }

    pub fn pads(self) -> [f32; 3] {
        match self {
            Rain => [205., 600., 995.],
            Sun => [300., 660., 960.],
            Wind => [185., 545., 1010.],
            Cold => [240., 720., 1020.],
            Snow => [180., 480., 900.],
            Ice => [232., 600., 968.],
            Storm => [300., 600., 1020.],
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Rain => "The middle current surges. Avoid the crocodile’s jaws.",
            Sun => "Watch for pairs of speeding convertibles.",
            Wind => "Watch the leaves. Gusts push you in midair.",
            Cold => "Two trains pass in quick succession. Wait for green.",
            Snow => "Snow slows your next hop. Keep hopping to shake it off.",
            Ice => "Sideways hops slide further, even on logs.",
            Storm => "Leave the striped water before lightning strikes.",
        }
    }

    // Speeds, lengths, centre spacing and phase of three road and three river lanes.
    pub fn layout(self) -> [(f32, f32, f32, f32); 6] {
        match self {
            Rain => [
                (162., 91., 356., 102.),
                (-202., 128., 420., 255.),
                (237., 87., 369., 292.),
                (-84., 225., 363., 150.),
                (109., 190., 338., 45.),
                (-73., 232., 395., 252.),
            ],
            Sun => [
                (-196., 88., 385., 206.),
                (-247., 90., 324., 80.),
                (184., 105., 392., 55.),
                (92., 203., 342., 105.),
                (-77., 260., 421., 303.),
                (123., 182., 315., 70.),
            ],
            Wind => [
                (-176., 133., 439., 51.),
                (230., 84., 330., 277.),
                (146., 110., 389., 183.),
                (82., 237., 392., 235.),
                (125., 189., 314., 74.),
                (-95., 253., 403., 169.),
            ],
            Cold => [
                (174., 102., 362., 217.),
                (-155., 142., 446., 77.),
                (241., 83., 358., 46.),
                (-114., 222., 368., 64.),
                (71., 266., 417., 264.),
                (101., 197., 347., 160.),
            ],
            Snow => [
                (-134., 128., 405., 65.),
                (167., 109., 404., 105.),
                (-186., 116., 388., 265.),
                (79., 254., 411., 77.),
                (-99., 228., 359., 175.),
                (-63., 282., 448., 241.),
            ],
            Ice => [
                (156., 99., 369., 302.),
                (209., 89., 351., 175.),
                (-181., 114., 392., 57.),
                (-104., 248., 392., 303.),
                (-72., 213., 348., 229.),
                (115., 245., 391., 83.),
            ],
            Storm => [
                (-220., 91., 386., 208.),
                (160., 133., 411., 90.),
                (-199., 105., 353., 163.),
                (117., 222., 352., 158.),
                (-131., 251., 401., 41.),
                (88., 224., 375., 287.),
            ],
        }
    }
}
