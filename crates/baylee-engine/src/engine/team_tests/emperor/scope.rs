use super::super::{
    star::{resolve_as, rule},
    theirs,
};
use super::{Engine, RegistryLookup, game, p, preset};
use crate::prevention::{Shield, ShieldKind, Shielded};
use crate::zone::{ZoneLocation, ZonePosition};
use crate::{
    eval,
    event::{Cause, DamageTarget},
    state::ReplacementEntry,
};
use baylee_cards_dsl::{
    Amount, Condition, Effect, Filter, Modifier, PlayerRel, ReplacementRule, ZoneSel,
};
use baylee_core::{
    generated::index::{GRIZZLY_BEARS, KARN_THE_GREAT_CREATOR, SOUL_WARDEN},
    ids::SeatSet,
};

#[test]
fn setup_names_an_unverified_card() {
    let error = Engine::new(&preset(4, &[KARN_THE_GREAT_CREATOR]), RegistryLookup)
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("Karn, the Great Creator"), "{error}");
}

#[test]
fn cr801_12_only_reachable_worlds_compete() {
    use crate::object::ObjectKind;
    use baylee_core::types::{SupertypeSet, TypeSet};
    let mut g = game(&[]);
    let name = g.state.names.intern("World");
    let [a, b, c] = [(0, 1), (3, 2), (5, 3)].map(|(seat, stamp)| {
        let id = g.state.create_bare(
            p(seat),
            ObjectKind::Permanent,
            name,
            ZoneLocation::Battlefield,
        );
        let obj = g.state.object_mut(id).unwrap();
        obj.timestamp = stamp;
        obj.base_mut().types = TypeSet::ENCHANTMENT;
        obj.base_mut().supertypes = SupertypeSet::WORLD;
        id
    });
    g.state.invalidate_projections();
    crate::sba::run(&mut g.state, &RegistryLookup);
    // A bare object with no card behind it disappears in the graveyard.
    assert!(
        g.state
            .object(a)
            .is_none_or(|o| o.zone != crate::zone::Zone::Battlefield)
    );
    for world in [b, c] {
        assert_eq!(
            g.state.object(world).unwrap().zone,
            crate::zone::Zone::Battlefield
        );
    }
}

#[test]
fn cr801_10_and_11_count_and_affect_only_within_reach() {
    let mut g = game(&[GRIZZLY_BEARS]);
    let source = theirs(&g, p(0), GRIZZLY_BEARS);
    assert_eq!(
        eval::amount(
            &Amount::CountOf {
                filter: &Filter::CREATURE,
                zone: ZoneSel::Battlefield
            },
            &g.state,
            p(0),
            source,
            None
        ),
        3
    );
    assert_eq!(
        eval::players(PlayerRel::EachOpponent, &g.state, p(1)).unwrap(),
        [p(3), p(5)]
    );
    g.state.players[4].life = 99;
    assert!(
        !eval::players(PlayerRel::MostLifeOrTied, &g.state, p(0))
            .unwrap()
            .contains(&p(4))
    );
    let condition = Condition::OpponentControlCount(&Filter::CREATURE, 1);
    assert!(eval::condition_holds(&g.state, p(0), source, condition));
    resolve_as(
        &mut g,
        p(0),
        vec![
            Effect::LoseLife {
                amount: Amount::Fixed(2),
                target: PlayerRel::EachPlayer,
            },
            Effect::DestroyAll {
                filter: &Filter::CREATURE,
                no_regen: true,
            },
        ],
    );
    assert!(!eval::condition_holds(&g.state, p(0), source, condition));
    for (i, life) in [18, 18, 20, 20, 99, 18].into_iter().enumerate() {
        assert_eq!(g.state.players[i].life, life);
    }
}

#[test]
fn cr801_7_entering_creatures_are_seen_from_the_trigger_controller() {
    let mut g = game(&[GRIZZLY_BEARS, SOUL_WARDEN]);
    let bear = theirs(&g, p(0), GRIZZLY_BEARS);
    let seq = g.state.journal.last_seq();
    for zone in [ZoneLocation::Hand(p(0)), ZoneLocation::Battlefield] {
        g.state
            .move_object(bear, zone, ZonePosition::Top, Cause::Effect)
            .unwrap();
    }
    let got: SeatSet = crate::trigger::collect(&g.state, &RegistryLookup, seq)
        .iter()
        .map(|t| t.controller)
        .collect();
    assert_eq!(got, [0, 1, 4, 5].map(p).into_iter().collect());
}

#[test]
fn cr801_11_continuous_effects_and_replacements() {
    let mut g = game(&[GRIZZLY_BEARS]);
    rule(&mut g, p(0), Modifier::ModifyPT(1, 1));
    g.state.refresh_characteristics();
    let source = theirs(&g, p(0), GRIZZLY_BEARS);
    g.state.replacement_rules.push(ReplacementEntry {
        source,
        controller: p(0),
        rule: ReplacementRule::DoubleCounterPlacement {
            object_filter: &Filter::CREATURE,
        },
    });
    for i in 0..6 {
        let id = theirs(&g, p(i), GRIZZLY_BEARS);
        let near = matches!(i, 0 | 1 | 5);
        assert_eq!(
            crate::layers::recompute(&g.state, g.state.object(id).unwrap())
                .characteristics
                .power,
            Some(if near { 3 } else { 2 })
        );
        assert_eq!(
            crate::replacement::counter_multiplier(&g.state, id),
            if near { 2 } else { 1 }
        );
    }
}

#[test]
fn cr801_13_a_named_endpoint_alone_must_be_in_range() {
    let g = game(&[GRIZZLY_BEARS]);
    let from = Shield {
        protects: Shielded::Everything,
        kind: ShieldKind::AllMatching {
            sources: &Filter::CREATURE,
            combat_only: false,
            chosen_color: None,
            chosen_subtype: None,
            text: crate::text_changes::TextChangeMap::IDENTITY,
            this: theirs(&g, p(0), GRIZZLY_BEARS),
        },
        controller: p(0),
    };
    for (source, recipient) in [(1, 3), (3, 5), (1, 5), (3, 4)] {
        let target = DamageTarget::Player(p(recipient));
        let to = Shield {
            protects: Shielded::Player(p(recipient)),
            kind: ShieldKind::Next(2),
            controller: p(0),
        };
        let both = Shield {
            protects: to.protects,
            ..from
        };
        assert_eq!(from.in_range(&g.state, p(source), target), source == 1);
        assert_eq!(to.in_range(&g.state, p(source), target), recipient == 5);
        assert_eq!(
            both.in_range(&g.state, p(source), target),
            source == 1 && recipient == 5
        );
    }
}

#[test]
fn cr801_13_unspecified_shield_requires_both_ends_in_reach() {
    let mut g = game(&[GRIZZLY_BEARS]);
    g.state.shields.push(Shield {
        protects: Shielded::Everything,
        kind: ShieldKind::AllCombat,
        controller: p(0),
    });
    for (from, to, amount) in [(0, 5, 0), (0, 3, 2), (4, 5, 2)] {
        let source = theirs(&g, p(from), GRIZZLY_BEARS);
        let mut work = crate::damage::DamageWork::new(
            &mut g.state,
            vec![crate::damage::Assignment {
                source,
                source_version: None,
                recipient: DamageTarget::Player(p(to)),
                amount: 2,
                is_combat: true,
            }],
        );
        assert!(work.advance(&mut g.state).is_none());
        assert_eq!(work.dealt(), amount);
    }
}
