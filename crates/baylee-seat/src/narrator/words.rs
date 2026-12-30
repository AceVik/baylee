//! The English words the narrator uses for the engine's names: steps,
//! keywords, counters, colours, types and the prompts of choices.
//!
//! Written here rather than borrowed from client-core's phrase tables
//! because those are a person's labels ("Main 1", a keyword icon), and a
//! model reads the Comprehensive Rules' words best: "precombat main phase"
//! (CR 505.1), "declare blockers step". Stage 1b of the design moves the
//! option labels into one describer for both; until then this is the
//! second path, named as such.

use baylee_cards_dsl::KeywordSet;
use baylee_client_core::interaction::{PileUse, Reselect};
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;
use baylee_core::types::{SupertypeSet, TypeSet};
use baylee_engine::choice::{CardTotal, ChoicePrompt, Measure};
use baylee_view::{CounterKind, PermanentMark, Phase, Step};

/// A step or phase by its name in the rules (CR 500.1, 505.1, 506.1).
#[must_use]
pub const fn step_name(phase: Phase, step: Step) -> &'static str {
    match (phase, step) {
        (_, Step::Untap) => "untap step",
        (_, Step::Upkeep) => "upkeep",
        (_, Step::Draw) => "draw step",
        (Phase::SecondMain, _) => "postcombat main phase",
        (_, Step::Main) => "precombat main phase",
        (_, Step::CombatBegin) => "beginning of combat step",
        (_, Step::DeclareAttackers) => "declare attackers step",
        (_, Step::DeclareBlockers) => "declare blockers step",
        (_, Step::CombatDamageFirst) => "first-strike combat damage step",
        (_, Step::CombatDamage) => "combat damage step",
        (_, Step::CombatEnd) => "end of combat step",
        (_, Step::End) => "end step",
        (_, Step::Cleanup) => "cleanup step",
    }
}

/// A phase in words, for the marks the list since the last decision puts
/// where the phase changes (CR 500.1).
#[must_use]
pub const fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Beginning => "beginning phase",
        Phase::FirstMain => "precombat main phase",
        Phase::Combat => "combat",
        Phase::SecondMain => "postcombat main phase",
        Phase::Ending => "ending phase",
    }
}

/// A step or phase by the short name a model writes in `stops` and
/// `until` (`main1`, `attackers`, `end_step`): the header says the step
/// in the words the model answers with.
#[must_use]
pub const fn step_id(phase: Phase, step: Step) -> &'static str {
    match (phase, step) {
        (_, Step::Untap) => "untap",
        (_, Step::Upkeep) => "upkeep",
        (_, Step::Draw) => "draw",
        (Phase::SecondMain, _) => "main2",
        (_, Step::Main) => "main1",
        (_, Step::CombatBegin) => "combat_begin",
        (_, Step::DeclareAttackers) => "attackers",
        (_, Step::DeclareBlockers) => "blockers",
        (_, Step::CombatDamageFirst | Step::CombatDamage) => "damage",
        (_, Step::CombatEnd) => "combat_end",
        (_, Step::End) => "end_step",
        (_, Step::Cleanup) => "cleanup",
    }
}

/// Every keyword the engine keeps as a bit, by its English name.
///
/// A positive list, so `every_keyword_a_card_prints_has_a_name` holds it
/// to the pool: a keyword a card carries and this table lacks fails there
/// rather than going silent on a board.
pub const KEYWORDS: [(KeywordSet, &str); 98] = [
    (KeywordSet::CONVOKE, "convoke"),
    (KeywordSet::DEMONSTRATE, "demonstrate"),
    (KeywordSet::STORM, "storm"),
    (KeywordSet::READ_AHEAD, "read ahead"),
    (KeywordSet::FLYING, "flying"),
    (KeywordSet::FIRST_STRIKE, "first strike"),
    (KeywordSet::DOUBLE_STRIKE, "double strike"),
    (KeywordSet::DEATHTOUCH, "deathtouch"),
    (KeywordSet::HASTE, "haste"),
    (KeywordSet::HEXPROOF, "hexproof"),
    (KeywordSet::INDESTRUCTIBLE, "indestructible"),
    (KeywordSet::LIFELINK, "lifelink"),
    (KeywordSet::MENACE, "menace"),
    (KeywordSet::REACH, "reach"),
    (KeywordSet::TRAMPLE, "trample"),
    (KeywordSet::VIGILANCE, "vigilance"),
    (KeywordSet::DEFENDER, "defender"),
    (KeywordSet::FLASH, "flash"),
    (KeywordSet::SHROUD, "shroud"),
    (KeywordSet::FEAR, "fear"),
    (KeywordSet::INTIMIDATE, "intimidate"),
    (KeywordSet::SHADOW, "shadow"),
    (KeywordSet::HORSEMANSHIP, "horsemanship"),
    (KeywordSet::INFECT, "infect"),
    (KeywordSet::WITHER, "wither"),
    (KeywordSet::PERSIST, "persist"),
    (KeywordSet::UNDYING, "undying"),
    (KeywordSet::PROWESS, "prowess"),
    (KeywordSet::SKULK, "skulk"),
    (KeywordSet::FLANKING, "flanking"),
    (KeywordSet::CHANGELING, "changeling"),
    (KeywordSet::PARTNER, "partner"),
    (KeywordSet::UNBLOCKABLE, "can't be blocked"),
    (KeywordSet::UNCOUNTERABLE, "can't be countered"),
    (KeywordSet::REBOUND, "rebound"),
    (KeywordSet::PROTECTION_BLACK, "protection from black"),
    (KeywordSet::DAYBOUND, "daybound"),
    (KeywordSet::NIGHTBOUND, "nightbound"),
    (KeywordSet::CANT_BLOCK, "can't block"),
    (KeywordSet::STORIED, "storied"),
    (KeywordSet::SPLIT_SECOND, "split second"),
    (KeywordSet::ASCEND, "ascend"),
    (KeywordSet::CANT_ATTACK, "can't attack"),
    (KeywordSet::PLAINSWALK, "plainswalk"),
    (KeywordSet::ISLANDWALK, "islandwalk"),
    (KeywordSet::SWAMPWALK, "swampwalk"),
    (KeywordSet::MOUNTAINWALK, "mountainwalk"),
    (KeywordSet::FORESTWALK, "forestwalk"),
    (KeywordSet::BANDING, "banding"),
    (KeywordSet::PHASING, "phasing"),
    (KeywordSet::DEVOID, "devoid"),
    (KeywordSet::RANGELING, "rangeling"),
    (KeywordSet::MAYHEM, "mayhem"),
    (KeywordSet::PROVOKE, "provoke"),
    (KeywordSet::BATTLE_CRY, "battle cry"),
    (KeywordSet::DETHRONE, "dethrone"),
    (KeywordSet::MELEE, "melee"),
    (KeywordSet::MENTOR, "mentor"),
    (KeywordSet::TRAINING, "training"),
    (KeywordSet::MYRIAD, "myriad"),
    (KeywordSet::EXTORT, "extort"),
    (KeywordSet::ENLIST, "enlist"),
    (KeywordSet::INGEST, "ingest"),
    (KeywordSet::RENOWN, "renown"),
    (KeywordSet::MODULAR, "modular"),
    (KeywordSet::SOULBOND, "soulbond"),
    (KeywordSet::EXPLOIT, "exploit"),
    (KeywordSet::EVOLVE, "evolve"),
    (KeywordSet::BLOODTHIRST, "bloodthirst"),
    (KeywordSet::WARP, "warp"),
    (KeywordSet::DEVOUR, "devour"),
    (KeywordSet::SPREE, "spree"),
    (KeywordSet::RETRACE, "retrace"),
    (KeywordSet::RIOT, "riot"),
    (KeywordSet::UNLEASH, "unleash"),
    (KeywordSet::UMBRA_ARMOR, "umbra armor"),
    (KeywordSet::MOBILIZE, "mobilize"),
    (KeywordSet::TRANSMUTE, "transmute"),
    (KeywordSet::SCAVENGE, "scavenge"),
    (KeywordSet::FIREBENDING, "firebending"),
    (KeywordSet::FREERUNNING, "freerunning"),
    (KeywordSet::SNEAK, "sneak"),
    (KeywordSet::SUNBURST, "sunburst"),
    (KeywordSet::RAVENOUS, "ravenous"),
    (KeywordSet::GRAFT, "graft"),
    (KeywordSet::OUTLAST, "outlast"),
    (KeywordSet::AFTERLIFE, "afterlife"),
    (KeywordSet::AFFLICT, "afflict"),
    (KeywordSet::REINFORCE, "reinforce"),
    (KeywordSet::SPLICE, "splice"),
    (KeywordSet::AWAKEN, "awaken"),
    (KeywordSet::CONSPIRE, "conspire"),
    (KeywordSet::CIPHER, "cipher"),
    (KeywordSet::CHAMPION, "champion"),
    (KeywordSet::TRIBUTE, "tribute"),
    (
        KeywordSet::ALL_NONBASIC_LAND_TYPES,
        "every nonbasic land type",
    ),
    (KeywordSet::ASSIST, "assist"),
    (KeywordSet::DECAYED, "decayed"),
];

/// The keywords in `bits` (a view's projected keywords), in table order.
/// A bit the table does not name is said as "another keyword", never
/// dropped.
#[must_use]
pub fn keywords(bits: u128) -> Vec<&'static str> {
    let mut named = 0_u128;
    let mut words: Vec<&'static str> = KEYWORDS
        .iter()
        .filter(|(k, _)| bits & k.bits() != 0)
        .map(|(k, word)| {
            named |= k.bits();
            *word
        })
        .collect();
    if bits & !named != 0 {
        words.push("another keyword");
    }
    words
}

/// A mark a permanent carries, as the rules call it.
#[must_use]
pub const fn mark(mark: PermanentMark) -> &'static str {
    match mark {
        PermanentMark::Monstrous => "monstrous",
        PermanentMark::Renowned => "renowned",
        PermanentMark::Saddled => "saddled",
        PermanentMark::Solved => "solved",
        PermanentMark::Harnessed => "harnessed",
        PermanentMark::Goaded => "goaded",
        PermanentMark::Returning => "returns to the battlefield by itself",
    }
}

/// A counter by its English name, singular ("+1/+1", "lore").
#[must_use]
pub fn counter(kind: CounterKind) -> String {
    match kind {
        CounterKind::Plus { .. } | CounterKind::Minus { .. } => kind.badge().into_owned(),
        CounterKind::Loyalty => "loyalty".into(),
        CounterKind::Lore => "lore".into(),
        CounterKind::Time => "time".into(),
        CounterKind::Charge => "charge".into(),
        CounterKind::Poison => "poison".into(),
        CounterKind::Energy => "energy".into(),
        CounterKind::Rad => "rad".into(),
        CounterKind::Lifelink => "lifelink".into(),
        CounterKind::Deathtouch => "deathtouch".into(),
        CounterKind::Flying => "flying".into(),
        CounterKind::Shadow => "shadow".into(),
        CounterKind::Indestructible => "indestructible".into(),
        CounterKind::FirstStrike => "first strike".into(),
        CounterKind::DoubleStrike => "double strike".into(),
        CounterKind::Haste => "haste".into(),
        CounterKind::Hexproof => "hexproof".into(),
        CounterKind::Menace => "menace".into(),
        CounterKind::Reach => "reach".into(),
        CounterKind::Trample => "trample".into(),
        CounterKind::Vigilance => "vigilance".into(),
        CounterKind::Hone => "hone".into(),
        CounterKind::Stun => "stun".into(),
        CounterKind::Finality => "finality".into(),
        CounterKind::Bore => "bore".into(),
        CounterKind::Shield => "shield".into(),
        CounterKind::Defense => "defense".into(),
        CounterKind::Level => "level".into(),
        CounterKind::Custom(id) => baylee_cards_dsl::counters::ASSIGNED
            .iter()
            .find(|(_, assigned)| {
                matches!(assigned, baylee_cards_dsl::CounterKind::Custom(own) if u32::from(*own) == id)
            })
            .map_or("other", |(name, _)| name)
            .into(),
    }
}

/// A mana colour's letter, as a model answers with it.
#[must_use]
pub const fn color_letter(color: ManaColor) -> &'static str {
    match color {
        ManaColor::White => "W",
        ManaColor::Blue => "U",
        ManaColor::Black => "B",
        ManaColor::Red => "R",
        ManaColor::Green => "G",
        ManaColor::Colorless => "C",
    }
}

/// A mana colour's name.
#[must_use]
pub const fn color_name(color: ManaColor) -> &'static str {
    match color {
        ManaColor::White => "white",
        ManaColor::Blue => "blue",
        ManaColor::Black => "black",
        ManaColor::Red => "red",
        ManaColor::Green => "green",
        ManaColor::Colorless => "colorless",
    }
}

/// The card types of an object in lower case, with the legendary
/// supertype: "legendary artifact creature", "instant".
#[must_use]
pub fn types(types: TypeSet, supertypes: SupertypeSet) -> String {
    supertypes
        .words()
        .chain(types.words())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The subtypes of an object, capitalised as printed ("Goblin Warrior").
#[must_use]
pub fn subtypes(subtypes: baylee_core::types::SubtypeSet) -> String {
    subtypes
        .iter()
        .filter_map(baylee_core::generated::subtypes::name)
        .collect::<Vec<_>>()
        .join(" ")
}

fn replacement_prompt(event: &str) -> String {
    format!("Choose the source whose replacement applies to this {event}")
}

/// What a choice of cards from or onto a library asks, saying whose library
/// it is: `whose` is "your" or "P2's", the cards' owner's (CR 400.3), since a
/// search may go through another player's (Bribery). Any other prompt is
/// said as [`choice_prompt`] says it.
#[must_use]
pub fn library_choice_prompt(prompt: ChoicePrompt, whose: &str) -> String {
    match prompt {
        ChoicePrompt::SearchLibrary => format!("Search {whose} library: choose the cards to find"),
        ChoicePrompt::SearchLibraryOrGraveyard => {
            format!("Search {whose} library and graveyard: choose a card to find")
        }
        ChoicePrompt::SearchLibraryTappedAndHand => format!(
            "Search {whose} library: choose up to 2 cards (the first enters the battlefield \
             tapped, the second goes into your hand)"
        ),
        ChoicePrompt::PutBackOnTop => {
            format!("Choose the cards to put back on top of {whose} library")
        }
        ChoicePrompt::PutOnBottom => {
            format!("Choose the cards to put on the bottom of {whose} library")
        }
        ChoicePrompt::PutIntoHand => format!("Choose the cards to put into {whose} hand"),
        other => choice_prompt(other),
    }
}

/// The band question of an attacker with banding, where some attacker
/// offered has none: a band holds any number with banding and at most one
/// without (CR 702.22c), which the question's bound alone cannot say once
/// both kinds are offered.
#[must_use]
pub fn band_prompt_with_one_unbanded() -> String {
    "Choose the attackers to join the band: any number with banding and at most one without \
     (choose none and it attacks alone)"
        .into()
}

/// What a [`ChoicePrompt`] asks, as an instruction.
#[must_use]
#[allow(clippy::too_many_lines)] // flat exhaustive dispatch over every ChoicePrompt variant
pub fn choice_prompt(prompt: ChoicePrompt) -> String {
    match prompt {
        ChoicePrompt::EntryOrder => "Choose the permanent whose entry replacements are applied first".into(),
        ChoicePrompt::EntryReplacement => "Choose the source whose entry replacement applies next".into(),
        ChoicePrompt::Dredge => {
            "Choose a card in your graveyard to dredge instead of drawing; choose none to draw"
                .into()
        }
        ChoicePrompt::DrawReplacement => replacement_prompt("card draw"),
        ChoicePrompt::LifeGainReplacement => replacement_prompt("life gain"),
        ChoicePrompt::CommandCard => "Choose the card the affected player must play".into(),
        ChoicePrompt::NewHost { .. } => {
            "Choose an object for the Aura to enchant (not a target)".into()
        }
        ChoicePrompt::CastFaceDown {
            x,
            paid,
            fixed_cost,
        } => cast_face_down_prompt(x, paid, fixed_cost),
        ChoicePrompt::TappedForCounters {
            kind: baylee_cards_dsl::CounterKind::Time,
        } => "Time travel: choose the permanents and suspended cards that each get one more time counter; which of the others lose one is asked next".into(),
        ChoicePrompt::TappedForCounters { kind } => format!("Choose permanents tapped this way to receive one {} each (not targets)", baylee_client_core::interaction::counter_label(kind, baylee_client_core::Lang::En)),
        ChoicePrompt::Proliferate => "Choose permanents to give one additional counter of each kind already present".into(),
        ChoicePrompt::RevealDiscard => "Choose discards to reveal with Nephalia Academy; unselected cards use Library of Leng and stay hidden".into(),
        ChoicePrompt::SearchLibrary
        | ChoicePrompt::SearchLibraryOrGraveyard
        | ChoicePrompt::SearchLibraryTappedAndHand
        | ChoicePrompt::PutBackOnTop
        | ChoicePrompt::PutOnBottom => {
            library_choice_prompt(prompt, "your")
        }
        ChoicePrompt::Wish => "Choose a card from outside the game".into(),
        ChoicePrompt::Delve => "Choose cards to exile from your graveyard for delve".into(),
        ChoicePrompt::CostSacrifice => "Choose what to sacrifice to pay the cost".into(),
        ChoicePrompt::SacrificeFor { player } => {
            format!(
                "Choose the permanents that seat {} sacrifices",
                player.get()
            )
        }
        ChoicePrompt::CostDiscard => "Choose the cards to discard to pay the cost".into(),
        ChoicePrompt::CostTap => "Choose what to tap to pay the cost".into(),
        ChoicePrompt::CostTapExactlyOrNone { count } => {
            format!("Choose exactly {count} permanents to tap, or choose none")
        }
        ChoicePrompt::CostReturn => {
            "Choose what to return to its owner's hand to pay the cost".into()
        }
        ChoicePrompt::CostExile => "Choose the cards to exile to pay the cost".into(),
        ChoicePrompt::CostRemoveCounter => {
            "Choose a permanent to remove a counter from to pay the cost".into()
        }
        ChoicePrompt::LeaveTapped => "Choose the permanents that stay tapped".into(),
        ChoicePrompt::Untap => "Choose the permanents that untap".into(),
        ChoicePrompt::Band { .. } => {
            "Choose the attackers to join the band (choose none and it attacks alone)".into()
        }
        ChoicePrompt::CamouflagePile { pile, of } => format!(
            "Camouflage, instead of declaring blockers: choose the creatures for pile {pile} of \
             {of}. Each pile is then assigned to a different attacker at random, and each \
             creature in it that can block that attacker does so"
        ),
        ChoicePrompt::LeftPile => {
            "Choose the creatures for the \"left\" pile; the rest form the \"right\" pile".into()
        }
        ChoicePrompt::BlockWith { .. } => {
            "Choose the attacking creature it blocks (choose none and it stays out of combat)"
                .into()
        }
        ChoicePrompt::OneOfType { card_type } => {
            format!("Choose one {}", types(card_type, SupertypeSet::EMPTY))
        }
        ChoicePrompt::RevealOrEnterTapped => {
            "Choose a card to reveal (choose none and it enters tapped)".into()
        }
        ChoicePrompt::Amplify => {
            "Amplify: choose any number of matching cards from your hand to reveal for +1/+1 \
             counters (choose none to reveal nothing)"
                .into()
        }
        ChoicePrompt::Devour { factor } => {
            if factor == 0 {
                "Devour X: choose any number of matching permanents you control to sacrifice \
                 (receives X +1/+1 counters for each sacrificed, where X is the number sacrificed; \
                 choose none to sacrifice nothing)"
                    .into()
            } else {
                format!(
                    "Devour {factor}: choose any number of matching permanents you control to \
                     sacrifice for {factor} +1/+1 counter{} each (choose none to sacrifice nothing)",
                    if factor == 1 { "" } else { "s" }
                )
            }
        }
        ChoicePrompt::ManifestDread => {
            "Manifest dread: choose one card to manifest face down onto the battlefield (the \
             remaining looked-at card goes to your graveyard)"
                .into()
        }
        ChoicePrompt::ChooseRingBearer => {
            "The Ring tempts you: choose a creature you control to become your Ring-bearer".into()
        }
        ChoicePrompt::Splice => {
            "Splice: choose any number of splice cards from your hand to reveal and splice onto \
             this spell (choose none to splice nothing)"
                .into()
        }
        ChoicePrompt::CipherEncode => {
            "Cipher: choose up to one creature you control to encode the exiled card onto \
             (choose none to leave it in exile unencoded)"
                .into()
        }
        ChoicePrompt::Champion => {
            "Champion: choose another matching permanent you control to exile (choose none to \
             sacrifice this permanent instead)"
                .into()
        }
        ChoicePrompt::PutIntoHand => "Choose the cards to put into your hand".into(),
        ChoicePrompt::PlayFromExile => "Choose a card to play from exile".into(),
        ChoicePrompt::PutOntoBattlefield => "Choose the cards to put onto the battlefield".into(),
        ChoicePrompt::FromGraveyard => "Choose cards from the graveyard".into(),
        ChoicePrompt::Discard => "Choose the cards to discard".into(),
        ChoicePrompt::PutIntoGraveyard => "Choose the cards to put into the graveyard".into(),
        ChoicePrompt::FirstPile => {
            "Separate the cards into two piles: choose the cards of the first pile (the rest \
             form the second)"
                .into()
        }
        ChoicePrompt::CostSaddle { power } => {
            format!("Choose creatures to tap to saddle (total power {power} or more)")
        }
        ChoicePrompt::CostCrew { power } => {
            format!("Choose creatures to tap to crew (total power {power} or more)")
        }
        ChoicePrompt::CollectEvidence { mana_value } => {
            format!(
                "Collect evidence {mana_value}: exile cards from your graveyard with total mana value {mana_value} or more"
            )
        }
        ChoicePrompt::LookAtLibrary => "Inspect the library cards, then confirm without selecting any".into(),
        ChoicePrompt::Behold | ChoicePrompt::BeholdOrPay { .. } => {
            "Behold: choose a matching permanent you control or reveal a matching hand card".into()
        }
        ChoicePrompt::LookAtHand => hand_choice_prompt(0).into(),
        ChoicePrompt::RemoveLandCounters => "Choose a land to remove its counters from".into(),
        ChoicePrompt::Keep => "Choose hand cards to keep; discard the rest".into(),
        ChoicePrompt::KeepLands => "Choose lands to keep; sacrifice the rest".into(),
        ChoicePrompt::KeepCreatures => "Choose creatures to keep; sacrifice the rest".into(),
        ChoicePrompt::KeepPermanents => "Choose permanents to keep; sacrifice the rest".into(),
        ChoicePrompt::Amass => "Choose an Army to receive the amass counters".into(),
        ChoicePrompt::Vote => {
            "Vote: choose the one you vote for. Every earlier ballot is public and in the log"
                .into()
        }
        ChoicePrompt::Waterbend => {
            "Choose untapped artifacts and/or creatures to tap for waterbend".into()
        }
        ChoicePrompt::OpeningHandAction => "Use one opening-hand action or select nothing to pass".into(),
        ChoicePrompt::Generic => "Choose cards".into(),
    }
}

fn cast_face_down_prompt(
    x: u32,
    paid: [u32; 6],
    fixed_cost: baylee_core::mana::ManaCost,
) -> String {
    format!(
        "Choose a creature to cast face down, or choose none to decline. X = {x}; actual total mana paid (white, blue, black, red, green, colorless): {paid:?}; fixed activation cost: {fixed_cost}"
    )
}

/// Private hand inspection either ends at confirmation or names the discard.
#[must_use]
pub const fn hand_choice_prompt(max: u8) -> &'static str {
    if max == 0 {
        "Inspect the hand, then confirm with no cards selected"
    } else {
        "Inspect the hand, then choose the cards for its owner to discard"
    }
}

/// The total power a choice of cards asks for.
pub(super) fn power_asked_for(total: Option<&CardTotal>) -> Option<i32> {
    total
        .filter(|total| total.of == Measure::Power)
        .and_then(|total| total.at_least)
}

/// A cost paid by tapping creatures with a total power (teamwork N).
pub(super) fn tap_for_power(power: i32) -> String {
    format!("Choose creatures to tap to pay the cost (total power {power} or more)")
}

/// The two questions about objects of "you may reselect which player or
/// permanent that creature is attacking" (CR 508.7).
#[must_use]
pub const fn reselect_prompt(about: Reselect) -> &'static str {
    match about {
        Reselect::Creature => {
            "Choose an attacking creature that should attack something else; choose none to leave \
             the rest as they are"
        }
        Reselect::Attacked => {
            "Choose the planeswalker or battle the creature attacks instead; choose none to have \
             it attack the player"
        }
    }
}

/// What becomes of the pile chosen, and of the other one, `named` saying a
/// player.
#[must_use]
pub fn pile_use(used: Option<PileUse>, named: impl Fn(PlayerId) -> String) -> String {
    match used {
        Some(PileUse::Hand { of: Some(player) }) => {
            let player = named(player);
            format!(
                "it goes into the hand of {player}, and the other pile goes into that player's \
                 graveyard."
            )
        }
        Some(PileUse::Hand { of: None }) => {
            "it goes into your hand, and the other pile goes into the graveyard.".into()
        }
        Some(PileUse::Destroyed) => "its permanents are destroyed.".into(),
        Some(PileUse::Sacrificed) => "its permanents are sacrificed.".into(),
        Some(PileUse::Exiled) => {
            "it is exiled, and the other pile goes onto the battlefield.".into()
        }
        Some(PileUse::Other) | None => "the ability or spell says what becomes of it.".into(),
    }
}

/// What a card total counts.
#[must_use]
pub const fn measure(of: Measure) -> &'static str {
    match of {
        Measure::Power => "power",
        Measure::Toughness => "toughness",
        Measure::ManaValue => "mana value",
    }
}

/// `n` and the noun, pluralised with an `s` when `n` is not one.
#[must_use]
pub fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_receipt_distinguishes_total_payment_from_x_and_fixed_cost() {
        let text = choice_prompt(ChoicePrompt::CastFaceDown {
            x: 3,
            paid: [1, 0, 0, 2, 0, 0],
            fixed_cost: baylee_core::mana::ManaCost::default(),
        });
        assert!(text.contains("X = 3"));
        assert!(text.contains("actual total mana paid"));
        assert!(text.contains("[1, 0, 0, 2, 0, 0]"));
        assert!(text.contains("fixed activation cost"));
        assert!(text.contains("choose none to decline"));
        assert!(choice_prompt(ChoicePrompt::CommandCard).contains("affected player"));
    }

    #[test]
    fn private_hand_choices_distinguish_inspection_from_discard() {
        assert!(hand_choice_prompt(0).contains("no cards selected"));
        let discard = hand_choice_prompt(1);
        assert!(discard.contains("choose the cards"));
        assert!(discard.contains("owner to discard"));
        assert!(!discard.contains("no cards selected"));
    }

    /// A vote says it is one, and that the ballots before it are known
    /// (CR 701.38a, 608.2d): the log tells each as it is cast.
    #[test]
    fn a_vote_says_it_is_a_vote() {
        let text = choice_prompt(ChoicePrompt::Vote);
        assert!(text.starts_with("Vote"));
        assert!(text.contains("earlier ballot"));
    }

    /// A draw can be replaced (K12): dredge is optional and says what naming
    /// none does, and the order of several replacements is a question about
    /// the draw, not about an entry.
    #[test]
    fn the_draw_questions_say_what_they_decide() {
        assert!(choice_prompt(ChoicePrompt::Dredge).contains("choose none to draw"));
        assert!(choice_prompt(ChoicePrompt::DrawReplacement).contains("card draw"));
        assert!(choice_prompt(ChoicePrompt::LifeGainReplacement).contains("life gain"));
    }

    /// The pool's keywords all have a name here: a card that prints one the
    /// table lacks would reach a model as "another keyword".
    #[test]
    fn every_keyword_a_card_prints_has_a_name() {
        let named = KEYWORDS.iter().fold(0_u128, |all, (k, _)| all | k.bits());
        let mut faces = 0;
        for card in baylee_cards::pool::rows() {
            let index = baylee_core::ids::CardIndex::new(card.index);
            let Some(def) = baylee_cards::by_index(index) else {
                continue;
            };
            for face in 0..def.faces.len() {
                faces += 1;
                let bits = def.keywords_for_face(face).bits();
                assert_eq!(
                    bits & !named,
                    0,
                    "{} prints a keyword the narrator cannot name",
                    def.name()
                );
            }
        }
        assert!(faces > 1000, "the pool walk read {faces} faces");
    }

    #[test]
    fn keyword_bits_are_distinct_and_unnamed_bits_are_said() {
        let mut seen = 0_u128;
        for (k, word) in KEYWORDS {
            assert_eq!(seen & k.bits(), 0, "{word} shares a bit");
            seen |= k.bits();
        }
        assert_eq!(
            keywords(KeywordSet::FLYING.bits() | KeywordSet::VIGILANCE.bits()),
            ["flying", "vigilance"]
        );
        assert_eq!(keywords(KeywordSet::MAYHEM.bits()), ["mayhem"]);
        assert_eq!(KeywordSet::MAYHEM.bits(), 1_u128 << 51);
        assert_eq!(keywords(KeywordSet::ASSIST.bits()), ["assist"]);
        assert_eq!(keywords(KeywordSet::DECAYED.bits()), ["decayed"]);
        let unnamed = 1_u128 << (!seen).trailing_zeros();
        assert_eq!(keywords(unnamed), ["another keyword"]);
    }
}
