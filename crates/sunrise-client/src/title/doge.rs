//! Doge Client's title screen, while its interface pack is on (`packs::doge_ui`): the wordmark
//! and the buttons in a column on a shade at the left, the account and the small buttons in the
//! top right corner, and the doge beside the column's foot saying the splash (the player stands at
//! the right, `starling/own_skin.rs`). The buttons are the
//! game's own, with their ids; two are added, the last world played and
//! the language of Doge Client's pages. Without the pack, or on a
//! screen too low for the column, the title is laid out as Minecraft's.
use super::*;

/// The added button: the last world played.
pub(super) const CONTINUE: u8 = 82;
/// And another: the language of Doge Client's own pages.
pub(super) const LANGUAGE: u8 = 83;

const LEFT: f32 = 18.0;
const WIDTH: f32 = 184.0;
const LOGO: [f32; 2] = [156.0, 44.0];
const ROW: f32 = 24.0;
/// The doge, twice its pixels.
const DOGE: [f32; 2] = [32.0, 36.0];
/// The splash in the bubble turns to the next line past this.
const SAYS: f32 = 120.0;
/// The doge tells its secret after this many pats, for this long (seconds).
const PATS: u8 = 7;
const SECRET: f32 = 14.0;
/// Ink on the bubble (the doge's outline).
const INK: u32 = rgba(0x3a, 0x24, 0x10, 255);

/// Where the column's logo and first button go for `rows` rows on a screen `h` high; none where
/// they do not fit above the version's line.
pub(super) fn column(h: f32, rows: usize) -> Option<(f32, f32)> {
    let tall = LOGO[1] + 12.0 + rows as f32 * ROW;
    let free = h - 14.0 - tall;
    (free >= 4.0).then(|| {
        // Under the touch controls' own row at the top, where there is room for it.
        let top = (free * 0.4).max(free.min(25.0)).floor();
        (top, top + LOGO[1] + 12.0)
    })
}

impl Title {
    /// Whether the title's buttons stand in Doge Client's places.
    pub fn doge_layout(&self) -> bool {
        self.doge.get()
    }

    /// The world the Continue button opens: the last one played, when it opens as it is.
    pub(super) fn last_world(&self) -> Option<WorldEntry> {
        self.recent_worlds().into_iter().next().filter(|w| {
            w.can_play() && !w.corrupted && !w.file_fixing && !w.downgrade && !w.should_backup()
        })
    }

    /// `main_buttons` in the column: the same buttons in the same order, after Continue.
    pub(super) fn doge_buttons(&self, main: Vec<Button>, w: f32, h: f32) -> Vec<Button> {
        let last = self.last_world();
        // Options and Quit share a row, the icons are in the corner.
        let rows = main.iter().filter(|b| b.w > 150.0).count() + 1 + usize::from(last.is_some());
        let Some((_, mut y)) = column(h, rows) else {
            return main;
        };
        let mut out = Vec::with_capacity(main.len() + 1);
        if let Some(world) = last {
            let mut b = preset_buttons::button(LEFT, y, WIDTH, "", true, CONTINUE);
            let text = translate("starling.title.continue", "Continue: %s", &[&world.name]);
            b.text = Some(Text::colored(text, 0xF2B63A));
            out.push(b);
            y += ROW;
        }
        let half = (WIDTH - 4.0) / 2.0;
        // The corner, from its right end: the account, then the icons.
        let mut corner = w
            - 6.0
            - if crate::accounts::in_game() {
                124.0
            } else {
                0.0
            };
        corner -= 3.0 * ROW - 4.0;
        for mut b in main {
            if b.icon.is_some() {
                (b.x, b.y) = (corner, 6.0);
                corner += ROW;
            } else if b.w > 150.0 {
                (b.x, b.y, b.w) = (LEFT, y, WIDTH);
                y += ROW;
            } else {
                // Options... (3), then Quit Game (2).
                let x = if b.id == 3 { LEFT } else { LEFT + half + 4.0 };
                (b.x, b.y, b.w) = (x, y, half);
            }
            out.push(b);
        }
        // Under the account.
        let name = crate::doge_language::LANGUAGES[crate::doge_language::chosen()].1;
        let text = format!("Language: {name}");
        let mut b = preset_buttons::button(w - 130.0, 6.0 + ROW, 124.0, "", true, LANGUAGE);
        b.text = Some(Text::literal(
            crate::doge_language::translated(&text).into_owned(),
        ));
        out.push(b);
        out
    }

    /// A tap at (x, y) that pats the doge: whether it did.
    pub(super) fn pat_doge(&self, x: f32, y: f32) -> bool {
        let [dx, dy, dw, dh] = self.doge_at.get();
        let on = (dx..dx + dw).contains(&x) && (dy..dy + dh).contains(&y);
        if !on || !self.doge.get() || !matches!(self.mode, Mode::Main) {
            return false;
        }
        let pats = self.pats.get() + 1;
        self.pats.set(pats % PATS);
        if pats == PATS {
            self.secret.set(Some(std::time::Instant::now()));
        }
        true
    }

    /// How long the doge has been telling its secret; none once it is over.
    fn telling(&self) -> Option<f32> {
        let told = self.secret.get()?.elapsed().as_secs_f32();
        (told < SECRET).then_some(told)
    }

    /// What is behind the buttons; false when the screen is Minecraft's own.
    pub(super) fn draw_doge(&self, atlas: &HudAtlas, batch: &mut HudBatch, says: bool) -> bool {
        self.doge
            .set(atlas.gui_rect(crate::packs::doge_ui::LOGO).is_some());
        let (w, h) = (batch.width.ceil(), batch.height.ceil());
        // The column's first button says whether it fitted.
        let first = self.buttons(w, h).into_iter().find(|b| b.icon.is_none());
        let Some(first) = first.filter(|b| self.doge.get() && b.x <= LEFT) else {
            return false;
        };
        let shade = (LEFT + WIDTH) * 1.45;
        batch.sprite_scaled(atlas, "doge/title_shade", 0.0, 0.0, shade, h, u32::MAX);
        let top = first.y - 12.0 - LOGO[1];
        let [lw, lh] = LOGO;
        batch.sprite_scaled(
            atlas,
            crate::packs::doge_ui::LOGO,
            LEFT,
            top,
            lw,
            lh,
            u32::MAX,
        );
        let version = format!("Doge Client · Minecraft {}", sunrise_core::VANILLA_VERSION);
        batch.text(
            atlas,
            &version,
            LEFT,
            h - 12.0,
            rgba(196, 190, 178, 255),
            true,
        );
        let [dw, dh] = DOGE;
        let (dx, dy) = (LEFT + WIDTH + 22.0, h - dh - 16.0);
        self.doge_at.set([dx, dy, dw, dh]);
        let secret = self.telling();
        // It hops while it tells its secret.
        let hop = secret.map_or(0.0, |t| ((t * 9.0).sin().abs() * 5.0).round());
        batch.sprite_scaled(atlas, "doge/sitting", dx, dy - hop, dw, dh, u32::MAX);
        let told = secret.map(|t| {
            confetti(atlas, batch, t, w, h);
            crate::lang::get("starling.title.secret")
        });
        let splash = self.splash.as_deref().filter(|_| says);
        let Some(splash) = told.as_deref().or(splash) else {
            return true;
        };
        // As far as the player's button, a third of the way in from the right.
        let room = (w * 0.74 - (dx + dw) - 12.0).min(SAYS);
        if room < 40.0 {
            return true;
        }
        let lines = atlas.font.split(&Text::literal(splash), room);
        let wide = lines
            .iter()
            .map(|l| atlas.font.width_text(l))
            .fold(0.0, f32::max)
            .ceil();
        let (bw, bh) = (wide + 12.0, lines.len() as f32 * 10.0 + 9.0);
        // It nods a little, as the splash swings.
        let nod = (self.started.elapsed().as_secs_f32() * std::f32::consts::TAU / 2.0).sin();
        let (bx, by) = (dx + dw - 2.0, dy - bh + 10.0 + nod.round());
        crate::ui::nine_slice(batch, atlas, "doge/bubble", bx, by, bw, bh, u32::MAX);
        batch.sprite_scaled(
            atlas,
            "doge/bubble_tail",
            bx + 6.0,
            by + bh - 1.0,
            5.0,
            4.0,
            u32::MAX,
        );
        for (i, line) in lines.iter().enumerate() {
            let y = by + 5.0 + i as f32 * 10.0;
            batch.text_styled(atlas, line, bx + 6.0, y, INK, false);
        }
        true
    }
}

/// Paper in the doge's colours, falling over the whole screen and gone with the secret.
fn confetti(atlas: &HudAtlas, batch: &mut HudBatch, t: f32, w: f32, h: f32) {
    const PAPER: [[u8; 3]; 4] = [
        [0xF2, 0xB6, 0x3A],
        [0xFF, 0xF4, 0xDE],
        [0xE8, 0x7A, 0x3C],
        [0x7E, 0xC8, 0x8C],
    ];
    let fade = ((SECRET - t) / 2.0).clamp(0.0, 1.0);
    for i in 0..90u32 {
        // Each piece's own place, speed and sway, the same every time.
        let of = |k: u32| (i.wrapping_mul(k) >> 8 & 0xff) as f32 / 255.0;
        let (at, speed, sway) = (of(0x9e37), of(0x7a69), of(0x5bd1));
        let y = (t * (28.0 + 40.0 * speed) - at * 90.0) % (h + 20.0) - 6.0;
        let x = of(0xc2b3) * w + (t * 2.0 + sway * 6.0).sin() * 8.0;
        let [r, g, b] = PAPER[i as usize % PAPER.len()];
        // It turns as it falls: thinner and wider.
        let wide = 1.0 + 2.0 * (t * 5.0 + at * 6.0).cos().abs();
        batch.fill(atlas, x, y, wide, 3.0, rgba(r, g, b, (fade * 230.0) as u8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enough_pats_make_the_doge_tell_its_secret() {
        let folder = tempfile::tempdir().unwrap();
        let mut title = Title::new(folder.path().join("saves"), folder.path(), "");
        title.doge.set(true);
        title.doge_at.set([220.0, 200.0, 32.0, 36.0]);
        // Beside it is no pat.
        assert!(!title.pat_doge(210.0, 210.0));
        for _ in 1..PATS {
            let (action, sound) = title.click(230.0, 210.0, (480.0, 270.0));
            assert!(action == Action::None && sound);
            assert!(title.telling().is_none());
        }
        title.click(230.0, 210.0, (480.0, 270.0));
        assert!(title.telling().is_some());
        // Not from another screen, nor where the doge is not drawn.
        title.doge.set(false);
        assert!(!title.pat_doge(230.0, 210.0));
    }

    #[test]
    fn the_column_keeps_clear_of_the_top_and_the_version_line() {
        for h in [200.0f32, 240.0, 271.0, 360.0, 540.0] {
            for rows in 4..=7 {
                let Some((logo, first)) = column(h, rows) else {
                    assert!(h < 60.0 + 24.0 * rows as f32 + 18.0, "{h} fits {rows}");
                    continue;
                };
                assert!(logo >= 0.0 && first == logo + 56.0);
                assert!(first + rows as f32 * ROW - 4.0 <= h - 14.0, "{h} {rows}");
            }
        }
    }

    #[test]
    fn every_button_keeps_its_id_and_none_overlap() {
        let folder = tempfile::tempdir().unwrap();
        let title = Title::new(folder.path().join("saves"), folder.path(), "");
        let plain = title.buttons(480.0, 270.0);
        title.doge.set(true);
        let doge = title.buttons(480.0, 270.0);
        let ids = |b: &[Button]| b.iter().map(|b| b.id).collect::<Vec<_>>();
        assert_eq!([ids(&plain), vec![LANGUAGE]].concat(), ids(&doge));
        for (i, a) in doge.iter().enumerate() {
            assert!(a.x >= 0.0 && a.x + a.w <= 480.0 && a.y >= 0.0 && a.y + 20.0 <= 270.0);
            for b in &doge[i + 1..] {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + 20.0 <= b.y || b.y + 20.0 <= a.y;
                assert!(apart, "{} over {}", a.id, b.id);
            }
        }
        // Too low for the column: Minecraft's own places.
        let at = |b: &[Button]| b.iter().map(|b| (b.x, b.y)).collect::<Vec<_>>();
        title.doge.set(false);
        let low = at(&title.buttons(320.0, 150.0));
        title.doge.set(true);
        assert_eq!(at(&title.buttons(320.0, 150.0)), low);
    }
}
