//! `Decree of Justice` (`SCG`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{color::Color, generated::subtypes};
use baylee_engine::choice::NumberPrompt;

fn decree_of_justice() -> CardIndex {
    card_index("67a98359-6f02-4556-ad47-c01b643686d6")
}

/// Hardcasting `Decree of Justice` for `{X}{X}{2}{W}{W}` creates `X` 4/4 white
/// Angel tokens with flying. Cycling it for `{2}{W}` lets you pay `{X}` on the
/// `CycledThis` trigger to create `X` 1/1 white Soldier tokens before drawing.
#[test]
fn decree_of_justice_makes_x_angels_on_cast_and_x_soldiers_on_cycle() {
    let p0 = PlayerId::new(0);

    // Hardcast with X = 2 (pays {2}{2}{2}{W}{W} = 8 mana).
    let mut cast_game = Duel::new(SEED, plains())
        .battlefield(0, &[plains(); 8])
        .hand(0, &[decree_of_justice()])
        .start();
    keep_mulligans(&mut cast_game);
    reach_main_phase(&mut cast_game, p0);

    tap_all_mana(&mut cast_game, p0);
    cast_with_floating(&mut cast_game, p0, decree_of_justice());
    let Pending::ChooseNumber {
        player, min, max, ..
    } = cast_game.pending().clone()
    else {
        panic!("expected ChooseNumber for X, got {:?}", cast_game.pending());
    };
    assert_eq!((player, min, max), (p0, 0, 2));
    cast_game.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    assert_eq!(
        cast_game.state().players[0].mana_pool.total(),
        0,
        "spent {{2}}{{2}}{{2}}{{W}}{{W}}"
    );
    pass_until(&mut cast_game, |e| at_rest(e, p0));

    let angels = tokens_of(&cast_game, p0);
    assert_eq!(angels.len(), 2);
    for angel in angels {
        let obj = cast_game.state().object(angel).unwrap();
        assert_eq!(pt(&cast_game, angel), (4, 4));
        assert!(obj.characteristics().colors.contains(Color::White));
        assert!(
            obj.characteristics()
                .subtypes
                .contains(subtypes::creature::ANGEL)
        );
        assert!(keywords(&cast_game, angel).contains(KeywordSet::FLYING));
    }

    // Cycling {2}{W} with 3 extra white mana floating -> pay X = 3 for 3 Soldiers.
    let mut cyc = Duel::new(SEED, plains())
        .battlefield(0, &[plains(); 6])
        .hand(0, &[decree_of_justice()])
        .start();
    keep_mulligans(&mut cyc);
    reach_main_phase(&mut cyc, p0);

    let decree = in_hand(&cyc, p0, decree_of_justice()).unwrap();
    tap_all_mana(&mut cyc, p0);
    cyc.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: decree,
            ability_index: 0,
        },
    )
    .unwrap();
    assert_eq!(cyc.state().players[0].mana_pool.total(), 3);
    assert_eq!(cyc.state().zones.list(ZoneLocation::Stack).len(), 2);

    pass_until(&mut cyc, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = cyc.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(
        (player, min, max, reason),
        (p0, 0, 3, NumberPrompt::VariableManaPayment)
    );
    cyc.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    pass_until(&mut cyc, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
    });

    let soldiers = tokens_of(&cyc, p0);
    assert_eq!(soldiers.len(), 3);
    assert_eq!(cyc.state().players[0].mana_pool.total(), 0);
    assert!(
        cyc.state().zones.list(ZoneLocation::Hand(p0)).is_empty(),
        "Soldiers created before cycling draw resolves"
    );
    for soldier in soldiers {
        let obj = cyc.state().object(soldier).unwrap();
        assert_eq!(pt(&cyc, soldier), (1, 1));
        assert!(obj.characteristics().colors.contains(Color::White));
        assert!(
            obj.characteristics()
                .subtypes
                .contains(subtypes::creature::SOLDIER)
        );
    }

    pass_until(&mut cyc, |e| at_rest(e, p0));
    assert_eq!(cyc.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
}
