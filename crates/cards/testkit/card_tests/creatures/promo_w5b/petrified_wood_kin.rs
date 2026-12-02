//! `crates/cards/sets/2006/src/gpt/petrified_wood_kin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn petrified_wood_kin() -> CardIndex {
    card_index("3bc9649c-4350-4c6a-8441-dc76a5f833af")
}

/// Petrified Wood-Kin ({6}{G} 3/3 Elemental Warrior):
/// "This spell can't be countered."
/// "Bloodthirst X (This creature enters with X +1/+1 counters on it, where X is
/// the damage dealt to your opponents this turn.)"
/// "Protection from instants."
#[test]
fn petrified_wood_kin_is_uncounterable_bloodthirst_x_and_pro_instants() {
    let mut e = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER, index::GRIZZLY_BEARS],
        &[],
        &[
            index::LIGHTNING_BOLT,
            petrified_wood_kin(),
            index::LIGHTNING_BOLT,
        ],
        &[counterspell()],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    // Deal 3 (Bolt) + 1 (Prodigal Sorcerer) = 4 damage to P1 this turn.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 2),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 6),
        ],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::use_ability(&mut e, lk::P0, index::PRODIGAL_SORCERER, 0, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 16);

    // Cast Petrified Wood-Kin; P1 tries Counterspell -> uncounterable so it still resolves!
    cast_with_floating(&mut e, lk::P0, petrified_wood_kin());
    let spell = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::pass_once(&mut e); // P0 passes priority to P1.
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut e, lk::P1, counterspell(), &[spell], &[]);

    let wood_kin = lk::obj(&e, lk::P0, petrified_wood_kin());
    assert_eq!(counters_on(&e, wood_kin, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, wood_kin), (7, 7), "3/3 + 4 Bloodthirst X counters");

    // Protection from instants prevents Lightning Bolt from targeting Petrified Wood-Kin.
    cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&wood_kin),
        "protection from instants blocks instant targeting"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
}
