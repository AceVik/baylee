//! `Might of Alara` — `{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn might_of_alara() -> CardIndex {
    card_index("44570849-b2b0-47a8-9d77-f7c738896a0a")
}

/// Oracle: "Domain — Target creature gets +1/+1 until end of turn for each basic
/// land type among lands you control."
#[test]
fn might_of_alara_gives_domain_pump_from_zero_up_to_five_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Domain = 0: only nonbasic Darksteel Citadel on battlefield + Llanowar Elves for {G}.
    let mut engine0 = Duel::new(SEED, forest())
        .hand(0, &[might_of_alara()])
        .battlefield(0, &[index::DARKSTEEL_CITADEL, index::LLANOWAR_ELVES])
        .start();
    keep_mulligans(&mut engine0);
    reach_main_phase(&mut engine0, p0);

    let elves = on_battlefield(&engine0, p0, index::LLANOWAR_ELVES).unwrap();
    cast_from_hand(&mut engine0, p0, might_of_alara());
    aim_at(&mut engine0, p0, elves);
    pass_until(&mut engine0, stack_is_empty);
    assert_eq!(pt(&engine0, elves), (1, 1), "0 basic land types -> +0/+0");

    // Domain = 5: Taiga (Mountain+Forest) + Underground Sea (Island+Swamp) + Plains = 5 types.
    let mut engine5 = Duel::new(SEED, forest())
        .hand(0, &[might_of_alara()])
        .battlefield(
            0,
            &[
                index::TAIGA,
                index::UNDERGROUND_SEA,
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine5);
    reach_main_phase(&mut engine5, p0);

    let bears = on_battlefield(&engine5, p0, index::GRIZZLY_BEARS).unwrap();
    let taiga = on_battlefield(&engine5, p0, index::TAIGA).unwrap();
    engine5
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: taiga,
                ability_index: 0,
            },
        )
        .unwrap();
    if matches!(engine5.pending(), Pending::ChooseColor { .. }) {
        engine5
            .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
            .unwrap();
    }
    cast_with_floating(&mut engine5, p0, might_of_alara());
    aim_at(&mut engine5, p0, bears);
    pass_until(&mut engine5, stack_is_empty);
    assert_eq!(
        pt(&engine5, bears),
        (7, 7),
        "5 distinct basic land types give +5/+5 to 2/2 Grizzly Bears"
    );

    reach_their_main_phase(&mut engine5, p1);
    assert_eq!(pt(&engine5, bears), (2, 2));
}
