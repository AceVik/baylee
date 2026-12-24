use super::*;
use baylee_core::generated::index::{
    COUNTERSPELL, FOREST, ISLAND, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, NIV_MIZZET_PARUN,
    WASTES,
};

fn choice(places: u32, n: u32) -> Row {
    Row {
        places,
        result: Observation::Choice {
            places,
            options: 5,
            matching: 2,
            even: n,
            pips: 0,
            frozen: n,
        },
    }
}

#[test]
fn separate_equal_family_shares_from_pooled_slots() -> Result<()> {
    let mut g = Summary::default();
    g.validate((0, 0, 0))?;
    assert_eq!(g.methods[0].family_mean()?, None);
    g.add(8, &choice(4, 2))?;
    g.add(8, &choice(12, 0))?;
    g.add(9, &choice(2, 2))?;
    g.add(
        9,
        &Row {
            places: 0,
            result: Observation::Excluded(Package::NoSlots),
        },
    )?;
    g.validate((18, 4, 2))?;
    assert_eq!(g.methods[2].affected.totals(), (4, 2, 2));
    assert_eq!(g.methods[2].family_mean()?, Some(0.625));
    assert_eq!(g.methods[1].family_mean()?, Some(0.0));
    assert_eq!(g.classes[8].totals(), (18, 3, 2));
    assert_eq!(g.classes[1].totals(), (0, 1, 1));
    assert_eq!(g.menus[&(5, 2)], 3);
    assert!(g.validate((17, 4, 2)).is_err());
    g.classes[8].places += 1;
    assert!(g.validate((18, 4, 2)).is_err());
    Ok(())
}

#[test]
fn observed_packages_ignore_removed_colors_and_exclude_disallowed_options() -> Result<()> {
    let base = Counts::from([(COUNTERSPELL, 1), (LIGHTNING_BOLT, 1), (WASTES, 92)]);
    let mut a = base.clone();
    a.insert(ISLAND, 5);
    let mut b = base;
    b.extend([(MOUNTAIN, 3), (ISLAND, 2)]);
    let leaders = [NIV_MIZZET_PARUN];
    let row = strip(&a, "commander", &leaders)?;
    assert_eq!(row, strip(&b, "commander", &leaders)?);
    let mut g = Summary::default();
    g.add(42, &row)?;
    let red = Counts::from([(MOUNTAIN, 98), (WASTES, 1)]);
    g.add(42, &strip(&red, "commander", &[KRENKO_MOB_BOSS])?)?;
    g.add(
        43,
        &strip(&Counts::from([(FOREST, 40)]), "starter_limited", &[])?,
    )?;
    g.validate((143, 3, 2))?;
    assert_eq!(g.forced.totals(), (98, 1, 1));
    assert_eq!(g.classes[0].totals(), (40, 1, 1));
    assert_eq!(g.menus, BTreeMap::from([((2, 2), 1)]));
    for method in g.methods {
        assert_eq!(method.affected.totals(), (0, 0, 0));
    }
    Ok(())
}

#[test]
fn reject_bad_counts_and_inconsistent_observations() -> Result<()> {
    for n in [0, 250, u32::MAX] {
        assert!(
            strip(
                &Counts::from([(FOREST, n), (ISLAND, 1)]),
                "constructed",
                &[]
            )
            .is_err()
        );
    }
    let mut g = Summary::default();
    assert!(g.add(0, &choice(1, 2)).is_err());
    assert!(g.add(0, &choice(0, 0)).is_err());
    let mut row = choice(10, 1);
    row.places = 9;
    assert!(g.add(0, &row).is_err());
    g.validate((0, 0, 0))
}
