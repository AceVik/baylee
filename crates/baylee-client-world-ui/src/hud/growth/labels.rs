//! Presentation names live here. Numeric benefits, including traditions
//! and per-rank bonuses, come from the shared progression rules.
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::glyph;
use baylee_world_protocol::rpg::{Attribute, Rune, Talent, TalentEffects, Tree};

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
        Talent::MysticSocket
        | Talent::SurvivalSocket
        | Talent::SummoningSocket
        | Talent::FateSocket
        | Talent::TradeSocket
        | Talent::ExplorationSocket => Phrase::GrowthSocket,
        Talent::Insight => Phrase::GrowthInsight,
        Talent::Clarity => Phrase::GrowthClarity,
        Talent::Oracle => Phrase::GrowthOracle,
        Talent::Memory => Phrase::GrowthMemory,
        Talent::Starlight => Phrase::GrowthStarlight,
        Talent::Sanctuary => Phrase::GrowthSanctuary,
        Talent::Archmage => Phrase::GrowthArchmage,
        Talent::Mending => Phrase::GrowthMending,
        Talent::Endurance => Phrase::GrowthEndurance,
        Talent::Lifebloom => Phrase::GrowthLifebloom,
        Talent::Bulwark => Phrase::GrowthBulwark,
        Talent::Resolve => Phrase::GrowthResolve,
        Talent::Kinship => Phrase::GrowthKinship,
        Talent::Immortal => Phrase::GrowthImmortal,
        Talent::Pack => Phrase::GrowthPack,
        Talent::Offering => Phrase::GrowthOffering,
        Talent::Wildcall => Phrase::GrowthWildcall,
        Talent::Hoard => Phrase::GrowthHoard,
        Talent::Pact => Phrase::GrowthPact,
        Talent::Fortune => Phrase::GrowthFortune,
        Talent::Beastlord => Phrase::GrowthBeastlord,
        Talent::Prosperity => Phrase::GrowthProsperity,
        Talent::Curiosity => Phrase::GrowthCuriosity,
        Talent::Windfall => Phrase::GrowthWindfall,
        Talent::Archivist => Phrase::GrowthArchivist,
        Talent::Omen => Phrase::GrowthOmen,
        Talent::Patronage => Phrase::GrowthPatronage,
        Talent::Destiny => Phrase::GrowthDestiny,
        Talent::Appraisal => Phrase::GrowthAppraisal,
        Talent::Influence => Phrase::GrowthInfluence,
        Talent::Silks => Phrase::GrowthSilks,
        Talent::Embassy => Phrase::GrowthEmbassy,
        Talent::Caravan => Phrase::GrowthCaravan,
        Talent::Wayfarer => Phrase::GrowthWayfarer,
        Talent::Guildmaster => Phrase::GrowthGuildmaster,
        Talent::Sprint => Phrase::GrowthSprint,
        Talent::Ambush => Phrase::GrowthAmbush,
        Talent::Horizon => Phrase::GrowthHorizon,
        Talent::Moonwalk => Phrase::GrowthMoonwalk,
        Talent::Pathfinder => Phrase::GrowthPathfinder,
        Talent::Stargazer => Phrase::GrowthStargazer,
        Talent::Trailblazer => Phrase::GrowthTrailblazer,
    }
}

pub(super) fn rune(rune: Rune) -> Phrase {
    match rune {
        Rune::Prism => Phrase::GrowthRunePrism,
        Rune::Heart => Phrase::GrowthRuneHeart,
        Rune::Fang => Phrase::GrowthRuneFang,
        Rune::Star => Phrase::GrowthRuneStar,
        Rune::Crown => Phrase::GrowthRuneCrown,
        Rune::Feather => Phrase::GrowthRuneFeather,
        Rune::Ember => Phrase::GrowthRuneEmber,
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
        _ if node.is_socket() => Phrase::GrowthSocketHelp.text(lang).into(),
        _ => effects(node.effects(), lang),
    };
    if let Some(target) = node.discounts() {
        format!(
            "{text}\n{} · {} −1",
            name(target).text(lang),
            Phrase::GrowthFocus.text(lang)
        )
    } else if node.max_rank() > 1 {
        format!("{} · {text}", Phrase::GrowthPerRank.text(lang))
    } else {
        text
    }
}

pub(crate) fn effects(delta: TalentEffects, lang: Lang) -> String {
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
