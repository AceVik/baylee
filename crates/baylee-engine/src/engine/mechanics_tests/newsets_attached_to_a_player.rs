//! "For each Aura attached to you, attach it to an opponent of your choice":
//! `Filter::AttachedToPlayer` (CR 303.4b, 701.3a).
use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerFilter, PlayerRel, TargetReq, TargetSpec, ZoneSel};
use baylee_cards_dsl::{activated, cost, spell};
use baylee_core::generated::subtypes::enchantment;
use baylee_core::ids::SubtypeId;

const GIVER: u32 = 8170;
const CURSE: u32 = 8171;
const COAT: u32 = 8172;
const WEARER: u32 = 8173;

static AURA_ON_ME: Filter = Filter::And(&[
    Filter::HasSubtype(enchantment::AURA),
    Filter::AttachedToPlayer(PlayerRel::You),
]);
static AURA_ON_THEM: Filter = Filter::AttachedToPlayer(PlayerRel::EachOpponent);
static GIVES: &[AbilityDef] = &[
    activated!(
        cost!(""),
        &[
            Effect::ForEachMatching {
                filter: &AURA_ON_ME,
                effects: &[Effect::ChoosePlayerEx {
                    chooser: PlayerRel::You,
                    filter: PlayerFilter::Among(PlayerRel::EachOpponent),
                    random: false,
                    remember: false,
                    if_none: &[],
                    then: &[Effect::AttachObject {
                        object: TargetSpec::EventObject,
                        to: TargetSpec::Player(PlayerRel::Chosen),
                        optional: false,
                    }],
                }],
            },
            Effect::gain_life(1),
        ]
    ),
    activated!(
        cost!(""),
        &[Effect::GainLife {
            amount: Amount::CountOf {
                filter: &AURA_ON_THEM,
                zone: ZoneSel::Battlefield,
            },
        }]
    ),
];
static CURSES: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::AnyPlayer,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
)];
static COATS: &[AbilityDef] = &[spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static CURSE_TYPES: &[SubtypeId] = &[enchantment::AURA, enchantment::CURSE];
static AURA_TYPE: &[SubtypeId] = &[enchantment::AURA];

fn aura(
    index: u32,
    subtypes: &'static [SubtypeId],
    abilities: &'static [AbilityDef],
) -> &'static CardDef {
    let printed = FaceDef {
        subtypes,
        ..face("Attachment", "{0}", TypeSet::ENCHANTMENT)
    };
    card(index, printed, KeywordSet::EMPTY, abilities)
}

fn cast(engine: &mut Bench, index: u32, at: PlayerAction) -> ObjectId {
    let spell = objects(engine, ZoneLocation::Hand(me()), index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("free");
    engine.apply(me(), at).expect("a target");
    settle(engine, me());
    spell
}

fn host(engine: &Bench, id: ObjectId) -> Option<PlayerId> {
    engine.state().object(id).expect("a card").attached_player()
}

#[test]
fn each_aura_attached_to_you_goes_to_an_opponent_of_your_choice() {
    let seat = PlayerId::new;
    let mut engine = bench_now(
        8170,
        vec![
            card(
                GIVER,
                face("Giver", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                GIVES,
            ),
            aura(CURSE, CURSE_TYPES, CURSES),
            aura(COAT, AURA_TYPE, COATS),
            card(
                WEARER,
                creature_face("Wearer", "{1}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[GIVER, WEARER]).holding(&[CURSE, CURSE, CURSE, COAT]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let wearer = the(&engine, ZoneLocation::Battlefield, WEARER);
    let at = PlayerAction::ChoosePlayer;
    let first = cast(&mut engine, CURSE, at(me()));
    let second = cast(&mut engine, CURSE, at(me()));
    let theirs = cast(&mut engine, CURSE, at(seat(1)));
    let on_wearer = PlayerAction::ChooseObjects {
        objects: vec![wearer],
    };
    let coat = cast(&mut engine, COAT, on_wearer);

    let giver = the(&engine, ZoneLocation::Battlefield, GIVER);
    let before = life(&engine, me());
    activate(&mut engine, me(), giver, 1);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - before, 1, "one of four");

    activate(&mut engine, me(), giver, 0);
    for to in [seat(2), seat(1)] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChoosePlayer { .. })
        });
        let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
            unreachable!()
        };
        assert_eq!((player, options), (me(), vec![seat(1), seat(2)]));
        engine.apply(me(), at(to)).expect("an opponent");
    }
    settle(&mut engine, me());
    assert_eq!(host(&engine, first), Some(seat(2)));
    assert_eq!(host(&engine, second), Some(seat(1)));
    assert_eq!(host(&engine, theirs), Some(seat(1)), "it was not on you");
    let coat = engine.state().object(coat).expect("a card");
    assert_eq!(coat.attached_to, Some(wearer), "nor was this");

    activate(&mut engine, me(), giver, 1);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()) - before, 1 + 1 + 3);
}
