//! PLANE-DIE: the kit supplies the planar event.
use super::*;

#[test]
fn raven_s_run() {
    let plane = card_index("b53e06af-be18-4f75-9dd0-7494ec867b13");
    let mut e = game(plane, "", "Grizzly Bears;Gray Ogre;1:Hill Giant");
    main_phase(&mut e);
    let ids = [
        perm(&e, P0, "Grizzly Bears"),
        perm(&e, P0, "Gray Ogre"),
        perm(&e, P1, "Hill Giant"),
    ];
    for id in ids {
        assert!(keywords(&e, id).contains(KeywordSet::WITHER));
    }
    chaos(&mut e);
    target(&mut e, ids[0]);
    target(&mut e, ids[1]);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("missing third target")
    };
    assert_eq!(options.as_slice(), &[ids[2]]);
    target(&mut e, ids[2]);
    settle(&mut e);
    assert_eq!(counters_on(&e, ids[0], CounterKind::M1M1), 1);
    assert_eq!((yard(&e, P0), yard(&e, P1)), (1, 1));
    leave(&mut e);
    assert!(!keywords(&e, ids[0]).contains(KeywordSet::WITHER));
}
