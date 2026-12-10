//! Older datasets stay valid: every output of the five encoders on two
//! scripted games, hashed and pinned.
//!
//! Each game is played once per encoder. What convert4 and the runtime read
//! from an encoder — each seat's passive state when its memory changes, and
//! per decision the state, the candidates, the teacher target of the scripted
//! answer and its decoding (and for Encoders 7 to 9 the announce-before-payment
//! menu) — goes into one SHA-256 as `serde_json` bytes, which print an `f32`
//! exactly and the same way on every platform.
//!
//! The digests were taken at 6934c1c2c, before the encoders learnt PR #410's
//! foretell action; neither game asks anything #410 added. A change that means
//! to alter an older encoding is a new encoder version, not a new digest here.
//! If a digest moves only because an engine or card change altered the game
//! itself, take the new one from the parent of your change, never from your
//! own build. `BAYLEE_PRINT_ENCODER_PINS=1` prints them.

use std::fmt::Write as _;

use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction, timeout_answer};
use baylee_view::{Phase, Step};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::{Encoder, P0, P1, Seat, Table};
use crate::features4::{SeatKnowledge4, decode_action4, encode_teacher_action4};
use crate::features7::encode_candidates7;

/// The answer to each question of a scripted game, and `None` once it has
/// gone far enough.
type Script = fn(&Table, &Pending) -> Option<PlayerAction>;

fn feed(hasher: &mut Sha256, value: &impl Serialize) {
    hasher.update(serde_json::to_vec(value).expect("encodings serialize"));
    hasher.update(b"\n");
}

/// Plays `script` on a fresh `table()` and hashes everything `encoder` writes
/// on the way.
fn digest(encoder: Encoder, table: fn() -> Table, script: Script) -> (String, usize) {
    let mut table = table();
    let mut knowledge = [P0, P1].map(|seat| SeatKnowledge4::from_preset(&table.preset, seat));
    let mut hasher = Sha256::new();
    let mut decisions = 0;
    while let Some(action) = script(&table, table.session.pending()) {
        let seat = table.session.pending().asked().expect("a question is open");
        let (pending, view) = encoder.view_for(&table.session, seat);
        // Every seat observes the table before the answer, the deciding seat
        // through its own deciding view, as convert4 replays a game.
        for (other, memory) in [P0, P1].into_iter().zip(&mut knowledge) {
            let observed = if other == seat {
                view.clone()
            } else {
                encoder.observe(&table.session, other)
            };
            if encoder.remember(memory, &observed) {
                feed(&mut hasher, &encoder.state(&observed, None, Some(memory)));
            }
        }
        let memory = &knowledge[usize::from(seat.get())];
        let (state, candidates) = encoder.encode(&view, &pending, Some(memory));
        let target = encode_teacher_action4(&candidates, &pending, &action);
        let decoded = target
            .as_ref()
            .and_then(|target| decode_action4(&candidates, &view, &pending, target));
        feed(&mut hasher, &(&state, &candidates, &target, &decoded));
        if encoder != Encoder::V4 {
            let announced =
                encode_candidates7(&state, &view, &pending).map_err(|limit| limit.required);
            feed(&mut hasher, &announced);
        }
        table
            .session
            .act(seat, action)
            .expect("the script answers legally");
        decisions += 1;
    }
    let hex = hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            write!(hex, "{byte:02x}").expect("write to a String");
            hex
        });
    (hex, decisions)
}

/// Taps `seat`'s lands one at a time, then casts `spell`; `None` once it has
/// nothing to do. Mana abilities a land has by its basic type come first,
/// then printed ones (Wastes).
fn tap_then_cast(
    table: &Table,
    pending: &Pending,
    seat: PlayerId,
    spell: &str,
) -> Option<PlayerAction> {
    let Pending::Priority { player, legal } = pending else {
        return None;
    };
    if *player != seat {
        return None;
    }
    let card = table
        .session
        .observe_view(seat)
        .hand
        .iter()
        .find(|card| card.name == spell)
        .map(|card| card.id)?;
    if legal.castable.contains(&card) {
        return Some(PlayerAction::CastSpell { card });
    }
    if let Some(&source) = legal.mana_abilities.first() {
        return Some(PlayerAction::ActivateManaAbility { source });
    }
    legal
        .abilities
        .first()
        .map(|&(source, ability_index)| PlayerAction::ActivateAbility {
            source,
            ability_index,
        })
}

/// Fireball for X = 1 at the other player on its caster's first main phase,
/// then everything else answered by default to the end of turn 1.
fn fireball(table: &Table, pending: &Pending) -> Option<PlayerAction> {
    if table.session.state().turn.number > 1 {
        return None;
    }
    let view = table.session.observe_view(P0);
    if view.phase == Phase::FirstMain
        && view.stack.is_empty()
        && let Some(action) = tap_then_cast(table, pending, P0, "Fireball")
    {
        return Some(action);
    }
    match pending {
        Pending::ChooseCastMode { .. } => Some(PlayerAction::ChooseMode(0)),
        Pending::ChooseNumber { .. } => Some(PlayerAction::ChooseNumber(1)),
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![P1],
        }),
        _ => timeout_answer(pending),
    }
}

fn fireball_table() -> Table {
    Table::new(
        12,
        "Forest",
        [
            Seat {
                hand: &["Fireball"],
                battlefield: &["Mountain", "Wastes", "Wastes"],
            },
            Seat {
                hand: &[],
                battlefield: &[],
            },
        ],
    )
}

/// Every creature attacks the other player, every blocker blocks the next
/// attacker, and the attacker's Giant Growth goes on its first attacker once
/// blocks are declared; everything else answered by default to the end of
/// turn 3.
fn combat(table: &Table, pending: &Pending) -> Option<PlayerAction> {
    if table.session.state().turn.number > 3 {
        return None;
    }
    match pending {
        Pending::ChooseAttackers {
            attackers,
            defenders,
            ..
        } => {
            let defender = *defenders.first()?;
            Some(PlayerAction::DeclareAttackers {
                attackers: attackers.iter().map(|&id| (id, defender)).collect(),
            })
        }
        Pending::ChooseBlockers { blockers, .. } => {
            let mut declared: Vec<(_, _)> = Vec::new();
            for option in blockers {
                if let Some(&attacker) = option
                    .attackers
                    .iter()
                    .find(|attacker| !declared.iter().any(|(_, taken)| taken == *attacker))
                {
                    declared.push((option.blocker, attacker));
                }
            }
            Some(PlayerAction::DeclareBlockers { blockers: declared })
        }
        Pending::ChooseTargets { options, .. } => Some(PlayerAction::ChooseTargets {
            objects: options.first().copied().into_iter().collect(),
            players: Vec::new(),
        }),
        Pending::Priority { player, .. }
            if *player == P0
                && table.session.observe_view(P0).step == Step::DeclareBlockers
                && table.session.observe_view(P0).stack.is_empty() =>
        {
            tap_then_cast(table, pending, P0, "Giant Growth").or_else(|| timeout_answer(pending))
        }
        _ => timeout_answer(pending),
    }
}

fn combat_table() -> Table {
    Table::new(
        7,
        "Forest",
        [
            Seat {
                hand: &["Giant Growth"],
                battlefield: &["Grizzly Bears", "Grizzly Bears", "Forest"],
            },
            Seat {
                hand: &["Giant Growth"],
                battlefield: &["Grizzly Bears", "Llanowar Elves", "Forest"],
            },
        ],
    )
}

/// A scripted game: the table it starts from and its answers.
struct Game {
    name: &'static str,
    table: fn() -> Table,
    script: Script,
}

const GAMES: [Game; 2] = [
    Game {
        name: "fireball",
        table: fireball_table,
        script: fireball,
    },
    Game {
        name: "combat",
        table: combat_table,
        script: combat,
    },
];

/// Per encoder, the digest of each of [`GAMES`], from 6934c1c2c; fireball's
/// moved with #420, which stopped the view naming targets for objects off the
/// stack (`object_targets`). The encoders did not change: the game's view
/// did, and the knowledge encoder reads `target_objects`. Retaken with the
/// encoders as they were before that merge.
const PINNED: [(Encoder, [&str; 2]); 6] = [
    (
        Encoder::V4,
        [
            "e3c50fbe51dece1d9763d322ad5b0c5fdac96f1ee375a9ec0a3bea59f3259557",
            "b9fe402b7bfda9831257ae444acac5188f3e33fd3717622dc4c72440b6a62a81",
        ],
    ),
    (
        Encoder::V7,
        [
            "f5f6c3fb4bf547312c39b5de1f666d3351d56e25846edc52b21419905af4636d",
            "b5288f526f78104faed5ebe6b2fb75dfab07357330c4a40126836235842b5da9",
        ],
    ),
    (
        Encoder::V8,
        [
            "1b56590566835fb1f5f2132c2e1cad6a2bf8456843bcf44a1bcd135aaf05969a",
            "2c8588f82241f1c175ba57d88074705f5fe6a15c8947f64de040c39f9a58b5f6",
        ],
    ),
    (
        Encoder::V9,
        [
            "e2574d5d0bab83fadc55059e5719215a718b12af9eed439ad4967c3f59d680be",
            "a931690c161fdc7d7fa9f18c1db25df86d50b999d1bde5f216197042457a8923",
        ],
    ),
    (
        Encoder::V10,
        [
            "5bfe6d784c5708737207d81dc174bf202d196a1f07b08f2c104868f3de51d833",
            "8e32b680ae5cff6931a0c2703c801b1e50bb097fa726f5eaafedba0bdbf5dc00",
        ],
    ),
    (
        Encoder::V11,
        [
            "8059e3548fb84c96311b37af6d1a254f91efe734c67949eabf73b13af345792b",
            "305a6448366ebbf6c3cb5ee6661986ffffa7dd0a22f44b0e7370c66e516d2b3a",
        ],
    ),
];

#[test]
fn every_encoder_writes_the_scripted_games_as_it_did_before_410() {
    assert_eq!(
        PINNED.map(|(encoder, _)| encoder),
        Encoder::ALL,
        "every encoder is pinned"
    );
    let print = std::env::var_os("BAYLEE_PRINT_ENCODER_PINS").is_some();
    let mut moved = Vec::new();
    for (encoder, pins) in PINNED {
        for (
            Game {
                name: game,
                table,
                script,
            },
            pin,
        ) in GAMES.into_iter().zip(pins)
        {
            let (actual, decisions) = digest(encoder, table, script);
            if print {
                eprintln!("{encoder:?} {game}: {actual} over {decisions} decisions");
            }
            assert!(
                decisions > 10,
                "{encoder:?} {game}: only {decisions} decisions"
            );
            if actual != pin {
                moved.push(format!("{encoder:?} {game}: {actual}"));
            }
        }
    }
    assert!(moved.is_empty(), "encodings moved: {moved:#?}");
}
