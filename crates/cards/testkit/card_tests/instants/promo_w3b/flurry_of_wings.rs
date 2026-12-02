//! `Flurry of Wings` — `{G}{W}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn flurry_of_wings() -> CardIndex {
    card_index("259b3d11-02e2-43c6-9eed-4ffabb6f9fcf")
}

/// Oracle: "Create X 1/1 white Bird Soldier creature tokens with flying, where X
/// is the number of attacking creatures."
#[test]
fn flurry_of_wings_creates_one_flying_bird_soldier_per_attacking_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[flurry_of_wings(), flurry_of_wings()])
        .battlefield(
            0,
            &[forest(), plains(), island(), forest(), plains(), island()],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::SAVANNAH_LIONS,
                index::ELITE_VANGUARD,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let count_tokens = |e: &Engine<RegistryLookup>| -> Vec<ObjectId> {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&id| {
                e.state()
                    .object(id)
                    .is_some_and(|o| o.controller == p0 && o.card.is_none())
            })
            .collect()
    };

    // With zero attacking creatures in main phase, creates 0 tokens (tap only 3 of the 6 lands).
    let f0 = all_on_battlefield(&engine, p0, forest())[0];
    let p0_pl = all_on_battlefield(&engine, p0, plains())[0];
    let i0 = all_on_battlefield(&engine, p0, island())[0];
    tap_mana_where(&mut engine, p0, |id| id == f0 || id == p0_pl || id == i0);
    cast_with_floating(&mut engine, p0, flurry_of_wings());
    pass_until(&mut engine, stack_is_empty);
    assert!(count_tokens(&engine).is_empty());

    // On P1's turn, P1 attacks with 2 creatures (leaving Vanguard untapped back home).
    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0)), (lions, Defender::Player(p0))],
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, flurry_of_wings());
    pass_until(&mut engine, stack_is_empty);

    let tokens = count_tokens(&engine);
    assert_eq!(
        tokens.len(),
        2,
        "two attacking creatures created two tokens"
    );
    for tok in tokens {
        assert_eq!(pt(&engine, tok), (1, 1));
        assert_eq!(
            partials_w1b_kit::colors_of(&engine, tok),
            ColorSet::of(Color::White)
        );
        assert!(keywords(&engine, tok).contains(KeywordSet::FLYING));
        assert!(partials_w1b_kit::has_subtype(
            &engine,
            tok,
            baylee_core::generated::subtypes::creature::BIRD
        ));
        assert!(partials_w1b_kit::has_subtype(
            &engine,
            tok,
            baylee_core::generated::subtypes::creature::SOLDIER
        ));
    }
}
