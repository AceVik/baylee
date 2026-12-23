//! Separate board availability from the presence of legal, aligned casts.
use super::{EncodedState4, Link, PlayerView, lord, pack_object_id, partner_abilities, visible};
use std::collections::{BTreeMap, BTreeSet};

/// One private map per priority question. Keys identify physical permanents,
/// including their generation. Values are candidate indices, never card names.
type Opportunities = BTreeMap<u64, BTreeSet<usize>>;

#[derive(Default, serde::Serialize)]
pub(super) struct Sources {
    menus_with_source: u64,
    source_copies: u64,
    menus_with_cast: u64,
    menus_with_alternatives: u64,
}

impl Sources {
    pub(super) fn observe(
        &mut self,
        view: &PlayerView,
        state: &EncodedState4,
        links: &[Link],
    ) -> Opportunities {
        let identities = visible(view);
        let mut sources = Opportunities::new();
        for obj in &view.battlefield {
            let id = pack_object_id(obj.id);
            // Count even a source truncated from the encoder. Only uniquely
            // identified, owned and controlled permanents enter this map.
            if matches!(identities.get(&id), Some(Some(_)))
                && partner_abilities(obj).and_then(lord::lord_type).is_some()
            {
                sources.insert(id, BTreeSet::new());
            }
        }
        for link in links {
            if link.subtype_bonus.is_none() {
                continue;
            }
            // A blank partner can be a known miss without being a source.
            // A grouped row links the same candidate to each physical copy.
            for id in &state.entity_group_members[link.partner] {
                if let Some(casts) = sources.get_mut(id) {
                    casts.insert(link.candidate);
                }
            }
        }
        self.note(&sources);
        sources
    }

    fn note(&mut self, sources: &Opportunities) {
        let choices = sources.values().map(BTreeSet::len).max().unwrap_or(0);
        self.menus_with_source += u64::from(!sources.is_empty());
        self.source_copies += sources.len() as u64;
        self.menus_with_cast += u64::from(choices > 0);
        self.menus_with_alternatives += u64::from(choices > 1);
    }
}

#[test]
fn alternatives_share_a_physical_source_and_copies_do_not_multiply_menus() {
    let mut totals = Sources::default();
    totals.note(&Opportunities::new());
    totals.note(&BTreeMap::from([(1, BTreeSet::new())]));
    totals.note(&BTreeMap::from([
        (1, BTreeSet::from([0])),
        (2, BTreeSet::from([1])),
    ]));
    totals.note(&BTreeMap::from([
        (1, BTreeSet::from([0, 1])),
        (2, BTreeSet::from([0, 1])),
    ]));
    assert_eq!(totals.menus_with_source, 3);
    assert_eq!(totals.source_copies, 5);
    assert_eq!(totals.menus_with_cast, 2);
    assert_eq!(totals.menus_with_alternatives, 1);
}
