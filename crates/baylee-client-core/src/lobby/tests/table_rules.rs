//! What a table holds a deck to, as its host changes it and every player
//! reads it.

use super::*;
use crate::lobby::play::{Kind, TableDraft};
use crate::lobby::tablerules::{BansChoice, RulesPress, bans_words, line, lists_for};
use baylee_cardtext::{BansFrom, ListRow, RulesPick};
use baylee_core::preset::{TableFormat, TableMode};
use serde_json::{Value, json};

fn rows() -> Vec<ListRow> {
    let row = |id: &str, name: &str, format: &str, builtin: bool| ListRow {
        id: id.to_string(),
        name: name.to_string(),
        format: format.to_string(),
        builtin,
        mine: !builtin,
        version: 1,
        updated_at: 0,
        cards: 0,
        indices: Vec::new(),
    };
    vec![
        row("o1", "modern", "modern", true),
        row("h1", "House rules", "freeform", false),
        row("m1", "No rings", "modern", false),
    ]
}

/// A lobby whose player hosts a waiting table with these `rules`.
fn hosting(rules: &Value) -> Lobby {
    let mut lobby = seated_lobby();
    lobby.builder.set_lists(rows(), Lang::En);
    lobby.awaiting = Some(SeatHandover {
        game_id: "g1".to_string(),
        ..SeatHandover::default()
    });
    let game: GameSummary = serde_json::from_value(json!({
        "id": "g1", "name": "Ours", "state": "open", "yours": true, "rules": rules,
        "seats": [{"seat": 0, "taken": true, "player": "Alice", "host": true, "you": true}, {"seat": 1, "taken": false}]
    }))
    .expect("a table");
    lobby.games = vec![game];
    lobby.sync_room_edit();
    lobby.busy = false;
    lobby
}

const OPEN: &str = r#"{"terms":{"bans":"format","strict":false}}"#;

fn open() -> Value {
    serde_json::from_str(OPEN).expect("rules")
}

#[test]
fn a_room_keeps_the_last_person_even_across_a_gap() {
    let mut lobby = hosting(&open());
    let seats = &mut lobby.games[0].seats;
    seats.resize_with(7, GameSeat::default);
    seats[4].taken = true;
    seats[4].seat = 4;
    seats[5].taken = true;
    seats[5].delegated_by = Some("Host".into());
    seats[5].seat = 5;
    seats[6].kind = SeatKind::Ai;
    seats[6].taken = true;
    seats[6].seat = 6;
    lobby.drop_room_draft();
    let mut draft = lobby.room_as_draft().unwrap();
    draft.seat(4);
    assert!(lobby.apply_table(&draft).is_none());
    assert_eq!(lobby.room_draft().unwrap().chairs, 7);
    draft.seat(5);
    assert!(lobby.apply_table(&draft).is_some());
}

fn format(key: &str) -> RulesPress {
    RulesPress::Format(key.to_string())
}

#[test]
fn a_host_picks_formats_lists_and_whether_they_must_be_kept() {
    let mut draft = TableDraft::default();
    let mut press = |one: RulesPress| assert!(draft.press_rules(&one, &rows()));
    press(format("modern"));
    press(format("commander"));
    press(RulesPress::Bans(Some("modern".into()), BansChoice::List(2)));
    press(RulesPress::Bans(None, BansChoice::None));
    press(RulesPress::Strict(true));
    assert_eq!(
        serde_json::to_value(&draft.rules).expect("wire"),
        json!({
            "formats": [{"format": "modern", "bans": "list", "list_id": "m1"},
                        {"format": "commander"}],
            "bans": "none", "strict": true
        })
    );
    // With one format left its list is the table's: nobody sees a second row.
    assert!(draft.press_rules(&format("commander"), &rows()));
    assert_eq!(draft.rules.bans, BansFrom::List);
    assert_eq!(draft.rules.list_id.as_deref(), Some("m1"));
    assert_eq!(draft.rules.formats[0].bans, None);
}

#[test]
fn a_ninth_format_is_not_taken() {
    let mut draft = TableDraft::default();
    for n in 0..8 {
        assert!(draft.press_rules(&format(&format!("f{n}")), &[]));
    }
    assert!(!draft.press_rules(&format("f8"), &[]));
    assert_eq!(draft.rules.formats.len(), 8);
    assert!(
        draft.press_rules(&format("f0"), &[]),
        "one out is always on"
    );
}

#[test]
fn any_format_keeps_the_rest_of_the_draft() {
    let mut draft = TableDraft::default();
    draft.modes.switch(TableMode::FiveLands, true);
    draft.seat(3);
    assert!(draft.press_rules(&RulesPress::AnyFormat, &[]));
    assert_eq!(draft.setup().format, TableFormat::Mixed);
    assert!(draft.setup().modes.five_lands, "the lands stay");
    assert_eq!(draft.players, 3);
    assert!(draft.press_rules(&RulesPress::ByHost, &[]));
    assert_eq!(draft.setup().format, TableFormat::Host);
}

#[test]
fn the_line_names_formats_bans_and_the_switch() {
    let said = |rules: Value| {
        let rules: TableRules = serde_json::from_value(rules).expect("rules");
        line(Lang::En, &rules.all())
    };
    assert_eq!(said(open()), "Ban list: Official · Only a warning");
    let two = json!({"terms": {
        "formats": [{"format": "modern", "bans": "list", "list": {"builtin": false}},
                    {"format": "pauper", "bans": "none"}],
        "bans": "format", "strict": true
    }});
    assert_eq!(
        said(two),
        "Modern, Pauper · Ban list: Modern: the host's own, Pauper: None · Must be kept"
    );
    // One name where it is the same for all.
    let one = json!({"formats": [{"format": "modern"}, {"format": "pauper"}],
                     "bans": "list", "list": {"builtin": false, "name": "House rules"}});
    let one = serde_json::from_value(one).expect("terms");
    assert_eq!(bans_words(Lang::En, &one), "House rules");
}

#[test]
fn an_older_gateways_two_fields_read_as_the_same_rules() {
    let read = |rules: Value| -> TableRules { serde_json::from_value(rules).expect("rules") };
    let official = read(json!({"format": "modern", "list": {"builtin": true, "name": "modern"}}));
    assert!(!official.full());
    assert_eq!(
        serde_json::to_value(official.pick()).expect("wire"),
        json!({"formats": [{"format": "modern"}], "bans": "format", "strict": true})
    );
    let own = read(json!({"format": "freeform", "list": {"builtin": false}}));
    assert_eq!(own.all().bans, BansFrom::List);
    assert!(own.all().strict);
    assert!(read(json!({})).all().is_open());
}

#[test]
fn a_room_is_asked_for_what_its_gateway_can_hold() {
    let asked = |rules: &Value, pick: Value| {
        let mut lobby = hosting(rules);
        let pick: RulesPick = serde_json::from_value(pick).expect("a pick");
        let request = lobby.choose_room_rules("g1", pick);
        (request, lobby.status().to_string())
    };
    let warn = json!({"formats": [{"format": "modern"}], "strict": false});
    let (request, _) = asked(&open(), warn.clone());
    assert!(
        matches!(request, Some(LobbyRequest::ChooseRoomRules { rules, .. })
        if rules.formats.len() == 1 && !rules.strict)
    );
    // An older gateway would read the new body as "no list".
    let old = json!({});
    let (request, said) = asked(&old, warn);
    assert_eq!(request, None);
    assert_eq!(said, Phrase::RulesOlderGateway.text(Lang::En));
    let list = |list: Option<&str>| {
        Some(LobbyRequest::ChooseRoomList {
            game_id: "g1".to_string(),
            list_id: list.map(str::to_string),
        })
    };
    let modern = json!({"formats": [{"format": "modern"}], "strict": true});
    assert_eq!(asked(&old, modern).0, list(Some("o1")));
    let house = json!({"bans": "list", "list_id": "h1", "strict": true});
    assert_eq!(asked(&old, house).0, list(Some("h1")));
    assert_eq!(asked(&old, json!({})).0, list(None));
}

#[test]
fn a_new_tables_rules_follow_its_setup() {
    let mut lobby = seated_lobby();
    let draft = TableDraft::with_decks("modern");
    assert!(lobby.open_table(&draft).is_some());
    assert_eq!(lobby.take_pending_setup(), None, "no room yet");
    let room = hosting(&open());
    lobby.games = room.games;
    lobby.awaiting = room.awaiting;
    lobby.sync_room_edit();
    lobby.busy = false;
    let first = lobby.take_pending_setup();
    assert!(matches!(first, Some(LobbyRequest::ConfigureRoom { .. })));
    assert_eq!(lobby.take_pending_setup(), None, "one at a time");
    lobby.busy = false;
    let second = lobby.take_pending_setup();
    assert!(
        matches!(second, Some(LobbyRequest::ChooseRoomRules { rules, .. })
        if rules.formats[0].format == "modern")
    );
    lobby.busy = false;
    assert_eq!(lobby.take_pending_setup(), None);
}

/// The gateway refused the new table: the room the player hosts already, or
/// opens next, is not changed to its rules.
#[test]
fn a_refused_table_leaves_no_rules_for_another_room() {
    let mut lobby = seated_lobby();
    let mut draft = TableDraft::with_decks("modern");
    draft.play(Kind::Teams);
    assert!(lobby.open_table(&draft).is_some());
    lobby.apply(LobbyEvent::Failed("no".into()));
    let room = hosting(&open());
    lobby.games = room.games;
    lobby.awaiting = room.awaiting;
    lobby.sync_room_edit();
    lobby.busy = false;
    assert_eq!(lobby.take_pending_setup(), None);
    assert!(!lobby.room_dirty());
}

#[test]
fn the_rooms_sheet_begins_at_its_rules_and_sends_only_a_change() {
    let mut lobby = hosting(&json!({"terms": {
        "formats": [{"format": "modern"}],
        "bans": "list", "list": {"id": "gone", "builtin": false, "name": "Old host's"},
        "strict": true
    }}));
    let mut draft = lobby.room_as_draft().expect("the host's");
    assert_eq!(draft.rules.list_id.as_deref(), Some("gone"));
    assert!(lobby.draft_rules_line(&draft).contains("Old host's"));
    assert!(lobby.apply_table(&draft).is_some());
    lobby.busy = false;
    assert_eq!(lobby.take_pending_setup(), None, "the rules are the same");
    assert!(draft.press_rules(&RulesPress::Strict(false), &[]));
    let asked = lobby.apply_rules(&draft);
    assert!(
        matches!(asked, Some(LobbyRequest::ChooseRoomRules { rules, .. })
        if rules.list_id.as_deref() == Some("gone") && !rules.strict)
    );
}

#[test]
fn a_format_is_offered_the_lists_that_can_hold_for_it() {
    let rows = rows();
    let names = |format: Option<&'static str>| -> Vec<String> {
        lists_for(&rows, format)
            .map(|(_, list)| list.name.clone())
            .collect()
    };
    assert_eq!(names(Some("modern")), ["House rules", "No rings"]);
    assert_eq!(names(Some("pauper")), ["House rules"]);
    assert_eq!(names(None), ["House rules", "No rings"]);
}

#[test]
fn one_list_for_the_room_replaces_what_each_format_had() {
    let mut draft = TableDraft::default();
    for key in ["modern", "legacy"] {
        assert!(draft.press_rules(&format(key), &rows()));
    }
    let own = RulesPress::Bans(Some("legacy".into()), BansChoice::None);
    assert!(draft.press_rules(&own, &rows()));
    // An own list for a format the table admits holds for all of them.
    draft.hold_to(Some(&rows()[2]));
    assert_eq!(draft.rules.formats.len(), 2);
    assert_eq!(draft.rules.formats[1].bans, None);
    assert_eq!(draft.rules.list_id.as_deref(), Some("m1"));
    assert!(draft.rules.strict);
    // An official one is its format, and none turns no deck away.
    draft.hold_to(Some(&rows()[0]));
    assert_eq!(
        serde_json::to_value(&draft.rules).expect("wire"),
        json!({"formats": [{"format": "modern"}], "bans": "format", "strict": true})
    );
    draft.hold_to(None);
    assert_eq!(draft.rules.bans, BansFrom::None);
    assert!(!draft.rules.strict);
}

/// Teams are no field of a room's setup, so the page deals them chair by
/// chair once its room is open, and reads them back for **Edit rules**.
#[test]
fn a_new_tables_teams_follow_its_rules() {
    let mut lobby = seated_lobby();
    let mut draft = TableDraft::with_decks("modern");
    draft.play(Kind::Teams);
    assert!(lobby.open_table(&draft).is_some());
    let mut room = hosting(&open());
    room.games[0].seats.resize_with(4, GameSeat::default);
    for (seat, at) in room.games[0].seats.iter_mut().zip(0..) {
        seat.seat = at;
    }
    room.games[0].seats[1].team = Some(1);
    lobby.games = room.games;
    lobby.awaiting = room.awaiting;
    lobby.sync_room_edit();
    let mut asked = Vec::new();
    for _ in 0..8 {
        lobby.busy = false;
        match lobby.take_pending_setup() {
            Some(LobbyRequest::SetSeat { seat, team, .. }) => {
                let team = team.expect("a side");
                asked.push((seat, team));
                lobby.games[0].seats[seat as usize].team = Some(team);
            }
            Some(_) => assert!(asked.is_empty(), "the rules go first"),
            None => break,
        }
    }
    assert_eq!(
        asked,
        [(3, 2), (2, 2), (0, 1)],
        "the second sat right already"
    );
    lobby.busy = false;
    let now = lobby.room_as_draft().expect("the host's");
    assert_eq!((now.kind, now.teams, now.players), (Kind::Teams, 2, 4));
    // Teams arranged by hand stay as long as the page divides nothing anew.
    assert!(lobby.apply_table(&now).is_some());
    lobby.busy = false;
    assert_eq!(lobby.take_pending_setup(), None);
    let mut alone = now;
    alone.play(Kind::FreeForAll);
    assert!(lobby.apply_table(&alone).is_some());
    lobby.busy = false;
    assert!(matches!(
        lobby.take_pending_setup(),
        Some(LobbyRequest::SetSeat { team: Some(0), .. })
    ));
}

/// A gateway takes a type with a name of its own only while no chair is on a
/// team, so the teams go before the rules do.
#[test]
fn a_room_leaves_its_teams_before_it_plays_a_named_type() {
    for (kind, chairs) in [(Kind::Star, 5), (Kind::Hidden, 4), (Kind::Emperor, 6)] {
        let mut lobby = seated_lobby();
        let mut room = hosting(&open());
        let seats = &mut room.games[0].seats;
        seats.resize_with(6, GameSeat::default);
        for (seat, at) in seats.iter_mut().zip(0..) {
            seat.seat = at;
            seat.team = Some(if at < 3 { 1 } else { 2 });
        }
        lobby.games = room.games;
        lobby.awaiting = room.awaiting;
        lobby.sync_room_edit();
        let mut draft = lobby.room_as_draft().expect("the host's");
        assert_eq!(draft.kind, Kind::Teams);
        draft.play(kind);
        assert_eq!(draft.players, if kind == Kind::Hidden { 6 } else { chairs });
        draft.seat(chairs);
        let mut asked = lobby.apply_table(&draft);
        let mut left = 0;
        while let Some(LobbyRequest::SetSeat { seat, team, .. }) = asked {
            assert_eq!(team, Some(0), "{kind:?}");
            lobby.games[0].seats[seat as usize].team = None;
            left += 1;
            lobby.busy = false;
            asked = lobby.take_pending_setup();
        }
        assert_eq!(left, chairs, "{kind:?}");
        let Some(LobbyRequest::ConfigureRoom { update, .. }) = asked else {
            panic!("{kind:?}: {asked:?}");
        };
        assert_eq!(
            (update.chairs, &update.setup.game_type),
            (chairs, &draft.setup().game_type)
        );
        lobby.busy = false;
        assert_eq!(lobby.take_pending_setup(), None, "{kind:?}");
    }
}

/// A type and a mode are offered where the gateway names them and nowhere
/// else, and a draft that wished for more gives it up.
#[test]
fn a_type_and_a_mode_are_offered_only_where_the_gateway_names_them() {
    use crate::lobby::gateway_info::GatewayInfo;
    let says = |more: &str| {
        let body = format!(r#"{{"protocol_version":1,"view_version":1{more}}}"#);
        GatewayInfo::read(body.as_bytes()).expect("an answer").hosts
    };
    let shown = |lobby: &Lobby| {
        let hosts = lobby.hosts();
        let kinds = crate::lobby::play::kinds::KINDS.iter();
        let kinds: Vec<Kind> = kinds
            .filter(|r| r.offered(&hosts))
            .map(|r| r.kind)
            .collect();
        let modes = TableMode::ALL.into_iter().filter(|mode| hosts.adds(*mode));
        (kinds, modes.collect::<Vec<_>>())
    };
    let ordinary = vec![Kind::FreeForAll, Kind::Teams, Kind::Giant];
    let mut lobby = seated_lobby();
    assert_eq!(shown(&lobby), (ordinary.clone(), vec![]));
    assert!(!lobby.set_hosts(says("")), "an older one says nothing new");
    let named = r#","game_types":["Duel","FreeForAll","Star","Later"],
        "table_modes":{"five_lands":true}"#;
    assert!(lobby.set_hosts(says(named)));
    let few = vec![Kind::FreeForAll, Kind::Star];
    assert_eq!(shown(&lobby), (few, vec![TableMode::FiveLands]));
    // What no build could mean is nothing, and the rest of it still counts.
    lobby.set_hosts(says(r#","game_types":7,"table_modes":"all""#));
    assert_eq!(shown(&lobby), (vec![], vec![]));
    let all = r#","game_types":["Duel","FreeForAll","Teams","TwoHeadedGiant","Star","Traitor"],
        "table_modes":{"planechase":{"sets":["First2009"]},"five_lands":true}"#;
    lobby.set_hosts(says(all));
    let mut draft = TableDraft::of(Kind::Traitor);
    draft.play(Kind::Teams);
    draft.modes.switch(TableMode::Planechase, true);
    draft.modes.switch(TableMode::FiveLands, true);
    draft.only(&lobby.hosts());
    assert_eq!(draft.kind, Kind::Teams);
    assert_eq!(draft.modes.each().count(), 2);
    draft.only(&says(named));
    assert_eq!(draft.kind, Kind::FreeForAll);
    assert_eq!(
        draft.modes.each().collect::<Vec<_>>(),
        [TableMode::FiveLands]
    );
}

/// A Traitor table comes back from the room as it was sent: the Baron at
/// twice the life unless the host said otherwise, and the truce.
#[test]
fn a_traitors_settings_go_to_the_room_and_come_back() {
    let mut draft = TableDraft::of(Kind::Traitor);
    assert_eq!(
        (draft.life, draft.baron_life(), draft.own.truce),
        (40, 80, 3)
    );
    for (baron, truce) in [(None, 3), (Some(75), 0)] {
        draft.own.baron = baron;
        draft.own.truce = truce;
        let setup = draft.setup();
        assert_eq!(setup.validate(draft.players), Ok(()));
        let back = TableDraft::of_room(&setup, draft.players, 0, draft.rules.clone());
        assert_eq!(back, draft);
    }
}

/// A waiting table is said as it stands, teams the host arranged by hand
/// included, and leaves its modes to the pictures beside the sentence.
#[test]
fn a_waiting_table_says_the_teams_that_sit_there() {
    use crate::lobby::play::{Marks, table_sentence};
    let mut draft = TableDraft::with_decks("commander");
    draft.play(Kind::Teams);
    draft.seat(5);
    draft.modes.switch(TableMode::Planechase, true);
    let side = |(seat, team): (u32, u8)| GameSeat {
        seat,
        team: (team > 0).then_some(team),
        host: seat == 0,
        deck: "Elves".into(),
        format: "commander".into(),
        ..GameSeat::default()
    };
    let mut game = GameSummary {
        setup: draft.setup(),
        seats: (0..).zip([1, 2, 2, 2, 2]).map(side).collect(),
        ..GameSummary::default()
    };
    assert_eq!(
        table_sentence(Lang::En, &game),
        "Commander for 5, 1 against 4, 40 life."
    );
    let marks = Marks::of(&game);
    assert_eq!(marks.kind, Kind::Teams);
    assert_eq!(marks.sides, [1, 2, 2, 2, 2]);
    assert_eq!(marks.modes, [TableMode::Planechase]);
    for seat in &mut game.seats {
        seat.team = None;
    }
    assert_eq!(
        table_sentence(Lang::En, &game),
        "Commander for 5, everyone for themselves, 40 life."
    );
}
