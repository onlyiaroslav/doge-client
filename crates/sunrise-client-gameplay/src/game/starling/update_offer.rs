// game-module-cfg: target_os = "android"
//! Android: the update's card over the title screen (`app_update`), for a player whose app opens
//! straight into the game; the launcher draws one of its own.
use super::native_builds::{density, wrapped};
use std::cell::Cell;
use sunrise_client::{
    app_update::{Card, Offer},
    hud::HudBatch,
    ui_theme::{Face, Ui, color},
};
use winit::event::{Touch, TouchPhase};

#[derive(Default)]
pub(super) struct UpdateOffer {
    offer: Offer,
    /// The buttons as last drawn (UI units).
    buttons: Cell<[Option<[f32; 4]>; 3]>,
}

impl crate::game::ClientGame<'_> {
    pub(super) fn poll_update_offer(&mut self) {
        self.client.update_offer.offer.poll();
    }

    /// Over the title only, and not over the offer of the Starling folder.
    fn update_offer_shown(&self) -> Option<Card> {
        if self.client.title.0.is_none() || self.files_offer_shown().is_some() {
            return None;
        }
        self.client.update_offer.offer.card()
    }

    /// A card in the middle of the title screen, the rest dimmed, as the folder's offer.
    pub(super) fn draw_update_offer(&self, batch: &mut HudBatch) {
        let Some(card) = self.update_offer_shown() else {
            return;
        };
        let mut ui = Ui::new(&self.client.gui.atlas, batch, (-1.0, -1.0));
        let (w, h) = (ui.w, ui.h);
        ui.fill(0.0, 0.0, w, h, color::with_alpha(color::bg(), 0.72));
        let card_w = (w - 48.0).min(470.0);
        let pad = 22.0;
        let said = sunrise_client::doge_language::translated;
        let body = said(&card.body);
        let lines = wrapped(&ui, Face::Regular, 14.0, card_w - 2.0 * pad, &body);
        let news: Vec<String> = (card.news.iter())
            .flat_map(|line| {
                wrapped(
                    &ui,
                    Face::Regular,
                    13.0,
                    card_w - 2.0 * pad,
                    &format!("\u{2022} {line}"),
                )
            })
            .collect();
        let bar = card.progress.is_some();
        let button_h = 40.0;
        let card_h = pad
            + 26.0
            + 12.0
            + lines.len() as f32 * 21.0
            + news.len() as f32 * 19.0
            + if bar { 22.0 } else { 0.0 }
            + 22.0
            + button_h
            + pad;
        let (x, y) = ((w - card_w) / 2.0, ((h - card_h) / 2.0).max(8.0));
        ui.rounded(x, y, card_w, card_h, 14.0, color::bg());
        ui.border(x, y, card_w, card_h, 14.0, color::border());
        ui.text(
            Face::Semibold,
            18.0,
            x + pad,
            y + pad,
            color::text(),
            &said(&card.title),
        );
        let mut ty = y + pad + 26.0 + 12.0;
        for line in &lines {
            ui.text(Face::Regular, 14.0, x + pad, ty, color::MUTED, line);
            ty += 21.0;
        }
        for line in &news {
            ui.text(Face::Regular, 13.0, x + pad, ty, color::text(), line);
            ty += 19.0;
        }
        if bar {
            let bw = card_w - 2.0 * pad;
            let f = card.progress.unwrap_or(0.0);
            ui.rounded(x + pad, ty + 6.0, bw, 8.0, 4.0, color::raised());
            ui.rounded(
                x + pad,
                ty + 6.0,
                (bw * f).max(8.0),
                8.0,
                4.0,
                color::ACCENT,
            );
        }
        // The first button is the primary one, on the right; the others to its left.
        let by = y + card_h - pad - button_h;
        let gap = 12.0;
        let n = card.buttons.len() as f32;
        let bw = (card_w - 2.0 * pad - gap * (n - 1.0)) / n;
        let mut drawn = [None; 3];
        for (i, text) in card.buttons.iter().enumerate() {
            let bx = x + card_w - pad - bw - i as f32 * (bw + gap);
            let rect = [bx, by, bw, button_h];
            let (fill, ink) = if i == 0 && card.buttons.len() > 1 {
                (color::ACCENT, color::ON_ACCENT)
            } else {
                (color::raised(), color::text())
            };
            ui.rounded(rect[0], rect[1], rect[2], rect[3], 10.0, fill);
            ui.text_centered(
                Face::Semibold,
                15.0,
                rect[0] + rect[2] / 2.0,
                rect[1] + (rect[3] - 15.0) / 2.0 - 2.0,
                ink,
                &said(text),
            );
            drawn[i] = Some(rect);
        }
        ui.finish();
        self.client.update_offer.buttons.set(drawn);
    }

    /// While the card shows it takes every touch; a lifted finger on a button acts.
    pub(super) fn update_offer_touch(&mut self, touch: &Touch) -> bool {
        if self.update_offer_shown().is_none() {
            return false;
        }
        if touch.phase != TouchPhase::Ended {
            return true;
        }
        let [w, h] = self.touch_size();
        let d = density(w as f32, h as f32);
        let p = [touch.location.x as f32 / d, touch.location.y as f32 / d];
        let inside = |r: [f32; 4]| {
            p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3]
        };
        let offer = &mut self.client.update_offer;
        if let Some(button) = (offer.buttons.get().iter()).position(|r| r.is_some_and(inside)) {
            offer.offer.press(button);
        }
        true
    }
}
