//! `Torrent of Fire` (`SCG`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn torrent_of_fire() -> CardIndex {
    card_index("00181784-9213-492a-ba8c-2028969b049e")
}

/// `Torrent of Fire` deals damage to any target equal to the greatest mana
/// value among permanents you control, ignoring higher-MV permanents your
/// opponent controls.
#[test]
fn torrent_of_fire_deals_greatest_mv_among_your_permanents_to_any_target() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Target opponent: P0 controls MV 5 Fangren Hunter, P1 controls MV 7 Gargoyle -> 5 damage.
    let mut face = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                fangren_hunter(),
            ],
        )
        .battlefield(1, &[darksteel_gargoyle()])
        .hand(0, &[torrent_of_fire()])
        .start();
    keep_mulligans(&mut face);
    reach_main_phase(&mut face, p0);

    cast_from_hand(&mut face, p0, torrent_of_fire());
    face.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p1],
        },
    )
    .unwrap();
    pass_until(&mut face, |e| at_rest(e, p0));

    assert_eq!(
        life_of(&face, p1),
        15,
        "greatest MV among P0's permanents is 5 (ignores opponent's MV 7)"
    );

    // Target creature: P0 controls MV 2 Grizzly Bears -> deals 2 to 3/3 Hill Giant (survives).
    let mut creature = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[torrent_of_fire()])
        .start();
    keep_mulligans(&mut creature);
    reach_main_phase(&mut creature, p0);

    let opp_giant = on_battlefield(&creature, p1, index::HILL_GIANT).unwrap();
    cast_from_hand(&mut creature, p0, torrent_of_fire());
    creature
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut creature, |e| at_rest(e, p0));

    let giant = creature.state().object(opp_giant).unwrap();
    assert_eq!(giant.zone, Zone::Battlefield);
    assert_eq!(giant.damage, 2);
}
