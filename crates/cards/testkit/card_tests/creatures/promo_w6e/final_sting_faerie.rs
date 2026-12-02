//! `crates/cards/sets/2008/src/mor/final_sting_faerie.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn final_sting_faerie() -> CardIndex {
    card_index("299765d8-72b9-4ada-a607-efb36aa0f5db")
}

#[test]
fn final_sting_faerie_destroys_only_creature_dealt_damage_this_turn() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(1, &[serra_angel(), gray_ogre()])
            .hand(0, &[lightning_bolt(), final_sting_faerie()]),
    );
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");

    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![angel], vec![]);
    pass_until(&mut e, stack_is_empty);

    cast_with_floating(&mut e, p0, final_sting_faerie());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&angel));
    assert!(!options.contains(&ogre));
    choose_targets(&mut e, p0, vec![angel], vec![]);
    pass_until(&mut e, stack_is_empty);

    let faerie = on_battlefield(&e, p0, final_sting_faerie()).expect("Faerie");
    assert!(keywords(&e, faerie).contains(KeywordSet::FLYING));
    assert_eq!(
        e.state().object(angel).expect("destroyed").zone,
        Zone::Graveyard
    );
}
