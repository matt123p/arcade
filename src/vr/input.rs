//! OpenXR actions are synchronized once per predicted frame. No device names
//! or vendor SDKs are needed at runtime.
use super::layout::Layout;
use super::{Seat, position, rotation};
use glam::{Vec2, Vec3, vec2};
use openxr as xr;

#[derive(Default, Clone, Copy)]
pub(crate) struct Hands {
    pub stick: Vec2,
    pub teleport: bool,
    pub destination: Option<Vec2>,
    pub pointer: Option<Vec2>,
    pub over_control: bool,
    pub trigger: bool,
    pub primary: bool,
    pub secondary: bool,
    pub extra: bool,
    pub back: bool,
    pub scores: bool,
    pub recenter: bool,
}

impl Hands {
    pub fn active(self) -> bool {
        self.stick.length() > crate::controller::STICK_DEAD_ZONE
            || self.teleport
            || self.trigger
            || self.primary
            || self.secondary
            || self.extra
            || self.back
            || self.scores
    }
}

#[derive(Default)]
struct MenuAim {
    left: bool,
    held: bool,
}

impl MenuAim {
    // Keep the pointing hand stable through the release frame, even when
    // both rays cross the launcher or a controller leaves the board.
    fn select(
        &mut self,
        right: Option<Vec2>,
        left: Option<Vec2>,
        rt: bool,
        lt: bool,
    ) -> (Option<Vec2>, bool) {
        if !self.held {
            if rt != lt {
                self.left = lt;
            } else if right.is_some() != left.is_some() {
                self.left = left.is_some();
            }
        }
        let (point, pressed) = if self.left { (left, lt) } else { (right, rt) };
        self.held = pressed;
        (point, pressed)
    }
}

fn screen_stick(value: xr::Vector2f, index: bool) -> Vec2 {
    // Screen Y increases downwards. Correct the reversed Index stick only.
    let screen = vec2(value.x, -value.y);
    if index { -screen } else { screen }
}

pub(super) struct Actions {
    left_hand: xr::Path,
    index_profile: xr::Path,
    menu: MenuAim,
    left_aim: xr::Action<xr::Posef>,
    left_space: xr::Space,
    left_trigger: xr::Action<bool>,
    set: xr::ActionSet,
    stick: xr::Action<xr::Vector2f>,
    aim: xr::Action<xr::Posef>,
    space: xr::Space,
    trigger: xr::Action<bool>,
    primary: xr::Action<bool>,
    secondary: xr::Action<bool>,
    extra: xr::Action<bool>,
    back: xr::Action<bool>,
    scores: xr::Action<bool>,
    recenter: xr::Action<bool>,
}

impl Actions {
    pub fn new(instance: &xr::Instance, session: &xr::Session<xr::Vulkan>) -> xr::Result<Self> {
        let set = instance.create_action_set("arcade", "Arcade", 0)?;
        let stick = set.create_action::<xr::Vector2f>("move", "Move", &[])?;
        let aim = set.create_action::<xr::Posef>("aim", "Point at board", &[])?;
        let left_aim = set.create_action::<xr::Posef>("left_aim", "Point at launcher", &[])?;
        let button = |name, label| set.create_action::<bool>(name, label, &[]);
        let trigger = button("trigger", "Select or fire")?;
        let left_trigger = button("left_trigger", "Left select or secondary action")?;
        let primary = button("primary", "Primary action")?;
        let secondary = button("secondary", "Secondary action")?;
        let extra = button("extra", "Special or undo")?;
        let back = button("back", "Pause or back")?;
        let scores = button("scores", "Scores")?;
        let recenter = button("recenter", "Recenter room")?;
        let path = |p: &str| instance.string_to_path(p);
        for profile in [
            "valve/index_controller",
            "oculus/touch_controller",
            "khr/simple_controller",
        ] {
            let mut bindings = vec![xr::Binding::new(
                &aim,
                path("/user/hand/right/input/aim/pose")?,
            )];
            bindings.push(xr::Binding::new(
                &left_aim,
                path("/user/hand/left/input/aim/pose")?,
            ));
            let mut bind = |action, p: &str| -> xr::Result<()> {
                bindings.push(xr::Binding::new(action, path(p)?));
                Ok(())
            };
            if profile == "khr/simple_controller" {
                bind(&trigger, "/user/hand/right/input/select/click")?;
                bind(&left_trigger, "/user/hand/left/input/select/click")?;
                bind(&back, "/user/hand/left/input/menu/click")?;
            } else {
                bind(&trigger, "/user/hand/right/input/trigger/value")?;
                bind(&primary, "/user/hand/right/input/a/click")?;
                bind(&left_trigger, "/user/hand/left/input/trigger/value")?;
                bind(&back, "/user/hand/right/input/b/click")?;
                if profile == "valve/index_controller" {
                    bind(&secondary, "/user/hand/left/input/a/click")?;
                    bind(&extra, "/user/hand/left/input/b/click")?;
                } else {
                    bind(&secondary, "/user/hand/left/input/x/click")?;
                    bind(&extra, "/user/hand/left/input/y/click")?;
                }
                bind(&scores, "/user/hand/left/input/thumbstick/click")?;
                bind(&recenter, "/user/hand/right/input/thumbstick/click")?;
                bindings.push(xr::Binding::new(
                    &stick,
                    path("/user/hand/left/input/thumbstick")?,
                ));
            }
            let id = path(&format!("/interaction_profiles/{profile}"))?;
            if let Err(err) = instance.suggest_interaction_profile_bindings(id, &bindings) {
                eprintln!("OpenXR bindings for {profile} unavailable: {err}");
            }
        }
        session.attach_action_sets(&[&set])?;
        let space = aim.create_space(session, xr::Path::NULL, xr::Posef::IDENTITY)?;
        let left_space = left_aim.create_space(session, xr::Path::NULL, xr::Posef::IDENTITY)?;
        Ok(Self {
            left_hand: path("/user/hand/left")?,
            index_profile: path("/interaction_profiles/valve/index_controller")?,
            menu: MenuAim::default(),
            left_aim,
            left_space,
            left_trigger,
            set,
            stick,
            aim,
            space,
            trigger,
            primary,
            secondary,
            extra,
            back,
            scores,
            recenter,
        })
    }

    pub fn sample(
        &mut self,
        session: &xr::Session<xr::Vulkan>,
        base: &xr::Space,
        time: xr::Time,
        seat: &Seat,
        layout: Layout,
        launcher: bool,
        wall: &mut super::scores::Wall,
    ) -> xr::Result<Hands> {
        session.sync_actions(&[(&self.set).into()])?;
        let null = xr::Path::NULL;
        let pressed = |action: &xr::Action<bool>| -> xr::Result<bool> {
            let s = action.state(session, null)?;
            Ok(s.is_active && s.current_state)
        };
        let movement = self.stick.state(session, null)?;
        let stick = if movement.is_active {
            let profile = session.current_interaction_profile(self.left_hand)?;
            screen_stick(movement.current_state, profile == self.index_profile)
        } else {
            Vec2::ZERO
        };
        let aim = |action: &xr::Action<xr::Posef>,
                   space: &xr::Space|
         -> xr::Result<Option<(Vec3, Vec3)>> {
            if !action.is_active(session, null)? {
                return Ok(None);
            }
            let location = space.locate(base, time)?;
            if !location.location_flags.contains(
                xr::SpaceLocationFlags::POSITION_VALID | xr::SpaceLocationFlags::ORIENTATION_VALID,
            ) {
                return Ok(None);
            }
            let origin = seat.inverse_yaw * (position(location.pose) - seat.center);
            let dir = seat.inverse_yaw * rotation(location.pose) * Vec3::NEG_Z;
            Ok(Some((origin, dir)))
        };
        let right = aim(&self.aim, &self.space)?;
        let left = aim(&self.left_aim, &self.left_space)?;
        let rt = pressed(&self.trigger)?;
        let lt = pressed(&self.left_trigger)?;
        if layout.on_course() {
            let destination = left.and_then(|(o, d)| {
                if d.y >= -0.045 {
                    return None;
                }
                let hit = o - d * ((o.y + 1.48) / d.y);
                Some(vec2(hit.x, -hit.z))
            });
            return Ok(Hands {
                stick,
                trigger: rt,
                teleport: lt,
                destination,
                primary: pressed(&self.primary)?,
                secondary: pressed(&self.secondary)?,
                extra: pressed(&self.extra)?,
                back: pressed(&self.back)?,
                recenter: pressed(&self.recenter)?,
                ..Default::default()
            });
        }
        let rt = wall.input(0, right, rt);
        let lt = wall.input(1, left, lt);
        let right = right.and_then(|(o, d)| layout.hit(o, d));
        let (pointer, trigger) = if launcher {
            let left = left.and_then(|(o, d)| layout.hit(o, d));
            let (point, click) = self
                .menu
                .select(right.map(|p| p.0), left.map(|p| p.0), rt, lt);
            (point.map(|p| (p, false)), click)
        } else {
            self.menu = MenuAim::default();
            (right, rt)
        };
        Ok(Hands {
            teleport: false,
            destination: None,
            stick,
            pointer: pointer.map(|(p, _)| p),
            over_control: pointer.is_some_and(|(_, ui)| ui),
            trigger,
            primary: pressed(&self.primary)?,
            secondary: pressed(&self.secondary)? || (!launcher && lt),
            extra: pressed(&self.extra)?,
            back: pressed(&self.back)?,
            scores: pressed(&self.scores)?,
            recenter: pressed(&self.recenter)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use glam::vec3;
    #[test]
    fn index_reverses_both_axes_without_changing_touch() {
        for (x, y) in [(0., 1.), (0., -1.), (1., 0.), (-1., 0.)] {
            let raw = xr::Vector2f { x, y };
            assert_eq!(screen_stick(raw, true), vec2(-x, y));
            assert_eq!(screen_stick(raw, false), vec2(x, -y));
        }
    }

    #[test]
    fn either_hand_can_point_and_click_every_launcher_tile() {
        use crate::launcher::tile_click;
        let layout = Layout::new(Screen::Launcher, &Default::default(), Vec2::ZERO);
        for left in [false, true] {
            let origin = vec3(if left { -0.22 } else { 0.22 }, -0.1, -0.15);
            for i in 0..crate::Arcade::GAMES.len() {
                let Vec2 { x, y } = crate::launcher::tile(i) + vec2(0., 110.);
                let target = vec3((x - 600.) * 0.0016, -0.13 - (y - 400.) * 0.0016, -1.65);
                let p = layout.hit(origin, (target - origin).normalize()).unwrap().0;
                let other = Some(vec2(50., 60.));
                let (r, l) = if left {
                    (other, Some(p))
                } else {
                    (Some(p), other)
                };
                let mut aim = MenuAim::default();
                let mut pressed = None;
                for down in [true, false] {
                    let (pos, click) = aim.select(r, l, down && !left, down && left);
                    assert_eq!(
                        tile_click(&mut pressed, pos.unwrap(), click),
                        (!down).then_some(i)
                    );
                }
            }
        }
    }

    #[test]
    fn leaving_the_menu_cancels_selection_even_with_another_ray() {
        let mut aim = MenuAim::default();
        let tile = Some(vec2(138., 264.));
        assert_eq!(aim.select(None, tile, false, true), (tile, true));
        assert_eq!(aim.select(tile, None, false, true), (None, true));
        assert_eq!(aim.select(tile, None, false, false), (None, false));
        let mut pressed = Some(0);
        assert_eq!(
            crate::launcher::tile_click(&mut pressed, vec2(1500., -500.), false),
            None
        );
        assert_eq!(pressed, None);
    }

    #[test]
    fn aim_matches_floating_and_tilted_boards() {
        for (desk, target) in [
            (false, vec3(0.48, 0.19, -1.65)),
            (true, vec3(0.24, -0.237, -0.9085641)),
        ] {
            let layout = Layout::new(
                if desk { Screen::Reef } else { Screen::Climb },
                &Default::default(),
                Vec2::ZERO,
            );
            let intersect = |o, d| layout.hit(o, d).map(|(p, _)| p);
            let origin = vec3(0.21, -0.1, -0.16);
            let dir = (target - origin).normalize();
            assert!(
                intersect(origin, dir)
                    .unwrap()
                    .abs_diff_eq(vec2(900., 200.), 0.01)
            );
            assert_eq!(intersect(origin, -dir), None);
            assert_eq!(intersect(origin, Vec3::X), None);
            assert_eq!(intersect(origin, dir + Vec3::X * 4.), None);
        }
    }
}
