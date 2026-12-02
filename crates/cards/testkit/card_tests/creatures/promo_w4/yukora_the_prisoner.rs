//! `cards/creatures/promo_w4/yukora_the_prisoner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn yukora_the_prisoner() -> CardIndex {
    card_index("10026343-a8cd-4a99-b4d9-ff7611f52052")
}

/// Yukora, the Prisoner ({2}{B}{B} 5/5 Legendary Demon Spirit):
/// "When Yukora leaves the battlefield, sacrifice all non-Ogre creatures you
/// control."
#[test]
fn yukora_leaving_battlefield_sacrifices_your_non_ogre_creatures_only() {
    let mut e = lk::game(
        SEED,
        &[
            yukora_the_prisoner(),
            grizzly_bears(),
            llanowar_elves(),
            index::OGRE_JAILBREAKER,
        ],
        &[grizzly_bears()],
        &[unsummon()],
        &[],
    );
    let yukora = lk::obj(&e, lk::P0, yukora_the_prisoner());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let my_elf = lk::obj(&e, lk::P0, llanowar_elves());
    let my_ogre = lk::obj(&e, lk::P0, index::OGRE_JAILBREAKER);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, yukora), (5, 5));

    // Bounce Yukora with Unsummon -> leaves-the-battlefield trigger sacrifices your non-Ogres.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, unsummon(), &[yukora], &[]);

    assert_eq!(lk::zone_of(&e, yukora), Zone::Hand);
    assert_eq!(lk::zone_of(&e, my_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, my_elf), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, my_ogre),
        Zone::Battlefield,
        "Ogres you control are spared"
    );
    assert_eq!(
        lk::zone_of(&e, opp_bear),
        Zone::Battlefield,
        "opponent's creatures are unaffected"
    );
}
