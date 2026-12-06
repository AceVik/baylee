//! The Encoder 11 columns on real tables, against Encoder 10 and against the
//! engine's own target questions.

use baylee_cards_dsl::KeywordSet;
use baylee_core::types::{TargetSide, TypeSet};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::PlayerView;

use super::*;
use crate::encoder_contract::{Encoder, P0, P1, Seat, Table};
use crate::features4::EncodedCandidates4;

const LANDS: [&str; 4] = ["Plains", "Plains", "Forest", "Mountain"];

/// A creature of the pool printed with `keyword` and nothing the table must
/// answer when it enters.
fn creature_with(keyword: KeywordSet) -> &'static str {
    baylee_cards::all()
        .find(|card| {
            card.keywords.contains(keyword)
                && card.faces.len() == 1
                && card.faces[0].types.contains(TypeSet::CREATURE)
                && card.faces[0].types.contains(TypeSet::CREATURE)
                && card.abilities_for_face(0).iter().all(|a| {
                    !matches!(
                        a,
                        AbilityDef::Triggered { .. } | AbilityDef::Activated { .. }
                    )
                })
        })
        .unwrap_or_else(|| panic!("the pool prints a plain creature with {keyword:?}"))
        .name()
}

fn table(spell: &str, mine: &[&str], theirs: &[&str]) -> Table {
    let mut own: Vec<&str> = LANDS.to_vec();
    own.extend_from_slice(mine);
    Table::new(
        3,
        "Plains",
        [
            Seat {
                hand: std::slice::from_ref(&spell),
                battlefield: &own,
            },
            Seat {
                hand: &[],
                battlefield: theirs,
            },
        ],
    )
}

/// P0 at priority in its main phase, as Encoder 11 reads it.
fn at_priority(table: &mut Table) -> (Pending, PlayerView) {
    table.reach_main(P0);
    table.tap_lands(P0);
    Encoder::V11.view_for(&table.session, P0)
}

/// The Priority candidate casting `spell`.
fn cast_candidate<'a>(
    candidates: &'a EncodedCandidates4,
    view: &PlayerView,
    spell: &str,
) -> &'a Candidate4 {
    candidates
        .candidates
        .iter()
        .find(|c| match c.action {
            Some(PlayerAction::CastSpell { card }) => {
                view.hand.iter().any(|h| h.id == card && h.name == spell)
            }
            _ => false,
        })
        .unwrap_or_else(|| panic!("{spell} is castable"))
}

/// (read, side, own, teammate, opponent) of the cast candidate, counts in whole targets.
fn reading(candidate: &Candidate4) -> (f32, f32, usize, usize, usize) {
    let count = |column: usize| (candidate.feat[column] * COUNT_CAP).round() as usize;
    (
        candidate.feat[READ_COLUMN],
        candidate.feat[SIDE_COLUMN],
        count(OWN_COLUMN),
        count(TEAMMATE_COLUMN),
        count(OPPONENT_COLUMN),
    )
}

fn read_cast(spell: &str, mine: &[&str], theirs: &[&str]) -> (f32, f32, usize, usize, usize) {
    let mut table = table(spell, mine, theirs);
    let (pending, view) = at_priority(&mut table);
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let candidates = encode_candidates11(&state, &view, &pending);
    reading(cast_candidate(&candidates, &view, spell))
}

#[test]
fn the_column_tables_are_frozen() {
    assert_eq!(ENTITY_FEAT_WIDTH11, ENTITY_FEAT_WIDTH7 + 3 + 38);
    assert_eq!(CAND_FEAT_WIDTH11, CAND_FEAT_WIDTH7 + 5);
    assert_eq!(
        KEYWORD_COLUMN_START + KEYWORD_COLUMNS.len(),
        ENTITY_FEAT_WIDTH11
    );
    let bits: Vec<u32> = KEYWORD_COLUMNS
        .iter()
        .map(|k| k.bits().trailing_zeros())
        .collect();
    assert_eq!(
        bits,
        [
            5, 14, 31, 6, 29, 36, 0, 1, 2, 3, 4, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20,
            21, 22, 23, 24, 28, 34, 38, 39, 40, 41, 42, 43, 127, 46
        ],
        "a column never moves; a keyword is only appended"
    );
    let mut seen = KEYWORD_COLUMNS.to_vec();
    seen.sort_by_key(|k| k.bits());
    seen.dedup();
    assert_eq!(seen.len(), KEYWORD_COLUMNS.len());
}

#[test]
fn every_entity_keeps_encoder_ten_and_gains_columns() {
    let mut table = table("Giant Growth", &["Grizzly Bears"], &["Hill Giant"]);
    let (pending, view) = at_priority(&mut table);
    let ten = encode_state7(&view, Some(&pending), None, &[None, None]);
    let eleven = encode_state11(&view, Some(&pending), None, &[None, None]);
    assert_eq!(ten.entity_feat.len(), eleven.entity_feat.len());
    for (a, b) in ten.entity_feat.iter().zip(&eleven.entity_feat) {
        assert_eq!(a.len(), ENTITY_FEAT_WIDTH7);
        assert_eq!(b.len(), ENTITY_FEAT_WIDTH11);
        assert_eq!(a[..], b[..ENTITY_FEAT_WIDTH7]);
    }
    assert_eq!(ten.entity_object_ids, eleven.entity_object_ids);
    assert_eq!(ten.seat_feat, eleven.seat_feat);
    assert_eq!(ten.global_feat, eleven.global_feat);
}

use crate::features7::encode_state7;

fn row_of<'a>(state: &'a EncodedState4, view: &PlayerView, name: &str) -> &'a [f32] {
    let id = view
        .battlefield
        .iter()
        .find(|o| o.name.as_str() == name)
        .unwrap_or_else(|| panic!("{name} is on the battlefield"))
        .id;
    &state.entity_feat[state.find_entity(id).expect("an entity row")]
}

#[test]
fn keywords_are_one_column_each() {
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    let shroud = creature_with(KeywordSet::SHROUD);
    let mut table = table("Giant Growth", &[hexproof], &[shroud]);
    let (pending, view) = at_priority(&mut table);
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let column = |keyword: KeywordSet| {
        KEYWORD_COLUMN_START
            + KEYWORD_COLUMNS
                .iter()
                .position(|k| *k == keyword)
                .expect("a column")
    };
    let mine = row_of(&state, &view, hexproof);
    assert_eq!(mine[column(KeywordSet::HEXPROOF)], 1.0);
    assert_eq!(mine[column(KeywordSet::SHROUD)], 0.0);
    let theirs = row_of(&state, &view, shroud);
    assert_eq!(theirs[column(KeywordSet::SHROUD)], 1.0);
    assert_eq!(theirs[column(KeywordSet::HEXPROOF)], 0.0);
    // Encoder 7 packed the two into one column; the sum is still there.
    assert_eq!(mine[108], 1.0);
    assert_eq!(theirs[108], 2.0);
    // The lands carry none.
    let land = row_of(&state, &view, "Plains");
    assert!(land[KEYWORD_COLUMN_START..].iter().all(|v| *v == 0.0));
}

#[test]
fn an_opponents_hexproof_is_out_of_reach_and_ones_own_is_not() {
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    let shroud = creature_with(KeywordSet::SHROUD);
    let mut table = table("Giant Growth", &[hexproof, shroud], &[hexproof, shroud]);
    let (pending, view) = at_priority(&mut table);
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let flags = |controller: PlayerId, name: &str| {
        let id = view
            .battlefield
            .iter()
            .find(|o| o.controller == controller && o.name.as_str() == name)
            .expect("on the table")
            .id;
        state.entity_feat[state.find_entity(id).expect("a row")][UNTARGETABLE_COLUMN]
    };
    assert_eq!(
        flags(P0, hexproof),
        0.0,
        "hexproof only turns opponents away"
    );
    assert_eq!(flags(P1, hexproof), 1.0);
    assert_eq!(flags(P0, shroud), 1.0, "shroud turns everyone away");
    assert_eq!(flags(P1, shroud), 1.0);
}

#[test]
fn a_teammate_is_told_from_an_opponent() {
    let mut table = table("Giant Growth", &["Grizzly Bears"], &["Hill Giant"]);
    let (pending, view) = at_priority(&mut table);
    let apart = encode_state11(&view, Some(&pending), None, &[None, None]);
    let allied = encode_state11(&view, Some(&pending), None, &[Some(0), Some(0)]);
    for (name, mine) in [("Grizzly Bears", 0.0), ("Hill Giant", 1.0)] {
        assert_eq!(row_of(&apart, &view, name)[CONTROLLER_TEAMMATE_COLUMN], 0.0);
        assert_eq!(
            row_of(&allied, &view, name)[CONTROLLER_TEAMMATE_COLUMN],
            mine
        );
        assert_eq!(row_of(&allied, &view, name)[OWNER_TEAMMATE_COLUMN], mine);
    }
}

#[test]
fn a_hexproof_board_leaves_removal_no_opposing_target() {
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    let spell = "Swords to Plowshares";
    let (read, side, own, mate, opponent) = read_cast(spell, &["Grizzly Bears"], &[hexproof]);
    assert_eq!((read, side), (1.0, 1.0), "removal wants the other side");
    assert_eq!(
        (own, mate, opponent),
        (1, 0, 0),
        "only my own creature is legal"
    );
    let (_, _, _, _, open) = read_cast(spell, &["Grizzly Bears"], &["Hill Giant"]);
    assert_eq!(
        open, 1,
        "the same spell finds the giant when it is not hexproof"
    );
}

#[test]
fn shroud_takes_a_permanent_from_every_side() {
    let shroud = creature_with(KeywordSet::SHROUD);
    let (_, _, own, _, opponent) = read_cast(
        "Swords to Plowshares",
        &[shroud, "Grizzly Bears"],
        &[shroud],
    );
    assert_eq!((own, opponent), (1, 0), "only the bears");
}

#[test]
fn a_pump_wants_this_seat_and_sees_both_sides() {
    let (read, side, own, _, opponent) =
        read_cast("Giant Growth", &["Grizzly Bears"], &["Hill Giant"]);
    assert_eq!((read, side, own, opponent), (1.0, -1.0, 1, 1));
}

#[test]
fn a_teammates_permanents_count_apart_from_an_opponents() {
    let mut table = table("Swords to Plowshares", &["Grizzly Bears"], &["Hill Giant"]);
    let (pending, view) = at_priority(&mut table);
    let state = encode_state11(&view, Some(&pending), None, &[Some(0), Some(0)]);
    let candidates = encode_candidates11(&state, &view, &pending);
    let (_, _, own, mate, opponent) =
        reading(cast_candidate(&candidates, &view, "Swords to Plowshares"));
    assert_eq!((own, mate, opponent), (1, 1, 0));
}

#[test]
fn any_target_counts_the_players_too() {
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    let (_, side, own, _, opponent) = read_cast("Lightning Bolt", &["Grizzly Bears"], &[hexproof]);
    assert_eq!(side, 1.0);
    assert_eq!(
        (own, opponent),
        (2, 1),
        "me and my bears, their player only"
    );
}

#[test]
fn the_count_is_the_engines_own_option_list() {
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    for theirs in [
        vec![hexproof],
        vec!["Hill Giant"],
        vec!["Hill Giant", hexproof],
    ] {
        let spell = "Swords to Plowshares";
        let mut table = table(spell, &["Grizzly Bears"], &theirs);
        let (pending, view) = at_priority(&mut table);
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let read = reading(cast_candidate(
            &encode_candidates11(&state, &view, &pending),
            &view,
            spell,
        ));
        let card = table.in_hand(P0, spell);
        table
            .session
            .act(P0, PlayerAction::CastSpell { card })
            .expect("cast");
        let Pending::ChooseTargets { options, .. } = table.session.pending().clone() else {
            panic!("a target question");
        };
        let view = table.session.observe_view(P0);
        let by = |own: bool| {
            options
                .iter()
                .filter(|id| {
                    view.object(**id)
                        .is_some_and(|o| (o.controller == P0) == own)
                })
                .count()
        };
        assert_eq!((read.2, read.4), (by(true), by(false)), "{theirs:?}");
    }
}

#[test]
fn every_row_widens_and_the_old_columns_stay() {
    let mut table = table("Giant Growth", &["Grizzly Bears"], &["Hill Giant"]);
    let (pending, view) = at_priority(&mut table);
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    let ten = crate::features10::encode_candidates10(&state, &view, &pending);
    let eleven = encode_candidates11(&state, &view, &pending);
    assert_eq!(ten.candidates.len(), eleven.candidates.len());
    let mut read = 0;
    for (a, b) in ten.candidates.iter().zip(&eleven.candidates) {
        assert_eq!(b.feat.len(), CAND_FEAT_WIDTH11);
        assert_eq!(a.feat[..], b.feat[..CAND_FEAT_WIDTH7]);
        read += usize::from(b.feat[READ_COLUMN] != 0.0);
    }
    assert!(read > 0, "the pump is read");
    // Questions with no spell to read leave the columns zero.
    let mut ask = table;
    let card = ask.in_hand(P0, "Giant Growth");
    ask.session
        .act(P0, PlayerAction::CastSpell { card })
        .expect("cast");
    let (pending, view) = Encoder::V11.view_for(&ask.session, P0);
    assert!(matches!(pending, Pending::ChooseTargets { .. }));
    let state = encode_state11(&view, Some(&pending), None, &[None, None]);
    for candidate in encode_candidates11(&state, &view, &pending).candidates {
        assert!(candidate.feat[CAND_FEAT_WIDTH7..].iter().all(|v| *v == 0.0));
        let _ = TargetSide::Helpful;
    }
}

/// Where the positions the trainer's equality test reads are kept.
fn fixture_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/trainer/testdata/encoder11_positions.json")
}

fn position(
    name: &str,
    state: &EncodedState4,
    candidates: &EncodedCandidates4,
) -> serde_json::Value {
    serde_json::json!({
        "name": name,
        "entity_feat": state.entity_feat,
        "seat_feat": state.seat_feat,
        "global_feat": state.global_feat,
        "edges": state.edges,
        "cand_feat": candidates.candidates.iter().map(|c| &c.feat).collect::<Vec<_>>(),
        "cand_entity_idx": candidates.candidates.iter().map(|c| c.entity_idx).collect::<Vec<_>>(),
        "cand_seat_idx": candidates.candidates.iter().map(|c| c.rel_seat_idx).collect::<Vec<_>>(),
    })
}

/// A few Encoder 11 positions with the new columns live: removal against a
/// hexproof board and a pump at priority, then the pump's target question.
fn positions() -> serde_json::Value {
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    let mut out = Vec::new();
    for (name, spell, theirs) in [
        (
            "removal against a hexproof board",
            "Swords to Plowshares",
            vec![hexproof],
        ),
        (
            "a pump over both boards",
            "Giant Growth",
            vec!["Hill Giant", hexproof],
        ),
    ] {
        let mut table = table(spell, &["Grizzly Bears"], &theirs);
        let (pending, view) = at_priority(&mut table);
        let state = encode_state11(&view, Some(&pending), None, &[Some(0), Some(0)]);
        out.push(position(
            name,
            &state,
            &encode_candidates11(&state, &view, &pending),
        ));
        if spell == "Giant Growth" {
            let card = table.in_hand(P0, spell);
            table
                .session
                .act(P0, PlayerAction::CastSpell { card })
                .expect("cast");
            let (pending, view) = Encoder::V11.view_for(&table.session, P0);
            let state = encode_state11(&view, Some(&pending), None, &[Some(0), Some(0)]);
            out.push(position(
                "the pump's target question",
                &state,
                &encode_candidates11(&state, &view, &pending),
            ));
        }
    }
    serde_json::json!({
        "entity_feat_width": ENTITY_FEAT_WIDTH11,
        "cand_feat_width": CAND_FEAT_WIDTH11,
        "positions": out,
    })
}

/// The trainer proves a warm-started net reads these as the Encoder 10 net
/// did. `BAYLEE_WRITE_E11_FIXTURE=1 cargo test -p baylee-train
/// features11::tests::the_trainers_positions` rewrites them.
#[test]
fn the_trainers_positions_are_the_encoders_own() {
    let now = positions();
    let path = fixture_path();
    if std::env::var_os("BAYLEE_WRITE_E11_FIXTURE").is_some() {
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("directory");
        std::fs::write(&path, serde_json::to_vec(&now).expect("json")).expect("fixture");
    }
    let kept: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("the committed fixture"))
            .expect("fixture json");
    assert_eq!(kept, now, "the encoder moved; regenerate the fixture");
}

/// One recorded game of a hexproof board and a removal spell, played out by
/// defaults after the cast.
fn recorded_game() -> Vec<u8> {
    use baylee_core::preset::{AIProfile, FormatId};
    let hexproof = creature_with(KeywordSet::HEXPROOF);
    let deck = crate::housedeck::HouseDeck::named("victory").expect("the victory house deck");
    let mut preset = crate::selfplay::table_for(5, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    preset.format = FormatId::Freeform;
    preset.modifiers.clear();
    let own: Vec<_> = ["Plains", "Plains", "Grizzly Bears"]
        .into_iter()
        .map(crate::encoder_contract::card)
        .collect();
    for (spec, (hand, field)) in preset.seats.iter_mut().zip([
        (vec!["Swords to Plowshares"], own),
        (vec![], vec![crate::encoder_contract::card(hexproof)]),
    ]) {
        spec.deck = vec![crate::encoder_contract::card("Plains"); 32];
        spec.commanders.clear();
        spec.sideboard.clear();
        spec.starting_life = Some(20);
        spec.starting_hand = Some(
            hand.into_iter()
                .map(crate::encoder_contract::card)
                .collect(),
        );
        spec.starting_battlefield = field;
    }
    let mut session =
        baylee_gamehost::Session::new_recorded(&preset, "encoder11-record").expect("a game");
    assert!(session.take_over(P0) && session.take_over(P1));
    let mut table = Table { preset, session };
    table.reach_main(P0);
    table.tap_lands(P0);
    let card = table.in_hand(P0, "Swords to Plowshares");
    table
        .session
        .act(P0, PlayerAction::CastSpell { card })
        .expect("cast");
    let Pending::ChooseTargets { options, .. } = table.session.pending().clone() else {
        panic!("a target question");
    };
    table
        .session
        .act(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![options[0]],
                players: vec![],
            },
        )
        .expect("a legal target");
    table
        .session
        .act(P1, PlayerAction::Concede)
        .expect("concede");
    table.session.take_record()
}

#[test]
fn conversion_writes_encoder_ten_as_it_was_and_eleven_beside_it() {
    let record = recorded_game();
    let frames = |encoder: u32| {
        let mut steps = Vec::new();
        crate::convert4::stream_game4_with_encoder(
            &record,
            1,
            true,
            None,
            None,
            None,
            true,
            encoder,
            |step| {
                steps.push(step);
                Ok(())
            },
        )
        .expect("the record converts");
        steps
    };
    let (ten, eleven) = (frames(10), frames(11));
    assert_eq!(ten.len(), eleven.len());
    assert!(ten.len() > 10);
    let mut widened = 0;
    for (a, b) in ten.iter().zip(&eleven) {
        assert!(
            a.state
                .entity_feat
                .iter()
                .all(|r| r.len() == ENTITY_FEAT_WIDTH7)
        );
        assert!(
            b.state
                .entity_feat
                .iter()
                .all(|r| r.len() == ENTITY_FEAT_WIDTH11)
        );
        for (x, y) in a.state.entity_feat.iter().zip(&b.state.entity_feat) {
            assert_eq!(x[..], y[..ENTITY_FEAT_WIDTH7]);
        }
        assert_eq!(a.cand_feat.len(), b.cand_feat.len());
        for (x, y) in a.cand_feat.iter().zip(&b.cand_feat) {
            assert_eq!(x.len(), CAND_FEAT_WIDTH7);
            assert_eq!(y.len(), CAND_FEAT_WIDTH11);
            assert_eq!(x[..], y[..CAND_FEAT_WIDTH7]);
            widened += usize::from(y[READ_COLUMN] != 0.0);
        }
    }
    assert!(
        widened > 0,
        "the cast candidate carries its legal targets in the record"
    );
}
