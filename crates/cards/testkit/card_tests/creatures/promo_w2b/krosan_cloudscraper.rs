//! `crates/cards/sets/2003/src/lgn/krosan_cloudscraper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn krosan_cloudscraper() -> CardIndex {
    card_index("a0ff742b-f709-43ac-84d2-dc00c723bad6")
}

/// Krosan Cloudscraper ({7}{G}{G}{G} 13/13 Beast Mutant, Morph {7}{G}{G}):
/// "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}."
#[test]
fn krosan_cloudscraper_morphs_and_requires_upkeep_payment_or_sacrifices() {
    // Cast face down as a 2/2 for {3}, then flip face up for {7}{G}{G} into a 13/13.
    let mut e_morph = lk::game(SEED, &[], &[], &[krosan_cloudscraper()], &[]);
    lk::float(&mut e_morph, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e_morph, lk::P0, krosan_cloudscraper());
    if let Pending::ChooseCastMode { options, .. } = e_morph.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e_morph
            .apply(lk::P0, PlayerAction::ChooseMode(morph))
            .unwrap();
    }
    lk::settle(&mut e_morph);
    let morphed = lk::obj(&e_morph, lk::P0, krosan_cloudscraper());
    assert_eq!(pt(&e_morph, morphed), (2, 2));

    lk::float(
        &mut e_morph,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 7)],
    );
    e_morph
        .apply(
            lk::P0,
            PlayerAction::ActivateAbility {
                source: morphed,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    assert_eq!(pt(&e_morph, morphed), (13, 13));
    assert_eq!(lk::pool_total(&e_morph, lk::P0), 0);

    // Upkeep payment accepted: tapping two Forests for {G}{G} keeps Cloudscraper on board.
    let mut e_pay = Duel::new(SEED, forest())
        .battlefield(0, &[krosan_cloudscraper(), forest(), forest()])
        .start();
    keep_mulligans(&mut e_pay);
    pass_until(&mut e_pay, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    e_pay.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();
    tap_all_mana(&mut e_pay, lk::P0);
    lk::pass_once(&mut e_pay);
    lk::settle(&mut e_pay);
    assert!(on_battlefield(&e_pay, lk::P0, krosan_cloudscraper()).is_some());

    // Upkeep payment declined: Krosan Cloudscraper is sacrificed.
    let mut e_no = Duel::new(SEED, forest())
        .battlefield(0, &[krosan_cloudscraper(), forest(), forest()])
        .start();
    keep_mulligans(&mut e_no);
    pass_until(&mut e_no, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    e_no.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut e_no);
    assert!(on_battlefield(&e_no, lk::P0, krosan_cloudscraper()).is_none());
    assert!(in_graveyard(&e_no, lk::P0, krosan_cloudscraper()).is_some());
}
