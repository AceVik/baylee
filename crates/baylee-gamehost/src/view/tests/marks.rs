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
    // Goaded lies in the state and not on the object (CR 701.15b).
    let state = engine.dev_state_mut(me).expect("dev commands");
    baylee_engine::combat::goad::goad_creature(state, bears, PlayerId::new(1));
    carried = carried.with(PermanentMark::Goaded);
    assert_eq!(told(&engine, bears), carried);
    let every = PermanentMark::ALL.into_iter();
    let of_permanents = every.filter(|mark| *mark != PermanentMark::Returning);
    assert_eq!(
        carried,
        of_permanents.collect(),
        "every mark of a permanent"
    );

    let state = engine.dev_state_mut(me).expect("dev commands");
    let object = state.object_mut(bears).expect("in play");
    object.status.insert(Status::PHASED_OUT);
    assert_eq!(told(&engine, bears), PermanentMarks::NONE, "phased out");
}

/// A permanent that says a creature is goaded makes it so, for as long as it
/// says it.
#[test]
fn a_permanent_that_goads_marks_the_creature_it_is_attached_to() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let entry = |name| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect("a card of that name"),
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = vec![entry("Bloodthirsty Blade")];
    preset.seats[1].starting_battlefield = vec![entry("Grizzly Bears")];
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    settle(&mut engine, None);
    let of = |engine: &Engine<Registry>, seat| {
        let state = engine.state();
        let all = state.zones.list(ZoneLocation::Battlefield);
        let mut own = all.iter().copied().filter(|&id| {
            state
                .object(id)
                .is_some_and(|object| object.controller == seat)
        });
        own.next().expect("one permanent each")
    };
    let (blade, bears) = (of(&engine, me), of(&engine, them));
    assert_eq!(told(&engine, bears), PermanentMarks::NONE);
    let state = engine.dev_state_mut(me).expect("dev commands");
    state.attach(blade, bears);
    assert_eq!(
        told(&engine, bears),
        PermanentMarks::NONE.with(PermanentMark::Goaded)
    );
}
