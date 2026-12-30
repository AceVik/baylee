#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_unanimated_core_is_a_zombie() {
    for revision in [8, RULES_REVISION] {
        let spell = index::AIM_FOR_THE_HEAD;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[index::FIRDOCH_CORE, index::SCATHE_ZOMBIES],
            &[spell],
            &[],
        );
        let core = lk::obj(&e, P1, index::FIRDOCH_CORE);
        let zombie = lk::obj(&e, P1, index::SCATHE_ZOMBIES);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        cast_with_floating(&mut e, P0, spell);
        e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("expected a Zombie")
        };
        assert_eq!(options.contains(&core), revision >= 9);
        let victim = if revision >= 9 { core } else { zombie };
        lk::aim(&mut e, &[victim], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, victim), Zone::Exile);
    }
}
