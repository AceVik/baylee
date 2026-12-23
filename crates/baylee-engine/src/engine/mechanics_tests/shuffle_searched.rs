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

/// Two of my lands and one of the opponent's, and who searches for which.
/// Nobody shuffles before the last search is over, and then only who searched
/// does, once.
#[test]
fn whoever_searched_shuffles_once_at_the_end() {
    for (mine, theirs) in [
        ([true, true], true),
        ([true, true], false),
        ([true, false], true),
        ([true, false], false),
        ([false, false], true),
        ([false, false], false),
    ] {
        let said = format!("{mine:?} {theirs}");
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
        let mut answers = [mine.to_vec(), vec![theirs]].map(Vec::into_iter);
        let seat = |player: PlayerId| usize::from(player.get());
        loop {
            walk_until(&mut engine, |e| {
                e.state().zones.stack_is_empty() || !matches!(e.pending(), Pending::Priority { .. })
            });
            let (player, answer) = match engine.pending().clone() {
                Pending::YesNo { player, .. } => {
                    let yes = answers[seat(player)].next().expect("a land of theirs");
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
        assert!(
            answers.iter_mut().all(|left| left.next().is_none()),
            "{said}"
        );
        let happened: Vec<(&str, usize)> = engine.journal().entries()[from..]
            .iter()
            .filter_map(|entry| match entry.event {
                GameEvent::LibrarySearched { player } => Some(("search", seat(player))),
                GameEvent::Shuffled { player, .. } => Some(("shuffle", seat(player))),
                _ => None,
            })
            .collect();
        let searches = [mine.iter().filter(|yes| **yes).count(), usize::from(theirs)];
        let searched = |seat: usize| vec![("search", seat); searches[seat]];
        let shuffled = (0..2)
            .filter(|&seat| searches[seat] > 0)
            .map(|seat| ("shuffle", seat));
        let mut expected = [searched(0), searched(1)].concat();
        expected.extend(shuffled);
        assert_eq!(happened, expected, "{said}");
        let lands = |seat: usize| {
            engine
                .state()
                .zones
                .list(ZoneLocation::Battlefield)
                .iter()
                .filter_map(|id| engine.state().object(*id))
                .filter(|o| {
                    o.characteristics().types.contains(TypeSet::LAND)
                        && usize::from(o.controller.get()) == seat
                })
                .count()
        };
        assert_eq!([lands(0), lands(1)], searches, "{said}");
    }
}
