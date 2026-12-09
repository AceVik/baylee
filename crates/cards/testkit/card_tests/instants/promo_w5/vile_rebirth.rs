//! `sets/2012/src/m13/vile_rebirth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn vile_rebirth() -> CardIndex {
    card_index("6845a62f-e0f1-448c-beeb-abac2dabd975")
}

/// Vile Rebirth (`6845a62f-e0f1-448c-beeb-abac2dabd975`) — {B} Instant:
/// "Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token."
#[test]
fn vile_rebirth_exiles_creature_card_from_graveyard_and_creates_zombie_token() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[vile_rebirth()],
        &[index::GRIZZLY_BEARS, index::SHOCK],
    );
    let bears = hand_to_graveyard(&mut e, P1, index::GRIZZLY_BEARS);
    let shock = hand_to_graveyard(&mut e, P1, index::SHOCK);

    lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, vile_rebirth());

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected graveyard target choice");
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&shock),
        "noncreature graveyard card cannot be targeted"
    );

    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);
    let zombies: Vec<ObjectId> = e
        .state()
        .battlefield_seen()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P0 && o.token.is_some())
        })
        .collect();
    assert_eq!(zombies.len(), 1);
    let c = e.state().object(zombies[0]).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
    assert!(c.subtypes.contains(subtypes::creature::ZOMBIE));
}
