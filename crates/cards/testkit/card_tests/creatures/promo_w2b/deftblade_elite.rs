//! `crates/cards/sets/2003/src/lgn/deftblade_elite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn deftblade_elite() -> CardIndex {
    card_index("9a3e3a8f-7c19-4b52-a1b4-08eb09f6127a")
}

/// Deftblade Elite ({W} 1/1 Human Soldier, Provoke):
/// "{1}{W}: Prevent all combat damage that would be dealt to and dealt by this
/// creature this turn." — stops combat damage in both directions while allowing
/// noncombat damage (Lightning Bolt) to kill it.
#[test]
fn deftblade_elite_provokes_and_prevents_combat_damage_both_ways_but_not_noncombat() {
    let mut e = lk::game(
        SEED,
        &[deftblade_elite()],
        &[index::HILL_GIANT],
        &[],
        &[index::LIGHTNING_BOLT],
    );
    let elite = lk::obj(&e, lk::P0, deftblade_elite());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    assert!(keywords(&e, elite).contains(KeywordSet::PROVOKE));

    // Attack and provoke the 3/3 Hill Giant to block.
    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(elite, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[giant], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked Hill Giant must block Deftblade Elite"
    );
    lk::block(&mut e, &[(giant, elite)]);

    // Activate {1}{W} before combat damage: prevents combat damage dealt to and by Elite.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, deftblade_elite(), 0, &[], &[]);
    lk::through_combat(&mut e);

    assert!(
        on_battlefield(&e, lk::P0, deftblade_elite()).is_some(),
        "combat damage to Deftblade Elite was prevented"
    );
    assert_eq!(lk::damage_on(&e, elite), 0);
    assert_eq!(
        lk::damage_on(&e, giant),
        0,
        "combat damage by Deftblade Elite was also prevented"
    );

    // Noncombat damage (Lightning Bolt) is NOT prevented by Deftblade Elite's ability.
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, index::LIGHTNING_BOLT, &[elite], &[]);
    assert!(
        in_graveyard(&e, lk::P0, deftblade_elite()).is_some(),
        "noncombat damage is not prevented"
    );
}
