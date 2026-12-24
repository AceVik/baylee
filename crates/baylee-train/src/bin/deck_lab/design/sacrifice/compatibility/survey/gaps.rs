//! Report where the reader lacks evidence, without adding any labels.
//! Sources have no known type, so only check whether both remaining
//! filters are readable. The creature probe does not predict the token.
use super::super::{TypeSet, front, observes, spends};
use super::{BTreeMap, BTreeSet, CardIndex, Links, Result, ensure, shapes};

#[derive(Default)]
struct Missing {
    triples: usize,
    names: BTreeSet<CardIndex>,
    families: BTreeSet<u64>,
    readable_partners: BTreeSet<u64>,
}

impl Missing {
    fn add(&mut self, family: u64, card: CardIndex, partners: bool) {
        self.triples += 1;
        self.families.insert(family);
        self.names.insert(card);
        if partners {
            self.readable_partners.insert(family);
        }
    }
}

type Groups = BTreeMap<&'static str, Missing>;

#[derive(Default)]
pub(super) struct Inventory {
    sources: Groups,
    payments: Groups,
}

impl Inventory {
    pub(super) fn record(
        &mut self,
        family: u64,
        [source, outlet, observer]: [CardIndex; 3],
        result: Option<Links>,
    ) {
        match result {
            None => {
                let payment = front(outlet).and_then(|a| spends(a, TypeSet::CREATURE));
                let death = front(observer).and_then(|a| observes(a, TypeSet::CREATURE));
                self.sources
                    .entry(shapes::producer(source))
                    .or_default()
                    .add(family, source, payment.is_some() && death.is_some());
            }
            Some(Links {
                payment: None,
                death,
                ..
            }) => {
                self.payments
                    .entry(shapes::outlet(outlet))
                    .or_default()
                    .add(family, outlet, death.is_some());
            }
            Some(_) => (),
        }
    }

    pub(super) fn check(
        &self,
        format: &str,
        unknown_sources: usize,
        unknown_payments: usize,
    ) -> Result<()> {
        for (role, data, expected) in [
            ("source", &self.sources, unknown_sources),
            ("payment", &self.payments, unknown_payments),
        ] {
            ensure!(data.values().map(|v| v.triples).sum::<usize>() == expected);
            for (key, stats) in data {
                ensure!(stats.readable_partners.is_subset(&stats.families));
                if format == "all" {
                    println!(
                        "gap {role} {key} triples={} names={} families={} both_readable_families={}",
                        stats.triples,
                        stats.names.len(),
                        stats.families.len(),
                        stats.readable_partners.len()
                    );
                }
            }
        }
        Ok(())
    }
}

#[test]
fn gaps_track_families_and_keep_unreadable_sources_out_of_payment_totals() -> Result<()> {
    use super::links;
    use baylee_core::generated::index::{
        ATOG, BLOOD_ARTIST, CALL_OF_THE_HERD, JOEL_RESOLUTE_SURVIVOR, PITILESS_PLUNDERER,
        VISCERA_SEER,
    };
    let mut data = Inventory::default();
    for (family, outlet, death) in [
        (1, VISCERA_SEER, BLOOD_ARTIST),
        (1, ATOG, BLOOD_ARTIST),
        (2, VISCERA_SEER, JOEL_RESOLUTE_SURVIVOR),
    ] {
        let ids = [PITILESS_PLUNDERER, outlet, death];
        data.record(family, ids, links(ids));
    }
    let partial = [CALL_OF_THE_HERD, PITILESS_PLUNDERER, BLOOD_ARTIST];
    data.record(3, partial, links(partial));
    data.check("fixture", 3, 1)?;
    let missing = &data.sources[shapes::producer(PITILESS_PLUNDERER)];
    assert_eq!(missing.names.len(), 1);
    assert_eq!(missing.families.len(), 2);
    assert_eq!(missing.readable_partners, BTreeSet::from([1]));
    assert!(data.check("fixture", 3, 2).is_err());
    Ok(())
}
