//! Academy Researchers — {1}{U}{U} — Creature — Human Wizard
//! Oracle: When this creature enters, you may put an Aura card from your hand onto the battlefield attached to this creature.
//! Set: 10E #63 — Tenth Edition | Scryfall ID: b62ca800-ec24-476e-b56f-834eef9622a9 | Oracle ID: df2d2c52-475b-4057-9cf8-7886700f0fae

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static AN_AURA: Filter = Filter::HasSubtype(subtypes::enchantment::AURA);

card!(
    index = index::ACADEMY_RESEARCHERS,
    oracle_id = "df2d2c52-475b-4057-9cf8-7886700f0fae",
    scryfall_id = "b62ca800-ec24-476e-b56f-834eef9622a9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Academy Researchers",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&Filter::This),
        &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: &AN_AURA,
            min: 0,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::PutOntoBattlefieldAttached {
                subject: DefinedObjects::Spec(TargetSpec::EventObject),
                host: AttachHost::Spec(TargetSpec::ThisObject),
                owner_control: false,
                tapped: false
            }],
            for_unchosen: &[]
        }],
    )],
);
