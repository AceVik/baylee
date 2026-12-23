//! "If you would draw a card, … instead" (CR 121.6, 614.11), drawn for with
//! Jayemdae Tome.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::P0;

type Game = Engine<RegistryLookup>;

const TOME: CardIndex = index::JAYEMDAE_TOME;

fn list(e: &Game, zone: ZoneLocation) -> Vec<ObjectId> {
    e.state().zones.list(zone).clone()
}

/// Draws with `tome`, up to the first question or the empty stack.
#[track_caller]
fn read(e: &mut Game, tome: ObjectId) {
    lk::float(e, P0, &[(ManaColor::Colorless, 4)]);
    let ability = PlayerAction::ActivateAbility {
        source: tome,
        ability_index: 0,
    };
    e.apply(P0, ability).expect("the Tome is offered");
    pass_until(e, |e| {
        stack_is_empty(e) || !matches!(e.pending(), Pending::Priority { .. })
    });
}

/// Abundance (USG #233): "If you would draw a card, you may instead choose land
/// or nonland and reveal cards from the top of your library until you reveal a
/// card of the chosen kind. Put that card into your hand and put all other
/// cards revealed this way on the bottom of your library in any order." Below
/// rules revision 6 it was a stub.
#[test]
fn abundance_finds_the_nonland_under_a_land() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let board = [index::ABUNDANCE, TOME];
        let hand = [index::GRIZZLY_BEARS, plains()];
        let mut e = lk::game_at(revision, SEED, &board, &[], &hand, &[]);
        let bears = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        let land = lk::put_on_top(&mut e, P0, plains());
        let tome = lk::obj(&e, P0, TOME);
        read(&mut e, tome);
        if revision == 5 {
            assert_eq!(lk::zone_of(&e, land), Zone::Hand, "an ordinary draw");
            continue;
        }
        lk::yes_no(&mut e, true);
        let Pending::ChooseCastMode { options, .. } = e.pending() else {
            panic!("land or nonland, got {:?}", e.pending());
        };
        assert_eq!(options.len(), 2);
        e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
        assert_eq!(lk::cards_in_hand(&e, P0), 1);
        let library = list(&e, ZoneLocation::Library(P0));
        assert_eq!(library.first(), Some(&land), "it went to the bottom");
    }
}

/// Pursuit of Knowledge (STH #14): "If you would draw a card, you may put a
/// study counter on this enchantment instead. Remove three study counters from
/// this enchantment, Sacrifice this enchantment: Draw seven cards." Below rules
/// revision 6 it had the second ability only.
#[test]
fn pursuit_of_knowledge_saves_three_draws_for_seven() {
    let study = baylee_cards_dsl::counters::STUDY;
    let card = index::PURSUIT_OF_KNOWLEDGE;
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card, TOME, TOME], &[], &[], &[]);
        let pursuit = lk::obj(&e, P0, card);
        lk::set_counters(&mut e, pursuit, study, 2);
        let tomes: Vec<_> = list(&e, ZoneLocation::Battlefield)
            .into_iter()
            .filter(|id| *id != pursuit)
            .collect();
        let studied = |e: &Game| e.state().object(pursuit).unwrap().counters.get(study);
        read(&mut e, tomes[0]);
        if revision == 5 {
            assert_eq!((studied(&e), lk::cards_in_hand(&e, P0)), (2, 1));
            continue;
        }
        lk::yes_no(&mut e, true);
        lk::settle(&mut e);
        assert_eq!((studied(&e), lk::cards_in_hand(&e, P0)), (3, 0));
        read(&mut e, tomes[1]);
        lk::yes_no(&mut e, false);
        lk::settle(&mut e);
        assert_eq!((studied(&e), lk::cards_in_hand(&e, P0)), (3, 1));
        let Pending::Priority { legal, .. } = e.pending().clone() else {
            panic!("priority expected, got {:?}", e.pending());
        };
        let offers = legal.abilities.iter();
        let [(source, ability_index)] = offers
            .copied()
            .filter(|(id, _)| *id == pursuit)
            .collect::<Vec<_>>()[..]
        else {
            panic!("one ability of the Pursuit: {legal:?}");
        };
        let draw = PlayerAction::ActivateAbility {
            source,
            ability_index,
        };
        e.apply(P0, draw).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, pursuit), Zone::Graveyard);
        assert_eq!(lk::cards_in_hand(&e, P0), 8);
    }
}

/// Forbidden Crypt (MIR #122): "If you would draw a card, return a card from
/// your graveyard to your hand instead. If you can't, you lose the game. If a
/// card would be put into your graveyard from anywhere, exile that card
/// instead." Below rules revision 6 it was a stub.
#[test]
fn forbidden_crypt_draws_from_the_graveyard_until_it_is_empty() {
    let bolt = index::LIGHTNING_BOLT;
    let hand = [index::FORBIDDEN_CRYPT, index::GRIZZLY_BEARS, bolt];
    let mut e = lk::game_now(SEED, &[TOME, TOME], &[], &hand, &[]);
    let tomes = list(&e, ZoneLocation::Battlefield);
    // Before the Crypt is there, which would exile it.
    let bears = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    lk::cast_at(&mut e, P0, index::FORBIDDEN_CRYPT, &[], &[]);

    let spell = in_hand(&e, P0, bolt).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, bolt, &[], &[lk::P1]);
    assert_eq!(lk::zone_of(&e, spell), Zone::Exile);

    let library = list(&e, ZoneLocation::Library(P0));
    read(&mut e, tomes[0]);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        lk::choose(&mut e, &[bears]);
    }
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
    assert_eq!(list(&e, ZoneLocation::Library(P0)), library, "no draw");

    lk::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    let again = PlayerAction::ActivateAbility {
        source: tomes[1],
        ability_index: 0,
    };
    e.apply(P0, again).unwrap();
    for _ in 0..2 {
        if matches!(e.pending(), Pending::Priority { .. }) {
            lk::pass_once(&mut e);
        }
    }
    assert!(
        matches!(e.pending(), Pending::GameOver(_)),
        "nothing to return loses the game, got {:?}",
        e.pending()
    );
}
