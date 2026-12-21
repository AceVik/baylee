use super::{Action, Creature, Face, Pending, Plane, Table};

fn on(plane: Plane) -> Table {
    (0..100)
        .map(Table::new)
        .find(|t| t.plane() == plane)
        .unwrap()
}

#[test]
fn krosa_updates_both_rows_and_its_mana_is_optional() {
    let mut t = on(Plane::Krosa);
    assert_eq!(t.stats(Creature::Wolf), Some((5, 5)));
    assert_eq!(t.stats(Creature::Giant), Some((9, 9)));
    assert!(t.act(Action::TryChaos));
    assert!(t.act(Action::Decline));
    assert_eq!(t.mana(), 6);
    assert!(t.act(Action::TryChaos));
    assert!(t.act(Action::Resolve));
    assert_eq!(t.mana(), 11);
    assert!(t.act(Action::NextTurn));
    assert_eq!(t.mana(), 6);
}

#[test]
fn hippodrome_targets_any_creature_but_only_destroys_nonpositive_power() {
    let mut t = on(Plane::Hippodrome);
    for (who, choice, survives) in [
        (Creature::Wolf, Action::Decline, true),
        (Creature::Wurm, Action::Resolve, true),
        (Creature::Beast, Action::Resolve, false),
    ] {
        assert!(t.act(Action::TryChaos));
        assert!(!t.act(Action::Resolve));
        assert!(t.act(Action::Choose(who)));
        assert!(t.act(choice));
        assert_eq!(t.stats(who).is_some(), survives);
    }
    assert!(t.act(Action::TryChaos));
    assert!(!t.act(Action::Choose(Creature::Beast)));
    assert_eq!(t.stats(Creature::Wolf), Some((-2, 3)));
}

#[test]
fn panopticon_opening_is_not_arrival_and_each_draw_belongs_to_the_active_seat() {
    let mut t = on(Plane::Panopticon);
    assert_eq!(t.pending(), None);
    assert_eq!(t.hands(), [7, 7]);
    assert!(t.act(Action::TryChaos));
    assert!(t.act(Action::Resolve));
    assert!(t.act(Action::NextTurn));
    assert_eq!(t.hands(), [8, 8]);
    assert_eq!(t.pending(), Some(Pending::Draw));
    assert!(t.act(Action::Resolve));
    for _ in 0..3 {
        assert!(t.act(Action::TryWalk));
        assert!(t.act(Action::Resolve));
    }
    assert_eq!(t.plane(), Plane::Panopticon);
    assert_eq!(t.pending(), Some(Pending::Draw));
    assert!(t.act(Action::Resolve));
    assert_eq!(t.hands(), [8, 10]);
}

#[test]
fn travel_rotates_on_resolution_and_locks_out_rolls_and_passing() {
    let mut t = Table::new(0);
    let first = t.plane();
    let mut seen = Vec::new();
    for _ in Plane::SAMPLE {
        let from = t.plane();
        assert!(!seen.contains(&from));
        seen.push(from);
        assert!(t.act(Action::TryWalk));
        assert_eq!(t.plane(), from);
        assert!(!t.act(Action::Roll));
        assert!(!t.act(Action::NextTurn));
        assert!(t.act(Action::Resolve));
        if t.pending().is_some() {
            assert!(t.act(Action::Resolve));
        }
    }
    assert_eq!(t.plane(), first);
    assert_eq!(t.cost(), 0);
}

#[test]
fn same_seed_same_rolls_and_failed_actions_never_burn_mana_or_randomness() {
    let mut seen = [false; 3];
    for seed in 0..64 {
        let mut t = Table::new(seed);
        let mut control = Table::new(seed);
        assert_eq!(t.plane(), control.plane());
        for (i, mana) in [6, 5, 3, 0].into_iter().enumerate() {
            assert_eq!(usize::from(t.cost()), i);
            assert!(!t.act(Action::Decline));
            assert!(t.act(Action::Roll));
            assert!(control.act(Action::Roll));
            assert_eq!(t.last(), control.last());
            assert_eq!(t.mana(), mana);
            let face = t.last().unwrap();
            seen[face as usize] = true;
            match face {
                Face::Blank => assert_eq!(t.pending(), None),
                Face::Walk => assert_eq!(t.pending(), Some(Pending::Walk)),
                Face::Chaos => assert!(t.pending().is_some()),
            }
            for table in [&mut t, &mut control] {
                while let Some(p) = table.pending() {
                    assert!(table.act(match p {
                        Pending::Target => Action::Choose(Creature::Giant),
                        Pending::Mana | Pending::Destroy(_) => Action::Decline,
                        _ => Action::Resolve,
                    }));
                }
            }
        }
        assert!(!t.act(Action::Roll));
        assert_eq!(t.cost(), 4);
        assert!(t.act(Action::NextTurn));
        assert_eq!(t.cost(), 0);
        assert_eq!(t.last(), None);
        assert!(control.act(Action::NextTurn));
        for table in [&mut t, &mut control] {
            if table.pending().is_some() {
                assert!(table.act(Action::Resolve));
            }
            assert!(table.act(Action::Roll));
        }
        assert_eq!(t.last(), control.last());
    }
    assert_eq!(seen, [true; 3]);
}
