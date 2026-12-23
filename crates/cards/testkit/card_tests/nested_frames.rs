//! Effects that come back to themselves, one inside a branch of another.
//!
//! A capture, a repetition, a change of target group and a process keep a
//! frame while their instructions run and find it again by how many
//! instructions follow. A branch ("if you do", "otherwise") runs as a program
//! of its own, and until rules revision 6 it counted from its own end: the
//! inner of two such effects took the outer one's frame. Every card of that
//! shape is named here and played.

use super::legends_kit as lk;
#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_cards_dsl::{AbilityDef, CardDef, Effect, counters};
use baylee_core::generated::index;
use baylee_core::preset::{HouseRules, RULES_REVISION};
use baylee_engine::turn::Step;

const P0: PlayerId = PlayerId::new(0);

/// The stacks of frames a resolution keeps.
#[derive(Clone, Copy, PartialEq)]
enum Frames {
    Capture,
    Repetition,
    TargetGroup,
    Process,
    Piles,
}

const fn frames(effect: &Effect) -> Option<Frames> {
    match effect {
        Effect::CaptureAffected { .. }
        | Effect::CaptureMatching { .. }
        | Effect::RememberTargetsThen { .. } => Some(Frames::Capture),
        Effect::ForEachPlayer { .. }
        | Effect::ForEachRemembered { .. }
        | Effect::RepeatEach { .. }
        | Effect::RepeatEachObject { .. }
        | Effect::PlayersChooseMode(_) => Some(Frames::Repetition),
        Effect::WithSecondTarget { .. }
        | Effect::WithThirdTarget { .. }
        | Effect::WithAllTargets { .. } => Some(Frames::TargetGroup),
        Effect::RepeatProcess { .. } => Some(Frames::Process),
        Effect::ChooseCardEx { .. } | Effect::SeparateIntoTwoPiles { .. } => Some(Frames::Piles),
        _ => None,
    }
}

/// Whether the instructions are an ability of their own later on.
const fn resolves_later(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::RegisterDelayedTrigger { .. }
            | Effect::ReflexiveTrigger { .. }
            | Effect::Reflexive { .. }
            | Effect::AtNextEndStep { .. }
    )
}

/// Whether an effect that keeps a frame stands in a branch inside another of
/// the same stack. `open` holds the ones around, and whether a branch has
/// begun since.
fn meets_its_kind(effects: &'static [Effect], open: &[(Frames, bool)], seen: &mut usize) -> bool {
    effects.iter().any(|effect| {
        *seen += 1;
        let own = frames(effect);
        if own.is_some_and(|own| open.contains(&(own, true))) {
            return true;
        }
        let mut inside: Vec<(Frames, bool)> = if resolves_later(effect) {
            Vec::new()
        } else if own.is_some() {
            open.to_vec()
        } else {
            open.iter().map(|&(kind, _)| (kind, true)).collect()
        };
        inside.extend(own.map(|own| (own, false)));
        let (then, otherwise) = effect.branches();
        let mut lists = vec![then, otherwise];
        match effect {
            Effect::Vote { options, .. } => lists.extend(options.iter().map(|o| o.effects)),
            Effect::PlayersChooseMode(choice) => lists.extend(choice.branches),
            _ => {}
        }
        lists
            .into_iter()
            .any(|list| meets_its_kind(list, &inside, seen))
    })
}

fn programs(def: &'static CardDef) -> impl Iterator<Item = &'static [Effect]> {
    (0..def.faces.len())
        .flat_map(|face| def.abilities_for_face(face))
        .flat_map(|ability| match ability {
            AbilityDef::Spell { effects, .. }
            | AbilityDef::Triggered { effects, .. }
            | AbilityDef::Activated { effects, .. }
            | AbilityDef::ActivatedConditional { effects, .. }
            | AbilityDef::SagaChapter { effects, .. }
            | AbilityDef::Loyalty { effects, .. } => vec![*effects],
            AbilityDef::ModalSpell { modes, .. }
            | AbilityDef::Modal { modes, .. }
            | AbilityDef::ModalTriggered { modes, .. }
            | AbilityDef::ModalActivated { modes, .. } => {
                modes.iter().map(|mode| mode.effects).collect()
            }
            _ => Vec::new(),
        })
}

/// Another card of the shape is a name here and a game below, not a number.
#[test]
fn every_card_that_nests_frames_in_a_branch_is_played() {
    // Aether Rift's two repetitions are played in its own file, as is Kindred
    // Charge's haste for each token of each creature.
    const PLAYED: &[&str] = &[
        "Aether Rift",
        "Covetous Urge",
        "Kindred Charge",
        "Last Light of Durin's Day",
        "Psychic Intrusion",
        "Swift Warkite",
    ];
    let mut seen = 0;
    // As every revision plays it, so the definitions of older games too.
    let mut found: Vec<&str> = baylee_cards::all()
        .filter(|def| {
            (0..=RULES_REVISION)
                .filter_map(|revision| baylee_cards::by_index_at(def.index, revision))
                .any(|def| programs(def).any(|effects| meets_its_kind(effects, &[], &mut seen)))
        })
        .map(CardDef::name)
        .collect();
    found.sort_unstable();
    assert!(seen > 20_000, "the walk read {seen} effects only");
    assert_eq!(found, PLAYED);
}

/// The cards on offer once the question is a choice of cards.
fn choice(engine: &mut Engine<RegistryLookup>) -> Vec<ObjectId> {
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("the predicate stopped at a choice of cards")
    };
    options
}

fn choose(engine: &mut Engine<RegistryLookup>, objects: Vec<ObjectId>) {
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects })
        .unwrap();
}

/// Swift Warkite cast and its "you may" accepted, with `held` in hand and
/// `buried` in the graveyard.
fn warkite(held: &[CardIndex], buried: Option<CardIndex>) -> Engine<RegistryLookup> {
    warkite_at(RULES_REVISION, held, buried)
}

fn warkite_at(
    rules_revision: u16,
    held: &[CardIndex],
    buried: Option<CardIndex>,
) -> Engine<RegistryLookup> {
    let mut hand = vec![index::SWIFT_WARKITE];
    hand.extend(held);
    let mut field = vec![
        swamp(),
        swamp(),
        swamp(),
        mountain(),
        mountain(),
        mountain(),
    ];
    field.extend(buried);
    let mut engine = Duel::new(SEED, plains())
        .house_rules(HouseRules {
            rules_revision,
            ..HouseRules::default()
        })
        .battlefield(0, &field)
        .hand(0, &hand)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);
    if let Some(card) = buried {
        let doomed = on_battlefield(&engine, P0, card).expect("it stands");
        baylee_engine::sba::destroy(engine.dev_state_mut(P0).unwrap(), doomed);
        engine.refresh_offer();
    }
    tap_all_mana(&mut engine, P0);
    cast_with_floating(&mut engine, P0, index::SWIFT_WARKITE);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    engine.apply(P0, PlayerAction::YesNo(true)).unwrap();
    engine
}

/// It has haste and goes to its owner's hand at the next end step.
#[track_caller]
fn stays_for_the_turn(mut engine: Engine<RegistryLookup>, card: CardIndex) {
    pass_until(&mut engine, stack_is_empty);
    let arrived = on_battlefield(&engine, P0, card).expect("it entered");
    assert!(
        engine
            .state()
            .object(arrived)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::HASTE)
    );
    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::End && stack_is_empty(e) && in_hand(e, P0, card).is_some()
    });
    assert!(on_battlefield(&engine, P0, card).is_none());
}

/// Nothing to put from the hand: the graveyard is asked about, once.
#[test]
fn swift_warkite_takes_a_creature_from_the_graveyard() {
    let mut engine = warkite(&[], Some(index::GRIZZLY_BEARS));
    let bears = in_graveyard(&engine, P0, index::GRIZZLY_BEARS).unwrap();
    assert_eq!(choice(&mut engine), [bears]);
    choose(&mut engine, vec![bears]);
    stays_for_the_turn(engine, index::GRIZZLY_BEARS);
}

/// Nothing in either zone: nobody is asked, and the ability ends.
#[test]
fn swift_warkite_ends_with_no_creature_in_either_zone() {
    let mut engine = warkite(&[plains()], None);
    pass_until(&mut engine, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        stack_is_empty(e)
    });
    assert!(on_battlefield(&engine, P0, index::SWIFT_WARKITE).is_some());
}

/// `COMPAT(rules_revision 6)`: below it the inner capture ended the outer one,
/// which began again. It does so once and no more, so the ability ends here
/// too and still reaches the graveyard.
#[test]
fn swift_warkite_ends_below_revision_six_as_well() {
    for rules_revision in [0, 5] {
        let mut engine = warkite_at(rules_revision, &[plains()], None);
        pass_until(&mut engine, stack_is_empty);
        assert!(on_battlefield(&engine, P0, index::SWIFT_WARKITE).is_some());

        let mut engine = warkite_at(rules_revision, &[], Some(index::GRIZZLY_BEARS));
        let bears = in_graveyard(&engine, P0, index::GRIZZLY_BEARS).unwrap();
        assert_eq!(choice(&mut engine), [bears]);
        choose(&mut engine, vec![bears]);
        stays_for_the_turn(engine, index::GRIZZLY_BEARS);
    }
}

/// A card from the hand is the one card: the graveyard is not asked about.
#[test]
fn swift_warkite_puts_one_creature_from_the_hand() {
    let mut engine = warkite(&[index::RUNECLAW_BEAR], Some(index::GRIZZLY_BEARS));
    let held = in_hand(&engine, P0, index::RUNECLAW_BEAR).unwrap();
    assert_eq!(choice(&mut engine), [held]);
    choose(&mut engine, vec![held]);
    pass_until(&mut engine, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());
    stays_for_the_turn(engine, index::RUNECLAW_BEAR);
}

/// The hand declined, the card may still come from the graveyard.
#[test]
fn swift_warkite_offers_the_graveyard_after_the_hand_is_declined() {
    let mut engine = warkite(&[index::RUNECLAW_BEAR], Some(index::GRIZZLY_BEARS));
    choice(&mut engine);
    choose(&mut engine, Vec::new());
    let buried = in_graveyard(&engine, P0, index::GRIZZLY_BEARS).unwrap();
    assert_eq!(choice(&mut engine), [buried]);
    choose(&mut engine, vec![buried]);
    stays_for_the_turn(engine, index::GRIZZLY_BEARS);
}

/// Last Light of Durin's Day with five quest counters as a sixth Mountain
/// enters, and a Dragon in hand.
fn sixth_mountain(rules_revision: u16) -> Engine<RegistryLookup> {
    let light = index::LAST_LIGHT_OF_DURIN_S_DAY;
    let mut engine = Duel::new(SEED, plains())
        .house_rules(HouseRules {
            rules_revision,
            ..HouseRules::default()
        })
        .battlefield(0, &[light])
        .hand(0, &[mountain(), index::SHIVAN_DRAGON])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);
    let standing = on_battlefield(&engine, P0, light).unwrap();
    engine
        .dev_state_mut(P0)
        .unwrap()
        .object_mut(standing)
        .unwrap()
        .counters
        .set(counters::QUEST, 5);
    engine.refresh_offer();
    play_land(&mut engine, P0, mountain());
    engine
}

/// Sacrificed for its sixth counter, it searches the hand for a Dragon.
#[test]
fn last_light_of_durins_day_puts_a_dragon_onto_the_battlefield() {
    let mut engine = sixth_mountain(RULES_REVISION);
    let dragon = in_hand(&engine, P0, index::SHIVAN_DRAGON).unwrap();
    assert_eq!(choice(&mut engine), [dragon]);
    choose(&mut engine, vec![dragon]);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, P0, index::SHIVAN_DRAGON).is_some());
    assert!(in_graveyard(&engine, P0, index::LAST_LIGHT_OF_DURIN_S_DAY).is_some());
}

/// `COMPAT(rules_revision 6)`: an older game sacrificed it for nothing.
#[test]
fn last_light_of_durins_day_never_searched_below_revision_six() {
    let mut engine = sixth_mountain(5);
    pass_until(&mut engine, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        stack_is_empty(e)
    });
    assert!(in_hand(&engine, P0, index::SHIVAN_DRAGON).is_some());
    assert!(in_graveyard(&engine, P0, index::LAST_LIGHT_OF_DURIN_S_DAY).is_some());
}

/// Covetous Urge and Psychic Intrusion: "Target opponent reveals their hand.
/// You choose a nonland card from that player's graveyard or hand and exile
/// it." The hand is asked about first.
const TAKERS: [CardIndex; 2] = [index::COVETOUS_URGE, index::PSYCHIC_INTRUSION];

/// `taker` cast at player 1, who holds `held` and a Forest and has `buried`
/// and a Forest in the graveyard.
fn take(
    taker: CardIndex,
    held: Option<CardIndex>,
    buried: Option<CardIndex>,
) -> Engine<RegistryLookup> {
    let mut hand = vec![forest(), forest()];
    hand.extend(held);
    hand.extend(buried);
    let mut e = lk::game_at(RULES_REVISION, SEED, &[], &[], &[taker], &hand);
    lk::into_graveyard(&mut e, lk::P1, forest());
    if let Some(card) = buried {
        lk::into_graveyard(&mut e, lk::P1, card);
    }
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    cast_with_floating(&mut e, P0, taker);
    lk::aim_player(&mut e, lk::P1);
    e
}

/// "You may cast that card for as long as it remains exiled, and you may spend
/// mana as though it were mana of any color to cast that spell."
#[track_caller]
fn is_cast_from_exile(mut e: Engine<RegistryLookup>, taken: ObjectId) {
    pass_until(&mut e, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        stack_is_empty(e)
    });
    assert_eq!(lk::zone_of(&e, taken), Zone::Exile);
    lk::next_main(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: taken })
        .expect("mana of any color casts it");
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, taken), Zone::Battlefield);
    assert_eq!(e.state().object(taken).unwrap().controller, P0);
}

/// Nothing taken from the hand: the card comes from the graveyard.
#[test]
fn a_card_is_taken_from_the_graveyard_after_the_hand_is_declined() {
    for taker in TAKERS {
        let mut e = take(
            taker,
            Some(index::RUNECLAW_BEAR),
            Some(index::GRIZZLY_BEARS),
        );
        let held = in_hand(&e, lk::P1, index::RUNECLAW_BEAR).unwrap();
        let buried = in_graveyard(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
        assert_eq!(choice(&mut e), [held]);
        choose(&mut e, Vec::new());
        assert_eq!(choice(&mut e), [buried]);
        choose(&mut e, vec![buried]);
        assert_eq!(lk::zone_of(&e, held), Zone::Hand);
        is_cast_from_exile(e, buried);
    }
}

/// A hand of lands offers nothing, and the graveyard is asked about at once.
#[test]
fn a_card_is_taken_from_the_graveyard_when_the_hand_holds_lands() {
    for taker in TAKERS {
        let mut e = take(taker, None, Some(index::GRIZZLY_BEARS));
        let buried = in_graveyard(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
        assert_eq!(choice(&mut e), [buried]);
        choose(&mut e, vec![buried]);
        is_cast_from_exile(e, buried);
    }
}

/// One card and no more: with one from the hand the graveyard keeps its own.
/// Where the graveyard has none, the hand can't be declined.
#[test]
fn one_card_is_taken_from_the_hand() {
    for taker in TAKERS {
        for buried in [Some(index::GRIZZLY_BEARS), None] {
            let mut e = take(taker, Some(index::RUNECLAW_BEAR), buried);
            let held = in_hand(&e, lk::P1, index::RUNECLAW_BEAR).unwrap();
            assert_eq!(choice(&mut e), [held]);
            let Pending::ChooseCards { min, .. } = e.pending() else {
                unreachable!("a choice of cards is open")
            };
            assert_eq!(*min, u8::from(buried.is_none()));
            choose(&mut e, vec![held]);
            assert_eq!(
                in_graveyard(&e, lk::P1, index::GRIZZLY_BEARS).is_some(),
                buried.is_some()
            );
            is_cast_from_exile(e, held);
        }
    }
}

/// Lands alone in both zones: nobody is asked, and the spell ends.
#[test]
fn nothing_is_taken_from_lands_alone() {
    for taker in TAKERS {
        let mut e = take(taker, None, None);
        pass_until(&mut e, |e| {
            assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
            stack_is_empty(e)
        });
        assert!(in_graveyard(&e, P0, taker).is_some());
    }
}
