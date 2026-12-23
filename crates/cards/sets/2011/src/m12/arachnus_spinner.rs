//! Arachnus Spinner — {5}{G} — Creature — Spider
//! Oracle: Reach
//! Oracle: Tap an untapped Spider you control: Search your graveyard and/or library for a card named Arachnus Web and put it onto the battlefield attached to target creature. If you search your library this way, shuffle.
//! Set: 2X2 #135 — Double Masters 2022 | Scryfall ID: a782fbd4-36fe-4da7-a73f-20d533de8960 | Oracle ID: 8fea91ee-5849-4c46-8198-fd383d9a55e8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_SPIDER: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPIDER),
    Filter::ControlledByYou,
]);
static WEB: Filter = Filter::Named("Arachnus Web");
static ONTO_TARGET: &[Effect] = &[Effect::PutOntoBattlefieldAttached {
    subject: DefinedObjects::Remembered,
    host: AttachHost::Spec(TargetSpec::Object(&Filter::CREATURE)),
    owner_control: false,
    tapped: false,
}];

card!(
    index = index::ARACHNUS_SPINNER,
    oracle_id = "8fea91ee-5849-4c46-8198-fd383d9a55e8",
    scryfall_id = "a782fbd4-36fe-4da7-a73f-20d533de8960",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::REACH,
    faces = &[face!(
        name = "Arachnus Spinner",
        mana_cost = mana!("{5}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIDER],
        power = Some(5),
        toughness = Some(7),
    ),],
    abilities = &[
        // Any untapped Spider, this one as well, whether or not it came this turn
        // (CR 302.6 speaks of the tap symbol). "And/or": the yes is the search of the
        // library with the graveyard, which is what shuffles.
        activated!(
            cost!(TapN {
                filter: &YOUR_SPIDER,
                count: 1
            }),
            &[Effect::MayDoElse {
                then: &[
                    Effect::CaptureAffected {
                        first: &[Effect::SearchAndReveal {
                            library: PlayerRel::You,
                            graveyard: true,
                            filter: &WEB,
                            count: SearchCount::Of(1),
                            distinct: SearchDistinct::Nothing,
                            reveal: false
                        }],
                        then: ONTO_TARGET
                    },
                    Effect::ShuffleLibrary {
                        who: PlayerRel::You
                    }
                ],
                otherwise: &[Effect::CaptureAffected {
                    first: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Graveyard(PlayerRel::You),
                        filter: &WEB,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    }],
                    then: ONTO_TARGET
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
    ],
);
