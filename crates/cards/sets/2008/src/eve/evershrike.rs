//! Evershrike — {3}{W/B}{W/B} — Creature — Elemental Spirit
//! Oracle: Flying
//! Oracle: This creature gets +2/+2 for each Aura attached to it.
//! Oracle: {X}{W/B}{W/B}: Return this card from your graveyard to the battlefield. You may put an Aura card with mana value X or less from your hand onto the battlefield attached to it. If you don't, exile this creature.
//! Set: EVE #88 — Eventide | Scryfall ID: 499d1789-f7b0-47a1-962e-4c75b23befd5 | Oracle ID: 9f148f1f-53c5-477d-ba91-a2415db65adf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const AURA: Filter = Filter::HasSubtype(subtypes::enchantment::AURA);
static AURAS_ON_IT: Filter = Filter::And(&[AURA, Filter::AttachedToSource]);
static AURA_FOR_X: Filter = Filter::And(&[AURA, Filter::CmcAtMostX]);

card!(
    index = index::EVERSHRIKE,
    oracle_id = "9f148f1f-53c5-477d-ba91-a2415db65adf",
    scryfall_id = "499d1789-f7b0-47a1-962e-4c75b23befd5",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Evershrike",
        mana_cost = mana!("{3}{W/B}{W/B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPTByCount(PtCount::OnBattlefield(&AURAS_ON_IT))
        ),
        static_ability!(
            Filter::This,
            Modifier::ModifyPTByCount(PtCount::OnBattlefield(&AURAS_ON_IT))
        ),
        // It comes back with no Aura on it, so an Aura on it afterwards is the one
        // that was put there this way.
        activated!(
            cost!("{X}{W/B}{W/B}"),
            &[
                Effect::ReturnSourceFromGraveyard {
                    face: None,
                    tapped: false,
                    owner_control: false,
                    counters: None
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &AURA_FOR_X,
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
                },
                Effect::IfCondition {
                    condition: Condition::Not(&Condition::SourceMatches(&Filter::Enchanted)),
                    then: &[Effect::ExileSource],
                    otherwise: &[]
                }
            ],
            zone = ActivationZone::Graveyard
        ),
    ],
);
