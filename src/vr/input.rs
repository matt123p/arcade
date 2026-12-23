//! OpenXR actions are synchronized once per predicted frame. No device names
//! or vendor SDKs are needed at runtime.
use super::layout::Layout;
use super::{Seat, position, rotation};
use glam::{Vec2, Vec3, vec2};
use openxr as xr;

#[derive(Default, Clone, Copy)]
pub(crate) struct Hands {
    pub stick: Vec2,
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
        self.stick.length() > 0.32
            || self.trigger
            || self.primary
            || self.secondary
            || self.extra
            || self.back
            || self.scores
    }
}

pub(super) struct Actions {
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
        let button = |name, label| set.create_action::<bool>(name, label, &[]);
        let trigger = button("trigger", "Select or fire")?;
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
            let mut bind = |action, p: &str| -> xr::Result<()> {
                bindings.push(xr::Binding::new(action, path(p)?));
                Ok(())
            };
            if profile == "khr/simple_controller" {
                bind(&trigger, "/user/hand/right/input/select/click")?;
                bind(&secondary, "/user/hand/left/input/select/click")?;
                bind(&back, "/user/hand/left/input/menu/click")?;
            } else {
                bind(&trigger, "/user/hand/right/input/trigger/value")?;
                bind(&primary, "/user/hand/right/input/a/click")?;
                bind(&secondary, "/user/hand/left/input/trigger/value")?;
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
        Ok(Self {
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
        &self,
        session: &xr::Session<xr::Vulkan>,
        base: &xr::Space,
        time: xr::Time,
        seat: &Seat,
        layout: Layout,
    ) -> xr::Result<Hands> {
        session.sync_actions(&[(&self.set).into()])?;
        let null = xr::Path::NULL;
        let pressed = |action: &xr::Action<bool>| -> xr::Result<bool> {
            let s = action.state(session, null)?;
            Ok(s.is_active && s.current_state)
        };
        let movement = self.stick.state(session, null)?;
        let stick = if movement.is_active {
            vec2(movement.current_state.x, -movement.current_state.y)
        } else {
            Vec2::ZERO
        };
        let mut pointer = None;
        if self.aim.is_active(session, null)? {
            let location = self.space.locate(base, time)?;
            if location.location_flags.contains(
                xr::SpaceLocationFlags::POSITION_VALID | xr::SpaceLocationFlags::ORIENTATION_VALID,
            ) {
                let origin = seat.inverse_yaw * (position(location.pose) - seat.center);
                let dir = seat.inverse_yaw * rotation(location.pose) * Vec3::NEG_Z;
                pointer = layout.hit(origin, dir);
            }
        }
        Ok(Hands {
            stick,
            pointer: pointer.map(|(p, _)| p),
            over_control: pointer.is_some_and(|(_, ui)| ui),
            trigger: pressed(&self.trigger)?,
            primary: pressed(&self.primary)?,
            secondary: pressed(&self.secondary)?,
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
