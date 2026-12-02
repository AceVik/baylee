//! Behavioral test for `cards/enchantments/mv_2/lumithread_field.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lumithread_field() -> CardIndex {
    card_index("4f7fdae1-43a8-460a-8944-54c433ac83fa")
}

#[test]
fn lumithread_field_morphs_then_turns_face_up_to_boost_your_creatures_toughness() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[lumithread_field()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    // Cast face down as a 2/2 creature for {3}.
    let plains_ids = all_on_battlefield(&engine, p0, plains());
    for land in &plains_ids[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, lumithread_field());
    let slot = choose_cast_kind(&engine, CastModeKind::Disguise);
    engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let field = on_battlefield(&engine, p0, lumithread_field()).unwrap();
    assert!(
        engine
            .state()
            .object(field)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&engine, field), (2, 2));
    assert_eq!(
        pt(&engine, bears),
        (2, 2),
        "face-down Lumithread Field grants no +0/+1"
    );

    // Turn face up for {1}{W}: stops being a creature and grants +0/+1 to creatures you control.
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: field,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    assert!(
        !engine
            .state()
            .object(field)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert!(
        power_of(&engine, field).is_none(),
        "face-up Enchantment is not a creature"
    );
    assert_eq!(pt(&engine, bears), (2, 3), "your creatures now get +0/+1");
}
