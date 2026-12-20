use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn only_the_finder_sees_the_card_and_can_play_it_as_a_land() {
    let card = card_index("6d56aeb1-0a50-46b6-abdb-cd6575a98dc3");
    let archivist = card_index("08b13e1f-27ca-40a8-b5ed-88ac933d24bf");
    let mut e = kit::game_now(SEED, &[], &[archivist], &[card], &[]);
    let size = library_size(&e, P1);
    let life = kit::life(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card);
    e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player: P0,
        options,
        min: 1,
        max: 1,
        ..
    } = e.pending()
    else {
        panic!("{:?}", e.pending())
    };
    let found = options[0];
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), life);
    assert_eq!(library_size(&e, P1), size - 1);
    let object = e.state().object(found).unwrap();
    assert_eq!(object.zone, Zone::Exile);
    assert!(object.status.contains(Status::FACE_DOWN));
    assert!(object.may_look_at_exile(P0));
    assert!(!object.may_look_at_exile(P1));
    e.apply(P0, PlayerAction::PlayLand { card: found }).unwrap();
    let land = e.state().object(found).unwrap();
    assert_eq!(
        (land.zone, land.controller, land.owner),
        (Zone::Battlefield, P0, P1)
    );
    assert!(!land.status.contains(Status::FACE_DOWN));
}
