//! "For each of those permanents, its controller creates a token": one
//! creation for each player, of all that are theirs (rules revision 10).

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, ReplacementRule, TargetSpec, TokenDef, ZoneRef};

const BLAST: u32 = 99_750;
const RELIC: u32 = 99_751;
const MORE: u32 = 99_752;

static SPARE: TokenDef = TokenDef {
    name: "Spare",
    types: TypeSet::ENCHANTMENT,
    ..TokenDef::DEFAULT
};
static COG: TokenDef = TokenDef {
    name: "Cog",
    types: TypeSet::ARTIFACT,
    ..TokenDef::DEFAULT
};
/// "Destroy all artifacts. For each permanent put into a graveyard this way,
/// its controller creates a Cog." And the same said of all that are destroyed,
/// without a target.
static BLASTS: &[AbilityDef] = &[
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::InZone(ZoneRef::Graveyard),
                effects: &[Effect::CreateTokensFor {
                    player: PlayerRel::EventPlayer,
                    token: &COG,
                    amount: Amount::Fixed(1),
                }],
            }],
        }],
        Some(TargetReq::up_to(TargetSpec::Object(&Filter::ARTIFACT), 5)),
    ),
    free(
        &[Effect::DestroyAllThenForEachDestroyed {
            filter: &Filter::ARTIFACT,
            no_regen: true,
            effects: &[Effect::CreateTokensFor {
                player: PlayerRel::ControllerOfEvent,
                token: &COG,
                amount: Amount::Fixed(1),
            }],
        }],
        None,
    ),
];
/// "If one or more tokens would be created under your control, those tokens
/// plus an additional Spare are created instead."
static ADDS: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::AdditionalTokenCreation {
        controller_filter: &Filter::ControlledByYou,
        token_filter: &Filter::Any,
        bonus_token: &SPARE,
        match_count: false,
        condition: None,
    },
)];

#[test]
fn a_players_tokens_are_made_at_the_same_time() {
    // COMPAT(rules_revision 10): an older game made them one after another.
    let now = baylee_core::preset::RULES_REVISION;
    for (revision, spares, all) in [(9, 2, false), (now, 1, false), (9, 2, true), (now, 1, true)] {
        let plain = |index, name, types, abilities| {
            card(
                index,
                face(name, "{0}", types),
                KeywordSet::EMPTY,
                abilities,
            )
        };
        let mut engine = bench_at(
            revision,
            750,
            vec![
                plain(BLAST, "Blast", TypeSet::ENCHANTMENT, BLASTS),
                plain(RELIC, "Relic", TypeSet::ARTIFACT, &[]),
                plain(MORE, "More", TypeSet::ENCHANTMENT, ADDS),
            ],
            [
                Seat::with(&[BLAST, MORE, RELIC, RELIC]),
                Seat::with(&[RELIC]),
            ],
        );
        to_main(&mut engine, me());
        let relics = objects(&engine, ZoneLocation::Battlefield, RELIC);
        assert_eq!(relics.len(), 3);
        let blast = the(&engine, ZoneLocation::Battlefield, BLAST);
        activate(&mut engine, me(), blast, u32::from(all));
        if !all {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: relics,
                        players: vec![],
                    },
                )
                .expect("all three");
        }
        settle(&mut engine, me());
        let tokens = |seat, types| {
            engine
                .state()
                .zones
                .list(ZoneLocation::Battlefield)
                .iter()
                .filter_map(|id| engine.state().object(*id))
                .filter(|object| object.card.is_none() && object.controller == seat)
                .filter(|object| object.characteristics().types == types)
                .count()
        };
        assert_eq!(tokens(me(), TypeSet::ARTIFACT), 2, "revision {revision}");
        assert_eq!(tokens(them(), TypeSet::ARTIFACT), 1, "revision {revision}");
        assert_eq!(
            tokens(me(), TypeSet::ENCHANTMENT),
            spares,
            "one more for each creation, at revision {revision}"
        );
    }
}
