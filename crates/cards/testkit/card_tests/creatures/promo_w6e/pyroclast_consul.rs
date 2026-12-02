//! `crates/cards/sets/2008/src/mor/pyroclast_consul.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pyroclast_consul() -> CardIndex {
    card_index("095ec64c-390a-4d21-a29c-590e0147938e")
}

#[test]
fn pyroclast_consul_kinship_deals_two_to_each_creature() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[pyroclast_consul()])
            .battlefield(1, &[gray_ogre(), serra_angel()])
            .hand(0, &[earth_elemental()]),
    );
    let consul = on_battlefield(&e, p0, pyroclast_consul()).expect("Consul");
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let top = hand_to_library_top(&mut e, p0, earth_elemental());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(
        e.state().object(ogre).expect("killed Ogre").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().object(consul).expect("Consul").damage, 2);
    assert_eq!(e.state().object(angel).expect("Angel").damage, 2);
}
