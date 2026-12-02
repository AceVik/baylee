//! `crates/cards/sets/2004/src/chk/eight_and_a_half_tails.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;

fn eight_and_a_half_tails() -> CardIndex {
    card_index("01c8d29f-4924-4d55-80bc-0c0c06bcb733")
}

/// Eight-and-a-Half-Tails ({W}{W} 2/2 Legendary Fox Cleric):
/// "{1}{W}: Target permanent you control gains protection from white until end
/// of turn."
/// "{1}: Target spell or permanent becomes white until end of turn."
#[test]
fn eight_and_a_half_tails_turns_spell_white_and_grants_pro_white_to_save_creature() {
    let mut e = lk::game(
        SEED,
        &[eight_and_a_half_tails(), index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[],
        &[index::LIGHTNING_BOLT],
    );
    let tails = lk::obj(&e, lk::P0, eight_and_a_half_tails());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Turn opponent's black creature white with ability 1; reverts at EOT.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::use_ability(&mut e, lk::P0, eight_and_a_half_tails(), 1, &[zombies], &[]);
    assert_eq!(
        e.state().object(zombies).unwrap().characteristics().colors,
        ColorSet::of(Color::White)
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(
        e.state().object(zombies).unwrap().characteristics().colors,
        ColorSet::of(Color::Black),
        "color change wears off at end of turn"
    );

    // P1 casts Lightning Bolt targeting P0's Grizzly Bears.
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P1, index::LIGHTNING_BOLT, 0, 0, &[bears], &[]);
    // P1 passes priority to P0 while Lightning Bolt is on the stack.
    lk::pass_once(&mut e);

    let bolt = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 2)],
    );

    // Ability 1 targets Lightning Bolt on the stack and turns it white.
    activate(&mut e, lk::P0, eight_and_a_half_tails(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bolt), "can target a spell on the stack");
    lk::aim(&mut e, &[bolt], &[]);
    // Resolve ability 1 while Bolt remains on stack.
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    assert_eq!(
        e.state().object(bolt).unwrap().characteristics().colors,
        ColorSet::of(Color::White)
    );

    // Ability 0 targets only permanents you control; give Bears protection from white.
    lk::pass_once(&mut e); // P1 passes priority back to P0 with Bolt still on stack.
    activate(&mut e, lk::P0, eight_and_a_half_tails(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears) && options.contains(&tails));
    assert!(
        !options.contains(&zombies),
        "ability 0 targets only permanents you control"
    );
    lk::aim(&mut e, &[bears], &[]);

    // Resolve ability 0 and then the now-white Lightning Bolt.
    lk::settle(&mut e);
    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Battlefield,
        "white Lightning Bolt cannot harm a creature with protection from white"
    );
    assert_eq!(lk::damage_on(&e, bears), 0);
}
