//! The marks a permanent carries as the house reads them from
//! `AIProfile::PERMANENT_MARKS`, and what the generation before it keeps
//! doing.
use super::*;
use crate::worth::Origin;
use baylee_cards_dsl::{AbilityDef, Amount, Effect, Filter, ZoneRef, activated, cost};
use baylee_view::{PermanentMark, PermanentMarks};

const HARNESS: AbilityDef = activated!(cost!("{2}{B}", TapSelf), &[Effect::HarnessSource]);
const SOLVE: AbilityDef = activated!(cost!("{2}{B}", TapSelf), &[Effect::SolveSource]);
const MONSTROSITY: AbilityDef =
    activated!(cost!("{5}{G}"), &[Effect::Monstrosity(Amount::Fixed(3))]);

/// A permanent of ours that carries `marks`, on an otherwise empty board.
fn alone(marks: PermanentMarks) -> PlayerView {
    let mut object = permanent(obj(1), PlayerId::new(0), 3);
    object.marks = marks;
    view(0, &[20, 20], vec![object])
}

fn worth(profile: AIProfile, marks: PermanentMarks, ability: &AbilityDef) -> i64 {
    let v = alone(marks);
    HeuristicAgent::new(profile)
        .activation_worth(&v, Origin::of(&v, obj(1)), ability)
        .expect("an ability the house can read")
}

/// The first time is worth its price. A second time does nothing, so it costs
/// what it costs; another mark changes nothing about that.
#[test]
fn what_carries_its_mark_already_is_not_paid_for_again() {
    let now = AIProfile::EXPERT;
    let before = now.at_generation(AIProfile::RING_BEARER);
    for (ability, mark, other) in [
        (HARNESS, PermanentMark::Harnessed, PermanentMark::Monstrous),
        (SOLVE, PermanentMark::Solved, PermanentMark::Harnessed),
        (
            MONSTROSITY,
            PermanentMark::Monstrous,
            PermanentMark::Harnessed,
        ),
    ] {
        let first = worth(now, PermanentMarks::NONE, &ability);
        assert!(first > 0, "{mark:?}: {first}");
        assert_eq!(
            worth(now, PermanentMarks::NONE.with(other), &ability),
            first
        );
        let again = worth(now, PermanentMarks::NONE.with(mark), &ability);
        assert!(again < 0, "{mark:?}: {again}");
        assert_eq!(
            worth(before, PermanentMarks::NONE.with(mark), &ability),
            worth(before, PermanentMarks::NONE, &ability),
            "the generation before saw no mark"
        );
    }
}

#[test]
fn a_filter_that_asks_for_a_mark_is_answered() {
    let filters = [
        (Filter::Monstrous, PermanentMark::Monstrous),
        (Filter::Renowned, PermanentMark::Renowned),
        (Filter::Saddled, PermanentMark::Saddled),
        (Filter::Solved, PermanentMark::Solved),
        (Filter::Goaded, PermanentMark::Goaded),
    ];
    for (filter, mark) in &filters {
        let before = AIProfile::EXPERT.at_generation(match mark {
            PermanentMark::Goaded => AIProfile::PERMANENT_MARKS,
            _ => AIProfile::RING_BEARER,
        });
        for carried in PermanentMark::ALL {
            let v = alone(PermanentMarks::NONE.with(carried));
            let read = |profile| {
                HeuristicAgent::new(profile).filter_matches(
                    filter,
                    &v,
                    &v.battlefield[0],
                    ZoneRef::Battlefield,
                    None,
                )
            };
            assert_eq!(read(AIProfile::EXPERT), Some(carried == *mark));
            assert_eq!(read(before), None);
        }
    }
}

/// Issue #559: the command zone ends a return that costs nothing. Without one
/// it is where a commander is cast from again.
#[test]
fn a_commander_that_returns_by_itself_stays_in_exile() {
    let card = obj(1);
    let question = Pending::YesNo {
        player: PlayerId::new(0),
        prompt: YesNoPrompt::CommanderZone { card },
        source: None,
    };
    for (marks, generation, home) in [
        (PermanentMark::Returning, AIProfile::GENERATION, false),
        (PermanentMark::Returning, AIProfile::PERMANENT_MARKS, true),
        (PermanentMark::Goaded, AIProfile::GENERATION, true),
    ] {
        let mut commander = permanent(card, PlayerId::new(0), 3);
        commander.marks = PermanentMarks::NONE.with(marks);
        let mut v = view(0, &[40, 40], vec![]);
        v.exile[0].push(commander);
        let answer =
            HeuristicAgent::new(AIProfile::EXPERT.at_generation(generation)).act(&v, &question);
        assert_eq!(answer, PlayerAction::YesNo(home), "{marks:?}, {generation}");
    }
}
