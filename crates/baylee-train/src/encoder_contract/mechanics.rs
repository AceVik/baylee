//! The questions PR #410 added, asked by the engine on real tables and
//! answered through every encoder: the candidate is there, it is marked as
//! the slot it borrows is, a teacher's answer encodes to it, it decodes back
//! to that answer, and the engine takes the decoded answer.
//!
//! - Foretell, the special action (CR 702.143a), is a Priority candidate
//!   marked as suspend is, on the card's own row, with 0.5 where suspend
//!   has 1.0.
//! - The foretell cost is an alternative cost: cast mode slot 28.
//! - "Choose a card type" (Serra's Emissary) is a type choice: the subtype
//!   question's kind, one candidate per offered type in the engine's order.
//! - "Choose a nonland card name" (Cabal Therapy) offers, and so decodes, no
//!   land's name.
//! - A vote (Council's Judgment, CR 701.38a) is a card choice whose
//!   candidates carry the public tally; a ballot keeps otherwise identical
//!   permanents apart where Encoders 7 to 9 group them.

use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeDesc, CastModeKind, ChoicePrompt, Pending, PlayerAction};

use super::{Encoder, P0, P1, card, scenes};
use crate::features4::{
    CAND_FEAT_WIDTH, EncodedCandidates4, HeadKind4, PendingKind4, TeacherTarget4, decode_action4,
    encode_executed_action4, encode_teacher_action4,
};
use crate::features7::encode_candidates7;

/// A candidate's features as every encoder writes them to the width of
/// Encoder 4: zero but for `marks`. Columns an encoder appends are not in it.
fn marked(marks: &[(usize, f32)]) -> Vec<f32> {
    let mut feat = vec![0.0; CAND_FEAT_WIDTH];
    for &(slot, value) in marks {
        feat[slot] = value;
    }
    feat
}

/// The first [`CAND_FEAT_WIDTH`] features of `candidate`.
fn prefix(candidate: &crate::features4::Candidate4) -> &[f32] {
    &candidate.feat[..CAND_FEAT_WIDTH]
}

/// A teacher's `action`, which must be a candidate.
fn target_for(
    candidates: &EncodedCandidates4,
    pending: &Pending,
    action: &PlayerAction,
) -> TeacherTarget4 {
    encode_teacher_action4(candidates, pending, action).expect("the action is a candidate")
}

fn foretell_is_offered_like_suspend_and_the_engine_takes_it(encoder: Encoder) {
    let (mut table, card) = scenes::foretell_on_offer();
    let (pending, view) = encoder.view_for(&table.session, P0);
    let Pending::Priority { legal, .. } = &pending else {
        panic!("priority, not {pending:?}")
    };
    assert_eq!(legal.foretellable, [card]);
    let (state, candidates) = encoder.encode(&view, &pending, None);
    let foretell = PlayerAction::Foretell { card };
    let index = candidates
        .candidates
        .iter()
        .position(|candidate| candidate.action.as_ref() == Some(&foretell))
        .expect("foretelling is a candidate");
    let candidate = &candidates.candidates[index];
    let row = state.find_entity(card).expect("the card has a row");
    // Suspend's marker, with 0.5 in its scalar slot where suspend has 1.0.
    assert_eq!(prefix(candidate), marked(&[(3, 1.0), (18, 0.5)]));
    assert_eq!(candidate.entity_idx, row as i16);
    assert_eq!(candidate.card_id, state.entity_card_ids[row]);
    assert_eq!(state.entity_feat[row][27], 1.0, "the row is offered");

    let target = target_for(&candidates, &pending, &foretell);
    assert_eq!(usize::from(target.single_idx), index);
    assert_eq!(
        encode_executed_action4(&candidates, &pending, &foretell),
        Some(target.clone())
    );
    let decoded = decode_action4(&candidates, &view, &pending, &target).expect("decodes");
    assert_eq!(decoded, foretell);
    if encoder != Encoder::V4 {
        let announced = encode_candidates7(&state, &view, &pending).expect("the menu fits");
        assert!(
            announced
                .candidates
                .iter()
                .any(|candidate| candidate.action.as_ref() == Some(&foretell))
        );
    }
    assert_eq!(pending.answer_fault(&decoded), None);
    table
        .session
        .act(P0, decoded)
        .expect("the engine takes the decoded foretell");
    assert!(
        table
            .session
            .observe_view(P0)
            .hand
            .iter()
            .all(|object| object.id != card),
        "the card left the hand"
    );
}

fn foretold_card_is_cast_for_its_alternative_cost(encoder: Encoder) {
    let (mut table, card) = scenes::foretold_and_castable();
    let (pending, view) = encoder.view_for(&table.session, P0);
    let (_, candidates) = encoder.encode(&view, &pending, None);
    let cast = PlayerAction::CastSpell { card };
    let target = encode_teacher_action4(&candidates, &pending, &cast)
        .expect("the foretold card is a cast candidate");
    let decoded = decode_action4(&candidates, &view, &pending, &target).expect("decodes");
    assert_eq!(decoded, cast);

    // Where the foretell cost is one way of several to cast the card, it is
    // the alternative cost it is: the same features as an alternative at
    // the same price, but for the option's index (slot 15). The card
    // structure catalog has no foretell entry, so it names no extra rule.
    let cost = ManaCost::parse("{1}{W}{W}");
    let modes = Pending::ChooseCastMode {
        player: P0,
        object: card,
        options: vec![
            CastModeDesc {
                index: 0,
                kind: CastModeKind::Foretell,
                cost,
            },
            CastModeDesc {
                index: 1,
                kind: CastModeKind::Alternative(0),
                cost,
            },
        ],
    };
    let (_, options) = encoder.encode(&view, &modes, None);
    assert_eq!(options.pending_kind, PendingKind4::ChooseCastMode);
    let [foretold, alternative] = options.candidates.as_slice() else {
        panic!("two cast options, not {}", options.candidates.len())
    };
    assert_eq!(foretold.feat[14], 1.0);
    assert_eq!(foretold.feat[28], 1.0);
    let unindexed = |feat: &[f32]| {
        let mut feat = feat.to_vec();
        feat[15] = 0.0;
        feat
    };
    assert_eq!(unindexed(&foretold.feat), unindexed(&alternative.feat));
    assert!(foretold.extra_rules.is_empty());
    let choose = PlayerAction::ChooseMode(0);
    let mode = target_for(&options, &modes, &choose);
    assert_eq!(mode.single_idx, 0);
    assert_eq!(decode_action4(&options, &view, &modes, &mode), Some(choose));

    // The engine takes the decoded cast. Foretell alone grants one way to
    // cast the card, so it asks no mode; were it to, the answer is the
    // foretell option.
    table.session.act(P0, decoded).expect("the engine casts it");
    if let Pending::ChooseCastMode { options, .. } = table.session.pending().clone() {
        let index = options
            .iter()
            .position(|option| option.kind == CastModeKind::Foretell)
            .expect("the foretell option");
        table
            .session
            .act(P0, PlayerAction::ChooseMode(index))
            .expect("the foretell cost");
    }
    assert!(
        table
            .session
            .observe_view(P0)
            .stack
            .iter()
            .any(|object| object.id == card),
        "Doomskar is on the stack"
    );
}

fn gwenom_casts_her_library_top_for_life(encoder: Encoder) {
    let (mut table, card) = scenes::gwenom_permission_resolved();
    let (pending, view) = encoder.view_for(&table.session, P0);
    let (_, candidates) = encoder.encode(&view, &pending, None);
    let cast = PlayerAction::CastSpell { card };
    let target = target_for(&candidates, &pending, &cast);
    let decoded = decode_action4(&candidates, &view, &pending, &target).expect("decodes");
    assert_eq!(decoded, cast);
    assert_eq!(pending.answer_fault(&decoded), None);
    table
        .session
        .act(P0, decoded)
        .expect("the engine takes the decoded cast");
    assert!(
        table
            .session
            .observe_view(P0)
            .stack
            .iter()
            .any(|object| object.id == card),
        "the library-top Dark Ritual is on the stack"
    );
    assert_eq!(table.session.observe_view(P0).seats[0].life, 19);

    // The price is part of the cast-mode offer, not an extra yes/no trigger.
    let kind = CastModeKind::LibraryTopLife {
        life: 1,
        face: 0,
        modes: 0,
        kicked: false,
    };
    assert_eq!(crate::policy::mode_kind(&kind), 15);
    let modes = Pending::ChooseCastMode {
        player: P0,
        object: card,
        options: vec![CastModeDesc {
            index: 0,
            kind,
            cost: ManaCost::ZERO,
        }],
    };
    let (_, options) = encoder.encode(&view, &modes, None);
    let [permission] = options.candidates.as_slice() else {
        panic!("one permission, not {}", options.candidates.len())
    };
    assert_eq!(permission.feat[14], 1.0);
    assert_eq!(permission.feat[43], 1.0);
    assert_eq!(permission.feat[46], 0.05);
    let choose = PlayerAction::ChooseMode(0);
    let target = target_for(&options, &modes, &choose);
    assert_eq!(
        decode_action4(&options, &view, &modes, &target),
        Some(choose)
    );
}

fn deathtouch_counters_survive_grouping_and_encoding(encoder: Encoder) {
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_core::ids::ObjectId;
    use baylee_view::{CounterEntry, CounterKind};

    let tokens: Vec<_> = [70, 71]
        .into_iter()
        .map(|slot| {
            let mut object = token(slot, 0, "Qarsi's creature", 3, 2);
            object.counters = vec![
                CounterEntry {
                    kind: CounterKind::Deathtouch,
                    count: 1,
                },
                CounterEntry {
                    kind: CounterKind::Lifelink,
                    count: 1,
                },
            ];
            object
        })
        .collect();
    let view = ViewBuilder::new(2).with_battlefield(0, tokens).build();
    let state = encoder.state(&view, None, None);
    let row = state
        .find_entity(ObjectId::new(70, 0))
        .expect("the token has a row");
    if encoder == Encoder::V4 {
        // The old dense view deliberately collapses the keyword counters.
        assert_eq!(state.entity_feat[row][80], 0.25);
        assert_eq!(state.entity_feat.len(), 2);
    } else {
        assert_eq!(state.entity_feat[row][80], 0.5);
        assert_eq!(state.entity_feat[row][104], 33.0);
        assert_eq!(state.entity_feat[row][122], 2.0);
        assert_eq!(state.entity_feat.len(), 1, "identical permanents group");
    }
}

fn card_type_question_offers_the_fifteen_types(encoder: Encoder) {
    let mut table = scenes::card_type_asked();
    let (pending, view) = encoder.view_for(&table.session, P0);
    let Pending::ChooseCardType { options, .. } = &pending else {
        panic!("a card type, not {pending:?}")
    };
    assert_eq!(options.as_slice(), TypeSet::CARD_TYPES.as_slice());
    let (state, candidates) = encoder.encode(&view, &pending, None);
    // The subtype question's kind, in the candidates and in the state.
    assert_eq!(candidates.pending_kind, PendingKind4::ChooseSubtype);
    assert_eq!(candidates.head, HeadKind4::SingleChoice);
    let subtype = Pending::ChooseSubtype {
        player: P0,
        options: Vec::new(),
    };
    assert_eq!(
        state.global_feat[34],
        encoder.state(&view, Some(&subtype), None).global_feat[34]
    );
    assert_eq!(candidates.candidates.len(), 15);
    for (index, (candidate, &card_type)) in (0_u8..).zip(candidates.candidates.iter().zip(options))
    {
        let answer = PlayerAction::ChooseCardType(card_type);
        assert_eq!(candidate.action.as_ref(), Some(&answer));
        assert_eq!(
            prefix(candidate),
            marked(&[(15, 1.0), (18, f32::from(index) / 16.0)])
        );
        assert_eq!(candidate.entity_idx, -1);
        let target = target_for(&candidates, &pending, &answer);
        assert_eq!(target.single_idx, u16::from(index));
        let decoded = decode_action4(&candidates, &view, &pending, &target).expect("decodes");
        assert_eq!(decoded, answer);
        assert_eq!(pending.answer_fault(&decoded), None);
    }
    let creature = PlayerAction::ChooseCardType(TypeSet::CREATURE);
    let decoded = decode_action4(
        &candidates,
        &view,
        &pending,
        &target_for(&candidates, &pending, &creature),
    )
    .expect("decodes");
    table
        .session
        .act(P0, decoded)
        .expect("the engine takes the decoded type");
    assert!(!matches!(
        table.session.pending(),
        Pending::ChooseCardType { .. }
    ));
}

fn nonland_naming_never_offers_or_decodes_a_land(encoder: Encoder) {
    let mut table = scenes::nonland_name_asked();
    let (pending, view) = encoder.view_for(&table.session, P0);
    let Pending::ChooseCardName {
        types,
        excluded_types,
        ..
    } = &pending
    else {
        panic!("a card name, not {pending:?}")
    };
    assert_eq!((*types, *excluded_types), (TypeSet::EMPTY, TypeSet::LAND));
    let (_, candidates) = encoder.encode(&view, &pending, None);
    assert_eq!(candidates.pending_kind, PendingKind4::ChooseCardName);
    let nonland_faces: usize = baylee_cards::all()
        .map(|def| {
            def.faces
                .iter()
                .filter(|face| !face.types.intersects(TypeSet::LAND))
                .count()
        })
        .sum();
    assert_eq!(candidates.candidates.len(), nonland_faces);
    for index in 0..candidates.candidates.len() {
        let target = TeacherTarget4 {
            single_idx: u16::try_from(index).expect("fits the head"),
            ..TeacherTarget4::default()
        };
        let Some(PlayerAction::ChooseCardName { card, face }) =
            decode_action4(&candidates, &view, &pending, &target)
        else {
            panic!("candidate {index} decodes to a name")
        };
        let printed = &baylee_cards::by_index(card).expect("a pool card").faces[usize::from(face)];
        assert!(
            !printed.types.intersects(TypeSet::LAND),
            "{} decodes",
            printed.name
        );
    }
    let forest = PlayerAction::ChooseCardName {
        card: card("Forest").card,
        face: 0,
    };
    assert_eq!(encode_teacher_action4(&candidates, &pending, &forest), None);
    assert_eq!(
        encode_executed_action4(&candidates, &pending, &forest),
        None
    );
    // What the candidates leave out is what the engine refuses, and the
    // refusal leaves the question open.
    assert!(
        table.session.act(P0, forest).is_err(),
        "the engine refuses a land"
    );
    assert!(matches!(
        table.session.pending(),
        Pending::ChooseCardName { .. }
    ));

    let bears = PlayerAction::ChooseCardName {
        card: card("Grizzly Bears").card,
        face: 0,
    };
    let decoded = decode_action4(
        &candidates,
        &view,
        &pending,
        &target_for(&candidates, &pending, &bears),
    )
    .expect("decodes");
    assert_eq!(decoded, bears);
    table
        .session
        .act(P0, decoded)
        .expect("the engine takes the decoded name");
    assert!(
        table
            .session
            .observe_view(P1)
            .hand
            .iter()
            .all(|object| object.name != "Grizzly Bears"),
        "the named card was discarded"
    );
}

fn a_ballot_tells_identical_permanents_apart(encoder: Encoder) {
    let (mut table, [unvoted, voted]) = scenes::second_ballot_asked();
    let (pending, view) = encoder.view_for(&table.session, P1);
    let Pending::ChooseCards { player, prompt, .. } = &pending else {
        panic!("a vote, not {pending:?}")
    };
    assert_eq!((*player, *prompt), (P1, ChoicePrompt::Vote));
    assert_eq!(view.ballots.len(), 1, "the caster's ballot is public");
    let (_, candidates) = encoder.encode(&view, &pending, None);
    assert_eq!(candidates.pending_kind, PendingKind4::ChooseCards);
    assert_eq!(candidates.head, HeadKind4::SingleChoice);
    let ballot = |object| PlayerAction::ChooseObjects {
        objects: vec![object],
    };
    let answer = |object| {
        let target = target_for(&candidates, &pending, &ballot(object));
        let decoded = decode_action4(&candidates, &view, &pending, &target).expect("decodes");
        (usize::from(target.single_idx), decoded)
    };
    let (with, decoded_with) = answer(voted);
    let (without, decoded_without) = answer(unvoted);
    // Encoders 7 to 9 group the twin rings; the ballot keeps them apart, so
    // a teacher's vote for either is learned, and played back, as cast.
    assert_ne!(
        with, without,
        "the ring with a vote is a candidate of its own"
    );
    assert_eq!(decoded_with, ballot(voted));
    assert_eq!(decoded_without, ballot(unvoted));
    let marks = |index: usize| {
        let feat = &candidates.candidates[index].feat;
        (feat[16], feat[17], feat[18])
    };
    assert!(marks(with).0 > marks(without).0, "one more vote");
    assert_eq!(marks(with).1, 1.0, "a vote is marked as one");
    assert_eq!(
        marks(with).2,
        marks(without).2,
        "both know one ballot is cast"
    );
    assert_eq!(pending.answer_fault(&decoded_with), None);

    table
        .session
        .act(P1, decoded_with)
        .expect("the engine takes the decoded ballot");
    table.answer_until(|session| session.observe_view(P0).stack.is_empty());
    let left: Vec<_> = table
        .session
        .observe_view(P1)
        .battlefield
        .iter()
        .map(|object| object.id)
        .collect();
    assert!(left.contains(&unvoted), "the ring without votes stays");
    assert!(!left.contains(&voted), "the ring with both votes is exiled");
}

fn the_planar_roll_is_encoded_but_only_the_house_decides_it(encoder: Encoder) {
    use baylee_cards::decks::{DevZone, apply_room_setup, deal_named, from_lines, preset_for};
    use baylee_core::{
        ids::GrantedActionId,
        preset::{RoomSetup, SeatController},
    };
    use baylee_gamehost::Session;
    let deck = from_lines("woods", &["40 Forest".into()], &[], &[]).unwrap();
    let mut blank = false;
    let mut trigger = false;
    for seed in 0..64 {
        let mut preset = preset_for(seed, &deck, &deck);
        preset.house_rules.starting_player = Some(0);
        for seat in &mut preset.seats {
            seat.controller = SeatController::Open;
        }
        let mut setup = RoomSetup::default();
        setup.modes.five_lands = true;
        apply_room_setup(&mut preset, &setup).unwrap();
        deal_named(&mut preset, "Shiv", DevZone::Plane).unwrap();
        let session = Session::new(&preset).unwrap();
        let mut table = super::Table { preset, session };
        table.reach_main(P0);
        let (pending, view) = encoder.view_for(&table.session, P0);
        let (state, mut candidates) = encoder.encode(&view, &pending, None);
        let plane = view
            .command
            .iter()
            .flatten()
            .find(|o| o.types.contains(TypeSet::PLANE))
            .unwrap();
        let row = state.find_entity(plane.id).expect("the plane has a row");
        let rules = &state.entity_rule_refs[row];
        assert!(!rules.is_empty() && rules.iter().all(|r| crate::planar::plane_rule(&r.key)));
        let action = PlayerAction::TakeGrantedAction {
            id: GrantedActionId::PLANAR_ROLL,
        };
        let candidate = candidates
            .candidates
            .iter()
            .find(|c| c.action.as_ref() == Some(&action))
            .unwrap();
        assert_eq!(usize::try_from(candidate.entity_idx).unwrap(), row);
        assert_eq!(candidate.card_id, state.entity_card_ids[row]);
        assert_eq!(
            crate::planar::roll(&view, &pending, &[]),
            Some(action.clone())
        );
        let house = crate::features4::SourceKind4::House;
        assert!(crate::planar::verified(
            &view,
            &pending,
            &[],
            &action,
            house
        ));
        assert!(!crate::planar::verified(
            &view,
            &pending,
            &[],
            &PlayerAction::PassPriority,
            house
        ));
        crate::planar::mask(&mut candidates);
        assert!(
            candidates
                .candidates
                .iter()
                .all(|c| c.action.as_ref() != Some(&action))
        );
        assert!(
            candidates
                .candidates
                .iter()
                .any(|c| matches!(c.action, Some(PlayerAction::PlayLand { .. })))
        );
        table.session.act(P0, action).unwrap();
        let (next, after) = encoder.view_for(&table.session, P0);
        assert_ne!(
            crate::features4::view_only_state_hash(&view, &pending),
            crate::features4::view_only_state_hash(&after, &next)
        );
        if after.stack.is_empty() {
            blank = true;
            assert!(crate::planar::roll(&after, &next, &[]).is_none());
        } else if after.stack.iter().any(|o| o.controller == P0) {
            let (stack, responses) = encoder.encode(&after, &next, None);
            assert!(!responses.candidates.is_empty());
            trigger |= after.stack.iter().any(|o| {
                let i = stack.find_entity(o.id).expect("the trigger has a row");
                stack.entity_rule_refs[i]
                    .iter()
                    .any(|r| r.key.starts_with("a/") && crate::planar::plane_rule(&r.key))
            });
        }
        if blank && trigger {
            return;
        }
    }
    panic!("expected both a blank and a trigger");
}

/// One test per encoder and question, so a failure names both.
macro_rules! per_encoder {
    ($($module:ident => $encoder:expr),* $(,)?) => {$(
        mod $module {
            use super::*;

            #[test]
            fn the_planar_roll_is_encoded_but_only_the_house_decides_it() {
                super::the_planar_roll_is_encoded_but_only_the_house_decides_it($encoder);
            }

            #[test]
            fn foretell_is_offered_like_suspend_and_the_engine_takes_it() {
                super::foretell_is_offered_like_suspend_and_the_engine_takes_it($encoder);
            }

            #[test]
            fn foretold_card_is_cast_for_its_alternative_cost() {
                super::foretold_card_is_cast_for_its_alternative_cost($encoder);
            }

            #[test]
            fn gwenom_casts_her_library_top_for_life() {
                super::gwenom_casts_her_library_top_for_life($encoder);
            }

            #[test]
            fn deathtouch_counters_survive_grouping_and_encoding() {
                super::deathtouch_counters_survive_grouping_and_encoding($encoder);
            }

            #[test]
            fn card_type_question_offers_the_fifteen_types() {
                super::card_type_question_offers_the_fifteen_types($encoder);
            }

            #[test]
            fn nonland_naming_never_offers_or_decodes_a_land() {
                super::nonland_naming_never_offers_or_decodes_a_land($encoder);
            }

            #[test]
            fn a_ballot_tells_identical_permanents_apart() {
                super::a_ballot_tells_identical_permanents_apart($encoder);
            }
        }
    )*};
}

per_encoder!(
    encoder4 => Encoder::V4,
    encoder7 => Encoder::V7,
    encoder8 => Encoder::V8,
    encoder9 => Encoder::V9,
    encoder10 => Encoder::V10,
    encoder11 => Encoder::V11,
);
