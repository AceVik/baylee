//! More stubs and partly played cards the fourth bundle completes: the shrines
//! of Odyssey, prices of several parts, and what a land produces instead.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature;
use baylee_engine::choice::YesNoPrompt;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// `shrine` with a Shock in each graveyard, and P1 casts a third one at P0.
/// `spare` more mana stays in P1's pool.
fn third_shock(shrine: CardIndex, spare: u32) -> Game {
    let shocks = [index::SHOCK; 2];
    // Three Forests stay in hand: more than any of the shrines takes.
    let forest = index::FOREST;
    let theirs = [shocks[0], shocks[1], forest, forest, forest];
    let mut e = lk::game_now(SEED, &[shrine], &[], &shocks[..1], &theirs);
    lk::into_graveyard(&mut e, P0, index::SHOCK);
    lk::into_graveyard(&mut e, P1, index::SHOCK);
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        P1,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, spare)],
    );
    cast_with_floating(&mut e, P1, index::SHOCK);
    lk::aim(&mut e, &[], &[P0]);
    e
}

/// Aven Shrine (ODY #9): "Whenever a player casts a spell, that player gains X
/// life, where X is the number of cards in all graveyards with the same name as
/// that spell."
#[test]
fn aven_shrine_counts_both_graveyards_for_the_caster() {
    let mut e = third_shock(index::AVEN_SHRINE, 0);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (18, 22));
}

/// Cabal Shrine (ODY #121): "… that player discards X cards …": two of three,
/// asked as the one the caster keeps.
#[test]
fn cabal_shrine_takes_two_cards_of_the_caster() {
    let mut e = third_shock(index::CABAL_SHRINE, 0);
    let mine = lk::cards_in_hand(&e, P0);
    let (player, hand) = lk::card_choice(&mut e);
    assert_eq!((player, hand.len()), (P1, 3), "the caster chooses");
    lk::choose(&mut e, &hand[..1]);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), mine);
    let kept = e.state().zones.list(ZoneLocation::Hand(P1));
    assert_eq!(kept, &hand[..1]);
    for &gone in &hand[1..] {
        assert_eq!(lk::zone_of(&e, gone), Zone::Graveyard);
    }
}

/// Cephalid Shrine (ODY #75): "… counter that spell unless that player pays
/// {X} …"
#[test]
fn cephalid_shrine_asks_the_caster_for_two() {
    for (pays, life) in [(false, 20), (true, 18)] {
        let mut e = third_shock(index::CEPHALID_SHRINE, 2);
        assert_eq!(lk::until_asked(&mut e), P1);
        lk::yes_no(&mut e, pays);
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P0), life, "paid: {pays}");
        assert_eq!(lk::pool_total(&e, P1), if pays { 0 } else { 2 });
    }
}

/// Dwarven Shrine (ODY #187): "… deals X damage to that player, where X is
/// twice the number of cards …"
#[test]
fn dwarven_shrine_burns_the_caster_for_four() {
    let mut e = third_shock(index::DWARVEN_SHRINE, 0);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (18, 16));
}

/// Nantuko Shrine (ODY #256): "… that player creates X 1/1 green Squirrel
/// creature tokens …"
#[test]
fn nantuko_shrine_gives_the_caster_two_squirrels() {
    let mut e = third_shock(index::NANTUKO_SHRINE, 0);
    lk::settle(&mut e);
    let squirrels = tokens_of(&e, P1);
    assert_eq!((squirrels.len(), tokens_of(&e, P0).len()), (2, 0));
    let now = e.state().object(squirrels[0]).unwrap().characteristics();
    assert_eq!((now.power, now.toughness), (Some(1), Some(1)));
    assert!(now.subtypes.contains(creature::SQUIRREL));
}

/// Cadaverous Bloom (MIR #258): "Exile a card from your hand: Add {B}{B} or
/// {G}{G}."
#[test]
fn cadaverous_bloom_turns_cards_into_two_mana() {
    let card = index::CADAVEROUS_BLOOM;
    let hand = [index::SHOCK, index::HILL_GIANT];
    let mut e = lk::game_now(SEED, &[card], &[], &hand, &[]);
    let paid = hand.map(|c| in_hand(&e, P0, c).unwrap());
    for (nth, color) in [(0, ManaColor::Black), (1, ManaColor::Green)] {
        activate(&mut e, P0, card, nth);
        lk::choose(&mut e, &[paid[nth as usize]]);
        assert!(stack_is_empty(&e), "a mana ability does not use the stack");
        assert_eq!(lk::pool_of(&e, P0, color), 2);
        assert_eq!(lk::zone_of(&e, paid[nth as usize]), Zone::Exile);
    }
}

/// Taps a land with a mana ability of its own type.
#[track_caller]
fn tap_basic(e: &mut Game, seat: PlayerId, source: ObjectId) {
    e.apply(seat, PlayerAction::ActivateManaAbility { source })
        .unwrap();
}

/// Contamination (USG #123): "If a land is tapped for mana, it produces {B}
/// instead of any other type and amount."
#[test]
fn contamination_leaves_one_black_of_every_land() {
    let board = [
        index::CONTAMINATION,
        index::FOREST,
        index::ANCIENT_TOMB,
        index::LLANOWAR_ELVES,
        index::GRIZZLY_BEARS,
    ];
    let revision = baylee_core::preset::RULES_REVISION;
    let mut e = lk::game_at_with(revision, SEED, &board, &[], &[], &[], |e| {
        // The upkeep's price: the Bears, not the Elves this test taps.
        let bears = lk::obj(e, P0, index::GRIZZLY_BEARS);
        lk::choose(e, &[bears]);
    });
    let forest = lk::obj(&e, P0, index::FOREST);
    tap_basic(&mut e, P0, forest);
    activate(&mut e, P0, index::ANCIENT_TOMB, 0);
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Black), 2, "one of each");
    assert_eq!(lk::pool_total(&e, P0), 2);
    activate(&mut e, P0, index::LLANOWAR_ELVES, 0);
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Green), 1, "no land");
}

/// Contamination: "At the beginning of your upkeep, sacrifice this enchantment
/// unless you sacrifice a creature."
#[test]
fn contamination_eats_a_creature_or_goes() {
    for pays in [true, false] {
        let elves = index::LLANOWAR_ELVES;
        let hand = [index::CONTAMINATION];
        let mut e = lk::game_now(SEED, &[elves], &[], &hand, &[]);
        let price = lk::obj(&e, P0, elves);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        lk::cast_at(&mut e, P0, index::CONTAMINATION, &[], &[]);
        let card = lk::obj(&e, P0, index::CONTAMINATION);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(e.state().turn.step, Step::Upkeep);
        assert_eq!(e.state().turn.active, P0);
        let (player, options) = lk::card_choice(&mut e);
        assert_eq!((player, options), (P0, vec![price]));
        let paid = [price];
        lk::choose(&mut e, if pays { &paid } else { &[] });
        lk::settle(&mut e);
        let (creature, enchantment) = if pays {
            (Zone::Graveyard, Zone::Battlefield)
        } else {
            (Zone::Battlefield, Zone::Graveyard)
        };
        assert_eq!(lk::zone_of(&e, price), creature);
        assert_eq!(lk::zone_of(&e, card), enchantment);
    }
}

/// Cornered Market (MMQ #14): "Players can't cast spells with the same name as
/// a nontoken permanent. Players can't play nonbasic lands with the same name
/// as a nontoken permanent."
#[test]
fn cornered_market_forbids_what_is_already_there() {
    let hand = [
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::ANCIENT_TOMB,
        index::FOREST,
    ];
    let theirs = [index::GRIZZLY_BEARS, index::ANCIENT_TOMB, index::FOREST];
    for market in [true, false] {
        let mine: &[CardIndex] = if market {
            &[index::CORNERED_MARKET]
        } else {
            &[]
        };
        let mut e = lk::game_now(SEED, mine, &theirs, &hand, &hand);
        for seat in [P0, P1] {
            if seat == P1 {
                pass_until(&mut e, |e| lk::in_own_main(e, P1));
            }
            let mana = [(ManaColor::Green, 2), (ManaColor::Red, 4)];
            lk::float(&mut e, seat, &mana);
            assert_eq!(lk::castable(&e, seat, index::GRIZZLY_BEARS), !market);
            assert!(lk::castable(&e, seat, index::HILL_GIANT));
            let Pending::Priority { legal, .. } = e.pending() else {
                panic!("priority expected, got {:?}", e.pending())
            };
            let [tomb, forest] = [index::ANCIENT_TOMB, index::FOREST]
                .map(|c| legal.lands.contains(&in_hand(&e, seat, c).unwrap()));
            assert_eq!((tomb, forest), (!market, true), "a basic land may come");
        }
    }
}

/// Says yes to the price and pays it with lands.
#[track_caller]
fn pay_with_lands(e: &mut Game, seat: PlayerId) {
    lk::yes_no(e, true);
    tap_all_mana(e, seat);
    lk::settle(e);
}

/// The mana a yes/no question asks for.
#[track_caller]
fn asked_mana(e: &Game) -> String {
    match e.pending() {
        Pending::YesNo {
            prompt: YesNoPrompt::PayMana { cost },
            ..
        } => cost.to_string(),
        Pending::YesNo {
            prompt: YesNoPrompt::PayTax { mana },
            ..
        } => format!("{{{mana}}}"),
        other => panic!("a price in mana was expected, got {other:?}"),
    }
}

/// Draco (PLS #131): "Domain — This spell costs {2} less to cast for each basic
/// land type among lands you control." and "At the beginning of your upkeep,
/// sacrifice this creature unless you pay {10}. This cost is reduced by {2} for
/// each basic land type among lands you control."
#[test]
fn draco_costs_less_by_the_domain_twice() {
    for pays in [true, false] {
        // Four types on five lands: {16} − {8}, and {10} − {8}.
        let lands = [
            index::PLAINS,
            index::ISLAND,
            index::SWAMP,
            index::FOREST,
            index::FOREST,
        ];
        let mut e = lk::game_now(SEED, &lands, &[], &[index::DRACO], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 7)]);
        assert!(!lk::castable(&e, P0, index::DRACO));
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        lk::cast_at(&mut e, P0, index::DRACO, &[], &[]);
        let draco = lk::obj(&e, P0, index::DRACO);
        assert_eq!(lk::pool_total(&e, P0), 0);
        assert_eq!(lk::until_asked(&mut e), P0);
        assert_eq!(e.state().turn.step, Step::Upkeep);
        assert_eq!(asked_mana(&e), "{2}");
        if pays {
            pay_with_lands(&mut e, P0);
            assert_eq!(lk::zone_of(&e, draco), Zone::Battlefield);
        } else {
            lk::yes_no(&mut e, false);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, draco), Zone::Graveyard);
        }
    }
}

/// `aura` on P1's Hill Giant beside four Mountains: P1 is asked for {3}{R} at
/// their upkeep, and the Giant goes when they do not pay.
#[track_caller]
fn asks_for_its_mana_cost(aura: CardIndex) {
    for pays in [true, false] {
        let theirs = [
            index::HILL_GIANT,
            index::MOUNTAIN,
            index::MOUNTAIN,
            index::MOUNTAIN,
            index::MOUNTAIN,
        ];
        let mut e = lk::game_now(SEED, &[], &theirs, &[aura], &[]);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        lk::cast_at(&mut e, P0, aura, &[giant], &[]);
        assert_eq!(lk::until_asked(&mut e), P1, "its controller pays");
        assert_eq!(e.state().turn.step, Step::Upkeep);
        assert_eq!(e.state().turn.active, P1, "at their own upkeep");
        assert_eq!(asked_mana(&e), "{3}{R}");
        if pays {
            pay_with_lands(&mut e, P1);
            assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
        } else {
            lk::yes_no(&mut e, false);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
        }
    }
}

/// Pendrell Flux (USG #87): "Enchanted creature has "At the beginning of your
/// upkeep, sacrifice this creature unless you pay its mana cost.""
#[test]
fn pendrell_flux_asks_for_the_creatures_mana_cost() {
    asks_for_its_mana_cost(index::PENDRELL_FLUX);
}

/// Essence Leak (INV #55): "As long as enchanted permanent is red or green, it
/// has "At the beginning of your upkeep, sacrifice this permanent unless you
/// pay its mana cost.""
#[test]
fn essence_leak_asks_only_a_red_or_green_permanent() {
    let card = index::ESSENCE_LEAK;
    asks_for_its_mana_cost(card);

    // A blue creature has no such ability: nobody is asked, and it stays.
    let blue = index::AIR_ELEMENTAL;
    let mut e = lk::game_now(SEED, &[], &[blue], &[card], &[]);
    let air = lk::obj(&e, P1, blue);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, P0, card, &[air], &[]);
    pass_until(&mut e, |e| lk::in_own_main(e, P1));
    assert_eq!(lk::zone_of(&e, air), Zone::Battlefield);
}

/// Sets a life total, as a board is built.
fn set_life(e: &mut Game, seat: PlayerId, life: i32) {
    let state = e.dev_state_mut(seat).expect("the harness may set up");
    state.players[usize::from(seat.get())].life = life;
    e.refresh_offer();
}

/// Lurking Evil (USG #140): "Pay half your life, rounded up: This enchantment
/// becomes a 4/4 Phyrexian Horror creature with flying."
#[test]
fn lurking_evil_wakes_for_half_the_life() {
    let card = index::LURKING_EVIL;
    let mut e = lk::game_now(SEED, &[card], &[], &[], &[]);
    let evil = lk::obj(&e, P0, card);
    set_life(&mut e, P0, 15);
    activate(&mut e, P0, card, 0);
    assert_eq!(lk::life(&e, P0), 7, "eight of fifteen, as a cost");
    lk::settle(&mut e);
    let now = e.state().object(evil).unwrap().characteristics();
    assert_eq!((now.power, now.toughness), (Some(4), Some(4)));
    assert!(now.types.contains(TypeSet::CREATURE));
    assert!(now.keywords.contains(KeywordSet::FLYING));
    assert!(now.subtypes.contains(creature::PHYREXIAN));
    assert!(now.subtypes.contains(creature::HORROR));
    // It has no duration.
    lk::next_main(&mut e, P0);
    let now = e.state().object(evil).unwrap().characteristics();
    assert_eq!(now.power, Some(4));
}

/// Murderous Betrayal (8ED #147): "{B}{B}, Pay half your life, rounded up:
/// Destroy target nonblack creature. It can't be regenerated."
#[test]
fn murderous_betrayal_kills_a_nonblack_creature_for_half_the_life() {
    let card = index::MURDEROUS_BETRAYAL;
    let theirs = [index::HILL_GIANT, index::HYPNOTIC_SPECTER];
    let mut e = lk::game_now(SEED, &[card], &theirs, &[], &[]);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    set_life(&mut e, P0, 9);
    assert!(!lk::offered(&e, card, P0, 0), "not without {{B}}{{B}}");
    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, P0, card, 0);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target choice was expected, got {:?}", e.pending())
    };
    assert_eq!(options, &[giant], "the Specter is black");
    lk::aim(&mut e, &[giant], &[]);
    assert_eq!((lk::life(&e, P0), lk::pool_total(&e, P0)), (4, 0));
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
}

/// Mundungu (VIS #132): "{T}: Counter target spell unless its controller pays
/// {1} and 1 life."
#[test]
fn mundungu_asks_for_a_mana_and_a_life() {
    let card = index::MUNDUNGU;
    for (pays, life) in [(true, [18, 19]), (false, [20, 20])] {
        let mut e = lk::game_now(SEED, &[card], &[], &[], &[index::SHOCK]);
        lk::pass_once(&mut e);
        let mana = [(ManaColor::Red, 1), (ManaColor::Colorless, 1)];
        lk::float(&mut e, P1, &mana);
        cast_with_floating(&mut e, P1, index::SHOCK);
        lk::aim(&mut e, &[], &[P0]);
        let shock = e.state().zones.list(ZoneLocation::Stack)[0];
        lk::pass_once(&mut e);
        activate(&mut e, P0, card, 0);
        lk::aim(&mut e, &[shock], &[]);
        assert_eq!(lk::until_asked(&mut e), P1, "its controller pays");
        // Both parts are in the question: nothing asks for the life later.
        let Pending::YesNo {
            prompt: YesNoPrompt::PayManaAndLife { cost, life: 1 },
            ..
        } = e.pending()
        else {
            panic!("a mana and a life are asked for: {:?}", e.pending())
        };
        assert_eq!(cost.cmc(), 1);
        lk::yes_no(&mut e, pays);
        lk::settle(&mut e);
        assert_eq!([P0, P1].map(|seat| lk::life(&e, seat)), life);
        assert_eq!(lk::pool_total(&e, P1), u64::from(!pays));
    }
}

/// Pulse of Llanowar (INV #202): "If a basic land you control is tapped for
/// mana, it produces mana of a color of your choice instead of any other type."
#[test]
fn pulse_of_llanowar_makes_a_basic_land_choose() {
    let board = [index::PULSE_OF_LLANOWAR, index::FOREST, index::ANCIENT_TOMB];
    let mut e = lk::game_now(SEED, &board, &[index::FOREST], &[], &[]);
    let forest = lk::obj(&e, P0, index::FOREST);
    tap_basic(&mut e, P0, forest);
    let Pending::ChooseColor { options, .. } = e.pending() else {
        panic!("a color was expected, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 5, "any color");
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Blue), 1);
    activate(&mut e, P0, index::ANCIENT_TOMB, 0);
    assert_eq!(lk::pool_of(&e, P0, ManaColor::Colorless), 2, "no basic");
    lk::pass_once(&mut e);
    let theirs = lk::obj(&e, P1, index::FOREST);
    tap_basic(&mut e, P1, theirs);
    assert_eq!(lk::pool_of(&e, P1, ManaColor::Green), 1, "not yours");
}

/// Tornado (ME1 #136): "{2}{G}, Pay 3 life for each velocity counter on this
/// enchantment: Destroy target permanent and put a velocity counter on this
/// enchantment. Activate only once each turn."
#[test]
fn tornado_costs_three_life_for_each_counter() {
    let card = index::TORNADO;
    let theirs = [index::FOREST, index::HILL_GIANT];
    let mut e = lk::game_now(SEED, &[index::FOREST], &theirs, &[card], &[]);
    let forest = lk::obj(&e, P1, index::FOREST);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    lk::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    lk::cast_at(&mut e, P0, card, &[], &[]);
    let tornado = lk::obj(&e, P0, card);

    lk::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    lk::use_ability(&mut e, P0, card, 1, &[forest], &[]);
    assert_eq!(lk::zone_of(&e, forest), Zone::Graveyard);
    assert_eq!(lk::life(&e, P0), 20, "no counter yet");
    assert_eq!(counters_on(&e, tornado, counters::VELOCITY), 1);
    assert!(!lk::offered(&e, card, P0, 1), "only once each turn");

    // The upkeep price of the next turn, then the second time.
    assert_eq!(lk::until_asked(&mut e), P0);
    assert_eq!(asked_mana(&e), "{G}");
    pay_with_lands(&mut e, P0);
    pass_until(&mut e, |e| lk::in_own_main(e, P0));
    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    lk::use_ability(&mut e, P0, card, 1, &[giant], &[]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(lk::life(&e, P0), 17, "one counter, three life");
    assert_eq!(counters_on(&e, tornado, counters::VELOCITY), 2);
}
