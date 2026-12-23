//! Lane "static": wordings of static abilities, replacement effects, costs
//! and keywords whose meaning the DSL and the engine already had.
//!
//! - A copy on entry with every copiable exception [`Tx::copy_mods`] reads,
//!   and one that chooses a card in a graveyard ([`Tx::lane_entry_copy`]).
//! - Hybrid mana in disguise and cumulative upkeep ([`mana_with_hybrids`]).
//! - "… loses all other abilities" beside a keyword the same static gives
//!   ([`Tx::lane_lost_beside_keywords`]).
//! - "Enters with your choice of a … counter" and entry counters under a
//!   counted condition ([`Tx::lane_entry_put_counter`]).
//! - Undaunted, demonstrate, ripple, protection from everything and printed combat-damage
//!   prevention as keyword lines ([`Tx::lane_keyword_line`]), an affinity
//!   that names its objects twice ([`affinity_without_label`]), `{X}` in a
//!   flashback cost ([`Tx::lane_flashback_pieces`]) and a flash cost that is
//!   not mana ([`Tx::lane_flash_cost_with_parts`]).
//! - Permissions from two zones at once and a keyword a card has only in
//!   its graveyard ([`Tx::lane_continuous`]).
//! - "You may play cards exiled with this", with the exile that has to be
//!   linked for it ([`Tx::lane_link_exile_producer`]).
//! - "Has all activated abilities of all creature cards exiled with it",
//!   with the targeted exile linked for it ([`Tx::lane_link_donors`]).
//! - A granted keyword that is a triggered ability
//!   ([`Tx::lane_granted_trigger`]), "+3/+3 for each … counter on this"
//!   ([`Tx::lane_tripled_counters`]) and "1 plus twice …"
//!   ([`Tx::lane_constant_plus`]).
//! - A ward priced in mana and life ([`ward_mana_and_life`]), modular—
//!   sunburst ([`modular_entry`]), several basic land types in place of all
//!   others ([`Tx::lane_several_land_types`]), "if exactly one"
//!   ([`Tx::lane_exactly_present`]) and "unless … pays twice {X}"
//!   ([`Tx::lane_is_twice_x`]).
//! - Several creature types in place of all others
//!   ([`push_further_types`]), "for each counter on this"
//!   ([`COUNTERS_ON_THIS`]) and "if tapped for mana, … produce … instead of
//!   any other type" ([`Tx::lane_tapped_mana_type`]).
//! - "Enters tapped if it's not your turn" as an entry keyword
//!   ([`Tx::lane_entry_tapped`]), a second kind of counter from a kicker
//!   ([`Tx::lane_kicked_counters`]), "doesn't untap unless you have an
//!   enduring story" ([`untold_story`]) and an attack multiplier under a
//!   condition ([`guarded_attack_multiplier`]).
//! - Granted absorb ([`granted_absorb`]) and a granted "blocks or becomes
//!   blocked by" ([`Tx::lane_granted_block_pair`]).

use super::statics::StaticEffectZone;
use super::{Params, Tx, counter_kind, hybrid_pair, keyword_const};

/// A cost of mana symbols only, hybrid pairs included (`2 BR BR` as
/// `{2}{B/R}{B/R}`); `None` when any part is something other than mana.
pub(super) fn mana_with_hybrids(cost: &str) -> Option<String> {
    let mut out = String::new();
    for part in super::cost_parts(cost) {
        let plain = !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())
            || matches!(part.as_str(), "W" | "U" | "B" | "R" | "G" | "C");
        if plain {
            out.push('{');
            out.push_str(&part);
            out.push('}');
        } else {
            out.push_str(&hybrid_pair(&part)?);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// "For each counter on this", of every kind.
pub(super) const COUNTERS_ON_THIS: &str =
    "PtCount::TotalCountersAmong { filter: &Filter::This, kind: None }";

/// An affinity's objects without the words the reminder text calls them by:
/// `Permanent.token:token` is `Permanent.token`.
///
/// Only a second field in plain lower-case words is such a label. Anything
/// else after the colon stays, and the caller refuses it.
pub(super) fn affinity_without_label(rest: &str) -> &str {
    match rest.split_once(':') {
        Some((objects, label))
            if !label.trim().is_empty()
                && label
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == ' ' || c == '-') =>
        {
            objects
        }
        _ => rest,
    }
}

/// Whether every subtype named is a creature type, and at least one is.
pub(super) fn creature_types_only(subtypes: &[String]) -> bool {
    !subtypes.is_empty()
        && subtypes
            .iter()
            .all(|path| path.starts_with("subtypes::creature::"))
}

/// The types after the first in "is a Human Citizen" (CR 205.1a): the first
/// one replaced the creature types there were, the others are added to it.
/// Both are layer 4 with the same timestamp and apply as printed.
pub(super) fn push_further_types(filter: &str, subtypes: &[String], out: &mut Vec<String>) {
    out.extend(
        subtypes
            .iter()
            .skip(1)
            .map(|path| Tx::static_expr(filter, &format!("Modifier::AddSubtype({path})"))),
    );
}

/// "Ward—{2}, Pay 2 life." (CR 702.21a): one price of both, paid whole.
pub(super) fn ward_mana_and_life(price: &str) -> Option<String> {
    let parts = super::cost_parts(price);
    let (life, mana) = parts.split_last()?;
    let life: u32 = life
        .strip_prefix("PayLife<")?
        .strip_suffix('>')?
        .parse()
        .ok()?;
    let mana = mana_with_hybrids(&mana.join(" "))?;
    (life > 0).then(|| {
        format!(
            "Effect::PlayerMayPayManaAndLifeEachThenElse {{ \
             player: PlayerRel::ControllerOfTarget, mana: mana!(\"{mana}\"), life: {life}, \
             times: Amount::Fixed(1), paid: &[], \
             unpaid: &[Effect::CounterTargetSpellOrAbility] }}"
        )
    })
}

/// What a modular creature enters with: N +1/+1 counters, or one for each
/// colour of mana spent on it (modular—sunburst, CR 702.44c).
pub(super) fn modular_entry(rest: &str) -> Option<String> {
    let rest = rest.trim();
    if rest == "Sunburst" {
        return Some("EnterModifier::Sunburst".to_string());
    }
    let n: u32 = rest.parse().ok()?;
    Some(format!("EnterModifier::modular({n})"))
}

/// Whether the words standing where an entry counter's condition would say
/// the entry themselves and set it no condition.
pub(super) fn tells_the_whole_entry(words: &str) -> bool {
    words.contains("CARDNAME enters with ")
        && words
            .trim_end()
            .ends_with("for each creature that died this turn.")
        && ![" if ", " unless ", " as long as ", "$"]
            .iter()
            .any(|clause| words.contains(clause))
}

/// How many copies of itself a card says a deck can have: any number, or a
/// number the script gives twice, once as a figure and once in the sentence.
/// The two have to agree, and a sentence in other words (a ban, a ruling)
/// is not this one.
fn printed_copy_limit(line: &str) -> Option<String> {
    if line == "A deck can have any number of cards named CARDNAME." {
        return Some("CopyLimit::Any".to_string());
    }
    let (figure, words) = line.strip_prefix("DeckLimit:")?.split_once(':')?;
    let word = words
        .strip_prefix("A deck can have up to ")?
        .strip_suffix(" cards named CARDNAME.")?;
    let limit: u8 = figure.parse().ok().filter(|&n| n > 1)?;
    (crate::landgen::number(word) == Some(u32::from(limit)))
        .then(|| format!("CopyLimit::UpTo({limit})"))
}

/// What one of this lane's readers made of a line it was shown.
pub(super) enum LaneRead<T> {
    /// Another reader's line, untouched.
    NotMine,
    /// Its line: read, or refused with the reason noted.
    Mine(Option<T>),
}

/// The six types of mana (CR 106.1b), as a script writes them.
const MANA_TYPES: [(&str, &str); 6] = [
    ("W", "ManaColor::White"),
    ("U", "ManaColor::Blue"),
    ("B", "ManaColor::Black"),
    ("R", "ManaColor::Red"),
    ("G", "ManaColor::Green"),
    ("C", "ManaColor::Colorless"),
];

impl Tx<'_> {
    /// Keyword lines that are one static ability or one printed reduction.
    ///
    /// - `Undaunted` (CR 702.125a): "costs {1} less to cast for each
    ///   opponent you have".
    /// - `Protection from everything` (CR 702.16j).
    /// - "A deck can have any number of cards named …" and "up to seven",
    ///   a fact of the card for whoever builds a deck and no ability in a
    ///   game.
    /// - `Demonstrate` (CR 702.144a), whose trigger the engine gives every
    ///   spell with the keyword, and `Ripple:N` (CR 702.60a) as the cast
    ///   trigger it is.
    /// - "Prevent all combat damage that would be dealt to / by this".
    #[allow(clippy::too_many_lines)] // One arm per keyword.
    pub(super) fn lane_keyword_line(&mut self, line: &str) -> bool {
        let line = line.trim();
        if line == "Undaunted" && self.body.cost_reduction.is_none() {
            self.body.cost_reduction = Some(
                "Some(CostReduction::PerCount { amount: \
                 Amount::Players(PlayerRel::EachOpponent), each: 1 })"
                    .to_string(),
            );
            self.body.notes.push("undaunted".to_string());
            return true;
        }
        if line == "Protection from everything" {
            self.body.abilities.push(Self::static_expr(
                "Filter::This",
                "Modifier::ProtectionFrom(&Filter::Any)",
            ));
            return true;
        }
        if let Some(copies) = printed_copy_limit(line) {
            self.body.copies = Some(copies);
            self.body
                .notes
                .push("its own number of copies in a deck".to_string());
            return true;
        }
        if let Some(rule) = line.strip_prefix("DeckRule:") {
            return self.lane_deck_rule(rule).is_some();
        }
        if let Some(mana) = line.strip_prefix("Beam me up:") {
            return self.printed_beam_cost(mana);
        }
        if let Some(cost) = line.strip_prefix("Web-slinging:") {
            return self.lane_web_slinging(cost).is_some();
        }
        if let Some(cost) = line.strip_prefix("Escalate:") {
            return self.lane_escalate(cost).is_some();
        }
        if line == "MayFlashSac" {
            self.body.abilities.push(
                "static_ability!(Filter::This, Modifier::GrantFlash { \
                 who: PlayerRel::You, filter: &Filter::This }, \
                 zone = ZoneRef::NotBattlefield)"
                    .to_string(),
            );
            self.body.abilities.push(Self::static_expr(
                "Filter::This",
                "Modifier::Rule(StaticRule::SacrificedAfterFlash)",
            ));
            self.body
                .notes
                .push("flash at the price of a sacrifice".to_string());
            return true;
        }
        if line == "Haunt" {
            self.lane_haunt();
            return true;
        }
        if line == "Paradigm" && self.is_spell_card_type() {
            self.lane_paradigm = true;
            return true;
        }
        if line == "Compleated" {
            self.body.abilities.push(Self::static_expr(
                "Filter::This",
                "Modifier::Rule(StaticRule::Compleated)",
            ));
            return true;
        }
        if line == "Gravestorm" {
            self.body.abilities.push(
                "triggered!(Trigger::SpellCast(&Filter::This), \
                 &[Effect::CopySpellOrAbility { target: TargetSpec::EventObject, \
                 controller: PlayerRel::You, \
                 amount: Amount::EnteredThisTurn { filter: &Filter::Any, \
                 from: Some(ZoneRef::Battlefield), to: ZoneRef::Graveyard, \
                 owner_or_ctrl: PlayerRel::EachPlayer, exclude_source: false }, \
                 mods: &[], may_choose_new_targets: true }])"
                    .to_string(),
            );
            return true;
        }
        if line == "Increment" {
            self.body.abilities.push(
                "triggered!(Trigger::SpellCast(&Filter::ControlledByYou), \
                 &[Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(1) }], \
                 condition = Some(Condition::EventManaSpentAboveStats))"
                    .to_string(),
            );
            return true;
        }
        if let Some(cost) = line.strip_prefix("Recover:") {
            return self.lane_recover(cost).is_some();
        }
        if let Some(cost) = line.strip_prefix("Harmonize:") {
            return self.lane_harmonize(cost).is_some();
        }
        if line == "Demonstrate" {
            self.push_keyword_once("KeywordSet::DEMONSTRATE");
            return true;
        }
        if let Some(n) = line
            .strip_prefix("Ripple:")
            .and_then(|n| n.parse::<u8>().ok())
            .filter(|&n| n > 0)
        {
            self.body.abilities.push(format!(
                "triggered!(Trigger::SpellCast(&Filter::This), &[Effect::Ripple({n})])"
            ));
            return true;
        }
        if let Some(modifiers) = super::statics::granted_damage_prevention_modifiers(line) {
            for modifier in modifiers {
                self.body
                    .abilities
                    .push(Self::static_expr("Filter::This", modifier));
            }
            return true;
        }
        false
    }

    /// `Beam me up:<mana>`: "you may cast this card from your graveyard for
    /// [this cost] if you also return a creature you control to its owner's
    /// hand. Then exile this spell." The return and the exile are the engine's.
    fn printed_beam_cost(&mut self, mana: &str) -> bool {
        let Some(mana) = super::printed_mana(mana).filter(|m| !m.contains('X')) else {
            return false;
        };
        if self.body.beam_me_up.is_some()
            || self.type_line.is_empty()
            || self.is_land_card_type()
            || baylee_core::mana::ManaCost::try_parse(&mana).is_err()
        {
            return false;
        }
        self.body.beam_me_up = Some(format!("Some(mana!(\"{mana}\"))"));
        self.body.notes.push("beam me up".to_string());
        true
    }

    /// A flashback cost, X in its mana or its parts included when the card
    /// says X is what was paid. Keywords are read before the spell line that announces X, and
    /// the cast announces it for the flashback cost all the same
    /// (CR 601.2b); `cost_pieces` still asks the script what X is.
    pub(super) fn lane_flashback_pieces(&mut self, rest: &str) -> Option<(String, Vec<String>)> {
        let names_x = super::cost_parts(rest)
            .iter()
            .any(|part| part == "X" || part.contains("<X/"));
        let before = self.has_x;
        self.has_x = before || names_x;
        let pieces = self.cost_pieces(rest);
        self.has_x = before;
        pieces
    }

    /// "… as though it had flash if you behold a Dragon as an additional
    /// cost to cast it": the parts of the optional cost that are not mana.
    /// A cost of mana alone is left to its own reader.
    pub(super) fn lane_flash_cost_with_parts(&mut self, rest: &str) -> LaneRead<String> {
        if !rest.contains('<') {
            return LaneRead::NotMine;
        }
        LaneRead::Mine(match self.parse_kicker_cost_expr(rest) {
            Some((cost, false)) => Some(cost),
            Some((_, true)) => self.deny("a variable `MayFlashCost`".to_string()),
            None => None,
        })
    }

    /// Continuous statics that reach from or into zones no other reader
    /// takes together.
    pub(super) fn lane_continuous(&mut self, p: &Params) -> LaneRead<()> {
        const BOTH: [&str; 2] = ["Exile,Graveyard", "Graveyard,Exile"];
        let from = p.peek("EffectZone");
        let into = p.peek("AffectedZone");
        let own = p.peek("Affected") == Some("Card.Self");
        // "You may cast this card from your graveyard or from exile."
        if own
            && from.is_some_and(|z| BOTH.contains(&z))
            && into.is_some_and(|z| BOTH.contains(&z))
            && p.peek("MayPlay") == Some("True")
        {
            return LaneRead::Mine(self.lane_own_play_from_both(p));
        }
        // "… as long as this is in your graveyard, it has flashback {2}{G}."
        if own
            && from == Some("Graveyard")
            && into == Some("Graveyard")
            && p.peek("AddKeyword")
                .is_some_and(|k| k.starts_with("Flashback:"))
        {
            return LaneRead::Mine(self.lane_own_graveyard_flashback(p.clone()));
        }
        // "Each … card in your graveyard … has jump-start." The stack stands
        // beside it only so that the spell keeps the keyword while cast.
        if matches!(from, None | Some("Battlefield"))
            && matches!(into, Some("Graveyard,Stack" | "Stack,Graveyard"))
            && p.peek("AddKeyword") == Some("Jump-start")
        {
            let mut p = p.clone();
            set(&mut p, "AffectedZone", "Graveyard");
            return LaneRead::Mine(self.continuous_graveyard_keyword(p));
        }
        // "This is all colors" everywhere: CR 604.3a makes it a
        // characteristic-defining ability whatever the script calls it.
        if own
            && from == Some("All")
            && into.is_none()
            && p.peek("CharacteristicDefining") == Some("False")
            && p.peek("SetColor") == Some("All")
        {
            let mut p = p.clone();
            p.take("EffectZone");
            return LaneRead::Mine(self.non_pt_cda_static(p));
        }
        LaneRead::NotMine
    }

    fn lane_own_play_from_both(&mut self, p: &Params) -> Option<()> {
        for zone in ["Exile", "Graveyard"] {
            let mut half = p.clone();
            set(&mut half, "EffectZone", zone);
            set(&mut half, "AffectedZone", zone);
            if zone == "Exile" {
                self.exile_self_may_play(half)?;
            } else {
                self.continuous_graveyard_self_play(half)?;
            }
        }
        Some(())
    }

    fn lane_own_graveyard_flashback(&mut self, mut p: Params) -> Option<()> {
        for key in ["EffectZone", "AffectedZone", "Affected"] {
            p.take(key);
        }
        let keyword = p.take("AddKeyword")?;
        let Some((modifier, false)) = Self::wave16b_graveyard_grant_modifier(&keyword, false)
        else {
            return self.deny(format!("a graveyard static giving `{keyword}`"));
        };
        let condition =
            self.static_conditions(&mut p, "unclaimed parameter `Continuous.CheckSVar`")?;
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Continuous.{key}`"));
        }
        self.body.abilities.push(Self::format_static_expr(
            "Filter::And(&[Filter::This, Filter::InZone(ZoneRef::Graveyard)])",
            &modifier,
            StaticEffectZone::Explicit("ZoneRef::Graveyard"),
            &condition,
        ));
        Some(())
    }

    /// Links the card's own exile to it when a static lets "cards exiled
    /// with this" be played (CR 607.2a).
    ///
    /// The exile was read first, as one that remembers nothing. It is
    /// rewritten only where the two forms move the same cards: a fixed
    /// number from the top of one player's library, with nothing after it
    /// in its list that could read what it moved. Anything else stays
    /// unlinked and the play is refused.
    pub(super) fn lane_link_exile_producer(&mut self, affected: &str) {
        let linked = affected.split(',').all(|alternative| {
            alternative
                .split(['.', '+'])
                .any(|atom| atom.trim() == "ExiledWithSource")
        });
        if !linked {
            return;
        }
        let mut found = self
            .body
            .abilities
            .iter()
            .enumerate()
            .filter_map(|(at, ability)| linked_exile(ability).map(|new| (at, new)));
        if let (Some((at, new)), None) = (found.next(), found.next()) {
            self.body.abilities[at] = new;
        }
    }

    /// "… has all activated abilities of all creature cards exiled with it":
    /// the donor's kind, without the words that say where it is.
    pub(super) fn lane_donor_exiled_with_this(raw: &str) -> Option<String> {
        raw.split(',')
            .map(|alternative| {
                let (base, atoms) = alternative.trim().split_once('.')?;
                let (link, kept): (Vec<&str>, Vec<&str>) =
                    atoms.split('+').partition(|a| *a == "ExiledWithSource");
                let kind = !base.is_empty()
                    && kept.iter().all(|a| {
                        ![
                            "Own",
                            "Ctrl",
                            "Self",
                            "Other",
                            "Remembered",
                            "Imprinted",
                            "Exiled",
                        ]
                        .iter()
                        .any(|w| a.contains(w))
                    });
                (link.len() == 1 && kind).then(|| {
                    if kept.is_empty() {
                        base.to_string()
                    } else {
                        format!("{base}.{}", kept.join("+"))
                    }
                })
            })
            .collect::<Option<Vec<_>>>()
            .map(|kinds| kinds.join(","))
    }

    /// Once every line of the face is read: an ability-giving static that
    /// names "cards exiled with this" (CR 607.2a) needs the exile that is
    /// linked to it, wherever on the card it stands.
    ///
    /// Where the card says "exiled with", the exile was read as linked. One
    /// that says "the exiled card" instead has a single exile, which is
    /// linked here and moves the same cards. A card with no linked exile, or
    /// with one that remembers nothing, would silently give no ability, so
    /// both refuse. An imprinted card has its own reader and is not looked
    /// at.
    pub(super) fn lane_link_donors(&mut self, rules: &[(char, String)]) -> Option<()> {
        const PLAIN: &str = "Effect::exile(";
        const LINKED: &str = "Effect::exile_linked(";
        let named = rules.iter().any(|(_, line)| {
            line.contains("GainsAbilitiesOf$")
                && line.contains("ExiledWithSource")
                && !line.contains("IsImprinted")
        });
        if !named {
            return Some(());
        }
        let abilities = &mut self.body.abilities;
        let count =
            |what: &str| -> usize { abilities.iter().map(|a| a.matches(what).count()).sum() };
        let (plain, linked) = (count(PLAIN), count(LINKED));
        let one_kind = plain == 0 && linked > 0 || plain == 1 && linked == 0;
        if !one_kind || count("Effect::ExileTop {") > 0 {
            return self.deny("abilities of exiled cards beside an unlinked exile".to_string());
        }
        for ability in abilities.iter_mut() {
            *ability = ability.replace(PLAIN, LINKED);
        }
        Some(())
    }

    /// A granted keyword that is a triggered ability (CR 702: provoke,
    /// fabricate, firebending, mobilize, living weapon, bushido,
    /// annihilator): the printed form of the line, given to what `filter`
    /// names instead of kept.
    ///
    /// An `X` counts something about the ability's own object. The card's
    /// count says that only where the card has the keyword itself, or where
    /// the count is the power of whatever has it.
    pub(super) fn lane_granted_trigger(
        &mut self,
        word: &str,
        filter: &str,
    ) -> LaneRead<(Vec<String>, Vec<String>)> {
        if word == "Provoke" {
            let bit = "KeywordSet::PROVOKE".to_string();
            return LaneRead::Mine(Some((vec![bit], Vec::new())));
        }
        let (name, number) = word.split_once(':').unwrap_or((word, ""));
        let counted = number == "X";
        let printed = match name {
            "Living Weapon" | "Living weapon" => number.is_empty(),
            "Fabricate" => !counted,
            "Firebending" | "Mobilize" => true,
            "Bushido" | "Annihilator" => counted,
            _ => false,
        };
        if !printed {
            return LaneRead::NotMine;
        }
        let of_its_power = self.svars.get("X").map(|x| x.trim()) == Some("Count$CardPower");
        if counted && filter != "Filter::This" && !of_its_power {
            return LaneRead::Mine(None);
        }
        LaneRead::Mine(self.granted_printed_trigger(name, number, word))
    }

    fn granted_printed_trigger(
        &mut self,
        name: &str,
        number: &str,
        word: &str,
    ) -> Option<(Vec<String>, Vec<String>)> {
        let (abilities, keywords) = (self.body.abilities.len(), self.body.keywords.clone());
        self.body.keywords.clear();
        let read = match (name, number) {
            ("Bushido", "X") => self.lane_counted_x().map(|x| {
                self.body.abilities.push(format!(
                    "triggered!(Trigger::BlocksOrBecomesBlockedByOneOrMore(&Filter::CREATURE), \
                     &[Effect::PumpFilter {{ filter: &Filter::This, controlled_by: None, \
                     power: {x}, toughness: {x}, \
                     keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }}])"
                ));
            }),
            ("Annihilator", "X") => self.lane_counted_x().map(|x| {
                self.body.abilities.push(format!(
                    "triggered!(Trigger::Attacks(&Filter::This), \
                     &[Effect::SacrificeAmountForPlayers {{ who: PlayerRel::DefendingPlayer, \
                     filter: &Filter::Any, amount: {x} }}])"
                ));
            }),
            _ => {
                // What has the keyword is the creature named by the filter,
                // not this card, so this card's own types say nothing.
                let own = std::mem::replace(&mut self.type_line, "Creature");
                let read = self.keyword(word);
                self.type_line = own;
                read
            }
        };
        let bits = std::mem::replace(&mut self.body.keywords, keywords);
        let granted = self.body.abilities.split_off(abilities);
        read?;
        if granted.is_empty() || !granted.iter().all(|a| a.starts_with("triggered!(")) {
            return self.deny(format!("static ability granting keyword `{word}`"));
        }
        let modifiers = granted
            .iter()
            .map(|ability| {
                let name = self.body.ability_static("GRANTED_TRIGGER_", ability);
                format!("Modifier::GrantTriggeredDefinition(&{name})")
            })
            .collect();
        Some((bits, modifiers))
    }

    /// The card's `X` as a count of the object the ability is on.
    fn lane_counted_x(&mut self) -> Option<String> {
        let x = self.svars.get("X")?.trim().to_string();
        self.static_count_expr(&x)
    }

    /// "+3/+3 for each age counter on this": three times a count that the
    /// doubled form beside it only says once or twice.
    pub(super) fn lane_tripled_counters(count: &str) -> Option<String> {
        let kind = count
            .strip_prefix("Count$CardCounters.")?
            .strip_suffix("/Thrice")?;
        let kind = counter_kind(kind)?;
        let each =
            format!("Amount::Times {{ base: &Amount::CountersOnSource({kind}), factor: 3 }}");
        Some(format!(
            "Modifier::ModifyPTByAmount {{ power: {each}, toughness: {each} }}"
        ))
    }

    /// "1 plus twice the number of …": a constant written before the count
    /// it is added to, as the offset and the count's own variable.
    pub(super) fn lane_constant_plus(raw: &str) -> Option<(u16, &str)> {
        let (constant, count) = raw.strip_prefix("Number$")?.split_once("/Plus.")?;
        let count = count.trim();
        (!count.is_empty() && count.chars().all(char::is_alphabetic))
            .then(|| constant.trim().parse().ok())
            .flatten()
            .map(|constant| (constant, count))
    }

    /// Whether an earlier line lets the same player look at the top card
    /// under the same condition. The line that then lets some of those cards
    /// be played may repeat the look: it says nothing new.
    pub(super) fn lane_look_already_given(&mut self, who: &str, condition: &str) -> bool {
        let modifier = match who.trim() {
            "You" => "Modifier::LookAtLibraryTop",
            "Player" => "Modifier::RevealLibraryTop",
            _ => return false,
        };
        let at = self.body.abilities.len();
        self.push_static_with_cond("Filter::Any", modifier, condition);
        let look = self.body.abilities.split_off(at);
        look.iter().all(|a| self.body.abilities.contains(a))
    }

    /// "As long as you've sacrificed a nontoken permanent this turn": the
    /// turn's sacrifices counted by what each was as it left.
    pub(super) fn lane_sacrificed_condition(&mut self, count: &str, cmp: &str) -> Option<String> {
        let valid = count.strip_prefix("PlayerCountPropertyYou$SacrificedThisTurn ")?;
        let least: u32 = cmp.trim().strip_prefix("GE")?.parse().ok()?;
        // Whose it was and whether it was this very object are not a kind.
        if least == 0
            || valid.contains(['$', '/'])
            || ["Self", "Own", "Ctrl"].iter().any(|w| valid.contains(w))
        {
            return None;
        }
        let expr = self.filter_expr(valid.trim())?;
        let filter = self.body.filter_static("SACRIFICED", &expr);
        Some(format!(
            "Condition::AmountAtLeast(Amount::PermanentsSacrificedThisTurn {{ \
             who: PlayerRel::You, filter: &{filter} }}, {least})"
        ))
    }

    /// "Enchanted land is a Mountain, Forest, and Plains" (CR 305.7): the
    /// first type replaces the land types there were and takes the land's
    /// own abilities, the others are added to it, in the same layer with the
    /// same timestamp. Only basic land types bring their mana ability.
    pub(super) fn lane_several_land_types(&self, raw: &str, filter: &str) -> Option<Vec<String>> {
        raw.split('&')
            .enumerate()
            .map(|(at, word)| {
                let path = self.basic_land_type(word.trim())?;
                let modifier = if at == 0 { "SetLandType" } else { "AddSubtype" };
                Some(Self::static_expr(
                    filter,
                    &format!("Modifier::{modifier}({path})"),
                ))
            })
            .collect()
    }

    /// "If exactly one creature is attacking": `PresentCompare$ EQN` as a
    /// count of the battlefield, for a count that is not "relative to this".
    /// "An opponent controls exactly one" asks each opponent alone, which one
    /// count over all of them does not say.
    /// `EQ1` is mostly another way to write "it is there", so the card has to
    /// print "exactly one".
    pub(super) fn lane_exactly_present(&mut self, valid: &str, compare: &str) -> Option<String> {
        let exactly: u32 = compare.trim().strip_prefix("EQ")?.parse().ok()?;
        if exactly == 0
            || valid.contains("OppCtrl")
            || (exactly == 1 && !self.oracle.contains("xactly one "))
        {
            return None;
        }
        let expr = self.filter_expr(valid)?;
        let filter = self.body.filter_static("PRESENT", &expr);
        Some(format!(
            "Condition::AmountCompare {{ left: &Amount::CountOf {{ filter: &{filter}, \
             zone: ZoneSel::Battlefield }}, op: AmountCmp::Equal, right: &Amount::Fixed({exactly}) }}"
        ))
    }

    /// [`Self::lane_exactly_present`] for a static ability's condition, two or
    /// more of them: the bounds "none" and "one" have readers of their own.
    pub(super) fn lane_exact_count_clause(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let compare = p.peek("PresentCompare")?.trim().to_string();
        let exactly: u32 = compare.strip_prefix("EQ")?.parse().ok()?;
        if exactly < 2 || ["Self", "Other"].iter().any(|word| valid.contains(word)) {
            return None;
        }
        let clause = self.lane_exactly_present(valid, &compare)?;
        for key in ["IsPresent", "PresentZone", "PresentCompare"] {
            p.take(key);
        }
        Some(clause)
    }

    /// Whether a price is "twice {X}" for the X announced with this spell.
    pub(super) fn lane_is_twice_x(&self, raw: &str) -> bool {
        self.has_x
            && self
                .svars
                .get(raw)
                .is_some_and(|v| v.trim() == "SVar$X/Twice")
            && self
                .svars
                .get("X")
                .is_some_and(|v| v.trim() == "Count$xPaid")
    }

    /// `R:Event$ ProduceMana` with a `ReplaceType$` of one colour: "if
    /// tapped for mana, Plains produce {R} instead of any other type"
    /// (CR 106.12b), one static per type replaced. The amount stands, so a
    /// script that names the mana itself (`ReplaceMana$`, "any other type
    /// and amount") passes on to its refusal.
    pub(super) fn lane_tapped_mana_type(&mut self, p: &Params) -> LaneRead<()> {
        let Some((valid, letter, to)) = self.tapped_mana_type(p.clone()) else {
            return LaneRead::NotMine;
        };
        let Some(filter) = self.filter_expr(&valid) else {
            return LaneRead::Mine(None);
        };
        for (_, from) in MANA_TYPES.iter().filter(|(other, _)| *other != letter) {
            self.body.abilities.push(Self::static_expr(
                &filter,
                &format!("Modifier::ReplaceTappedMana {{ from: {from}, to: {to} }}"),
            ));
        }
        LaneRead::Mine(Some(()))
    }

    /// The lands such a line names and the type they produce instead.
    fn tapped_mana_type(&self, mut p: Params) -> Option<(String, &'static str, &'static str)> {
        p.drop_prose();
        let (api, mut body) = Params::parse(self.svars.get(p.take("ReplaceWith")?.trim())?)?;
        let kind = body.take("ReplaceType")?;
        let (letter, to) = MANA_TYPES.iter().find(|(letter, _)| *letter == kind)?;
        let valid = p.take("ValidCard")?;
        (api == "ReplaceMana"
            && body.exhausted()
            && p.take("ActiveZones").as_deref() == Some("Battlefield")
            && matches!(p.take("Secondary").as_deref(), None | Some("True"))
            && p.exhausted())
        .then_some((valid, *letter, *to))
    }

    /// Where an "enters as a copy" choice looks, and what the copy then
    /// changes: the target spec and the copiable exceptions (CR 707.9).
    ///
    /// `ChoiceZone$ Graveyard` is "any creature card in a graveyard", and
    /// with `YouOwn` "in your graveyard" (CR 404.2: a graveyard holds its
    /// owner's cards). A script that then does something with the copied
    /// object (`SubAbility$`, `RememberCloneOrigin$`) says more than a copy
    /// and stays refused by the caller's exhaustion check.
    pub(super) fn lane_entry_copy(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<(String, Vec<String>)> {
        // An ability that keeps itself is the exception of an activated or
        // triggered copy; as a permanent enters nothing is resolving.
        if p.has("GainThisAbility") {
            return self.deny("unsupported copy-on-entry modification".into());
        }
        let target = match p.take("ChoiceZone").as_deref() {
            None | Some("Battlefield") => {
                let expr = self.filter_expr(valid)?;
                let filter = self.body.filter_static("CHOICE", &expr);
                format!("TargetSpec::Object(&{filter})")
            }
            Some("Graveyard") => {
                let (base, atoms) = valid.split_once('.').unwrap_or((valid, ""));
                let (own, kept): (Vec<&str>, Vec<&str>) = atoms
                    .split('+')
                    .filter(|atom| !atom.is_empty())
                    .partition(|atom| matches!(*atom, "YouOwn" | "YouCtrl"));
                if valid.contains(',') || base.is_empty() {
                    return self.deny(format!("a copied card named by `{valid}`"));
                }
                let card = if kept.is_empty() {
                    base.to_string()
                } else {
                    format!("{base}.{}", kept.join("+"))
                };
                let expr = self.filter_expr_in_zone(&card, true)?;
                let filter = self.body.filter_static("CHOICE", &expr);
                let whose = if own.is_empty() {
                    "PlayerRel::EachPlayer"
                } else {
                    "PlayerRel::You"
                };
                format!("TargetSpec::CardInGraveyard(&{filter}, {whose})")
            }
            Some(zone) => return self.deny(format!("a copy chosen from `{zone}`")),
        };
        let tapped = match p.take("IntoPlayTapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`Clone.IntoPlayTapped$ {other}`")),
        };
        let before = self.body.abilities.len();
        let Some(mut mods) = self.copy_mods(p, false) else {
            self.body.abilities.truncate(before);
            return self.deny("unsupported copy-on-entry modification".into());
        };
        if tapped {
            mods.push("CopyMod::EnterTapped".to_string());
        }
        if self.lane_mixed2_copied_counters(p) {
            mods.push("CopyMod::AddCountersOfCopied".to_string());
        }
        Some((target, mods))
    }

    /// "… has defender and loses all other abilities": the loss first, then
    /// the keyword, so that the keyword stands (CR 613.7, both in layer 6
    /// with their source's one timestamp and applied in printed order).
    ///
    /// Only keywords that are bits. A granted ability with the timestamp of
    /// the loss is read as lost with the others, so an `AddAbility$` beside
    /// it is refused where the caller looks for one.
    pub(super) fn lane_lost_beside_keywords(p: &Params, filter: &str) -> Option<String> {
        let keywords = p.peek("AddKeyword")?;
        (["AddAbility", "AddTrigger", "AddStaticAbility"]
            .iter()
            .all(|key| !p.has(key))
            && keywords
                .split(" & ")
                .all(|word| keyword_const(word).is_some()))
        .then(|| Self::static_expr(filter, "Modifier::LoseAllAbilities"))
    }

    /// `ETBReplacement:Other` naming a `DB$ PutCounter` on the entering
    /// permanent itself (CR 614.1c).
    ///
    /// - `CounterType$ A,B[,C]`: "enters with your choice of a … counter or
    ///   a … counter on it", one entry form per answer; `ChooseDifferent$ N`
    ///   offers every set of N different kinds.
    /// - one kind under `ConditionCheckSVar$`: "if you control five or more
    ///   …, it enters with two +1/+1 counters and a lifelink counter on it",
    ///   each link of the chain with its own condition.
    pub(super) fn lane_entry_put_counter(&mut self, p: Params) -> Option<()> {
        let mut link = Some(p);
        let mut modifiers = Vec::new();
        let mut seen = 0;
        while let Some(mut p) = link.take() {
            p.drop_prose();
            seen += 1;
            if seen > 4
                || p.take("ETB").as_deref() != Some("True")
                || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
            {
                return self.deny("as-enters effect `PutCounter`".into());
            }
            let kinds = p.take("CounterType").unwrap_or_default();
            let kinds: Option<Vec<String>> = kinds
                .split(',')
                .map(|kind| counter_kind(kind.trim()))
                .collect();
            let Some(kinds) = kinds.filter(|kinds| !kinds.is_empty()) else {
                return self.deny("as-enters effect `PutCounter`".into());
            };
            if kinds.len() > 1 {
                let picks = match p.take("ChooseDifferent").as_deref() {
                    None => 1,
                    Some("2") => 2,
                    Some(n) => return self.deny(format!("a choice of `{n}` entry counters")),
                };
                if seen > 1 || picks >= kinds.len() || !p.exhausted() {
                    return self.deny("as-enters effect `PutCounter`".into());
                }
                self.body.enter_modifiers.push(format!(
                    "EnterModifier::ChooseShape(&[{}])",
                    counter_choices(&kinds, picks).join(", ")
                ));
                return Some(());
            }
            let count = match p.take("CounterNum") {
                None => 1,
                Some(n) => match n.trim().parse::<u16>() {
                    Ok(n) if n > 0 => n,
                    _ => return self.deny(format!("`{n}` entry counters")),
                },
            };
            let Some(var) = p.take("ConditionCheckSVar") else {
                return self.deny("as-enters effect `PutCounter`".into());
            };
            let compare = p
                .take("ConditionSVarCompare")
                .unwrap_or_else(|| "GE1".to_string());
            let condition = self.static_svar_condition(&var, &compare)?;
            modifiers.push(format!(
                "EnterModifier::WithCountersIf {{ kind: {}, count: Amount::Fixed({count}), \
                 condition: {condition} }}",
                kinds[0]
            ));
            if let Some(next) = p.take("SubAbility") {
                match self.svars.get(next.trim()).and_then(|s| Params::parse(s)) {
                    Some((api, body)) if api == "PutCounter" => link = Some(body),
                    _ => return self.deny("as-enters effect `PutCounter`".into()),
                }
            }
            if !p.exhausted() {
                let key = p.first_key().unwrap_or_default();
                return self.deny(format!("unclaimed parameter `PutCounter.{key}`"));
            }
        }
        self.body.enter_modifiers.extend(modifiers);
        Some(())
    }

    /// `ETBReplacement:Other` naming a `DB$ Tap` on the entering permanent
    /// itself: "enters tapped", or only if it is (or is not) your turn
    /// (CR 614.1c). Every other condition stays refused.
    pub(super) fn lane_entry_tapped(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("Defined").as_deref() != Some("Self") || p.take("ETB").as_deref() != Some("True")
        {
            return self.deny("as-enters effect `Tap`".into());
        }
        let modifier = match p.take("ConditionPlayerTurn").as_deref() {
            None => "EnterModifier::Tapped",
            Some("False") => "EnterModifier::TappedUnlessCondition(Condition::YourTurn)",
            Some("True") => {
                "EnterModifier::TappedUnlessCondition(Condition::Not(&Condition::YourTurn))"
            }
            Some(_) => return self.deny("as-enters effect `Tap`".into()),
        };
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Tap.{key}`"));
        }
        self.body.enter_modifiers.push(modifier.to_string());
        Some(())
    }

    /// The further counters of "if it was kicked, it enters with two +1/+1
    /// counters **and a trample counter** on it and with haste": every link
    /// of the chain that puts one kind of counter, taken off the front of
    /// `sub`, each under the same kicker.
    pub(super) fn lane_kicked_counters(
        &mut self,
        sub: &mut Option<String>,
        kicker: u8,
    ) -> Option<()> {
        for _ in 0..4 {
            let link = sub
                .as_deref()
                .and_then(|name| self.svars.get(name.trim()))
                .and_then(|body| Params::parse(body));
            let Some((api, mut p)) = link else { break };
            if api != "PutCounter" {
                break;
            }
            p.drop_prose();
            let kind = p.take("CounterType").and_then(|kind| counter_kind(&kind));
            let count = p
                .take("CounterNum")
                .map_or(Some(1), |n| n.trim().parse::<u8>().ok())
                .filter(|n| *n > 0);
            let (Some(kind), Some(count)) = (kind, count) else {
                return self.deny("kicked as-enters sub-ability `PutCounter`".into());
            };
            if p.take("Defined").as_deref() != Some("Self")
                || p.take("ETB").as_deref() != Some("True")
            {
                return self.deny("kicked as-enters sub-ability `PutCounter`".into());
            }
            *sub = p.take("SubAbility");
            if let Some(key) = p.first_key() {
                return self.deny(format!("unclaimed parameter `PutCounter.{key}`"));
            }
            self.body.enter_modifiers.push(format!(
                "EnterModifier::WithCountersIf {{ kind: {kind}, count: Amount::Fixed({count}), \
                 condition: Condition::KickedWith({kicker}) }}"
            ));
        }
        Some(())
    }

    /// Two granted lines that are the halves of one sentence, "whenever a …
    /// creature blocks or becomes blocked by this creature": one granted
    /// ability, held to the same pairing as the printed form
    /// ([`Tx::pair_block_half`]).
    pub(super) fn lane_granted_block_pair(&mut self, names: &[&str]) -> LaneRead<String> {
        let [first, second] = names else {
            return LaneRead::NotMine;
        };
        let half = |name: &str| {
            self.svars
                .get(name)
                .filter(|line| {
                    line.trim_start()
                        .starts_with("Mode$ AttackerBlockedByCreature ")
                })
                .cloned()
        };
        let (Some(first), Some(second)) = (half(first), half(second)) else {
            return LaneRead::NotMine;
        };
        let (abilities, statics) = (self.body.abilities.len(), self.body.statics.len());
        let trigger_mode = self.trigger_mode.take();
        let block_line = self.block_line.take();
        let block_half = self.block_half.take();
        let one_or_more = std::mem::replace(&mut self.block_line_one_or_more, false);
        let on_a_spell = std::mem::replace(&mut self.on_a_spell, false);
        let granted = std::mem::replace(&mut self.in_granted_trigger, true);
        let read = self
            .triggered(&first)
            .and_then(|()| self.triggered(&second));
        self.in_granted_trigger = granted;
        self.on_a_spell = on_a_spell;
        self.block_line_one_or_more = one_or_more;
        let paired = std::mem::replace(&mut self.block_half, block_half).is_none();
        self.block_line = block_line;
        self.trigger_mode = trigger_mode;
        let one = self.body.abilities.len() == abilities + 1;
        let ability = one.then(|| self.body.abilities.pop()).flatten();
        self.body.abilities.truncate(abilities);
        match ability {
            Some(ability)
                if read.is_some()
                    && paired
                    && ability.starts_with("triggered!(Trigger::BlocksOrBecomesBlockedBy(")
                    && !ability.contains("zone = TriggerZone::") =>
            {
                let name = self.body.ability_static("GRANTED_TRIGGER_", &ability);
                LaneRead::Mine(Some(format!("Modifier::GrantTriggeredDefinition(&{name})")))
            }
            _ => {
                self.body.statics.truncate(statics);
                if read.is_none() {
                    return LaneRead::Mine(None);
                }
                LaneRead::Mine(self.deny("a granted pair of block triggers".into()))
            }
        }
    }
}

/// "… unless you have an enduring story", which an untap line writes as a
/// flag of its own: the condition under which the static applies.
pub(super) fn untold_story(p: &mut Params) -> Option<String> {
    if p.peek("EnduringStory") != Some("False") {
        return None;
    }
    p.take("EnduringStory");
    Some(", condition = Some(Condition::Not(&Condition::EnduringStory))".to_string())
}

/// "… have absorb N" (CR 702.64a): "if a source would deal damage to this
/// creature, prevent N of that damage", as an ability of the creature that
/// has it, so that each grant prevents for itself (CR 702.64c) and a
/// creature that loses its abilities loses this one.
pub(super) fn granted_absorb(keyword: &str) -> Option<String> {
    let n: u16 = keyword.strip_prefix("Absorb:")?.trim().parse().ok()?;
    (n > 0).then(|| {
        format!(
            "Modifier::GrantStatic {{ filter: &Filter::This, \
             modifier: &Modifier::PreventDamageToAffectedPerSource {{ \
             sources: &Filter::Any, combat_only: false, amount: Amount::Fixed({n}) }} }}"
        )
    })
}

/// "If a creature attacking causes a triggered ability … to trigger, that
/// ability triggers an additional time" while a condition holds. The rule
/// without a condition has no place for one, so it is written as the form
/// that names its cause.
pub(super) fn guarded_attack_multiplier(rule: &str, condition: &str) -> Option<String> {
    let source = rule
        .strip_prefix(
            "AbilityDef::Replacement(ReplacementRule::TriggerMultiplier { source_filter: ",
        )?
        .strip_suffix(", event: TriggerEventKind::Attack })")?;
    Some(format!(
        "AbilityDef::Replacement(ReplacementRule::TriggerMultiplierMatching {{ \
         source_filter: {source}, cause: TriggerCause::Attack(&Filter::CREATURE), \
         condition: Some({condition}) }})"
    ))
}

/// Whether a filter has a `;` that is not the comma of a card's name
/// (`!namedAegis; the Second`).
pub(super) fn semicolon_outside_a_name(valid: &str) -> bool {
    valid
        .split([',', '.', '+'])
        .any(|atom| atom.contains(';') && !atom.trim_start_matches('!').starts_with("named"))
}

/// Gives a parameter the line has another value.
fn set(p: &mut Params, key: &str, value: &str) {
    for (_, old) in p.entries.iter_mut().filter(|(k, _)| k == key) {
        *old = value.to_string();
    }
}

/// `ability` with its one exile recorded as this source's, when it is of
/// the kind [`Tx::lane_link_exile_producer`] names.
fn linked_exile(ability: &str) -> Option<String> {
    const TOP: &str = "Effect::ExileTop { who: ";
    let (head, rest) = ability.split_once(TOP)?;
    let (who, rest) = rest.split_once(", count: Amount::Fixed(")?;
    let (count, tail) = rest.split_once(") }")?;
    let one_player = matches!(
        who,
        "PlayerRel::You"
            | "PlayerRel::Recipient"
            | "PlayerRel::DamagedPlayer"
            | "PlayerRel::DefendingPlayer"
            | "PlayerRel::EventPlayer"
    );
    if !one_player
        || count.is_empty()
        || !count.chars().all(|c| c.is_ascii_digit())
        || !tail.starts_with(']')
        || tail.contains(TOP)
    {
        return None;
    }
    Some(format!(
        "{head}Effect::RevealUntilThen {{ library: {who}, filter: &Filter::Any, \
         count: Amount::Fixed({count}), max_revealed: Some(Amount::Fixed({count})), \
         exile_while_revealing: true, found: RevealUntilFound::ExileLinked, \
         rest: RevealUntilRest::StayInLibrary, then: &[] }}{tail}"
    ))
}

/// Every set of `picks` different kinds, in printed order, as entry shapes.
fn counter_choices(kinds: &[String], picks: usize) -> Vec<String> {
    let one = |kind: &String| format!("CopyMod::AddCounter({kind}, 1)");
    if picks == 1 {
        return kinds.iter().map(|k| format!("&[{}]", one(k))).collect();
    }
    let mut out = Vec::new();
    for (at, first) in kinds.iter().enumerate() {
        for second in &kinds[at + 1..] {
            out.push(format!("&[{}, {}]", one(first), one(second)));
        }
    }
    out
}
