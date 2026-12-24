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
    preset.house_rules.rules_revision = baylee_core::preset::RULES_REVISION;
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
/// says it. `COMPAT(rules_revision 7)`: the view of a game below it tells
/// neither that nor a return from exile, as it never did, so what is counted
/// over the view of an old record stays what it was.
#[test]
fn a_permanent_that_goads_marks_the_creature_it_is_attached_to() {
    for revision in [0, 6, baylee_core::preset::RULES_REVISION] {
        goaded_by_a_blade_at(revision);
    }
}

fn goaded_by_a_blade_at(revision: u16) {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let entry = |name| DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect("a card of that name"),
        print: PrintRef::new(0),
    };
    let mut preset = mixed_print_preset();
    preset.house_rules.rules_revision = revision;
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
    let told_from_7 = if revision >= 7 {
        PermanentMarks::NONE.with(PermanentMark::Goaded)
    } else {
        PermanentMarks::NONE
    };
    assert_eq!(told(&engine, bears), told_from_7, "{revision}");
}

/// A card in exile that a delayed ability will return (CR 603.7) is told so
/// from rules revision 7, alike to its owner, to the other seat and to a
/// spectator, and of a card that lies face down and that nobody may look at as
/// well: that it returns is said by the ability that exiled it, and the mark
/// names no card. `COMPAT(rules_revision 7)`: the view of a game below it
/// tells nothing.
#[test]
fn a_card_that_returns_from_exile_is_marked_from_revision_seven() {
    use baylee_engine::event::Cause;
    use baylee_engine::state::{DelayedAction, DelayedTrigger, DelayedWhen};
    use baylee_engine::zone::ZonePosition;
    let (owner, other) = (PlayerId::new(0), PlayerId::new(1));
    for (revision, face_down) in [(6, false), (6, true), (7, false), (7, true)] {
        let mut state = GameState::from_preset(&mixed_print_preset(), &Registry).unwrap();
        state.rules_revision = revision;
        let card = *state
            .zones
            .list(ZoneLocation::Library(owner))
            .last()
            .unwrap();
        let exile = ZoneLocation::Exile(owner);
        state
            .move_object(card, exile, ZonePosition::Top, Cause::Effect)
            .unwrap();
        if face_down {
            let blank = state.bare_base(baylee_core::ids::NameRef::new(0));
            let object = state.object_mut(card).unwrap();
            object.original_base = Some(std::sync::Arc::clone(&object.base));
            object.base = blank;
            object.cache.clear();
            object.status.insert(Status::FACE_DOWN);
            object.riders.push(Rider::ExileVisibility {
                seen: SeatSet::new(),
                follow_source: false,
            });
        }
        state.refresh_characteristics();
        let marks = |exiled: &[Vec<PublicObject>]| {
            let object = exiled.iter().flatten().find(|object| object.id == card);
            object.expect("in exile").marks
        };
        let told = |state: &GameState| {
            let none = SeatSet::new();
            let watched = spectator_view(state, 0, None, none, none, &[], &[]);
            let seen = |seat| player_view(state, seat, 0, None, &SeatContext::default(), &[]);
            let mine = marks(&seen(owner).exile);
            assert_eq!(mine, marks(&seen(other).exile), "{revision}, {face_down}");
            assert_eq!(mine, marks(&watched.exile), "{revision}, {face_down}");
            mine
        };
        assert_eq!(told(&state), PermanentMarks::NONE, "nothing returns it");

        let version = state.object(card).unwrap().version;
        state.delayed.push(DelayedTrigger {
            controller: other,
            when: DelayedWhen::NextEndStep,
            action: DelayedAction::ReturnToBattlefield { card, version },
        });
        assert!(state.comes_back_from_exile(card));
        let returning = if revision >= 7 {
            PermanentMarks::NONE.with(PermanentMark::Returning)
        } else {
            PermanentMarks::NONE
        };
        assert_eq!(told(&state), returning, "{revision}, {face_down}");
        if face_down {
            let shown = player_view(&state, other, 0, None, &SeatContext::default(), &[]);
            let object = shown.exile.iter().flatten().find(|o| o.id == card);
            assert!(object.is_some_and(|o| o.card.is_none() && o.rules.is_none()));
        }
    }
}
