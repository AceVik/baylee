//! What a sheet dares to claim, and when it answers by itself, held against
//! the cards of the pool.

use super::*;
use crate::test_support::{ViewBuilder, token};
use crate::triggerorder::Reason;
use crate::triggerorder::book::Book;
use crate::triggerorder::memory::TriggerMemory;
use crate::triggerorder::rule::Reach;
use crate::triggerorder::sheet::{Ruled, Sheet};
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId, PrintRef};
use baylee_view::{CardIdentity, GameStatic, OrderedTrigger, RulesFace, SeatIdentity, StackItem};

fn index(name: &str) -> CardIndex {
    baylee_cards::all()
        .find(|card| card.faces[0].name == name)
        .unwrap_or_else(|| panic!("{name} is in the pool"))
        .index
}

/// The place of the card's trigger among its abilities.
fn trigger_of(name: &str) -> AbilityRef {
    let card = baylee_cards::by_index(index(name)).expect("a card");
    let at = card
        .abilities
        .iter()
        .position(|ability| matches!(ability, AbilityDef::Triggered { .. }))
        .unwrap_or_else(|| panic!("{name} has a trigger"));
    AbilityRef::new(card.index, u32::try_from(at).expect("few"))
}

fn row(at: u32, name: &str) -> OrderedTrigger {
    OrderedTrigger {
        handle: ObjectId::queued_trigger(at),
        item: StackItem::Ability {
            source: ObjectId::new(at + 1, 0),
            ability: Some(trigger_of(name)),
            text: None,
            rules: None,
            token: None,
        },
        name: name.into(),
        twin: at,
        about_object: None,
        about_name: None,
        about_player: Some(PlayerId::new(0)),
        amount: None,
        asks_targets: false,
        modal: false,
    }
}

/// The card as it lies somewhere.
fn lies(slot: u32, name: &str) -> PublicObject {
    let mut object = token(slot, 0, name, 2, 2);
    let index = index(name);
    object.card = Some(CardIdentity {
        index,
        print: PrintRef::new(0),
        face: 0,
    });
    object.rules = object.card.map(RulesFace::from);
    object
}

/// The table, and whether the seats play in two teams.
fn at_the_table(seats: u8, teams: bool) -> GameStatic {
    GameStatic {
        decision_secs: None,
        reconnect_secs: None,
        table_seed: 0,
        view_version: baylee_view::VIEW_VERSION,
        game_id: "g".into(),
        your_seat: PlayerId::new(0),
        seats: (0..seats)
            .map(|seat| SeatIdentity {
                player: PlayerId::new(seat),
                display_name: "A player".into(),
                is_ai: false,
                away: false,
                team: teams.then_some(seat % 2),
                guest: false,
            })
            .collect(),
        prints: vec![],
    }
}

/// The question of these triggers at these totals, mine and everybody else's.
fn asked(names: &[&str], mine: i32, theirs: i32) -> PlayerView {
    asked_of(2, names, mine, theirs)
}

fn asked_of(seats: u8, names: &[&str], mine: i32, theirs: i32) -> PlayerView {
    let mut view = ViewBuilder::new(seats).build();
    view.trigger_order = names
        .iter()
        .zip(0..)
        .map(|(name, at)| row(at, name))
        .collect();
    for seat in &mut view.seats {
        seat.life = if seat.player == PlayerId::new(0) {
            mine
        } else {
            theirs
        };
    }
    view
}

fn with(mut view: PlayerView, controller: u8, name: &str) -> PlayerView {
    let slot = 50 + u32::try_from(view.battlefield.len()).expect("few");
    let mut object = lies(slot, name);
    object.controller = PlayerId::new(controller);
    view.battlefield.push(object);
    view
}

fn sheet(view: &PlayerView, memory: &TriggerMemory) -> Sheet {
    Sheet::of(view, &at_the_table(2, false), memory, &Book::default()).expect("a sheet")
}

fn plain(view: &PlayerView) -> Sheet {
    sheet(view, &TriggerMemory::default())
}

fn handles(order: &[u32]) -> Vec<ObjectId> {
    order
        .iter()
        .copied()
        .map(ObjectId::queued_trigger)
        .collect()
}

/// An account that keeps this order of these triggers for ever.
fn ruling_that(names: &[&str], order: &[u32]) -> TriggerMemory {
    let calm = plain(&asked(names, 40, 40));
    let mut memory = TriggerMemory::default();
    memory
        .rules
        .lay(calm.rule_for(&handles(order)).expect("a rule"));
    memory
}

const CARRIER: &str = "Maggot Carrier";
const ATTENDANT: &str = "Soul's Attendant";
/// Hits its controller for two, and the opponent for one.
const ANKH: &str = "Ankh of Mishra";
const GEOPEDE: &str = "Tunneling Geopede";

/// Every player loses one, and a "you may" would have saved the one at one
/// life. Nothing scores better, because nothing certain does; the rule asks
/// all the same.
#[test]
fn a_rule_asks_where_a_person_could_save_the_game() {
    for order in [[0, 1], [1, 0]] {
        let memory = ruling_that(&[CARRIER, ATTENDANT], &order);
        let calm = sheet(&asked(&[CARRIER, ATTENDANT], 20, 20), &memory);
        assert!(matches!(calm.ruled(), Ruled::Answers { .. }));
        let dire = sheet(&asked(&[CARRIER, ATTENDANT], 1, 20), &memory);
        assert!(
            matches!(
                dire.ruled(),
                Ruled::Held {
                    reach: Reach::Always,
                    reason: None
                }
            ),
            "{order:?}: {:?}",
            dire.ruled()
        );
    }
}

/// The same for the switch that sends what the player has taught.
#[test]
fn what_is_known_goes_unasked_only_where_it_costs_nobody_the_game() {
    let taught = |mine| {
        let view = asked(&[CARRIER, ATTENDANT], mine, 20);
        let mut memory = TriggerMemory::default();
        memory.accept_known = true;
        let calm = plain(&asked(&[CARRIER, ATTENDANT], 40, 40));
        let other: Vec<ObjectId> = calm.suggested().iter().rev().copied().collect();
        assert!(calm.teach(&other, &mut memory));
        sheet(&view, &memory).goes_unasked()
    };
    assert!(taught(20));
    assert!(!taught(1));
}

/// With every row known to the end a rule still answers where each order
/// loses, since asking would change nothing, and where it gives nothing away.
#[test]
fn a_rule_answers_where_all_is_known_and_nothing_is_better() {
    let memory = ruling_that(&[ANKH, GEOPEDE], &[1, 0]);
    let at = |mine, theirs| sheet(&asked(&[ANKH, GEOPEDE], mine, theirs), &memory);
    assert!(matches!(at(2, 20).ruled(), Ruled::Answers { .. }));
    assert!(matches!(at(2, 1).ruled(), Ruled::Answers { .. }));
    let other = ruling_that(&[ANKH, GEOPEDE], &[0, 1]);
    let held = sheet(&asked(&[ANKH, GEOPEDE], 2, 1), &other);
    assert!(matches!(
        held.ruled(),
        Ruled::Held {
            reason: Some(Reason::Wins),
            ..
        }
    ));
}

/// Things that have the last word on life, damage or the end of a game: with
/// one in play nothing is certain, no order is called a loss, and no rule
/// answers where it might be one.
#[test]
fn nothing_is_certain_beside_a_card_that_bends_the_totals() {
    let memory = ruling_that(&[ANKH, GEOPEDE], &[0, 1]);
    let bare = asked(&[ANKH, GEOPEDE], 2, 1);
    assert!(sheet(&bare, &memory).is_certain());
    for (name, shaky) in [
        ("Platinum Angel", false),
        ("Platinum Emperion", true),
        ("Furnace of Rath", true),
        ("Urza's Armor", true),
        ("Ali from Cairo", true),
        ("Lich's Mirror", false),
        ("Sulfuric Vortex", true),
    ] {
        for controller in [0, 1] {
            let sheet = sheet(&with(bare.clone(), controller, name), &memory);
            assert!(!sheet.is_certain(), "{name}");
            assert!(
                matches!(sheet.ruled(), Ruled::Held { .. }),
                "{name}: {:?}",
                sheet.ruled()
            );
            assert_eq!(sheet.is_shaky(ObjectId::queued_trigger(0)), shaky, "{name}");
            assert_eq!(sheet.is_open(ObjectId::queued_trigger(0)), shaky, "{name}");
        }
    }
}

/// A fixed number that is doubled is not that number: the rule asks where the
/// doubled one would end it, though the printed one would not.
#[test]
fn a_rule_does_not_trust_a_number_that_is_doubled() {
    let memory = ruling_that(&[ANKH, GEOPEDE], &[0, 1]);
    let three = asked(&[ANKH, GEOPEDE], 3, 20);
    assert!(matches!(
        sheet(&three, &memory).ruled(),
        Ruled::Answers { .. }
    ));
    let doubled = with(three, 1, "Furnace of Rath");
    assert!(matches!(
        sheet(&doubled, &memory).ruled(),
        Ruled::Held { .. }
    ));
}

/// An emblem says nothing about itself, and a spell that is spent may have
/// left something behind.
#[test]
fn what_the_view_does_not_show_makes_nothing_certain() {
    let bare = asked(&[ANKH, GEOPEDE], 20, 20);
    assert!(plain(&bare).is_certain());
    let mut emblem = bare.clone();
    emblem.command[0].push(token(90, 0, "An emblem", 0, 0));
    assert!(!plain(&emblem).is_certain());
    let mut commander = bare.clone();
    commander.command[0].push(lies(90, CARRIER));
    assert!(plain(&commander).is_certain());
    let mut spent = bare.clone();
    spent.graveyards[1].push(lies(90, "The Needs of the Many"));
    assert!(!plain(&spent).is_certain());
    let mut plain_grave = bare;
    plain_grave.graveyards[1].push(lies(90, CARRIER));
    assert!(plain(&plain_grave).is_certain());
}

/// Beside an emblem a rule answers with life to spare, and asks where twice
/// two of the loss would be the last of it.
#[test]
fn a_rule_leaves_a_margin_beside_what_is_not_seen() {
    let memory = ruling_that(&[ANKH, GEOPEDE], &[0, 1]);
    for (mine, answers) in [(20, true), (9, true), (8, false), (3, false)] {
        let mut view = asked(&[ANKH, GEOPEDE], mine, 20);
        assert!(matches!(
            sheet(&view, &memory).ruled(),
            Ruled::Answers { .. }
        ));
        view.command[0].push(token(90, 0, "An emblem", 0, 0));
        let ruled = sheet(&view, &memory);
        assert_eq!(
            matches!(ruled.ruled(), Ruled::Answers { .. }),
            answers,
            "{mine}"
        );
    }
}

/// A watcher in play turns what a trigger does into a loss of its own: the
/// rule asks, with every number of its own rows harmless.
#[test]
fn a_rule_asks_where_a_watcher_takes_life() {
    let names = ["Soul Warden", "Phyrexian Arena"];
    let memory = ruling_that(&names, &[0, 1]);
    let bare = asked(&names, 20, 20);
    assert!(matches!(
        sheet(&bare, &memory).ruled(),
        Ruled::Answers { .. }
    ));
    let watched = with(bare, 1, "Underworld Dreams");
    assert!(matches!(
        sheet(&watched, &memory).ruled(),
        Ruled::Held { .. }
    ));
}

/// Triggers of a player somebody else decides for (CR 724): they are read
/// from that player's chair, and nothing of the asked one's own answers,
/// learns or counts.
#[test]
fn anothers_triggers_are_read_as_theirs_and_answered_by_nobody_else() {
    let mut memory = ruling_that(&[ANKH, GEOPEDE], &[0, 1]);
    memory.skip_same = true;
    memory.accept_known = true;
    let mut view = asked(&[ANKH, GEOPEDE], 20, 2);
    view.awaiting = Some(view.seat);
    view.decision_player = Some(PlayerId::new(1));
    for trigger in &mut view.trigger_order {
        trigger.about_player = Some(PlayerId::new(1));
    }
    let theirs = sheet(&view, &memory);
    assert_eq!(theirs.for_another(), Some(PlayerId::new(1)));
    assert_eq!(theirs.table().me, PlayerId::new(1));
    assert_eq!(theirs.ruled(), &Ruled::Silent);
    assert!(!theirs.goes_unasked() && !theirs.offers_a_rule());
    assert_eq!(theirs.usual_reach(), Reach::Once);
    // The Ankh hits its controller, who is at two, not the one who sorts.
    let runs = |order: &[u32]| -> Vec<Vec<ObjectId>> {
        handles(order).into_iter().map(|one| vec![one]).collect()
    };
    let end = theirs.forecast(&runs(&[0, 1])).ending;
    assert_eq!(end, crate::triggerorder::forecast::Ending::Lost);
    let mut learns = TriggerMemory::default();
    let turned: Vec<ObjectId> = theirs.suggested().iter().rev().copied().collect();
    assert!(!theirs.teach(&turned, &mut learns));
    assert!(learns.is_empty());

    view.decision_player = Some(view.seat);
    assert_eq!(plain(&view).for_another(), None);
}

/// The captain of two heads is asked as themselves for what triggered for
/// both (CR 805). Where a permanent of the other head's is among it, or one
/// that is gone and no longer says whose it was, no rule answers and nothing
/// is learned; where all of it is the captain's, their rule speaks as ever.
#[test]
fn a_captain_answers_by_themselves_only_for_their_own_triggers() {
    let names = ["Soul Warden", "Essence Warden"];
    let mut memory = ruling_that(&names, &[0, 1]);
    memory.skip_same = true;
    memory.accept_known = true;
    let heads = |controllers: [Option<u8>; 2]| {
        let mut view = asked_of(4, &names, 30, 30);
        view.awaiting = Some(view.seat);
        view.decision_player = Some(view.seat);
        view.active_partner = Some(PlayerId::new(2));
        for (at, controller) in (1..).zip(controllers) {
            if let Some(controller) = controller {
                let mut source = lies(at, names[at as usize - 1]);
                source.controller = PlayerId::new(controller);
                view.battlefield.push(source);
            }
        }
        view
    };
    let of = |view: &PlayerView| {
        Sheet::of(view, &at_the_table(4, true), &memory, &Book::default()).expect("a sheet")
    };
    let turned =
        |sheet: &Sheet| -> Vec<ObjectId> { sheet.suggested().iter().rev().copied().collect() };

    let own = of(&heads([Some(0), Some(0)]));
    assert!(own.is_own() && own.for_another().is_none());
    assert!(!matches!(own.ruled(), Ruled::Silent), "their rule speaks");
    assert!(own.teach(&turned(&own), &mut TriggerMemory::default()));

    let partner = Some(PlayerId::new(2));
    for (controllers, who) in [
        ([Some(0), Some(2)], partner),
        ([Some(2), Some(2)], partner),
        ([Some(0), None], None),
    ] {
        let sheet = of(&heads(controllers));
        assert!(!sheet.is_own(), "{controllers:?}");
        assert_eq!(sheet.for_another(), who, "{controllers:?}");
        assert_eq!(sheet.for_an_opponent(), None);
        assert_eq!(sheet.ruled(), &Ruled::Silent, "{controllers:?}");
        assert!(!sheet.goes_unasked() && !sheet.skips_same() && !sheet.offers_a_rule());
        assert_eq!(sheet.usual_reach(), Reach::Once);
        let mut learns = TriggerMemory::default();
        assert!(!sheet.teach(&turned(&sheet), &mut learns));
        assert!(learns.is_empty(), "{controllers:?}");
    }

    // Without a second head every trigger asked about is the player's, and
    // whoever has its source by now says nothing.
    let mut alone = asked(&names, 30, 30);
    let mut taken = lies(1, names[0]);
    taken.controller = PlayerId::new(1);
    alone.battlefield.push(taken);
    assert!(sheet(&alone, &memory).is_own());
}

/// Two heads have one life, and a partner loses with the player: "each
/// player" hits the whole side, and no plate is taken for a sum.
#[test]
fn a_team_is_hit_together_and_two_heads_are_never_added_up() {
    let mut view = asked_of(4, &[CARRIER, ATTENDANT], 20, 20);
    let of = |view: &PlayerView| {
        let memory = TriggerMemory::default();
        Sheet::of(view, &at_the_table(4, true), &memory, &Book::default()).expect("a sheet")
    };
    let forecast = of(&view).forecast(&[handles(&[0]), handles(&[1])]);
    for seat in 0..4 {
        let seat = PlayerId::new(seat);
        assert!(
            forecast
                .total
                .iter()
                .any(|sum| sum.who == seat && sum.life == -1),
            "{seat:?} loses one"
        );
    }
    view.active_partner = Some(PlayerId::new(2));
    let heads = of(&view);
    assert!(heads.is_shaky(ObjectId::queued_trigger(0)) && !heads.is_certain());
}

/// Somebody who is out already does not fall again.
#[test]
fn who_is_out_of_the_game_is_not_at_the_table() {
    let mut view = asked_of(3, &["Soul Warden", "Essence Warden"], 20, 20);
    view.seats[2].life = 0;
    let of = |view: &PlayerView| {
        let memory = TriggerMemory::default();
        Sheet::of(view, &at_the_table(3, false), &memory, &Book::default()).expect("a sheet")
    };
    assert_eq!(of(&view).table().players.len(), 3);
    view.seats[2].loss = Some(baylee_view::LossCause::Life);
    let sheet = of(&view);
    assert_eq!(sheet.table().players.len(), 2);
    assert!(sheet.makes_no_difference());
}

/// The same question with every later view, and a new one whenever anything
/// about it is: the handles alone are given out again.
#[test]
fn a_sheet_answers_its_own_question_only() {
    let view = asked(&[ANKH, GEOPEDE], 20, 20);
    let sheet = plain(&view);
    let after = |change: fn(&mut PlayerView)| {
        let mut later = view.clone();
        later.seq += 1;
        change(&mut later);
        sheet.answers(&later)
    };
    assert!(after(|_| {}));
    assert!(after(|view| view.seats[0].life = 3));
    assert!(!after(|view| view.trigger_order.clear()));
    assert!(!after(|view| view.trigger_order.swap(0, 1)));
    assert!(!after(|view| view.trigger_order[1] = row(1, CARRIER)));
    assert!(!after(|view| view.trigger_order[1].twin = 0));
    assert!(!after(|view| view.trigger_order[1].amount = Some(4)));
    assert!(!after(|view| {
        view.trigger_order[1].about_object = Some(ObjectId::new(44, 0));
    }));
    assert!(!after(|view| view.turn += 1));
    assert!(!after(|view| view.stack.push(token(70, 0, "On it", 1, 1))));
}

/// Every change of life, damage, cards drawn or of who may lose that a card
/// of the pool brings is told apart by name: a new one is either read by
/// [`bends_by`] or written down here as one that changes no total.
#[test]
fn no_change_of_the_totals_goes_unread() {
    const HARMLESS: &[&str] = &[
        "CombatDamageCantBePrevented",
        "CommanderTaxReplacedWithLife",
        "CountersPreventDamage",
        "DamageCantBePrevented",
        "DrawBeforeConniving",
        "HealOtherDamageWhenDealtDamage",
        "ManaAbilitiesCostLife",
        "MayAssignCombatDamageAsThoughUnblocked",
        "PlayFromLibraryTopForManaValueLife",
        "PreventCombatDamageFrom",
        "PreventDamageRemovingCounters",
        "PreventDamageRemovingOneCounter",
        "PreventDamageToAffectedIfAtMost",
        "PreventDamageToAffectedPerSource",
        "PreventDamageToIt",
        "RevealsFirstDrawEachTurn",
        "RevealsFirstDrawOnOwnTurns",
        "SkipDrawStep",
    ];
    const WORDS: [&str; 7] = [
        "Life", "Damage", "CantLose", "CantWin", "Loss", "Losing", "Draw",
    ];
    let mut unread = Vec::new();
    for card in baylee_cards::all() {
        for ability in card.abilities {
            let AbilityDef::Static(fixed) = ability else {
                continue;
            };
            let said = format!("{:?}", fixed.modifier);
            let end = said.find([' ', '(', '{']).unwrap_or(said.len());
            let name = &said[..end];
            if WORDS.iter().any(|word| name.contains(word))
                && !name.starts_with("AssignCombatDamage")
                && !HARMLESS.contains(&name)
                && !bends_by(&fixed.modifier).any()
            {
                unread.push(format!("{name} ({})", card.faces[0].name));
            }
        }
    }
    assert!(unread.is_empty(), "{unread:?}");
}
