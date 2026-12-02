//! `crates/cards/sets/2006/src/gpt/spelltithe_enforcer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn spelltithe_enforcer() -> CardIndex {
    card_index("0da4988f-47ca-4786-ac33-edbc9cfd6785")
}

/// Spelltithe Enforcer ({3}{W}{W} 3/3 Elephant Wizard):
/// "Whenever an opponent casts a spell, that player sacrifices a permanent of
/// their choice unless they pay {1}."
#[test]
fn spelltithe_enforcer_taxes_opponent_spells_or_forces_permanent_sacrifice() {
    for pay in [false, true] {
        let mut e = lk::game(
            SEED + u64::from(pay),
            &[spelltithe_enforcer()],
            &[index::GRIZZLY_BEARS],
            &[],
            &[index::LANTERN_KAMI],
        );
        let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

        reach_their_main_phase(&mut e, lk::P1);
        if pay {
            lk::float(
                &mut e,
                lk::P1,
                &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
            );
        } else {
            lk::float(&mut e, lk::P1, &[(ManaColor::White, 1)]);
        }

        cast_with_floating(&mut e, lk::P1, index::LANTERN_KAMI);
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    prompt: YesNoPrompt::PayTax { mana: 1 },
                    ..
                }
            )
        });
        lk::yes_no(&mut e, pay);

        if !pay {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseCards { .. })
            });
            let Pending::ChooseCards {
                player, options, ..
            } = e.pending().clone()
            else {
                unreachable!()
            };
            assert_eq!(player, lk::P1);
            assert_eq!(options, vec![bears]);
            e.apply(
                lk::P1,
                PlayerAction::ChooseObjects {
                    objects: vec![bears],
                },
            )
            .unwrap();
        }
        lk::settle(&mut e);

        assert_eq!(
            lk::zone_of(&e, bears),
            if pay {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            },
            "paying {{1}} keeps Bears; declining sacrifices it"
        );
    }
}
