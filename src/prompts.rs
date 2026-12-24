//! Match the hints to the devices that can actually control this build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Prompts {
    #[default]
    Keyboard,
    Gamepad,
    Touch,
}

impl Prompts {
    pub fn detect(gamepad: bool, mobile_touch: bool) -> Self {
        if gamepad {
            Self::Gamepad
        } else if mobile_touch {
            Self::Touch
        } else {
            Self::Keyboard
        }
    }

    pub fn choose<'a>(self, keyboard: &'a str, gamepad: &'a str, touch: &'a str) -> &'a str {
        match self {
            Self::Keyboard => keyboard,
            Self::Gamepad => gamepad,
            Self::Touch => touch,
        }
    }

    pub fn action(self, name: &str) -> String {
        match self {
            Self::Keyboard => format!("{name}   ·   Space"),
            Self::Gamepad => format!("{name}   ·   A"),
            Self::Touch => name.into(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    pub static WEB: std::cell::Cell<Prompts> = const { std::cell::Cell::new(Prompts::Keyboard) };
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn set_input_devices(gamepad: bool, mobile_touch: bool) {
    WEB.set(Prompts::detect(gamepad, mobile_touch));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_pad_takes_precedence_over_touch() {
        assert_eq!(Prompts::detect(true, true).action("Start"), "Start   ·   A");
        assert_eq!(Prompts::detect(true, false), Prompts::Gamepad);
        assert_eq!(Prompts::detect(false, true).action("Start"), "Start");
        assert_eq!(
            Prompts::detect(false, false).action("Start"),
            "Start   ·   Space"
        );
    }
}
