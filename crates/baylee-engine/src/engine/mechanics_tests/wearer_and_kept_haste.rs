//! "Creatures that share a color with equipped creature" count the equipped
//! one (`Filter::SharesAColorWith`, `Filter::SharesCreatureTypeWith`), and
//! "that token gains haste" has no end (CR 611.2a).

use super::*;
use baylee_cards_dsl::prelude::{equip, static_ability};
use baylee_cards_dsl::{
    Amount, CopyCleanup, Duration, FaceDef, Filter, Modifier, PlayerRel, TargetReq, TargetSpec,
};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

const BANNER: u32 = 9781;
const RED_ELF: u32 = 9782;
const RED_BEAR: u32 = 9783;
const GREEN_ELF: u32 = 9784;
const GOLEM: u32 = 9785;
const MAKER: u32 = 9786;

static BANNER_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::SharesAColorWith(&Filter::AttachedToBySource),
        ]),
        Modifier::ModifyPT(1, 1)
    ),
    static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::SharesCreatureTypeWith(&Filter::AttachedToBySource),
        ]),
        Modifier::ModifyPT(1, 1)
    ),
    equip!("{0}"),
];

/// Two tokens, one keeping its haste and one losing it with the turn.
static MAKER_AB: &[AbilityDef] = &[
    free(
        &[
            copy_of_target(false),
            Effect::RepeatEachObject {
                zone: baylee_cards_dsl::ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::HASTE,
                    duration: Duration::Indefinitely,
                }],
            },
            copy_of_target(true),
        ],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[copy_of_target(false)],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];

const fn copy_of_target(this_turn: bool) -> Effect {
    Effect::CreateTokenCopy {
        target: TargetSpec::Object(&Filter::CREATURE),
        controller: PlayerRel::You,
        amount: Amount::Fixed(1),
        mods: &[],
        tapped: false,
        attacking: false,
        haste_until_eot: this_turn,
        cleanup: CopyCleanup::None,
    }
}

fn board(mine: &[u32]) -> Bench {
    let creature = |index, name, colors, kinds| {
        card(
            index,
            FaceDef {
                color_indicator: colors,
                subtypes: kinds,
                ..creature_face(name, "{1}", 2, 2)
            },
            KeywordSet::EMPTY,
            &[],
        )
    };
    static ELF: &[baylee_core::ids::SubtypeId] = &[subtypes::creature::ELF];
    static BEAR: &[baylee_core::ids::SubtypeId] = &[subtypes::creature::BEAR];
    static CONSTRUCT: &[baylee_core::ids::SubtypeId] = &[subtypes::creature::GOLEM];
    let red = ColorSet::of(Color::Red);
    let cards = vec![
        card(
            BANNER,
            FaceDef {
                subtypes: &[subtypes::artifact::EQUIPMENT],
                ..face("Banner", "{2}", TypeSet::ARTIFACT)
            },
            KeywordSet::EMPTY,
            BANNER_AB,
        ),
        creature(RED_ELF, "Red Elf", red, ELF),
        creature(RED_BEAR, "Red Bear", red, BEAR),
        creature(GREEN_ELF, "Green Elf", ColorSet::of(Color::Green), ELF),
        creature(GOLEM, "Golem", ColorSet::EMPTY, CONSTRUCT),
        card(
            MAKER,
            face("Maker", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            MAKER_AB,
        ),
    ];
    let mut engine = bench(9_781, cards, [Seat::with(mine), Seat::default()]);
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, source: ObjectId, ability: u32, at: ObjectId) {
    activate(engine, me(), source, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![at],
                players: vec![],
            },
        )
        .expect("a legal target");
    settle(engine, me());
}

fn power(engine: &Bench, index: u32) -> Option<i16> {
    let id = the(engine, ZoneLocation::Battlefield, index);
    engine.state().object(id)?.characteristics().power
}

/// The wearer shares every colour and creature type it has with itself; one
/// without a colour shares only its type.
#[test]
fn the_equipped_creature_shares_with_itself() {
    let mut engine = board(&[BANNER, RED_ELF, RED_BEAR, GREEN_ELF, GOLEM]);
    let banner = the(&engine, ZoneLocation::Battlefield, BANNER);
    let powers = |engine: &Bench| {
        [RED_ELF, RED_BEAR, GREEN_ELF, GOLEM].map(|index| power(engine, index).unwrap())
    };
    assert_eq!(powers(&engine), [2, 2, 2, 2]);
    let elf = the(&engine, ZoneLocation::Battlefield, RED_ELF);
    aim(&mut engine, banner, 2, elf);
    assert_eq!(powers(&engine), [4, 3, 3, 2]);
    let golem = the(&engine, ZoneLocation::Battlefield, GOLEM);
    aim(&mut engine, banner, 2, golem);
    assert_eq!(powers(&engine), [2, 2, 2, 3]);
}

#[test]
fn a_haste_without_an_end_outlives_the_turn() {
    let mut engine = board(&[MAKER, GOLEM]);
    let maker = the(&engine, ZoneLocation::Battlefield, MAKER);
    let golem = the(&engine, ZoneLocation::Battlefield, GOLEM);
    aim(&mut engine, maker, 0, golem);
    let hasty = |engine: &Bench| {
        engine
            .state()
            .battlefield_seen()
            .filter_map(|id| engine.state().object(id))
            .filter(|o| o.characteristics().keywords.contains(KeywordSet::HASTE))
            .map(|o| (o.id, o.is_card()))
            .collect::<Vec<_>>()
    };
    let at_first = hasty(&engine);
    assert_eq!(at_first.len(), 2);
    assert!(at_first.iter().all(|(_, card)| !card), "not the original");
    to_main(&mut engine, them());
    assert_eq!(hasty(&engine), at_first[..1]);

    // It is the token's, whoever controls it, and no copiable value
    // (CR 707.2).
    let kept = at_first[0].0;
    crate::resolve::gain_control(&mut engine.state, &[(kept, them())]);
    to_main(&mut engine, me());
    assert_eq!(
        engine.state().object(kept).unwrap().controller,
        them(),
        "it changed sides"
    );
    assert_eq!(hasty(&engine), at_first[..1]);
    let before = engine.state().battlefield_seen().count();
    aim(&mut engine, maker, 1, kept);
    assert_eq!(engine.state().battlefield_seen().count(), before + 1);
    assert_eq!(hasty(&engine), at_first[..1], "a copy of it has none");
}
