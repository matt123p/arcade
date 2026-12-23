// Keep physical device identities through the garage and the race. Button bits
// use the browser's standard gamepad numbering on both platforms.
use super::*;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Pad {
    pub id: usize,
    pub buttons: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Devices {
    pub pads: [Option<Pad>; 4],
    pub touch: bool,
    pub stick: Vec2,
    pub keyboard: bool,
}
impl Default for Devices {
    fn default() -> Self {
        Self {
            pads: [None; 4],
            touch: false,
            stick: Vec2::ZERO,
            keyboard: true,
        }
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WEB: std::cell::Cell<Devices> = std::cell::Cell::new(Devices::default());
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn rally_devices(touch: bool, keyboard: bool, x: f32, y: f32, buttons: &[u32]) {
    // Holes in getGamepads() must not renumber a remaining controller.
    let mut connected = buttons
        .iter()
        .enumerate()
        .filter(|(_, b)| **b != u32::MAX)
        .map(|(id, &buttons)| Pad { id, buttons });
    WEB.set(Devices {
        touch,
        stick: Vec2::new(x, y),
        keyboard,
        pads: std::array::from_fn(|_| connected.next()),
    });
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Device {
    Touch,
    Wasd,
    Arrows,
    Pad(usize),
    Cpu,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Setup {
    Touch,
    Keys(usize), // Number of keyboard seats. Remaining humans use controllers.
}

impl Rally {
    #[cfg(target_arch = "wasm32")]
    pub fn web_devices(&mut self) -> bool {
        self.devices(WEB.get())
    }

    pub fn garage(&self) -> bool {
        self.stage == Stage::Garage
    }
    pub fn touch_driver(&self) -> bool {
        self.seats[0] == Device::Touch
    }

    pub(super) fn capacity(&self) -> usize {
        let pads = self.devices.pads.iter().flatten().count();
        (pads + if self.devices.keyboard { 2 } else { 0 }).clamp(1, 4)
    }
    pub(super) fn setups(&self) -> Vec<Setup> {
        let mut options = Vec::new();
        let pads = self.devices.pads.iter().flatten().count();

        for keys in 0..=self.players.min(if self.devices.keyboard { 2 } else { 0 }) {
            if self.players - keys <= pads {
                options.push(Setup::Keys(keys));
            }
        }
        if self.players == 1 && self.devices.touch {
            options.push(Setup::Touch);
        }
        options
    }

    pub(super) fn assign(&mut self, cycle: bool) {
        self.players = self.players.min(self.capacity());
        let options = self.setups();
        let index = if cycle {
            options
                .iter()
                .position(|&s| s == self.setup)
                .map_or(0, |i| (i + 1) % options.len())
        } else {
            0
        };
        self.setup = options[index];
        let mut pads = self.devices.pads.iter().flatten();
        self.seats = std::array::from_fn(|i| {
            if i >= self.players {
                return Device::Cpu;
            }
            match self.setup {
                Setup::Touch => Device::Touch,
                Setup::Keys(n) if i < n => {
                    if i == 0 {
                        Device::Wasd
                    } else {
                        Device::Arrows
                    }
                }
                _ => Device::Pad(pads.next().unwrap().id),
            }
        });
        self.ready = [false; 4];
        self.inputs = Default::default();
        self.keyboard_input = Default::default();
        self.hover = None;
        self.pressed = None;
        self.dirty = true;
    }

    pub(super) fn label(&self, i: usize) -> String {
        match self.seats[i] {
            Device::Cpu => "Computer".into(),
            Device::Touch => "Touch joystick".into(),
            Device::Wasd if self.players == 1 => "Keyboard · WASD / ↑←↓→".into(),
            Device::Wasd => "Keyboard · WASD".into(),
            Device::Arrows => "Keyboard · Arrows".into(),
            Device::Pad(id) => format!("Joystick {}", id + 1),
        }
    }

    fn drive_key(&mut self, device: Device, key: KeyCode, down: bool) {
        let Some(i) = self.seats.iter().position(|&d| d == device) else {
            return;
        };
        let wasd = matches!(key, KeyW | KeyA | KeyS | KeyD | Space);
        if self.garage() && down {
            let action = match key {
                KeyA | ArrowLeft => Action::Vehicle(i, NAMES.len() - 1),
                KeyD | ArrowRight => Action::Vehicle(i, 1),
                KeyW | ArrowUp | Space | Enter => Action::Ready(i),
                KeyS | ArrowDown => Action::Back(i),
                _ => return,
            };
            self.act(action);
        } else if self.driving() {
            // A tap can begin and end between frames, especially on touch.
            // Consume it on the next physics step even if the key is already up.
            if matches!(key, Space | Enter) {
                self.inputs[i].jump |= down;
                return;
            }
            let part = usize::from(!wasd);
            let input = if device == Device::Touch {
                &mut self.inputs[i]
            } else {
                &mut self.keyboard_input[part]
            };
            match key {
                KeyW | ArrowUp => input.gas = down,
                KeyA | ArrowLeft => input.left = down,
                KeyS | ArrowDown => input.brake = down,
                KeyD | ArrowRight => input.right = down,
                _ => return,
            }
            if device != Device::Touch {
                let jump = self.inputs[i].jump;
                let [a, b] = self.keyboard_input;
                self.inputs[i] = if self.players == 1 {
                    Input {
                        gas: a.gas || b.gas,
                        brake: a.brake || b.brake,
                        left: a.left || b.left,
                        right: a.right || b.right,
                        ..Default::default()
                    }
                } else {
                    self.keyboard_input[part]
                };
                self.inputs[i].jump = jump;
            }
        }
    }
    pub(super) fn keyboard(&mut self, key: KeyCode, down: bool) {
        let device = match key {
            KeyW | KeyA | KeyS | KeyD | Space => Device::Wasd,
            ArrowUp | ArrowDown | ArrowLeft | ArrowRight | Enter | NumpadEnter => {
                if self.players == 1 {
                    Device::Wasd
                } else {
                    Device::Arrows
                }
            }
            _ => return,
        };
        self.drive_key(device, if key == NumpadEnter { Enter } else { key }, down);
    }

    #[cfg(target_arch = "wasm32")]
    pub fn touch_key(&mut self, key: KeyCode, down: bool) {
        self.drive_key(Device::Touch, key, down);
    }

    pub(super) fn missing_pad(&self) -> Option<usize> {
        self.seats.iter().find_map(|seat| match seat {
            Device::Pad(id) if !self.devices.pads.iter().flatten().any(|pad| pad.id == *id) => {
                Some(*id)
            }
            _ => None,
        })
    }

    pub(crate) fn devices(&mut self, next: Devices) -> bool {
        let old = std::mem::replace(&mut self.devices, next);
        let changed = old.touch != next.touch
            || old.keyboard != next.keyboard
            || old.pads.map(|p| p.map(|p| p.id)) != next.pads.map(|p| p.map(|p| p.id));
        if changed || self.garage() && self.players > self.capacity() {
            self.dirty = true;
            if self.garage() {
                self.assign(false);
            } else if self.driving() && self.missing_pad().is_some() {
                // Keep the grid intact until the original controller returns.
                return self.act(Action::Pause);
            }
        }
        if !self.garage() && !self.driving() && !self.paused() {
            return false;
        }
        if self.driving() && self.touch_driver() {
            self.inputs[0].direction =
                (next.stick.length_squared() >= 0.32_f32.powi(2)).then_some(next.stick);
        }
        for pad in next.pads.into_iter().flatten() {
            let previous = old
                .pads
                .iter()
                .flatten()
                .find(|p| p.id == pad.id)
                .map_or(pad.buttons, |p| p.buttons);
            let held = |n: u32| pad.buttons & (1u32 << n) != 0;
            let pressed = |n: u32| (pad.buttons & !previous) & (1u32 << n) != 0;
            let owner = self.seats.iter().position(|s| *s == Device::Pad(pad.id));
            if self.paused() {
                if owner.is_some() && (pressed(9) || pressed(0) || pressed(1)) {
                    return self.act(Action::Pause);
                }
                continue;
            }
            if self.driving() {
                if let Some(i) = owner {
                    if pressed(9) {
                        return self.act(Action::Pause);
                    }
                    self.inputs[i] = Input {
                        jump: held(2) || held(3),
                        left: held(14),
                        right: held(15),
                        gas: held(0) || held(7) || held(12),
                        brake: held(1) || held(6) || held(13),
                        ..Default::default()
                    };
                }
                continue;
            }
            let action = if (pressed(12) || pressed(13)) && !held(14) && !held(15) {
                let max = self.capacity();
                Action::Count((self.players - 1 + if pressed(12) { 1 } else { max - 1 }) % max + 1)
            } else if pressed(3) {
                Action::Devices
            } else if pressed(4) || pressed(5) {
                Action::Track(if pressed(4) { TRACKS.len() - 1 } else { 1 })
            } else if let Some(i) = owner {
                if pressed(1) || pressed(6) {
                    if !self.ready[i] && pressed(1) {
                        return self.act(Action::Home);
                    }
                    Action::Back(i)
                } else if pressed(0) || pressed(7) || pressed(9) {
                    Action::Ready(i)
                } else if pressed(14) || pressed(15) {
                    Action::Vehicle(i, if pressed(14) { NAMES.len() - 1 } else { 1 })
                } else {
                    continue;
                }
            } else {
                continue;
            };
            self.act(action);
            if !self.garage() {
                break;
            }
        }
        false
    }
}
