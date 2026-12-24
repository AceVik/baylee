//! Characterize the existing three role bits on real front faces.
//! A complete set of roles cannot establish that the same token can
//! be created, spent and counted by the other two abilities.
mod compatibility;
pub(crate) use compatibility::{report, sacrifice_contrasts};

use super::{
    BTreeSet, CardIndex, CardProfile, Pool, ROLE_DEATH_PAYOFF, ROLE_SAC_OUTLET, ROLE_TOKENS, Roles,
};
use baylee_cards::{
    carddsl::encode_card_face,
    dsl::{AbilityDef, Amount, Cost, CostPart, Effect, Filter, PlayerRel, Trigger, ZoneSel},
};
use baylee_core::{
    generated::{
        index::{
            ATOG, BLOOD_ARTIST, DEATH_CULTIST, FOREST, KRENKO_MOB_BOSS, MIDNIGHT_REAPER,
            SOLEMN_SIMULACRUM, STRIKE_IT_RICH, VISCERA_SEER,
        },
        subtypes,
    },
    mana::ManaCost,
    types::TypeSet,
};

const PACKAGE: u32 = ROLE_TOKENS | ROLE_SAC_OUTLET | ROLE_DEATH_PAYOFF;

fn face(id: CardIndex) -> &'static [AbilityDef] {
    let def = baylee_cards::by_index(id).expect("fixture in registry");
    assert!(def.is_fully_read());
    def.abilities_for_face(0)
}

#[test]
fn original_profile_bits_reach_the_designer_unchanged() {
    let cases = [
        (KRENKO_MOB_BOSS, ROLE_TOKENS),
        (VISCERA_SEER, ROLE_SAC_OUTLET),
        (BLOOD_ARTIST, ROLE_DEATH_PAYOFF),
        (STRIKE_IT_RICH, ROLE_TOKENS),
        (ATOG, ROLE_SAC_OUTLET),
        (MIDNIGHT_REAPER, ROLE_DEATH_PAYOFF),
        (SOLEMN_SIMULACRUM, ROLE_DEATH_PAYOFF),
        (DEATH_CULTIST, 0),
        (FOREST, 0),
    ];
    let pool = Pool::from_cards(cases.map(|(id, _)| id), &BTreeSet::new());
    assert_eq!(pool.entries.len(), cases.len());
    for (id, expected) in cases {
        let def = baylee_cards::by_index(id).unwrap();
        assert!(def.is_fully_read());
        let encoded = encode_card_face(def, 0);
        let profile = CardProfile::from_def(def);
        let entry = pool.entries.iter().find(|e| e.card == id).unwrap();
        assert_eq!(entry.profile.roles, profile.roles);
        for bit in 9..=11 {
            assert_eq!(
                encoded.summary[120 + bit] > 0.0,
                profile.roles & (1 << bit) != 0
            );
        }
        assert_eq!(profile.roles & PACKAGE, expected, "front face {id:?}");
    }
}

fn packages(ids: [CardIndex; 3]) -> i32 {
    let mut roles = Roles::default();
    for id in ids {
        roles.add(
            &CardProfile::from_def(baylee_cards::by_index(id).unwrap()),
            1,
        );
    }
    roles.sacrifice()
}

#[test]
fn actual_printed_abilities_support_the_goblin_sacrifice() {
    let [AbilityDef::Activated { cost, effects, .. }] = face(KRENKO_MOB_BOSS) else {
        panic!("expected token activation")
    };
    assert_eq!(*cost, Cost::TAP);
    let [
        Effect::CreateTokenN {
            token,
            amount:
                Amount::CountOf {
                    filter,
                    zone: ZoneSel::Battlefield,
                },
        },
    ] = *effects
    else {
        panic!("expected variable token creation")
    };
    assert!(token.types.contains(TypeSet::CREATURE));
    assert!(!token.types.contains(TypeSet::ARTIFACT));
    assert!(token.subtypes.contains(&subtypes::creature::GOBLIN));
    assert_eq!(
        **filter,
        Filter::And(&[
            Filter::HasSubtype(subtypes::creature::GOBLIN),
            Filter::ControlledByYou
        ])
    );

    let [AbilityDef::Activated { cost, .. }] = face(VISCERA_SEER) else {
        panic!("expected sacrifice activation")
    };
    assert_eq!(cost.mana, ManaCost::ZERO);
    assert_eq!(cost.parts, &[CostPart::Sacrifice(&Filter::YOUR_CREATURE)]);

    let [
        AbilityDef::Triggered {
            trigger: Trigger::Dies(filter),
            effects,
            ..
        },
    ] = face(BLOOD_ARTIST)
    else {
        panic!("expected death ability")
    };
    assert_eq!(
        **filter,
        Filter::Or(&[
            Filter::This,
            Filter::And(&[Filter::CREATURE, Filter::Another])
        ])
    );
    assert_eq!(
        *effects,
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(1),
                target: PlayerRel::Chosen
            },
            Effect::gain_life(1)
        ]
    );
    assert_eq!(packages([KRENKO_MOB_BOSS, VISCERA_SEER, BLOOD_ARTIST]), 1);
}

#[test]
fn three_role_bits_also_count_incompatible_substitutions() {
    let [AbilityDef::Spell { effects, .. }] = face(STRIKE_IT_RICH) else {
        panic!("expected token spell")
    };
    let [Effect::CreateToken { token }] = *effects else {
        panic!("expected fixed token")
    };
    assert!(token.types.contains(TypeSet::ARTIFACT));
    assert!(!token.types.contains(TypeSet::CREATURE));
    let [AbilityDef::Activated { cost, .. }] = face(ATOG) else {
        panic!("expected artifact sacrifice")
    };
    assert_eq!(cost.parts, &[CostPart::Sacrifice(&Filter::YOUR_ARTIFACT)]);
    let [
        AbilityDef::Triggered {
            trigger: Trigger::Dies(filter),
            ..
        },
    ] = face(MIDNIGHT_REAPER)
    else {
        panic!("expected nontoken death ability")
    };
    assert_eq!(
        **filter,
        Filter::And(&[
            Filter::CREATURE,
            Filter::ControlledByYou,
            Filter::Not(&Filter::IsToken)
        ])
    );
    assert!(face(SOLEMN_SIMULACRUM).iter().any(|a| matches!(
        a,
        AbilityDef::Triggered {
            trigger: Trigger::Dies(Filter::This),
            ..
        }
    )));
    for ids in [
        [STRIKE_IT_RICH, VISCERA_SEER, BLOOD_ARTIST],
        [KRENKO_MOB_BOSS, ATOG, BLOOD_ARTIST],
        [KRENKO_MOB_BOSS, VISCERA_SEER, MIDNIGHT_REAPER],
        [KRENKO_MOB_BOSS, VISCERA_SEER, SOLEMN_SIMULACRUM],
    ] {
        assert_eq!(packages(ids), 1);
    }
    let [AbilityDef::Activated { cost, .. }] = face(DEATH_CULTIST) else {
        panic!("expected self sacrifice")
    };
    assert_eq!(cost.parts, &[CostPart::SacrificeSelf]);
    assert_eq!(packages([KRENKO_MOB_BOSS, DEATH_CULTIST, BLOOD_ARTIST]), 0);
}
