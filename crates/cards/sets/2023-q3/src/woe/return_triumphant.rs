//! Return Triumphant — {1}{W} — Sorcery
//! Oracle: Return target creature card with mana value 3 or less from your graveyard to the battlefield. Create a Young Hero Role token attached to it. (Enchanted creature has "Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1 counter on it." If you put another Role on the creature later, put this one into the graveyard.)
//! Set: WOE #26 — Wilds of Eldraine | Scryfall ID: f5209c13-9591-48eb-8d6c-112b3bdd429a | Oracle ID: a4814615-ffa2-4692-86bc-3a1b7fc2acc8
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static SMALL_CREATURE_CARD: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(3)]);

const RETURNED: TargetSpec = TargetSpec::CardInGraveyard(&SMALL_CREATURE_CARD, PlayerRel::You);

card!(
    index = index::RETURN_TRIUMPHANT,
    oracle_id = "a4814615-ffa2-4692-86bc-3a1b7fc2acc8",
    scryfall_id = "f5209c13-9591-48eb-8d6c-112b3bdd429a",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Return Triumphant",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::reanimate(RETURNED),
            Effect::CreateTokenAttached {
                token: &generated_tokens::YOUNG_HERO_ENCHANT_CREATURE_A6CE89E44,
                amount: Amount::Fixed(1),
                host: AttachHost::Spec(RETURNED)
            }
        ],
        targets = Some(TargetReq::one(RETURNED))
    ),],
);
