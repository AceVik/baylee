use super::*;
use crate::test_support::{ViewBuilder, token};
use baylee_engine::choice::{AttackLimit, BlockOption, TargetPrompt};

fn id(n: u32) -> ObjectId {
    ObjectId::new(n, 0)
}

fn board() -> PlayerView {
    ViewBuilder::new(2)
        .with_battlefield(
            0,
            (1..=100)
                .map(|n| token(n, 0, "Soldier", 1, 1))
                .collect::<Vec<_>>(),
        )
        .with_battlefield(
            1,
            (101..=200)
                .map(|n| token(n, 1, "Soldier", 1, 1))
                .collect::<Vec<_>>(),
        )
        .build()
}

fn targets(view: &PlayerView) -> Interaction {
    Interaction::new(
        Pending::ChooseTargets {
            player: view.seat,
            options: view.battlefield.iter().map(|o| o.id).collect(),
            player_options: vec![view.seat],
            min: 1,
            max: 100,
            reason: TargetPrompt::Targets,
        },
        view.seat,
    )
}

#[test]
fn two_hundred_identical_targets_keep_their_controller_and_every_original_index() {
    let view = board();
    let mut i = targets(&view);
    let offers = i.offers(Some(&view), None);
    assert_eq!(offers.pages(), 1);
    assert_eq!(offers.choices.len(), 3);
    assert_eq!(offers.choices[0].target, Target::Player(view.seat));
    assert_eq!(offers.choices[1].copies, 100);
    let enemy = Some(PlayerId::new(1));
    assert_eq!(i.offers(Some(&view), enemy).choices[0].copies, 100);
    i.toggle(id(127));
    let edited = i.offers(Some(&view), enemy);
    assert_eq!(edited.choices.len(), 2);
    assert_eq!(edited.choices[0].copies, 99);
    assert_eq!(edited.choices[1].index, 127);
    let answer = i.confirm();
    i.toggle_choice_detail();
    let open = i.offers(Some(&view), enemy);
    assert_eq!(open.pages(), 13);
    assert!(open.choices.iter().map(|o| o.index).eq(101..=200));
    assert_eq!(i.confirm(), answer);
    i.toggle_choice_detail();
    assert_eq!(i.offers(Some(&view), enemy).choices, edited.choices);
}

#[test]
fn attached_marked_or_face_down_objects_do_not_disappear_in_a_pile() {
    let mut view = board();
    view.battlefield[0].attached_to = Some(id(2));
    view.battlefield[2].damage = 1;
    view.battlefield[3].status = baylee_view::ObjectStatus::FACE_DOWN;
    view.battlefield[4].status = baylee_view::ObjectStatus::FACE_DOWN;
    let choices = targets(&view).offers(Some(&view), Some(view.seat)).choices;
    assert_eq!(choices.len(), 7);
    assert!(choices.iter().take(6).all(|row| row.copies == 1));
    assert_eq!(choices[6].copies, 95);
}

#[test]
fn different_defender_restrictions_and_draft_destinations_stay_separate() {
    let view = board();
    let seat = Defender::Player(PlayerId::new(1));
    let walker = Defender::Planeswalker(id(101));
    let mut i = Interaction::new(
        Pending::ChooseAttackers {
            player: view.seat,
            attackers: (1..=100).map(id).collect(),
            defenders: vec![seat, walker],
            required: vec![],
            alone: vec![],
            minimum_required: None,
            limits: vec![AttackLimit {
                creature: id(1),
                defenders: vec![walker],
            }],
        },
        view.seat,
    );
    i.toggle(id(2));
    i.toggle(id(101));
    i.toggle(id(3));
    let rows = i.offers(Some(&view), None).choices;
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[3].copies, 97);
    assert_eq!(rows[0].index, 4);
}

#[test]
fn block_aim_and_legal_pairs_stay_distinct_even_with_a_hundred_attackers() {
    let view = board();
    let mut i = Interaction::new(
        Pending::ChooseBlockers {
            player: view.seat,
            attacker: PlayerId::new(1),
            blockers: (1..=100)
                .map(|n| BlockOption {
                    blocker: id(n),
                    attackers: (101..=if n == 1 { 199 } else { 200 }).map(id).collect(),
                })
                .collect(),
            capacity: vec![],
            obeying: vec![],
            demands: vec![],
            bounds: vec![],
        },
        view.seat,
    );
    let rows = i.offers(Some(&view), None);
    assert_eq!(rows.incoming.len(), 3); // focus, 98 equivalent, one with fewer blockers
    assert_eq!(rows.incoming[1].copies, 98);
    assert_eq!(rows.choices.len(), 2);
    assert_eq!(rows.choices[1].copies, 99);
    i.toggle(id(200));
    let rows = i.offers(Some(&view), None);
    assert_eq!(rows.choices.len(), 1);
    assert_eq!(rows.choices[0].copies, 99);
    assert_eq!(rows.choices[0].index, 101);
    i.toggle_choice_detail();
    let rows = i.offers(Some(&view), None);
    assert_eq!(rows.incoming.len(), 100);
    assert_eq!(rows.choices.len(), 99);
    assert_eq!(i.declared(), 0);
}
