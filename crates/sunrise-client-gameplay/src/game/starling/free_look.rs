//! Free Look: while Alt is held the camera leaves the player's eyes and turns around them, as F5's
//! view behind, and the player keeps looking and walking where they were. Nothing is sent to the
//! server: only the drawn camera turns. On touch, a button that presses Alt holds it.
use super::{
    Screen,
    perspective::{CameraType, turn_rotation},
};
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeLook {
    yaw: f32,
    pitch: f32,
    /// The view to go back to.
    before: CameraType,
}

impl FreeLook {
    fn start(yaw: f32, pitch: f32, before: CameraType) -> Self {
        Self { yaw, pitch, before }
    }

    /// `Entity.turn`'s, for the camera: the same speed, and no further than straight up and down.
    pub(in crate::game) fn turn(&mut self, x: f64, y: f64) {
        let turned = turn_rotation(self.yaw, self.pitch, None, x, y);
        if turned.y_rot.is_finite() && turned.x_rot.is_finite() {
            (self.yaw, self.pitch) = (turned.y_rot, turned.x_rot);
        }
    }

    pub(in crate::game) fn angles(&self) -> (f32, f32) {
        (self.yaw, self.pitch)
    }
}

impl crate::game::ClientGame<'_> {
    fn wants_free_look(&self) -> bool {
        self.client.settings.sunrise.free_look
            && (self.client.keys.raw(&KeyCode::AltLeft)
                || self.client.physical_keys.contains(&KeyCode::AltLeft))
            && self.client.title.0.is_none()
            && self.client.screen == Screen::Playing
            && self.common.player.is_some()
            && self.common.sleeping.is_none()
            && self.controls_camera()
    }

    /// Starts and ends it, before a frame's camera is placed.
    pub(in crate::game) fn follow_free_look(&mut self) {
        match (self.wants_free_look(), self.client.free_look) {
            (true, None) => {
                let before = self.client.camera_type;
                let look = FreeLook::start(self.common.yaw, self.common.pitch, before);
                self.client.free_look = Some(look);
                self.apply_camera_type(CameraType::ThirdPersonBack);
            }
            (false, Some(look)) => {
                self.client.free_look = None;
                self.apply_camera_type(look.before);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::native_entity_refs::tests::with_client_game;
    use sunrise_core::geometry::Vec3;
    use sunrise_protocol::connection::Pipe;
    use sunrise_sim::motion::PlayerMotion;

    #[test]
    fn the_camera_turns_as_the_player_would_and_stops_straight_up() {
        let mut look = FreeLook::start(10.0, 0.0, CameraType::FirstPerson);
        look.turn(100.0, 0.0);
        assert!((look.angles().0 - 25.0).abs() < 1e-4);
        look.turn(0.0, -1_000.0);
        assert_eq!(look.angles().1, -90.0);
        let kept = look;
        look.turn(f64::NAN, 0.0);
        assert_eq!(look, kept, "a turn that is no number is none");
    }

    #[test]
    #[ignore = "daily"]
    fn alt_turns_the_camera_alone_and_gives_the_view_back() {
        with_client_game(|game| {
            let (client, _server) = Pipe::pair();
            game.connect_local(client, "FreeLook").unwrap();
            game.common.player = Some(PlayerMotion::new(game.common.motion, Vec3::ZERO));
            game.client.title.0 = None;
            game.client.screen = Screen::Playing;
            game.client.camera_type = CameraType::FirstPerson;
            (game.common.yaw, game.common.pitch) = (30.0, 5.0);

            game.client.physical_keys.insert(KeyCode::AltLeft);
            game.frame_camera(1.0).unwrap();
            assert_eq!(game.client.camera_type, CameraType::ThirdPersonBack);
            game.apply_player_turn(400.0, 100.0);
            let (_, yaw, pitch, _) = game.frame_camera(1.0).unwrap();
            assert!((yaw - 90.0).abs() < 1e-3 && (pitch - 20.0).abs() < 1e-3);
            assert_eq!((game.common.yaw, game.common.pitch), (30.0, 5.0));

            game.client.physical_keys.remove(&KeyCode::AltLeft);
            let (_, yaw, pitch, _) = game.frame_camera(1.0).unwrap();
            assert_eq!((yaw, pitch), (30.0, 5.0));
            assert_eq!(game.client.camera_type, CameraType::FirstPerson);

            // Off in the launcher, Alt does nothing; nor does it under a menu.
            game.client.physical_keys.insert(KeyCode::AltLeft);
            game.client.settings.sunrise.free_look = false;
            game.frame_camera(1.0).unwrap();
            assert_eq!(game.client.camera_type, CameraType::FirstPerson);
            game.client.settings.sunrise.free_look = true;
            game.client.screen = Screen::Paused;
            game.frame_camera(1.0).unwrap();
            assert_eq!(game.client.camera_type, CameraType::FirstPerson);
        });
    }
}
