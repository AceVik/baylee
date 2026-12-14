use super::{
    HashSet, LaneKind, ObjectId, ObjectStatus, PermanentFan, PlayerId, Registry, TypeSet,
    ViewBuilder, model, printed, token,
};

#[test]
fn each_card_in_a_hundred_token_stack_is_reachable_in_bounded_pages() {
    let view = ViewBuilder::new(8)
        .with_battlefield(4, (1..=100).map(|id| token(id, 4, "Soldier", 1, 1)))
        .build();
    let all: Vec<_> = (1..=100).map(|i| ObjectId::new(i, 0)).collect();
    let mut seen = vec![all[0]];
    let mut next = Some(PermanentFan::first(all[0]));
    while let Some(mut page) = next {
        let mut board = model(&view);
        assert!(page.open(&mut board, &view, &HashSet::new(), Registry::none()));
        let soldiers = board
            .pod(PlayerId::new(4))
            .unwrap()
            .lane(LaneKind::Creatures)
            .unwrap();
        assert_eq!(soldiers.permanent_count(), 100);
        assert!((2..=6).contains(&soldiers.groups.len()));
        assert_eq!(
            page.whole(&board, soldiers.groups[1].representative),
            Some(all.clone())
        );
        seen.extend(soldiers.groups[1..].iter().map(|g| g.representative));
        next = page.next_page();
        assert!(seen.len() <= all.len());
    }
    assert_eq!(seen, all);
}

#[test]
fn lands_and_other_permanents_keep_individual_offers_and_never_loan_hidden_faces() {
    for kind in [TypeSet::LAND, TypeSet::ARTIFACT, TypeSet::CREATURE] {
        let mut copies: Vec<_> = (1..=3)
            .map(|i| {
                let mut card = printed(i, 0, "Copy", 7);
                card.types = kind;
                card
            })
            .collect();
        let first = copies[0].id;
        let second = copies[1].id;
        let view = ViewBuilder::new(3)
            .with_battlefield(0, copies.clone())
            .build();
        let mut board = model(&view);
        let mut fan = PermanentFan::first(first);
        assert!(fan.open(
            &mut board,
            &view,
            &HashSet::from([second]),
            Registry::none()
        ));
        assert!(!board.group(first).unwrap().activatable);
        assert!(board.group(second).unwrap().activatable);
        copies[1].status = ObjectStatus::FACE_DOWN;
        copies[1].card = None;
        let view = ViewBuilder::new(3).with_battlefield(0, copies).build();
        let mut board = model(&view);
        assert!(!fan.open(&mut board, &view, &HashSet::new(), Registry::none()));
        assert_eq!(board.group(first).unwrap().count(), 2);
        let hidden = board.group(second).unwrap();
        assert_eq!(hidden.count(), 1);
        assert!(hidden.art.is_none());
        assert!(!PermanentFan::first(second).open(
            &mut board,
            &view,
            &HashSet::new(),
            Registry::none()
        ));
    }
}
