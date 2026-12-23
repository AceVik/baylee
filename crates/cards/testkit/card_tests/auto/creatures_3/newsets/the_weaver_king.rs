//! The Weaver King (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P2: PlayerId = PlayerId::new(2);

fn the_weaver_king() -> CardIndex {
    card_index("ed1a6d06-436b-45c0-979c-7802246eeb9e")
}

/// Three seats, player 0 with the King; the hands are for the libraries.
fn three_seats(p1: &[CardIndex], p2: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[the_weaver_king()])
        .hand(1, p1)
        .hand(2, p2)
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && e.state().turn.phase == Phase::FirstMain
    });
    e
}

fn hit(e: &mut Engine<RegistryLookup>, defender: PlayerId) {
    let king = lk::obj(e, lk::P0, the_weaver_king());
    assert!(lk::attackers_offered(e).contains(&king));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(king, Defender::Player(defender))],
        },
    )
    .expect("the King may attack");
}

fn mill_now(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let id = lk::put_on_top(e, seat, card);
    e.dev_state_mut(seat)
        .expect("the harness may set up")
        .move_object(
            id,
            ZoneLocation::Graveyard(seat),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Effect,
        )
        .expect("a library card may be moved");
    e.refresh_offer();
    id
}

/// "They mill that many cards. Then for each opponent, put a creature card
/// from that player's graveyard that was put there from their library this
/// turn onto the battlefield under your control": one from the player who was
/// hit and one from the other, both chosen before either enters.
#[test]
fn the_weaver_king_takes_a_milled_creature_from_each_opponent() {
    let mut e = three_seats(
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::DAUTHI_SLAYER,
            index::GRAY_OGRE,
        ],
        &[index::DAUTHI_MARAUDER],
    );
    let discarded = lk::into_graveyard(&mut e, lk::P1, index::GRAY_OGRE);
    let slayer = lk::put_on_top(&mut e, lk::P1, index::DAUTHI_SLAYER);
    let kept = lk::top_of(&e, lk::P1, 2)[1];
    let bears = lk::put_on_top(&mut e, lk::P1, index::GRIZZLY_BEARS);
    let giant = lk::put_on_top(&mut e, lk::P1, index::HILL_GIANT);
    let marauder = mill_now(&mut e, P2, index::DAUTHI_MARAUDER);
    hit(&mut e, lk::P1);

    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0, "the King's controller chooses");
    assert_eq!(options.len(), 3, "three cards were milled, all creatures");
    assert!([bears, giant, slayer].iter().all(|c| options.contains(c)));
    assert!(!options.contains(&discarded), "it came from the hand");
    assert_eq!(lk::zone_of(&e, kept), Zone::Library, "the damage was 3");
    lk::choose(&mut e, &[giant]);

    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert_eq!(options, [marauder]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard, "it waits");
    lk::choose(&mut e, &[marauder]);
    lk::settle(&mut e);

    assert_eq!(on_battlefield(&e, lk::P0, index::HILL_GIANT), Some(giant));
    assert_eq!(
        on_battlefield(&e, lk::P0, index::DAUTHI_MARAUDER),
        Some(marauder)
    );
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 17);
}

/// "Put a creature card" is no "may"; an opponent without one is passed over.
#[test]
fn the_weaver_king_skips_an_opponent_without_a_milled_creature() {
    let mut e = three_seats(&[index::GRIZZLY_BEARS], &[index::HILL_GIANT]);
    let bears = lk::put_on_top(&mut e, lk::P1, index::GRIZZLY_BEARS);
    let old = lk::into_graveyard(&mut e, P2, index::HILL_GIANT);
    hit(&mut e, lk::P1);
    let (_, options) = lk::card_choice(&mut e);
    assert_eq!(options, [bears]);
    assert!(
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
            .is_err(),
        "a card has to be chosen"
    );
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(
        on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS),
        Some(bears)
    );
    assert_eq!(lk::zone_of(&e, old), Zone::Graveyard);
}

/// Shadow (CR 702.28b): only a creature with shadow blocks him.
#[test]
fn the_weaver_king_is_blocked_by_shadow_only() {
    let mut e = lk::game_now(
        SEED,
        &[the_weaver_king()],
        &[index::HILL_GIANT, index::DAUTHI_SLAYER],
        &[],
        &[],
    );
    let king = lk::obj(&e, lk::P0, the_weaver_king());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let slayer = lk::obj(&e, lk::P1, index::DAUTHI_SLAYER);
    let offer = lk::attack(&mut e, &[king]);
    assert!(lk::may_block(&offer, slayer, king));
    assert!(!lk::may_block(&offer, giant, king));
}
