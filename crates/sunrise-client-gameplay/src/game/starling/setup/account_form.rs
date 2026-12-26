//! Resource-independent account fields, using the setup card and Android's existing IME.
use super::*;
use sunrise_client::ui::EditBox;
use winit::keyboard::KeyCode;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// The player's own Azure app, for the Microsoft sign-in.
    Azure,
    Offline,
}
pub(super) struct Form {
    pub kind: Kind,
    field: EditBox,
    focused: bool,
    /// Why the ID was not kept.
    error: Option<String>,
    generation: i32,
    pub rect: Cell<[f32; 4]>,
}
impl Form {
    pub fn new(kind: Kind) -> Self {
        let mut field = EditBox::new(0., 0., 200., 32.);
        field.max_length = if kind == Kind::Offline { 16 } else { 64 };
        Self {
            kind,
            field,
            focused: false,
            error: None,
            generation: 1,
            rect: Cell::new([0.; 4]),
        }
    }
    /// The field already holding `text` (the name the player uses, for the offline form).
    pub fn with_first(mut self, text: &str) -> Self {
        self.field.set_value(text);
        self
    }
    fn sync(&self, show: bool) {
        #[cfg(target_os = "android")]
        if self.focused {
            let f = &self.field;
            sunrise_client::android::text_mirror(
                show,
                &f.value,
                f.cursor as i32,
                f.highlight as i32,
                f.max_length as i32,
                6 << 8,
                self.generation,
            );
        }
        #[cfg(not(target_os = "android"))]
        let _ = show;
    }
    pub fn focus(&mut self) {
        self.field.focused = true;
        self.focused = true;
        self.generation += 1;
        self.field.move_cursor_to_end(false);
        self.sync(true);
    }
    pub fn hide(&mut self) {
        self.focused = false;
        self.field.focused = false;
        self.generation += 1;
        #[cfg(target_os = "android")]
        sunrise_client::android::hide_text_mirror();
    }
    /// The ID copied from Azure's page, in the field.
    pub fn paste(&mut self) {
        use sunrise_client::clipboard::{Clipboard, SystemClipboard};
        let text = SystemClipboard::default().get();
        self.field.set_value(text.trim());
        self.error = None;
        self.sync(false);
    }
    #[cfg(any(target_os = "android", test))]
    pub fn replace(&mut self, text: &str, cursor: usize, anchor: usize, generation: i32) {
        if generation != self.generation {
            return;
        }
        if !self.focused {
            return;
        }
        let f = &mut self.field;
        f.value.clear();
        f.cursor = 0;
        f.highlight = 0;
        f.insert_text(text);
        let n = f.value.chars().count();
        f.cursor = cursor.min(n);
        f.highlight = anchor.min(n);
        if f.value != text {
            self.sync(false);
        }
    }
    pub fn key(&mut self, key: KeyCode, text: Option<&str>, ctrl: bool, shift: bool) {
        if key == KeyCode::Tab {
            self.focus();
            return;
        }
        if !self.focused {
            return;
        }
        let f = &mut self.field;
        if ctrl && key == KeyCode::KeyV {
            use sunrise_client::clipboard::{Clipboard, SystemClipboard};
            f.insert_text(&SystemClipboard::default().get());
        } else {
            f.key(key, ctrl, shift);
            if let Some(text) = text.filter(|_| !ctrl) {
                f.insert_text(text);
            }
        }
        self.sync(false);
    }
    pub fn poll(&mut self) -> bool {
        #[cfg(target_os = "android")]
        for event in sunrise_client::android::take_mirror_events() {
            use sunrise_client::android::MirrorEvent;
            match event {
                MirrorEvent::Edit {
                    text,
                    cursor,
                    anchor,
                    generation,
                } => self.replace(&text, cursor, anchor, generation),
                MirrorEvent::Action => {
                    self.hide();
                    return true;
                }
                MirrorEvent::Key(67) => self.key(KeyCode::Backspace, None, false, false),
                MirrorEvent::Key(61) => self.key(KeyCode::Tab, None, false, false),
                MirrorEvent::Key(111) => self.hide(),
                _ => {}
            }
        }
        false
    }
    pub fn submit(&mut self) -> bool {
        if self.field.value.trim().is_empty() {
            return false;
        }
        if self.kind == Kind::Azure {
            if let Err(e) = accounts::save_app(&self.field.value) {
                self.error = Some(sunrise_client::lang::get(&e));
                return false;
            }
            accounts::sign_in();
        } else {
            accounts::add_offline(self.field.value.clone());
        }
        self.hide();
        true
    }
    pub fn draw(
        &self,
        ui: &mut Ui,
        actions: &mut [Option<([f32; 4], Action)>; 5],
        available_h: f32,
    ) {
        let w = ui.w;
        let cw = (w - 32.).min(520.);
        let azure = self.kind == Kind::Azure;
        let inner = cw - 32.;
        let help = if azure {
            let text = self.error.clone().unwrap_or_else(|| tr("app_steps"));
            wrap(ui, 12., &text, inner)
        } else {
            Vec::new()
        };
        let ch = if azure {
            250. + help.len() as f32 * 16.
        } else {
            206.
        };
        let x = (w - cw) / 2.;
        let y = ((available_h - ch) / 2.).max(8.);
        ui.rounded(x, y, cw, ch, 14., color::bg());
        ui.border(x, y, cw, ch, 14., color::border());
        ui.text(
            Face::Semibold,
            18.,
            x + 16.,
            y + 14.,
            color::text(),
            &tr(if azure { "app" } else { "setup.offline_title" }),
        );
        let fy = y + 48.;
        let rect = [x + 16., fy + 18., inner, 34.];
        ui.text(
            Face::Regular,
            12.,
            x + 16.,
            fy,
            color::MUTED,
            &tr(if azure { "app_id" } else { "name" }),
        );
        ui.rounded(rect[0], rect[1], rect[2], rect[3], 6., color::raised());
        if self.focused {
            ui.border(rect[0], rect[1], rect[2], rect[3], 6., color::ACCENT);
        }
        let mut chars: Vec<char> = self.field.value.chars().collect();
        while ui.measure(Face::Regular, 14., &chars.iter().collect::<String>()) > inner - 18.
            && !chars.is_empty()
        {
            chars.remove(0);
        }
        ui.text(
            Face::Regular,
            14.,
            rect[0] + 8.,
            rect[1] + 8.,
            color::text(),
            &chars.iter().collect::<String>(),
        );
        if self.focused && self.field.cursor_visible() {
            let skipped = self.field.value.chars().count() - chars.len();
            let cursor = self.field.cursor.saturating_sub(skipped).min(chars.len());
            let before: String = chars.iter().take(cursor).collect();
            let cx = rect[0] + 8. + ui.measure(Face::Regular, 14., &before);
            ui.fill(cx, rect[1] + 8., 1., 16., color::text());
        }
        self.rect.set(rect);
        let ink = if self.error.is_some() {
            color::DANGER
        } else {
            color::MUTED
        };
        for (i, line) in help.iter().enumerate() {
            ui.text(
                Face::Regular,
                12.,
                x + 16.,
                rect[1] + 44. + i as f32 * 16.,
                ink,
                line,
            );
        }
        // From the bottom up, the right one first.
        let specs = if azure {
            vec![
                (tr("app_save"), Action::SubmitForm),
                (tr("back"), Action::AccountBack),
                (tr("ask_mojang"), Action::Review),
                (tr("open_azure"), Action::OpenAzure),
                (tr("app_paste"), Action::PasteAzure),
            ]
        } else {
            vec![
                (tr("save"), Action::SubmitForm),
                (tr("back"), Action::AccountBack),
            ]
        };
        for (i, (label, action)) in specs.into_iter().enumerate() {
            let half = (inner - 10.) / 2.;
            let bw = if i == 4 { 110. } else { half };
            let rect = if i == 4 {
                // Beside the field's name.
                [x + 16. + inner - bw, fy - 14., bw, 28.]
            } else {
                [
                    x + 16. + if i % 2 == 0 { half + 10. } else { 0. },
                    y + ch - 48. - (i / 2) as f32 * 44.,
                    bw,
                    36.,
                ]
            };
            ui.rounded(
                rect[0],
                rect[1],
                rect[2],
                rect[3],
                8.,
                if i == 0 {
                    color::ACCENT
                } else {
                    color::raised()
                },
            );
            ui.text_centered(
                Face::Semibold,
                13.,
                rect[0] + bw / 2.,
                rect[1] + (rect[3] - 18.) / 2.,
                if i == 0 {
                    color::ON_ACCENT
                } else {
                    color::text()
                },
                &label,
            );
            actions[i] = Some((rect, action));
        }
    }
}
impl Drop for Form {
    fn drop(&mut self) {
        self.hide();
    }
}
fn tr(key: &str) -> String {
    sunrise_client::lang::get(&format!("starling.account.{key}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_ime_updates_cannot_edit_the_field() {
        let mut f = Form::new(Kind::Offline);
        f.focused = true;
        f.generation = 4;
        f.replace("Doge", 4, 4, 4);
        assert_eq!(f.field.value, "Doge");
        f.generation = 5;
        f.replace("Old", 3, 3, 4);
        assert_eq!(f.field.value, "Doge");
    }
    #[test]
    fn an_app_that_is_not_an_id_starts_no_sign_in() {
        let mut f = Form::new(Kind::Azure);
        assert!(!f.submit());
        f.field.value = "name@example.com".into();
        assert!(!f.submit());
        assert!(f.error.is_some());
    }
}
