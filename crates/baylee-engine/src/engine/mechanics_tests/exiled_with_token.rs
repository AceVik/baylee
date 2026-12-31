//! A linked ability can exile a card chosen from an opponent's hand.
//! CR 607.2a and 607.3 apply to that link just as to a permanent exiled
//! from the battlefield.

use super::*;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Filter, PlayerRel, TargetSpec, Trigger, triggered,
};
use baylee_core::{generated::index, preset::RULES_REVISION};

const HOST: u32 = 91_253;
const TWO: u32 = 91_254;
const THREE: u32 = 91_255;
static ABILITIES: &[AbilityDef] = &[
    triggered!(
        Trigger::ETB,
        &[
            Effect::RevealHand {
                who: PlayerRel::Chosen
            },
            Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::Chosen),
                filter: &Filter::NONLAND,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::ExileLinked,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[],
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),
    triggered!(
        Trigger::LeavesBattlefield(&Filter::This),
        &[Effect::CreateTokenFromLinked {
            token: &baylee_cards::generated_tokens::SPIRIT_X_X_WHITE
        }]
    ),
    free(&[Effect::SacrificeSelf], None),
    free(
        &[Effect::ChooseCard {
            chooser: PlayerRel::You,
            zone: ChooseZone::Exile(PlayerRel::EachOpponent),
            filter: &Filter::Any,
            min: 1,
            max: Amount::Fixed(1),
            movement: ChooseMove::Graveyard,
            then: &[],
        }],
        None,
    ),
];

fn hand_exile(revision: u16, take: usize) -> (Bench, ObjectId, ObjectId) {
    let cards = vec![
        card(
            HOST,
            creature_face("Keeper", "{0}", 3, 3),
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        card(
            TWO,
            creature_face("Bear", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            THREE,
            creature_face("Ogre", "{3}", 3, 3),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mine = if take == 2 {
        Seat::with(&[index::PANHARMONICON.get()])
    } else {
        Seat::default()
    };
    let mut engine = bench_at(
        revision,
        9126,
        cards,
        [
            mine.holding(&[HOST]),
            Seat::default().holding(&[TWO, THREE, forest()]),
        ],
    );
    to_main(&mut engine, me());
    let host = the(&engine, ZoneLocation::Hand(me()), HOST);
    let bear = the(&engine, ZoneLocation::Hand(them()), TWO);
    let ogre = the(&engine, ZoneLocation::Hand(them()), THREE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: host })
        .unwrap();
    let count = take.max(1);
    for _ in 0..count {
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
            )
        });
        let answer = match engine.pending() {
            Pending::ChoosePlayer { .. } => PlayerAction::ChoosePlayer(them()),
            _ => PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        };
        engine.apply(me(), answer).unwrap();
    }
    for &chosen in &[bear, ogre][..count] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            player,
            min,
            max,
            options,
            ..
        } = engine.pending()
        else {
            unreachable!()
        };
        assert_eq!((*player, *min, *max), (me(), 0, 1));
        assert!(options.contains(&chosen));
        assert!(!options.contains(&the(&engine, ZoneLocation::Hand(them()), forest())));
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: if take == 0 { vec![] } else { vec![chosen] },
                },
            )
            .unwrap();
        let zone = if take == 0 {
            ZoneLocation::Hand(them())
        } else {
            ZoneLocation::Exile(them())
        };
        assert!(engine.state().zones.contains(chosen, zone));
    }
    settle(&mut engine, me());
    (engine, host, bear)
}

fn leave(engine: &mut Bench, host: ObjectId) -> Vec<i16> {
    activate(engine, me(), host, 2);
    settle(engine, me());
    assert!(
        engine
            .state()
            .zones
            .contains(host, ZoneLocation::Graveyard(me()))
    );
    engine
        .state()
        .battlefield_seen()
        .filter_map(|id| {
            let token = engine.state().object(id)?;
            token.token?;
            assert_eq!((token.owner, token.controller), (them(), them()));
            let chars = token.characteristics();
            assert!(
                chars
                    .subtypes
                    .contains(baylee_core::generated::subtypes::creature::SPIRIT)
            );
            assert_eq!(
                chars.colors,
                baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::White])
            );
            assert_eq!(chars.power, chars.toughness);
            chars.power
        })
        .collect()
}

#[test]
fn each_owner_creates_one_spirit_sized_by_every_linked_card() {
    for (revision, take, expected) in [
        (RULES_REVISION, 0, vec![]),
        (RULES_REVISION, 1, vec![2]),
        (RULES_REVISION, 2, vec![5]),
        (8, 2, vec![2]),
    ] {
        let (mut engine, host, _) = hand_exile(revision, take);
        assert_eq!(leave(&mut engine, host), expected);
    }
}

#[test]
fn a_card_taken_out_of_exile_contributes_neither_size_nor_owner() {
    for take in [1, 2] {
        let (mut engine, host, bear) = hand_exile(RULES_REVISION, take);
        activate(&mut engine, me(), host, 3);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![bear],
                },
            )
            .unwrap();
        settle(&mut engine, me());
        assert!(
            engine
                .state()
                .zones
                .contains(bear, ZoneLocation::Graveyard(them()))
        );
        assert_eq!(
            leave(&mut engine, host),
            if take == 2 { vec![3] } else { vec![] }
        );
    }
}
