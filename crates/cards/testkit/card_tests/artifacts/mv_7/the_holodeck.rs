//! The Holodeck: one permanent card a turn, from outside the game or from the
//! graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const HOLODECK: CardIndex = index::THE_HOLODECK;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ORNITHOPTER: CardIndex = index::ORNITHOPTER;
const VIPER: CardIndex = index::AMBUSH_VIPER;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const FOREST: CardIndex = index::FOREST;
const ISLAND: CardIndex = index::ISLAND;

/// The Holodeck on the battlefield, `outside` in the sideboard and `hand` in
/// hand, in the first main phase of `P0`.
fn table(outside: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    table_with(&[HOLODECK], outside, hand)
}

fn table_with(
    board: &[CardIndex],
    outside: &[CardIndex],
    hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    let mut e = Duel::new(SEED, FOREST)
        .battlefield(0, board)
        .sideboard(0, outside)
        .sideboard(1, &[ORNITHOPTER])
        .hand(0, hand)
        .hand(1, &[index::COUNTERSPELL])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// `card` of `seat` outside the game.
#[track_caller]
fn outside(e: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let cards = e.state().zones.list(ZoneLocation::OutsideGame(seat)).iter();
    cards
        .copied()
        .find(|id| {
            let object = e.state().object(*id);
            object.is_some_and(|it| it.card.is_some_and(|it| it.index == card))
        })
        .expect("the card is outside the game")
}

/// Whether `P0` has priority and is offered to play `id`.
fn may_play(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    matches!(
        e.pending(),
        Pending::Priority { player: P0, legal }
            if legal.castable.contains(&id) || legal.lands.contains(&id)
    )
}

/// Plenty of mana of every colour the tests cast with.
fn fund(e: &mut Engine<RegistryLookup>) {
    let mana = [ManaColor::Green, ManaColor::Red, ManaColor::Blue];
    kit::float(e, P0, &mana.map(|color| (color, 4)));
}

/// "a permanent card you own": no instant, nobody else's card, and the
/// Holodeck itself does not open anybody's hand or exile.
#[test]
fn it_offers_permanent_cards_of_yours_and_nothing_else() {
    let mut e = table(&[BEARS, BOLT, ISLAND], &[BOLT, VIPER]);
    fund(&mut e);
    let buried = [BOLT, VIPER].map(|card| kit::into_graveyard(&mut e, P0, card));
    let mine = [BEARS, BOLT, ISLAND].map(|card| outside(&e, P0, card));
    assert_eq!(mine.map(|id| may_play(&e, id)), [true, false, true]);
    assert_eq!(buried.map(|id| may_play(&e, id)), [false, true]);
    let theirs = outside(&e, P1, ORNITHOPTER);
    assert!(!may_play(&e, theirs));
}

/// "Once during each of your turns": one card from both places together, and
/// again on the next turn of theirs.
#[test]
fn one_card_a_turn_from_both_places_together() {
    let mut e = table(&[BEARS, ORNITHOPTER], &[VIPER]);
    fund(&mut e);
    let viper = kit::into_graveyard(&mut e, P0, VIPER);
    let [bears, ornithopter] = [BEARS, ORNITHOPTER].map(|card| outside(&e, P0, card));
    assert!(
        [viper, bears, ornithopter]
            .iter()
            .all(|id| may_play(&e, *id))
    );

    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    assert!(![viper, ornithopter].iter().any(|id| may_play(&e, *id)));

    kit::next_main(&mut e, P0);
    fund(&mut e);
    assert!([viper, ornithopter].iter().all(|id| may_play(&e, *id)));
    e.apply(P0, PlayerAction::CastSpell { card: viper })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, viper), Zone::Battlefield);
    assert!(!may_play(&e, ornithopter));
}

/// A card with flash waits for a turn of its owner's: "during each of your
/// turns".
#[test]
fn not_on_the_turn_of_another_player() {
    let mut e = table(&[VIPER], &[]);
    let viper = outside(&e, P0, VIPER);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && matches!(e.pending(), Pending::Priority { player: P0, .. })
    });
    fund(&mut e);
    assert!(!may_play(&e, viper));
    assert!(
        e.apply(P0, PlayerAction::CastSpell { card: viper })
            .is_err()
    );
}

/// A land is played, and it is the land of that turn.
#[test]
fn a_land_from_outside_is_the_land_of_the_turn() {
    let mut e = table(&[ISLAND, ORNITHOPTER], &[FOREST]);
    let [island, ornithopter] = [ISLAND, ORNITHOPTER].map(|card| outside(&e, P0, card));
    assert!(may_play(&e, island));
    e.apply(P0, PlayerAction::PlayLand { card: island })
        .unwrap();
    assert_eq!(kit::zone_of(&e, island), Zone::Battlefield);
    let forest = in_hand(&e, P0, FOREST).unwrap();
    assert!(!may_play(&e, forest), "the land drop is spent");
    assert!(!may_play(&e, ornithopter), "and the card of the turn");

    let mut e = table(&[ISLAND, ORNITHOPTER], &[FOREST]);
    let [island, ornithopter] = [ISLAND, ORNITHOPTER].map(|card| outside(&e, P0, card));
    let forest = in_hand(&e, P0, FOREST).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: forest })
        .unwrap();
    assert!(!may_play(&e, island), "no second land");
    assert!(may_play(&e, ornithopter), "a spell still");
}

/// A cast taken back in its payment window leaves the card outside the game
/// and the permission unused.
#[test]
fn a_cancelled_cast_costs_nothing() {
    let mut e = table_with(&[HOLODECK, FOREST, FOREST], &[BEARS, ORNITHOPTER], &[]);
    let [bears, ornithopter] = [BEARS, ORNITHOPTER].map(|card| outside(&e, P0, card));
    let payable = |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::Priority { legal, .. } if legal.payable.contains(&bears));
    assert!(payable(&e) && may_play(&e, ornithopter));
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .unwrap();
    assert_eq!(e.cancellable_cast(P0), Some(bears), "the mana is owed");
    e.apply(P0, PlayerAction::CancelCast).unwrap();
    assert_eq!(kit::zone_of(&e, bears), Zone::OutsideGame);
    assert!(payable(&e) && may_play(&e, ornithopter));
}

/// A countered spell has used the permission, and its card stays in the game
/// (CR 400.11b).
#[test]
fn a_countered_spell_was_the_card_of_the_turn() {
    let mut e = table(&[BEARS, ORNITHOPTER], &[]);
    let [bears, ornithopter] = [BEARS, ORNITHOPTER].map(|card| outside(&e, P0, card));
    fund(&mut e);
    e.apply(P0, PlayerAction::CastSpell { card: bears })
        .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player: P1, .. }) && !stack_is_empty(e)
    });
    kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P1, index::COUNTERSPELL, &[bears], &[]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player: P0, .. })
    });
    fund(&mut e);
    assert!(!may_play(&e, bears) && !may_play(&e, ornithopter));
}

/// In Commander no card comes in from outside the game unless a rule or an
/// effect says so for Commander (CR 903.11); the graveyard stays open.
#[test]
fn in_commander_only_the_graveyard_is_open() {
    let mut e = table(&[BEARS], &[VIPER]);
    let viper = kit::into_graveyard(&mut e, P0, VIPER);
    let bears = outside(&e, P0, BEARS);
    e.dev_state_mut(P0).unwrap().format = baylee_core::preset::FormatId::Commander;
    fund(&mut e);
    assert!(may_play(&e, viper));
    assert!(!may_play(&e, bears));
    assert!(
        e.apply(P0, PlayerAction::CastSpell { card: bears })
            .is_err()
    );
}

/// A card that needs a target waits until there is one (CR 601.2c): neither
/// castable nor payable with no creature anywhere, both with one.
#[test]
fn a_card_without_a_target_is_not_offered() {
    let pacifism = index::PACIFISM;
    let offered = |e: &Engine<RegistryLookup>, id: ObjectId| {
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("priority was expected, got {:?}", e.pending());
        };
        (legal.castable.contains(&id), legal.payable.contains(&id))
    };
    let plains = [index::PLAINS; 2];
    let [bare, bears] = [None, Some(BEARS)].map(|creature| {
        let mut board = vec![HOLODECK];
        board.extend(plains);
        board.extend(creature);
        let mut e = table_with(&board, &[pacifism], &[pacifism]);
        let buried = kit::into_graveyard(&mut e, P0, pacifism);
        let cards = [outside(&e, P0, pacifism), buried];
        let unpaid = cards.map(|id| offered(&e, id));
        kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
        (unpaid, cards.map(|id| offered(&e, id)))
    });
    assert_eq!(bare.0[0], (false, false), "nothing to put it on");
    assert_eq!(bare.1, [(false, false); 2]);
    assert_eq!(bears, ([(false, true); 2], [(true, false); 2]));
}

/// "play a permanent card": a land out of the graveyard is the card of the
/// turn too.
#[test]
fn a_land_from_the_graveyard_is_the_card_of_the_turn() {
    let mut e = table(&[ORNITHOPTER], &[ISLAND]);
    let island = kit::into_graveyard(&mut e, P0, ISLAND);
    let ornithopter = outside(&e, P0, ORNITHOPTER);
    assert!(may_play(&e, island) && may_play(&e, ornithopter));
    e.apply(P0, PlayerAction::PlayLand { card: island })
        .unwrap();
    assert_eq!(kit::zone_of(&e, island), Zone::Battlefield);
    assert!(!may_play(&e, ornithopter));
}

/// Two Holodecks, which a Mirror Gallery lets stand, are two permissions: one
/// card a turn for each.
#[test]
fn two_of_them_are_two_cards_a_turn() {
    let board = [HOLODECK, HOLODECK, index::MIRROR_GALLERY];
    let mut e = table_with(&board, &[BEARS, ORNITHOPTER], &[VIPER]);
    fund(&mut e);
    let viper = kit::into_graveyard(&mut e, P0, VIPER);
    let [bears, ornithopter] = [BEARS, ORNITHOPTER].map(|card| outside(&e, P0, card));
    for (card, open) in [(bears, 2), (viper, 1)] {
        assert!(may_play(&e, card));
        e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
        // By the permission of which of them, as long as both have one.
        if let Pending::ChooseCastMode { options, .. } = e.pending() {
            assert_eq!(options.len(), open);
            e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
        } else {
            assert_eq!(open, 1);
        }
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, card), Zone::Battlefield);
    }
    assert!(!may_play(&e, ornithopter), "and no third");
}

/// "play a permanent card": a creature with a land on its back is played by
/// either face (CR 712.8b, 712.9), and by either it is the card of the turn.
#[test]
fn a_two_faced_card_is_played_by_either_face() {
    for face in [0, 1] {
        let mut e = table(&[index::KAZANDU_MAMMOTH, ORNITHOPTER], &[]);
        fund(&mut e);
        let [card, other] = [index::KAZANDU_MAMMOTH, ORNITHOPTER].map(|card| outside(&e, P0, card));
        assert!(may_play(&e, card) && may_play(&e, other));
        let play = [
            PlayerAction::CastSpell { card },
            PlayerAction::PlayLand { card },
        ];
        e.apply(P0, play[face].clone()).unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, card), Zone::Battlefield);
        let played = e.state().object(card).unwrap();
        assert_eq!(usize::from(played.face_index), face);
        assert!(!may_play(&e, other));
    }
}

/// On a turn of theirs that another player controls, no card from outside the
/// game is offered: whoever decides (CR 724.5) does not see it (CR 724.4), and
/// we let nobody choose what they do not see. The graveyard stays open.
#[test]
fn whoever_controls_the_turn_is_offered_nothing_from_outside() {
    let mut e = Duel::new(SEED, FOREST)
        .battlefield(0, &[HOLODECK])
        .battlefield(1, &[index::MINDSLAVER])
        .sideboard(0, &[ORNITHOPTER])
        .hand(0, &[ORNITHOPTER])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let buried = kit::into_graveyard(&mut e, P0, ORNITHOPTER);
    let aside = outside(&e, P0, ORNITHOPTER);
    assert!(may_play(&e, buried) && may_play(&e, aside));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player: P1, .. })
    });
    kit::float(&mut e, P1, &[(ManaColor::Green, 4)]);
    activate(&mut e, P1, index::MINDSLAVER, 0);
    let whom = PlayerAction::ChooseTargets {
        objects: vec![],
        players: vec![P0],
    };
    e.apply(P1, whom).unwrap();
    kit::settle(&mut e);
    kit::next_main(&mut e, P0);
    assert_eq!(e.decision_actor(), Some(P1), "a controlled turn");
    assert!(may_play(&e, buried));
    assert!(!may_play(&e, aside));
}
