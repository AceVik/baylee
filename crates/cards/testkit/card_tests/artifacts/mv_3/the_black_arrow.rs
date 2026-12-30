#[test]
fn the_black_arrow_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_cards_dsl::{AbilityDef, Effect, Filter};
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::THE_BLACK_ARROW;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[], &[card], &[]);

    let dragon = lk::obj(&e, P0, core);
    lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    lk::use_ability(&mut e, P0, core, 1, &[], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_until_asked(&mut e, P0, card);
    lk::aim(&mut e, &[dragon], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, dragon), Zone::Graveyard);
    let arrow = lk::obj(&e, P0, card);
    let state = e.state();
    let rules = state
        .object(arrow)
        .unwrap()
        .printed_abilities(&RegistryLookup);
    let AbilityDef::Triggered {
        effects:
            [
                Effect::CaptureAffected {
                    then:
                        [
                            Effect::ForEachRemembered {
                                filter: Filter::And(parts),
                                ..
                            },
                        ],
                    ..
                },
            ],
        ..
    } = &rules[1]
    else {
        panic!("expected a damage check")
    };
    assert!(!parts.contains(&Filter::CREATURE));
}
