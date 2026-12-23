//! Cass, Hand of Vengeance — {2}{R}{W} — Legendary Creature — Human Ranger
//! Oracle: Vigilance
//! Oracle: Whenever Cass or another creature you control dies, if it was enchanted or equipped, return any number of Aura cards that were attached to it from your graveyard to the battlefield attached to target creature, then attach any number of Equipment that were attached to it to that creature.
//! Set: PIP #97 — Fallout | Scryfall ID: 5b6d7fa6-4de6-4bc8-b250-2ed6eb559618 | Oracle ID: f9b6b1db-37c6-43d4-b762-6c9770da5964
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ATTACHED_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::Or(&[Filter::Enchanted, Filter::Equipped]),
]);
static YOUR_AURA_OF_IT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::IsRemembered,
]);
static EQUIPMENT_OF_IT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::IsRemembered,
]);
static HOST: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

card!(
    index = index::CASS_HAND_OF_VENGEANCE,
    oracle_id = "f9b6b1db-37c6-43d4-b762-6c9770da5964",
    scryfall_id = "5b6d7fa6-4de6-4bc8-b250-2ed6eb559618",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::VIGILANCE,
    faces = &[face!(
        name = "Cass, Hand of Vengeance",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::RANGER],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[
        // An Aura that can't enchant the target stays in the graveyard (CR 303.4i).
        triggered!(
            Trigger::Dies(&ATTACHED_CREATURE),
            &[Effect::CaptureAttachments {
                of: TargetSpec::EventObject,
                filter: &Filter::Any,
                controlled_by: None,
                then: &[
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Graveyard(PlayerRel::You),
                        filter: &YOUR_AURA_OF_IT,
                        min: 0,
                        max: Amount::Fixed(99),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[Effect::PutOntoBattlefieldAttached {
                            subject: DefinedObjects::Spec(TargetSpec::EventObject),
                            host: AttachHost::Spec(HOST),
                            owner_control: false,
                            tapped: false
                        }],
                        for_unchosen: &[]
                    },
                    Effect::AttachChosen {
                        filter: &EQUIPMENT_OF_IT,
                        to: HOST,
                        max: Amount::Fixed(99),
                        optional: true
                    }
                ]
            }],
            targets = Some(TargetReq::one(HOST))
        ),
    ],
);
