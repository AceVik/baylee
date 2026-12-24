//! Remove one ordinary basic. Candidate generation receives only the
//! residual, format shape and leaders. No original counts or deck hashes.
use super::{BASICS, BTreeMap, CardIndex, Main, Result, ensure};
use baylee_cards::formats::{self, Shape};

mod frozen;
// Keep checkout paths short on Windows while preserving the original test names.
#[path = "../../../../../../../../land_package/mod.rs"]
mod package;
mod projection;
mod survey;

type Counts = BTreeMap<CardIndex, u32>;

fn remove_one(full: &Counts, answer: CardIndex) -> Result<Counts> {
    ensure!(BASICS.contains(&answer));
    let mut rest = full.clone();
    let n = rest
        .get_mut(&answer)
        .ok_or_else(|| anyhow::anyhow!("absent basic"))?;
    ensure!(*n > 0);
    *n -= 1;
    if *n == 0 {
        rest.remove(&answer);
    }
    Ok(rest)
}

#[derive(Debug, PartialEq, Eq)]
struct Slot {
    features: Main,
    menu: Vec<CardIndex>,
}

fn expand(rest: &Counts) -> Result<Vec<CardIndex>> {
    let mut cards = Vec::new();
    for (&id, &n) in rest {
        cards.extend(std::iter::repeat_n(id, usize::try_from(n)?));
    }
    Ok(cards)
}

/// Shape only. In particular this does not establish current banlist or
/// set legality. Limited has no supported shape here.
fn build(rest: &Counts, shape: Shape, leaders: &[CardIndex]) -> Result<Slot> {
    let features = Main::read(rest)?;
    let mut cards = expand(rest)?;
    let mut menu = Vec::new();
    for land in BASICS {
        cards.push(land);
        if formats::check(shape, &cards, leaders).is_empty() {
            menu.push(land);
        }
        cards.pop();
    }
    Ok(Slot { features, menu })
}

#[test]
fn different_hidden_lands_give_identical_features_and_choices() -> Result<()> {
    use super::{FOREST, ISLAND, PLAINS};
    assert_eq!(baylee_cards::decks::basic_lands(), BASICS.map(Some));
    let mono = Counts::from([(FOREST, 60)]);
    let mixed = Counts::from([(FOREST, 59), (ISLAND, 1)]);
    let a = remove_one(&mono, FOREST)?;
    let b = remove_one(&mixed, ISLAND)?;
    assert_eq!(a, b);
    assert_eq!(a, Counts::from([(FOREST, 59)]));
    let slot = build(&a, Shape::Constructed, &[])?;
    assert_eq!(slot, build(&b, Shape::Constructed, &[])?);
    assert_eq!(slot.menu, BASICS);
    assert!(remove_one(&mono, PLAINS).is_err());
    assert!(remove_one(&Counts::from([(ISLAND, 0)]), ISLAND).is_err());
    Ok(())
}

#[test]
fn commander_options_respect_leader_identity_and_size() -> Result<()> {
    use super::{ISLAND, MOUNTAIN};
    use baylee_core::generated::index::KRENKO_MOB_BOSS;
    let leaders = [KRENKO_MOB_BOSS];
    let rest = Counts::from([(MOUNTAIN, 98)]);
    assert_eq!(build(&rest, Shape::Commander, &leaders)?.menu, [MOUNTAIN]);
    assert!(
        build(&Counts::from([(MOUNTAIN, 97)]), Shape::Commander, &leaders)?
            .menu
            .is_empty()
    );
    assert!(
        build(&Counts::from([(ISLAND, 98)]), Shape::Commander, &leaders)?
            .menu
            .is_empty()
    );
    assert!(remove_one(&Counts::from([(KRENKO_MOB_BOSS, 1)]), KRENKO_MOB_BOSS).is_err());
    Ok(())
}
