//! The framework's own checks, over screens recorded from a real client
//! (`tests/fixtures/`, written by `Client::keep`): they run in every gate,
//! with no window. Every layout check is shown to fire on a fault injected
//! into a recording, because a check that has only ever passed proves
//! nothing.
use crate::{
    layout::{Issue, Layout},
    screen::{
        Clip, ControlList, Reach, Rect, Screen, Target, at, card, in_hand, label, press, text,
    },
};
use serde_json::{Value, json};

const FRONT_PHONE: &str = include_str!("../tests/fixtures/front-phone.json");
const FRONT_LAPTOP: &str = include_str!("../tests/fixtures/front-laptop.json");
const DUEL: &str = include_str!("../tests/fixtures/duel-mulligan.json");
const CREATE: &str = include_str!("../tests/fixtures/create-table-laptop.json");

fn screen(recorded: &str) -> Screen {
    Screen::from_recording(recorded).expect("a recording")
}

#[test]
fn a_large_tile_does_not_claim_the_gap_above_a_phone_button() {
    let window = Rect::new(0., 0., 844., 390.);
    let back = Rect::new(125., 302., 123., 36.);
    let tile = Rect::new(184., 242., 154., 55.);
    assert_eq!(back.touched(&[tile], window), (123., 44.));
    let neighbour = Rect::new(184., 261., 154., 36.);
    assert_eq!(back.touched(&[neighbour], window), (123., 42.5));
}

#[test]
fn only_the_deck_warning_can_pulse_while_a_room_is_still() {
    let room = |alpha: f32, other: f32, x: u32| {
        Screen::new(
            json!({
                "lobby_controls": [{"press":"Room(DeckReasons(1))","at_x":15,"at_y":15,"w":30,"h":30}],
                "shell_nodes": [
                    {"t":"\u{f071}", "x":x, "y":5, "w":20, "h":20, "alpha":alpha},
                    {"t":"\u{f071}", "x":50, "y":5, "w":20, "h":20, "alpha":other}
                ]
            }),
            (1280., 720.),
        )
    };
    let still = room(1., 1., 5).fingerprint();
    assert_eq!(still, room(0.6, 1., 5).fingerprint());
    assert_ne!(still, room(1., 0.6, 5).fingerprint());
    assert_ne!(still, room(1., 1., 6).fingerprint());
}

#[test]
fn a_seats_warning_must_stay_on_its_own_edge() {
    let overlaps = |seat: u8, x: u32| {
        let room = Screen::new(
            json!({
                "lobby_controls": [
                    {"press":"Room(RoomDeckPicker(1))","at_x":120,"at_y":40,"w":200,"h":40},
                    {"press":format!("Room(DeckReasons({seat}))"),"at_x":x+15,"at_y":40,"w":30,"h":40}
                ],
                "shell_nodes": [
                    {"i":true,"x":20,"y":20,"w":200,"h":40},
                    {"i":true,"x":x,"y":20,"w":30,"h":40}
                ]
            }),
            (1280., 720.),
        );
        room.layout()
            .issues(&room)
            .iter()
            .any(|issue| matches!(issue, Issue::Overlap { .. }))
    };
    assert!(!overlaps(1, 20));
    assert!(overlaps(2, 20));
    assert!(overlaps(1, 105));
    assert!(overlaps(1, 10));
}

#[test]
fn controls_are_not_ready_under_the_arrival_cover_or_login_portal() {
    let at_rest = |destination: &str, entering: bool| {
        Screen::new(
            json!({
                "loading": {"destination": destination},
                "account": {"front_moving": false, "entrance_active": entering}
            }),
            (1280.0, 720.0),
        )
        .at_rest()
    };
    assert!(!at_rest("login", false));
    assert!(!at_rest("hidden", true));
    assert!(at_rest("hidden", false));
}

/// A recording with one edit made to its `/state`.
fn edited(recorded: &str, edit: impl FnOnce(&Screen, &mut Value)) -> Screen {
    let before = screen(recorded);
    let mut value: Value = serde_json::from_str(recorded).expect("JSON");
    edit(&before, &mut value["state"]);
    Screen::from_recording(&value.to_string()).expect("a recording")
}

/// The one pressable node a label names.
fn pressable(screen: &Screen, words: &str) -> usize {
    let found: Vec<usize> = (0..screen.nodes().len())
        .filter(|&i| screen.nodes()[i].pressable && screen.label_of(i) == words)
        .collect();
    assert_eq!(found.len(), 1, "{words:?}");
    found[0]
}

/// Moves a lobby node and everything under it (a node's index is its row in
/// `shell_nodes`, which comes first).
fn shift(screen: &Screen, state: &mut Value, node: usize, dx: f64, dy: f64) {
    for (i, _) in screen.subtree(node) {
        let row = &mut state["shell_nodes"][i];
        row["x"] = json!(row["x"].as_f64().unwrap() + dx);
        row["y"] = json!(row["y"].as_f64().unwrap() + dy);
    }
}

#[test]
fn a_notices_cross_is_found_among_the_chats_controls_alone() {
    let named = |chat: &str| {
        edited(FRONT_LAPTOP, |_, state| {
            state["lobby_controls"] = json!([
                {"press": "Close(9)", "at_x": 9, "at_y": 9, "w": 2, "h": 2}
            ]);
            state["chat"] = json!({"controls": [
                {"press": chat, "x": 1, "y": 1, "w": 2, "h": 2}
            ]});
        })
    };
    let one = named("Close(7)");
    assert_eq!(
        one.notice_cross().map(|c| c.press.as_str()),
        Some("Close(7)")
    );
    assert!(named("CloseUndo").notice_cross().is_none());
}

#[test]
fn the_tree_is_read_with_its_parents_its_roots_and_inherited_visibility() {
    for recorded in [FRONT_PHONE, FRONT_LAPTOP, DUEL, CREATE] {
        let screen = screen(recorded);
        assert!(!screen.nodes().is_empty());
        for node in screen.nodes() {
            match node.parent {
                None => assert_eq!(node.depth, 0),
                Some(parent) => {
                    assert_eq!(screen.nodes()[parent].depth + 1, node.depth);
                    assert!(!screen.nodes()[parent].hidden || node.hidden);
                }
            }
        }
    }
    let duel = screen(DUEL);
    assert!(duel.in_duel());
    assert!(duel.nodes().iter().any(|n| n.root.as_deref() == Some("ui")));
    // The table's prompt is read off the HUD; the loading veil's words are
    // still in the tree, hidden, and are not shown.
    duel.expect_shows("Keep this hand?").unwrap();
    assert!(
        duel.nodes()
            .iter()
            .any(|n| n.text.as_deref() == Some("One table. A new story."))
    );
    duel.expect_not_shown("One table. A new story.").unwrap();
    assert!(!screen(FRONT_LAPTOP).in_duel());
}

#[test]
fn a_control_is_the_same_place_by_its_press_and_by_its_label() {
    // Two lists the harness writes apart: the controls with their `Press`
    // and the tree with its words. A label is joined to its control here.
    let front = screen(FRONT_LAPTOP);
    let by_press = front.locate(&press("Front(PlayOffline)")).unwrap();
    assert_eq!(front.locate(&label("Play offline")).unwrap(), by_press);
    let words = front.locate(&text("Play offline")).unwrap();
    assert!(by_press.contains(&words, 0.5), "{by_press} holds {words}");
}

#[test]
fn an_icon_before_the_words_is_not_part_of_the_label() {
    // The lobby draws its buttons as an icon font glyph beside the words,
    // each its own text node: "\u{f04b}" then "Play the house".
    let front = edited(FRONT_LAPTOP, |_, state| {
        let nodes = state["shell_nodes"].as_array_mut().unwrap();
        let at = nodes.iter().position(|n| n["t"] == "Play offline").unwrap();
        let mut icon = nodes[at].clone();
        icon["t"] = Value::from("\u{f04b}");
        nodes.insert(at, icon);
    });
    let by_press = front.locate(&press("Front(PlayOffline)")).unwrap();
    assert_eq!(front.locate(&label("Play offline")).unwrap(), by_press);
    assert!(front.locate(&label("\u{f04b} Play offline")).is_err());
}

#[test]
fn a_target_that_is_missing_or_ambiguous_is_refused_with_the_alternatives() {
    let front = screen(FRONT_PHONE);
    let both = front
        .locate(&press("Front(About(true))"))
        .unwrap_err()
        .to_string();
    assert!(
        both.contains("ambiguous") && both.contains("2 matches"),
        "{both}"
    );
    let missing = front
        .locate(&press("Front(Nowhere)"))
        .unwrap_err()
        .to_string();
    assert!(missing.contains("Front(PlayOffline)"), "{missing}");
    let unlabelled = front.locate(&label("Play online")).unwrap_err().to_string();
    assert!(unlabelled.contains("\"Play offline\""), "{unlabelled}");
    assert!(front.locate(&Target::At(3.0, 4.0)).is_ok());
}

#[test]
fn the_production_gateway_s_card_cannot_be_clicked() {
    let front = screen(FRONT_PHONE);
    let row = front.control("Front(SelectGateway(0))").unwrap().rect;
    let (x, y) = row.centre();
    let refused = front.refuse_a_real_gateway(x, y).unwrap_err().to_string();
    assert!(refused.contains("production"), "{refused}");
    let (x, y) = front.locate(&label("Play offline")).unwrap().centre();
    assert!(front.refuse_a_real_gateway(x, y).is_ok());
    let leads = |kind: &str| {
        edited(FRONT_PHONE, |_, state| {
            state["account"]["gateways"] = json!([kind]);
        })
    };
    let (x, y) = row.centre();
    assert!(leads("official").refuse_a_real_gateway(x, y).is_err());
    assert!(leads("official").own_gateway().is_none());
    assert!(leads("other").refuse_a_real_gateway(x, y).is_ok());
    let own = leads("local");
    assert!(own.refuse_a_real_gateway(x, y).is_ok());
    assert_eq!(own.own_gateway().unwrap().press, "Front(SelectGateway(0))");
}

/// The header's menu leads to the account's other gateways, and to production
/// no more than the front door does.
#[test]
fn the_production_gateway_cannot_be_reached_from_the_header() {
    let menu = |kinds: Value| {
        edited(FRONT_PHONE, |_, state| {
            state["account"]["gateways"] = kinds;
            state["lobby_controls"]
                .as_array_mut()
                .expect("the controls")
                .push(json!({
                    "at_x": 700.0, "at_y": 60.0, "w": 200.0, "h": 40.0,
                    "entity": 90_001, "duel_exit": false,
                    "press": "Header(ToGateway(1))",
                }));
        })
    };
    for kinds in [json!(["local", "official"]), json!(["local"]), Value::Null] {
        let refused = menu(kinds.clone()).refuse_a_real_gateway(700.0, 60.0);
        let refused = refused.expect_err("it leads to production").to_string();
        assert!(
            refused.contains("Header(ToGateway(1))"),
            "{kinds}: {refused}"
        );
    }
    for own in ["local", "other"] {
        let menu = menu(json!(["official", own]));
        assert!(menu.refuse_a_real_gateway(700.0, 60.0).is_ok(), "{own}");
    }
}

#[test]
fn at_the_table_a_card_a_button_and_the_cursor_are_read() {
    let duel = screen(DUEL);
    let hand: Vec<&str> = duel.cards_in("hand").map(|c| c.name.as_str()).collect();
    assert_eq!(hand.len(), 7, "{hand:?}");
    assert!(duel.locate(&in_hand(hand[0])).is_ok());
    assert!(duel.locate(&card("General Tazri")).is_ok());
    assert!(duel.locate(&in_hand("General Tazri")).is_err());
    let keep = duel.control("Keep").unwrap();
    assert_eq!(keep.list, ControlList::Table);
    assert_eq!(duel.locate(&press("Keep")).unwrap(), keep.rect);
    assert_eq!(duel.hovered(), None);
    let moved = edited(DUEL, |_, state| state["hovered"] = json!("ObjectId(79#0)"));
    assert_eq!(moved.hovered(), Some(79));
}

#[test]
fn the_recorded_screens_have_no_layout_issue() {
    for recorded in [FRONT_PHONE, FRONT_LAPTOP, DUEL, CREATE] {
        let screen = screen(recorded);
        screen.expect_layout_ok().unwrap();
    }
}

#[test]
fn a_control_pushed_out_of_the_window_is_cut_off() {
    let moved = edited(FRONT_LAPTOP, |before, state| {
        let node = pressable(before, "Play offline");
        shift(before, state, node, 1000.0, 0.0);
    });
    let issues = moved.layout().issues(&moved);
    assert!(
        issues
            .iter()
            .any(|i| matches!(i, Issue::CutOff { label, .. } if label == "Play offline")),
        "{issues:?}"
    );
}

#[test]
fn a_control_scrolled_down_its_list_is_not_misplaced_but_sideways_it_is_cut() {
    // The front door's panel scrolls down (`cy: scroll`) and not across.
    let down = edited(FRONT_LAPTOP, |before, state| {
        let node = pressable(before, "Play offline");
        shift(before, state, node, 0.0, 2000.0);
    });
    let node = pressable(&down, "Play offline");
    assert!(down.scrolled_away(node));
    assert_eq!(down.layout().issues(&down), []);
    let across = edited(FRONT_LAPTOP, |before, state| {
        let node = pressable(before, "Play offline");
        shift(before, state, node, 1000.0, 2000.0);
    });
    let node = pressable(&across, "Play offline");
    assert!(matches!(across.clipped_by(node), Some((_, Clip::Cut))));
}

/// The Create-table sheet's scrolling body: the deepest box that scrolls
/// down and holds Adjust.
fn sheet_body(sheet: &Screen) -> usize {
    let adjust = pressable(sheet, "Adjust");
    (0..adjust)
        .rev()
        .find(|&i| sheet.nodes()[i].clip_y == Some(Clip::Scroll) && sheet.is_within(adjust, i))
        .expect("the sheet's body scrolls")
}

/// The Create-table sheet with Adjust two pixels below its body's fold, as
/// it stood at 1440 × 900 on 04.12.2026 (the assistant's button atop the
/// form had pushed it there): its middle lay under the footer, a pixel
/// above Open table, and a click there pressed nothing (`loop_rule_picker`).
/// It is scrolled to first.
#[test]
fn a_control_below_the_fold_is_scrolled_into_view_before_it_is_pressed() {
    let sheet = edited(CREATE, |before, state| {
        let adjust = pressable(before, "Adjust");
        let fold = before.nodes()[sheet_body(before)].rect.bottom();
        let rect = before.nodes()[adjust].rect;
        shift(before, state, adjust, 0.0, f64::from(fold - 2.0 - rect.y));
    });
    let (adjust, reach) = sheet.reach(&label("Adjust")).unwrap();
    let Reach::Scroll { over, by } = reach else {
        panic!("Adjust is below the fold: {reach:?}");
    };
    let body = sheet.nodes()[sheet_body(&sheet)].rect;
    assert_eq!(over, body, "the wheel turns over the sheet's body");
    let (x, y) = adjust.centre();
    assert!(!over.holds(x, y), "its middle is out of the body");
    assert!(by > 0.0, "the content moves up");
    let moved = Rect::new(adjust.x, adjust.y - by, adjust.w, adjust.h);
    assert!(over.contains(&moved, 0.0), "{over} holds {moved}");

    // What is in view, and a point, need nothing.
    for target in [press("Play(Open)"), press("Play(CreateTable)"), at(x, y)] {
        assert_eq!(sheet.reach(&target).unwrap().1, Reach::InView, "{target}");
    }
}

#[test]
fn a_control_above_the_fold_is_scrolled_back_to() {
    let sheet = edited(CREATE, |before, state| {
        let adjust = pressable(before, "Adjust");
        let top = before.nodes()[sheet_body(before)].rect.y;
        let rect = before.nodes()[adjust].rect;
        shift(
            before,
            state,
            adjust,
            0.0,
            f64::from(top - rect.bottom() - 10.0),
        );
    });
    let (adjust, reach) = sheet.reach(&label("Adjust")).unwrap();
    let Reach::Scroll { over, by } = reach else {
        panic!("Adjust is above the fold: {reach:?}");
    };
    assert!(by < 0.0, "the content moves down");
    let moved = Rect::new(adjust.x, adjust.y - by, adjust.w, adjust.h);
    assert!(over.contains(&moved, 0.0), "{over} holds {moved}");
}

#[test]
fn a_middle_no_wheel_brings_back_is_refused() {
    // The body clips instead of scrolling.
    let cut = edited(CREATE, |before, state| {
        state["shell_nodes"][sheet_body(before)]["cy"] = json!("cut");
    });
    let refused = cut.reach(&label("Adjust")).unwrap_err().to_string();
    assert!(refused.contains("cuts its middle off"), "{refused}");
    // The body scrolls sideways too, and Adjust lies past its right edge.
    let across = edited(CREATE, |before, state| {
        let body = sheet_body(before);
        state["shell_nodes"][body]["cx"] = json!("scroll");
        let adjust = pressable(before, "Adjust");
        let right = before.nodes()[body].rect.right();
        let rect = before.nodes()[adjust].rect;
        shift(
            before,
            state,
            adjust,
            f64::from(right - rect.x + 10.0),
            -200.0,
        );
    });
    let refused = across.reach(&label("Adjust")).unwrap_err().to_string();
    assert!(refused.contains("off sideways"), "{refused}");
}

#[test]
fn a_table_button_out_of_the_window_is_found() {
    let moved = edited(DUEL, |_, state| {
        for button in state["buttons"].as_array_mut().unwrap() {
            if button["label"] == "Keep" {
                button["at_x"] = json!(5000.0);
            }
        }
    });
    let issues = moved.layout().issues(&moved);
    assert!(
        issues
            .iter()
            .any(|i| matches!(i, Issue::OutOfWindow { label, .. } if label == "Keep")),
        "{issues:?}"
    );
}

#[test]
fn a_text_wider_than_its_box_overflows() {
    for recorded in [FRONT_LAPTOP, DUEL] {
        let wide = edited(recorded, |before, state| {
            let at = before
                .nodes()
                .iter()
                .position(|n| !n.hidden && n.text_size.is_some_and(|(w, _)| w > 20.0))
                .unwrap();
            let (key, at) = if at < state["shell_nodes"].as_array().unwrap().len() {
                ("shell_nodes", at)
            } else {
                (
                    "ui_nodes",
                    at - state["shell_nodes"].as_array().unwrap().len(),
                )
            };
            let row = &mut state[key][at];
            row["tw"] = json!(row["w"].as_f64().unwrap() + 40.0);
        });
        let issues = wide.layout().issues(&wide);
        assert!(
            issues
                .iter()
                .any(|i| matches!(i, Issue::TextOverflow { .. })),
            "{issues:?}"
        );
        let allowed = Layout::desktop().may_overflow(match &issues[0] {
            Issue::TextOverflow { text, .. } => text,
            other => panic!("{other}"),
        });
        assert_eq!(allowed.issues(&wide), []);
    }
}

#[test]
fn two_controls_on_one_spot_overlap() {
    let stacked = edited(FRONT_LAPTOP, |before, state| {
        let about = pressable(before, "About");
        let offline = pressable(before, "Play offline");
        let (from, to) = (before.nodes()[about].rect, before.nodes()[offline].rect);
        shift(
            before,
            state,
            about,
            f64::from(to.x - from.x),
            f64::from(to.y - from.y),
        );
    });
    let issues = stacked.layout().issues(&stacked);
    assert!(
        issues.iter().any(|i| matches!(i, Issue::Overlap { .. })),
        "{issues:?}"
    );
    assert_eq!(
        stacked.layout().ignoring("About").issues(&stacked),
        [],
        "an ignored label is skipped by every check"
    );
}

/// A modal over the screen: its shade (a pressable node over the whole
/// window) and two buttons, one where "Play offline" lies under it, the
/// other beside it or, `overlapping`, on top of it.
fn under_a_modal(overlapping: bool) -> Screen {
    edited(FRONT_LAPTOP, |before, state| {
        let under = before.nodes()[pressable(before, "Play offline")].rect;
        let window = before.window();
        // In the window's corner, clear of everything; or on the Cancel.
        let (x, y, w, h) = if overlapping {
            (under.x + 10.0, under.y, under.w, under.h)
        } else {
            (20.0, 20.0, 100.0, 30.0)
        };
        let rows = state["shell_nodes"].as_array_mut().expect("rows");
        rows.push(json!({"d":0,"r":"modal","x":0.0,"y":0.0,"w":window.w,"h":window.h,"i":true}));
        rows.push(
            json!({"d":1,"x":under.x,"y":under.y,"w":under.w,"h":under.h,"i":true,"t":"Cancel"}),
        );
        rows.push(json!({"d":1,"x":x,"y":y,"w":w,"h":h,"i":true,"t":"Sign in"}));
    })
}

#[test]
fn under_a_modal_s_shade_only_the_modal_is_checked() {
    let modal = under_a_modal(false);
    assert_eq!(
        modal.layout().issues(&modal),
        [],
        "the shade and the modal's button over the screen are no overlap"
    );
    let faulty = under_a_modal(true);
    let issues = faulty.layout().issues(&faulty);
    assert!(
        issues.iter().any(|issue| matches!(
            issue,
            Issue::Overlap { first, second, .. }
                if first == "Cancel" && second == "Sign in"
        )),
        "a fault in the modal is still found: {issues:?}"
    );
    assert_eq!(issues.len(), 1, "and only it: {issues:?}");
}

/// A bare scrim over the window (a menu's, the menu beside it) is no
/// modal: the screen under it is still checked, so a fault there is found.
#[test]
fn a_bare_scrim_hides_nothing_from_the_checks() {
    let stacked = edited(FRONT_LAPTOP, |before, state| {
        let about = pressable(before, "About");
        let offline = pressable(before, "Play offline");
        let (from, to) = (before.nodes()[about].rect, before.nodes()[offline].rect);
        shift(
            before,
            state,
            about,
            f64::from(to.x - from.x),
            f64::from(to.y - from.y),
        );
        let window = before.window();
        let rows = state["shell_nodes"].as_array_mut().expect("rows");
        rows.push(json!({"d":0,"r":"scrim","x":0.0,"y":0.0,"w":window.w,"h":window.h,"i":true}));
    });
    let issues = stacked.layout().issues(&stacked);
    assert!(
        issues.iter().any(|issue| matches!(
            issue,
            Issue::Overlap { first, second, .. }
                if (first.contains("About") && second.contains("Play offline"))
                    || (first.contains("Play offline") && second.contains("About"))
        )),
        "the two controls under the scrim still overlap: {issues:?}"
    );
}

#[test]
fn small_targets_are_a_touch_check_only() {
    let phone = screen(FRONT_PHONE);
    let touch = Layout::touch().issues(&phone);
    assert!(
        touch
            .iter()
            .any(|i| matches!(i, Issue::SmallTarget { label, .. } if label == "Play offline")),
        "{touch:?}"
    );
    assert_eq!(Layout::desktop().issues(&phone), []);
}

#[test]
fn a_recording_round_trips() {
    let front = screen(FRONT_PHONE);
    let again = Screen::from_recording(&front.recording().to_string()).unwrap();
    assert_eq!(again.nodes(), front.nodes());
    assert_eq!(again.controls(), front.controls());
    assert!(again.is_at(crate::Viewport::PHONE));
    assert!(!again.is_at(crate::Viewport::LAPTOP));
}
