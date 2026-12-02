//! `crates/cards/sets/2007/src/lrw/glarewielder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glarewielder() -> CardIndex {
    card_index("9d3136da-3efa-4103-9d35-8da87d318544")
}

#[test]
fn glarewielder_falter_two_blockers_and_attacks_with_haste() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(1, &[serra_angel(), llanowar_elves()])
            .hand(0, &[glarewielder()]),
    );
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let elf = on_battlefield(&e, p1, llanowar_elves()).expect("opp Elf");

    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, glarewielder());
    let normal = choose_cast_kind(&e, CastModeKind::Normal);
    e.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![angel, elf], vec![]);
    pass_until(&mut e, stack_is_empty);

    let gw = on_battlefield(&e, p0, glarewielder()).expect("Glarewielder");
    assert!(keywords(&e, gw).contains(KeywordSet::HASTE));
    assert!(keywords(&e, angel).contains(KeywordSet::CANT_BLOCK));
    assert!(keywords(&e, elf).contains(KeywordSet::CANT_BLOCK));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(gw, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 17);
}
