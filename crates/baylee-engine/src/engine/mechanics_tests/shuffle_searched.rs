//! `Effect::ShuffleSearched`: "for each land sacrificed this way, its
//! controller may search their library …. Then each player who searched their
//! library this way shuffles."

use super::*;
use crate::event::GameEvent;
use baylee_cards_dsl::{Filter, PlayerRel};

const STORM: u32 = 99_758;
const WASTE: u32 = 99_759;

static WASTES: Filter = Filter::And(&[Filter::LAND, Filter::Not(&Filter::BASIC_LAND)]);
static STORMS: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::SacrificeAll { filter: &WASTES }],
        then: &[
            Effect::ForEachRemembered {
                filter: &Filter::LAND,
                effects: &[Effect::OptionalBasicLandSearchFor {
                    player: PlayerRel::EventPlayer,
                }],
            },
            Effect::ShuffleSearched,
        ],
    }],
    None,
)];

/// Two of my lands and one of the opponent's: I search as often as `mine`
/// says and they do not. Nobody shuffles before the last search is over, and
/// then only who searched does, once.
#[test]
fn whoever_searched_shuffles_once_at_the_end() {
    for mine in [[true, true], [true, false], [false, false]] {
        let cards = vec![
            card(
                STORM,
                face("Storm", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                STORMS,
            ),
            card(
                WASTE,
                face("Waste", "", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
        ];
        let seats = [Seat::with(&[STORM, WASTE, WASTE]), Seat::with(&[WASTE])];
        let mut engine = bench(746, cards, seats);
        to_main(&mut engine, me());
        let from = engine.journal().entries().len();
        let storm = the(&engine, ZoneLocation::Battlefield, STORM);
        activate(&mut engine, me(), storm, 0);
        let mut answers = mine.into_iter();
        loop {
            walk_until(&mut engine, |e| {
                e.state().zones.stack_is_empty() || !matches!(e.pending(), Pending::Priority { .. })
            });
            let (player, answer) = match engine.pending().clone() {
                Pending::YesNo { player, .. } => {
                    let yes = player == me() && answers.next().expect("two lands of mine");
                    (player, PlayerAction::YesNo(yes))
                }
                Pending::ChooseCards {
                    player, options, ..
                } => (
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![options[0]],
                    },
                ),
                _ => break,
            };
            engine.apply(player, answer).expect("an answer");
        }
        assert_eq!(answers.next(), None, "asked for each land");
        let happened: Vec<&str> = engine.journal().entries()[from..]
            .iter()
            .filter_map(|entry| match entry.event {
                GameEvent::LibrarySearched { player } if player == me() => Some("search"),
                GameEvent::Shuffled { player, .. } if player == me() => Some("shuffle"),
                GameEvent::LibrarySearched { .. } | GameEvent::Shuffled { .. } => Some("theirs"),
                _ => None,
            })
            .collect();
        let searches = mine.iter().filter(|yes| **yes).count();
        let mut expected = vec!["search"; searches];
        if searches > 0 {
            expected.push("shuffle");
        }
        assert_eq!(happened, expected, "{mine:?}");
        let lands = engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter_map(|id| engine.state().object(*id))
            .filter(|o| o.characteristics().types.contains(TypeSet::LAND))
            .count();
        assert_eq!(lands, searches, "{mine:?}");
    }
}
