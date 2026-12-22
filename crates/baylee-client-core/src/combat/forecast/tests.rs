use super::*;
use crate::Interaction;
use crate::test_support::{ViewBuilder, token};
use baylee_core::ids::{Defender, PlayerId};
use baylee_engine::choice::{BlockOption, Pending};
use baylee_view::{AttackerView, BlockerView};

fn id(n: u32) -> ObjectId {
    ObjectId::new(n, 0)
}

fn attacked(attacker: PublicObject, blocker: PublicObject) -> PlayerView {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, [blocker])
        .with_battlefield(1, [attacker])
        .build();
    view.combat.attackers.push(AttackerView {
        creature: id(1),
        defending: Defender::Player(view.seat),
        blocked: false,
    });
    view
}

fn draft(view: &PlayerView) -> Interaction {
    Interaction::new(
        Pending::ChooseBlockers {
            player: view.seat,
            attacker: PlayerId::new(1),
            blockers: vec![BlockOption {
                blocker: id(2),
                attackers: vec![id(1)],
            }],
            capacity: vec![],
            obeying: vec![],
            demands: vec![],
            bounds: vec![],
        },
        view.seat,
    )
}

fn read(view: &PlayerView, i: Option<&Interaction>) -> Forecast {
    Forecast::read(view, &Combat::read(view, i)).expect("visible values")
}

#[test]
fn giant_forecast_combines_separate_hits_and_lifelink_only_for_shared_turns() {
    let cat = |id, owner| {
        let mut cat = token(id, owner, "Cat", 2, 2);
        cat.keywords = K::LIFELINK.bits();
        cat
    };
    let mut view = ViewBuilder::new(4)
        .with_battlefield(0, [cat(1, 0)])
        .with_battlefield(1, [cat(2, 1)])
        .build();
    for (attacker, defender) in [(1, 2), (2, 3)] {
        view.combat.attackers.push(AttackerView {
            creature: id(attacker),
            defending: Defender::Player(PlayerId::new(defender)),
            blocked: false,
        });
    }
    let mut cache = ForecastCache::default();
    let question = draft(&view);
    assert_eq!(cache.read(&view, &question).unwrap().balances.len(), 4);
    view.active_partner = Some(PlayerId::new(1));
    let shown = cache.read(&view, &question).unwrap();
    assert_eq!(shown.balances.len(), 2);
    assert_eq!(shown.balances[0].after, 36);
    assert_eq!(shown.balances[1].after, 44);
}

#[test]
fn proposed_attacks_affect_only_the_chosen_destinations() {
    let mut walker = token(3, 1, "Walker", 0, 0);
    walker.loyalty = Some(3);
    let view = ViewBuilder::new(2)
        .with_battlefield(0, [token(1, 0, "Cat", 2, 3), token(2, 0, "Dog", 4, 1)])
        .with_battlefield(1, [walker])
        .build();
    let seat = Defender::Player(PlayerId::new(1));
    let walker = Defender::Planeswalker(id(3));
    let mut i = Interaction::new(
        Pending::ChooseAttackers {
            player: view.seat,
            attackers: vec![id(1), id(2)],
            defenders: vec![seat, walker],
            required: vec![],
            alone: vec![],
            minimum_required: None,
            limits: vec![],
        },
        view.seat,
    );
    assert!(i.declare_attacker(id(1), seat));
    assert!(i.declare_attacker(id(2), walker));
    let shown = read(&view, Some(&i));
    assert_eq!(shown.balances[0].after, 38);
    assert_eq!(shown.balances[1].after, 0);
    assert_eq!(shown.balances[1].damage, 4);
    assert_eq!(i.declared(), 2);
    assert!(view.combat.attackers.is_empty());
}

#[test]
fn life_gain_and_trample_use_both_strikes_and_existing_damage() {
    let mut attacker = token(1, 1, "Cat", 4, 2);
    attacker.keywords = K::DOUBLE_STRIKE.union(K::TRAMPLE).union(K::LIFELINK).bits();
    let mut blocker = token(2, 0, "Dog", 5, 4);
    blocker.damage = 2;
    let view = attacked(attacker, blocker);
    let mut i = draft(&view);
    let open = read(&view, Some(&i));
    assert_eq!(open.balances[0].after, 32);
    i.toggle(id(2));
    let result = read(&view, Some(&i));
    assert_eq!(result.balances[0].after, 34);
    assert_eq!(result.balances[1].gain, 8);
    assert_eq!(result.balances[1].after, 48);
    assert_eq!(result.deaths, vec![id(2)]);
    assert!(i.undo_last_edit());
    assert_eq!(read(&view, Some(&i)), open);
}

#[test]
fn first_strike_can_save_a_blocker_while_simultaneous_damage_cannot() {
    let mut blocker = token(2, 0, "Dog", 1, 1);
    blocker.keywords = K::DEATHTOUCH.union(K::FIRST_STRIKE).bits();
    let mut view = attacked(token(1, 1, "Cat", 5, 6), blocker);
    let mut i = draft(&view);
    i.toggle(id(2));
    assert_eq!(read(&view, Some(&i)).deaths, vec![id(1)]);
    view.battlefield[0].keywords = K::DEATHTOUCH.bits();
    assert_eq!(read(&view, Some(&i)).deaths, vec![id(1), id(2)]);
    view.battlefield[1].keywords = K::INDESTRUCTIBLE.bits();
    assert_eq!(read(&view, Some(&i)).deaths, vec![id(2)]);
}

#[test]
fn infect_can_remove_indestructible_and_changes_poison_instead_of_life() {
    let mut blocker = token(2, 0, "Dog", 1, 2);
    blocker.keywords = K::INDESTRUCTIBLE.bits();
    let mut attacker = token(1, 1, "Cat", 4, 4);
    attacker.keywords = K::INFECT.union(K::TRAMPLE).bits();
    let view = attacked(attacker, blocker);
    let mut i = draft(&view);
    i.toggle(id(2));
    let result = read(&view, Some(&i));
    assert_eq!(result.balances[0].after, 40);
    assert_eq!(result.balances[0].poison, 2);
    assert_eq!(result.deaths, vec![id(2)]);
}

#[test]
fn one_blocker_cannot_deal_its_full_power_twice() {
    let mut view = attacked(token(1, 1, "Cat", 1, 2), token(2, 0, "Dog", 3, 3));
    view.battlefield.push(token(3, 1, "Cat", 1, 2));
    view.combat.attackers.push(AttackerView {
        creature: id(3),
        defending: Defender::Player(view.seat),
        blocked: true,
    });
    for attacker in [id(1), id(3)] {
        view.combat.blockers.push(BlockerView {
            blocker: id(2),
            attacker,
        });
    }
    let result = read(&view, None);
    assert!(result.split);
    assert_eq!(result.balances[0].damage, 0);
    assert_eq!(result.deaths, vec![id(1)]);
}

#[test]
fn a_missing_blocker_is_not_an_open_lane_or_a_license_to_guess() {
    let mut view = attacked(token(1, 1, "Cat", 5, 5), token(2, 0, "Dog", 1, 1));
    view.combat.attackers[0].blocked = true;
    assert_eq!(read(&view, None).balances[0].damage, 0);
    view.combat.blockers.push(BlockerView {
        blocker: id(99),
        attacker: id(1),
    });
    assert!(Forecast::read(&view, &Combat::read(&view, None)).is_none());
}

#[test]
fn repeated_frames_reuse_the_result_but_a_revised_board_or_draft_does_not() {
    let mut view = attacked(token(1, 1, "Cat", 5, 5), token(2, 0, "Dog", 1, 1));
    let mut i = draft(&view);
    let mut cache = ForecastCache::default();
    let original = cache.read(&view, &i).expect("forecast").balances.as_ptr();
    assert_eq!(
        original,
        cache.read(&view, &i).expect("forecast").balances.as_ptr()
    );
    view.battlefield[1].power = Some(6);
    assert_eq!(
        cache.read(&view, &i).expect("forecast").balances[0].after,
        34
    );
    view.seats[0].life = 20;
    assert_eq!(
        cache.read(&view, &i).expect("forecast").balances[0].after,
        14
    );
    i.toggle(id(2));
    assert_eq!(cache.read(&view, &i).expect("forecast").deaths, [id(2)]);
    view.battlefield[0].keywords = K::INDESTRUCTIBLE.bits();
    assert!(cache.read(&view, &i).expect("forecast").deaths.is_empty());
}
