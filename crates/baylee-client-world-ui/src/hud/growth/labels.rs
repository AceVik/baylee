//! Presentation names live here. Numeric benefits, including traditions
//! and per-rank bonuses, come from the shared progression rules.
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::glyph;
use baylee_world_protocol::rpg::{Attribute, Talent, TalentEffects, Tree};

use crate::rpg::{attribute_name, life_tenths};

pub(super) fn school(tree: Tree) -> (Phrase, char) {
    match tree {
        Tree::Mysticism => (Phrase::GrowthMysticism, glyph::MOON),
        Tree::Survival => (Phrase::GrowthSurvival, glyph::SHIELD),
        Tree::Summoning => (Phrase::GrowthSummoning, glyph::CREATURE),
        Tree::Fate => (Phrase::GrowthFate, glyph::DIAMOND),
        Tree::Trade => (Phrase::GrowthTrade, glyph::COINS),
        Tree::Exploration => (Phrase::GrowthExploration, glyph::COMPASS),
    }
}

pub(super) fn name(node: Talent) -> Phrase {
    match node {
        Talent::Foresight => Phrase::GrowthForesight,
        Talent::SecondChance => Phrase::GrowthSecondChance,
        Talent::Preparation => Phrase::GrowthPreparation,
        Talent::Echo => Phrase::ExpeditionEcho,
        Talent::ExpandedMind => Phrase::GrowthExpandedMind,
        Talent::Signature => Phrase::GrowthSignature,
        Talent::Hardy => Phrase::GrowthHardy,
        Talent::Recovery => Phrase::GrowthRecovery,
        Talent::InnerStrength => Phrase::GrowthInnerStrength,
        Talent::Unyielding => Phrase::GrowthUnyielding,
        Talent::Provisions => Phrase::GrowthProvisions,
        Talent::Companion => Phrase::GrowthCompanion,
        Talent::Treasure => Phrase::GrowthTreasure,
        Talent::Bond => Phrase::GrowthBond,
        Talent::Lucky => Phrase::GrowthLucky,
        Talent::GoldFinder => Phrase::GrowthGoldFinder,
        Talent::CardHunter => Phrase::GrowthCardHunter,
        Talent::Scholar => Phrase::GrowthScholar,
        Talent::Haggling => Phrase::GrowthHaggling,
        Talent::Barter => Phrase::GrowthBarter,
        Talent::Diplomacy => Phrase::GrowthDiplomacy,
        Talent::Contacts => Phrase::GrowthContacts,
        Talent::Tracking => Phrase::GrowthTracking,
        Talent::LightStep => Phrase::GrowthLightStep,
        Talent::Stealth => Phrase::GrowthStealth,
        Talent::Portal => Phrase::GrowthPortal,
    }
}

pub(super) fn benefit(node: Talent, lang: Lang) -> String {
    let text = match node {
        Talent::Foresight => format!("{} +1", Phrase::GrowthScry.text(lang)),
        Talent::SecondChance => Phrase::GrowthMulligan.text(lang).into(),
        Talent::Preparation => format!("{} +1", Phrase::GrowthHandSize.text(lang)),
        Talent::Echo => Phrase::ExpeditionEchoHelp.text(lang).into(),
        Talent::ExpandedMind => format!("{} +1", Phrase::GrowthStartingHand.text(lang)),
        Talent::Signature => Phrase::GrowthSignatureHelp.text(lang).into(),
        Talent::Provisions => Phrase::GrowthFoodHelp.text(lang).into(),
        Talent::Companion => Phrase::GrowthCompanionHelp.text(lang).into(),
        Talent::Treasure => Phrase::GrowthTreasureHelp.text(lang).into(),
        Talent::Bond => Phrase::GrowthBondHelp.text(lang).into(),
        _ => effects(node.effects(), lang),
    };
    if node.max_rank() > 1 {
        format!("{} · {text}", Phrase::GrowthPerRank.text(lang))
    } else {
        text
    }
}

pub(super) fn effects(delta: TalentEffects, lang: Lang) -> String {
    let mut list = Vec::new();
    for (attribute, amount) in Attribute::ALL.into_iter().zip(delta.attributes) {
        if amount > 0 {
            list.push(format!(
                "{} +{amount}",
                attribute_name(attribute).text(lang)
            ));
        }
    }
    if delta.max_life > 0 {
        list.push(format!(
            "{} +{}",
            Phrase::GrowthMaximum.text(lang),
            delta.max_life
        ));
    }
    if delta.regen_tenths > 0 {
        let rate = life_tenths(lang, delta.regen_tenths);
        list.push(Phrase::WorldRpgRecovery.fill(lang, &[&rate]));
    }
    if delta.defeat_guard > 0 {
        list.push(format!(
            "{} −{}",
            Phrase::GrowthLoss.text(lang),
            delta.defeat_guard
        ));
    }
    for (name, value, sign) in [
        (Phrase::GrowthExcess, delta.heal_percent, '+'),
        (Phrase::GrowthGold, delta.fight_gold_percent, '+'),
        (Phrase::GrowthDiscount, delta.discount_percent, '−'),
        (Phrase::GrowthPayout, delta.sale_percent, '+'),
        (Phrase::GrowthExperience, delta.xp_percent, '+'),
        (Phrase::GrowthQuality, delta.luck_percent, '+'),
        (Phrase::GrowthCards, delta.card_percent, '+'),
        (Phrase::GrowthAggro, delta.aggro_percent, '−'),
        (Phrase::GrowthSpeed, delta.speed_percent, '+'),
        (Phrase::GrowthReach, delta.portal_percent, '+'),
    ] {
        if value > 0 {
            list.push(format!("{} {sign}{value} %", name.text(lang)));
        }
    }
    list.join(" · ")
}
