//! Test-only identity check for a registered spell in the pilot's own hand.
//! It certifies neither priority nor payment, and has no access to a deal,
//! hidden zones, the opposing registration or game outcomes.
use super::{
    BTreeMap, BTreeSet, CardIndex, EntityZone4, Plan, PlayerView, pack_object_id, visible,
};
use baylee_cards::decks::LoadedDeck;
use baylee_core::{
    card_metadata::DeckChoices,
    ids::{ObjectId, PlayerId},
};
use baylee_train::card_revision::card;

struct Registration<'a> {
    seat: PlayerId,
    plan: &'a Plan,
    copies: BTreeMap<CardIndex, usize>,
}

impl<'a> Registration<'a> {
    /// The plan compares the registered card multiset. Restrict this
    /// first probe to ordinary main decks with no per-copy choices.
    fn bind(seat: PlayerId, plan: &'a Plan, deck: &LoadedDeck) -> Option<Self> {
        if !plan.matches_registration(deck) || deck.main.is_empty() || !deck.commanders.is_empty() {
            return None;
        }
        let mut copies = BTreeMap::new();
        for entry in &deck.main {
            if entry.choices != DeckChoices::default() {
                return None;
            }
            *copies.entry(entry.index).or_default() += 1;
        }
        Some(Self { seat, plan, copies })
    }

    fn spell(&self, view: &PlayerView, id: ObjectId) -> Option<CardIndex> {
        if view.seat != self.seat
            || view.decision_player.is_some_and(|seat| seat != self.seat)
            || !view.controlled_hands.is_empty()
        {
            return None;
        }
        let mut seats = view.seats.iter().filter(|s| s.player == self.seat);
        if usize::try_from(seats.next()?.hand_count).ok()? != view.hand.len()
            || seats.next().is_some()
        {
            return None;
        }
        let mut slots = BTreeSet::new();
        for obj in view
            .hand
            .iter()
            .map(|o| o.id)
            .chain(view.battlefield.iter().map(|o| o.id))
        {
            if obj == ObjectId::NO_SOURCE
                || obj.queued_trigger_place().is_some()
                || obj.is_face_down_in_pile()
                || !slots.insert(obj.slot())
            {
                return None;
            }
        }
        let objects = visible(view);
        let mut used = BTreeMap::<_, usize>::new();
        let mut selected = None;
        for obj in &view.hand {
            let index = obj.card.index;
            let count = used.entry(index).or_default();
            *count += 1;
            if *count > *self.copies.get(&index)?
                || obj.commander
                || obj.card.face != 0
                || objects.get(&pack_object_id(obj.id))
                    != Some(&Some((EntityZone4::Hand, index, 0)))
            {
                return None;
            }
            if obj.id == id {
                let def = card(index)?;
                let [face] = def.faces else { return None };
                if !def.is_fully_read()
                    || obj.types != face.types
                    || obj.mana_value != face.mana_cost.cmc()
                {
                    return None;
                }
                self.plan.features(index)?;
                selected = Some(index);
            }
        }
        selected
    }
}

#[test]
fn own_registration_and_generation_must_match_the_visible_spell() {
    use super::super::tests::bear_preset;
    use baylee_cards::ranked::registration;
    use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS};
    use baylee_gamehost::Session;
    let (plan, preset) = bear_preset();
    let seat = PlayerId::new(0);
    let load = |n| {
        registration(
            "standard",
            &[format!("{n} Forest"), format!("{} Grizzly Bears", 60 - n)],
            &[],
            &[],
        )
        .unwrap()
        .deck
    };
    assert!(Registration::bind(seat, &plan, &load(23)).is_none());
    let bound = Registration::bind(seat, &plan, &load(24)).unwrap();
    // Only the synthetic initial view. No decisions or games are played.
    let view = Session::new(&preset).unwrap().observe_view(seat);
    let slot = view
        .hand
        .iter()
        .position(|o| o.card.index == GRIZZLY_BEARS)
        .unwrap();
    let id = view.hand[slot].id;
    assert_eq!(bound.spell(&view, id), Some(GRIZZLY_BEARS));
    assert_eq!(bound.spell(&view, id.bumped()), None);
    for o in &view.hand {
        if o.card.index == FOREST {
            assert_eq!(bound.spell(&view, o.id), None);
        }
    }
    let other = PlayerId::new(1);
    let next = (slot + 1) % view.hand.len();
    for case in 0..10 {
        let mut changed = view.clone();
        match case {
            0 => changed.seat = other,
            1 => changed.decision_player = Some(other),
            2 => changed.hand[next].id = id,
            3 => changed.hand[next].id = id.bumped(),
            4 => changed.hand[slot].card.face = 1,
            5 => changed.hand[slot].mana_value += 1,
            6 => changed.hand[slot].commander = true,
            7 => changed.hand[next].id = ObjectId::NO_SOURCE,
            8 => {
                changed.hand.pop();
            }
            _ => changed.hand[slot].card.index = FOREST,
        }
        assert_eq!(bound.spell(&changed, id), None, "case {case}");
    }
}
