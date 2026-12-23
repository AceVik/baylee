//! A player who can't draw more than one card each turn is not offered more
//! (CR 121.2b): "you may draw two cards", "draw up to three cards".

use super::*;
use baylee_cards_dsl::Modifier;
use baylee_cards_dsl::effect::NumberChoiceKind;

const LIMIT: u32 = 99_850;

const ONE: u32 = 0;
const TWO: u32 = 1;
const UP_TO_THREE: u32 = 2;
const THEY_MAY_DRAW_TWO: u32 = 3;
const LIFE_THEN_TWO: u32 = 4;
const MAY_DRAW_ONE: &[Effect] = &[Effect::MayDo {
    effects: &[Effect::draw(1)],
}];
const MAY_DRAW_TWO: &[Effect] = &[Effect::MayDo {
    effects: &[Effect::draw(2)],
}];
static OFFERS: &[AbilityDef] = &[
    free(MAY_DRAW_ONE, None),
    free(MAY_DRAW_TWO, None),
    free(
        &[Effect::ChooseNumberEx {
            chooser: PlayerRel::You,
            min: Amount::Fixed(0),
            max: Amount::Fixed(3),
            prompt: NumberChoiceKind::Choice,
            pay_cost: None,
            then: &[Effect::DrawCards {
                amount: Amount::ResolutionChosenNumber,
            }],
        }],
        None,
    ),
    free(
        &[Effect::MayDoFor {
            player: PlayerRel::Opponent,
            effects: &[Effect::DrawCardsFor {
                amount: Amount::Fixed(2),
                who: PlayerRel::Opponent,
            }],
        }],
        None,
    ),
    // What I choose here is to gain life; the draw is an instruction.
    free(
        &[Effect::MayDo {
            effects: &[Effect::gain_life(1), Effect::draw(2)],
        }],
        None,
    ),
];
/// "Each player can't draw more than one card each turn."
static LIMITS: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
    Filter::This,
    Modifier::DrawLimitPerTurn {
        who: PlayerRel::EachPlayer,
        limit: 1,
    }
)];

/// What the table is asked when I use offer `index` in the turn of `turn`:
/// the most that may be chosen, one for a plain "you may", nothing for no
/// question. How many cards the asked player then drew at that most.
fn offered(revision: u16, limited: bool, turn: PlayerId, index: u32) -> Option<(u32, usize)> {
    let mine: &[u32] = if limited { &[SPELL, LIMIT] } else { &[SPELL] };
    let mut engine = bench_at(
        revision,
        7730,
        vec![
            permanent("{0}", OFFERS),
            card(
                LIMIT,
                face("Limit", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                LIMITS,
            ),
        ],
        [Seat::with(mine), Seat::default()],
    );
    to_main(&mut engine, them());
    if turn == me() {
        // My second turn: the first of the game has no draw (CR 103.8a).
        to_main(&mut engine, me());
    } else {
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
        );
    }
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    activate(&mut engine, me(), source, index);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
    let hand = |engine: &Bench, seat| engine.state().zones.list(ZoneLocation::Hand(seat)).len();
    let (player, most, yes) = match *engine.pending() {
        Pending::YesNo { player, .. } => (player, 1, PlayerAction::YesNo(true)),
        Pending::ChooseNumber { player, max, .. } => (player, max, PlayerAction::ChooseNumber(max)),
        _ => return None,
    };
    let before = hand(&engine, player);
    engine.apply(player, yes).expect("an answer");
    settle(&mut engine, me());
    Some((most, hand(&engine, player) - before))
}

const NOW: u16 = baylee_core::preset::RULES_REVISION;

/// In the opponent's turn I have drawn nothing, so one card is left to me: one
/// may be chosen and two may not. In my own the one is gone.
#[test]
fn an_offer_of_more_than_the_limit_leaves_is_not_made() {
    for (index, whole) in [(ONE, 1), (TWO, 2)] {
        assert_eq!(offered(NOW, false, them(), index), Some((1, whole)));
        assert_eq!(offered(NOW, true, me(), index), None, "offer {index}");
    }
    assert_eq!(offered(NOW, true, them(), ONE), Some((1, 1)));
    assert_eq!(offered(NOW, true, them(), TWO), None);
    // The opponent has drawn nothing in my turn.
    assert_eq!(offered(NOW, false, me(), THEY_MAY_DRAW_TWO), Some((1, 2)));
    assert_eq!(offered(NOW, true, me(), THEY_MAY_DRAW_TWO), None);
}

#[test]
fn up_to_three_goes_as_high_as_the_limit_leaves() {
    assert_eq!(offered(NOW, false, them(), UP_TO_THREE), Some((3, 3)));
    assert_eq!(offered(NOW, true, them(), UP_TO_THREE), Some((1, 1)));
    assert_eq!(offered(NOW, true, me(), UP_TO_THREE), Some((0, 0)));
}

/// An instruction that follows from another choice is carried out as far as
/// the limit lets it.
#[test]
fn a_draw_that_is_not_what_is_chosen_is_offered_still() {
    assert_eq!(offered(NOW, true, them(), LIFE_THEN_TWO), Some((1, 1)));
}

/// Below rules revision 6 every one of them was asked, and drew one card at
/// most.
#[test]
fn below_revision_6_the_limit_was_not_asked_about() {
    for index in [ONE, TWO] {
        assert_eq!(offered(5, true, them(), index), Some((1, 1)));
        assert_eq!(offered(5, true, me(), index), Some((1, 0)));
    }
    assert_eq!(offered(5, true, them(), UP_TO_THREE), Some((3, 1)));
}
