//! Rite of Renewal — {3}{G} — Sorcery
//! Oracle: Return up to two target permanent cards from your graveyard to your hand. Target player shuffles up to four target cards from their graveyard into their library. Exile Rite of Renewal.
//! Set: TDM #153 — Tarkir: Dragonstorm | Scryfall ID: f737698a-d934-4851-b238-828959ef4835 | Oracle ID: 6512ddb8-0868-4d32-ab32-8a5250fc571b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static PERMANENT_CARD: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

// The player is announced first, because the cards of "their graveyard" are
// chosen relative to them; the effects follow in the printed order.
card!(
    index = index::RITE_OF_RENEWAL,
    oracle_id = "6512ddb8-0868-4d32-ab32-8a5250fc571b",
    scryfall_id = "f737698a-d934-4851-b238-828959ef4835",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rite of Renewal",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::WithThirdTarget(&[Effect::GraveyardToHand {
                target: TargetSpec::CardInGraveyard(&PERMANENT_CARD, PlayerRel::You)
            }]),
            Effect::PutOnBottomOfLibraryFromGraveyard {
                target: TargetSpec::CardInFirstTargetsGraveyard(&Filter::Any)
            },
            Effect::ShuffleLibrary {
                who: PlayerRel::FirstTargetPlayerOrController
            },
            Effect::ExileSource
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
        second_targets = Some(TargetReq::up_to(
            TargetSpec::CardInFirstTargetsGraveyard(&Filter::Any),
            4
        )),
        third_targets = Some(TargetReq::up_to(
            TargetSpec::CardInGraveyard(&PERMANENT_CARD, PlayerRel::You),
            2
        ))
    ),],
);
