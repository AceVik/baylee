//! `cards/instants/mv_1/an_offer_you_can_t_refuse.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

#[test]
fn both_treasures_share_one_food() {
    use baylee_core::{generated::index, preset::RULES_REVISION};
    use legends_kit::{self as lk, P0, P1};
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[index::PEREGRIN_TOOK],
            &[an_offer_you_cant_refuse()],
            &[dark_ritual()],
        );
        let ritual = in_hand(&e, P1, dark_ritual()).unwrap();
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Black, 1)]);
        cast_with_floating(&mut e, P1, dark_ritual());
        lk::pass_once(&mut e);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        lk::cast_at(&mut e, P0, an_offer_you_cant_refuse(), &[ritual], &[]);
        assert_eq!(lk::foods(&e, P1), food);
        assert_eq!(tokens_of(&e, P1).len(), food + 2);
    }
}

/// An Offer You Can't Refuse: "Counter target noncreature spell. Its
/// controller creates two Treasure tokens." The Treasures go to the player
/// whose spell was countered, which is the whole cost of the card — and the
/// effect resolves *after* the counter, so it has to find that player
/// through a spell that is already a card in a graveyard.
#[test]
fn an_offer_you_cant_refuse_pays_the_countered_spells_controller() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(33, forest())
        .battlefield(0, &[island()])
        .hand(0, &[an_offer_you_cant_refuse()])
        .battlefield(1, &[swamp()])
        .hand(1, &[dark_ritual()])
        .start();
    keep_mulligans(&mut engine);

    // p0 holds; p1 answers with an instant of their own.
    reach_main_phase(&mut engine, p0);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p1);
    let ritual = engine.state().zones.list(ZoneLocation::Hand(p1))[0];
    engine
        .apply(p1, PlayerAction::CastSpell { card: ritual })
        .unwrap();

    // p0 answers that: tap the Island, counter the Ritual.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p0);
    let offer = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
    engine
        .apply(p0, PlayerAction::CastSpell { card: offer })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected a target choice, got {:?}", engine.pending())
    };
    assert_eq!(options, vec![ritual], "the only noncreature spell up there");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ritual],
            },
        )
        .unwrap();

    let treasures = |e: &Engine<RegistryLookup>, seat: PlayerId| {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter(|id| {
                e.state()
                    .object(**id)
                    .is_some_and(|o| o.token.is_some() && o.controller == seat)
            })
            .count()
    };
    pass_until(&mut engine, |e| treasures(e, p1) == 2);
    assert_eq!(
        treasures(&engine, p0),
        0,
        "the Treasures are the countered player's, not the counterer's"
    );
    assert!(
        on_battlefield(&engine, p1, dark_ritual()).is_none(),
        "the Ritual was countered"
    );
}
