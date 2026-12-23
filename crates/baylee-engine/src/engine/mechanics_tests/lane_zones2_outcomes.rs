//! What the cards of a look are good for once they have gone where they go.
use super::*;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Filter, PeekPickDest, PeekRestDest, PlayCostMode, PlayCount,
    PlaySource, PlayerFilter, PlayerRel, ZoneRef,
};
use baylee_core::color::{Color, ColorSet};

const GRIND: u32 = 8805;
const TASTE: u32 = 8806;
const FIND: u32 = 8807;
const LURE: u32 = 8808;
const GLOW: u32 = 8809;
const TWIN: u32 = 8810;
const GIANT: u32 = 8811;
const FIELD: u32 = 8812;
const SPARK: u32 = 8813;

const fn choice(
    chooser: PlayerRel,
    filter: &'static Filter,
    count: u8,
    (movement, not_chosen_movement): (ChooseMove, ChooseMove),
) -> Effect {
    Effect::ChooseCardEx {
        chooser,
        zone: ChooseZone::Remembered,
        filter,
        min: count,
        max: Amount::Fixed(count as u32),
        reveal_chosen: false,
        movement,
        not_chosen_movement,
        then: &[],
        for_unchosen: &[],
    }
}

const fn turned_over(count: u32, public: bool) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(count),
        reveal_all: public,
        reveal_chosen: false,
        filter: &Filter::Any,
        min_pick: 0,
        max_pick: 0,
        picked: PeekPickDest::StayOnTop,
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    }
}

const fn cast(controller: PlayerRel, filter: &'static Filter) -> Effect {
    Effect::Play {
        source: PlaySource::Remembered,
        filter,
        controller,
        count: PlayCount::One,
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: false,
        exile_instead_of_graveyard: false,
        optional: true,
    }
}

static LEFT: Filter = Filter::InZone(ZoneRef::Library);
static EXILED: Filter = Filter::InZone(ZoneRef::Exile);
const RED: Amount = Amount::RememberedManaSymbols(ColorSet::of(Color::Red));

/// "Reveal the top three cards of your library. For each red mana symbol in
/// the mana costs of the revealed cards, target opponent mills a card. Then
/// put the cards you revealed this way on the bottom …"
static GRINDING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[turned_over(3, true)],
        then: &[
            Effect::Mill {
                amount: RED,
                target: PlayerRel::Chosen,
            },
            choice(
                PlayerRel::You,
                &LEFT,
                0,
                (ChooseMove::None, ChooseMove::BottomOfLibraryRandom),
            ),
        ],
    }],
    Some(TargetReq::one(TargetSpec::Player(PlayerRel::Opponent))),
)];

/// "Reveal any number of cards in your hand. You gain 1 life for each red
/// mana symbol in those cards' mana costs."
static GLOWING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::RevealFromHand {
            who: PlayerRel::You,
            filter: &Filter::Any,
            min: 0,
            max: Amount::Fixed(u32::MAX),
            if_revealed: &[],
        }],
        then: &[Effect::GainLife { amount: RED }],
    }],
    None,
)];

static BURIED: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::InZone(ZoneRef::Graveyard),
    Filter::IsRemembered,
]);
/// "Look at the top three cards of your library. Put one of them into your
/// hand and the rest into your graveyard. You gain life equal to the greatest
/// power among creature cards put into your graveyard this way."
static TASTING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[turned_over(3, false)],
        then: &[
            choice(
                PlayerRel::You,
                &LEFT,
                1,
                (ChooseMove::Hand, ChooseMove::None),
            ),
            Effect::CaptureAffected {
                first: &[choice(
                    PlayerRel::You,
                    &LEFT,
                    0,
                    (ChooseMove::None, ChooseMove::Graveyard),
                )],
                then: &[Effect::GainLife {
                    amount: Amount::GreatestPowerAmong(&BURIED),
                }],
            },
        ],
    }],
    None,
)];

static CHEAP: Filter = Filter::And(&[Filter::INSTANT, Filter::CmcAtMost(2)]);
/// "Look at the top three cards of your library. Exile one of them face down
/// and put the rest on the bottom … You may cast the exiled card without
/// paying its mana cost if it's an instant spell with mana value 2 or less.
/// If you don't, put that card into your hand."
static FINDING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(3),
            reveal_all: false,
            reveal_chosen: false,
            filter: &Filter::Any,
            min_pick: 1,
            max_pick: 1,
            picked: PeekPickDest::ExileFaceDown {
                seen_by: Some(PlayerRel::You),
            },
            rest: PeekRestDest::BottomOfLibrary { random: true },
            if_picked: &[],
        }],
        then: &[
            cast(PlayerRel::You, &CHEAP),
            choice(
                PlayerRel::You,
                &EXILED,
                0,
                (ChooseMove::None, ChooseMove::Hand),
            ),
        ],
    }],
    None,
)];

/// "Reveal the top three cards of your library. An opponent exiles a nonland
/// card from among them, then you put the rest into your hand. That opponent
/// may cast the exiled card without paying its mana cost."
static LURING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[turned_over(3, true)],
        then: &[Effect::ChoosePlayerEx {
            chooser: PlayerRel::You,
            filter: PlayerFilter::Among(PlayerRel::EachOpponent),
            random: false,
            remember: false,
            if_none: &[],
            then: &[Effect::CaptureAffected {
                first: &[
                    choice(
                        PlayerRel::Chosen,
                        &Filter::NONLAND,
                        1,
                        (ChooseMove::Exile, ChooseMove::None),
                    ),
                    choice(
                        PlayerRel::You,
                        &LEFT,
                        0,
                        (ChooseMove::None, ChooseMove::Hand),
                    ),
                ],
                then: &[cast(
                    PlayerRel::Chosen,
                    &Filter::And(&[Filter::NONLAND, Filter::InZone(ZoneRef::Exile)]),
                )],
            }],
        }],
    }],
    None,
)];

/// A game in my main phase with `top` on my library, the first at the top.
fn table(source: u32, top: &[u32]) -> (Bench, ObjectId, Vec<ObjectId>) {
    let sign = |index, name, abilities| {
        let front = face(name, "{0}", TypeSet::ENCHANTMENT);
        card(index, front, KeywordSet::EMPTY, abilities)
    };
    let plain = |index, front| card(index, front, KeywordSet::EMPTY, &[]);
    let cards = vec![
        sign(GRIND, "Grind", GRINDING),
        sign(TASTE, "Taste", TASTING),
        sign(FIND, "Find", FINDING),
        sign(LURE, "Lure", LURING),
        sign(GLOW, "Glow", GLOWING),
        plain(TWIN, creature_face("Twin", "{1}{R/W}{R}", 2, 2)),
        plain(GIANT, creature_face("Giant", "{4}{G}", 5, 5)),
        plain(FIELD, face("Field", "", TypeSet::LAND)),
        plain(SPARK, face("Spark", "{1}{R}", TypeSet::INSTANT)),
    ];
    let seats = [Seat::with(&[source]).holding(top), Seat::default()];
    let mut e = bench_now(u64::from(source), cards, seats);
    to_main(&mut e, me());
    let mut deck = Vec::new();
    for &index in top.iter().rev() {
        let id = objects(&e, ZoneLocation::Hand(me()), index)[0];
        e.state
            .move_object(
                id,
                ZoneLocation::Library(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        deck.insert(0, id);
    }
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source, deck)
}

fn zones(e: &Bench, cards: &[ObjectId]) -> Vec<Zone> {
    let zone = |&id: &ObjectId| e.state().object(id).unwrap().zone;
    cards.iter().map(zone).collect()
}

#[track_caller]
fn answer(e: &mut Bench, seat: PlayerId, objects: &[ObjectId]) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let objects = objects.to_vec();
    e.apply(seat, PlayerAction::ChooseObjects { objects })
        .unwrap();
}

/// {1}{R/W}{R} holds two red symbols, {1}{R} one, and generic mana none (CR
/// 107.4e).
#[test]
fn red_symbols_among_the_cards_shown_mill() {
    let (mut e, source, deck) = table(GRIND, &[TWIN, GIANT, SPARK]);
    let theirs = ZoneLocation::Graveyard(them());
    assert!(e.state().zones.list(theirs).is_empty());
    activate(&mut e, me(), source, 0);
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        let players = vec![them()];
        let objects = vec![];
        e.apply(me(), PlayerAction::ChooseTargets { objects, players })
            .unwrap();
    }
    settle(&mut e, me());
    assert_eq!(e.state().zones.list(theirs).len(), 3);
    assert_eq!(zones(&e, &deck), [Zone::Library; 3]);
    let library = e.state().zones.list(ZoneLocation::Library(me()));
    assert!(deck.iter().all(|card| library[..3].contains(card)));
}

#[test]
fn red_symbols_among_the_cards_revealed_give_life() {
    let (mut e, source, deck) = table(GLOW, &[TWIN, SPARK, GIANT]);
    for &card in &deck {
        let hand = ZoneLocation::Hand(me());
        let cause = crate::event::Cause::Effect;
        e.state
            .move_object(card, hand, ZonePosition::Top, cause)
            .unwrap();
    }
    for (shown, life_gained) in [(vec![deck[0], deck[2]], 2), (vec![], 0)] {
        let before = life(&e, me());
        activate(&mut e, me(), source, 0);
        answer(&mut e, me(), &shown);
        settle(&mut e, me());
        assert_eq!(life(&e, me()), before + life_gained);
    }
}

/// Only what was put into the graveyard this way counts, not a stronger
/// creature that lay there before.
#[test]
fn the_greatest_power_put_into_the_graveyard_gives_life() {
    let (mut e, source, deck) = table(TASTE, &[GIANT, TWIN, FIELD]);
    let before = life(&e, me());
    activate(&mut e, me(), source, 0);
    answer(&mut e, me(), &deck[2..]);
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &deck),
        [Zone::Graveyard, Zone::Graveyard, Zone::Hand]
    );
    assert_eq!(life(&e, me()), before + 5);
    let (mut e, source, deck) = table(TASTE, &[GIANT, TWIN, FIELD]);
    activate(&mut e, me(), source, 0);
    answer(&mut e, me(), &deck[..1]);
    settle(&mut e, me());
    assert_eq!(life(&e, me()), before + 2, "the Giant is in the hand");
}

#[test]
fn a_cheap_instant_is_cast_and_another_card_is_kept() {
    for (pick, casts) in [(0, true), (0, false), (1, false)] {
        let (mut e, source, deck) = table(FIND, &[SPARK, GIANT, FIELD]);
        activate(&mut e, me(), source, 0);
        answer(&mut e, me(), &[deck[pick]]);
        let mut offered = false;
        for _ in 0..20 {
            match e.pending().clone() {
                Pending::YesNo { player, .. } => {
                    offered = true;
                    e.apply(player, PlayerAction::YesNo(casts)).unwrap();
                }
                Pending::ChooseCards {
                    player, options, ..
                } => {
                    offered = true;
                    assert_eq!(options, [deck[pick]]);
                    let objects = if casts { options } else { vec![] };
                    e.apply(player, PlayerAction::ChooseObjects { objects })
                        .unwrap();
                }
                _ => break,
            }
        }
        assert_eq!(offered, pick == 0, "a creature is not offered");
        settle(&mut e, me());
        let expected = if casts { Zone::Graveyard } else { Zone::Hand };
        assert_eq!(e.state().object(deck[pick]).unwrap().zone, expected);
    }
}

/// The opponent takes a card and casts it, and the rest is yours.
#[test]
fn an_opponent_casts_what_they_took() {
    let (mut e, source, deck) = table(LURE, &[FIELD, GIANT, TWIN]);
    activate(&mut e, me(), source, 0);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, options), (them(), deck[1..].to_vec()));
    answer(&mut e, them(), &deck[1..2]);
    for _ in 0..20 {
        match e.pending().clone() {
            Pending::YesNo { player, .. } => {
                assert_eq!(player, them());
                e.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                assert_eq!((player, &options), (them(), &deck[1..2].to_vec()));
                e.apply(player, PlayerAction::ChooseObjects { objects: options })
                    .unwrap();
            }
            _ => break,
        }
    }
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &deck),
        [Zone::Hand, Zone::Battlefield, Zone::Hand]
    );
    assert_eq!(e.state().object(deck[1]).unwrap().controller, them());
}
