//! Esper Origins // Summon: Esper Maduin — {1}{G} — Sorcery // Enchantment Creature — Saga Elemental
//! From the hand a small spell, from the graveyard the esper itself.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("947b40a2-e272-4ef6-85fb-3d767a21bc7a")
}

/// Answers the surveil by leaving both cards where they are.
fn leave_them(pending: &Pending) -> Option<PlayerAction> {
    let Pending::Arrange { cards, piles, .. } = pending else {
        return None;
    };
    assert_eq!(cards.len(), 2);
    Some(PlayerAction::Arrange {
        piles: piles
            .iter()
            .map(|p| {
                if p.place == ArrangePlace::Graveyard {
                    vec![]
                } else {
                    cards.clone()
                }
            })
            .collect(),
    })
}

/// "Surveil 2. You gain 2 life.", and no more than that out of the hand.
#[test]
fn from_the_hand_it_is_only_a_sorcery() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let spell = in_hand(&e, P0, card()).unwrap();
    let before = kit::life(&e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_front_face(&mut e, P0, card());
    drive(&mut e, stack_is_empty, |_, p| leave_them(p));
    assert_eq!(kit::life(&e, P0), before + 2);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
}

/// "If this spell was cast from a graveyard, exile it, then put it onto the
/// battlefield transformed under its owner's control with a finality counter on
/// it.", and then the three chapters of the esper: the permanent card on top goes
/// to the hand, {G}{G}, and the others grow. The last chapter ends the Saga, and
/// the counter sends it into exile.
#[test]
fn from_the_graveyard_the_esper_comes_and_tells_its_three_chapters() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears], &[], &[card(), giant], &[]);
    let spell = kit::into_graveyard(&mut e, P0, card());
    let top = kit::put_on_top(&mut e, P0, giant);
    let bears = kit::obj(&e, P0, bears);
    let before = kit::life(&e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    drive(&mut e, stack_is_empty, |_, p| leave_them(p));
    assert_eq!(kit::life(&e, P0), before + 2);
    assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
    assert_eq!(pt(&e, spell), (4, 4));
    assert_eq!(counters_on(&e, spell, CounterKind::Finality), 1);
    assert_eq!(kit::zone_of(&e, top), Zone::Hand, "the first chapter");

    kit::next_main(&mut e, P0);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 2);
    assert_eq!(pt(&e, bears), (2, 2));

    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, bears), (4, 4));
    assert!(keywords(&e, bears).contains(KeywordSet::TRAMPLE));
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
}
