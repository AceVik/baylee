//! `Breaking Point` (`JUD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn breaking_point() -> CardIndex {
    card_index("a648b9ed-810a-41db-af40-3b5b4658db90")
}

/// `Breaking Point` lets any player take 6 damage to prevent the wrath; if no
/// one does, all creatures are destroyed and cannot be regenerated (while
/// indestructible creatures still survive).
#[test]
fn breaking_point_destroys_without_regen_unless_someone_takes_six() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Case 1: no one pays -> destroys creatures through regeneration, spares indestructible.
    let mut wrath = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), index::GRIZZLY_BEARS],
        )
        .battlefield(1, &[swamp(), index::DRUDGE_SKELETONS, darksteel_gargoyle()])
        .hand(0, &[breaking_point()])
        .start();
    keep_mulligans(&mut wrath);
    reach_main_phase(&mut wrath, p0);

    let bear = on_battlefield(&wrath, p0, index::GRIZZLY_BEARS).unwrap();
    let skel = on_battlefield(&wrath, p1, index::DRUDGE_SKELETONS).unwrap();
    let gargoyle = on_battlefield(&wrath, p1, darksteel_gargoyle()).unwrap();

    cast_from_hand(&mut wrath, p0, breaking_point());
    // Pass P0's priority so P1 can put up a regeneration shield on Drudge Skeletons.
    wrath.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut wrath, p1);
    wrath
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: skel,
                ability_index: 0,
            },
        )
        .unwrap();
    pass_until(&mut wrath, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(
        wrath.state().object(skel).unwrap().regeneration_shields,
        1,
        "regeneration shield active before Breaking Point resolves"
    );

    wrath.apply(p0, PlayerAction::YesNo(false)).unwrap();
    wrath.apply(p1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut wrath, |e| at_rest(e, p0));

    assert_eq!(wrath.state().object(bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        wrath.state().object(skel).unwrap().zone,
        Zone::Graveyard,
        "creatures destroyed by Breaking Point can't be regenerated"
    );
    assert_eq!(
        wrath.state().object(gargoyle).unwrap().zone,
        Zone::Battlefield,
        "indestructible creature survives"
    );

    // Case 2: P1 takes 6 damage -> all creatures survive.
    let mut paid = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), index::GRIZZLY_BEARS],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[breaking_point()])
        .start();
    keep_mulligans(&mut paid);
    reach_main_phase(&mut paid, p0);

    let p0_bear = on_battlefield(&paid, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_giant = on_battlefield(&paid, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut paid, p0, breaking_point());
    pass_until(&mut paid, |e| matches!(e.pending(), Pending::YesNo { .. }));
    paid.apply(p0, PlayerAction::YesNo(false)).unwrap();
    paid.apply(p1, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut paid, |e| at_rest(e, p0));

    assert_eq!(life_of(&paid, p0), 20);
    assert_eq!(life_of(&paid, p1), 14);
    assert_eq!(
        paid.state().object(p0_bear).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(
        paid.state().object(p1_giant).unwrap().zone,
        Zone::Battlefield
    );
}
