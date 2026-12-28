//! One-time preferences after the Android installer has prepared the game files.
use super::{Action, Loading, Setup};
use crate::ha_launcher::{
    backend,
    catalog::{Config, OnboardingState},
};
use std::path::Path;
use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, MouseButton, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

pub(super) struct Onboarding {
    pub(super) visible: bool,
    pub(super) chosen: bool,
    pub(super) directly: bool,
    pub(super) error: Option<String>,
    cursor: PhysicalPosition<f64>,
}

/// Written by the launcher's Install and play before it opens the setup, and gone once the game is
/// ready or the player stopped it.
fn quick() -> std::path::PathBuf {
    sunrise_client::logging::private_home().join(crate::ha_launcher::QUICK_SETUP)
}
/// The game was set up in this very start: what the title offers besides waits for the next one.
pub(in crate::game) static JUST_INSTALLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

impl Setup {
    pub(in crate::game) fn for_launch(resources: &Path) -> Self {
        let home = backend::data_dir();
        let mut config = Config::load(&home);
        let pending = match config.onboarding {
            OnboardingState::Complete => false,
            OnboardingState::Pending | OnboardingState::Chosen => true,
            OnboardingState::Unseen if !resources.join("sunrise-resources.json").is_file() => {
                config.onboarding = OnboardingState::Pending;
                if let Err(error) = config.save(&home) {
                    log::warn!("Starling: could not save pending first-run setup: {error}");
                }
                true
            }
            OnboardingState::Unseen => false,
        };
        // The launcher may have marked its part done already, so the marker ends here too.
        let asked = quick().is_file();
        let ready = resources.join("sunrise-resources.json").is_file();
        if asked && ready {
            let _ = std::fs::remove_file(quick());
        }
        let quick = asked && !ready;
        if quick {
            JUST_INSTALLED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        Self {
            onboarding: pending.then_some(Onboarding {
                visible: resources.join("sunrise-resources.json").is_file(),
                chosen: config.onboarding == OnboardingState::Chosen,
                directly: config.open_directly,
                error: None,
                cursor: PhysicalPosition::new(-1.0, -1.0),
            }),
            quick,
            ..Self::default()
        }
    }
}

impl Loading {
    pub(in crate::game) fn show_onboarding(&mut self) -> bool {
        let Some(onboarding) = &mut self.setup.onboarding else {
            return false;
        };
        if !onboarding.visible {
            onboarding.visible = true;
            log::info!("Starling: showing first-run preferences");
            self.setup.buttons.set([None; 5]);
            self.setup.meadow.set(None);
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
        true
    }

    pub(in crate::game) fn onboarding_input(&mut self, event: &WindowEvent) -> bool {
        let Some(onboarding) = self.setup.onboarding.as_mut().filter(|setup| setup.visible) else {
            return false;
        };
        match event {
            WindowEvent::Touch(touch) => self.setup_touch(touch),
            WindowEvent::CursorMoved { position, .. } => onboarding.cursor = *position,
            WindowEvent::CursorLeft { .. } => {
                onboarding.cursor = PhysicalPosition::new(-1.0, -1.0);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                let cursor = onboarding.cursor;
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    let density = super::setup_density(size.width, size.height);
                    let (x, y) = (cursor.x as f32 / density, cursor.y as f32 / density);
                    self.setup_action_at(&|[left, top, width, height]| {
                        x >= left && x <= left + width && y >= top && y <= top + height
                    });
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::ArrowLeft) => onboarding.directly = false,
                    PhysicalKey::Code(KeyCode::ArrowRight) => onboarding.directly = true,
                    PhysicalKey::Code(KeyCode::Tab) => onboarding.directly = !onboarding.directly,
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space) => {
                        let directly = onboarding.directly;
                        self.setup_action(Action::FinishOnboarding(directly));
                    }
                    _ => {}
                }
            }
            WindowEvent::MouseInput { .. }
            | WindowEvent::KeyboardInput { .. }
            | WindowEvent::MouseWheel { .. } => {}
            _ => return false,
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
        true
    }

    pub(in crate::game) fn finish_saved_onboarding(&mut self) -> bool {
        let Some(onboarding) = self.setup.onboarding.as_mut().filter(|setup| setup.chosen) else {
            return false;
        };
        onboarding.chosen = false;
        let directly = onboarding.directly;
        self.finish_onboarding(directly);
        if let Some(window) = &self.window {
            window.request_redraw();
        }
        true
    }

    pub(super) fn finish_onboarding(&mut self, directly: bool) {
        let Some(onboarding) = &mut self.setup.onboarding else {
            return;
        };
        let home = backend::data_dir();
        let mut config = Config::load(&home);
        config.open_directly = directly;
        config.onboarding = OnboardingState::Complete;
        if let Err(error) = config.save(&home) {
            onboarding.error = Some(format!(
                "Could not save your choice. Tap again to retry. {error}"
            ));
            return;
        }
        self.setup.onboarding = None;
        let _ = std::fs::remove_file(quick());
        // Install and play goes on into the game, whatever opens at the next start.
        if directly || self.setup.quick {
            self.setup.starting = false;
            if let Err(error) = self.retry() {
                self.failure = Some(error.to_string());
            }
        } else {
            crate::ha_launcher::back_to_launcher();
            sunrise_client::preparer::drop_downloads(&self.vanilla_root);
        }
    }
}
