// Native controllers use the same actions as web/controls.js.
use crate::{Arcade, Key, KeyCode};
use gilrs::{Axis, Button, Gilrs};
use glam::{Vec2, vec2};
use winit::keyboard::{NamedKey, NativeKey};

// Solitaire uses logical keys so its commands follow the keyboard layout.
fn logical_key(code: KeyCode) -> Key {
    match code {
        KeyCode::Space => Key::Named(NamedKey::Space),
        KeyCode::Enter => Key::Named(NamedKey::Enter),
        KeyCode::Escape => Key::Named(NamedKey::Escape),
        KeyCode::KeyZ => Key::Character("z".into()),
        KeyCode::KeyL => Key::Character("l".into()),
        _ => Key::Unidentified(NativeKey::Unidentified),
    }
}

#[derive(Default, PartialEq, Debug)]
struct Input {
    keys: Vec<KeyCode>,
    motion: Vec2,
    click: bool,
}

fn bindings(mode: &str, stick: Vec2, pressed: impl Fn(Button) -> bool) -> Input {
    use Button::*;
    use KeyCode::*;
    let mut input = Input::default();
    if stick.length() > 0.32 {
        if mode == "cards" {
            input.motion = stick;
        } else {
            let threshold = if matches!(
                mode,
                "launcher"
                    | "about"
                    | "scores"
                    | "reef"
                    | "coil"
                    | "crossing"
                    | "paused"
                    | "board-paused"
            ) {
                1.
            } else {
                0.45
            };
            if stick.x.abs() >= stick.y.abs() * threshold {
                input
                    .keys
                    .push(if stick.x < 0. { ArrowLeft } else { ArrowRight });
            }
            if stick.y.abs() > stick.x.abs() * threshold {
                input
                    .keys
                    .push(if stick.y < 0. { ArrowUp } else { ArrowDown });
            }
        }
    }
    let (main, secondary) = match mode {
        "launcher" => (Enter, Some(ContextMenu)),
        "about" => (ArrowRight, Some(Tab)),
        "paused" | "resume" | "board-paused" | "scores" => (Enter, None),
        "cards" => (Space, Some(Space)),
        "volt" => (Space, Some(KeyZ)),
        "reef" => (Space, Some(KeyF)),
        _ => (Space, None),
    };
    if pressed(South) || pressed(RightTrigger) || pressed(RightTrigger2) {
        if mode == "cards" {
            input.click = true;
        } else if !input.keys.contains(&main) {
            input.keys.push(main);
        }
    }
    if let Some(key) = secondary
        && (pressed(West) || pressed(LeftTrigger) || pressed(LeftTrigger2))
        && !input.keys.contains(&key)
    {
        input.keys.push(key);
    }
    if pressed(North) {
        match mode {
            "volt" => input.keys.push(KeyC),
            "cards" => input.keys.push(KeyZ),
            _ => {}
        }
    }
    if pressed(Button::Select)
        && matches!(
            mode,
            "shooter" | "climb" | "crossing" | "prism" | "volt" | "flight" | "coil" | "cards"
        )
    {
        input.keys.push(KeyL);
    }
    if pressed(East) || pressed(Start) {
        let key = if !pressed(East) && matches!(mode, "paused" | "board-paused") {
            KeyP
        } else if !pressed(East) && matches!(mode, "launcher" | "resume" | "race") {
            Enter
        } else {
            Escape
        };
        if !input.keys.contains(&key) {
            input.keys.push(key);
        }
    }
    input
}

pub struct Controller {
    devices: Option<Gilrs>,
    mode: &'static str,
    held: Input,
    wait_for_release: bool,
    pub connected: bool,
    pub cursor: bool,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            devices: Gilrs::new().ok(),
            mode: "",
            held: Input::default(),
            wait_for_release: false,
            connected: false,
            cursor: false,
        }
    }

    fn rally_devices(&self) -> crate::racing::Devices {
        use Button::*;
        let mut result = crate::racing::Devices::default();
        let Some(devices) = &self.devices else {
            return result;
        };
        for (slot, (id, pad)) in result.pads.iter_mut().zip(devices.gamepads()) {
            let mut buttons = 0;
            for (i, b) in [
                South,
                East,
                West,
                North,
                LeftTrigger,
                RightTrigger,
                LeftTrigger2,
                RightTrigger2,
                Button::Select,
                Start,
                LeftThumb,
                RightThumb,
                DPadUp,
                DPadDown,
                DPadLeft,
                DPadRight,
            ]
            .into_iter()
            .enumerate()
            {
                if pad.is_pressed(b) {
                    buttons |= 1 << i;
                }
            }
            if buttons == 0
                && pad.button_code(South).is_none()
                && pad.state().buttons().any(|(_, b)| b.is_pressed())
            {
                buttons = 1;
            }
            let x = pad.value(Axis::LeftStickX);
            let y = pad.value(Axis::LeftStickY);
            *slot = Some(crate::racing::Pad {
                id: id.into(),
                stick: vec2(x, -y),
                buttons,
            });
        }
        result
    }

    fn read(&mut self, mode: &'static str, focus: bool) -> Input {
        if !focus || (mode != self.mode && !self.mode.is_empty()) {
            self.wait_for_release = true;
            self.cursor = false;
        }
        self.mode = mode;
        let Some(devices) = &mut self.devices else {
            return Input::default();
        };
        while devices.next_event().is_some() {}
        devices.inc();
        if matches!(mode, "garage" | "driving" | "resume") {
            self.connected = devices.gamepads().next().is_some();
            return Input::default();
        }
        self.connected = false;
        for (_, pad) in devices.gamepads() {
            self.connected = true;
            let pressed = |b| pad.is_pressed(b);
            let mut stick = vec2(pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
            use Button::*;
            if pressed(DPadLeft) || pressed(DPadRight) {
                stick.x = if pressed(DPadRight) { 1. } else { -1. };
            }
            if pressed(DPadUp) || pressed(DPadDown) {
                stick.y = if pressed(DPadDown) { 1. } else { -1. };
            }
            if stick.length() <= 0.32 && !pad.state().buttons().any(|(_, b)| b.is_pressed()) {
                continue;
            }
            if self.wait_for_release {
                return Input::default();
            }
            // Unmapped joystick triggers may only have a raw button code.
            return bindings(mode, stick, |b| {
                pressed(b)
                    || (b == South
                        && pad.button_code(South).is_none()
                        && pad.state().buttons().any(|(_, b)| b.is_pressed()))
            });
        }
        self.wait_for_release = !focus;
        if !self.connected {
            self.cursor = false;
        }
        Input::default()
    }
}

impl Arcade {
    pub fn poll_controller(&mut self, dt: f32) {
        let mode = self.layout();
        let next = self.controller.read(mode, self.focus);
        if matches!(mode, "garage" | "driving" | "resume")
            && self.focus
            && self.rally.devices(self.controller.rally_devices())
        {
            self.switch(crate::Screen::Launcher);
        }
        let old = std::mem::take(&mut self.controller.held);
        if next.motion != Vec2::ZERO || next.click {
            if !self.controller.cursor && !self.mouse.cmpge(Vec2::ZERO).all() {
                self.pointer(vec2(600., 400.));
            }
            self.controller.cursor = true;
            let p = (self.mouse + next.motion * 780. * dt.min(0.05))
                .clamp(Vec2::ZERO, vec2(1200., 800.));
            self.pointer(p);
            self.window.request_redraw();
        }
        if next.click != old.click && mode == "cards" {
            self.mouse(next.click, false);
        }
        for (from, to, down) in [(&old, &next, false), (&next, &old, true)] {
            for &code in &to.keys {
                if !from.keys.contains(&code) {
                    self.key(code, logical_key(code), down);
                    if self.layout() != mode {
                        break;
                    }
                }
            }
        }
        self.controller.held = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Button::*;
    use KeyCode::*;

    #[test]
    fn controller_actions_follow_the_game_and_pause_menu() {
        let action = |mode, button| bindings(mode, Vec2::ZERO, |b| b == button).keys;
        assert_eq!(action("launcher", South), [Enter]);
        assert_eq!(action("launcher", West), [ContextMenu]);
        assert_eq!(
            logical_key(action("cards", West)[0]),
            Key::Named(NamedKey::Space)
        );
        assert_eq!(
            logical_key(action("cards", Start)[0]),
            Key::Named(NamedKey::Escape)
        );
        assert_eq!(action("board-paused", Start), [KeyP]);
        for mode in ["paused", "board-paused"] {
            assert_eq!(action(mode, South), [Enter]);
            assert_eq!(bindings(mode, vec2(0.7, 0.8), |_| false).keys, [ArrowDown]);
        }
        assert_eq!(action("volt", South), [Space]);
        assert_eq!(action("volt", West), [KeyZ]);
        assert_eq!(action("volt", North), [KeyC]);
        assert_eq!(action("volt", Start), [Escape]);
        assert_eq!(action("paused", Start), [KeyP]);
        assert_eq!(action("reef", West), [KeyF]);
    }

    #[test]
    fn stick_can_steer_diagonally_navigate_menus_or_drag_cards() {
        let stick = vec2(0.9, -0.7);
        assert_eq!(
            bindings("volt", stick, |_| false).keys,
            [ArrowRight, ArrowUp]
        );
        assert_eq!(bindings("launcher", stick, |_| false).keys, [ArrowRight]);
        assert_eq!(bindings("volt", stick * 0.1, |_| false), Input::default());
        let cards = bindings("cards", stick, |b| b == South);
        assert!(cards.click && cards.keys.is_empty());
        assert_eq!(cards.motion, stick);
    }
}
