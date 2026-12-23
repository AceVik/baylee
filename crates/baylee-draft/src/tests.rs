use super::*;
use baylee_cards::draft::{
    DraftLobby, DraftRequest, DraftRoom, DraftSet, MatchResult, PackKind, SlotKind,
};
use baylee_core::generated::index::{
    COUNTERSPELL, DARK_RITUAL, GRIZZLY_BEARS, LIGHTNING_BOLT, SERRA_ANGEL, SNOW_COVERED_FOREST,
    WASTES,
};
use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN};
use baylee_core::types::TypeSet;

fn pick(draft: &Draft, index: usize) -> DraftAction {
    DraftAction::Pick {
        round: draft.round,
        pick: draft.pick,
        index,
    }
}

fn four_chairs() -> Draft {
    let deal = [LIGHTNING_BOLT, GRIZZLY_BEARS, DARK_RITUAL, COUNTERSPELL]
        .into_iter()
        .cycle()
        .take(12)
        .map(|card| vec![SERRA_ANGEL, card])
        .collect();
    Draft::open(vec![false; 4], deal, 3).unwrap()
}

#[test]
fn private_picks_wait_for_the_whole_pod_then_pass_left_right_left() {
    let mut draft = four_chairs();
    assert!(draft.view(4).is_none());
    for (round, incoming) in [(1, COUNTERSPELL), (2, GRIZZLY_BEARS), (3, COUNTERSPELL)] {
        let before = draft.view(0).unwrap();
        assert_eq!(before.round, round);
        assert_eq!(before.pack, [SERRA_ANGEL, LIGHTNING_BOLT]);
        let first = pick(&draft, 0);
        for seat in 1..4 {
            draft.act(seat, first.clone()).unwrap();
            let own = draft.view(seat).unwrap();
            assert!(own.pack.is_empty());
            assert_eq!(own.pool.last(), Some(&SERRA_ANGEL));
            let mut observed = draft.view(0).unwrap();
            assert!(observed.ready[seat]);
            observed.ready.fill(false);
            assert_eq!(observed, before);
        }
        draft.act(0, first).unwrap();
        let after = draft.view(0).unwrap();
        assert_eq!(after.pack, [incoming]);
        assert_eq!(after.pick, 2);
        for seat in 0..4 {
            draft.act(seat, pick(&draft, 0)).unwrap();
        }
    }
    assert_eq!(draft.phase(), DraftPhase::Building);
    assert_eq!(draft.view(0).unwrap().pool.len(), 6);
    assert!(draft.view(0).unwrap().pack.is_empty());
    assert!(draft.decks().is_none());
}

#[test]
fn invalid_duplicate_and_stale_answers_are_atomic() {
    let mut draft = four_chairs();
    let first = pick(&draft, 1);
    let before = draft.view(0);
    assert!(draft.act(usize::MAX, first.clone()).is_err());
    assert!(draft.act(0, pick(&draft, usize::MAX)).is_err());
    assert!(draft.act(0, DraftAction::AutoBuild).is_err());
    assert_eq!(draft.view(0), before);
    draft.act(0, first.clone()).unwrap();
    assert!(draft.act(0, first.clone()).is_err());
    draft.timeout();
    assert_eq!(draft.step(), (DraftPhase::Picking, 1, 2));
    assert_eq!(draft.view(0).unwrap().pool, [LIGHTNING_BOLT]);
    let second = draft.view(0);
    assert!(draft.act(0, first.clone()).is_err());
    assert_eq!(draft.view(0), second);
    draft.timeout();
    assert_eq!(draft.step(), (DraftPhase::Picking, 2, 1));
    assert!(draft.act(0, first).is_err());
}

#[test]
fn a_departed_chair_keeps_its_picks_and_cannot_answer_for_the_bot() {
    let mut draft = four_chairs();
    draft.act(0, pick(&draft, 1)).unwrap();
    draft.replace_with_bot(0);
    draft.replace_with_bot(1);
    draft.replace_with_bot(3);
    assert_eq!(draft.view(2).unwrap().ready, [true, true, false, true]);
    draft.act(2, pick(&draft, 0)).unwrap();
    assert_eq!(draft.view(0).unwrap().pool, [LIGHTNING_BOLT, COUNTERSPELL]);
    assert!(draft.act(0, pick(&draft, 0)).is_err());
    draft.replace_with_bot(2);
    assert_eq!(draft.phase(), DraftPhase::Complete);
    let decks = draft.decks().unwrap();
    assert_eq!(decks.len(), 4);
    assert!(decks.iter().all(|deck| deck.main.len() == MIN_MAIN));
}

fn cube() -> DraftSource {
    DraftSource::Cube {
        cards: vec!["90 Grizzly Bears".to_owned()],
    }
}

#[test]
fn limited_counts_physical_copies_and_only_the_five_station_lands_are_free() {
    let mut draft = Draft::new(&cube(), vec![false; 2], 123).unwrap();
    for _ in 0..45 {
        draft.timeout();
    }
    let offered = draft.view(0).unwrap();
    assert_eq!(offered.phase, DraftPhase::Building);
    assert_eq!(offered.pool, vec![GRIZZLY_BEARS; 45]);
    assert_eq!(offered.main.len(), 40);
    assert_eq!(offered.main.iter().filter(|&&c| c == FOREST).count(), 17);
    for invalid in [
        vec![GRIZZLY_BEARS; 39],
        vec![GRIZZLY_BEARS; 46],
        vec![SNOW_COVERED_FOREST; 40],
        vec![WASTES; 40],
        vec![CardIndex::new(u32::MAX); 40],
        vec![ISLAND; MAX_MAIN + 1],
    ] {
        assert!(draft.act(0, DraftAction::Submit { main: invalid }).is_err());
        assert_eq!(draft.view(0).unwrap(), offered);
    }
    let mut main = vec![GRIZZLY_BEARS; 21];
    main.extend(BASICS.into_iter().cycle().take(20));
    draft
        .act(0, DraftAction::Submit { main: main.clone() })
        .unwrap();
    assert!(draft.act(0, DraftAction::AutoBuild).is_err());
    assert!(draft.decks().is_none());
    assert_eq!(draft.view(1).unwrap().main, offered.main);
    draft.timeout();
    let decks = draft.decks().unwrap();
    assert!(decks[0].main.iter().map(|c| c.index).eq(main));
    assert_eq!(decks[0].sideboard.len(), 24);
    assert!(decks[0].sideboard.iter().all(|c| c.index == GRIZZLY_BEARS));
    assert!(decks[1].main.iter().map(|c| c.index).eq(offered.main));
    assert!(decks[0].commanders.is_empty());
    assert_eq!(draft.phase(), DraftPhase::Complete);
    assert!(draft.act(1, DraftAction::AutoBuild).is_err());
}

#[test]
fn unsupported_seat_counts_and_blocks_fail_before_opening() {
    for seats in [0, 1, 3, 5, 7, 9, 10] {
        assert!(Draft::new(&cube(), vec![false; seats], 42).is_err());
    }
    for block in [GRIZZLY_BEARS, MOUNTAIN] {
        assert!(Draft::new_filtered(&cube(), vec![false; 2], || 42, |c| c != block).is_err());
    }
}

#[test]
fn auto_build_uses_the_same_suggestion_and_seed_for_every_chair() {
    let source = DraftSource::Baylee { set: None };
    let mut human = Draft::new(&source, vec![false; 8], 27).unwrap();
    let bots = Draft::new(&source, vec![true; 8], 27).unwrap();
    for _ in 0..45 {
        human.timeout();
    }
    for seat in 0..8 {
        human.act(seat, DraftAction::AutoBuild).unwrap();
    }
    assert_eq!(human.phase(), DraftPhase::Complete);
    assert!(human.decks().is_some());
    for seat in 0..8 {
        assert_eq!(human.view(seat), bots.view(seat));
    }
}

#[test]
fn six_historical_boosters_conserve_every_copy_across_the_table() {
    let source = DraftSource::Edition {
        set: "CHAOS".into(),
    };
    let mut draft = Draft::new(&source, vec![false; 6], 17).unwrap();
    let mut dealt: Vec<_> = draft
        .packs
        .iter()
        .chain(draft.sealed.as_slice())
        .flatten()
        .copied()
        .collect();
    for round in 1..=6 {
        for pick_no in 1..=8 {
            assert_eq!(draft.step(), (DraftPhase::Picking, round, pick_no));
            let view = draft.view(0).unwrap();
            assert_eq!(view.rounds, 6);
            assert_eq!(view.pack.len(), usize::from(9 - pick_no));
            draft.timeout();
        }
    }
    assert_eq!(draft.phase(), DraftPhase::Building);
    draft.timeout();
    let decks = draft.decks().unwrap();
    let mut used = Vec::new();
    for (seat, deck) in decks.iter().enumerate() {
        assert_eq!(draft.view(seat).unwrap().pool.len(), 48);
        used.extend(
            deck.main
                .iter()
                .chain(&deck.sideboard)
                .map(|copy| copy.index)
                .filter(|card| !BASICS.contains(card)),
        );
    }
    dealt.sort_unstable();
    used.sort_unstable();
    assert_eq!(dealt, used);
}

fn complete_sets() -> impl Iterator<Item = DraftSource> {
    draft_sets(|_| true)
        .sets
        .into_iter()
        .filter(DraftSet::complete)
        .map(|set| DraftSource::Booster { set: set.code })
}

fn is(id: CardIndex, types: TypeSet) -> bool {
    baylee_cards::by_index(id).is_some_and(|def| def.faces[0].types.contains(types))
}

/// Whether lands of the colours in `made` (`WUBRG` letters) pay the card's
/// cost. Read from the cost as it is printed and not with the drafter's eyes,
/// which are what is tested here.
fn pays(card: CardIndex, made: &str) -> bool {
    let cost = baylee_cards::by_index(card).unwrap().faces[0]
        .mana_cost
        .to_string();
    cost.split(['{', '}'])
        .filter(|symbol| !symbol.is_empty())
        .all(|symbol| {
            // `2/W` and `W/P` have a way without the colour. `C` and `S`
            // ask for mana no land of the station makes.
            let free = symbol.starts_with(|c: char| c.is_ascii_digit() || "XYZ".contains(c))
                || symbol.ends_with('P');
            free || symbol.split('/').any(|color| made.contains(color))
        })
}

#[test]
fn the_house_reads_every_cost_as_it_is_printed() {
    let index = |name| baylee_cards::decks::by_name(name).unwrap();
    assert!(pays(GRIZZLY_BEARS, "G") && !pays(GRIZZLY_BEARS, "WUBR"));
    assert!(pays(index("Kitchen Finks"), "W") && !pays(index("Kitchen Finks"), "UBR"));
    for def in baylee_cards::all() {
        if def.faces[0].types.contains(TypeSet::LAND) {
            continue;
        }
        for lands in 0..32 {
            let made: String = (0..5)
                .filter(|bit| lands >> bit & 1 == 1)
                .map(|bit| b"WUBRG"[bit] as char)
                .collect();
            let (house, cost) = (bot::casts(def.index, &made), &def.faces[0].mana_cost);
            assert_eq!(
                house,
                pays(def.index, &made),
                "{} {cost} off {made}",
                def.name()
            );
        }
    }
}

/// The house registered decks it can cast: each spell pays with the colours
/// of the deck's own lands.
fn assert_castable(pod: &Draft, at: &str) {
    for (seat, deck) in pod.decks().unwrap().iter().enumerate() {
        let at = format!("{at} seat {seat}");
        let main: Vec<_> = deck.main.iter().map(|card| card.index).collect();
        assert_eq!(main.len(), MIN_MAIN, "{at}");
        let (lands, spells): (Vec<_>, Vec<_>) =
            main.into_iter().partition(|&id| is(id, TypeSet::LAND));
        assert!((16..=20).contains(&lands.len()), "{at}: {}", lands.len());
        let makes =
            |id: &CardIndex| baylee_cards::produces::produces(baylee_cards::by_index(*id).unwrap());
        let made: String = lands.iter().map(makes).collect();
        for &id in &spells {
            assert!(
                pays(id, &made),
                "{at}: {} off {made}",
                packs::sheets::name(id)
            );
        }
        // Old core sets fill a third of a pack with basic lands, so their
        // pools hold few creatures. Only the poor ones may stay behind.
        let creature = |&&id: &&CardIndex| is(id, TypeSet::CREATURE);
        let creatures = spells.iter().filter(creature).count();
        // A land that makes any colour does not make the deck all of them.
        let made: String = lands
            .iter()
            .filter(|id| BASICS.contains(id))
            .map(makes)
            .collect();
        let pool = pod.chairs[seat].pool.iter();
        let had = pool.filter(creature).filter(|&&id| pays(id, &made)).count();
        assert!(
            creatures * 4 >= had.min(14) * 3,
            "{at}: {creatures} of {had}"
        );
    }
}

#[test]
fn the_house_builds_a_castable_deck_from_every_complete_set() {
    for source in complete_sets() {
        for seed in 0..3 {
            let pod = Draft::new(&source, vec![true; 8], seed).unwrap();
            assert_castable(&pod, &format!("{source:?} seed {seed}"));
        }
    }
}

/// The sets that are not finished are dealt here with the cards they still
/// miss, so a set that turns complete has been through the table before.
#[test]
fn the_house_drafts_every_unfinished_set_as_if_it_were_complete() {
    let mut dealt = 0;
    for code in packs::known_codes() {
        for seed in 0..2 {
            let packs = packs::rehearse(code, 4, seed);
            let rounds = packs.len() / 4;
            let pod = Draft::open(vec![true; 4], packs, rounds).expect(code);
            assert_castable(&pod, &format!("{code} seed {seed}"));
        }
        dealt += 1;
    }
    assert!(dealt > 150, "{dealt}");
}

#[test]
fn a_drafter_takes_removal_early_and_its_own_colours_late() {
    let index = |name| baylee_cards::decks::by_name(name).unwrap();
    let removal = index("Terror");
    let body = index("Grizzly Bears");
    assert_eq!(bot::pick(&[], &[body, removal, FOREST]), 1);
    let green = vec![body; 12];
    assert_eq!(bot::pick(&green, &[removal, index("Craw Wurm"), FOREST]), 1);
    // A basic land is free later, so it goes last even against a useless card.
    assert_eq!(bot::pick(&green, &[FOREST, removal]), 1);
}

/// A new field of the private view has to be meant: another seat's pack or
/// pool must never slip into it.
#[test]
fn a_view_holds_the_seats_own_cards_and_nothing_else() {
    let source = DraftSource::Booster { set: "DRK".into() };
    let mut draft = Draft::new(&source, vec![false; 4], 11).unwrap();
    for _ in 0..3 {
        for seat in 0..4 {
            let view = draft.view(seat).unwrap();
            assert_eq!(view.pack, draft.packs[seat]);
            assert_eq!(view.pool, draft.chairs[seat].pool);
            let json = serde_json::to_value(&view).unwrap();
            let fields: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
            let mut known = [
                "seat", "seats", "round", "rounds", "pick", "phase", "ready", "pack", "pool",
                "main", "basics",
            ];
            known.sort_unstable();
            assert_eq!(fields, known);
        }
        draft.timeout();
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
enum OldSource {
    Baylee { set: Option<String> },
    Edition { set: String },
    Cube { cards: Vec<String> },
}

/// A gateway from before drafts had a door reads what it knows as ever, and
/// refuses to open a table its host wanted locked.
#[test]
fn a_door_is_only_sent_where_one_is_asked_for() {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code)]
    enum OldRequest {
        Create {
            name: String,
            seats: usize,
            source: OldSource,
        },
        Join {
            id: String,
        },
    }
    let create = |password: &str| DraftRequest::Create {
        name: "Friday".into(),
        seats: 2,
        source: DraftSource::Baylee { set: None },
        password: password.into(),
    };
    let join = |password: Option<&str>, invite: Option<&str>| DraftRequest::Join {
        id: "a".into(),
        password: password.map(Into::into),
        invite: invite.map(Into::into),
    };
    for (request, known) in [
        (create(""), true),
        (join(None, None), true),
        (create("x"), false),
        (join(Some("x"), None), false),
        (join(None, Some("b")), false),
    ] {
        let json = serde_json::to_string(&request).unwrap();
        let old = serde_json::from_str::<OldRequest>(&json);
        assert_eq!(old.is_ok(), known, "{json}");
        let read: DraftRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(read, request);
    }
}

/// The records of a build from before the list of sets, as its client and
/// gateway read and write them. No release up to 0.4.4 has drafts.
#[test]
fn records_of_an_older_build_and_of_this_one_read_each_other() {
    #[derive(serde::Deserialize)]
    #[allow(dead_code)]
    struct OldRoom {
        id: String,
        name: String,
        seats: usize,
        players: Vec<String>,
    }
    #[derive(serde::Deserialize)]
    #[allow(dead_code)]
    struct OldLobby {
        rooms: Vec<OldRoom>,
        current: Option<()>,
    }
    let room = DraftRoom {
        id: "a".into(),
        name: "Friday".into(),
        seats: 2,
        players: vec!["Ada".into()],
        product: Some(product(&DraftSource::Booster { set: "drk".into() })),
        locked: true,
    };
    let json = serde_json::to_string(&room).unwrap();
    assert_eq!(
        serde_json::from_str::<OldRoom>(&json).unwrap().name,
        "Friday"
    );
    // The list says that doors are taken, or, from before them, nothing.
    let lobby = DraftLobby {
        rooms: vec![room.clone()],
        doors: true,
        ..DraftLobby::default()
    };
    let json = serde_json::to_string(&lobby).unwrap();
    assert!(json.contains(r#""doors":true"#), "{json}");
    let old = serde_json::from_str::<OldLobby>(&json).unwrap();
    assert_eq!(old.rooms.len(), 1);
    let before = r#"{"rooms":[],"current":null}"#;
    assert!(!serde_json::from_str::<DraftLobby>(before).unwrap().doors);
    let old = r#"{"id":"a","name":"Friday","seats":2,"players":["Ada"]}"#;
    assert_eq!(
        serde_json::from_str::<DraftRoom>(old).unwrap().product,
        None
    );
    assert!(!serde_json::from_str::<DraftRoom>(old).unwrap().locked);
    let product = room.product.unwrap();
    assert_eq!(product.set.as_deref(), Some("DRK"));
    assert_eq!(product.name.as_deref(), Some("The Dark"));
    // What this build sends for the old sources is what that one knows.
    for source in [
        DraftSource::Baylee { set: None },
        DraftSource::Edition {
            set: "CHAOS".into(),
        },
        cube(),
    ] {
        let json = serde_json::to_string(&source).unwrap();
        assert!(serde_json::from_str::<OldSource>(&json).is_ok(), "{json}");
        assert_eq!(serde_json::from_str::<DraftSource>(&json).unwrap(), source);
    }
    // A later build's kinds do not make a record unreadable.
    for (json, kind) in [
        (r#""Collector""#, PackKind::Other),
        (r#""Play""#, PackKind::Play),
    ] {
        assert_eq!(serde_json::from_str::<PackKind>(json).unwrap(), kind);
    }
    assert_eq!(
        serde_json::from_str::<SlotKind>(r#""Token""#).unwrap(),
        SlotKind::Other
    );
    assert_eq!(
        serde_json::from_str::<MatchResult>(r#""Bye""#).unwrap(),
        MatchResult::Other
    );
}
