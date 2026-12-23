//! A copied token that keeps its haste is worth what one that loses it is.

use super::*;
use baylee_cards_dsl::{
    Amount, CopyCleanup, Duration, Effect, Filter, KeywordSet, PlayerRel, TargetSpec, ZoneSel,
};

const fn copy(haste_until_eot: bool) -> Effect {
    Effect::CreateTokenCopy {
        target: TargetSpec::ThisObject,
        controller: PlayerRel::You,
        amount: Amount::Fixed(1),
        mods: &[],
        tapped: false,
        attacking: false,
        haste_until_eot,
        cleanup: CopyCleanup::None,
    }
}

/// "That token gains haste" is an instruction of its own behind the copy; the
/// house must not take the whole ability for one it cannot read.
#[test]
fn a_haste_without_an_end_leaves_the_copy_readable() {
    static KEEPS: [Effect; 2] = [
        copy(false),
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::PumpEventObject {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::Indefinitely,
            }],
        },
    ];
    let bear = carded(permanent(obj(1), ME, 2), "Grizzly Bears", TypeSet::CREATURE);
    let v = view(0, &[20, 20], vec![bear.clone()]);
    let origin = Origin {
        id: bear.id,
        object: Some(&bear),
    };
    let worth = |effects: &[Effect]| agent().effects_worth(&v, origin, effects, Aim::Source, 0);
    let ends = worth(&[copy(true)]);
    assert!(ends.is_some_and(|w| w > 0), "{ends:?}");
    assert_eq!(worth(&[Effect::Sequence(&KEEPS)]), ends);
}

/// "They gain menace until end of turn" is something else, and not nothing.
#[test]
fn another_keyword_is_not_taken_for_that_haste() {
    const fn found_gain(keywords: KeywordSet, duration: Duration) -> Effect {
        Effect::PumpEventObject {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords,
            duration,
        }
    }
    static MENACE: [Effect; 1] = [found_gain(KeywordSet::MENACE, Duration::UntilEndOfTurn)];
    static BOTH: [Effect; 1] = [found_gain(
        KeywordSet::MENACE.union(KeywordSet::HASTE),
        Duration::UntilEndOfTurn,
    )];
    let bear = carded(permanent(obj(1), ME, 2), "Grizzly Bears", TypeSet::CREATURE);
    let v = view(0, &[20, 20], vec![bear.clone()]);
    let origin = Origin {
        id: bear.id,
        object: Some(&bear),
    };
    for then in [&MENACE, &BOTH] {
        let gain = Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then,
        };
        let worth = agent().effects_worth(&v, origin, &[gain], Aim::Source, 0);
        assert_eq!(
            worth,
            agent().effects_worth(&v, origin, then, Aim::Source, 0)
        );
        assert_ne!(worth, Some(0));
    }
}
