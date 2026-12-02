//! Tests for `Greater Auramancy` (`e6e888ea-9935-4df2-a344-c54637e55f43`).
use super::*;

fn greater_auramancy() -> CardIndex {
    card_index("e6e888ea-9935-4df2-a344-c54637e55f43")
}

fn boon_reflection() -> CardIndex {
    card_index("b86d3142-568a-4eea-b1ae-5fcfc1453533")
}

#[test]
fn greater_auramancy_shields_other_enchantments_and_enchanted_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(526, plains())
        .battlefield(
            0,
            &[
                greater_auramancy(),
                boon_reflection(),
                plains(),
                grizzly_bears(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[holy_strength()])
        .hand(1, &[naturalize()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let auramancy = on_battlefield(&engine, p0, greater_auramancy()).unwrap();
    let boon = on_battlefield(&engine, p0, boon_reflection()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let aura = w5_cast_aura(&mut engine, p0, holy_strength(), bears);

    assert!(!keywords(&engine, auramancy).contains(KeywordSet::SHROUD));
    assert!(keywords(&engine, boon).contains(KeywordSet::SHROUD));
    assert!(keywords(&engine, aura).contains(KeywordSet::SHROUD));
    assert!(keywords(&engine, bears).contains(KeywordSet::SHROUD));
    assert!(!keywords(&engine, elves).contains(KeywordSet::SHROUD));

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, naturalize());
    let menu = target_menu(&engine);
    assert!(menu.contains(&auramancy));
    assert!(!menu.contains(&boon));
    assert!(!menu.contains(&aura));
}
