//! The tables without a socket and without an engine: what they answer, and
//! what they want done.

use super::*;
use baylee_party_wire::room::{DeckState, SentDeck, Sitter};
use baylee_protocol::seating::{SeatAction, SeatCommand};

const HOST: u32 = 1;
const MIRA: u32 = 2;
const JONAS: u32 = 3;
const HOSTS: Asker = Asker::Host(9);

fn deck(name: &str) -> SentDeck {
    SentDeck {
        name: name.into(),
        format: String::new(),
        cards: vec!["60 Forest".into()],
        sideboard: Vec::new(),
        commanders: Vec::new(),
    }
}

/// The tables with an engine that reads every deck.
struct Room {
    tables: Tables,
    table: Uuid,
    /// Everything that was wanted and not looked at yet.
    wanted: Vec<Effect>,
}

#[test]
fn same_deck_follows_the_host_and_a_new_list_takes_back_every_ready() {
    let mut room = Room::new(2);
    room.sit(HOST, 1).unwrap();
    room.sit(MIRA, 0).unwrap();
    let mut setup = baylee_core::preset::RoomSetup::default();
    setup.modes.same_deck = true;
    room.tables
        .configure(room.table, 2, setup, HOST, &mut room.wanted)
        .unwrap();
    assert!(room.ready(MIRA).is_err());
    assert!(room.deck(MIRA, "other").is_err());
    room.deck(HOST, "first").unwrap();
    room.read_all();
    assert!(room.tables.view(MIRA, HOST)[0].shared_deck.is_some());
    assert!(room.tables.view(999, HOST)[0].shared_deck.is_none());
    room.ready(MIRA).unwrap();
    room.ready(HOST).unwrap();
    assert!(room.view().startable);
    room.deck(HOST, "second").unwrap();
    room.read_all();
    assert!(room.view().chairs.iter().all(|c| !c.ready));
    room.ready(MIRA).unwrap();
    room.ready(HOST).unwrap();
    room.start().unwrap();
    assert!(room.wanted.iter().any(|effect| matches!(effect, Effect::Say(_, ToTable::Start(start)) if start.chairs[0].deck == start.chairs[1].deck)));
}

impl Room {
    fn new(chairs: u8) -> Self {
        let (mut tables, mut wanted) = (Tables::default(), Vec::new());
        tables.open(chairs, &mut wanted).unwrap();
        let table = tables.view(HOST, HOST)[0].id;
        assert_eq!(std::mem::take(&mut wanted), [Effect::Engine(table)]);
        Self {
            tables,
            table,
            wanted,
        }
    }

    fn ask(&mut self, person: u32, ask: Ask) -> Result<Answered, Refusal> {
        let asker = Asker::Guest(u64::from(person), 7);
        self.tables.ask(person, asker, ask, HOST, &mut self.wanted)
    }

    fn sit(&mut self, person: u32, chair: u8) -> Result<Answered, Refusal> {
        let table = self.table;
        self.ask(person, Ask::Sit { table, chair })
    }

    fn deck(&mut self, person: u32, name: &str) -> Result<Answered, Refusal> {
        let table = self.table;
        let deck = Box::new(deck(name));
        self.ask(person, Ask::Deck { table, deck })
    }

    fn ready(&mut self, person: u32) -> Result<Answered, Refusal> {
        let table = self.table;
        self.ask(person, Ask::Ready { table, ready: true })
    }

    fn hear(&mut self, said: FromTable) {
        self.tables.heard(self.table, said, HOST, &mut self.wanted);
    }

    /// Does what an engine does, until nothing is left to do.
    fn read_all(&mut self) {
        while !self.wanted.is_empty() {
            for effect in std::mem::take(&mut self.wanted) {
                match effect {
                    Effect::Say(_, ToTable::Read { deck, .. }) => {
                        self.hear(FromTable::Read { deck, cards: 60 });
                    }
                    Effect::Say(_, ToTable::Judge { round, chairs, .. }) => {
                        self.hear(FromTable::Judged {
                            round,
                            warnings: vec![None; chairs.len()],
                        });
                    }
                    _ => {}
                }
            }
        }
    }

    fn start(&mut self) -> Result<(), Refusal> {
        self.tables.start(
            self.table,
            HOSTS,
            |person| format!("P{person}"),
            &mut self.wanted,
        )
    }

    fn view(&self) -> TableView {
        self.tables.view(HOST, HOST).remove(0)
    }

    /// Two people with decks, ready.
    fn settled() -> Self {
        let mut room = Self::new(2);
        for (person, chair) in [(HOST, 0), (MIRA, 1)] {
            room.sit(person, chair).unwrap();
            room.deck(person, "Green").unwrap();
            room.read_all();
            room.ready(person).unwrap();
        }
        room
    }

    fn playing() -> Self {
        let mut room = Self::settled();
        room.start().unwrap();
        room.hear(FromTable::Dealt);
        room.wanted.clear();
        assert_eq!(room.view().state, TableState::Playing);
        room
    }
}

#[test]
fn two_people_bring_decks_and_play_and_the_table_ends() {
    let mut room = Room::settled();
    assert!(room.view().startable);
    assert_eq!(room.tables.seat(room.table, MIRA), None);
    room.start().unwrap();
    let Some(Effect::Say(_, ToTable::Start(start))) = room.wanted.pop() else {
        panic!("no start");
    };
    assert_eq!(start.game, room.table);
    let players: Vec<_> = start.chairs.into_iter().map(|one| one.player).collect();
    assert_eq!(
        players,
        ["P1", "P2"].map(|name| baylee_party_wire::table::Player::Person(name.into()))
    );
    // Nothing about the table moves while it is dealt.
    assert_eq!(room.ready(MIRA), Err(Refusal::NotNow));
    assert_eq!(room.start(), Err(Refusal::NotNow));
    room.hear(FromTable::Dealt);
    assert_eq!(room.wanted, [Effect::Answer(HOSTS, Ok(()))]);
    assert_eq!(room.tables.seat(room.table, MIRA), Some(1));
    assert_eq!(room.tables.seat(room.table, JONAS), None);
    room.wanted.clear();
    room.hear(FromTable::Over);
    assert_eq!(
        room.wanted,
        [
            Effect::Unseat(room.table, None),
            Effect::NoEngine(room.table)
        ]
    );
    assert_eq!(room.tables.seat(room.table, MIRA), None);
}

#[test]
fn a_table_does_not_start_before_everybody_is_there_and_ready() {
    let mut room = Room::new(2);
    assert_eq!(room.start(), Err(Refusal::NotReady));
    room.sit(HOST, 0).unwrap();
    assert_eq!(room.ready(HOST), Err(Refusal::NoDeck));
    room.deck(HOST, "Green").unwrap();
    // Not while it is being read.
    assert_eq!(room.ready(HOST), Err(Refusal::NoDeck));
    room.read_all();
    room.ready(HOST).unwrap();
    assert_eq!(room.start(), Err(Refusal::NotReady));
}

#[test]
fn a_chair_is_taken_once_and_by_somebody_who_sits_nowhere_here() {
    let mut room = Room::new(3);
    room.sit(MIRA, 1).unwrap();
    assert_eq!(room.sit(JONAS, 1), Err(Refusal::Taken));
    assert_eq!(room.sit(MIRA, 2), Err(Refusal::NotNow));
    assert_eq!(room.sit(JONAS, 3), Err(Refusal::NoChair));
    let elsewhere = Ask::Sit {
        table: Uuid::nil(),
        chair: 0,
    };
    assert_eq!(room.ask(JONAS, elsewhere), Err(Refusal::NoTable));
    assert_eq!(room.deck(JONAS, "Red"), Err(Refusal::NotSeated));
}

#[test]
fn a_deck_that_cannot_be_read_leaves_the_one_before() {
    let mut room = Room::new(2);
    room.sit(MIRA, 0).unwrap();
    room.deck(MIRA, "Green").unwrap();
    // One at a time: nobody piles decks up in front of an engine.
    assert_eq!(room.deck(MIRA, "Red"), Err(Refusal::Checking));
    room.read_all();
    room.deck(MIRA, "Red").unwrap();
    assert_eq!(room.view().chairs[0].deck, DeckState::Checking);
    let Some(Effect::Say(_, ToTable::Read { deck, .. })) = room.wanted.pop() else {
        panic!("not read");
    };
    room.hear(FromTable::Unread {
        deck,
        why: Refusal::DeckCard(3),
    });
    let asker = Asker::Guest(u64::from(MIRA), 7);
    assert_eq!(
        room.wanted,
        [Effect::Answer(asker, Err(Refusal::DeckCard(3)))]
    );
    let DeckState::Chosen { name, .. } = &room.view().chairs[0].deck else {
        panic!("no deck");
    };
    assert_eq!(name, "Green");
}

#[test]
fn a_deck_past_the_limits_never_reaches_the_engine() {
    let mut room = Room::new(2);
    room.sit(MIRA, 0).unwrap();
    let table = room.table;
    let mut much = deck("Much");
    much.cards = vec!["4000000000 Forest".into()];
    let ask = Ask::Deck {
        table,
        deck: Box::new(much),
    };
    assert_eq!(room.ask(MIRA, ask), Err(Refusal::DeckSize));
    assert!(room.wanted.is_empty());
}

#[test]
fn whoever_leaves_before_the_game_takes_their_deck_along() {
    let mut room = Room::settled();
    room.ask(MIRA, Ask::Stand { table: room.table }).unwrap();
    assert!(
        room.wanted
            .contains(&Effect::Say(room.table, ToTable::Forget { deck: 2 }))
    );
    let chair = &room.view().chairs[1];
    assert_eq!(
        (&chair.sitter, &chair.deck),
        (&Sitter::Nobody, &DeckState::None)
    );
    assert!(!room.view().startable);
}

#[test]
fn whoever_leaves_a_running_game_leaves_it_to_the_house() {
    for removed in [false, true] {
        let mut room = Room::playing();
        if removed {
            room.tables.removed(MIRA, HOST, &mut room.wanted);
        } else {
            room.ask(MIRA, Ask::Stand { table: room.table }).unwrap();
        }
        assert_eq!(
            room.wanted,
            [
                Effect::Unseat(room.table, Some(1)),
                Effect::Say(
                    room.table,
                    ToTable::Detached {
                        seat: 1,
                        left: true
                    }
                ),
            ]
        );
        assert_eq!(room.tables.seat(room.table, MIRA), None);
        assert!(room.view().chairs[1].stand_in);
        // The next game does not have them any more.
        room.hear(FromTable::Over);
        room.tables.again(room.table, &mut room.wanted).unwrap();
        assert_eq!(room.view().chairs[1].sitter, Sitter::Nobody);
    }
}

#[test]
fn whoever_is_removed_while_it_is_dealt_is_the_house_s_from_the_start() {
    let mut room = Room::settled();
    room.start().unwrap();
    room.wanted.clear();
    room.tables.removed(MIRA, HOST, &mut room.wanted);
    // The engine has nobody to replace yet.
    assert!(room.wanted.is_empty());
    room.hear(FromTable::Dealt);
    assert_eq!(
        room.wanted,
        [
            Effect::Answer(HOSTS, Ok(())),
            Effect::Say(
                room.table,
                ToTable::Detached {
                    seat: 1,
                    left: true
                }
            ),
        ]
    );
}

#[test]
fn a_game_that_is_not_dealt_goes_back_to_the_room() {
    let mut room = Room::settled();
    room.start().unwrap();
    room.wanted.clear();
    room.hear(FromTable::NotDealt {
        why: Refusal::Setup,
    });
    assert_eq!(room.wanted, [Effect::Answer(HOSTS, Err(Refusal::Setup))]);
    assert_eq!(room.view().state, TableState::Gathering);
}

#[test]
fn a_broken_engine_answers_whoever_waits_and_the_table_opens_again_with_its_decks() {
    let mut room = Room::settled();
    room.start().unwrap();
    room.wanted.clear();
    room.tables.engine_gone(room.table, &mut room.wanted);
    assert_eq!(
        room.wanted,
        [
            Effect::Answer(HOSTS, Err(Refusal::Engine)),
            Effect::Unseat(room.table, None)
        ]
    );
    assert_eq!(room.view().state, TableState::Broken);
    room.wanted.clear();
    let before = room.table;
    room.tables.again(before, &mut room.wanted).unwrap();
    room.table = room.view().id;
    // Another game, so another id: two records are two files.
    assert_ne!(room.table, before);
    assert_eq!(
        room.wanted[..2],
        [Effect::NoEngine(before), Effect::Engine(room.table)]
    );
    let read = room
        .wanted
        .iter()
        .filter(
            |one| matches!(one, Effect::Say(table, ToTable::Read { .. }) if *table == room.table),
        )
        .count();
    assert_eq!(read, 2);
    room.read_all();
    assert!(!room.view().startable);
    room.ready(HOST).unwrap();
    room.ready(MIRA).unwrap();
    assert!(room.view().startable);
}

#[test]
fn one_judgement_at_a_time_and_only_one_that_still_holds_is_shown() {
    let mut room = Room::settled();
    let judge = |room: &mut Room| {
        let asked = std::mem::take(&mut room.wanted);
        asked.into_iter().find_map(|effect| match effect {
            Effect::Say(_, ToTable::Judge { round, .. }) => Some(round),
            _ => None,
        })
    };
    let team = |room: &mut Room, team| {
        room.tables
            .team((room.table, 0), Some(team), HOST, &mut room.wanted)
            .unwrap();
    };
    let warned = |room: &Room| match &room.view().chairs[0].deck {
        DeckState::Chosen { warning, .. } => warning.is_some(),
        _ => false,
    };
    let answer = |round| FromTable::Judged {
        round,
        warnings: vec![Some(baylee_cardtext::DeckWarning::default()), None],
    };
    team(&mut room, 1);
    let first = judge(&mut room).unwrap();
    for change in 2..8 {
        team(&mut room, change);
        assert_eq!(judge(&mut room), None);
    }
    // It is about a table that is not there any more: asked again, once.
    room.hear(answer(first));
    assert!(!warned(&room));
    let second = judge(&mut room).unwrap();
    room.hear(answer(first));
    assert!(!warned(&room));
    room.hear(answer(second));
    assert!(warned(&room));
    assert_eq!(judge(&mut room), None);
}

#[test]
fn every_special_game_type_keeps_its_settings_at_the_lan_table() {
    use baylee_core::preset::SpecialGameType;
    for kind in [
        SpecialGameType::Star,
        SpecialGameType::Traitor(baylee_core::preset::TraitorSettings::default()),
        SpecialGameType::HiddenTeams(baylee_core::preset::HiddenTeamsSettings {
            sizes: vec![2, 3],
            top_cards: 7,
        }),
        SpecialGameType::Emperor(baylee_core::preset::EmperorSettings::default()),
        SpecialGameType::Archenemy(baylee_core::preset::ArchenemySettings::default()),
    ] {
        let mut room = Room::settled();
        let chairs = if matches!(kind, SpecialGameType::Emperor(_)) {
            6
        } else if matches!(kind, SpecialGameType::Archenemy(_)) {
            4
        } else {
            5
        };
        let setup = RoomSetup {
            game_type: Some(kind),
            ..RoomSetup::default()
        };
        room.tables
            .configure(room.table, chairs, setup.clone(), HOST, &mut room.wanted)
            .unwrap();
        assert_eq!(room.view().setup.game_type, setup.game_type);
        assert_eq!(room.view().chairs.len(), usize::from(chairs));
    }
}

#[test]
fn five_chair_archenemy_is_refused_before_any_chair_changes() {
    let mut room = Room::settled();
    let before = room.view();
    let setup = RoomSetup {
        game_type: Some(baylee_core::preset::SpecialGameType::Archenemy(
            baylee_core::preset::ArchenemySettings::default(),
        )),
        ..RoomSetup::default()
    };
    assert_eq!(
        room.tables
            .configure(room.table, 5, setup, HOST, &mut room.wanted),
        Err(Refusal::Setup)
    );
    assert_eq!(room.view(), before);
}

#[test]
fn a_change_of_the_rules_takes_back_every_ready_and_keeps_people_in_their_chairs() {
    let mut room = Room::settled();
    let setup = RoomSetup {
        starting_life: 40,
        ..RoomSetup::default()
    };
    room.tables
        .configure(room.table, 4, setup.clone(), HOST, &mut room.wanted)
        .unwrap();
    let view = room.view();
    assert_eq!((view.chairs.len(), view.setup.starting_life), (4, 40));
    assert!(view.chairs.iter().all(|chair| !chair.ready));
    assert_eq!(view.chairs[1].sitter, Sitter::Person(MIRA));
    room.sit(JONAS, 3).unwrap();
    for (chairs, why) in [
        (3, Refusal::Taken),
        (1, Refusal::Setup),
        (9, Refusal::Setup),
        (0, Refusal::Setup),
        (255, Refusal::Setup),
    ] {
        let setup = setup.clone();
        let configured = room
            .tables
            .configure(room.table, chairs, setup, HOST, &mut room.wanted);
        assert_eq!(configured, Err(why), "{chairs} chairs");
    }
}

#[test]
fn the_house_plays_an_empty_chair_and_nobody_else_s() {
    let mut room = Room::new(2);
    room.sit(MIRA, 1).unwrap();
    let table = room.table;
    let mut house = |chair, level: &str, name: &str| {
        room.tables.house(
            (table, chair),
            level.into(),
            Some(deck(name)),
            HOSTS,
            HOST,
            &mut room.wanted,
        )
    };
    assert_eq!(house(1, "normal", "Red"), Err(Refusal::Taken));
    assert_eq!(house(0, "nobody's", "Red"), Err(Refusal::Setup));
    let level = baylee_core::preset::AIProfile::NAMED[0].0;
    assert_eq!(house(0, level, "Red"), Ok(Answered::Later));
    room.read_all();
    room.deck(MIRA, "Green").unwrap();
    room.read_all();
    room.ready(MIRA).unwrap();
    assert!(room.view().startable);
    room.tables
        .free_chair((table, 0), HOST, &mut room.wanted)
        .unwrap();
    assert_eq!(room.view().chairs[0].sitter, Sitter::Nobody);
}

#[test]
fn a_guest_cannot_do_with_places_what_only_the_host_may() {
    let mut room = Room::new(3);
    room.sit(HOST, 0).unwrap();
    room.sit(MIRA, 1).unwrap();
    room.sit(JONAS, 2).unwrap();
    let table = room.table;
    let command = |room: &Room, from, to, action| SeatCommand {
        revision: room.view().places.revision,
        from,
        to,
        action,
    };
    for action in [SeatAction::Place, SeatAction::Lock, SeatAction::Unlock] {
        let command = command(&room, 2, 0, action);
        assert_eq!(
            room.ask(MIRA, Ask::Places { table, command }),
            Err(Refusal::Changed)
        );
    }
    let command = command(&room, 2, 2, SeatAction::Lock);
    room.tables
        .places(table, HOST, command, &mut room.wanted)
        .unwrap();
    assert!(room.view().places.pinned(2));
}

#[test]
fn a_running_table_is_not_closed_and_a_full_party_opens_none() {
    let mut room = Room::playing();
    let table = room.table;
    assert_eq!(
        room.tables.close(table, &mut room.wanted),
        Err(Refusal::NotNow)
    );
    assert_eq!(
        room.tables
            .let_house_play((table, 1), true, &mut room.wanted),
        Err(Refusal::NotNow)
    );
    room.hear(FromTable::Over);
    room.wanted.clear();
    room.tables.close(table, &mut room.wanted).unwrap();
    assert_eq!(room.wanted, [Effect::NoEngine(table)]);
    for _ in 0..TABLES {
        room.tables.open(2, &mut room.wanted).unwrap();
    }
    assert_eq!(room.tables.open(2, &mut room.wanted), Err(Refusal::Full));
}

#[test]
fn a_table_keeps_its_number_and_a_new_one_takes_the_lowest_free() {
    let mut room = Room::playing();
    for _ in 0..2 {
        room.tables.open(2, &mut room.wanted).unwrap();
    }
    let numbers = |room: &Room| -> Vec<_> {
        let tables = room.tables.view(HOST, HOST);
        tables.iter().map(|table| table.number).collect()
    };
    assert_eq!(numbers(&room), [1, 2, 3]);
    let second = room.tables.view(HOST, HOST)[1].id;
    room.tables.close(second, &mut room.wanted).unwrap();
    assert_eq!(numbers(&room), [1, 3]);
    // The next game at a table is the same table, with another id.
    room.hear(FromTable::Over);
    room.tables.again(room.table, &mut room.wanted).unwrap();
    assert_ne!(room.view().id, room.table);
    assert_eq!(numbers(&room), [1, 3]);
    room.tables.open(2, &mut room.wanted).unwrap();
    assert_eq!(numbers(&room), [1, 3, 2]);
}
