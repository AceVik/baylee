//! `Gleam of Resistance` — `{4}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gleam_of_resistance() -> CardIndex {
    card_index("c4c0a391-4549-4041-bc6d-09f8b756868e")
}

/// Oracle: "Creatures you control get +1/+2 until end of turn. Untap those creatures.
/// Basic landcycling {1}{W}"
#[test]
fn gleam_of_resistance_pumps_and_untaps_only_your_creatures_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[gleam_of_resistance()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Attack with Grizzly Bears so it becomes tapped, then cast Gleam in second main.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert!(is_tapped(&engine, bears));

    cast_from_hand(&mut engine, p0, gleam_of_resistance());
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, bears), "your creature was untapped");
    assert_eq!(pt(&engine, bears), (3, 4), "2/2 +1/+2 = 3/4");
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));
}

#[test]
fn gleam_of_resistance_basic_landcycling_finds_only_basic_lands() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[gleam_of_resistance(), badlands(), plains(), island()])
        .battlefield(0, &[plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib = partials_w1b_kit::replace_library(&mut engine, p0, &[badlands(), plains(), island()]);
    let bad = lib[0];
    let basic_i = lib[2];

    tap_all_mana(&mut engine, p0);
    let card_in_hand = in_hand(&engine, p0, gleam_of_resistance()).unwrap();
    let ab = partials_w1b_kit::offered(&engine, card_in_hand)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, card_in_hand, ab);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, card_in_hand),
        Zone::Graveyard
    );

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected library search prompt");
    };
    assert!(!options.contains(&bad), "nonbasic Badlands excluded");
    assert!(options.contains(&basic_i), "basic Island offered");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![basic_i],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, basic_i), Zone::Hand);
}
