//! "When you cast [such a spell], exile it" (CR 112.1, 406.2), and
//! "choose an opponent with the highest number" (`PlayerFilter::Remembered`).
use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::prelude::{Trigger, spell, triggered};
use baylee_cards_dsl::{Amount, Filter, PlayerFilter, PlayerRel, SecretNumberChoice, TargetSpec};

const WATCHER: u32 = 8140;
const GAIN: u32 = 8141;
const BIDDING: u32 = 8142;

static EXILES_IT: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::ControlledByYou),
    &[Effect::exile(TargetSpec::EventObject)]
)];
static GAINS: &[AbilityDef] = &[spell!(&[Effect::gain_life(5)])];
static BIDS: &[AbilityDef] = &[spell!(&[
    Effect::SecretChooseNumbers(SecretNumberChoice {
        players: PlayerRel::EachOpponent,
        min: Amount::Fixed(0),
        max: Amount::Fixed(9),
        remember_highest: true,
        on_each: &[],
        on_highest: &[],
        on_lowest: &[],
        on_not_lowest: &[],
        on_matched: &[],
        on_unmatched: &[],
    }),
    Effect::ChoosePlayerEx {
        chooser: PlayerRel::You,
        filter: PlayerFilter::Remembered(PlayerRel::EachOpponent),
        random: false,
        remember: false,
        if_none: &[Effect::gain_life(100)],
        then: &[Effect::LoseLife {
            amount: Amount::Fixed(1),
            target: PlayerRel::Chosen,
        }],
    },
])];

fn cards() -> Vec<&'static CardDef> {
    vec![
        card(
            WATCHER,
            creature_face("Watcher", "{1}", 1, 1),
            KeywordSet::EMPTY,
            EXILES_IT,
        ),
        card(
            GAIN,
            face("Gain", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            GAINS,
        ),
        card(
            BIDDING,
            face("Bidding", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            BIDS,
        ),
    ]
}

fn cast(engine: &mut Bench, index: u32) -> ObjectId {
    let spell = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("a free sorcery");
    spell
}

/// The spell is exiled from the stack and never resolves; without the
/// trigger the same spell resolves into the graveyard. A game recorded below
/// rules revision 6 keeps the spell on the stack.
#[test]
fn an_effect_exiles_the_spell_that_triggered_it() {
    let now = baylee_core::preset::RULES_REVISION;
    for (board, revision, zone, gained) in [
        (&[WATCHER][..], now, Zone::Exile, 0),
        (&[WATCHER][..], 5, Zone::Graveyard, 5),
        (&[][..], now, Zone::Graveyard, 5),
    ] {
        let mut engine = bench_now(
            8140,
            cards(),
            [Seat::with(board).holding(&[GAIN]), Seat::default()],
        );
        engine.state.rules_revision = revision;
        to_main(&mut engine, me());
        let before = life(&engine, me());
        let gain = cast(&mut engine, GAIN);
        settle(&mut engine, me());
        assert_eq!(engine.state().object(gain).expect("the card").zone, zone);
        assert_eq!(life(&engine, me()) - before, gained);
    }
}

/// Only the players tied for the highest number may be chosen, by the
/// controller of the effect; a single one is not asked about.
#[test]
fn the_controller_chooses_among_the_players_with_the_highest_number() {
    let seat = PlayerId::new;
    for (numbers, offered, loser) in [
        ([7, 7, 2], Some(vec![seat(1), seat(2)]), seat(2)),
        ([3, 1, 8], None, seat(3)),
    ] {
        let mut engine = bench_now(
            8142,
            cards(),
            [
                Seat::default().holding(&[BIDDING]),
                Seat::default(),
                Seat::default(),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let before = life(&engine, me());
        cast(&mut engine, BIDDING);
        for (index, number) in numbers.into_iter().enumerate() {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseNumber { .. })
            });
            let Pending::ChooseNumber { player, .. } = *engine.pending() else {
                unreachable!()
            };
            assert_eq!(usize::from(player.get()), index + 1);
            engine
                .apply(player, PlayerAction::ChooseNumber(number))
                .expect("a number up to nine");
        }
        if let Pending::ChoosePlayer { player, options } = engine.pending().clone() {
            assert_eq!(player, me());
            assert_eq!(Some(options), offered);
            engine
                .apply(me(), PlayerAction::ChoosePlayer(loser))
                .expect("one of the highest");
        } else {
            assert_eq!(offered, None);
        }
        for other in 1..4 {
            let lost = i32::from(seat(other) == loser);
            assert_eq!(life(&engine, seat(other)), before - lost);
        }
        assert_eq!(life(&engine, me()), before);
    }
}
