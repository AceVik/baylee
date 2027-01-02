//! What one option does, in few words of the player's language.
//!
//! Said is what sets the option apart: every option of one choice shares its
//! subject and its duration, and the card that states them lies beside the
//! question. Where an option pays for something, the price is the option.
//!
//! An instruction this file does not know is `None` and never a guess:
//! nothing of an option is left out in silence. The pool test in
//! `super::tests` names the option, and what it needs is one arm here and one
//! message in `locales/*/interface/choice-words.ftl`.

use baylee_cards_dsl::ability::Trigger;
use baylee_cards_dsl::counters;
use baylee_cards_dsl::effect::{CounterDestination, RemoveCounterCount, RemoveCounterSubject};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, CopyMod, CostPart, CounterKind, Effect, Filter, KeywordSet,
    Modifier, PlayerRel, SearchDest, TargetSpec, TextWordKind,
};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;
use baylee_core::ids::SubtypeId;
use baylee_core::types::TypeSet;

use crate::i18n::{Lang, Phrase};
use crate::interaction::{cost_words, counter_label_counted, sacrifice_words};

/// Where `Effect::AddCounter` puts its counters: on the object the ability
/// aims at (CR 115.1), or on the ability's own source when it aims at none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Onto {
    Target,
    Source,
    /// On the object chosen, or on the source where a player was: which of
    /// them is not known from the card, so the option gets no words.
    Either,
}

impl Onto {
    /// For an ability whose first instance of the word "target" is `spec`.
    ///
    /// A player gets no counter from this instruction: an ability that aims
    /// at a player and nothing else puts them on its source (Jinxed Choker's
    /// "target opponent gains control of this artifact and puts a charge
    /// counter on it"), as the engine's `subjects::names_targets` reads it.
    pub(super) const fn of(spec: Option<&TargetSpec>) -> Self {
        let Some(spec) = spec else {
            return Self::Source;
        };
        match spec {
            TargetSpec::Player(_)
            | TargetSpec::AnyPlayer
            | TargetSpec::PlayerWhoAttackedThisTurn
            | TargetSpec::AnyOpponent
            | TargetSpec::ActiveOpponent
            | TargetSpec::AnyTeammate
            | TargetSpec::PlayerWho(_)
            | TargetSpec::OpponentWithMoreThanActivePlayer(_)
            | TargetSpec::OpponentWithMoreThanPlayer(..) => Self::Source,
            TargetSpec::AnyTarget
            | TargetSpec::PlayerOrObject(_)
            | TargetSpec::OpponentOrObject(_) => Self::Either,
            TargetSpec::Object(_)
            | TargetSpec::ObjectOfEachOpponent(_)
            | TargetSpec::ObjectOfFirstTargetsPlayer(_)
            | TargetSpec::ObjectControlledBy(..)
            | TargetSpec::ObjectOfEventPlayer(_)
            | TargetSpec::Spell(_)
            | TargetSpec::StackOrBattlefield(_)
            | TargetSpec::ObjectOrCardInAnyGraveyard(_)
            | TargetSpec::PermanentOrSuspended(_)
            | TargetSpec::CardInGraveyard(..)
            | TargetSpec::CardInFirstTargetsGraveyard(_)
            | TargetSpec::CardInPlayersGraveyard(..)
            | TargetSpec::CardInGraveyardBelowEvent(..)
            | TargetSpec::CardInGraveyardBelowValue(..)
            | TargetSpec::ThisObject
            | TargetSpec::AbilityOnStack(_)
            | TargetSpec::SpellOrAbility(_)
            | TargetSpec::EventObject => Self::Target,
        }
    }
}

/// The words of an option that carries out `effect`.
pub(super) fn of_effect(lang: Lang, effect: &'static Effect, onto: Onto) -> Option<String> {
    let mut said = Vec::new();
    effect_words(lang, effect, onto, &mut said)?;
    together(lang, said)
}

/// The words of an option to enter as `shape`: "2/2, flying".
pub(super) fn of_shape(lang: Lang, shape: &'static [CopyMod]) -> Option<String> {
    let mut said = Vec::new();
    for fact in shape {
        match fact {
            CopyMod::SetPT(power, toughness) => said.push(format!("{power}/{toughness}")),
            CopyMod::AddSubtype(subtype) => said.push(subtype_name(lang, *subtype)?),
            CopyMod::AddKeyword(gained) => keywords(lang, *gained, &mut said)?,
            CopyMod::AddCounter(kind, n) => said.push(counted_counters(
                lang,
                Phrase::OptionWithCounters,
                *kind,
                u32::from(*n),
            )?),
            _ => return None,
        }
    }
    together(lang, said)
}

/// The words of accepting `otherwise` by paying nothing, for the player who
/// was asked to pay. What happens then is why a player would pay, so an
/// `otherwise` this does not know is `None`, as an unknown option is.
pub(super) fn of_declining(lang: Lang, otherwise: &'static [Effect]) -> Option<String> {
    let counted =
        |phrase: Phrase, n: u32| Some(sentence(&phrase.text_count(lang, usize::try_from(n).ok()?)));
    match otherwise {
        [
            Effect::LoseLife {
                amount: Amount::Fixed(n),
                target,
            },
        ] if *target != PlayerRel::You => counted(Phrase::OptionLoseLife, *n),
        [
            Effect::DealDamage {
                amount: Amount::Fixed(n),
                target: TargetSpec::Player(hit),
            },
        ] if *hit != PlayerRel::You => counted(Phrase::OptionTakeDamage, *n),
        // The ability's controller draws, and the one asked is somebody else
        // (Indulgent Tormentor).
        [
            Effect::DrawCards {
                amount: Amount::Fixed(n),
            },
        ] => counted(Phrase::OptionControllerDraws, *n),
        _ => None,
    }
}

/// The words of an option to pay `cost`.
pub(super) fn of_cost(lang: Lang, cost: &'static CostPart) -> Option<String> {
    price(lang, cost).map(|words| sentence(&words))
}

/// `cost` as something to do, in the same form as every other option.
fn price(lang: Lang, cost: &'static CostPart) -> Option<String> {
    match cost {
        CostPart::Sacrifice(filter) => sacrificed(lang, filter),
        CostPart::Discard(filter) if **filter == Filter::Any => {
            Some(Phrase::OptionDiscard.text_count(lang, 1))
        }
        CostPart::PayLife(n) => Some(Phrase::OptionPayLife.text_count(lang, usize::from(*n))),
        _ => cost_words(cost, lang),
    }
}

fn sacrificed(lang: Lang, filter: &Filter) -> Option<String> {
    if *filter == Filter::ControlledByYou {
        return Some(Phrase::OptionSacrificePermanent.text(lang).to_owned());
    }
    sacrifice_words(filter, lang)
}

/// The words of an instruction that has a player sacrifice something of
/// theirs. It names no controller, as the price of a cost does.
pub(super) fn sacrificed_own(lang: Lang, filter: &Filter) -> Option<String> {
    if *filter == Filter::CREATURE {
        return sacrificed(lang, &Filter::YOUR_CREATURE);
    }
    if *filter == Filter::ARTIFACT {
        return sacrificed(lang, &Filter::YOUR_ARTIFACT);
    }
    if *filter == Filter::NONTOKEN_CREATURE {
        return Some(
            Phrase::OptionSacrificeNontokenCreature
                .text(lang)
                .to_owned(),
        );
    }
    sacrificed(lang, filter)
}

/// `words` as a row begins: the first letter large, in the scripts that have
/// one.
fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// `words` as they stand inside a row: a price begins large where it stands
/// alone.
fn inside(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

/// The words of an option that does nothing.
pub(super) fn nothing(lang: Lang) -> String {
    sentence(Phrase::OptionNothing.text(lang))
}

/// `said` in one row, each thing once.
pub(super) fn together(lang: Lang, mut said: Vec<String>) -> Option<String> {
    // "Up to one target creature and this creature each gain first strike"
    // is two instructions and one thing to read.
    let mut seen: Vec<String> = Vec::new();
    said.retain(|words| {
        let new = !seen.contains(words);
        if new {
            seen.push(words.clone());
        }
        new
    });
    said.into_iter()
        .reduce(|first, second| Phrase::OptionTogether.fill(lang, &[&first, &second]))
        .map(|words| sentence(&words))
}

#[expect(
    clippy::too_many_lines,
    reason = "one arm per instruction an option carries out"
)]
fn effect_words(
    lang: Lang,
    effect: &'static Effect,
    onto: Onto,
    said: &mut Vec<String>,
) -> Option<()> {
    let one = |phrase: Phrase| phrase.text(lang).to_owned();
    let counted = |phrase: Phrase, n: u32| Some(phrase.text_count(lang, usize::try_from(n).ok()?));
    let words = match effect {
        Effect::Sequence(steps) => {
            if let Some(words) = eruption(lang, steps) {
                said.push(words);
                return Some(());
            }
            for step in *steps {
                effect_words(lang, step, onto, said)?;
            }
            return Some(());
        }
        Effect::PumpTarget {
            power,
            toughness,
            keywords: gained,
            ..
        }
        | Effect::PumpTargetSlot {
            power,
            toughness,
            keywords: gained,
            ..
        } => return pump(lang, *power, *toughness, *gained, said),
        Effect::PumpFilter {
            filter,
            controlled_by: None,
            power,
            toughness,
            keywords: gained,
            ..
        } if own_subject(filter) => return pump(lang, *power, *toughness, *gained, said),
        Effect::ModifySource { modifier, .. } | Effect::ModifyTargets { modifier, .. } => {
            return modifier_words(lang, modifier, said);
        }
        Effect::CreateContinuousEffect {
            filter, modifier, ..
        } if own_subject(filter) => return modifier_words(lang, modifier, said),
        Effect::ProtectionFromChosenColor { .. } => one(Phrase::AbilityProtectionChosen),
        Effect::TapTarget => one(Phrase::OptionTap),
        Effect::UntapTarget | Effect::UntapSelf => one(Phrase::OptionUntap),
        Effect::AddCounter {
            kind,
            amount: Amount::Fixed(n),
        } => match onto {
            Onto::Target => counted_counters(lang, Phrase::OptionPutCounters, *kind, *n)?,
            Onto::Source => counted_counters(lang, Phrase::OptionPutCountersHere, *kind, *n)?,
            Onto::Either => return None,
        },
        Effect::AddCounter {
            kind,
            amount: EACH_AGE,
        } if onto == Onto::Source => {
            let price = counted_counters(lang, Phrase::OptionPutCountersHere, *kind, 1)?;
            upkeep(lang, Some(price))
        }
        Effect::AddCounterSource {
            kind,
            amount: Amount::Fixed(n),
        } => counted_counters(lang, Phrase::OptionPutCountersHere, *kind, *n)?,
        Effect::AddCounterFilter {
            filter: Filter::Reference,
            kind,
            amount: Amount::Fixed(n),
        } => counted_counters(lang, Phrase::OptionPutCountersOnIt, *kind, *n)?,
        Effect::RemoveCounters {
            subject: RemoveCounterSubject::Targets,
            kind: Some(kind),
            count: RemoveCounterCount::Exact(Amount::Fixed(n)),
        } => counted_counters(lang, Phrase::OptionRemoveCountersTarget, *kind, *n)?,
        Effect::RemoveCounterSelf { kind, n } => {
            counted_counters(lang, Phrase::OptionRemoveCounters, *kind, u32::from(*n))?
        }
        Effect::DestroyAll { filter, .. } => one(destroyed(filter)?),
        Effect::DestroyLandsWithoutCreatureRegeneration => one(destroyed(&Filter::LAND)?),
        Effect::ExileAll {
            filter,
            linked: false,
        } => one(exiled(filter)?),
        Effect::DealDamageEach {
            amount: Amount::Fixed(n),
            filter,
        } => {
            let phrase = if **filter == Filter::ATTACKING_CREATURE {
                Phrase::OptionDamageAttackers
            } else if **filter == Filter::And(&[Filter::CREATURE, Filter::Blocking]) {
                Phrase::OptionDamageBlockers
            } else {
                return None;
            };
            counted(phrase, *n)?
        }
        Effect::ChangeTextWord { kind } | Effect::ChangeTextWordThisTurn { kind } => {
            one(match kind {
                TextWordKind::Color => Phrase::OptionColorWord,
                TextWordKind::BasicLandType => Phrase::OptionLandTypeWord,
            })
        }
        Effect::GraveyardToBattlefield { counters: None, .. } => one(Phrase::OptionToBattlefield),
        Effect::GraveyardToHand { .. }
        | Effect::ReturnToHand {
            target: TargetSpec::ThisObject | TargetSpec::Object(_),
        }
        | Effect::CounterTargetSpellTo(CounterDestination::Hand) => one(Phrase::OptionToHand),
        Effect::GraveyardToTop { .. }
        | Effect::PutTargetOnTopOfLibrary
        | Effect::CounterTargetSpellTo(CounterDestination::TopOfLibrary) => {
            one(Phrase::OptionToLibraryTop)
        }
        Effect::PutOnBottomOfLibraryFromGraveyard { .. }
        | Effect::CounterTargetSpellTo(CounterDestination::BottomOfLibrary) => {
            one(Phrase::OptionToLibraryBottom)
        }
        Effect::TurnFaceUp { .. } => one(Phrase::OptionTurnFaceUp),
        Effect::CreateToken { token } => {
            Phrase::OptionCreateToken.fill(lang, &[crate::type_names::name(token.name, lang)])
        }
        Effect::Scry {
            amount: Amount::Fixed(n),
        } => Phrase::OptionScry.fill(lang, &[&n.to_string()]),
        Effect::Energy {
            who: PlayerRel::You,
            amount: Amount::Fixed(n),
        } => counted(Phrase::OptionEnergy, *n)?,
        Effect::GrantRememberedExilePermission { permission, .. }
            if *permission
                == baylee_cards_dsl::ExilePermission::play(
                    baylee_cards_dsl::PlayWindow::ThisTurn,
                ) =>
        {
            one(Phrase::OptionPlayExiled)
        }
        Effect::RevealUntil {
            filter,
            found: SearchDest::Hand,
        } if **filter == Filter::LAND => one(Phrase::OptionRevealLand),
        Effect::RevealUntil {
            filter,
            found: SearchDest::Hand,
        } if **filter == Filter::NONLAND => one(Phrase::OptionRevealNonland),
        Effect::PlayerMayPayCostThen {
            player: PlayerRel::You,
            cost,
            ..
        } => price(lang, cost)?,
        Effect::PlayerMayPayManaThen {
            player: PlayerRel::You,
            cost,
            ..
        } => Phrase::CostChoiceMana.fill(lang, &[&cost.to_string()]),
        Effect::PlayerMayPayThen {
            player: PlayerRel::You,
            mana: Amount::Fixed(n),
            ..
        } => Phrase::CostChoiceMana.fill(lang, &[&format!("{{{n}}}")]),
        Effect::SacrificeSelf
        | Effect::SacrificeFilter {
            who: PlayerRel::You,
            filter: Filter::This,
        } => one(Phrase::OptionSacrificeSelf),
        // The other side of cumulative upkeep: what is done once for each age
        // counter (CR 702.24a), where a few words say it.
        Effect::SacrificeAmountForPlayers {
            who: PlayerRel::You,
            filter,
            amount: EACH_AGE,
        } => upkeep(lang, sacrificed_own(lang, filter)),
        Effect::DiscardAmountForPlayers {
            who: PlayerRel::You,
            amount: EACH_AGE,
        } => upkeep(lang, Some(Phrase::OptionDiscard.text_count(lang, 1))),
        Effect::Repeat {
            times: EACH_AGE, ..
        } => upkeep(lang, None),
        Effect::DiscardForPlayers {
            who: PlayerRel::You,
            count,
        } => Phrase::OptionDiscard.text_count(lang, usize::from(*count)),
        Effect::DiscardRandom {
            who: PlayerRel::You,
            count: Amount::Fixed(n),
        } => counted(Phrase::OptionDiscardRandom, *n)?,
        Effect::PutFromHandOnTop { count } => {
            Phrase::OptionHandToTop.text_count(lang, usize::from(*count))
        }
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: Filter::Any,
            min,
            max: Amount::Fixed(max),
            movement: ChooseMove::BottomOfLibraryChosenOrder,
            not_chosen_movement: ChooseMove::None,
            then: [],
            for_unchosen: [],
            ..
        } if u32::from(*min) == *max => {
            Phrase::OptionHandToBottom.text_count(lang, usize::from(*min))
        }
        Effect::SacrificeAndIf {
            filter,
            check: Filter::Any,
            ..
        } => sacrificed(lang, filter)?,
        _ => return None,
    };
    said.push(words);
    Some(())
}

/// As much as an ability with cumulative upkeep asks for.
const EACH_AGE: Amount = Amount::CountersOnSource(counters::AGE);

fn upkeep(lang: Lang, price: Option<String>) -> String {
    let Some(price) = price else {
        return Phrase::OptionPayUpkeep.text(lang).to_owned();
    };
    let price = inside(&price);
    let age = counter_label_counted(counters::AGE, lang, 1);
    Phrase::OptionPayUpkeepEach.fill(lang, &[&price, &age])
}

/// Whether a continuous change to `filter` is a change to what the ability is
/// about: its source, what the source is attached to, or your creatures.
/// Another player's would have to be named.
fn own_subject(filter: &Filter) -> bool {
    matches!(filter, Filter::This | Filter::AttachedToBySource) || *filter == Filter::YOUR_CREATURE
}

fn pump(
    lang: Lang,
    power: Amount,
    toughness: Amount,
    gained: KeywordSet,
    said: &mut Vec<String>,
) -> Option<()> {
    // A count is the X of the card's own sentence. It has one X, so a size
    // that counts two things is not said.
    let counts = |amount: Amount| matches!(amount, Amount::CountOf { .. });
    let signed = |amount| match amount {
        Amount::Fixed(n) => Some(format!("+{n}")),
        Amount::NegXFixed(n) => Some(format!("-{n}")),
        _ if power != toughness => None,
        Amount::Negated(n) if counts(*n) => Some("-X".to_owned()),
        _ if counts(amount) => Some("+X".to_owned()),
        _ => None,
    };
    let (power, toughness) = (signed(power)?, signed(toughness)?);
    if (power.as_str(), toughness.as_str()) != ("+0", "+0") {
        said.push(format!("{power}/{toughness}"));
    }
    keywords(lang, gained, said)
}

fn modifier_words(lang: Lang, modifier: &'static Modifier, said: &mut Vec<String>) -> Option<()> {
    let words = match modifier {
        Modifier::AddKeyword(gained) => return keywords(lang, *gained, said),
        Modifier::RemoveKeyword(lost) => {
            let mut names = Vec::new();
            keywords(lang, *lost, &mut names)?;
            said.extend(
                names
                    .iter()
                    .map(|name| Phrase::OptionLoses.fill(lang, &[name])),
            );
            return Some(());
        }
        Modifier::ProtectionFrom(from) => protection(from)?.text(lang).to_owned(),
        Modifier::SetPT(power, toughness) => {
            Phrase::OptionBaseSize.fill(lang, &[&power.to_string(), &toughness.to_string()])
        }
        Modifier::SetPower(power) => Phrase::OptionBasePower.fill(lang, &[&power.to_string()]),
        Modifier::SetToughness(toughness) => {
            Phrase::OptionBaseToughness.fill(lang, &[&toughness.to_string()])
        }
        // A creature type says that it is a creature.
        Modifier::SetLandType(subtype)
        | Modifier::BecomeTypes {
            types: TypeSet::CREATURE,
            subtypes: [subtype],
        } => subtype_name(lang, *subtype)?,
        Modifier::SetColor(colors) => color(*colors)?.text(lang).to_lowercase(),
        Modifier::GrantTriggered {
            trigger: Trigger::Rampage,
            effects:
                [
                    Effect::PumpFilter {
                        power: Amount::Times { factor, .. },
                        ..
                    },
                ],
            ..
        } => Phrase::AbilityRampage.fill(lang, &[&factor.to_string()]),
        _ => return None,
    };
    said.push(words);
    Some(())
}

/// A keyword or a colored creature that a card's definition calls a side by, in
/// the player's language: "First strike and vigilance", "White Citizen".
pub(super) fn of_label(lang: Lang, label: &str) -> Option<String> {
    if let Some((colored, creature)) = label.split_once(' ')
        && let Some(color) = COLORS
            .iter()
            .find_map(|(_, name)| (name.text(Lang::En) == colored).then_some(name))
    {
        let creature = subtype_name(lang, subtypes::by_name(creature)?)?;
        let color = match lang {
            Lang::En => color.text(lang).to_owned(),
            _ => color.text(lang).to_lowercase(),
        };
        return Some(Phrase::SideColoredCreature.fill(lang, &[&color, &creature]));
    }
    let said = label
        .split(" and ")
        .map(|word| {
            KEYWORDS
                .iter()
                .find(|(_, name)| name.text(Lang::En).eq_ignore_ascii_case(word))
                .map(|(_, name)| name.text(lang).to_owned())
        })
        .collect::<Option<Vec<_>>>()?;
    together(lang, said)
}

/// The keywords an option may give, by name.
const KEYWORDS: [(KeywordSet, Phrase); 16] = [
    (KeywordSet::FLYING, Phrase::AbilityFlying),
    (KeywordSet::FIRST_STRIKE, Phrase::AbilityFirstStrike),
    (KeywordSet::DOUBLE_STRIKE, Phrase::AbilityDoubleStrike),
    (KeywordSet::DEATHTOUCH, Phrase::AbilityDeathtouch),
    (KeywordSet::HASTE, Phrase::AbilityHaste),
    (KeywordSet::HEXPROOF, Phrase::AbilityHexproof),
    (KeywordSet::INDESTRUCTIBLE, Phrase::AbilityIndestructible),
    (KeywordSet::LIFELINK, Phrase::AbilityLifelink),
    (KeywordSet::MENACE, Phrase::AbilityMenace),
    (KeywordSet::REACH, Phrase::AbilityReach),
    (KeywordSet::TRAMPLE, Phrase::AbilityTrample),
    (KeywordSet::VIGILANCE, Phrase::AbilityVigilance),
    (KeywordSet::DEFENDER, Phrase::AbilityDefender),
    (KeywordSet::SHADOW, Phrase::AbilityShadow),
    (KeywordSet::SWAMPWALK, Phrase::AbilitySwampwalk),
    (KeywordSet::BANDING, Phrase::AbilityBanding),
];

/// Every keyword in `gained` by name, or `None` when one has none.
fn keywords(lang: Lang, gained: KeywordSet, said: &mut Vec<String>) -> Option<()> {
    let mut named = 0;
    for (keyword, name) in KEYWORDS {
        if gained.bits() & keyword.bits() != 0 {
            named |= keyword.bits();
            said.push(name.text(lang).to_owned());
        }
    }
    (named == gained.bits()).then_some(())
}

fn protection(from: &Filter) -> Option<Phrase> {
    if *from == Filter::ARTIFACT {
        return Some(Phrase::AbilityProtectionArtifacts);
    }
    if *from == Filter::IsColorless {
        return Some(Phrase::AbilityProtectionColorless);
    }
    let Filter::HasColor(colors) = from else {
        return None;
    };
    [
        (Color::White, Phrase::AbilityProtectionWhite),
        (Color::Blue, Phrase::AbilityProtectionBlue),
        (Color::Black, Phrase::AbilityProtectionBlack),
        (Color::Red, Phrase::AbilityProtectionRed),
        (Color::Green, Phrase::AbilityProtectionGreen),
    ]
    .into_iter()
    .find_map(|(color, name)| (*colors == ColorSet::from_slice(&[color])).then_some(name))
}

const COLORS: [(Color, Phrase); 5] = [
    (Color::White, Phrase::ColorWhite),
    (Color::Blue, Phrase::ColorBlue),
    (Color::Black, Phrase::ColorBlack),
    (Color::Red, Phrase::ColorRed),
    (Color::Green, Phrase::ColorGreen),
];

/// The name of the one colour in `colors`.
fn color(colors: ColorSet) -> Option<Phrase> {
    COLORS
        .into_iter()
        .find_map(|(color, name)| (colors == ColorSet::from_slice(&[color])).then_some(name))
}

/// The two halves of "choose odd or even".
const ODD: Filter = Filter::ManaValueParity { odd: true };
const EVEN: Filter = Filter::ManaValueParity { odd: false };

fn destroyed(filter: &Filter) -> Option<Phrase> {
    const WHITE: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::White]));
    const GREEN: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Green]));
    [
        (Filter::LAND, Phrase::OptionDestroyLands),
        (Filter::ARTIFACT, Phrase::OptionDestroyArtifacts),
        (Filter::CREATURE, Phrase::OptionDestroyCreatures),
        (Filter::ENCHANTMENT, Phrase::OptionDestroyEnchantments),
        (
            Filter::And(&[Filter::ENCHANTMENT, Filter::Not(&WHITE)]),
            Phrase::OptionDestroyNonwhiteEnchantments,
        ),
        (
            Filter::And(&[Filter::CREATURE, GREEN]),
            Phrase::OptionDestroyGreenCreatures,
        ),
        (
            Filter::And(&[Filter::CREATURE, WHITE]),
            Phrase::OptionDestroyWhiteCreatures,
        ),
        (
            Filter::And(&[Filter::CREATURE, ODD]),
            Phrase::OptionDestroyOddCreatures,
        ),
        (
            Filter::And(&[Filter::CREATURE, EVEN]),
            Phrase::OptionDestroyEvenCreatures,
        ),
        (
            Filter::And(&[Filter::CREATURE, Filter::Another, ODD]),
            Phrase::OptionDestroyOtherOddCreatures,
        ),
        (
            Filter::And(&[Filter::CREATURE, Filter::Another, EVEN]),
            Phrase::OptionDestroyOtherEvenCreatures,
        ),
    ]
    .into_iter()
    .find_map(|(all, phrase)| (all == *filter).then_some(phrase))
}

fn exiled(filter: &Filter) -> Option<Phrase> {
    [
        (
            Filter::And(&[Filter::CREATURE, ODD]),
            Phrase::OptionExileOddCreatures,
        ),
        (
            Filter::And(&[Filter::CREATURE, EVEN]),
            Phrase::OptionExileEvenCreatures,
        ),
    ]
    .into_iter()
    .find_map(|(all, phrase)| (all == *filter).then_some(phrase))
}

pub(super) fn counted_counters(
    lang: Lang,
    phrase: Phrase,
    kind: CounterKind,
    n: u32,
) -> Option<String> {
    let label = counter_label_counted(kind, lang, usize::try_from(n).ok()?);
    Some(phrase.fill(lang, &[&n.to_string(), &label]))
}

pub(super) fn subtype_name(lang: Lang, subtype: SubtypeId) -> Option<String> {
    Some(crate::type_names::name(subtypes::name(subtype)?, lang).to_owned())
}

/// Magmasaur's other half: the source is sacrificed, and its counters are the
/// damage. Three instructions that only make sense read together.
fn eruption(lang: Lang, steps: &'static [Effect]) -> Option<String> {
    const GROUNDED: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
    ]);
    let [
        Effect::SacrificeSelf,
        Effect::DealDamageEach {
            amount: Amount::CountersOnSource(kind),
            filter,
        },
        Effect::DealDamage {
            amount: Amount::CountersOnSource(same),
            target: TargetSpec::Player(PlayerRel::EachPlayer),
        },
    ] = steps
    else {
        return None;
    };
    (kind == same && **filter == GROUNDED).then(|| {
        let label = counter_label_counted(*kind, lang, 1);
        Phrase::OptionErupt.fill(lang, &[&label])
    })
}
