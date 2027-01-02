//! Summary Dismissal names no target, so what it would take decides whether
//! it is cast.

use super::*;

/// It answers an opponent's spell, one that can't be countered as well. An
/// empty stack, a cantrip and a stack that holds this seat's own spell are
/// not worth it.
#[test]
fn summary_dismissal_waits_for_a_spell_worth_it() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut v = view(0, &[20, 20], vec![permanent(obj(9), me, 5)]);
    v.active = them;
    v.phase = baylee_view::Phase::FirstMain;
    v.seats[0].mana_pool.blue = 4;
    v.hand = vec![hand_card(1, "Summary Dismissal")];
    let pending = Pending::Priority {
        player: me,
        legal: Box::new(baylee_engine::choice::LegalActions {
            can_pass: true,
            castable: vec![obj(1)],
            ..Default::default()
        }),
    };
    let bolt = || stack_spell(6, "Lightning Bolt", them, obj(9));
    let mut firm = bolt();
    firm.keywords |= baylee_cards_dsl::KeywordSet::UNCOUNTERABLE.bits();
    for (stack, cast, why) in [
        (vec![], false, "nothing to answer"),
        (vec![bolt()], true, "a Bolt at the 5/5"),
        (vec![firm], true, "it is exiled, not countered"),
        (
            vec![stack_spell(7, "Opt", them, obj(9))],
            false,
            "a cantrip is no loss to them",
        ),
        (
            vec![bolt(), stack_spell(8, "Giant Growth", me, obj(9))],
            false,
            "this seat's own spell would go too",
        ),
    ] {
        v.stack = stack;
        baylee_client_core::test_support::project_current_targets(&mut v);
        for (name, profile) in EVERY_PROFILE {
            let expected = if cast {
                PlayerAction::CastSpell { card: obj(1) }
            } else {
                PlayerAction::PassPriority
            };
            assert_eq!(
                HeuristicAgent::new(profile).act(&v, &pending),
                expected,
                "{name}: {why}"
            );
        }
    }
}
