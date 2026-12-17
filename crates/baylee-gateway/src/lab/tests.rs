use super::*;

fn deck(lines: &[&str]) -> DeckBody {
    serde_json::from_value(serde_json::json!({ "name": "Forests", "cards": lines }))
        .expect("a deck body")
}

fn table(seed: u64, life: Option<i32>) -> (lobby::LobbyGame, LabTable) {
    let mut game = lobby::LobbyGame::blank("lab".into(), 1);
    let mut house = lobby::LobbySeat::open(0);
    house.kind = lobby::SeatKind::Ai;
    house.ai = Some("expert".into());
    house.deck = Some(lab_deck("host", Format::Standard, deck(&["60 Forest"])));
    let mut chair = lobby::LobbySeat::open(1);
    chair.deck = Some(lab_deck("host", Format::Standard, deck(&["60 Forest"])));
    game.seats = vec![house, chair];
    game.house_rules = rules(2, None);
    let lab = LabTable {
        format: Format::Standard,
        seed,
        starting_life: life,
    };
    (game, lab)
}

fn entry(mirror_of: Option<&str>, ended: bool) -> Entry {
    Entry {
        mirrors: u8::from(mirror_of.is_none()),
        host: "host".into(),
        tag: String::new(),
        format: Format::Standard,
        seed: 7,
        decks: Vec::new(),
        mirror_of: mirror_of.map(str::to_owned),
        ended: ended.then(|| Ended {
            winners: vec![0],
            turn: 9,
            reason: "life".into(),
        }),
    }
}

#[test]
fn only_the_named_accounts_open_lab_tables() {
    let lab = Lab::with_hosts(Some(" a, b ,,"));
    assert!(lab.may_host("a") && lab.may_host("b"));
    assert!(!lab.may_host("c") && !lab.may_host(""));
    assert!(!Lab::with_hosts(None).may_host("a"));
}

#[test]
fn a_lab_table_plays_ranked_rules_unrated_with_the_jobs_mulligans() {
    let lab = rules(3, Some(90));
    assert!(!lab.ranked_duel);
    assert_eq!(lab.free_mulligan_count(), 3);
    assert_eq!(lab.decision_timeout_secs, 90);
    assert_eq!(lab.reconnect_window_secs, RECONNECT_SECS);
    let ranked = HouseRules::ranked();
    assert_eq!(
        HouseRules {
            ranked_duel: true,
            free_mulligans: ranked.free_mulligans,
            decision_timeout_secs: ranked.decision_timeout_secs,
            reconnect_window_secs: ranked.reconnect_window_secs,
            ..lab
        },
        ranked
    );
    assert_eq!(
        rules(1, None).decision_timeout_secs,
        ranked.decision_timeout_secs
    );
}

#[test]
fn the_preset_takes_the_formats_life_the_levels_and_the_tables_seed() {
    let blocks = crate::blocks::Blocks::default();
    let (game, lab) = table(4242, None);
    let preset = preset(&blocks, &game, &lab).ok().expect("a lab preset");
    assert_eq!(preset.seed, 4242);
    assert_eq!(preset.format, mode(Format::Standard).0);
    assert_eq!(preset.house_rules.free_mulligan_count(), 2);
    assert!(matches!(
        preset.seats[0].controller,
        SeatController::Ai(profile) if Some(profile) == AIProfile::named("expert")
    ));
    assert!(matches!(preset.seats[1].controller, SeatController::Open));
    assert!(preset.seats.iter().all(|s| s.starting_life == Some(20)));
    // The mirror: the same seed and chairs deal the same table.
    let again = preset_of(&blocks, 4242, None);
    assert_eq!(
        serde_json::to_value(&preset).unwrap(),
        serde_json::to_value(&again).unwrap()
    );
    let long = preset_of(&blocks, 4242, Some(30));
    assert!(long.seats.iter().all(|s| s.starting_life == Some(30)));
}

fn preset_of(blocks: &crate::blocks::Blocks, seed: u64, life: Option<i32>) -> GamePreset {
    let (game, lab) = table(seed, life);
    preset(blocks, &game, &lab).ok().expect("a lab preset")
}

#[test]
fn a_house_seat_without_a_level_or_a_chair_without_a_deck_is_refused() {
    let blocks = crate::blocks::Blocks::default();
    let (mut game, lab) = table(1, None);
    game.seats[0].ai = None;
    assert!(preset(&blocks, &game, &lab).is_err());
    let (mut game, lab) = table(1, None);
    game.seats[1].deck = None;
    assert!(preset(&blocks, &game, &lab).is_err());
}

#[test]
fn the_seed_is_told_once_the_first_table_and_every_mirror_have_ended() {
    let mut book = Book::default();
    book.insert("one".into(), entry(None, false));
    assert!(!book.settled("one"));
    book.games.get_mut("one").unwrap().ended = entry(None, true).ended;
    assert!(
        !book.settled("one"),
        "its declared mirror is not even opened"
    );
    book.insert("two".into(), entry(Some("one"), false));
    assert!(!book.settled("one"), "a mirror still plays from this seed");
    book.games.get_mut("two").unwrap().ended = entry(None, true).ended;
    assert!(book.settled("one"));
    assert!(!book.settled("unknown"));
    let mut alone = entry(None, true);
    alone.mirrors = 0;
    book.insert("alone".into(), alone);
    assert!(book.settled("alone"), "no mirror declared: the table alone");
}

#[test]
fn the_book_forgets_its_oldest_tables_first() {
    let mut book = Book::default();
    for i in 0..=BOOK {
        book.insert(i.to_string(), entry(None, false));
    }
    assert_eq!(book.games.len(), BOOK);
    assert!(!book.games.contains_key("0"));
    assert!(book.games.contains_key(&BOOK.to_string()));
}

#[test]
fn a_tag_is_short_and_printable() {
    assert_eq!(the_tag("job-14 hl").ok().unwrap(), "job-14 hl");
    assert!(the_tag(&"x".repeat(TAG + 1)).is_err());
    assert!(the_tag("a\nb").is_err());
    assert!(the_tag("a\u{202e}b").is_err());
    assert_eq!(format("highlander"), Some(Format::Highlander));
    assert_eq!(format("modern"), None);
}
