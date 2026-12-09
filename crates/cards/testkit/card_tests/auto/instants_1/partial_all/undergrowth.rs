use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{PRODIGAL_SORCERER, RAGING_GOBLIN};

#[test]
fn undergrowth_optional_mana_allows_only_red_creatures_to_deal_combat_damage() {
    let undergrowth = card_index("f125b6b0-c5ff-44d1-bf99-ebc537d37fc3");
    for (cast_kind, expected_life) in [(CastModeKind::Normal, 19), (CastModeKind::OptionalCost, 18)]
    {
        let mut engine = lk::game_now(
            SEED,
            &[
                forest(),
                mountain(),
                mountain(),
                mountain(),
                grizzly_bears(),
                RAGING_GOBLIN,
                PRODIGAL_SORCERER,
            ],
            &[],
            &[undergrowth],
            &[],
        );
        let green = lk::obj(&engine, lk::P0, grizzly_bears());
        let red = lk::obj(&engine, lk::P0, RAGING_GOBLIN);
        tap_all_mana(&mut engine, lk::P0);
        cast_with_floating(&mut engine, lk::P0, undergrowth);
        let mode = choose_cast_kind(&engine, cast_kind);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(mode))
            .unwrap();
        lk::settle(&mut engine);

        activate(&mut engine, lk::P0, PRODIGAL_SORCERER, 0);
        lk::aim(&mut engine, &[], &[lk::P1]);
        lk::settle(&mut engine);
        assert_eq!(lk::life(&engine, lk::P1), 19);

        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        engine
            .apply(
                lk::P0,
                PlayerAction::DeclareAttackers {
                    attackers: vec![
                        (green, Defender::Player(lk::P1)),
                        (red, Defender::Player(lk::P1)),
                    ],
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(lk::life(&engine, lk::P1), expected_life, "{cast_kind:?}");
    }
}
