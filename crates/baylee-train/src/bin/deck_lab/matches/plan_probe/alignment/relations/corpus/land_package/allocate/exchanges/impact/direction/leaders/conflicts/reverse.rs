//! Generate each direction independently. Even and Pips provide
//! opposite ends of this one-land exchange on exactly the same rest.
use super::super::{Counts, Result, Rule, assess, contrast};
use super::*;
use baylee_core::generated::index::{
    COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, ISLAND, KARN_SILVER_GOLEM as KARN,
    KEDISS_EMBERCLAW_FAMILIAR as KEDISS, LIGHTNING_BOLT as BOLT, MOUNTAIN, NIV_MIZZET_PARUN as NIV,
    ORNITHOPTER, THOUGHT_KNOT_SEER as SEER, WASTES,
};

fn reversed(first: &Zone, second: &Zone) {
    assert_eq!(first.gains, second.losses);
    assert_eq!(first.losses, second.gains);
    assert_eq!(first.incomplete, second.incomplete);
    assert_eq!(first.within_card(), second.within_card());
    assert_eq!(first.between_cards(), second.between_cards());
}

fn check(command: &[CardIndex], wastes: u32) -> Result<Conflicts> {
    let rest = Counts::from([
        (COUNTERSPELL, 1),
        (BOLT, 1),
        (KARN, 1),
        (SEER, 1),
        (ORNITHOPTER, 1),
        (WASTES, wastes),
    ]);
    let even = assess(&rest, 6, "commander", command, Rule::Even)?.unwrap();
    let pips = assess(&rest, 6, "commander", command, Rule::Pips)?.unwrap();
    assert_eq!(even.fill, [0, 3, 0, 3, 0]);
    assert_eq!(pips.fill, [0, 4, 0, 2, 0]);
    let forward = contrast(&rest, 6, command, Rule::Even, MOUNTAIN, ISLAND)?;
    let back = contrast(&rest, 6, command, Rule::Pips, ISLAND, MOUNTAIN)?;
    for (row, fill) in [(&forward, even.fill), (&back, pips.fill)] {
        assert_eq!(row.main.len(), 6);
        assert_eq!(row.command.len(), command.len());
        let copies: u32 = row.main.keys().map(|id| rest[id]).sum();
        assert_eq!(
            copies + fill.iter().sum::<u32>() + u32::try_from(row.command.len())?,
            100
        );
    }
    let a = conflicts(&forward);
    let b = conflicts(&back);
    assert_eq!(a.main.gains, BTreeSet::from([COUNTERSPELL]));
    assert_eq!(a.main.losses, BTreeSet::from([BOLT]));
    assert_eq!(
        a.main.incomplete,
        BTreeMap::from([
            (KARN, Gap::StaticOnly),
            (ORNITHOPTER, Gap::ZeroValue),
            (WASTES, Gap::Outside),
        ])
    );
    reversed(&a.main, &b.main);
    reversed(&a.command, &b.command);
    assert_eq!(a.main_gain_command_loss, b.command_gain_main_loss);
    assert_eq!(a.command_gain_main_loss, b.main_gain_command_loss);
    Ok(a)
}

#[test]
fn static_only_loss_becomes_a_gain_on_the_return_exchange() -> Result<()> {
    let c = check(&[NIV], 88)?;
    assert_eq!(
        c.command.incomplete,
        BTreeMap::from([(NIV, Gap::StaticOnly)])
    );
    assert_eq!(c.command.losses, BTreeSet::from([NIV]));
    assert!(c.main_gain_command_loss && !c.command_gain_main_loss);
    Ok(())
}

#[test]
fn shuffling_the_partners_does_not_reverse_the_exchange() -> Result<()> {
    let c = check(&[ESIOR, KEDISS], 87)?;
    assert_eq!(c, check(&[KEDISS, ESIOR], 87)?);
    assert_eq!(c.command.gains, BTreeSet::from([ESIOR]));
    assert_eq!(c.command.losses, BTreeSet::from([KEDISS]));
    assert!(c.command.incomplete.is_empty());
    assert!(c.command.between_cards() && !c.command.within_card());
    assert!(c.main_gain_command_loss && c.command_gain_main_loss);
    Ok(())
}
