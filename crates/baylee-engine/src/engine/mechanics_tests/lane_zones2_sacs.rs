//! Permanents picked and destroyed, sacrificed by whoever has the most, and
//! what each player gets for the ones they lost.
use super::*;
use crate::object::Status;
use crate::zone::Zone;
use baylee_cards_dsl::{
    Amount, AmountCmp, ChooseMove, ChooseZone, Condition, Filter, Find, PlayerRel, ZoneSel,
};
use baylee_core::generated::subtypes::land;

const TITAN: u32 = 8780;
const HELLION: u32 = 8781;
const WAVE: u32 = 8782;
const FEAST: u32 = 8783;
const DUAL: u32 = 8784;
const WASTE: u32 = 8785;
const RELIC: u32 = 8786;
const BEAR: u32 = 8787;

const fn picks(filter: &'static Filter) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Battlefield,
        filter,
        min: 1,
        max: Amount::Fixed(1),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: ChooseMove::None,
        then: &[],
        for_unchosen: &[],
    }
}
static AN_ISLAND: Filter = Filter::HasSubtype(land::ISLAND);
static A_SWAMP: Filter = Filter::HasSubtype(land::SWAMP);
/// "Choose an Island and a Swamp, then destroy those lands."
static TOPPLING: &[Effect] = &[Effect::CaptureAffected {
    first: &[picks(&AN_ISLAND), picks(&A_SWAMP)],
    then: &[Effect::DestroyAll {
        filter: &Filter::IsRemembered,
        no_regen: false,
    }],
}];
/// "Each player who controls the most lands sacrifices two lands."
static TAXING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::ForEachPlayer {
        players: PlayerRel::EachPlayer,
        effects: &[Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::CountOf {
                    filter: &Filter::And(&[
                        Filter::LAND,
                        Filter::ControlledBy(PlayerRel::EventPlayer),
                    ]),
                    zone: ZoneSel::Battlefield,
                },
                op: AmountCmp::AtLeast,
                right: &Amount::HighestControlledCount {
                    among: PlayerRel::EachPlayer,
                    filter: &Filter::LAND,
                },
            },
            then: &[Effect::ChoosePlayerFrom {
                among: PlayerRel::EventPlayer,
            }],
            otherwise: &[],
        }],
    }],
    then: &[Effect::SacrificeAmountForPlayers {
        who: PlayerRel::RememberedPlayer,
        filter: &Filter::LAND,
        amount: Amount::Fixed(2),
    }],
}];
static CLEARED: Filter = Filter::And(&[
    Filter::Or(&[Filter::ARTIFACT, Filter::LAND]),
    Filter::Not(&Filter::HasSubtype(land::FOREST)),
]);
static A_FOREST: Filter = Filter::HasSubtype(land::FOREST);
const THEIRS: Amount = Amount::RememberedMatching(&Filter::And(&[
    Filter::LAND,
    Filter::ControlledBy(PlayerRel::EventPlayer),
]));
/// "Each player sacrifices all artifacts and lands that aren't Forests. For
/// each land sacrificed this way, its controller searches for a Forest."
static CLEARING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::SacrificeAll { filter: &CLEARED }],
    then: &[Effect::ForEachPlayer {
        players: PlayerRel::EachPlayer,
        effects: &[Effect::IfCondition {
            condition: Condition::AmountAtLeast(THEIRS, 1),
            then: &[Effect::PlayersSearch {
                players: PlayerRel::EventPlayer,
                filter: &A_FOREST,
                count: THEIRS,
                find: &Find::BATTLEFIELD_TAPPED,
            }],
            otherwise: &[],
        }],
    }],
}];
/// "You and an opponent each sacrifice a creature. Each player who sacrificed
/// one this way draws two cards."
static OFFERING: &[Effect] = &[Effect::CaptureAffected {
    first: &[
        Effect::ChoosePlayerFrom {
            among: PlayerRel::You,
        },
        Effect::ChoosePlayerFrom {
            among: PlayerRel::EachOpponent,
        },
    ],
    then: &[Effect::CaptureAffected {
        first: &[Effect::SacrificeAmountForPlayers {
            who: PlayerRel::RememberedPlayer,
            filter: &Filter::CREATURE,
            amount: Amount::Fixed(1),
        }],
        then: &[Effect::DrawCardsFor {
            amount: Amount::Fixed(2),
            who: PlayerRel::RememberedController,
        }],
    }],
}];

static TITAN_ABILITIES: &[AbilityDef] = &[free(TOPPLING, None)];
static HELLION_ABILITIES: &[AbilityDef] = &[free(TAXING, None)];
static WAVE_ABILITIES: &[AbilityDef] = &[free(CLEARING, None)];
static FEAST_ABILITIES: &[AbilityDef] = &[free(OFFERING, None)];
static BOTH: [baylee_core::ids::SubtypeId; 2] = [land::ISLAND, land::SWAMP];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, types, abilities| {
        card(
            index,
            face(name, "{0}", types),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let dual = FaceDef {
        subtypes: &BOTH,
        ..face("Dual", "{0}", TypeSet::LAND)
    };
    vec![
        make(TITAN, "Titan", TypeSet::ENCHANTMENT, TITAN_ABILITIES),
        make(HELLION, "Hellion", TypeSet::ENCHANTMENT, HELLION_ABILITIES),
        make(WAVE, "Wave", TypeSet::ENCHANTMENT, WAVE_ABILITIES),
        make(FEAST, "Feast", TypeSet::ENCHANTMENT, FEAST_ABILITIES),
        card(DUAL, dual, KeywordSet::EMPTY, &[]),
        make(WASTE, "Waste", TypeSet::LAND, &[]),
        make(RELIC, "Relic", TypeSet::ARTIFACT, &[]),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

/// A game in my main phase, `source` and `mine` under my control, `theirs`
/// under the opponent's.
fn table(source: u32, mine: &[u32], theirs: &[u32]) -> (Bench, ObjectId) {
    let mut field = vec![source];
    field.extend_from_slice(mine);
    let seats = [Seat::with(&field), Seat::with(theirs)];
    let mut e = bench_now(u64::from(source), cards(), seats);
    to_main(&mut e, me());
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source)
}

/// Answers every choice of cards with the first ones offered, as many as may
/// be taken, and tells who was asked and for how many.
fn answer_all(e: &mut Bench) -> Vec<(PlayerId, u8)> {
    let mut asked = Vec::new();
    for _ in 0..20 {
        settle_or_choice(e);
        let Pending::ChooseCards {
            player,
            options,
            max,
            ..
        } = e.pending().clone()
        else {
            break;
        };
        asked.push((player, max));
        let objects = options.iter().take(usize::from(max)).copied().collect();
        e.apply(player, PlayerAction::ChooseObjects { objects })
            .unwrap();
    }
    asked
}

/// Until somebody has to choose cards, or nothing is left to resolve.
fn settle_or_choice(e: &mut Bench) {
    walk_until(e, |e| match e.pending() {
        Pending::ChooseCards { .. } => true,
        Pending::Priority { .. } => e.state().zones.stack_is_empty(),
        _ => false,
    });
}

fn lands_of(e: &Bench, seat: PlayerId, index: u32) -> Vec<ObjectId> {
    objects(e, ZoneLocation::Battlefield, index)
        .into_iter()
        .filter(|&id| e.state().object(id).unwrap().controller == seat)
        .collect()
}

/// One land may be the Island and the Swamp, and what is chosen for neither
/// stays.
#[test]
fn a_land_picked_twice_is_destroyed_once() {
    let (mut e, titan) = table(TITAN, &[DUAL], &[DUAL, WASTE]);
    let mine = lands_of(&e, me(), DUAL)[0];
    let theirs = lands_of(&e, them(), DUAL)[0];
    activate(&mut e, me(), titan, 0);
    for _ in 0..2 {
        settle_or_choice(&mut e);
        e.apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![theirs],
            },
        )
        .unwrap();
    }
    settle(&mut e, me());
    let zone = |id| e.state().object(id).unwrap().zone;
    assert_eq!(
        (zone(mine), zone(theirs)),
        (Zone::Battlefield, Zone::Graveyard)
    );
    assert_eq!(lands_of(&e, them(), WASTE).len(), 1);
}

/// Who has the most is settled first: the one who pays first still counted.
#[test]
fn everybody_with_the_most_lands_pays() {
    for (mine, theirs, left) in [(3, 3, (1, 1)), (3, 2, (1, 2)), (2, 3, (2, 1))] {
        let (mut e, hellion) = table(HELLION, &vec![WASTE; mine], &vec![WASTE; theirs]);
        activate(&mut e, me(), hellion, 0);
        answer_all(&mut e);
        settle(&mut e, me());
        let count = |seat| lands_of(&e, seat, WASTE).len();
        assert_eq!((count(me()), count(them())), left, "{mine} {theirs}");
    }
}

/// Each finds as many as they lost lands; an artifact is no land, and who
/// lost no land doesn't search.
#[test]
fn each_player_finds_as_many_lands_as_they_lost() {
    let (mut e, wave) = table(WAVE, &[WASTE, DUAL, RELIC], &[WASTE, RELIC, RELIC]);
    activate(&mut e, me(), wave, 0);
    assert_eq!(answer_all(&mut e), [(me(), 2), (them(), 1)]);
    settle(&mut e, me());
    for (seat, found) in [(me(), 2), (them(), 1)] {
        let forests = lands_of(&e, seat, forest());
        assert_eq!(forests.len(), found, "{seat:?}");
        assert!(forests.iter().all(|&id| {
            e.state()
                .object(id)
                .unwrap()
                .status
                .contains(Status::TAPPED)
        }));
    }
    let (mut e, wave) = table(WAVE, &[RELIC], &[WASTE]);
    activate(&mut e, me(), wave, 0);
    assert_eq!(answer_all(&mut e), [(them(), 1)]);
}

/// Only who gave a creature up draws.
#[test]
fn whoever_sacrificed_draws() {
    for (theirs, drawn) in [(&[BEAR][..], (2, 2)), (&[][..], (2, 0))] {
        let (mut e, feast) = table(FEAST, &[BEAR], theirs);
        let hand = |e: &Bench, seat| e.state().zones.list(ZoneLocation::Hand(seat)).len();
        let before = (hand(&e, me()), hand(&e, them()));
        activate(&mut e, me(), feast, 0);
        answer_all(&mut e);
        settle(&mut e, me());
        assert_eq!(objects(&e, ZoneLocation::Battlefield, BEAR), []);
        let after = (hand(&e, me()), hand(&e, them()));
        assert_eq!((after.0 - before.0, after.1 - before.1), drawn);
    }
}
