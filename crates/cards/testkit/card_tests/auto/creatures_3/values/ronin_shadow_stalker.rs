//! Ronin, Shadow Stalker (MSH), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Pay 2 life: Add two mana of any one color. Spend this mana only to cast
/// Equipment spells or activate equip abilities. Activate only once each turn.
/// {T}, Sacrifice an Equipment attached to Ronin: Target creature gets -4/-4
/// until end of turn. Activate only as a sorcery."
#[test]
fn ronin_buys_a_sword_with_life_and_gives_it_up_to_kill() {
    let ronin_card = index::RONIN_SHADOW_STALKER;
    let sword = index::SHORT_SWORD;
    let mut e = lk::game_now(
        SEED,
        &[ronin_card, index::BONESPLITTER],
        &[index::HILL_GIANT],
        &[sword, index::SHOCK],
        &[],
    );
    let ronin = lk::obj(&e, lk::P0, ronin_card);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    assert!(
        !lk::offered(&e, ronin_card, lk::P0, 1),
        "no Equipment is attached"
    );
    activate(&mut e, lk::P0, ronin_card, 0);
    let Pending::ChooseColor { options, .. } = e.pending().clone() else {
        panic!("a colour, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 5);
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .expect("a colour of the offer");
    assert_eq!(lk::life(&e, lk::P0), 18);
    assert!(!lk::castable(&e, lk::P0, index::SHOCK), "no Equipment");
    assert!(!lk::offered(&e, ronin_card, lk::P0, 0), "once each turn");

    lk::cast_at(&mut e, lk::P0, sword, &[], &[]);
    lk::use_ability(&mut e, lk::P0, sword, 0, &[ronin], &[]);
    assert_eq!(pt(&e, ronin), (4, 4));
    let sword_id = lk::obj(&e, lk::P0, sword);
    activate(&mut e, lk::P0, ronin_card, 1);
    lk::resolve_with(&mut e, &[giant, sword_id]);
    assert!(on_battlefield(&e, lk::P1, index::HILL_GIANT).is_none());
    assert!(on_battlefield(&e, lk::P0, sword).is_none(), "sacrificed");
    assert!(on_battlefield(&e, lk::P0, index::BONESPLITTER).is_some());
    assert!(lk::tapped(&e, ronin));
}
