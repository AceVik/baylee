//! A ward trigger on the stack, as the view names it (owner's QA 06.12.2026,
//! #17).
//!
//! Ward goes on the stack as a synthetic ability of the warded permanent,
//! whose handle names no entry of its card's list. Sheltered by Ghosts gives
//! the creature it enchants "ward {2}", and the client drew the creature's
//! own Oracle (Optimistic Scavenger's Eerie trigger) under the row. The
//! sentence is printed on the Aura, so the view names the Aura's face and the
//! Aura's sentence; a permanent that prints ward itself names its own
//! keyword line.

use super::*;

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name} is in the pool")),
        print: PrintRef::new(0),
    }
}

/// A two-seat table at the current rules revision: seat 0 with `hand` and
/// `field`, seat 1 with two Mountains and a Lightning Strike.
fn table(hand: &[&str], field: &[&str]) -> Engine<Registry> {
    table_at(baylee_core::preset::RULES_REVISION, hand, field)
}

/// [`table`] at rules revision `revision`.
fn table_at(revision: u16, hand: &[&str], field: &[&str]) -> Engine<Registry> {
    let mut preset = mixed_print_preset();
    preset.house_rules.rules_revision = revision;
    for seat in &mut preset.seats {
        seat.starting_hand = Some(Vec::new());
        seat.starting_battlefield.clear();
    }
    preset.seats[0].starting_hand = Some(hand.iter().map(|name| entry(name)).collect());
    preset.seats[0].starting_battlefield = field.iter().map(|name| entry(name)).collect();
    preset.seats[1].starting_hand = Some(vec![entry("Lightning Strike")]);
    preset.seats[1].starting_battlefield = vec![entry("Mountain"), entry("Mountain")];
    Engine::new(&preset, Registry).expect("game starts")
}

/// Seat 0's permanents named `name`, in `view`.
fn mine(view: &baylee_view::PlayerView, name: &str) -> Vec<ObjectId> {
    view.battlefield_of(PlayerId::new(0))
        .filter(|o| o.name == name)
        .map(|o| o.id)
        .collect()
}

/// Seat 0 passes in its main phase and seat 1 casts Lightning Strike at
/// `target`: the ward trigger goes on the stack above it.
fn strike_at(engine: &mut Engine<Registry>, target: ObjectId) {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    engine
        .apply(me, PlayerAction::PassPriority)
        .expect("seat 0 passes with an empty stack");
    let view = seen_by(engine, them);
    let mountains: Vec<ObjectId> = view
        .battlefield_of(them)
        .filter(|o| o.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let strike = view
        .hand
        .iter()
        .find(|c| c.name == "Lightning Strike")
        .expect("Lightning Strike is in hand")
        .id;
    for source in mountains {
        engine
            .apply(them, PlayerAction::ActivateManaAbility { source })
            .expect("a Mountain taps for red");
    }
    engine
        .apply(them, PlayerAction::CastSpell { card: strike })
        .expect("Lightning Strike's mana is floating");
    engine
        .apply(
            them,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: Vec::new(),
            },
        )
        .expect("the permanent is a legal target");
}

/// What the stack entry of `source`'s ability names, as `seat` sees it.
fn ability_of(
    engine: &Engine<Registry>,
    seat: PlayerId,
    source: ObjectId,
) -> (
    Option<baylee_core::ids::AbilityRef>,
    Option<baylee_view::StackText>,
    Option<RulesFace>,
) {
    let view = seen_by(engine, seat);
    view.stack
        .iter()
        .find_map(|o| match o.stack_item {
            Some(baylee_view::StackItem::Ability {
                source: from,
                ability,
                text,
                rules,
                ..
            }) if from == source => Some((ability, text, rules)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("seat {seat:?} sees the ward trigger: {:?}", view.stack))
}

/// The ward trigger names the card that prints it: the Aura's face and the
/// Aura's own sentence, "Enchanted creature gets +1/+0 and has lifelink and
/// ward {2}.", the third of its three, to both seats. Its handle stays the
/// Scavenger's synthetic one, which is what a standing answer is filed
/// under.
#[test]
fn a_granted_ward_trigger_names_the_auras_sentence_and_not_the_creatures() {
    let me = PlayerId::new(0);
    let (engine, scavenger) = sheltered_scavenger_struck(baylee_core::preset::RULES_REVISION);

    let sheltered = baylee_cards::decks::by_name("Sheltered by Ghosts").unwrap();
    let optimistic = baylee_cards::decks::by_name("Optimistic Scavenger").unwrap();
    for seat in [me, PlayerId::new(1)] {
        let (ability, text, rules) = ability_of(&engine, seat, scavenger);
        assert_eq!(
            ability,
            Some(baylee_core::ids::AbilityRef::new(
                optimistic,
                baylee_core::ids::AbilityRef::SYNTHETIC
            )),
            "the handle is the Scavenger's synthetic one"
        );
        assert_eq!(
            rules,
            Some(RulesFace {
                card: sheltered,
                face: 0
            }),
            "seat {seat:?}: the sentence is printed on the Aura"
        );
        let text = text.expect("the Aura's ward sentence is named");
        assert_eq!((text.face, text.of), (0, 3));
        assert_eq!(
            baylee_cards::oracle::sentence(sheltered, 0, text.line),
            Some("Enchanted creature gets +1/+0 and has lifelink and ward {2}."),
        );
    }
}

/// Below rules revision 1 a ward trigger is drawn as every build before
/// drew it, granted or printed: the trained AI hashes each observation over
/// the whole view, so a game of revision 0 (training, evaluation, Tower, the
/// Daily and Weekly packages, every record played before the revision) must
/// be seen byte for byte as when it was recorded (owner, 08.12.2026).
#[test]
fn below_revision_one_a_ward_trigger_is_drawn_as_before() {
    let (engine, scavenger) = sheltered_scavenger_struck(0);
    let optimistic = baylee_cards::decks::by_name("Optimistic Scavenger").unwrap();
    for seat in [PlayerId::new(0), PlayerId::new(1)] {
        assert_eq!(
            ability_of(&engine, seat, scavenger),
            (
                Some(baylee_core::ids::AbilityRef::new(
                    optimistic,
                    baylee_core::ids::AbilityRef::SYNTHETIC
                )),
                None,
                None
            ),
            "seat {seat:?}: the granted ward names neither the Aura nor a sentence"
        );
    }

    let mut engine = table_at(0, &[], &["Roaming Throne"]);
    let view = settle(&mut engine, None);
    let throne = mine(&view, "Roaming Throne")[0];
    strike_at(&mut engine, throne);
    let card = baylee_cards::decks::by_name("Roaming Throne").unwrap();
    for seat in [PlayerId::new(0), PlayerId::new(1)] {
        assert_eq!(
            ability_of(&engine, seat, throne),
            (
                Some(baylee_core::ids::AbilityRef::new(
                    card,
                    baylee_core::ids::AbilityRef::SYNTHETIC
                )),
                None,
                None
            ),
            "seat {seat:?}: the printed ward names no line"
        );
    }
}

/// Seat 0's Optimistic Scavenger enchanted by Sheltered by Ghosts, at rules
/// revision `revision`, with seat 1's Lightning Strike aimed at it: its ward
/// trigger is on the stack.
fn sheltered_scavenger_struck(revision: u16) -> (Engine<Registry>, ObjectId) {
    let me = PlayerId::new(0);
    let mut engine = table_at(
        revision,
        &["Sheltered by Ghosts"],
        &["Optimistic Scavenger", "Plains", "Plains"],
    );
    let view = settle(&mut engine, None);
    let scavenger = mine(&view, "Optimistic Scavenger")[0];
    let aura = view
        .hand
        .iter()
        .find(|c| c.name == "Sheltered by Ghosts")
        .expect("the Aura is in hand")
        .id;
    for source in mine(&view, "Plains") {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source })
            .expect("a Plains taps for white");
    }
    engine
        .apply(me, PlayerAction::CastSpell { card: aura })
        .expect("the Aura's mana is floating");
    // The Aura's target, then its Eerie counter: both the Scavenger.
    settle(&mut engine, Some(scavenger));
    assert!(
        engine
            .state()
            .arena
            .iter()
            .any(|(_, a)| a.attached_to == Some(scavenger)),
        "the Aura enchants the Scavenger"
    );
    strike_at(&mut engine, scavenger);
    (engine, scavenger)
}

/// A permanent that prints ward names its own keyword line, "Ward {2}", and
/// not its whole card: Roaming Throne prints three more sentences.
#[test]
fn a_printed_ward_trigger_names_its_own_keyword_line() {
    let mut engine = table(&[], &["Roaming Throne"]);
    let view = settle(&mut engine, None);
    let throne = mine(&view, "Roaming Throne")[0];
    strike_at(&mut engine, throne);

    let card = baylee_cards::decks::by_name("Roaming Throne").unwrap();
    for seat in [PlayerId::new(0), PlayerId::new(1)] {
        let (ability, text, rules) = ability_of(&engine, seat, throne);
        assert_eq!(
            ability,
            Some(baylee_core::ids::AbilityRef::new(
                card,
                baylee_core::ids::AbilityRef::SYNTHETIC
            )),
        );
        assert_eq!(rules, Some(RulesFace { card, face: 0 }));
        let text = text.expect("the keyword line is named");
        assert_eq!((text.face, text.of), (0, 4));
        assert_eq!(
            baylee_cards::oracle::sentence(card, 0, text.line),
            Some("Ward {2}"),
        );
    }
}

/// A granted trigger names its grantor only where the seat may know it.
/// One granted by a card in a library (no seat is shown it) names no card
/// at all, not even its holder's, so a client draws no sentence rather than
/// the holder's own text; one granted by a permanent names that
/// permanent's face, and no sentence where the face grants no ward.
#[test]
fn a_granted_trigger_names_its_grantor_only_where_the_seat_may_know_it() {
    use baylee_engine::event::Cause;
    use baylee_engine::object::{AbilityList, Rider};
    use baylee_engine::zone::ZonePosition;
    let mut state = GameState::from_preset(&mixed_print_preset(), &Registry).unwrap();
    state.rules_revision = baylee_core::preset::RULES_REVISION;
    let me = PlayerId::new(0);
    let library = state.zones.list(ZoneLocation::Library(me)).clone();
    let hidden = state.source_identity(library[0]).expect("a library card");
    let mut granted = stacked(
        &mut state,
        island(),
        baylee_core::ids::AbilityRef::SYNTHETIC,
        AbilityList::NONE,
    );
    granted.riders.push(Rider::GrantedSource(hidden));
    for seat in [me, PlayerId::new(1)] {
        let Some(baylee_view::StackItem::Ability {
            ability,
            rules,
            text,
            ..
        }) = super::super::stack::stack_item_with_grants(&state, &granted, seat)
        else {
            panic!("a stack ability");
        };
        assert_eq!(
            (ability, rules, text),
            (None, None, None),
            "seat {seat:?}: a grantor in a library is named by nothing"
        );
    }

    let shown = state
        .move_object(
            library[1],
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("onto the battlefield");
    granted.riders = vec![Rider::GrantedSource(
        state.source_identity(shown).expect("a permanent"),
    )];
    let Some(baylee_view::StackItem::Ability {
        ability,
        rules,
        text,
        ..
    }) = super::super::stack::stack_item_with_grants(&state, &granted, PlayerId::new(1))
    else {
        panic!("a stack ability");
    };
    assert_eq!(
        ability,
        Some(baylee_core::ids::AbilityRef::new(
            island(),
            baylee_core::ids::AbilityRef::SYNTHETIC
        )),
        "the holder's handle"
    );
    assert_eq!(
        rules,
        Some(RulesFace {
            card: island(),
            face: 0
        }),
        "the grantor's face"
    );
    assert_eq!(text, None, "an Island grants no ward: no sentence");
}
