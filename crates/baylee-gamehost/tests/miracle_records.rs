//! Miracle games below rules revision 1 replay exactly
//! (`HouseRules::rules_revision`, docs/protocol/rules-revision.md
//! §"Rules revision").
//!
//! From revision 1 a miracle card is revealed as it is drawn and its reveal
//! puts a trigger on the stack (CR 702.94a). Below it the engine plays
//! miracle as every record from before the fix was played: the first card
//! a player draws in a turn is offered for its miracle cost at the next
//! priority round that ends on an empty stack. The trained AI learns from
//! those records (owner, 07.12.2026), so a game below the revision must
//! replay down to every engine hash.
//!
//! `miracle_records/*.jsonl` are games captured on origin/main `3ed0ce33c`,
//! before the revision-1 miracle existed, by [`capture_miracle_records`]
//! (ignored): two seats of miracle decks at `HouseRules::default()` (revision
//! 0), the house answering everything but the miracle offers, which each
//! record answers its own way. [`the_revision_0_miracle_records_replay_exactly`]
//! holds every one of them to every engine hash it recorded, and to what it
//! is pinned to cover ([`Coverage`], measured by replaying it): offers said
//! yes and no to, offers in the other player's turn, offers for a granted
//! miracle, and yeses cast and reversed.
//!
//! **Never regenerate these files to make that test pass.** A red replay
//! here means a game below revision 1 no longer plays as it was recorded.
//! SHA256 as captured (08.12.2026):
//!
//! - `accept-s13.jsonl` `ba7adea25b5886e329ef536b78641d2a54348439246cc28a9901e7bbdea62d41`
//! - `decline-s11.jsonl` `8a59a57e2308c95cfc49984280999543f5ca50bfa7e0b86b4782d1ffba57f12c`
//! - `house-s7.jsonl` `1c6ceadcad373c4b5636f0399c9c4f990e583a23bb7bccbd90a597e8c7eed0a9`
//! - `lorehold-s17.jsonl` `f38a5ff2b0c9401364aa1ee0d0290a608fc73009bec2a36c2b5eeb5ad2fbff10`
//! - `twister-lorehold-s19.jsonl` `e8459b737b1cf089fc71fdf6e4937bf4da75f0a171d0ef377f18e1c92d1310e6`

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;
use baylee_core::generated::index::{ISLAND, METAMORPHOSIS_FANATIC, SWAMP, TIMETWISTER};
use baylee_core::preset::{GamePreset, SeatController};
use baylee_engine::choice::{Pending, PlayerAction, YesNoPrompt};
use baylee_engine::engine::Engine;
use baylee_gamehost::record::{Line, replay_exact};
use baylee_gamehost::{RegistryLookup, Session};

/// How a record answers a miracle offer; the house answers the rest.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// The house's own answer: yes where it can pay.
    House,
    /// No to every offer.
    No,
    /// Yes to every offer, also one the payment cannot follow.
    Yes,
}

/// One captured game: its file, its table and how it answers a miracle.
struct Game {
    file: &'static str,
    seed: u64,
    answer: Answer,
    /// Lorehold, the Historian starts on seat 0's battlefield: every
    /// instant and sorcery card in that hand has miracle {2}.
    lorehold: bool,
    /// Seat 0 opens with Timetwister in hand over three Islands and casts
    /// it at its first chance, so seat 1 draws its turn's first card in
    /// seat 0's turn: report 01a2357a's Metamorphosis Fanatic.
    twister: bool,
    /// What its replay shows it covers ([`coverage_of`]).
    covered: Coverage,
}

const GAMES: [Game; 5] = [
    Game {
        file: "house-s7.jsonl",
        seed: 7,
        answer: Answer::House,
        lorehold: false,
        twister: false,
        covered: Coverage {
            tally: Tally { yes: 3, no: 1 },
            off_turn: 0,
            granted: 0,
            cast: 3,
            reversed: 0,
        },
    },
    Game {
        file: "decline-s11.jsonl",
        seed: 11,
        answer: Answer::No,
        lorehold: false,
        twister: false,
        covered: Coverage {
            tally: Tally { yes: 0, no: 7 },
            off_turn: 1,
            granted: 0,
            cast: 0,
            reversed: 0,
        },
    },
    Game {
        file: "accept-s13.jsonl",
        seed: 13,
        answer: Answer::Yes,
        lorehold: false,
        twister: false,
        covered: Coverage {
            tally: Tally { yes: 4, no: 0 },
            off_turn: 1,
            granted: 0,
            cast: 4,
            reversed: 0,
        },
    },
    Game {
        file: "lorehold-s17.jsonl",
        seed: 17,
        answer: Answer::House,
        lorehold: true,
        twister: false,
        covered: Coverage {
            tally: Tally { yes: 0, no: 2 },
            off_turn: 1,
            granted: 0,
            cast: 0,
            reversed: 0,
        },
    },
    Game {
        file: "twister-lorehold-s19.jsonl",
        seed: 19,
        answer: Answer::Yes,
        lorehold: true,
        twister: true,
        covered: Coverage {
            tally: Tally { yes: 12, no: 0 },
            off_turn: 6,
            granted: 3,
            cast: 7,
            reversed: 5,
        },
    },
];

/// Inputs a captured game is cut at: enough turns for several first draws
/// of each seat, few enough to keep the fixture small.
const CAP: u32 = 320;

fn lines(cards: &[&str]) -> Vec<String> {
    cards.iter().map(|line| (*line).to_string()).collect()
}

/// Seat 0 draws Temporal Mastery and Banishing Stroke and casts Opt,
/// Brainstorm and Timetwister; seat 1 draws Metamorphosis Fanatic,
/// Thunderous Wrath and Reforge the Soul and casts Wheel of Fortune, so a
/// player's first draw of a turn also comes in the other player's turn.
fn table(game: &Game) -> GamePreset {
    let mine = baylee_cards::decks::from_lines(
        "Miracles UW",
        &lines(&[
            "8 Island",
            "7 Plains",
            "2 Lotus Petal",
            "4 Brainstorm",
            "2 Timetwister",
            "6 Temporal Mastery",
            "4 Banishing Stroke",
            "3 Opt",
            "3 Savannah Lions",
            "1 Lorehold, the Historian",
        ]),
        &[],
        &[],
    )
    .expect("the UW deck loads");
    let theirs = baylee_cards::decks::from_lines(
        "Miracles BR",
        &lines(&[
            "8 Swamp",
            "8 Mountain",
            "6 Metamorphosis Fanatic",
            "4 Thunderous Wrath",
            "3 Reforge the Soul",
            "2 Wheel of Fortune",
            "5 Grizzly Bears",
            "4 Brainstorm",
        ]),
        &[],
        &[],
    )
    .expect("the BR deck loads");
    let mut preset = baylee_cards::decks::preset_for(game.seed, &mine, &theirs);
    assert_eq!(
        preset.house_rules.rules_revision, 0,
        "these games are the rules before revision 1"
    );
    preset.house_rules.starting_player = Some(0);
    for seat in &mut preset.seats {
        seat.controller = SeatController::Open;
    }
    let lorehold = baylee_core::generated::index::LOREHOLD_THE_HISTORIAN;
    let at = preset.seats[0]
        .deck
        .iter()
        .position(|entry| entry.card == lorehold)
        .expect("Lorehold is in the UW deck");
    let entry = preset.seats[0].deck.remove(at);
    if game.lorehold {
        preset.seats[0].starting_battlefield.push(entry);
    }
    if game.twister {
        let mut take = |card| {
            let deck = &mut preset.seats[0].deck;
            let at = deck
                .iter()
                .position(|entry| entry.card == card)
                .expect("the UW deck holds it");
            deck.remove(at)
        };
        let twister = take(TIMETWISTER);
        let islands = [take(ISLAND), take(ISLAND), take(ISLAND)];
        preset.seats[0].starting_hand = Some(vec![twister]);
        preset.seats[0].starting_battlefield.extend(islands);
        // Seat 1 has two Swamps out and nothing but Metamorphosis Fanatic
        // ({1}{B} miracle) to draw, so the first card the Timetwister
        // makes it draw is a miracle in seat 0's turn.
        let theirs = &mut preset.seats[1];
        let swamp = |entry: &&baylee_core::preset::DeckEntry| entry.card == SWAMP;
        let swamps: Vec<_> = theirs.deck.iter().filter(swamp).take(2).copied().collect();
        let fanatic = *theirs
            .deck
            .iter()
            .find(|entry| entry.card == METAMORPHOSIS_FANATIC)
            .expect("the BR deck holds the Fanatic");
        theirs.starting_battlefield.extend(swamps);
        theirs.deck = vec![fanatic; theirs.deck.len() - 2];
    }
    preset
}

/// Seat 0's Timetwister cast at its first chance in its own main phase,
/// the stack empty, where [`Game::twister`] asks for it.
fn twister_cast(session: &Session, pending: &Pending) -> Option<PlayerAction> {
    let Pending::Priority { player, legal } = pending else {
        return None;
    };
    let state = session.state();
    if player.get() != 0
        || state.turn.active != *player
        || state.turn.phase != baylee_engine::turn::Phase::FirstMain
        || !state.zones.stack_is_empty()
    {
        return None;
    }
    legal
        .castable
        .iter()
        .copied()
        .find(|id| {
            state
                .object(*id)
                .and_then(|object| object.card)
                .is_some_and(|print| print.index == TIMETWISTER)
        })
        .map(|card| PlayerAction::CastSpell { card })
}

/// What a game met on the way: how often each miracle answer was given.
#[derive(Debug, Default, PartialEq, Eq)]
struct Tally {
    yes: u32,
    no: u32,
}

fn miracle_offer(pending: &Pending) -> bool {
    matches!(
        pending,
        Pending::YesNo {
            prompt: YesNoPrompt::Miracle { .. },
            ..
        }
    )
}

fn count(tally: &mut Tally, pending: &Pending, action: &PlayerAction) {
    if miracle_offer(pending) {
        match action {
            PlayerAction::YesNo(true) => tally.yes += 1,
            PlayerAction::YesNo(false) => tally.no += 1,
            _ => {}
        }
    }
}

/// Plays `game` to [`CAP`] inputs or its end, recorded.
fn play(game: &Game) -> (Vec<u8>, Tally) {
    let mut session =
        Session::new_recorded(&table(game), "test").expect("the miracle table builds");
    session.tell_time(1_000);
    session.pump();
    let mut tally = Tally::default();
    for n in 0..CAP {
        let pending = session.pending().clone();
        if matches!(pending, Pending::GameOver(_)) {
            break;
        }
        let seat = pending.asked().expect("somebody is asked");
        let scripted = if game.twister {
            twister_cast(&session, &pending)
        } else {
            None
        };
        let action = match (game.answer, miracle_offer(&pending), scripted) {
            (_, _, Some(cast)) => cast,
            (Answer::No, true, None) => PlayerAction::YesNo(false),
            (Answer::Yes, true, None) => PlayerAction::YesNo(true),
            _ => session
                .house_action(seat)
                .expect("the house answers every question"),
        };
        count(&mut tally, &pending, &action);
        session.tell_time(1_000 + u64::from(n));
        session.act(seat, action).expect("the answer stands");
    }
    (session.take_record(), tally)
}

fn fixture(file: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/miracle_records")
        .join(file)
}

/// Writes [`GAMES`] into `tests/miracle_records/`. Run once, on the engine
/// the records are to hold (origin/main `3ed0ce33c`, before revision 1's
/// miracle). Never to make a red replay green.
#[test]
#[ignore = "writes the fixtures; run by hand on the engine they pin"]
fn capture_miracle_records() {
    for game in &GAMES {
        let (record, tally) = play(game);
        assert!(
            tally.yes + tally.no > 0,
            "{}: no miracle was offered: {tally:?}",
            game.file
        );
        std::fs::write(fixture(game.file), &record).expect("the fixture is written");
        eprintln!("{}: {tally:?}, {} bytes", game.file, record.len());
    }
}

/// What a replay of a record shows it covers.
#[derive(Debug, Default, PartialEq, Eq)]
struct Coverage {
    /// The miracle offers said yes and no to, as captured.
    tally: Tally,
    /// Offers asked of a player in another player's turn: the path of report
    /// 01a2357a (a draw in the other turn offered at a later empty stack).
    off_turn: u32,
    /// Offers for a card that prints no miracle (Lorehold's grant).
    granted: u32,
    /// Yes answers whose card was then cast.
    cast: u32,
    /// Yes answers whose cast was reversed, the card kept in hand.
    reversed: u32,
}

/// Steps through `record` as [`replay_exact`] does, every engine hash
/// checked, noting what the miracle offers it answers covered.
fn coverage_of(record: &[u8]) -> Coverage {
    let mut engine: Option<Engine<RegistryLookup>> = None;
    let mut coverage = Coverage::default();
    let mut accepted: Vec<(baylee_core::ids::ObjectId, bool)> = Vec::new();
    for raw in record.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
        match serde_json::from_slice::<Line>(raw).expect("a record line") {
            Line::Header { preset, hash, .. } => {
                let built = Engine::new(&preset, RegistryLookup).expect("the table builds");
                assert_eq!(format!("{:016x}", built.snapshot_hash()), hash);
                assert_eq!(built.state().rules_revision, 0);
                engine = Some(built);
            }
            Line::Input {
                n,
                seat,
                action,
                hash,
                ..
            } => {
                let engine = engine.as_mut().expect("the header comes first");
                let pending = engine.pending().clone();
                count(&mut coverage.tally, &pending, &action);
                if let Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::Miracle { card },
                    ..
                } = pending
                {
                    let state = engine.state();
                    if player != state.turn.active {
                        coverage.off_turn += 1;
                    }
                    let printed = state
                        .object(card)
                        .and_then(|object| object.card)
                        .and_then(|print| baylee_cards::by_index(print.index))
                        .is_some_and(|def| def.faces[0].miracle.is_some());
                    if !printed {
                        coverage.granted += 1;
                    }
                    if action == PlayerAction::YesNo(true) {
                        accepted.push((card, false));
                    }
                }
                engine
                    .apply(baylee_core::ids::PlayerId::new(seat), action)
                    .unwrap_or_else(|e| panic!("input {n} is refused: {e:?}"));
                assert_eq!(
                    format!("{:016x}", engine.snapshot_hash()),
                    hash,
                    "input {n} leaves another engine than it recorded"
                );
                for (card, cast) in &mut accepted {
                    *cast |= engine
                        .state()
                        .object(*card)
                        .is_some_and(|object| object.zone == baylee_engine::zone::Zone::Stack);
                }
            }
            _ => {}
        }
    }
    for (_, cast) in accepted {
        if cast {
            coverage.cast += 1;
        } else {
            coverage.reversed += 1;
        }
    }
    coverage
}

/// Every captured game replays exactly, through the very miracle offers it
/// was captured with, and covers what it is pinned to. A question the
/// record never answered (a reveal at the draw) would have the record's
/// next answer refused.
#[test]
fn the_revision_0_miracle_records_replay_exactly() {
    let mut differ = Vec::new();
    for game in &GAMES {
        let record = std::fs::read(fixture(game.file)).expect("the fixture is there");
        let replayed = replay_exact(&record)
            .unwrap_or_else(|e| panic!("{} does not replay exactly: {e:?}", game.file));
        assert!(replayed.inputs > 0);
        let coverage = coverage_of(&record);
        eprintln!("{}: {coverage:?}", game.file);
        if coverage != game.covered {
            differ.push(game.file);
        }
    }
    assert!(differ.is_empty(), "covers other than pinned: {differ:?}");
}
