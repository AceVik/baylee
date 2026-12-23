//! "Exile a permanent card from your graveyard at random, then create a
//! tapped token that's a copy of that card. If the exiled card is a land
//! card, repeat this process" (*Sin, Spira's Punishment*).

use super::*;
use baylee_cards_dsl::effect::{ChooseMove, ChooseZone, CopyCleanup};
use baylee_cards_dsl::{Amount, Condition, Filter, PlayerRel, TargetSpec, ThisWay};

const SPIRE: u32 = 7668;
const BEAST: u32 = 7669;
const FIELD: u32 = 7670;

static SPIRE_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::RepeatProcess {
        effects: &[Effect::ChooseCardConstrained {
            chooser: PlayerRel::You,
            zone: ChooseZone::Graveyard(PlayerRel::You),
            filter: &Filter::Any,
            min: 1,
            max: Amount::Fixed(1),
            at_random: true,
            distinct_names: false,
            reveal_chosen: false,
            movement: ChooseMove::Exile,
            then: &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: true,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            }],
        }],
        max_times: None,
        pre_condition: None,
        post_condition: Some(Condition::AmountAtLeast(
            Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::LAND)),
            1,
        )),
        optional: false,
        optional_before_first: false,
        per_pass_this_way: true,
    }],
    None,
)];

fn holding(hand: &[u32]) -> Bench {
    let mut engine = bench_now(
        7_668,
        vec![
            card(
                SPIRE,
                face("Spire", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                SPIRE_ABILITIES,
            ),
            card(
                BEAST,
                creature_face("Beast", "{3}", 3, 3),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                FIELD,
                face("Field", "{0}", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[SPIRE]).holding(hand),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

#[test]
fn a_land_exiled_at_random_goes_on_and_anything_else_ends_it() {
    let graveyard = ZoneLocation::Graveyard(me());
    for (there, left) in [
        (&[FIELD, FIELD, FIELD][..], 0),
        (&[BEAST, BEAST, BEAST][..], 2),
        (&[][..], 0),
    ] {
        let mut engine = holding(there);
        for id in objects(&engine, ZoneLocation::Hand(me()), FIELD)
            .into_iter()
            .chain(objects(&engine, ZoneLocation::Hand(me()), BEAST))
        {
            engine
                .state
                .move_object(id, graveyard, ZonePosition::Top, Cause::DevCommand)
                .expect("into the graveyard");
        }
        let spire = the(&engine, ZoneLocation::Battlefield, SPIRE);
        activate(&mut engine, me(), spire, 0);
        settle(&mut engine, me());
        assert_eq!(engine.state().zones.list(graveyard).len(), left);
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Exile(me())).len(),
            there.len() - left
        );
        let copies: Vec<ObjectId> = objects(&engine, ZoneLocation::Battlefield, FIELD)
            .into_iter()
            .chain(objects(&engine, ZoneLocation::Battlefield, BEAST))
            .collect();
        assert_eq!(copies.len(), there.len() - left, "a copy of each");
        for id in copies {
            let copy = engine.state().object(id).expect("there");
            assert!(copy.status.contains(crate::object::Status::TAPPED));
        }
    }
}
