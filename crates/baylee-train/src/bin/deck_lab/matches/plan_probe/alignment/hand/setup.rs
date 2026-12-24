//! Before dealing, check just the requested seat against its own ordered
//! registration. Only copy counts and print references survive setup.
use super::{BTreeMap, DeckChoices, LoadedDeck, Plan, PlayerId, Registration};
use baylee_cards::{decks::reference_print, print_rules::reference};
use baylee_core::{
    ids::PrintRef,
    preset::{GamePreset, SeatCapabilities},
};

impl<'a> Registration<'a> {
    pub(super) fn bind(
        seat: PlayerId,
        plan: &'a Plan,
        deck: &LoadedDeck,
        preset: &GamePreset,
    ) -> Option<Self> {
        let own = preset.seats.get(usize::from(seat.get()))?;
        if !plan.matches_registration(deck)
            || deck.main.is_empty()
            || !deck.commanders.is_empty()
            || own.capabilities != SeatCapabilities::default()
            || own.deck.len() != deck.main.len()
            || !own.sideboard.is_empty()
            || !own.commanders.is_empty()
            || own.starting_hand.is_some()
            || !own.starting_battlefield.is_empty()
            || !own.emblems.is_empty()
        {
            return None;
        }
        let mut copies = BTreeMap::new();
        for (entry, registered) in own.deck.iter().zip(&deck.main) {
            if entry.card != registered.index
                || entry.choices != registered.choices
                || entry.choices != DeckChoices::default()
                || entry.print == PrintRef::UNKNOWN
                || registered.print != reference_print(entry.card)
                || preset.prints.get(usize::from(entry.print.get()))? != &registered.print
            {
                return None;
            }
            let facts = preset
                .rules
                .prints
                .get(usize::from(entry.rule_print?.get()))?;
            let expected = reference(entry.card)?;
            if facts.card != entry.card
                || facts.is_un != expected.is_un
                || facts.watermarks.len() != expected.watermarks.len()
            {
                return None;
            }
            for (watermark, tag) in facts.watermarks.iter().zip(expected.watermarks) {
                let actual = match watermark {
                    Some(id) => Some(preset.rules.watermarks.get(usize::from(id.get()))?.as_str()),
                    None => None,
                };
                if actual != *tag {
                    return None;
                }
            }
            *copies.entry((entry.card, entry.print)).or_default() += 1;
        }
        Some(Self { seat, plan, copies })
    }
}

#[test]
fn mirrored_registration_never_accepts_another_seats_view() {
    use super::super::super::tests::bear_preset;
    use baylee_cards::ranked::registration;
    use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS};
    use baylee_gamehost::Session;
    let (plan, preset) = bear_preset();
    let deck = registration(
        "standard",
        &["24 Forest".into(), "36 Grizzly Bears".into()],
        &[],
        &[],
    )
    .unwrap()
    .deck;
    let [a, b] = [0, 1].map(PlayerId::new);
    let bind = |seat, p: &GamePreset| Registration::bind(seat, &plan, &deck, p);
    let first = bind(a, &preset).unwrap();
    let second = bind(b, &preset).unwrap();
    assert!(bind(PlayerId::new(2), &preset).is_none());
    let initial = Session::new(&preset).unwrap();
    for (seat, mine, other) in [(a, &first, &second), (b, &second, &first)] {
        let mut view = initial.observe_view(seat);
        let obj = view
            .hand
            .iter()
            .find(|obj| obj.card.index == GRIZZLY_BEARS)
            .unwrap();
        let id = obj.id;
        assert_eq!(mine.spell(&view, id), Some(GRIZZLY_BEARS));
        assert_eq!(other.spell(&view, id), None);
        view.hand
            .iter_mut()
            .find(|o| o.id == id)
            .unwrap()
            .card
            .print = PrintRef::UNKNOWN;
        assert_eq!(mine.spell(&view, id), None);
    }
    for case in 0..7 {
        let mut changed = preset.clone();
        let spec = &mut changed.seats[0];
        let entry = spec
            .deck
            .iter_mut()
            .find(|entry| entry.card == GRIZZLY_BEARS)
            .unwrap();
        match case {
            0 => entry.card = FOREST,
            1 => entry.print = PrintRef::UNKNOWN,
            2 => entry.rule_print = None,
            3 => spec.capabilities.see_hidden = true,
            4 => spec.starting_hand = Some(vec![*entry]),
            5 => spec.commanders.push(*entry),
            _ => spec.sideboard.push(*entry),
        }
        assert!(bind(a, &changed).is_none());
        assert!(bind(b, &changed).is_some());
    }
}
