//! Coverage of the externally observed option. A menu can have a contrast
//! between two alternatives even when neither is the observed option.
use super::{Flags, Result, Support, ensure};
use anyhow::Context as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Class {
    NoMenu,
    MenuOnly,
    OnlyNo,
    OnlyYes,
    Both,
}

pub(super) fn classify(flags: &Flags, evidence: &[[bool; 2]], index: usize) -> Result<Class> {
    let pair = flags.iter().flatten().any(|modes| modes[0]);
    for sign in 0..2 {
        ensure!(
            evidence.iter().any(|row| row[sign]) == pair,
            "inconsistent contrast evidence"
        );
    }
    Ok(
        match *evidence.get(index).context("missing option evidence")? {
            [false, false] if !pair => Class::NoMenu,
            [false, false] => Class::MenuOnly,
            [true, false] => Class::OnlyNo,
            [false, true] => Class::OnlyYes,
            [true, true] => Class::Both,
        },
    )
}

#[derive(Default)]
pub(super) struct Counts {
    classes: [Support; 5],
    union: Support,
}

impl Counts {
    pub(super) fn record(&mut self, family: u64, cases: &[Class]) {
        let mut slots = [0; 5];
        for &case in cases {
            slots[case as usize] += 1;
        }
        self.union
            .record(family, slots[Class::OnlyNo as usize..].iter().sum());
        for (support, n) in self.classes.iter_mut().zip(slots) {
            support.record(family, n);
        }
    }

    pub(super) fn print(&self, format: &str, ready: &Support, pair: &Support) -> Result<()> {
        let counts = self.classes.each_ref().map(Support::counts);
        let slots = counts.map(|((n, _, _), _)| n);
        ensure!(slots.iter().sum::<usize>() == ready.counts().0.0);
        ensure!(slots[1..].iter().sum::<usize>() == pair.counts().0.0);
        ensure!(slots[2..].iter().sum::<usize>() == self.union.counts().0.0);
        for (label, values) in [
            "no_menu",
            "menu_only",
            "only_no",
            "only_yes",
            "both",
            "union",
        ]
        .into_iter()
        .zip(counts.into_iter().chain([self.union.counts()]))
        {
            println!("observed {format} {label} {values:?}");
        }
        Ok(())
    }
}

#[test]
fn unknown_third_option_does_not_inherit_the_menu_contrast() -> Result<()> {
    let mut flags = [[[false; 2]; 2]; 3];
    assert_eq!(classify(&flags, &[[false; 2]; 3], 2)?, Class::NoMenu);
    flags[0][0][0] = true;
    let rows = [[true, false], [false, true], [false, false]];
    assert_eq!(classify(&flags, &rows, 0)?, Class::OnlyNo);
    assert_eq!(classify(&flags, &rows, 1)?, Class::OnlyYes);
    assert_eq!(classify(&flags, &rows, 2)?, Class::MenuOnly);
    assert!(classify(&flags, &rows, 3).is_err());
    assert!(classify(&flags, &[[false; 2]; 3], 0).is_err());
    Ok(())
}

#[test]
fn opposite_witnesses_count_once_per_observed_slot() -> Result<()> {
    let mut flags = [[[false; 2]; 2]; 3];
    flags[0][0][0] = true;
    flags[1][1][0] = true;
    let both = classify(&flags, &[[true, true], [true, true]], 0)?;
    assert_eq!(both, Class::Both);
    let mut counts = Counts::default();
    counts.record(7, &[both, Class::OnlyYes, Class::OnlyNo, Class::MenuOnly]);
    counts.record(7, &[both]);
    counts.record(8, &[Class::OnlyNo, Class::NoMenu]);
    counts.record(9, &[Class::MenuOnly]);
    assert_eq!(counts.classes[Class::Both as usize].counts().0, (2, 2, 1));
    assert_eq!(counts.union.counts(), ((5, 3, 2), (1, 1, 1)));
    Ok(())
}
