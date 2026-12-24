use super::*;
use baylee_core::generated::index::{
    FIREBALL, GITAXIAN_PROBE, ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, PLAINS,
    SWORDS_TO_PLOWSHARES, WASTES,
};

#[test]
fn hidden_land_distribution_cannot_affect_any_rule() -> Result<()> {
    let mut deck = Counts::from([
        (LIGHTNING_BOLT, 1),
        (SWORDS_TO_PLOWSHARES, 1),
        (WASTES, 53),
        (PLAINS, 5),
    ]);
    let mut groups = BTreeMap::new();
    let view = |full: &Counts| {
        let (rest, places) = strip_basics(full)?;
        proposals(&rest, places, "constructed", &[])
    };
    let first = view(&deck)?;
    record(&mut groups, 7, &deck, "constructed", &[])?;
    deck.remove(&PLAINS);
    deck.insert(ISLAND, 2);
    deck.insert(MOUNTAIN, 3);
    assert_eq!(view(&deck)?, first);
    record(&mut groups, 7, &deck, "constructed", &[])?;
    deck.insert(WASTES, 52);
    deck.insert(GITAXIAN_PROBE, 1);
    record(&mut groups, 8, &deck, "constructed", &[])?;
    for g in groups.values() {
        g.check()?;
        assert_eq!(g.choices.totals(), (15, 3, 2));
        assert_eq!(g.even.reached.totals(), (15, 3, 2));
        assert_eq!(g.even.by_pairs[&12].totals(), (10, 2, 1));
        assert_eq!(g.even.by_pairs[&4].totals(), (5, 1, 1));
        assert_eq!(
            g.even.totals,
            Changes {
                gains: 18,
                observed: 2,
                matched: 16,
                distinct_controls: 14,
                pairs: 28,
                ..Changes::default()
            }
        );
        assert_eq!(g.pips.by_pairs[&0].totals(), (15, 3, 2));
    }
    Ok(())
}

#[test]
fn different_lists_in_one_family_are_not_a_joint_hit() -> Result<()> {
    let hit = || Changes {
        gains: 1,
        matched: 1,
        distinct_controls: 1,
        pairs: 1,
        ..Changes::default()
    };
    let miss = Changes::default;
    let mut g = Summary::default();
    for (even, frozen) in [(hit(), miss()), (miss(), hit())] {
        g.add(
            5,
            5,
            &Proposals::Choice {
                even,
                pips: miss(),
                frozen,
            },
        )?;
    }
    g.check()?;
    assert_eq!(g.either.totals(), (10, 2, 1));
    assert_eq!(g.both.totals(), (0, 0, 0));
    for _ in 0..2 {
        g.add(
            6,
            6,
            &Proposals::Choice {
                even: hit(),
                pips: miss(),
                frozen: hit(),
            },
        )?;
    }
    g.check()?;
    assert_eq!(g.both.totals(), (12, 2, 1));
    assert_eq!(g.either.totals(), (22, 4, 2));
    assert_eq!(g.frozen.reached.totals(), (17, 3, 2));
    assert_eq!(g.even.reached.totals(), (17, 3, 2));
    Ok(())
}

#[test]
fn keep_ineligible_and_forced_out_of_every_histogram() -> Result<()> {
    let mut groups = BTreeMap::new();
    let red = Counts::from([(LIGHTNING_BOLT, 1), (MOUNTAIN, 98)]);
    record(&mut groups, 1, &red, "commander", &[KRENKO_MOB_BOSS])?;
    record(&mut groups, 2, &red, "starter_limited", &[])?;
    record(
        &mut groups,
        3,
        &Counts::from([(WASTES, 60)]),
        "constructed",
        &[],
    )?;
    assert_eq!(groups["commander"].forced.totals(), (98, 1, 1));
    assert_eq!(groups["starter_limited"].unsupported.totals(), (98, 1, 1));
    assert_eq!(groups["constructed"].empty.totals(), (0, 1, 1));
    assert_eq!(groups["all"].all.totals(), (196, 3, 3));
    for g in groups.values() {
        g.check()?;
        assert!(
            g.even.by_pairs.is_empty()
                && g.pips.by_pairs.is_empty()
                && g.frozen.by_pairs.is_empty()
        );
    }
    let unplanned = Counts::from([(FIREBALL, 1), (MOUNTAIN, 59)]);
    assert!(record(&mut groups, 4, &unplanned, "constructed", &[]).is_err());
    assert!(record(&mut groups, 4, &red, "all", &[]).is_err());
    assert_eq!(groups["all"].all.totals(), (196, 3, 3));
    Ok(())
}
