//! "You may …" in a triggered ability, played: one question.
//!
//! Below rules revision 6 these cards put their "you may" to the player twice,
//! one question inside the other, and only two times yes did what the card
//! says. Each is played by a player who says yes to everything, at both sides
//! of the fix, and by one who declines.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// The last revision with the old definitions, and the first without them.
const BEFORE: u16 = 5;
const FIXED: u16 = 6;

type Game = Engine<RegistryLookup>;

/// A duel at `revision` in player 0's main phase with mana for everything.
#[track_caller]
fn game(
    revision: u16,
    p1_board: &[CardIndex],
    p0_hand: &[CardIndex],
    p1_hand: &[CardIndex],
) -> Game {
    let mut e = lk::game_at(revision, SEED, &[], p1_board, p0_hand, p1_hand);
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    e
}

/// Passes on and gives the same answer to every yes/no question, until
/// something else is asked or the stack is empty; counts those questions.
#[track_caller]
fn questions(e: &mut Game, answer: bool) -> usize {
    let mut asked = 0;
    for _ in 0..40 {
        match e.pending() {
            Pending::YesNo { .. } => {
                lk::yes_no(e, answer);
                asked += 1;
            }
            Pending::Priority { .. } if !stack_is_empty(e) => lk::pass_once(e),
            _ => return asked,
        }
    }
    panic!("still asking: {:?}", e.pending());
}

/// Yes to the search and no to searching the library too: what follows is the
/// choice among the cards of the graveyard.
#[track_caller]
fn only_the_graveyard(e: &mut Game) {
    pass_until(e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(e, true);
    lk::yes_no(e, false);
    assert!(
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::FromGraveyard,
                ..
            }
        ),
        "{:?}",
        e.pending()
    );
}

/// Gives a card another name.
fn rename(e: &mut Game, card: ObjectId, name: &str) {
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    let name = state.names.intern(name);
    state.object_mut(card).expect("the card").base_mut().name = name;
    state.invalidate_projections();
    state.refresh_characteristics();
    e.refresh_offer();
}

/// Passes to player 0's next upkeep, until its trigger is on the stack or asks.
#[track_caller]
fn to_the_next_upkeep(e: &mut Game) {
    lk::to_step(e, P1, baylee_engine::turn::Step::Upkeep);
    pass_until(e, |e| {
        e.state().turn.active == P0
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && (!stack_is_empty(e) || !matches!(e.pending(), Pending::Priority { .. }))
    });
}

/// "When this … enters, you may search your library and/or graveyard for a card
/// named …, reveal it, and put it into your hand." (Runeforge Champion: a Rune
/// card.) The second question is another decision, whether to search the library
/// as well. The card lies in the graveyard. The one Teferi's Wavecaster looks for
/// is not in the pool, so another card has its name.
#[test]
fn a_search_for_a_companion_card_is_offered_once() {
    let wavecaster = card_index("b3f6e68e-9490-4719-8d2e-d1ec22a96132");
    let cards = [
        (
            card_index("b3779fbe-7701-433b-afad-bebd6096a3c8"),
            index::AJANI_VALIANT_PROTECTOR,
        ),
        (
            card_index("06d2a96c-4f4d-4a4a-ac48-6f0fbc9d0afd"),
            index::ASHIOK_SCULPTOR_OF_FEARS,
        ),
        (
            card_index("53b17c51-a216-484f-80df-3904284df0ea"),
            index::CHANDRA_FLAME_S_CATALYST,
        ),
        (
            card_index("3992209a-0a28-449d-8ba5-f75e861a79b4"),
            index::DOMRI_CITY_SMASHER,
        ),
        (
            card_index("cacbdbcf-b5d2-40b3-bd8a-93636a248d3c"),
            index::ELSPETH_UNDAUNTED_HERO,
        ),
        (
            card_index("82d643ef-8380-4fdc-a88d-ed205324dbd9"),
            index::VIVIEN_NATURE_S_AVENGER,
        ),
        (
            card_index("d4911e00-eed1-4c8c-8779-8a3f9406ead7"),
            index::GARRUK_SAVAGE_HERALD,
        ),
        (
            card_index("71c5718f-580d-4993-8492-81b7a557d10c"),
            index::GIDEON_MARTIAL_PARAGON,
        ),
        (
            card_index("e32573e8-91a8-438b-966f-1c6d098d54ae"),
            index::AJANI_INSPIRING_LEADER,
        ),
        (
            card_index("0c107664-a9fc-4684-8a1b-fa750401a6dd"),
            index::TEFERI_TIMEBENDER,
        ),
        (
            card_index("d306de95-a80e-4e85-b7d2-36c6ea769b15"),
            index::EIVOR_BATTLE_READY,
        ),
        (
            card_index("9171248e-045e-4ed4-aa06-eea3ae3d8df0"),
            index::ROWAN_FEARLESS_SPARKMAGE,
        ),
        (
            card_index("2705a288-3b9d-4452-a320-28b86331aa09"),
            index::RUNE_OF_MIGHT,
        ),
        (
            card_index("36f5f161-b25e-48e4-b8f9-e6c36dfefe5b"),
            index::SORIN_VAMPIRE_LORD,
        ),
        (
            card_index("139b0fd5-8aa7-4b36-ab5d-cbf398381c6d"),
            index::HUATLI_DINOSAUR_KNIGHT,
        ),
        (wavecaster, index::GRIZZLY_BEARS),
        (
            card_index("21bb3c03-c1c0-40ec-8df4-8d0054c3742b"),
            index::NICOL_BOLAS_THE_DECEIVER,
        ),
        (
            card_index("c4bf4397-22e5-458d-b9d1-3f3a0a27e9e5"),
            index::MU_YANLING_CELESTIAL_WIND,
        ),
    ];
    for (card, companion) in cards {
        let entered = |revision: u16| {
            let mut e = game(revision, &[], &[card, companion], &[]);
            let wanted = lk::into_graveyard(&mut e, P0, companion);
            if card == wavecaster {
                rename(&mut e, wanted, "Teferi, Timeless Voyager");
            }
            cast_with_floating(&mut e, P0, card);
            (e, wanted)
        };
        let name = baylee_cards::by_index(card).map_or("?", |def| def.name());
        for (revision, times) in [(BEFORE, 3), (FIXED, 2)] {
            let (mut e, wanted) = entered(revision);
            assert_eq!(questions(&mut e, true), times, "{name} at {revision}");
            lk::resolve_with(&mut e, &[wanted]);
            assert_eq!(lk::zone_of(&e, wanted), Zone::Hand, "{name} at {revision}");
        }
        let (mut e, wanted) = entered(FIXED);
        only_the_graveyard(&mut e);
        lk::resolve_with(&mut e, &[wanted]);
        assert_eq!(lk::zone_of(&e, wanted), Zone::Hand, "{name}, no library");
        let (mut e, wanted) = entered(FIXED);
        assert_eq!(questions(&mut e, false), 1, "{name}, declined");
        assert!(stack_is_empty(&e), "{name}: {:?}", e.pending());
        assert_eq!(lk::zone_of(&e, wanted), Zone::Graveyard, "{name}, declined");
    }
}

/// "At the beginning of your upkeep, you may search your library and/or
/// graveyard for a Shrine card and put it onto the battlefield." The library is
/// a decision of its own here too.
#[test]
fn sanctum_of_all_offers_its_search_once() {
    let sanctum = card_index("63f60dfc-2bc4-411f-ae53-504156fe0102");
    let upkeep = |revision: u16| {
        let mut e = game(
            revision,
            &[],
            &[sanctum, index::SANCTUM_OF_TRANQUIL_LIGHT],
            &[],
        );
        let shrine = lk::into_graveyard(&mut e, P0, index::SANCTUM_OF_TRANQUIL_LIGHT);
        lk::cast_at(&mut e, P0, sanctum, &[], &[]);
        to_the_next_upkeep(&mut e);
        (e, shrine)
    };
    for (revision, times) in [(BEFORE, 3), (FIXED, 2)] {
        let (mut e, shrine) = upkeep(revision);
        assert_eq!(questions(&mut e, true), times, "at {revision}");
        lk::resolve_with(&mut e, &[shrine]);
        assert_eq!(lk::zone_of(&e, shrine), Zone::Battlefield);
    }
    let (mut e, shrine) = upkeep(FIXED);
    only_the_graveyard(&mut e);
    lk::resolve_with(&mut e, &[shrine]);
    assert_eq!(lk::zone_of(&e, shrine), Zone::Battlefield, "no library");
    let (mut e, shrine) = upkeep(FIXED);
    assert_eq!(questions(&mut e, false), 1);
    assert_eq!(lk::zone_of(&e, shrine), Zone::Graveyard, "declined");
}

/// "At the beginning of your upkeep, you may have this creature become a copy
/// of another target creature, except it has this ability."
#[test]
fn cryptoplasm_offers_its_copy_once() {
    let cryptoplasm = card_index("e7bef318-2720-45bc-b663-aafd724bc511");
    let upkeep = |revision: u16| {
        let mut e = game(revision, &[index::SERRA_ANGEL], &[cryptoplasm], &[]);
        let angel = lk::obj(&e, P1, index::SERRA_ANGEL);
        lk::cast_at(&mut e, P0, cryptoplasm, &[], &[]);
        let copy = lk::obj(&e, P0, cryptoplasm);
        to_the_next_upkeep(&mut e);
        lk::aim(&mut e, &[angel], &[]);
        (e, copy)
    };
    for (revision, times) in [(BEFORE, 2), (FIXED, 1)] {
        let (mut e, copy) = upkeep(revision);
        assert_eq!(questions(&mut e, true), times, "at {revision}");
        assert_eq!(pt(&e, copy), (4, 4), "a copy of Serra Angel");
    }
    let (mut e, copy) = upkeep(FIXED);
    assert_eq!(questions(&mut e, false), 1);
    assert_eq!(pt(&e, copy), (2, 2), "it stays what it is");
}

/// "At the beginning of your upkeep, you may reveal a Dinosaur card from your
/// hand. If you do, you gain 2 life." The card is the whole question: choosing
/// none declines. Crib Swap is every creature type and no creature (CR 702.73a);
/// below revision 6 the Priest took creature cards only.
#[test]
fn priest_of_the_wakening_sun_asks_only_which_card_to_reveal() {
    let priest = card_index("cc11efa2-27ca-4745-8178-31576539512a");
    let upkeep = |revision: u16| {
        let mut e = game(revision, &[], &[priest, index::RAPTOR_HATCHLING], &[]);
        lk::cast_at(&mut e, P0, priest, &[], &[]);
        to_the_next_upkeep(&mut e);
        e
    };
    for (revision, times) in [(BEFORE, 1), (FIXED, 0)] {
        let mut e = upkeep(revision);
        let dinosaur = in_hand(&e, P0, index::RAPTOR_HATCHLING).expect("in hand");
        assert_eq!(questions(&mut e, true), times, "at {revision}");
        lk::resolve_with(&mut e, &[dinosaur]);
        assert_eq!(lk::life(&e, P0), 22, "at {revision}");
        assert_eq!(lk::zone_of(&e, dinosaur), Zone::Hand, "it is only revealed");
    }
    let mut e = upkeep(FIXED);
    assert_eq!(questions(&mut e, false), 0);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(lk::life(&e, P0), 20);
    for (revision, life) in [(BEFORE, 20), (FIXED, 22)] {
        let mut e = game(revision, &[], &[priest, index::CRIB_SWAP], &[]);
        let swap = in_hand(&e, P0, index::CRIB_SWAP).expect("in hand");
        lk::cast_at(&mut e, P0, priest, &[], &[]);
        to_the_next_upkeep(&mut e);
        questions(&mut e, true);
        lk::resolve_with(&mut e, &[swap]);
        assert_eq!(lk::life(&e, P0), life, "a Dinosaur card at {revision}");
    }
}

/// "You may draw a card. If you do, discard a card.": whenever you cast an
/// instant or sorcery spell (Academy Wall), and whenever this creature or
/// another non-Human creature you control enters (Sage of the Falls).
#[test]
fn a_draw_with_a_discard_is_offered_once() {
    let wall = card_index("0cd77ee1-408c-4c51-ac87-24f4fc50083d");
    let sage = card_index("852621bf-9ab7-4027-89fb-b438e4080684");
    for card in [wall, sage] {
        let triggered = |revision: u16| {
            let mut e = game(
                revision,
                &[],
                &[card, index::RAISE_THE_ALARM, index::GRIZZLY_BEARS],
                &[],
            );
            let spare = in_hand(&e, P0, index::GRIZZLY_BEARS).expect("in hand");
            if card == wall {
                lk::cast_at(&mut e, P0, wall, &[], &[]);
                cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
            } else {
                cast_with_floating(&mut e, P0, sage);
            }
            (e, spare)
        };
        let library = |e: &Game| e.state().zones.list(ZoneLocation::Library(P0)).len();
        for (revision, times) in [(BEFORE, 2), (FIXED, 1)] {
            let (mut e, spare) = triggered(revision);
            let before = library(&e);
            assert_eq!(questions(&mut e, true), times, "{card:?} at {revision}");
            assert_eq!(library(&e), before - 1, "drawn");
            lk::choose(&mut e, &[spare]);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, spare), Zone::Graveyard, "discarded");
        }
        let (mut e, spare) = triggered(FIXED);
        let before = library(&e);
        assert_eq!(questions(&mut e, false), 1, "{card:?}, declined");
        assert_eq!((library(&e), lk::zone_of(&e, spare)), (before, Zone::Hand));
    }
}

/// "Whenever an opponent casts a spell, you may reveal the top card of your
/// library. If you do, you may cast that card without paying its mana cost if
/// the two spells have the same mana value." Casting it is asked as its own
/// question afterwards.
#[test]
fn powerbalance_asks_once_whether_to_reveal() {
    let powerbalance = card_index("8be368dc-6212-4627-989e-077eea78f30d");
    let cast = |revision: u16| {
        let mut e = game(
            revision,
            &[],
            &[powerbalance, index::GRIZZLY_BEARS],
            &[index::RAISE_THE_ALARM],
        );
        lk::cast_at(&mut e, P0, powerbalance, &[], &[]);
        let bears = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P1, &[(ManaColor::White, 2)]);
        lk::pass_once(&mut e);
        cast_with_floating(&mut e, P1, index::RAISE_THE_ALARM);
        (e, bears)
    };
    for (revision, times) in [(BEFORE, 2), (FIXED, 1)] {
        let (mut e, bears) = cast(revision);
        assert_eq!(questions(&mut e, true), times, "at {revision}");
        lk::resolve_with(&mut e, &[bears]);
        assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield, "at {revision}");
    }
    let (mut e, bears) = cast(FIXED);
    assert_eq!(questions(&mut e, true), 1);
    assert!(!stack_is_empty(&e), "the cast is asked: {:?}", e.pending());
    lk::resolve_with(&mut e, &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Library, "the cast declined");
    let (mut e, bears) = cast(FIXED);
    assert_eq!(questions(&mut e, false), 1);
    assert_eq!(lk::zone_of(&e, bears), Zone::Library);
}
