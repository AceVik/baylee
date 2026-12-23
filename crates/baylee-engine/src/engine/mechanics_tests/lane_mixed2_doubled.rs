//! "If a creature dying causes a triggered ability … to trigger, that ability
//! triggers an additional time", said by a creature that leaves together with
//! the others, before them, or after them (CR 603.2d, 603.10a): the rule is
//! asked as it stood just before the event.

use super::*;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Filter, PlayerRel, ReplacementRule, TargetReq, TargetSpec,
    Trigger, TriggerCause, activated, cost, spell, triggered,
};
use baylee_core::preset::RULES_REVISION;

const RITE: u32 = 9820;
/// The creature that doubles, 2/4, which can sacrifice itself.
const HERALD: u32 = 9821;
const BEAR: u32 = 9822;
/// "Whenever a creature dies, you gain 1 life."
const WITNESS: u32 = 9823;

const WRATH: Effect = Effect::DestroyAll {
    filter: &Filter::CREATURE,
    no_regen: false,
};

/// Plays `rite` with a Herald and a Bear at my table, both on the battlefield
/// or the Herald in my hand, and gives back the life gained by their deaths.
fn deaths_seen(revision: u16, rite: &'static [AbilityDef], waits: bool) -> i32 {
    static DOUBLES: &[AbilityDef] = &[
        AbilityDef::Replacement(ReplacementRule::TriggerMultiplierMatching {
            source_filter: &Filter::ControlledByYou,
            cause: TriggerCause::Dies(&Filter::CREATURE),
            condition: None,
        }),
        activated!(cost!(SacrificeSelf), &[]),
    ];
    static MOURNS: &[AbilityDef] = &[triggered!(
        Trigger::Dies(&Filter::CREATURE),
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }]
    )];
    let cards = vec![
        card(
            RITE,
            face("Rite", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            rite,
        ),
        card(
            HERALD,
            creature_face("Herald", "{0}", 2, 4),
            KeywordSet::EMPTY,
            DOUBLES,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            WITNESS,
            face("Witness", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            MOURNS,
        ),
    ];
    let mine = if waits {
        Seat::with(&[BEAR, WITNESS]).holding(&[RITE, HERALD])
    } else {
        Seat::with(&[HERALD, BEAR, WITNESS]).holding(&[RITE])
    };
    let mut engine = bench_at(revision, 9820, cards, [mine, Seat::default()]);
    to_main(&mut engine, me());
    if rite.is_empty() {
        let herald = the(&engine, ZoneLocation::Battlefield, HERALD);
        activate(&mut engine, me(), herald, 1);
        settle(&mut engine, me());
        return life(&engine, me()) - 20;
    }
    let card = the(&engine, ZoneLocation::Hand(me()), RITE);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the rite costs nothing");
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        let herald = the(&engine, ZoneLocation::Battlefield, HERALD);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![herald],
                    players: vec![],
                },
            )
            .expect("a creature to destroy");
    }
    if waits {
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == me()),
        );
        let herald = the(&engine, ZoneLocation::Hand(me()), HERALD);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![herald],
                },
            )
            .expect("the Herald enters");
    }
    settle(&mut engine, me());
    life(&engine, me()) - 20
}

#[test]
fn a_doubler_that_leaves_with_the_others_counts_for_all_of_them() {
    static ALL: &[AbilityDef] = &[spell!(&[WRATH])];
    static BURN: &[AbilityDef] = &[spell!(&[Effect::DealDamageEach {
        amount: Amount::Fixed(5),
        filter: &Filter::CREATURE,
    }])];
    static ONE_THEN_ALL: &[AbilityDef] = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
            WRATH
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    static ALL_THEN_ENTERS: &[AbilityDef] = &[spell!(&[
        WRATH,
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: &Filter::CREATURE,
            min: 0,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::Battlefield { tapped: false },
            not_chosen_movement: ChooseMove::None,
            then: &[],
            for_unchosen: &[],
        },
    ])];
    // COMPAT(rules_revision 6): an older game asks the rules that stand once
    // everything has happened.
    let older = RULES_REVISION - 1;
    for (said, rite, waits, before, gained) in [
        ("both destroyed", ALL, false, 2, 4),
        ("both dealt damage", BURN, false, 2, 4),
        ("the Herald first", ONE_THEN_ALL, false, 2, 3),
        ("the Herald sacrificed", &[][..], false, 1, 2),
        ("the Herald afterwards", ALL_THEN_ENTERS, true, 2, 1),
    ] {
        assert_eq!(deaths_seen(RULES_REVISION, rite, waits), gained, "{said}");
        assert_eq!(deaths_seen(older, rite, waits), before, "{said}, before");
    }
}
