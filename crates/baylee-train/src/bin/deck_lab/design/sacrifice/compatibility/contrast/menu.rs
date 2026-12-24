//! One presence flag per role, mana channel and contrast level. Repeated
//! copies and additional supporting pairs do not give a slot more weight.
use super::super::survey::candidates;
use super::{CardIndex, Slot, compare_into};
use anyhow::{Result, ensure};
use std::collections::BTreeSet;

type MenuContrasts = ([[[bool; 2]; 2]; 3], Vec<[bool; 2]>);

/// Role order is source, outlet, observer. Each role distinguishes free
/// and fixed mana. Within each, report a known pair and a full menu.
/// The vector records each option's participation on the no and yes
/// sides, in input order. Neither side is set for a masked option.
pub(crate) fn sacrifice_contrasts(
    rest: &[CardIndex],
    options: &[CardIndex],
) -> Result<MenuContrasts> {
    let names = BTreeSet::from_iter(rest.iter().copied());
    let distinct = BTreeSet::from_iter(options.iter().copied());
    ensure!(
        options.len() >= 2 && distinct.len() == options.len(),
        "invalid option menu"
    );
    ensure!(names.is_disjoint(&distinct), "occupied option");
    let [sources, outlets, observers] = candidates(&names)?;
    let mut flags = [[[false; 2]; 2]; 3];
    let mut directions = vec![[false; 2]; options.len()];
    for (role, (slot, first, second)) in flags.iter_mut().zip([
        (Slot::Source, &outlets, &observers),
        (Slot::Outlet, &sources, &observers),
        (Slot::Observer, &sources, &outlets),
    ]) {
        for &a in first {
            for &b in second {
                if a == b {
                    continue;
                }
                let comparison = compare_into(slot, [a, b], options, &mut directions);
                for (channel, hits) in role.iter_mut().zip(comparison) {
                    channel[0] |= hits.pair;
                    channel[1] |= hits.full;
                }
            }
        }
    }
    Ok((flags, directions))
}

#[test]
fn menu_contrasts_are_unweighted_and_require_disjoint_names() -> Result<()> {
    use baylee_core::generated::index::{
        ATOG, BLOOD_ARTIST, CALL_OF_THE_HERD, GOBLIN_INSTIGATOR, JOEL_RESOLUTE_SURVIVOR,
        MIDNIGHT_REAPER, SAILOR_OF_MEANS, VAMPIRIC_RITES, VISCERA_SEER,
    };
    let menu = [GOBLIN_INSTIGATOR, SAILOR_OF_MEANS];
    let rest = [BLOOD_ARTIST, VISCERA_SEER, VAMPIRIC_RITES];
    let mut expected = [[[false; 2]; 2]; 3];
    expected[0] = [[true; 2]; 2];
    let yes = [false, true];
    let no = [true, false];
    assert_eq!(
        sacrifice_contrasts(&rest, &menu)?,
        (expected, vec![yes, no])
    );
    assert_eq!(
        sacrifice_contrasts(
            &[VISCERA_SEER, BLOOD_ARTIST, VAMPIRIC_RITES, BLOOD_ARTIST],
            &[menu[1], menu[0]]
        )?,
        (expected, vec![no, yes])
    );
    let (outlets, sides) =
        sacrifice_contrasts(&[CALL_OF_THE_HERD, BLOOD_ARTIST], &[VISCERA_SEER, ATOG])?;
    assert_eq!(sides, [yes, no]);
    assert_eq!(outlets[1], [[true, true], [false, false]]);
    let (observers, sides) = sacrifice_contrasts(
        &[CALL_OF_THE_HERD, VISCERA_SEER],
        &[BLOOD_ARTIST, MIDNIGHT_REAPER, JOEL_RESOLUTE_SURVIVOR],
    )?;
    assert_eq!(observers[2], [[true, false], [false, false]]);
    assert_eq!(sides, [yes, no, [false; 2]]);
    let (_, no_opposite) = sacrifice_contrasts(
        &[CALL_OF_THE_HERD, VISCERA_SEER],
        &[JOEL_RESOLUTE_SURVIVOR, BLOOD_ARTIST],
    )?;
    assert_eq!(no_opposite, [[false; 2]; 2]);
    // A yes for paid and a no for free do not form a comparison.
    let (_, split) =
        sacrifice_contrasts(&[CALL_OF_THE_HERD, BLOOD_ARTIST], &[ATOG, VAMPIRIC_RITES])?;
    assert_eq!(split, [[false; 2]; 2]);
    assert!(sacrifice_contrasts(&rest, &[menu[0], menu[0]]).is_err());
    assert!(sacrifice_contrasts(&rest, &[menu[0]]).is_err());
    assert!(sacrifice_contrasts(&rest, &[menu[0], rest[1]]).is_err());
    Ok(())
}
