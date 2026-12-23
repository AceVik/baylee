//! MDFC tests: land-face choice (pathways), auto back-face land play
//! (Glasspool Shore), and the transformed back that is *not* a cast mode
//! (The True Scriptures).
//!
//! The last of those is the reason this module's name is a half-truth worth
//! knowing about. Nothing in a `CardDef` says which layout a card was
//! printed in, so an MDFC's back — a face a player may cast (CR 712.8b) —
//! and a transformed back — one they may only turn the card over to reach
//! (CR 712.2) — differ by exactly one hand-set field, `castable_from_hand`,
//! and by the cost the printing puts on the face. Sheoldred was filed here
//! as though it were the first kind for as long as it carried a cost the
//! card does not print.

use super::*;
use crate::choice::CastModeKind;
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::preset::{
    AIProfile, DeckEntry, Finish, FormatId, GamePreset, PrintInfo, SeatController, SeatSpec,
};

struct RegistryLookup;
impl CardLookup for RegistryLookup {
    fn card(&self, index: CardIndex) -> Option<&'static baylee_cards_dsl::CardDef> {
        baylee_cards::by_index(index)
    }
}

fn card_index(oracle_id: &str) -> CardIndex {
    baylee_cards::by_oracle_id(oracle_id)
        .expect("card exists")
        .index
}

fn island() -> CardIndex {
    card_index("b2c6aa39-2d2a-459c-a555-fb48ba993373")
}
fn swamp() -> CardIndex {
    card_index("56719f6a-1a6c-4c0a-8d21-18f7d7350b68")
}
fn brightclimb() -> CardIndex {
    card_index("1c633e02-95ef-445e-b4e0-fbfbc5ed9cc9")
}
fn glasspool_mimic() -> CardIndex {
    card_index("c178953c-3888-4edd-9d0c-265bd82b1d24")
}
fn sheoldred() -> CardIndex {
    card_index("97652492-7906-4d79-983c-fa1dc1239eba")
}

fn entry(card: CardIndex) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card,
        print: PrintRef::new(0),
    }
}

fn preset(seed: u64, hand0: Vec<CardIndex>, bf0: Vec<CardIndex>) -> GamePreset {
    let deck: Vec<DeckEntry> = (0..60).map(|_| entry(island())).collect();
    let mk = |hand: Vec<CardIndex>, bf: Vec<CardIndex>| SeatSpec {
        controller: SeatController::Ai(AIProfile::default()),
        capabilities: baylee_core::preset::SeatCapabilities::default(),
        deck: deck.clone(),
        sideboard: vec![],
        commanders: vec![],
        starting_life: None,
        starting_hand: Some(hand.into_iter().map(entry).collect()),
        starting_battlefield: bf.into_iter().map(entry).collect(),
        emblems: vec![],
        team: None,
    };
    GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed,
        house_rules: crate::engine::testkit::house_rules(),
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: vec![mk(hand0, bf0), mk(vec![], vec![])],
    }
}

fn keep_mulligans(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..2 {
        match engine.pending().clone() {
            Pending::Mulligan { player, .. } => {
                engine.apply(player, PlayerAction::MulliganKeep).unwrap();
            }
            other => panic!("expected mulligan, got {other:?}"),
        }
    }
}

/// Advances until p0 has priority with a playable land, then plays it.
///
/// Answers with the object that was played, which is what a face choice is
/// then held against.
fn play_land(
    engine: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    card_name_idx: CardIndex,
) -> ObjectId {
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 400, "no land-play window found");
        match engine.pending().clone() {
            Pending::Priority { player, legal } if player == p0 => {
                if let Some(&card) = legal.lands.iter().find(|id| {
                    engine.state().object(**id).unwrap().card.unwrap().index == card_name_idx
                }) {
                    engine
                        .apply(player, PlayerAction::PlayLand { card })
                        .unwrap();
                    return card;
                }
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected pending: {other:?}"),
        }
    }
}

fn battlefield_card(engine: &Engine<RegistryLookup>, idx: CardIndex) -> ObjectId {
    engine
        .state()
        .zones
        .list(crate::zone::ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .and_then(|o| o.card)
                .is_some_and(|c| c.index == idx)
        })
        .expect("card on the battlefield")
}

#[test]
fn pathway_face_choice_plays_back_face() {
    let mut engine = Engine::new(&preset(7, vec![brightclimb()], vec![]), RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    let played = play_land(&mut engine, p0, brightclimb());
    // The engine asks which land face to play.
    let Pending::ChooseCastMode {
        player,
        object,
        options,
    } = engine.pending().clone()
    else {
        panic!("expected face choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    // The two options print different names and agree about everything a
    // `CastModeDesc` carries, so the card is the only handle a client has to
    // tell the buttons apart with.
    assert_eq!(object, played, "the question names the card it is about");
    assert_eq!(options.len(), 2);
    assert!(matches!(options[1].kind, CastModeKind::PlayLandFace(1)));
    engine.apply(player, PlayerAction::ChooseMode(1)).unwrap();
    let land = battlefield_card(&engine, brightclimb());
    let obj = engine.state().object(land).unwrap();
    assert_eq!(obj.face_index, 1);
    assert_eq!(
        engine.state().names.get(obj.characteristics().name),
        "Grimclimb Pathway"
    );
    assert!(
        obj.characteristics()
            .types
            .contains(baylee_core::types::TypeSet::LAND)
    );
}

#[test]
fn glasspool_shore_plays_as_back_face_land_without_choice() {
    let mut engine =
        Engine::new(&preset(11, vec![glasspool_mimic()], vec![]), RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    play_land(&mut engine, p0, glasspool_mimic());
    // Only one land face: enters directly as Glasspool Shore.
    let land = battlefield_card(&engine, glasspool_mimic());
    let obj = engine.state().object(land).unwrap();
    assert_eq!(obj.face_index, 1);
    assert_eq!(
        engine.state().names.get(obj.characteristics().name),
        "Glasspool Shore"
    );
    assert!(
        obj.characteristics()
            .types
            .contains(baylee_core::types::TypeSet::LAND)
    );
    // "This land enters tapped." — the modifier is printed on the *back*
    // face, and `apply_enter_modifiers` used to read `faces[0]`, so the shore
    // came in untapped and made mana the turn it landed.
    assert!(
        obj.status.contains(crate::object::Status::TAPPED),
        "Glasspool Shore enters tapped"
    );
}

/// Sheoldred's back is turned over, never cast — and this test used to say
/// the opposite.
///
/// The True Scriptures is a *transformed* back (CR 712.2): the only way to
/// it is Sheoldred's own `{4}{B}` ability, and the card prints no cost on
/// that side at all. The `FaceDef` carried a `{2}{B}{B}` no printing has,
/// which is what made the Saga look like an MDFC's back to everything that
/// reads a compiled card — including the pool-wide guard written for exactly
/// this family, `a_back_face_with_no_printed_cost_is_never_castable_from_the_hand`,
/// which reads the code's cost and therefore saw a cost. The wizard offered
/// the Saga out of hand for five mana, and the test below asserted it did.
///
/// A test can only defend a claim; it cannot supply one. This one named
/// nothing about the printing, so it hardened the invented number instead of
/// the card, and the two checks that could have caught it were both looking
/// the other way: `check_code_matches_the_printing` skipped every costless
/// back rather than the disturb faces that earn the tolerance. It is
/// narrowed to `disturb: true` now, so this cannot return in silence.
#[test]
fn the_true_scriptures_is_turned_over_and_never_cast() {
    let mut engine = Engine::new(
        &preset(
            13,
            vec![sheoldred()],
            vec![swamp(), swamp(), swamp(), swamp(), swamp()],
        ),
        RegistryLookup,
    )
    .unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    // Reach p0's main phase and start the cast.
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 400, "no cast window found");
        match engine.pending().clone() {
            Pending::Priority { player, legal } if player == p0 => {
                // Tap all available mana first — in a main phase, because a
                // pool empties as the step ends (CR 500.5) and a swamp tapped
                // in the upkeep buys nothing at sorcery speed.
                if let Some(&source) = legal
                    .mana_abilities
                    .first()
                    .filter(|_| engine.state().turn.step == Step::Main)
                {
                    engine
                        .apply(player, PlayerAction::ActivateManaAbility { source })
                        .unwrap();
                    continue;
                }
                if let Some(&card) = legal.castable.iter().find(|id| {
                    engine.state().object(**id).unwrap().card.unwrap().index == sheoldred()
                }) {
                    engine
                        .apply(player, PlayerAction::CastSpell { card })
                        .unwrap();
                    break;
                }
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            Pending::DiscardChoice { player, count } => {
                let hand: Vec<_> = engine
                    .state()
                    .zones
                    .list(crate::zone::ZoneLocation::Hand(player))
                    .clone();
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: hand[..count as usize].to_vec(),
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected pending: {other:?}"),
        }
    }
    // One way to cast the card, so there is no mode question at all — and if
    // one is ever asked here, the back face may not be in it.
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        assert!(
            !options
                .iter()
                .any(|o| matches!(o.kind, CastModeKind::Face(1))),
            "the transformed back was offered as a way to cast the card"
        );
    }
    // The spell on the stack is Sheoldred, front face up.
    let stack = engine.state().zones.list(crate::zone::ZoneLocation::Stack);
    let spell = stack.last().copied().expect("spell on the stack");
    let obj = engine.state().object(spell).unwrap();
    assert_eq!(obj.face_index, 0);
    assert_eq!(
        engine.state().names.get(obj.characteristics().name),
        "Sheoldred"
    );
    assert!(
        obj.characteristics()
            .types
            .contains(baylee_core::types::TypeSet::CREATURE)
    );
}

/// #152: a transforming card's land back is not a land drop.
///
/// Arguel's Blood Fast turns into Temple of Aclazotz only by transforming,
/// and in hand it has only its front face's characteristics (CR 712.6a):
/// an enchantment. CR 712.9 lets a player choose a land face only when
/// playing a *modal* card. The offer used to ask whether any face was a
/// land, so the Temple was on the battlefield on turn one for nothing.
/// Glasspool Mimic, a modal card in the same hand, is the control: the
/// window is open and its land back is still offered.
#[test]
fn a_transforming_cards_land_back_is_not_a_land_drop() {
    let blood_fast = card_index("be2a4bc4-8af6-48c5-9421-32d26272e71a");
    let mut engine = Engine::new(
        &preset(152, vec![blood_fast, glasspool_mimic()], vec![]),
        RegistryLookup,
    )
    .unwrap();
    keep_mulligans(&mut engine);
    let p0 = PlayerId::new(0);
    let in_hand = |engine: &Engine<RegistryLookup>, idx: CardIndex| {
        engine
            .state()
            .zones
            .list(crate::zone::ZoneLocation::Hand(p0))
            .iter()
            .copied()
            .find(|id| {
                engine
                    .state()
                    .object(*id)
                    .and_then(|o| o.card)
                    .is_some_and(|c| c.index == idx)
            })
            .expect("in hand")
    };
    let temple = in_hand(&engine, blood_fast);
    let shore = in_hand(&engine, glasspool_mimic());
    let lands = loop {
        match engine.pending().clone() {
            Pending::Priority { player, legal }
                if player == p0 && engine.state().turn.phase == crate::turn::Phase::FirstMain =>
            {
                break legal.lands;
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected pending: {other:?}"),
        }
    };
    assert!(
        lands.contains(&shore),
        "the modal back is offered: {lands:?}"
    );
    assert!(
        !lands.contains(&temple),
        "the transforming back was offered as a land drop: {lands:?}"
    );
    assert!(
        engine
            .apply(p0, PlayerAction::PlayLand { card: temple })
            .is_err(),
        "and naming it anyway is refused"
    );
}
