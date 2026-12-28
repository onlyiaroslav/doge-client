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

/// What the camera turned by since the last frame, all of it.
fn turned(tc: &mut TouchControls) -> [f32; 2] {
    let mut all = [0.0; 2];
    for _ in 0..60 {
        let d = tc.aim_turn(0.016, false);
        all = [all[0] + d[0], all[1] + d[1]];
    }
    all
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
    tc.update(1, to, false, false);
    assert!(turned(&mut tc)[0] < 0.0);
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
    tc.settings.arc.one_thumb = false;
    let aim = on(&tc, Part::Aim);
    tc.update(1, aim, true, false);
    assert_eq!(tc.poll_state().triggers, [0.0; 2]);
    tc.update(1, aim, false, true);
    assert_eq!(tc.poll_state().triggers, [1.0, 0.0]);
    assert_eq!(tc.poll_state().triggers, [0.0; 2]);
}

#[test]
fn one_thumb_places_and_breaks_on_the_aim() {
    let mut tc = controls(2412, 1084);
    let aim = on(&tc, Part::Aim);
    // A tap is the world's: the game hits what stands there, or uses what is held.
    tc.update(1, aim, true, false);
    tc.update(1, aim, false, true);
    assert_eq!(tc.take_tap(), Some(false));
    assert_eq!(tc.poll_state().triggers, [0.0; 2]);
    // Held still it breaks, and goes on while the view then turns; with food it eats.
    for food in [false, true] {
        tc.hold_uses_item = food;
        tc.update(2, aim, true, false);
        assert_eq!(tc.poll_state().triggers, [0.0; 2]);
        std::thread::sleep(HOLD_DELAY + Duration::from_millis(20));
        let held = if food { [1.0, 0.0] } else { [0.0, 1.0] };
        assert_eq!(tc.poll_state().triggers, held);
        let to = [aim[0] - 0.03, aim[1]];
        tc.update(2, to, false, false);
        assert!(turned(&mut tc)[0] < 0.0);
        assert_eq!(tc.poll_state().triggers, held);
        // Not even over a turn wedge does it let go.
        let left = on(&tc, Part::TurnLeft);
        tc.update(2, left, false, false);
        assert_eq!(tc.turn_rate(), 0.0);
        assert_eq!(tc.poll_state().triggers, held);
        tc.update(2, left, false, true);
        assert_eq!(tc.poll_state().triggers, [0.0; 2]);
        assert_eq!(tc.take_tap(), None);
    }
}

#[test]
fn the_wheel_is_one_touchpad_both_ways() {
    let mut tc = controls(2412, 1084);
    let (aim, right) = (on(&tc, Part::Aim), on(&tc, Part::TurnRight));
    tc.update(1, aim, true, false);
    tc.update(1, [aim[0], aim[1] - 0.02], false, false);
    assert_eq!(tc.turn_rate(), 0.0);
    tc.update(1, right, false, false);
    std::thread::sleep(Duration::from_millis(30));
    assert!(tc.turn_rate() > 0.0);
    // Turning, the finger still looks up and down.
    turned(&mut tc);
    tc.update(1, [right[0], right[1] + 0.02], false, false);
    let down = turned(&mut tc);
    assert!(down[0] == 0.0 && down[1] > 0.0);
    tc.update(1, aim, false, false);
    assert_eq!(tc.turn_rate(), 0.0);
    tc.update(1, [aim[0], aim[1] + 0.02], false, false);
    assert!(turned(&mut tc)[1] > 0.0);
}

#[test]
fn the_stick_s_thumb_slides_onto_jump_and_sprint_and_back() {
    let mut tc = controls(2412, 1084);
    let (jump, sprint) = (on(&tc, Part::Jump), on(&tc, Part::Sprint));
    let l = tc.arc_layout();
    let middle = [l.stick[0] / tc.aspect(), l.stick[1]];
    tc.update(1, middle, true, false);
    assert!(!tc.poll_state().held(Button::South));
    tc.update(1, jump, false, false);
    let state = tc.poll_state();
    assert!(state.held(Button::South) && state.left[1] > 0.5);
    tc.update(1, sprint, false, false);
    let state = tc.poll_state();
    assert!(!state.held(Button::South) && state.held(Button::LeftStick));
    tc.update(1, sprint, false, true);
    tc.clear();
    // Landed on Jump, then down onto the stick: it moves the player from there.
    tc.update(2, jump, true, false);
    assert!(tc.poll_state().held(Button::South));
    let up = [middle[0], middle[1] - l.stick_r * 0.8];
    tc.update(2, up, false, false);
    let state = tc.poll_state();
    assert!(!state.held(Button::South) && state.left[1] > 0.5);
    tc.update(2, up, false, true);
    assert_eq!(tc.poll_state(), PadState::default());
    // Off, the stick is only a stick.
    tc.settings.arc.slide = false;
    tc.update(3, middle, true, false);
    tc.update(3, jump, false, false);
    assert!(!tc.poll_state().held(Button::South));
}

#[test]
fn beside_the_wheel_the_screen_is_still_unless_the_player_wants_it() {
    let mut tc = controls(2412, 1084);
    for (whole, turns) in [(false, false), (true, true)] {
        tc.settings.arc.whole_screen = whole;
        tc.update(1, [0.5, 0.4], true, false);
        tc.update(1, [0.54, 0.4], false, false);
        assert_eq!(tc.update(1, [0.58, 0.4], false, false)[0] > 0.0, turns);
        tc.update(1, [0.58, 0.4], false, true);
        // So for the stick, away from its ring.
        let beside = [0.3, 0.5];
        tc.update(2, beside, true, false);
        assert_eq!(tc.move_anchor().is_some(), turns);
        tc.update(2, beside, false, true);
    }
}

#[test]
fn the_player_s_own_feel_is_kept_and_stays_in_bounds() {
    let mut s = Settings::default_mcpe();
    for row in FeelRow::ALL {
        for up in [true, false] {
            for _ in 0..40 {
                s.arc.change(row, up);
            }
            if let Some(v) = s.arc.percent(row) {
                assert!((0..=300).contains(&v), "{row:?} {v}");
            }
        }
    }
    s.arc = Feel {
        reach: 1.7,
        whole_screen: true,
        ..Feel::default()
    };
    let read: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(read.arc, s.arc);
    // The largest and the smallest stay on the screen, no wheel on the hotbar.
    for size in [0.7, 1.0] {
        let mut tc = controls(1920, 1080);
        tc.settings.arc.size = size;
        for x in [0.36, 0.5, 0.64] {
            assert_eq!(tc.arc_at([x, 0.96]), None);
        }
        for part in [Part::Jump, Part::Attack, Part::Inventory] {
            assert_eq!(tc.arc_at(on(&tc, part)), Some(part));
        }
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
    // `ARC_NO_PACK`: as a player sees it who left the Doge UI pack out.
    let packs: Vec<_> = (std::env::var("ARC_NO_PACK").is_err())
        .then(|| crate::packs::doge_ui::pack().unwrap())
        .into_iter()
        .collect();
    let atlas = HudAtlas::build(&crate::packs::resources(base, &packs).unwrap()).unwrap();
    let (w, h) = (2412u32, 1084u32);
    let mut tc = controls(w, h);
    if std::env::var("ARC_PAD").is_ok() {
        tc.settings.arc.pad = true;
    }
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

#[test]
fn reaching_for_jump_never_runs() {
    let mut tc = controls(2412, 1084);
    let l = tc.arc_layout();
    let middle = [l.stick[0] / tc.aspect(), l.stick[1]];
    let (jump, sprint) = (on(&tc, Part::Jump), on(&tc, Part::Sprint));
    let ways = |tc: &mut TouchControls, to: [f32; 2]| {
        tc.clear();
        tc.update(1, middle, true, false);
        let (mut ran, mut jumped) = (false, false);
        for i in 1..=60 {
            let k = i as f32 / 60.0;
            let p = [0, 1].map(|j| middle[j] + (to[j] - middle[j]) * k);
            tc.update(1, p, false, false);
            let s = tc.poll_state();
            ran |= s.held(Button::LeftStick);
            jumped |= s.held(Button::South);
        }
        (ran, jumped)
    };
    assert_eq!(ways(&mut tc, jump), (false, true));
    assert_eq!(ways(&mut tc, sprint), (true, false));
    // Without the slide the stick runs as in the other styles, pushed past its ring.
    tc.settings.arc.slide = false;
    assert_eq!(ways(&mut tc, jump), (true, false));
}

#[test]
fn kept_shapes_draw_the_same_and_follow_what_changes() {
    let mut atlas = HudAtlas::boot();
    // The style draws only with the pack's icons there; any place of the atlas does here.
    let place = *atlas.sprites.values().next().unwrap();
    for name in [
        "drop",
        "run_man",
        "up",
        "sneak",
        "use",
        "shield",
        "inventory",
    ] {
        let name = format!("doge/touch/{name}");
        atlas.sprites.insert(name.as_str().into(), place);
    }
    atlas.sprites.insert("sunrise/white".into(), place);
    let gui = crate::hud::GuiScale {
        requested: 0,
        unicode: false,
    };
    let drawn = |tc: &TouchControls| {
        let mut b = HudBatch::new([2412, 1084], gui);
        assert!(tc.draw_arc(&mut b, &atlas, 1.0));
        bytemuck::cast_slice::<_, u8>(&b.vertices).to_vec()
    };
    let mut tc = controls(2412, 1084);
    let still = drawn(&tc);
    assert_eq!(drawn(&tc), still);
    // A heavier style is felt on a phone: every vertex goes to the GPU each frame.
    let size = std::mem::size_of::<crate::hud::HudVertex>();
    assert!(still.len() / size < 13_000, "{}", still.len() / size);
    // A press, a moved thumb and another opacity show at once, and go again.
    let l = tc.arc_layout();
    let middle = [l.stick[0] / tc.aspect(), l.stick[1]];
    tc.update(1, middle, true, false);
    let held = drawn(&tc);
    assert_ne!(held, still);
    tc.update(1, [middle[0], middle[1] - 0.05], false, false);
    assert_ne!(drawn(&tc), held);
    tc.clear();
    assert_eq!(drawn(&tc), still);
    tc.settings.arc.opacity = 0.5;
    assert_ne!(drawn(&tc), still);
}

#[test]
fn the_wheel_and_the_rectangle_turn_a_quarter_from_the_middle_to_an_edge() {
    for (w, h) in [(2412, 1084), (1920, 1080), (2048, 1536)] {
        for pad in [false, true] {
            let mut tc = controls(w, h);
            tc.settings.arc.pad = pad;
            let half = tc.arc_layout().aim_extent() / 2.0;
            let a = tc.aspect();
            for way in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
                // Clear of the turn wedges, which take a finger over.
                let from = [0.5 * a, 0.45];
                let at = |k: f32| {
                    [
                        (from[0] + way[0] * half * k) / a,
                        from[1] + way[1] * half * k,
                    ]
                };
                tc.fingers.insert(
                    1,
                    (
                        Role::Aim {
                            start: at(0.0),
                            since: Instant::now(),
                            dragged: true,
                            held_use: false,
                            committed: false,
                        },
                        at(0.0),
                    ),
                );
                let mut all = [0.0; 2];
                for i in 1..=12 {
                    tc.update(1, at(i as f32 / 12.0), false, false);
                    let d = tc.aim_turn(1.0 / 60.0, false);
                    all = [all[0] + d[0], all[1] + d[1]];
                }
                tc.update(1, at(1.0), false, true);
                let rest = turned(&mut tc);
                let along = (all[0] + rest[0]) * way[0] + (all[1] + rest[1]) * way[1];
                let aside = (all[0] + rest[0]) * way[1] + (all[1] + rest[1]) * way[0];
                assert!(
                    (74.0..=92.0).contains(&along),
                    "{w}x{h} {pad} {way:?} {along}"
                );
                assert!(aside.abs() < 0.5, "{aside}");
            }
        }
    }
}

#[test]
fn the_rectangle_takes_the_wheels_place_and_nobody_elses() {
    for (w, h) in [(2412, 1084), (1920, 1080), (2560, 1600), (2048, 1536)] {
        for left in [false, true] {
            for size in [0.7, 1.0, 1.25] {
                let mut tc = controls(w, h);
                tc.settings.left_handed = left;
                tc.settings.arc.pad = true;
                tc.settings.arc.size = size;
                let l = tc.arc_layout();
                let [x, y, pw, ph] = l.pad.unwrap();
                assert!(x >= 0.0 && y >= 0.0 && x + pw <= tc.aspect() + 1e-3 && y + ph <= 0.91);
                assert!(
                    !l.wedges.iter().any(|(p, _)| {
                        matches!(p, Part::Aim | Part::TurnLeft | Part::TurnRight)
                    })
                );
                let at = |p: [f32; 2]| [p[0] / tc.aspect(), p[1]];
                assert_eq!(tc.arc_at(at([x + pw / 2.0, y + ph / 2.0])), Some(Part::Aim));
                for part in [
                    Part::Attack,
                    Part::Menu,
                    Part::Sprint,
                    Part::Jump,
                    Part::Tab,
                ] {
                    assert_eq!(
                        tc.arc_at(on(&tc, part)),
                        Some(part),
                        "{w}x{h} {left} {size}"
                    );
                }
                // The turns along its sides, left at the left on both hands, over nobody else.
                let [tl, tr] = [Part::TurnLeft, Part::TurnRight].map(|p| l.rect(p).unwrap());
                assert!(tl[0] + tl[2] <= x && tr[0] >= x + pw && tl[0] >= 0.0);
                assert!(tr[0] + tr[2] <= tc.aspect() + 1e-3);
                for (part, [x, y, w, h]) in [(Part::TurnLeft, tl), (Part::TurnRight, tr)] {
                    for q in [[x + w * 0.1, y + h * 0.1], [x + w * 0.9, y + h * 0.9]] {
                        assert_eq!(tc.arc_at(at(q)), Some(part), "{w}x{h} {left} {size}");
                        assert!(tc.arc_stick(at(q)).is_none());
                    }
                }
                assert!(tc.arc_stick(at(l.stick)).is_some());
                for x in [0.4, 0.5, 0.6] {
                    assert_eq!(tc.arc_at([x, 0.96]), None);
                }
            }
        }
    }
    // It places and breaks as the wheel's aim.
    let mut tc = controls(2412, 1084);
    tc.settings.arc.pad = true;
    let [x, y, w, h] = tc.arc_layout().pad.unwrap();
    let middle = [(x + w / 2.0) / tc.aspect(), y + h / 2.0];
    tc.update(1, middle, true, false);
    tc.update(1, middle, false, true);
    assert_eq!(tc.take_tap(), Some(false));
    // A finger that slides off its side keeps turning, and stops back on it.
    let [x, y, w, h] = tc.arc_layout().rect(Part::TurnRight).unwrap();
    let strip = [(x + w / 2.0) / tc.aspect(), y + h / 2.0];
    tc.update(1, middle, true, false);
    tc.update(1, [middle[0], middle[1] - 0.02], false, false);
    tc.update(1, strip, false, false);
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert!(tc.turn_rate() > 0.0);
    tc.update(1, middle, false, false);
    assert_eq!(tc.turn_rate(), 0.0);
}

#[test]
fn a_double_tap_on_a_turn_wedge_turns_round_and_a_single_one_does_not() {
    let mut tc = controls(2412, 1084);
    let (left, right) = (on(&tc, Part::TurnLeft), on(&tc, Part::TurnRight));
    let round = |tc: &mut TouchControls| (0..60).map(|_| tc.round_turn(0.016)).sum::<f32>();
    let tap = |tc: &mut TouchControls, at: [f32; 2]| {
        tc.update(1, at, true, false);
        tc.update(1, at, false, true);
    };
    tap(&mut tc, right);
    assert_eq!(round(&mut tc), 0.0);
    tap(&mut tc, right);
    assert!((round(&mut tc) - 180.0).abs() < 0.5);
    tap(&mut tc, left);
    tap(&mut tc, right);
    assert_eq!(round(&mut tc), 0.0);
    tc.clear();
    tc.settings.arc.round = false;
    tap(&mut tc, left);
    tap(&mut tc, left);
    assert_eq!(round(&mut tc), 0.0);
}

#[test]
fn a_button_missed_again_and_again_answers_there_and_takes_nothing_from_others() {
    for left in [false, true] {
        let mut tc = controls(2412, 1084);
        tc.settings.left_handed = left;
        let a = tc.aspect();
        let l = tc.arc_layout();
        let jump = on(&tc, Part::Jump);
        // Just past the wedge's outer edge, where nothing is.
        let (_, w) = l.wedges.iter().find(|(p, _)| *p == Part::Jump).unwrap();
        let far = (w.r[1] + 0.02) / ((w.r[0] + w.r[1]) / 2.0);
        let miss = [
            (l.stick[0] + (jump[0] * a - l.stick[0]) * far) / a,
            l.stick[1] + (jump[1] - l.stick[1]) * far,
        ];
        assert_eq!(tc.arc_at(miss), None);
        let press = |tc: &mut TouchControls, at: [f32; 2]| {
            tc.update(1, at, true, false);
            let jumps = tc.poll_state().held(Button::South);
            tc.update(1, at, false, true);
            tc.consume_ignored(1, true);
            tc.poll_state();
            jumps
        };
        // Once says nothing.
        assert!(!press(&mut tc, miss) && press(&mut tc, jump));
        assert!(tc.take_learned());
        assert!(!press(&mut tc, miss) && press(&mut tc, jump));
        let mut n = 2;
        while !press(&mut tc, miss) {
            press(&mut tc, jump);
            n += 1;
            assert!(n < 12, "never learned");
        }
        assert!(n >= 4, "learned after {n}");
        // Every place that was someone's still is, and the middle of the screen is no one's.
        let fresh = {
            let mut tc = controls(2412, 1084);
            tc.settings.left_handed = left;
            tc
        };
        for i in 0..80 {
            for j in 0..40 {
                let p = [i as f32 / 80.0, j as f32 / 40.0];
                assert_eq!(tc.arc_at(p), fresh.arc_at(p));
                assert_eq!(tc.control_at_point(p), fresh.control_at_point(p));
            }
        }
        assert!(!press(&mut tc, [0.5, 0.5]));
        // Kept in the file, for the other hand too, and forgotten when switched off.
        let kept: Settings =
            serde_json::from_str(&serde_json::to_string(&tc.settings).unwrap()).unwrap();
        assert_eq!(kept.arc, tc.settings.arc);
        tc.settings.arc.change(FeelRow::Learn, false);
        assert_eq!(tc.settings.arc.leans, Feel::default().leans);
        assert!(!press(&mut tc, miss));
        tc.settings.arc.change(FeelRow::Learn, true);
        assert!(!press(&mut tc, miss));
    }
}

#[test]
fn a_file_from_before_and_a_broken_one_give_a_usable_feel() {
    let mut old = serde_json::to_value(Settings::default_mcpe()).unwrap();
    old["arc"] = serde_json::json!({"slide": false, "aim": 1.5, "turn": 2.0});
    let old: Settings = serde_json::from_value(old).unwrap();
    assert_eq!(
        old.arc,
        Feel {
            slide: false,
            turn: 2.0,
            ..Feel::default()
        }
    );
    let wild = Feel {
        reach: f32::NAN,
        smooth: 9.0,
        leans: [[5.0, f32::INFINITY]; Part::COUNT],
        ..Feel::default()
    }
    .sane();
    assert_eq!(wild.reach, 1.0);
    assert_eq!(wild.smooth, 1.0);
    assert_eq!(wild.leans, Feel::default().leans);
}
