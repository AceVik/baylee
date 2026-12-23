//! Cards fetched from outside the game, every card of one name exiled, and
//! searches each player may make. Below rules revision 6 the wishes and the
//! searches were stubs, and the five cards that exile by name took their
//! target alone.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// The five kinds of card outside the game.
const OUTSIDE: [CardIndex; 5] = [
    index::DIVINATION,
    index::LIGHTNING_BOLT,
    index::GRIZZLY_BEARS,
    index::DRIFTING_MEADOW,
    index::ROD_OF_RUIN,
];

/// Player 0 resolves `wish` with [`OUTSIDE`] outside the game, up to its
/// question.
#[track_caller]
fn wishes(revision: u16, wish: CardIndex, color: ManaColor) -> Game {
    let mut e = Duel::new(SEED, forest())
        .hand(0, &[wish])
        .sideboard(0, &OUTSIDE)
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    lk::float(&mut e, P0, &[(color, 5)]);
    cast_with_floating(&mut e, P0, wish);
    pass_until(&mut e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e
}

/// "You may reveal a sorcery card you own from outside the game and put it into
/// your hand. Exile Burning Wish" (JUD #83), and the same for an instant card
/// (Cunning Wish, JUD #37), an artifact or enchantment card (Golden Wish,
/// JUD #11), a creature or land card (Living Wish, JUD #124) and any card (Death
/// Wish, JUD #64), which costs half the life, rounded up.
#[test]
fn each_wish_finds_its_kind_of_card() {
    let [divination, bolt, bears, meadow, rod] = OUTSIDE;
    for (wish, color, finds) in [
        (index::BURNING_WISH, ManaColor::Red, vec![divination]),
        (index::CUNNING_WISH, ManaColor::Blue, vec![bolt]),
        (index::GOLDEN_WISH, ManaColor::White, vec![rod]),
        (index::LIVING_WISH, ManaColor::Green, vec![bears, meadow]),
        (index::DEATH_WISH, ManaColor::Black, OUTSIDE.to_vec()),
    ] {
        let mut e = wishes(RULES_REVISION, wish, color);
        let Pending::ChooseCards {
            options, min, max, ..
        } = e.pending().clone()
        else {
            panic!("a card from outside the game, got {:?}", e.pending());
        };
        assert_eq!((min, max), (0, 1), "you may");
        let card = |id: ObjectId| e.state().object(id).unwrap().card.unwrap().index;
        let mut offered: Vec<_> = options.iter().map(|id| card(*id)).collect();
        let mut wanted = finds.clone();
        offered.sort_unstable();
        wanted.sort_unstable();
        assert_eq!(offered, wanted);
        lk::choose(&mut e, &options[..1]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, options[0]), Zone::Hand);
        let exile = e.state().zones.list(ZoneLocation::Exile(P0));
        assert_eq!(exile.len(), 1, "the Wish itself");
        let paid = if wish == index::DEATH_WISH { 10 } else { 0 };
        assert_eq!(lk::life(&e, P0), 20 - paid);

        let before = wishes(5, wish, color);
        assert!(stack_is_empty(&before), "a stub asks nothing");
    }
}

/// Puts player 1's copies of `card` where they are looked for: one stays in
/// hand, one lies in the graveyard and one on top of the library.
fn spread(e: &mut Game, card: CardIndex) -> [ObjectId; 3] {
    let buried = lk::into_graveyard(e, P1, card);
    let tucked = lk::put_on_top(e, P1, card);
    [in_hand(e, P1, card).unwrap(), buried, tucked]
}

/// Lets the stack resolve, exiling everything offered, and checks who asked.
#[track_caller]
fn exile_all(e: &mut Game) {
    pass_until(e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
    });
    if let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    {
        assert_eq!(player, P0, "the caster searches");
        lk::choose(e, &options);
    }
    lk::settle(e);
}

/// Eradicate (UDS #59) for a nonblack creature, Scour (UDS #20) for an
/// enchantment, Sowing Salt (UDS #98) for a nonbasic land and Splinter (UDS
/// #121) for an artifact: "Exile target … Search its controller's graveyard,
/// hand, and library for all cards with the same name as that … and exile them.
/// Then that player shuffles."
#[test]
fn every_card_with_the_name_of_the_target_is_exiled() {
    for (spell, color, card) in [
        (index::ERADICATE, ManaColor::Black, index::GRIZZLY_BEARS),
        (index::SCOUR, ManaColor::White, index::GLORIOUS_ANTHEM),
        (index::SOWING_SALT, ManaColor::Red, index::DRIFTING_MEADOW),
        (index::SPLINTER, ManaColor::Green, index::ROD_OF_RUIN),
    ] {
        for revision in [5, RULES_REVISION] {
            let hand = [card, card, card, index::LIGHTNING_BOLT];
            let mut e = lk::game_at(revision, SEED, &[], &[card], &[spell], &hand);
            let target = lk::obj(&e, P1, card);
            let others = spread(&mut e, card);
            lk::float(&mut e, P0, &[(color, 4)]);
            cast_with_floating(&mut e, P0, spell);
            lk::aim(&mut e, &[target], &[]);
            exile_all(&mut e);
            assert_eq!(lk::zone_of(&e, target), Zone::Exile);
            for other in others {
                let gone = lk::zone_of(&e, other) == Zone::Exile;
                assert_eq!(gone, revision > 5, "revision {revision}");
            }
            assert!(in_hand(&e, P1, index::LIGHTNING_BOLT).is_some());
        }
    }
}

/// Quash (UDS #42): "Counter target instant or sorcery spell. Search its
/// controller's graveyard, hand, and library for all cards with the same name as
/// that spell and exile them. Then that player shuffles."
#[test]
fn quash_exiles_the_countered_spell_and_its_namesakes() {
    let bolt = index::LIGHTNING_BOLT;
    for revision in [5, RULES_REVISION] {
        let hand = [bolt, bolt, bolt, bolt, index::GRIZZLY_BEARS];
        let mut e = lk::game_at(revision, SEED, &[], &[], &[index::QUASH], &hand);
        let spell = in_hand(&e, P1, bolt).unwrap();
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P1, bolt);
        lk::aim(&mut e, &[], &[P0]);
        let others = spread(&mut e, bolt);
        lk::pass_once(&mut e);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, P0, index::QUASH);
        lk::aim(&mut e, &[spell], &[]);
        exile_all(&mut e);
        assert_eq!(lk::life(&e, P0), 20, "countered");
        for card in [spell, others[0], others[1], others[2]] {
            let gone = lk::zone_of(&e, card) == Zone::Exile;
            assert_eq!(gone, revision > 5, "revision {revision}");
        }
        assert!(in_hand(&e, P1, index::GRIZZLY_BEARS).is_some());
    }
}

/// Casts `spell` for player 0 with X, up to the first question of its
/// resolution.
#[track_caller]
fn cast_for_x(e: &mut Game, spell: CardIndex, x: u32) {
    lk::float(e, P0, &[(ManaColor::Green, x + 2)]);
    cast_with_floating(e, P0, spell);
    if matches!(e.pending(), Pending::ChooseNumber { .. }) {
        e.apply(P0, PlayerAction::ChooseNumber(x)).unwrap();
    }
    for _ in 0..2 {
        if matches!(e.pending(), Pending::Priority { .. }) {
            lk::pass_once(e);
        }
    }
}

/// Answers "may search" for `seat`.
#[track_caller]
fn may_search(e: &mut Game, seat: PlayerId, yes: bool) {
    let Pending::YesNo { player, .. } = *e.pending() else {
        panic!("whether to search, got {:?}", e.pending());
    };
    assert_eq!(player, seat);
    e.apply(seat, PlayerAction::YesNo(yes)).unwrap();
}

/// Takes what `seat` searches for.
#[track_caller]
fn takes(e: &mut Game, seat: PlayerId, cards: &[ObjectId]) {
    let (player, options) = lk::card_choice(e);
    assert_eq!(player, seat);
    assert!(cards.iter().all(|card| options.contains(card)));
    lk::choose(e, cards);
}

/// New Frontiers (ODY #258): "Each player may search their library for up to X
/// basic land cards and put them onto the battlefield tapped. Then each player
/// who searched their library this way shuffles." The first player finds two,
/// the second does not search.
#[test]
fn new_frontiers_asks_each_player_and_finds_x_lands() {
    let mut e = lk::game_now(SEED, &[], &[], &[index::NEW_FRONTIERS], &[]);
    cast_for_x(&mut e, index::NEW_FRONTIERS, 2);
    may_search(&mut e, P0, true);
    may_search(&mut e, P1, false);
    let lands = lk::top_of(&e, P0, 2);
    let theirs = lk::top_of(&e, P1, 60);
    takes(&mut e, P0, &lands);
    lk::settle(&mut e);
    let battlefield = e.state().zones.list(ZoneLocation::Battlefield);
    assert_eq!(battlefield.len(), 2);
    for land in lands {
        assert_eq!(lk::zone_of(&e, land), Zone::Battlefield);
        assert!(lk::tapped(&e, land));
    }
    assert_eq!(lk::top_of(&e, P1, 60), theirs, "not searched, not shuffled");
}

/// Weird Harvest (USG #282): "Each player may search their library for up to X
/// creature cards, reveal those cards, put them into their hand, then shuffle."
#[test]
fn weird_harvest_brings_each_player_their_creature() {
    let bears = [index::GRIZZLY_BEARS];
    let hand = [index::WEIRD_HARVEST, index::GRIZZLY_BEARS];
    let mut e = lk::game_now(SEED, &[], &[], &hand, &bears);
    let mine = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let theirs = lk::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
    cast_for_x(&mut e, index::WEIRD_HARVEST, 1);
    may_search(&mut e, P0, true);
    may_search(&mut e, P1, true);
    takes(&mut e, P0, &[mine]);
    takes(&mut e, P1, &[theirs]);
    lk::settle(&mut e);
    for card in [mine, theirs] {
        assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    }
}
