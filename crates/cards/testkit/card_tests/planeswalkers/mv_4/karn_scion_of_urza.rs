//! Karn, Scion of Urza: one card now, one card later, and Constructs that
//! count artifacts.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("060209fa-4b7d-4e08-bf8b-8759bba5641b")
}
use baylee_cards_dsl::counters;

fn summon(e: &mut Engine<RegistryLookup>) -> ObjectId {
    kit::float(e, P0, &[(ManaColor::White, 4)]);
    kit::cast_at(e, P0, card(), &[], &[]);
    kit::obj(e, P0, card())
}

fn silver(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state().object(id).unwrap().counters.get(counters::SILVER)
}

/// "+1: Reveal the top two cards of your library. An opponent chooses one of
/// them. Put that card into your hand and exile the other with a silver counter
/// on it", and "−1" fetches the exiled one a turn later.
#[test]
fn the_opponent_gives_one_card_and_the_other_waits_in_exile() {
    let (bears, shock) = (index::GRIZZLY_BEARS, index::SHOCK);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bears, shock], &[]);
    let karn = summon(&mut e);
    let bears = kit::put_on_top(&mut e, P0, bears);
    let shock = kit::put_on_top(&mut e, P0, shock);
    activate(&mut e, P0, card(), 0);
    let (chooser, mut offer) = kit::card_choice(&mut e);
    offer.sort_unstable();
    let mut both = vec![bears, shock];
    both.sort_unstable();
    assert_eq!((chooser, offer), (P1, both));
    kit::choose(&mut e, &[shock]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, shock), Zone::Hand);
    assert_eq!(
        (kit::zone_of(&e, bears), silver(&e, bears)),
        (Zone::Exile, 1)
    );

    kit::next_main(&mut e, P0);
    activate(&mut e, P0, card(), 1);
    kit::resolve_with(&mut e, &[bears]);
    assert_eq!(
        (kit::zone_of(&e, bears), silver(&e, bears)),
        (Zone::Hand, 0)
    );
    assert_eq!(
        e.state()
            .object(karn)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty),
        5
    );
}

/// "−2": a Construct that counts every artifact its controller has, itself too,
/// and none of the opponent's.
#[test]
fn a_construct_counts_your_artifacts() {
    let ring = sol_ring();
    let mut e = kit::game_now(SEED, &[ring], &[ring, ring], &[card()], &[]);
    let ring = kit::obj(&e, P0, ring);
    summon(&mut e);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (2, 2));
    kill(&mut e, ring);
    assert_eq!(pt(&e, tokens[0]), (1, 1));
}
