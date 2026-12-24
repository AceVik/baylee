//! Internal reconstruction split of the pinned training inventory only.
//! Split unique families globally, before inspecting cards or formats.
use super::{BTreeMap, BTreeSet, Result, ensure};
use anyhow::Context as _;
use baylee_train_ops::files::hex;
use sha2::{Digest, Sha256};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum Side {
    Learn,
    Diagnose,
}

fn family_key(id: u64) -> ([u8; 32], u64) {
    let mut sha = Sha256::new();
    sha.update(b"baylee-deck-reconstruction-v1");
    sha.update(id.to_le_bytes());
    (sha.finalize().into(), id)
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Split(BTreeMap<u64, Side>);

impl Split {
    fn new(ids: impl IntoIterator<Item = u64>) -> Result<Self> {
        let unique: BTreeSet<_> = ids.into_iter().collect();
        ensure!(unique.len() >= 2, "need families on both sides");
        let mut keys: Vec<_> = unique.into_iter().map(family_key).collect();
        keys.sort_unstable();
        let assignment = keys.into_iter().enumerate().map(|(index, (_, id))| {
            let side = if index % 5 == 0 {
                Side::Diagnose
            } else {
                Side::Learn
            };
            (id, side)
        });
        Ok(Self(assignment.collect()))
    }

    pub(super) fn side(&self, family: u64) -> Result<Side> {
        self.0.get(&family).copied().context("unassigned family")
    }

    // Numeric ID order, fixed-width little endian ID and one side byte.
    fn digest(&self) -> String {
        let mut sha = Sha256::new();
        sha.update(b"baylee-deck-reconstruction-partition-v1");
        for (&id, &side) in &self.0 {
            sha.update(id.to_le_bytes());
            sha.update([u8::from(side == Side::Diagnose)]);
        }
        hex(&sha.finalize())
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    lists: usize,
    families: BTreeSet<u64>,
}

fn counts<'a>(
    split: &Split,
    rows: impl IntoIterator<Item = (u64, &'a str)>,
) -> Result<BTreeMap<&'a str, [Counts; 2]>> {
    let mut formats = BTreeMap::<_, [Counts; 2]>::new();
    for (id, format) in rows {
        ensure!(!format.is_empty() && format != "all");
        let index = usize::from(split.side(id)? == Side::Diagnose);
        for key in ["all", format] {
            let group = &mut formats.entry(key).or_default()[index];
            group.lists += 1;
            group.families.insert(id);
        }
    }
    let [learn, diagnose] = formats.get("all").context("empty inventory")?;
    ensure!(learn.families.is_disjoint(&diagnose.families));
    ensure!(
        learn.families.len() + diagnose.families.len() == split.0.len(),
        "missing family"
    );
    Ok(formats)
}

#[test]
fn partition_sorts_key_bytes_and_ignores_order_and_repeated_ids() -> Result<()> {
    let id = u64::from_le_bytes(*b"12345678");
    let expected: [u8; 32] = Sha256::digest(b"baylee-deck-reconstruction-v112345678").into();
    assert_eq!(family_key(id), (expected, id));
    let ids = [8, 177, 42, 0, u64::MAX, 1, 371, 7, id, 1000, 781];
    let split = Split::new(ids)?;
    let reordered = Split::new(ids.into_iter().rev().chain([0, 8, 8, 7]))?;
    assert_eq!(split, reordered);
    assert_eq!(split.digest(), reordered.digest());
    let mut ordered = ids;
    ordered.sort_by_key(|&id| family_key(id));
    for (i, id) in ordered.into_iter().enumerate() {
        assert_eq!(split.side(id)? == Side::Diagnose, matches!(i, 0 | 5 | 10));
    }
    assert!(Split::new([]).is_err());
    assert!(Split::new([2, 2]).is_err());
    Ok(())
}

#[test]
fn partition_keeps_families_together_across_formats_and_refuses_missing_ids() -> Result<()> {
    let split = Split::new([1, 2, 3])?;
    let rows = [
        (1, "commander"),
        (2, "commander"),
        (1, "constructed"),
        (3, "constructed"),
    ];
    let groups = counts(&split, rows)?;
    let side = usize::from(split.side(1)? == Side::Diagnose);
    for group in groups.values() {
        assert!(group[side].families.contains(&1));
        assert!(!group[1 - side].families.contains(&1));
    }
    assert_eq!(
        groups["all"][side].lists,
        groups["all"][side].families.len() + 1
    );
    assert_eq!(groups, counts(&split, rows.into_iter().rev())?);
    assert!(counts(&split, rows[..3].iter().copied()).is_err());
    assert!(counts(&split, rows.into_iter().chain([(4, "constructed")])).is_err());
    Ok(())
}

type Registration = (super::TrainingMain, super::Zones);

/// This assignment is meaningful only for the exact v4 inventory:
/// family IDs can be reassigned by a later corpus import.
pub(super) struct Partition {
    pub(super) learn: Vec<Registration>,
    pub(super) diagnose: Vec<Registration>,
}

pub(super) fn pinned() -> Result<Partition> {
    let rows = crate::synergy::zones::available()?;
    let split = Split::new(rows.iter().map(|(deck, _)| deck.family))?;
    ensure!(
        split.digest() == "b35fbc9733f2b7dd4aee5d6e6bd1898080f7ab38342a41d0181c122b01b87fdd",
        "unexpected family assignment"
    );
    let mut groups = Partition {
        learn: Vec::new(),
        diagnose: Vec::new(),
    };
    for row in rows {
        match split.side(row.0.family)? {
            Side::Learn => groups.learn.push(row),
            Side::Diagnose => groups.diagnose.push(row),
        }
    }
    ensure!(groups.learn.len() == 762 && groups.diagnose.len() == 190);
    Ok(groups)
}

#[test]
#[ignore = "read only eligible registrations from the pinned training inventory"]
fn training_reconstruction_partition() -> Result<()> {
    let data = pinned()?;
    let rows = data.learn.iter().chain(&data.diagnose);
    let split = Split::new(rows.clone().map(|(deck, _)| deck.family))?;
    for (side, group) in [(Side::Learn, &data.learn), (Side::Diagnose, &data.diagnose)] {
        for (deck, _) in group {
            ensure!(split.side(deck.family)? == side);
        }
    }
    let groups = counts(&split, rows.map(|(d, _)| (d.family, d.format.as_str())))?;
    let [learn, diagnose] = &groups["all"];
    ensure!(learn.lists + diagnose.lists == 952);
    ensure!(learn.families.len() == 760 && diagnose.families.len() == 190);
    println!("assignment={}", split.digest());
    for (format, [learn, diagnose]) in groups {
        println!(
            "{format} lists={}+{} families={}+{} (learn+diagnose)",
            learn.lists,
            diagnose.lists,
            learn.families.len(),
            diagnose.families.len()
        );
    }
    Ok(())
}
