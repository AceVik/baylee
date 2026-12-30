use super::super::theirs;
use super::{game, p};
use crate::eval;
use baylee_cards_dsl::{Filter, TargetSpec};
use baylee_core::{generated::index::GRIZZLY_BEARS, ids::ObjectId};

#[test]
fn all_admitted_targeted_effects_go_through_the_offer_and_the_answer() {
    use super::{Engine, PlayerAction, RegistryLookup, preset};
    use crate::{
        choice::Pending,
        engine::testkit::{cast_from_hand, keep_mulligans, pass_until, reach_main_phase},
        zone::Zone,
    };
    use baylee_core::generated::index::{
        FOREST, GIANT_GROWTH, ISLAND, LIGHTNING_BOLT, MOUNTAIN, MURDER, PLAINS, SWAMP,
        SWORDS_TO_PLOWSHARES, UNSUMMON,
    };
    for (spell, land, destination) in [
        (GIANT_GROWTH, FOREST, Zone::Battlefield),
        (LIGHTNING_BOLT, MOUNTAIN, Zone::Graveyard),
        (MURDER, SWAMP, Zone::Graveyard),
        (SWORDS_TO_PLOWSHARES, PLAINS, Zone::Exile),
        (UNSUMMON, ISLAND, Zone::Hand),
    ] {
        let mut table = preset(0, &[GRIZZLY_BEARS, land, land, land]);
        for seat in &mut table.seats {
            for entry in &mut seat.deck {
                entry.card = spell;
            }
        }
        let mut g = Engine::new(&table, RegistryLookup).unwrap();
        keep_mulligans(&mut g);
        let me = g.state.starting_player;
        let opposite = p((me.get() + 3) % 6);
        let far = theirs(&g, opposite, GRIZZLY_BEARS);
        let near = theirs(&g, p(opposite.get() + 1), GRIZZLY_BEARS);
        reach_main_phase(&mut g, me);
        cast_from_hand(&mut g, me, spell);
        assert!(
            matches!(g.pending(),Pending::ChooseTargets{options,..} if options.contains(&near) && !options.contains(&far)),
            "{spell:?}"
        );
        let aim = |id| PlayerAction::ChooseTargets {
            objects: vec![id],
            players: vec![],
        };
        assert!(g.apply(me, aim(far)).is_err());
        g.apply(me, aim(near)).unwrap();
        pass_until(&mut g, |g| g.state.zones.stack_is_empty());
        assert_eq!(g.state.object(far).unwrap().zone, Zone::Battlefield);
        let bear = g.state.object(near).unwrap();
        assert_eq!(bear.zone, destination, "{spell:?}");
        if spell == GIANT_GROWTH {
            assert_eq!(bear.characteristics().power, Some(5));
        }
    }
}

#[test]
fn cr801_target_and_nontarget_choices_use_current_control() {
    let mut g = game(&[GRIZZLY_BEARS]);
    let far = theirs(&g, p(4), GRIZZLY_BEARS);
    let me = p(1);
    let choices = |s: &crate::state::GameState| {
        let spec = TargetSpec::Object(&Filter::Any);
        let options = eval::choice_options(&spec, s, me, ObjectId::NO_SOURCE);
        assert_eq!(
            options,
            eval::target_options(&spec, s, me, ObjectId::NO_SOURCE)
        );
        options
    };
    assert!(!choices(&g.state).contains(&far));
    assert_eq!(
        eval::target_player_options(&g.state, &TargetSpec::AnyOpponent, me),
        [p(3), p(5)]
    );
    assert_eq!(
        eval::target_player_options(&g.state, &TargetSpec::AnyTeammate, p(0)),
        [me]
    );
    g.state.object_mut(far).unwrap().set_controller(p(3));
    assert!(choices(&g.state).contains(&far));
    let mut objects = choices(&g.state);
    let mut players = eval::target_player_options(&g.state, &TargetSpec::AnyPlayer, me);
    g.state.restrict_choices(p(3), &mut objects, &mut players);
    assert_eq!(players, [p(2), p(3)]);
    assert!(objects.contains(&far));
    assert!(!objects.contains(&theirs(&g, me, GRIZZLY_BEARS)));
}

#[test]
fn cr801_the_nearest_appropriate_chooser_to_the_left_is_last_resort() {
    let g = game(&[]);
    let mut candidates = vec![p(4), p(3), p(5)];
    g.state.restrict_choosers(p(0), &mut candidates);
    assert_eq!(candidates, [p(5)]);
    let mut distant = vec![p(4), p(3)];
    g.state.restrict_choosers(p(0), &mut distant);
    assert_eq!(distant, [p(3)]);
}
