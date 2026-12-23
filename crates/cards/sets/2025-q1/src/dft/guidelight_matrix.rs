//! Guidelight Matrix — {2} — Artifact
//! Oracle: When this artifact enters, draw a card.
//! Oracle: {2}, {T}: Target Mount you control becomes saddled until end of turn. Activate only as a sorcery.
//! Oracle: {2}, {T}: Target Vehicle you control becomes an artifact creature until end of turn.
//! Set: DFT #233 — Aetherdrift | Scryfall ID: cccf7fb5-c043-4a1f-ad2f-edb280cb5037 | Oracle ID: 98005890-d566-4a27-906f-625513171e85
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_MOUNT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::MOUNT),
    Filter::ControlledByYou,
]);
static YOUR_VEHICLE: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
    Filter::ControlledByYou,
]);

card!(
    index = index::GUIDELIGHT_MATRIX,
    oracle_id = "98005890-d566-4a27-906f-625513171e85",
    scryfall_id = "cccf7fb5-c043-4a1f-ad2f-edb280cb5037",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Guidelight Matrix",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::draw(1)]),
        activated!(
            cost!("{2}", TapSelf),
            &[Effect::SetState {
                subject: StateSubject::Targets,
                transition: StateTransition::BecomeSaddled,
                if_cant: &[]
            }],
            target = Some(TargetSpec::Object(&YOUR_MOUNT)),
            timing = ActivationTiming::SorcerySpeed
        ),
        activated!(
            cost!("{2}", TapSelf),
            &[Effect::AddTempModifier {
                target: TargetSpec::Object(&YOUR_VEHICLE),
                modifier: Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&YOUR_VEHICLE))
        ),
    ],
);
