use super::super::*;
use super::Part;

fn controls(w: u32, h: u32) -> TouchControls {
    let mut settings = Settings::default_mcpe();
    settings.take_look(Look::Arc);
    let mut tc = TouchControls {
        settings,
        ..TouchControls::default()
    };
    tc.viewport(w, h);
    tc
}

/// A point of the surface on `part`.
fn on(tc: &TouchControls, part: Part) -> [f32; 2] {
    let l = tc.arc_layout();
    let p = match part {
        Part::Attack => l.attack,
        Part::Menu => l.menu,
        Part::Tab => [l.tab[0] + l.tab[2] / 2.0, l.tab[3] / 2.0],
        _ => l
            .wedges
            .iter()
            .find(|(p, _)| *p == part)
            .unwrap()
            .1
            .middle(0.5),
    };
    [p[0] / tc.aspect(), p[1]]
}

#[test]
fn doge_stays_the_default_and_the_look_goes_there_and_back() {
    let doge = Settings::default_mcpe();
    assert_eq!(doge.look(), Look::Doge);
    // A file written before the style existed has no word of it.
    let mut old = serde_json::to_value(&doge).unwrap();
    old.as_object_mut().unwrap().remove("arc_look");
    let old: Settings = serde_json::from_value(old).unwrap();
    assert_eq!(old.look(), Look::Doge);
    let mut s = doge.clone();
    for look in [Look::Arc, Look::Bedrock, Look::Arc, Look::Doge] {
        s.take_look(look);
        assert_eq!(s.look(), look);
    }
    assert_eq!(s.layouts, doge.layouts);
    assert_eq!(s.dynamic_area_x, doge.dynamic_area_x);
}

#[test]
fn every_part_answers_at_its_middle_on_the_screen_and_covers_no_other() {
    for (w, h) in [(2412, 1084), (1920, 1080), (2560, 1600), (2048, 1536)] {
        for left in [false, true] {
            let mut tc = controls(w, h);
            tc.settings.left_handed = left;
            tc.shield_available = true;
            for part in [
                Part::Sprint,
                Part::Jump,
                Part::TurnLeft,
                Part::Aim,
                Part::TurnRight,
                Part::Attack,
                Part::Menu,
                Part::Use,
                Part::Shield,
                Part::Sneak,
                Part::Drop,
                Part::Inventory,
                Part::Tab,
            ] {
                let p = on(&tc, part);
                assert!(p.iter().all(|v| (0.0..=1.0).contains(v)), "{part:?} {p:?}");
                assert_eq!(tc.arc_at(p), Some(part), "{w}x{h} left {left}");
            }
            // Left is left and right is right on both hands.
            assert!(on(&tc, Part::TurnLeft)[0] < on(&tc, Part::TurnRight)[0]);
            // The middle of the screen and the hotbar stay the world's.
            assert_eq!(tc.arc_at([0.5, 0.5]), None);
            for x in [0.36, 0.5, 0.64] {
                assert_eq!(tc.arc_at([x, 0.96]), None, "{w}x{h}");
            }
        }
    }
}

#[test]
fn the_turn_wedges_turn_while_held_and_hand_the_finger_to_the_aim() {
    let mut tc = controls(2412, 1084);
    let (left, aim, right) = (
        on(&tc, Part::TurnLeft),
        on(&tc, Part::Aim),
        on(&tc, Part::TurnRight),
    );
    assert_eq!(tc.turn_rate(), 0.0);
    tc.update(1, left, true, false);
    std::thread::sleep(Duration::from_millis(30));
    assert!(tc.turn_rate() < 0.0);
    assert_eq!(tc.update(1, aim, false, false), [0.0; 2]);
    assert_eq!(tc.turn_rate(), 0.0);
    let to = [aim[0] - 0.02, aim[1]];
    assert!(tc.update(1, to, false, false)[0] < 0.0);
    tc.update(1, to, false, true);
    assert_eq!(tc.poll_state().triggers, [0.0; 2]);
    tc.update(1, right, true, false);
    std::thread::sleep(Duration::from_millis(30));
    assert!(tc.turn_rate() > 0.0);
    tc.update(1, right, false, true);
    assert_eq!(tc.turn_rate(), 0.0);
}

#[test]
fn a_tap_on_the_aim_uses_once_and_a_drag_never_does() {
    let mut tc = controls(2412, 1084);
    let aim = on(&tc, Part::Aim);
    tc.update(1, aim, true, false);
    assert_eq!(tc.poll_state().triggers, [0.0; 2]);
    tc.update(1, aim, false, true);
    assert_eq!(tc.poll_state().triggers, [1.0, 0.0]);
    assert_eq!(tc.poll_state().triggers, [0.0; 2]);
    // Held without food in hand it does nothing; with it, it eats until let go.
    for food in [false, true] {
        tc.hold_uses_item = food;
        tc.update(2, aim, true, false);
        std::thread::sleep(HOLD_DELAY + Duration::from_millis(20));
        assert_eq!(tc.poll_state().triggers[0] > 0.0, food);
        tc.update(2, aim, false, true);
        assert_eq!(tc.poll_state().triggers, [0.0; 2]);
    }
}

#[test]
fn the_wedges_press_the_games_own_controls() {
    let mut tc = controls(2412, 1084);
    let tap = |tc: &mut TouchControls, part| {
        let p = on(tc, part);
        tc.update(7, p, true, false);
        tc.update(7, p, false, true);
        tc.poll_state()
    };
    assert!(tap(&mut tc, Part::Jump).held(Button::South));
    assert_eq!(tap(&mut tc, Part::Attack).triggers, [0.0, 1.0]);
    assert_eq!(tap(&mut tc, Part::Use).triggers, [1.0, 0.0]);
    assert!(tap(&mut tc, Part::Inventory).held(Button::North));
    // Sprint and Sneak stay on until tapped again.
    assert!(tap(&mut tc, Part::Sprint).held(Button::LeftStick));
    assert!(tc.poll_state().held(Button::LeftStick));
    assert!(!tap(&mut tc, Part::Sprint).held(Button::LeftStick));
    assert!(tap(&mut tc, Part::Sneak).held(Button::RightStick));
    assert!(!tap(&mut tc, Part::Sneak).held(Button::RightStick));
    tap(&mut tc, Part::Drop);
    let drop = |down| ("action:key.drop".to_owned(), down);
    assert_eq!(tc.custom_events, [drop(true), drop(false)]);
}

#[test]
fn the_menu_closes_and_the_tab_opens_the_top_row() {
    let mut tc = controls(2412, 1084);
    let sneak = on(&tc, Part::Sneak);
    let pause = tc.placement(Control::Pause).center;
    assert_eq!(tc.control_at(pause), None);
    for part in [Part::Menu, Part::Tab] {
        let p = on(&tc, part);
        tc.update(1, p, true, false);
        tc.update(1, p, false, true);
    }
    assert_eq!(tc.arc_at(sneak), None);
    assert_eq!(tc.control_at(pause), Some(Control::Pause));
    assert!(tc.auxiliary_at(pause));
}

#[test]
fn the_stick_moves_and_leaves_its_ring_in_place() {
    let mut tc = controls(2412, 1084);
    let l = tc.arc_layout();
    let middle = [l.stick[0] / tc.aspect(), l.stick[1]];
    let landed = [middle[0] + 0.01, middle[1]];
    tc.update(1, landed, true, false);
    assert_eq!(tc.move_anchor(), Some(middle));
    let up = [middle[0], middle[1] - l.stick_r * 0.9];
    tc.update(1, up, false, false);
    assert!(tc.poll_state().left[1] > 0.8);
    assert_eq!(tc.move_anchor(), Some(middle));
}

#[test]
fn a_container_or_a_narrow_screen_has_the_round_buttons() {
    let mut tc = controls(2412, 1084);
    assert!(tc.arc());
    tc.in_menu = true;
    assert!(!tc.arc());
    tc.in_menu = false;
    tc.viewport(1084, 2412);
    assert!(!tc.arc());
}

/// Writes the style as the game draws it, for a person to look at:
/// `ARC_SHOT=out.ppm cargo test ... arc_picture -- --ignored` with `SUNRISE_TEST_RESOURCES`.
#[test]
#[ignore = "a picture, not a check"]
fn arc_picture() {
    let (Ok(out), Ok(root)) = (
        std::env::var("ARC_SHOT"),
        std::env::var("SUNRISE_TEST_RESOURCES"),
    ) else {
        return;
    };
    crate::starling_text::install();
    let base = crate::resource_source::ResourceSource::directory(root.into());
    let packs = [crate::packs::doge_ui::pack().unwrap()];
    let atlas = HudAtlas::build(&crate::packs::resources(base, &packs).unwrap()).unwrap();
    let (w, h) = (2412u32, 1084u32);
    let mut tc = controls(w, h);
    if std::env::var("ARC_HELD").is_ok() {
        tc.arc_row = true;
        tc.sneaking = true;
        tc.sprinting = true;
        let l = tc.arc_layout();
        let up = [l.stick[0] / tc.aspect(), l.stick[1] - l.stick_r * 0.8];
        let (stick, turn) = ([up[0], l.stick[1]], on(&tc, Part::TurnRight));
        tc.update(1, stick, true, false);
        tc.update(1, up, false, false);
        tc.update(2, turn, true, false);
    }
    let gui = crate::hud::GuiScale {
        requested: 0,
        unicode: false,
    };
    let mut b = HudBatch::new([w, h], gui);
    let english = crate::lang::Language::load(&[], "en_us");
    let ((), missed) = crate::lang::scoped(english, || tc.draw(&mut b, &atlas));
    assert!(missed.is_empty(), "no English text for {missed:?}");
    let mut picture: Vec<[f32; 3]> = (0..w * h)
        .map(|i| {
            if i / w < h * 45 / 100 {
                [122.0, 168.0, 255.0]
            } else {
                [96.0, 140.0, 64.0]
            }
        })
        .collect();
    for t in b.vertices.chunks(3) {
        let p = [0, 1, 2].map(|i| t[i].pos.map(|v| v * b.scale));
        let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
            (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        };
        let area = cross(p[0], p[1], p[2]);
        if area.abs() < 1e-6 {
            continue;
        }
        let span = |i: usize, most: u32| {
            let v = p.map(|p| p[i]);
            let low = v.into_iter().fold(f32::MAX, f32::min).floor().max(0.0) as u32;
            let high = v.into_iter().fold(0.0, f32::max).ceil() as u32;
            low..high.min(most)
        };
        for y in span(1, h) {
            for x in span(0, w) {
                let q = [x as f32 + 0.5, y as f32 + 0.5];
                let k = [
                    cross(p[1], p[2], q) / area,
                    cross(p[2], p[0], q) / area,
                    cross(p[0], p[1], q) / area,
                ];
                if k.iter().any(|k| *k < 0.0) {
                    continue;
                }
                let mix = |f: &dyn Fn(usize) -> f32| (0..3).map(|i| k[i] * f(i)).sum::<f32>();
                let [u, v] = [0, 1].map(|j| mix(&|i| t[i].uv[j]));
                let tx = ((u * atlas.width as f32) as u32).min(atlas.width - 1);
                let ty = ((v * atlas.height as f32) as u32).min(atlas.height - 1);
                let texel = &atlas.pixels[((ty * atlas.width + tx) * 4) as usize..][..4];
                let color = |c: u32| mix(&|i| ((t[i].color >> (8 * c)) & 255) as f32) / 255.0;
                let a = f32::from(texel[3]) / 255.0 * color(3);
                let to = &mut picture[(y * w + x) as usize];
                for c in 0..3 {
                    to[c] = to[c] * (1.0 - a) + f32::from(texel[c]) * color(c as u32) * a;
                }
            }
        }
    }
    let mut file = format!("P6 {w} {h} 255\n").into_bytes();
    file.extend(picture.iter().flatten().map(|v| *v as u8));
    std::fs::write(out, file).unwrap();
}
