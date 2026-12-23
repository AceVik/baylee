//! The marks a permanent carries lie open on the table: the same from every
//! chair and from none, and hidden with the permanent while it is phased out.
use super::*;
use baylee_engine::object::{Rider, Status};
use baylee_view::{PermanentMark, PermanentMarks, PublicObject};

/// What both seats and a spectator are told of `id`, which must be the same.
fn told(engine: &Engine<Registry>, id: ObjectId) -> PermanentMarks {
    let marks = |objects: &[PublicObject]| {
        objects
            .iter()
            .find(|object| object.id == id)
            .expect("on the battlefield")
            .marks
    };
    let mine = marks(&seen_by(engine, PlayerId::new(0)).battlefield);
    let none = SeatSet::new();
    let watched = spectator_view(engine.state(), 0, None, none, none, &[], &[]);
    assert_eq!(mine, marks(&seen_by(engine, PlayerId::new(1)).battlefield));
    assert_eq!(mine, marks(&watched.battlefield));
    mine
}

#[test]
fn every_mark_is_told_alike_to_every_seat_and_a_spectator() {
    let me = PlayerId::new(0);
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = vec![DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name("Grizzly Bears").expect("a card of that name"),
        print: PrintRef::new(0),
    }];
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    settle(&mut engine, None);
    let bears = engine.state().zones.list(ZoneLocation::Battlefield)[0];
    assert_eq!(told(&engine, bears), PermanentMarks::NONE);

    let mut carried = PermanentMarks::NONE;
    for (rider, mark) in [
        (Rider::Monstrous, PermanentMark::Monstrous),
        (Rider::Renowned, PermanentMark::Renowned),
        (Rider::Saddled, PermanentMark::Saddled),
        (Rider::Solved, PermanentMark::Solved),
        (Rider::Harnessed, PermanentMark::Harnessed),
    ] {
        let state = engine.dev_state_mut(me).expect("dev commands");
        let object = state.object_mut(bears).expect("in play");
        object.riders.push(rider);
        carried = carried.with(mark);
        assert_eq!(told(&engine, bears), carried, "{mark:?}");
    }
    let state = engine.dev_state_mut(me).expect("dev commands");
    let object = state.object_mut(bears).expect("in play");
    object.status.insert(Status::PHASED_OUT);
    assert_eq!(told(&engine, bears), PermanentMarks::NONE, "phased out");
}
