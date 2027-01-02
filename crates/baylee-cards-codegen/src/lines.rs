//! Which printed sentence an ability came from.
//!
//! `docs/client.md` says the `//! Oracle:` header lines are "ordered to
//! match the ability list", and the stack-text feature rests on that being
//! true: an ability that knows its sentence can be shown in the player's
//! own language as what it *does*, instead of as "+1".
//!
//! This is the one reader of that claim, and it lives here because three
//! callers will need the same answer — codegen is to write the table and
//! `validate` to check it; `xtask ability-lines` measures it today. Two
//! readings that drifted would be a table nothing was holding.
//!
//! It maps **one face**. A card's abilities are per face by
//! `CardDef::abilities_for_face` — a back face never inherits the front's
//! — and a client renders one face's text at a time, so an index into a
//! string holding both faces' sentences would point past the end of the
//! one being read.
//!
//! It matches on **shape and content**, and the second half is not
//! optional. Shape alone cannot tell a walker's `+1` from its `−3` or a
//! `Dies` trigger from an `Enters` one, so a card whose abilities are in
//! each other's places walks in order and reports as aligned — an upper
//! bound wearing a count's clothes.

use baylee_cards_dsl::{
    AbilityDef, AltCondition, AlternativeCost, Amount, Cost, CostDeed, CostPart, CostTo,
    CounterKind, Effect, Filter, StepKind, Trigger,
};
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;

/// The sentences a printed oracle text is made of.
///
/// Re-exported rather than written here: the client resolves the index
/// this module hands out against a *localized* printed text and cannot
/// reach this crate, so the split belongs to `baylee-core`, which both
/// ends depend on.
pub use baylee_core::oracle::sentences;

mod grants;
use grants::{granted_cost, grants_keyword};

mod modes;
pub use modes::map_modes;

mod shape;
pub use shape::line_shape;

/// What shape an oracle sentence or an ability is, coarsely enough that the
/// two can be held against each other.
///
/// The point is not to understand the sentence — it is to say which of the
/// five *kinds* of line a card prints it is, because that is all a
/// per-ability line index needs in order to be checkable.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum LineShape {
    /// `+1:`, `0:`, `−3:` — a planeswalker's loyalty ability.
    Loyalty,
    /// "When…", "Whenever…", "At…" — a triggered ability.
    Triggered,
    /// A cost, a colon, an effect — an activated ability.
    Activated,
    /// A saga chapter: "I —", "II, III —".
    Chapter,
    /// `{T}: Add {G}.` — a mana ability, on both sides.
    ///
    /// It was `Other`, which is the right answer to the question this
    /// module was first asked ("which sentence goes on the stack") and the
    /// wrong one to the question it is asked now. A mana ability never uses
    /// the stack (CR 605.1), so it is **not** counted in `FaceLines::stackable`
    /// and never will be — but it *is* drawn, on the ability sheet, where
    /// the owner asked to read the card's own sentence rather than a label
    /// this client composed. A shape of its own is what lets both be true:
    /// excluded from the denominator, and still placed.
    ///
    /// It has to be said on **both** sides or the exclusion is only half
    /// applied — Karakas prints two `{T}:` lines and only one of them is
    /// the mana, so its bounce ability fitted both and took whichever came
    /// first.
    Mana,
    /// `Lands you control have "{T}: Add one mana of any color."` — a
    /// sentence that grants an activated ability, which it prints in
    /// quotation marks (CR 113.10a), on both sides.
    ///
    /// Its own shape so a player can be told whose sentence a granted
    /// ability is (#212). The land under a Chromatic Lantern prints nothing
    /// about the `{T}` it was given; the Lantern does. As [`Self::Other`]
    /// the static had no line and the row read "Granted ability".
    ///
    /// Not every grant: one written inside an ability that already has a
    /// sentence of its own shape, such as Urza's Saga's chapters or Spawning
    /// Pool's `{1}{B}:`, is found under that shape. This is for abilities
    /// otherwise classified as [`Self::Other`]: statics, copy clauses
    /// (`…except it has "{T}: Add {U}."`) and spell effects.
    ///
    /// A static never uses the stack, so it is not counted in
    /// [`Self::stackable`].
    Grant,
    /// Anything else a card prints: a static ability, a keyword line, the
    /// body of an instant or sorcery.
    Other,
}

impl LineShape {
    /// Whether an ability of this shape can be a stack entry at all.
    ///
    /// The denominator of the whole feature, in one place instead of three
    /// `!= LineShape::Other` filters that would each have had to learn
    /// about [`LineShape::Mana`] separately.
    #[must_use]
    pub fn stackable(self) -> bool {
        !matches!(self, Self::Other | Self::Mana | Self::Grant)
    }
}

/// A printed line with its reminder text taken off.
///
/// It is `pub` because `xtask validate` wants the same thing over a whole
/// oracle text, and two implementations of "take the brackets out" are two
/// things that can disagree about a card.
///
/// Reminder text is the card explaining itself to a player, and it holds a
/// whole second sentence inside brackets — cycling prints
/// `Cycling {B} ({B}, Discard this card: Draw a card.)`, whose bracketed
/// half carries a colon and a second `{B}`. Reading the line whole made
/// forty cycling lands look like activated abilities with the wrong cost,
/// which is a fault in the reader and not a finding about the pool.
#[must_use]
pub fn without_reminder(line: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in line.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Where this line's **own** ability puts its colon, if it has one.
///
/// CR 113.10a: "An effect that adds an activated ability may include
/// activation instructions for that ability. These instructions become part
/// of the ability that's added to the object." A sentence that prints an
/// ability inside quotation marks is therefore quoting a cost and an effect
/// belonging to whatever it grants, never to the object printing them —
/// Chromatic Lantern's `Lands you control have "{T}: Add one mana of any
/// color."` is a static ability, and that colon is the lands'.
///
/// Read whole, that sentence answered [`LineShape::Mana`], and the
/// lantern's own mana ability then claimed it — one sentence *before* its
/// own, which is the direction that makes it invisible: the walk in [`map`]
/// goes forwards and never looked at the right line at all. Every card that
/// grants a quoted ability is a candidate, and thirteen of this pool's
/// printed sentences put a colon inside quotation marks.
///
/// The quotation mark is ASCII `"` and the toggle is symmetric because that
/// is what the pool prints: of its 52 oracle sentences carrying one, none
/// has an odd number of them and none prints a curly quote. A directional
/// pair needs a different state machine, and one is not invented here for a
/// spelling no printing uses.
fn ability_colon(line: &str) -> Option<usize> {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => return Some(i),
            _ => {}
        }
    }
    None
}

/// The printed payment of a bare "Crew N" or "Saddle N" keyword.
///
/// Both are activated abilities whose cost is tapping creatures, so the line
/// carries no `{`, and a printing that drops the reminder leaves no colon for
/// [`reminder_spells_out_an_ability`] to find either: Unlicensed Hearse
/// prints "Crew 2" and not a word more, and its crew ability had no
/// sentence.
fn numbered_tapping_cost(line: &str) -> Option<CostPart> {
    if let Some(number) = line.strip_prefix("Crew ") {
        return number.parse().ok().map(CostPart::Crew);
    }
    line.strip_prefix("Saddle ")?
        .parse()
        .ok()
        .map(CostPart::Saddle)
}

/// The cost of an Equip keyword, including one preceded by an ability word.
fn equip_cost_head(line: &str) -> Option<&str> {
    let equip = line.split_once(" — ").map_or(line, |(_, rest)| rest);
    let rest = equip.strip_prefix("Equip")?;
    let cost = rest
        .strip_prefix('—')
        .or_else(|| rest.strip_prefix(' ').filter(|cost| cost.starts_with('{')))?;
    let cost = cost.split('.').next()?.trim();
    (!cost.is_empty()).then_some(cost)
}

/// A type-changing effect may grant crew without quoting an activation.
fn granted_crew_number(line: &str) -> Option<u8> {
    let lower = line.to_ascii_lowercase();
    let (_, tail) = lower.split_once(" with crew ")?;
    tail.split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// Whether a keyword line's own reminder text writes out an activated
/// ability.
///
/// The second half of the branch above, and the reason it is needed: a
/// keyword whose cost is mana prints that cost on the line — `Equip {2}`,
/// `Cycling {1}{B}` — and is found by the `{`. A keyword whose cost is
/// something else prints nothing but the word, and `Station` is the pool's
/// one example: `Station (Tap another creature you control: Put charge
/// counters equal to its power on this Spacecraft. …)`. Read as
/// [`LineShape::Other`] it was a card whose only activated ability had no
/// sentence at all, and the client drew the row as "Ability 1".
///
/// The colon is what separates the two kinds of keyword, and it is the
/// card's own punctuation rather than a guess: a keyword that *is* an
/// activated ability spells the ability out in its reminder, cost and colon
/// and all, while a keyword that is a bit describes a rule —
/// `Flying (This creature can't be blocked except by creatures with flying
/// or reach.)` has no colon anywhere in it.
fn reminder_spells_out_an_ability(printed: &str) -> bool {
    let Some((_, rest)) = printed.split_once('(') else {
        return false;
    };
    rest.split_once(')')
        .map_or(rest, |(inside, _)| inside)
        .contains(':')
}

/// The shape of one compiled ability.
///
/// A **mana ability is [`LineShape::Mana`]**, which is not the stack entry
/// this table was first built for (CR 605.1) and is still a sentence a
/// player reads. It used to be `Other`, and a mana ability therefore had no
/// printed text at all — the reason the ability sheet composed its own
/// label for one. A shape of its own places it while
/// [`LineShape::stackable`] keeps it out of the count.
///
/// A land with no printed mana line at all — a Bayou, whose type line
/// entitles it to mana by CR 305.6 and whose only text is the reminder —
/// has no `AbilityDef` here either, so there is nothing to place and this
/// never sees it.
pub fn ability_shape(ability: &baylee_cards_dsl::AbilityDef) -> LineShape {
    use baylee_cards_dsl::AbilityDef as A;
    match ability {
        _ if ability.is_saga_chapter() => LineShape::Chapter,
        A::Loyalty { .. } => LineShape::Loyalty,
        A::ModalActivated { .. } => {
            if ability.is_mana_ability() {
                LineShape::Mana
            } else {
                LineShape::Activated
            }
        }
        // The one trigger that is not a stack entry (CR 605.1b, 605.4a).
        A::Triggered { .. } if ability.is_triggered_mana_ability() => LineShape::Mana,
        A::Triggered { .. } | A::ModalTriggered { .. } | A::Echo { .. } | A::Ward { .. } => {
            LineShape::Triggered
        }
        A::Activated {
            cost,
            effects,
            targets,
            second_targets,
            third_targets,
            mana_ability,
            ..
        }
        | A::ActivatedConditional {
            cost,
            effects,
            targets,
            second_targets,
            third_targets,
            mana_ability,
            ..
        } => {
            if *mana_ability
                && baylee_cards_dsl::mana_rule::activated_mana_ability(
                    cost,
                    effects,
                    targets.is_some() || second_targets.is_some() || third_targets.is_some(),
                )
            {
                LineShape::Mana
            } else {
                LineShape::Activated
            }
        }
        _ if granted_cost(ability).is_some() || grants_keyword(ability).is_some() => {
            LineShape::Grant
        }
        _ => LineShape::Other,
    }
}

/// What a sentence prints inside each pair of quotation marks: one sentence
/// may grant several abilities ("has "…" and "{4}: Draw a card."").
///
/// The ASCII `"` for [`ability_colon`]'s reason: it is what the pool prints.
fn quoted(line: &str) -> impl Iterator<Item = &str> {
    let closed = line.matches('"').count() / 2;
    line.split('"').skip(1).step_by(2).take(closed)
}

/// The loyalty cost a line prints, if it prints one.
///
/// The minus a card prints is U+2212 and the plus is written out, so `+1`,
/// `0` and `−3` are three different heads. This is the whole reason a
/// content check exists: all four of Jace, the Mind Sculptor's abilities
/// are `LineShape::Loyalty`, and only the number says which sentence is
/// which. A matcher that reads shape alone walks a swapped pair in order
/// and calls it aligned.
pub fn loyalty_head(line: &str) -> Option<i8> {
    let line = without_reminder(line);
    let (head, _) = line.split_once(':')?;
    let head = head.trim().replace('\u{2212}', "-");
    if head == "-X" {
        return Some(baylee_cards_dsl::AbilityDef::LOYALTY_MINUS_X);
    }
    head.parse().ok()
}

/// A roman chapter numeral, as a saga prints it.
pub fn roman(src: &str) -> Option<u8> {
    match src {
        "I" => Some(1),
        "II" => Some(2),
        "III" => Some(3),
        "IV" => Some(4),
        "V" => Some(5),
        _ => None,
    }
}

/// The chapters one saga line is the text of — several, because a saga
/// prints "I, II —" when two chapters do the same thing.
pub fn chapter_head(line: &str) -> Option<Vec<u8>> {
    let line = without_reminder(line);
    let (head, _) = line.split_once(" — ")?;
    head.split(',').map(|part| roman(part.trim())).collect()
}

fn class_level_head(line: &str) -> Option<u8> {
    let line = without_reminder(line);
    let (_, level) = line.split_once(':')?;
    level.trim().strip_prefix("Level ")?.parse().ok()
}

/// The `{…}` symbols a string prints, in order.
pub fn braced(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        out.push(rest[open + 1..open + close].to_string());
        rest = &rest[open + close + 1..];
    }
    out
}

/// Does a compiled activation cost fit the head of a printed line?
///
/// Compares symbols and the non-mana payments the printed form identifies
/// directly, such as Crew's number, Equip's life payment, and Exert.
pub fn cost_fits(cost: &Cost, line: &str) -> bool {
    let line = without_reminder(line);
    let numbered_cost = cost
        .parts
        .iter()
        .find(|part| matches!(part, CostPart::Crew(_) | CostPart::Saddle(_)));
    if numbered_tapping_cost(&line).as_ref() != numbered_cost {
        return false;
    }
    // A keyword ability prints its cost with no colon after it — "Cycling
    // {B}" is a whole line — so a line without one is read as all cost.
    let head =
        if let Some(equip) = equip_cost_head(&line) {
            let lower = equip.to_ascii_lowercase();
            if !cost.parts.iter().all(|part| {
                part_named(part, &lower).unwrap_or(true) && sacrifice_named(part, &lower)
            }) {
                return false;
            }
            equip
        } else {
            line.split_once(':').map_or(line.as_str(), |(head, _)| head)
        };
    if let Some((a, b)) = cost.parts.iter().find_map(|p| match p {
        CostPart::Either(a, b) => Some((*a, *b)),
        _ => None,
    }) {
        return [a, b].into_iter().any(|sub| {
            cost_branch_fits(&cost.mana.combine(&sub.mana), cost.parts, sub.parts, head)
        });
    }
    cost_branch_fits(&cost.mana, cost.parts, &[], head)
}

fn cost_branch_fits(
    mana: &baylee_core::mana::ManaCost,
    outer_parts: &[baylee_cards_dsl::CostPart],
    branch_parts: &[baylee_cards_dsl::CostPart],
    head: &str,
) -> bool {
    use baylee_cards_dsl::CostPart;
    let has_part =
        |wanted: &CostPart| outer_parts.contains(wanted) || branch_parts.contains(wanted);
    let printed = braced(head);
    let head_lower = head.trim_start().to_ascii_lowercase();
    let is_outlast_header =
        head_lower.starts_with("outlast ") || head_lower.starts_with("outlast\u{2014}");
    let taps = printed.iter().any(|s| s == "T") || is_outlast_header;
    let untaps = printed.iter().any(|s| s == "Q");
    if taps != has_part(&CostPart::TapSelf) || untaps != has_part(&CostPart::UntapSelf) {
        return false;
    }
    // Exert has no symbol, and Waterbend prints a braced generic count without
    // setting `cost.mana`; both must distinguish otherwise identical headers.
    if head.to_lowercase().contains("exert") != has_part(&CostPart::ExertSelf) {
        return false;
    }
    let parts = outer_parts.iter().chain(branch_parts);
    let has_waterbend = parts
        .clone()
        .any(|part| matches!(part, CostPart::Waterbend(_) | CostPart::WaterbendX));
    if head.to_ascii_lowercase().contains("waterbend") != has_waterbend {
        return false;
    }
    let energy: usize = parts
        .clone()
        .filter_map(|part| match part {
            CostPart::PayEnergy(n) => Some(usize::from(*n)),
            _ => None,
        })
        .sum();
    let energy_x = parts
        .clone()
        .filter(|part| matches!(part, CostPart::PayEnergyX))
        .count();
    let mut want = braced(&mana.to_string());
    for part in parts {
        match part {
            CostPart::Waterbend(n) if *n > 0 => want.push(n.to_string()),
            CostPart::WaterbendX => want.push("X".to_string()),
            _ => {}
        }
    }
    want.retain(|s| s != "0");
    want.sort();
    for alt_head in head.split(" or ") {
        let mut alt_printed = braced(alt_head);
        let lower = alt_head.to_ascii_lowercase();
        // “Pay eight {E}” prints one glyph for eight counters.
        let spelled_energy: usize = lower
            .split(',')
            .filter_map(|part| {
                let number = part.trim().strip_prefix("pay ")?.strip_suffix(" {e}")?;
                let count = usize::try_from(crate::landgen::number(number)?).ok()?;
                count.checked_sub(1)
            })
            .sum();
        let printed_energy = alt_printed.iter().filter(|s| *s == "E").count() + spelled_energy;
        let printed_energy_x = lower.matches("pay x {e}").count();
        if (printed_energy, printed_energy_x) != (energy + energy_x, energy_x) {
            continue;
        }
        alt_printed.retain(|s| s != "T" && s != "Q" && s != "E" && s != "0");
        alt_printed.sort();
        if alt_printed == want {
            return true;
        }
    }
    false
}

/// Does what a mana ability *makes* fit the body of a printed line?
///
/// [`cost_fits`] is not enough on its own here, and Yavimaya Coast is why:
/// it prints `{T}: Add {C}.` and `{T}: Add {G} or {U}. …`, two lines whose
/// costs are the same symbol. Reading the colours after "Add" separates
/// them, which is the same job [`loyalty_head`] does for a walker.
///
/// It compares **sets**, because the amount is written in words as often as
/// in symbols ("Add two mana", "Add {C}{C}"), and it **accepts a body with
/// no symbols in it at all** — "Add one mana of any color", "Add X mana of
/// any one color" — where there is nothing to compare and the cost is the
/// only handle left. A card printing two such lines would be `ambiguous`,
/// which is the number that says so rather than a silent coin toss.
fn mana_fits(effects: &[baylee_cards_dsl::Effect], line: &str) -> bool {
    use baylee_cards_dsl::effect::{Effect, ManaSource};
    let line = without_reminder(line);
    let Some((_, body)) = line.split_once(':') else {
        return true;
    };
    // What the mana may be spent on is no mana: Troyan's restriction names
    // spells "with {X} in their mana costs".
    let body = body
        .to_lowercase()
        .find("spend this mana")
        .map_or(body, |at| body.get(..at).unwrap_or(body));
    let mut printed: Vec<String> = braced(body);
    if printed.is_empty() {
        return true;
    }
    printed.sort();
    printed.dedup();
    let mut made: Vec<String> = Vec::new();
    for effect in effects {
        let source = match effect {
            Effect::AddMana { source, .. } => *source,
            Effect::AddManaFor { color, .. } => ManaSource::Fixed(*color),
            _ => continue,
        };
        match source {
            ManaSource::Fixed(color) => made.push(symbol(color).to_string()),
            ManaSource::Choice(colors) => {
                made.extend(colors.iter().map(|c| symbol(*c).to_string()));
            }
            // None of these names a colour the card could print, so none
            // has anything to be held against — `{T}: Add one mana of any
            // color in your commander's color identity` carries no symbol
            // either, and neither does "one mana of the chosen color".
            // `ChosenOr` prints the {W} beside it, but the line as a whole
            // is still half unprintable, so it is let through with them.
            ManaSource::IntrinsicBasicLandTypes
            | ManaSource::CommanderIdentity
            | ManaSource::ColorsAmong { .. }
            | ManaSource::CircledColors
            | ManaSource::ExiledWithSource
            | ManaSource::NotedActivationMana
            | ManaSource::LandColor { .. }
            | ManaSource::Chosen
            | ManaSource::ChosenOr(_) => return true,
        }
    }
    if made.is_empty() {
        return true;
    }
    made.sort();
    made.dedup();
    // "{T}: Add {U}. If you played a land this turn, add {B} instead." is
    // one sentence printing two outputs of which the ability makes one at a
    // time, so what it makes has to be *among* what is printed rather than
    // all of it. River of Tears found it: its ability makes {U}, and a
    // reader wanting both symbols left that ability with no sentence.
    if line.to_lowercase().contains(" instead") {
        return made.iter().all(|m| printed.contains(m));
    }
    if printed == made {
        return true;
    }
    // "{T}: Add {U} or {C}{U}." and "Add {B}{B} or {G}{G}." print two outputs
    // in one clause, which compile to one mana ability per arm where an arm is
    // more than one symbol. Arms of one symbol each are a `ManaSource::Choice`
    // of one ability, and one that makes less than the choice is not it.
    let first_sentence = body.split('.').next().unwrap_or(body);
    let arms: Vec<Vec<String>> = first_sentence
        .split(',')
        .flat_map(|part| part.split(" or "))
        .map(braced)
        .filter(|arm| !arm.is_empty())
        .collect();
    if arms.len() > 1 && arms.iter().any(|arm| arm.len() > 1) {
        return arms.into_iter().any(|mut arm| {
            arm.sort();
            arm.dedup();
            arm == made
        });
    }
    false
}

/// The letter a colour is printed as inside braces.
fn symbol(color: baylee_core::mana::ManaColor) -> &'static str {
    use baylee_core::mana::ManaColor as C;
    match color {
        C::White => "W",
        C::Blue => "U",
        C::Black => "B",
        C::Red => "R",
        C::Green => "G",
        C::Colorless => "C",
    }
}

/// Words the printed sentence must carry for a trigger to have come from it.
///
/// Coarse on purpose. It is not parsing the sentence, it is refusing the
/// swap: two triggered abilities on one card print two sentences, and
/// "enter" against "dies" is all it takes to say which is which. An empty
/// slice would be an honest "this variant makes no claim"; none of them
/// needs one yet.
///
/// The words are **stems**, because a card names its own subject and the
/// verb agrees with it: Sun Titan prints "Whenever this creature enters or
/// attacks" and Aang and Katara print "Whenever Aang and Katara enter or
/// attack". Matching "attacks" reported the second of those as an ability
/// with no sentence, which is the reader being wrong about the pool.
///
/// `EntersBattlefieldEvoked` is the one that must **not** say "enter".
/// Evoke's sacrifice is printed as the keyword line "Evoke {2}{U}" and not
/// as a sentence at all, so a trigger that accepted an "enters" line took
/// Mulldrifter's *other* ETB — the draw — and the card was reported as
/// aligned while its table pointed two abilities at one sentence and left
fn step_begin_words(step: StepKind) -> &'static [&'static str] {
    match step {
        StepKind::Upkeep => &["upkeep"],
        StepKind::Draw => &["draw step"],
        StepKind::CombatBegin => &["beginning of combat"],
        StepKind::DeclareAttackers => &["declare attackers step"],
        StepKind::DeclareBlockers => &["declare blockers step"],
        StepKind::CombatDamage => &["combat damage step"],
        StepKind::CombatEnd => &["end of combat"],
        StepKind::End => &["end step"],
        StepKind::FirstMain => &["first main phase"],
        StepKind::SecondMain => &["second main phase"],
        StepKind::PostcombatMain => &["postcombat main phase"],
    }
}

/// the real one unclaimed. Reveillark is what showed it: its two triggers
/// are "leaves" and evoke, nothing says "enters", and it was the only one
/// of the three evoke cards the old reading could not quietly mismatch.
#[allow(clippy::too_many_lines)] // Exhaustive one-arm-per-Trigger-variant word table.
pub fn trigger_words(trigger: &baylee_cards_dsl::Trigger) -> &'static [&'static str] {
    use baylee_cards_dsl::Trigger as T;
    match trigger {
        T::EntersBattlefield(filter) if of_a_token(filter) => &["enter", "create"],
        T::EntersBattlefield(_) | T::EntersBattlefieldFromGraveyardOrCast(_) => &["enter"],
        T::EntersBattlefieldEvoked => &["evoke"],
        T::CycledThis | T::Cycled { .. } => &["cycle"],
        T::EnteredThisFrom(_) | T::EntersFrom { .. } => &["enters"],
        T::ShufflesLibrary(_) => &["shuffle"],
        T::SpellCopied(_) => &["copy", "copies"],
        T::Discarded { .. }
        | T::DiscardedThis
        | T::DiscardedThisByOpponent
        | T::OneOrMoreCardsDiscarded { .. } => &["discard"],
        T::LeavesBattlefield(_) | T::LinkedCreatureLeaves => &["leave"],
        T::LeavesGraveyard(_) => &["leaves your graveyard", "leave your graveyard"],
        // "From anywhere" or "from your library": what tells it from a dies
        // trigger on the same card (Worldspine Wurm).
        T::PutIntoGraveyard { .. } => &["graveyard from"],
        // "Leaves the battlefield without dying", "is returned to your hand".
        T::LeavesBattlefieldTo { .. } => &["leave", "return", "put into"],
        T::AnyOf(alternatives) => match alternatives.first() {
            Some(first) => trigger_words(first),
            None => &[],
        },
        T::OnlyOnce(event) => trigger_words(event),
        T::PhasesIn(_) => &["phases in", "phase in"],
        T::PhasesOut(_) | T::PhasesOutOrLeavesBattlefield(_) => &["phases out", "phase out"],
        T::Dies(_) | T::DiesNotSacrificed(_) | T::DiesAfterDamageByThis(_) => &[
            "die",
            "put into a graveyard",
            "put into your graveyard",
            "put into their graveyard",
            "put into an opponent's graveyard",
        ],
        T::CastThisWithMana(_)
        | T::SpellCast(_)
        | T::SpellCastUsingSourceMana(_)
        | T::SpellCastWithHelp(_)
        | T::SpellCastOrCopied(_)
        | T::InstantCastAfterFirst { .. }
        | T::NthSpellCast { .. }
        | T::FirstNoncreatureSpellCast(_)
        | T::SpellCastTargeting { .. }
        | T::SpellCastAt { .. } => &["cast"],
        T::BecomesTarget
        | T::EnchantedBecomesTarget
        | T::TargetedByOpponent { .. }
        | T::BecomesTargetEx { .. } => &["becomes the target", "become the target"],
        T::TurnedFaceUp | T::TurnedFaceUpMatching(_) => &["turned face up"],
        T::BecomesAttached { .. } => &["becomes attached"],
        T::LosesExactLifeTo { .. } => &["lose exactly"],
        T::TransformsIntoThis => &["transforms into"],
        T::Mutates => &["mutates"],
        T::UnlockThisDoor(_) => &["unlock this door"],
        T::Ward => &["ward"],
        T::ExiledFromBattlefield(_) => &["exiled"],
        T::DiesOrExiled(_) => &[
            "die",
            "put into a graveyard",
            "put into your graveyard",
            "put into their graveyard",
            "put into an opponent's graveyard",
            "exile",
        ],
        T::DealsCombatDamageToCreature(_)
        | T::DealsCombatDamageToPlayer(_)
        | T::DealsCombatDamageToPlayerWithout { .. }
        | T::DealsCombatDamageToPlayerOrPlaneswalker(_)
        | T::DealsCombatDamageToPlayerOrBattle(_)
        | T::DealsCombatDamage(_)
        | T::DealsCombatDamageToYou(_)
        | T::OneOrMoreDealCombatDamageToPlayer(_)
        | T::GroupDealsCombatDamageToPlayer(_)
        | T::DealtDamageFirstTimeEachTurn(_)
        | T::DealsCombatDamageToOpponent(_)
        | T::DealsDamageToPlayer { .. }
        | T::DealsNoncombatDamageToPlayer { .. }
        | T::DealsDamageToObject { .. }
        | T::DealsDamageToOpponent(_)
        | T::DealsDamage(_)
        | T::DealsDamageOfExactly { .. }
        | T::DealsExactDamageToPlayer { .. }
        | T::DealtDamage(_)
        | T::DealtCombatDamage(_) => &["damage"],
        // Living Artifact and Lich, "Whenever you're dealt damage".
        T::PlayerDealtDamage(_) => &["dealt damage"],
        // Wildfire Elemental, "Whenever an opponent is dealt noncombat damage".
        T::PlayerDealtNoncombatDamage(_) => &["dealt noncombat damage"],
        T::BecomesTapped(_)
        | T::OneOrMoreBecomeTapped(_)
        | T::BecomesTappedFirstTimeEachTurn(_) => &["tap"],
        T::BecomesUntapped(_) => &["untap"],
        T::TappedForTeamwork(_) => &["teamwork"],
        T::AbilityActivated { .. } => &["activates"],
        // Badgermole Cub, "Whenever you tap a creature for mana".
        T::TappedForMana { .. } => &["for mana"],
        // Forsaken Monument, "Whenever you tap a permanent for {C}".
        T::TappedForManaOf { .. } => &["for mana", "for {c}"],
        T::CountersPlaced { .. } | T::CountersReach { .. } | T::EachCounterPut { .. } => {
            &["counter"]
        }
        T::ClassLevelGained(_) => &["this class becomes level"],
        // Divine Intervention, "When you remove the last intervention counter".
        T::LastCounterRemoved { .. } => &["remove the last", "is removed"],
        T::Draws(_) | T::DrawsExceptFirst(_) | T::NthCardDrawnInTurn { .. } => &["draw"],
        T::SearchesLibrary(_) | T::SearchesOwnLibrary(_) => &["search"],
        T::GainsLife(_) | T::LifeFirstTimeEachTurn { loses: false, .. } => {
            &["gain life", "gains life"]
        }
        T::LosesLife(_) | T::LifeFirstTimeEachTurn { loses: true, .. } => {
            &["lose life", "loses life"]
        }
        // Fastbond, "Whenever you play a land".
        T::PlaysLand(_) => &["play a land"],
        T::PlaysAnotherLand => &["play another land"],
        // Prosper, "Whenever you play a card from exile".
        T::PlaysLandFrom { .. } => &["play a land", "plays a land", "play a card"],
        T::Attacks(_)
        | T::OneOrMoreAttack(_)
        | T::AttackWithAtLeast(_)
        | T::AttackWithAtLeastMatching { .. }
        | T::AttackWithExactly(_)
        | T::FirstAttackWithTotalPower(_)
        | T::AttackersDeclaredAtTarget { .. }
        | T::AttackersDeclaredAgainst { .. }
        | T::AttackersNumber { .. }
        | T::AtOnce { .. } => &["attack"],
        // Tyvar the Bellicose, "Whenever a mana ability of this creature
        // resolves".
        T::ManaAbilityResolves(_) => &["mana ability"],
        T::ChaosEnsues => &["chaos ensues"],
        T::PlaneswalkedTo => &["planeswalk to"],
        T::PlaneswalkedAway => &["planeswalk away from"],
        T::AttacksAlone(_) => &["exalted", "attacks alone"],
        // Cockatrice, "Whenever this creature blocks or becomes blocked by
        // a non-Wall creature". Its filter is the *other* creature, so it
        // stays out of `whose_trigger_fits`, where a filter is the subject.
        T::Rampage => &["rampage"],
        T::BlocksOrBecomesBlockedBy(_)
        | T::BlocksOrBecomesBlockedByOneOrMore(_)
        | T::AttachedBlocksOrBecomesBlockedBy(_)
        | T::AttachedBlocksOrBecomesBlockedByOneOrMore(_)
        | T::BecomesBlockedBy(_)
        | T::BecomesBlocked
        | T::ControlledBecomesBlocked(_)
        | T::BlocksCreature(_) => &["block"],
        // Ydwen Efreet, "Whenever this creature blocks".
        T::Blocks(_) => &["blocks"],
        // Merchant Ship, "Whenever this creature attacks and isn't blocked".
        T::AttacksAndIsntBlocked(_) => &["isn't blocked"],
        // The step, not the word "beginning" — every one of these sentences
        // opens with it, so on its own it says nothing and a card printing
        // two of them was a coin toss. Mana Vault prints an upkeep sentence
        // and a draw-step one, and its draw-step trigger claimed the upkeep
        // line: an ability whose effect the card prints two sentences below
        // the one the table pointed at.
        //
        // What each one prints is the template, and the words are the part
        // of it that cannot be phrased otherwise: "At the beginning of your
        // upkeep", "… of your draw step", "… of your end step", "At the
        // beginning of combat on your turn".
        T::StepBegin { step, .. } | T::StepBeginChosenOpponent { step } => step_begin_words(*step),
        // A state trigger (CR 603.8) prints the state it waits for: Sea
        // Serpent's "When you control no Islands".
        T::State(_) => &[
            "when you control no",
            "when there are no",
            "when you have no",
        ],
        // Saga chapters match via `ability.saga_chapters()` / `chapter_head`
        // before `Trigger::trigger_words` is consulted. "When you do" is what
        // an effect just carried out sets off, never a line of its own.
        T::Chapter(_) | T::WhenYouDo => &[],
        T::CoinFlipped { .. } => &["flip"],
        T::DieRolled { .. }
        | T::DiceRolledOnce { .. }
        | T::DieRolledInRange { .. }
        | T::DieRolledHighestNatural { .. } => &["roll"],
        T::Exerted(_) => &["exert"],
        T::ExiledFromLibraryBy { .. } => &["exile"],
        T::ChangesZoneAll { .. } => &["one or more", "enter", "leave", "die", "put into"],
        T::Sacrificed { .. } => &["sacrifice"],
        T::PlayerAttacked(_) => &["is attacked", "attack"],
        T::Enlisted(_) => &["enlist"],
        T::Plotted { .. } => &["plot"],
        T::GaveGift(_) => &["give", "gift"],
        T::Exploited { .. } => &["exploit"],
        T::SpellWarped { .. } => &["warp"],
        T::Scried { .. } => &["scry", "scries"],
        T::Surveilled { .. } => &["surveil", "surveils"],
        T::RoomFullyUnlocked { .. } => &["fully unlock"],
        T::BecomesMonstrous => &["monstrous"],
        T::RingTemptsYou { .. } => &["the ring tempts"],
        T::RingBearerChosen(_) => &["ring-bearer"],
        T::GetsPlayerCounters { .. } => &["you get", "gets"],
        T::Firebends(_) => &["firebend", "firebends"],
        T::CommittedCrime { .. } => &["crime", "commit"],
        T::Expended { .. } => &["expend"],
        T::Clashed { .. } => &["clash"],
        T::DrawRevealed(_) => &["reveal"],
        T::DayNightChanges => &["day", "night"],
        T::LoyaltyAbilityActivated { .. } | T::LoyaltyAbilityActivatedFor { .. } => {
            &["activate", "loyalty ability"]
        }
        T::Performs { action, .. } => match action {
            baylee_cards_dsl::KeywordAction::FaceDilemma => &["a dilemma"],
            baylee_cards_dsl::KeywordAction::Connive => &["connives"],
            baylee_cards_dsl::KeywordAction::LeaveToChance => &["at random"],
            baylee_cards_dsl::KeywordAction::Explore
            | baylee_cards_dsl::KeywordAction::ExploreLand
            | baylee_cards_dsl::KeywordAction::ExploreNonland => &["explores"],
            baylee_cards_dsl::KeywordAction::Proliferate => &["proliferate"],
            baylee_cards_dsl::KeywordAction::CompleteDungeon => &["complete a dungeon"],
            baylee_cards_dsl::KeywordAction::Mill => &["mills", "mill"],
            baylee_cards_dsl::KeywordAction::BecomeMonarch => &["the monarch"],
            baylee_cards_dsl::KeywordAction::BecomeRenowned => &["becomes renowned"],
            baylee_cards_dsl::KeywordAction::Tap => &["you tap"],
            baylee_cards_dsl::KeywordAction::CounterSpell => &["counters a spell"],
        },
        T::CountersPut { .. } => &["put one or more counters", "puts one or more counters"],
        T::CountersPutTogether { .. } => &["counters"],
        T::DamageAtOnce { .. } => &["deal", "damage"],
        T::SpellOrAbility { .. } => &["cast", "activate"],
    }
}

/// Whether the lowercase sentence `line` is `trigger`'s: any one event of a
/// trigger with several ("whenever you gain or lose life") says it.
/// Does this filter ask for a token?
fn of_a_token(filter: &baylee_cards_dsl::Filter) -> bool {
    match filter {
        baylee_cards_dsl::Filter::IsToken => true,
        baylee_cards_dsl::Filter::And(parts) => parts.iter().any(of_a_token),
        _ => false,
    }
}

fn trigger_fits(trigger: &Trigger, line: &str) -> bool {
    if let Trigger::AnyOf(alternatives) = trigger {
        return alternatives.iter().any(|one| trigger_fits(one, line));
    }
    let words = trigger_words(trigger);
    (words.is_empty() || words.iter().any(|w| line.contains(w)))
        && whose_trigger_fits(trigger, line)
}

/// Does the *subject* of a trigger fit the sentence?
///
/// A card whose two triggers use the same verb is where the verb alone runs
/// out, and the pool has a dozen of them: Sheoldred's "whenever **you**
/// draw" beside "whenever **an opponent** draws", Earth King's Lieutenant's
/// "when **this creature** enters" beside "whenever **another Ally** you
/// control enters". Both of each pair fit on the word, and whichever the
/// walk reached first was a coin toss printed as a hit.
///
/// The rules here **refuse** rather than require, which is the half that
/// makes them safe. Requiring a `Filter::This` trigger to say "this" would
/// break every legendary creature, which prints its own name instead
/// ("Whenever Sheoldred enters"); refusing it the sentence that says
/// "another" costs nothing and separates the pair just as well.
#[allow(clippy::too_many_lines)] // One flat list of variants per kind of subject.
fn whose_trigger_fits(trigger: &Trigger, line: &str) -> bool {
    use baylee_cards_dsl::effect::PlayerRel;
    // Only the **subject clause** — everything before the first comma — is
    // read, because that is the half that says whose event this is; the
    // rest is what happens afterwards and routinely names the other player.
    // Abraded Bluffs triggers on *itself* entering and then "deals 1 damage
    // to target opponent"; reading the whole sentence refused it its own
    // line, and eight lands went with it.
    let lower = line.split_once(',').map_or(line, |(clause, _)| clause);
    let others = ["another", "opponent"];
    let itself = [
        "this creature",
        "this land",
        "this permanent",
        "this artifact",
        "this enchantment",
    ];
    // The two tests are mirrors, and both are "…and nobody else", because
    // one sentence can carry two subjects. Hagra Diabolist triggers on
    // "this creature **or** another Ally you control"; Orcish Bowmasters on
    // "when this creature enters **and** whenever an opponent draws". A
    // clause naming both belongs to both abilities, so neither test may
    // refuse it.
    let names_self = || itself.iter().any(|w| lower.contains(w));
    let names_other = || others.iter().any(|w| lower.contains(w));
    let about_someone_else = || names_other() && !names_self();
    let about_itself = || names_self() && !names_other();
    match trigger {
        // A player relation is the plainest case: the sentence names whose
        // draw or cast it is, and one of the two words is always present.
        // A step is the same case with the same words: a card prints "your
        // upkeep" or "each opponent's upkeep", never neither. Fourteen of
        // the pool's `StepBegin` triggers are `You` and one is `Opponent`,
        // so it separates nothing here today — it is written because the
        // step word beside it does, and reading only half of a trigger is
        // what let Mana Vault's draw-step ability sit on the upkeep
        // sentence.
        Trigger::Draws(rel)
        | Trigger::DrawsExceptFirst(rel)
        | Trigger::NthCardDrawnInTurn { who: rel, .. }
        | Trigger::SearchesLibrary(rel)
        | Trigger::SearchesOwnLibrary(rel)
        | Trigger::ShufflesLibrary(rel)
        | Trigger::GetsPlayerCounters { who: rel, .. }
        | Trigger::GainsLife(rel)
        | Trigger::LosesLife(rel)
        | Trigger::LosesExactLifeTo { who: rel, .. }
        | Trigger::LifeFirstTimeEachTurn { who: rel, .. }
        | Trigger::PlaysLand(rel)
        | Trigger::PlaysLandFrom { who: rel, .. }
        | Trigger::InstantCastAfterFirst { who: rel }
        | Trigger::FirstNoncreatureSpellCast(rel)
        | Trigger::PlayerDealtDamage(rel)
        | Trigger::PlayerDealtNoncombatDamage(rel)
        | Trigger::Cycled { by: rel, .. }
        | Trigger::OneOrMoreCardsDiscarded { who: rel, .. }
        | Trigger::SpellCastTargeting { who: rel, .. }
        | Trigger::SpellOrAbility { who: rel, .. }
        | Trigger::LoyaltyAbilityActivatedFor { who: rel, .. }
        | Trigger::Plotted { who: rel, .. }
        | Trigger::GaveGift(rel)
        | Trigger::SpellWarped { who: rel, .. }
        | Trigger::Scried { who: rel }
        | Trigger::Surveilled { who: rel, .. }
        | Trigger::RoomFullyUnlocked { who: rel }
        | Trigger::RingTemptsYou { who: rel }
        | Trigger::Firebends(rel)
        | Trigger::CommittedCrime { who: rel, .. }
        | Trigger::Expended { who: rel, .. }
        | Trigger::Clashed { who: rel, .. }
        | Trigger::Performs {
            who: rel,
            filter: baylee_cards_dsl::Filter::Any,
            ..
        }
        | Trigger::StepBegin { whose: rel, .. } => match rel {
            PlayerRel::You => !lower.contains("opponent"),
            PlayerRel::Opponent | PlayerRel::EachOpponent => lower.contains("opponent"),
            _ => true,
        },
        Trigger::EnteredThisFrom(_) | Trigger::BecomesMonstrous => !about_someone_else(),
        // Rosie Cotton makes a token as she enters and watches the tokens you
        // create: both sentences say both words, and only one event is a token's.
        Trigger::EntersBattlefield(filter) if of_a_token(filter) => lower.contains("token"),
        Trigger::EntersBattlefield(filter)
        | Trigger::EntersBattlefieldFromGraveyardOrCast(filter)
        | Trigger::LeavesBattlefield(filter)
        | Trigger::LeavesBattlefieldTo { filter, .. }
        | Trigger::OneOrMoreBecomeTapped(filter)
        | Trigger::PutIntoGraveyard { filter, .. }
        | Trigger::Dies(filter)
        | Trigger::DiesNotSacrificed(filter)
        | Trigger::Attacks(filter)
        | Trigger::AttacksAlone(filter)
        | Trigger::OneOrMoreAttack(filter)
        | Trigger::AttackersDeclaredAtTarget {
            attackers: filter, ..
        }
        | Trigger::Blocks(filter)
        | Trigger::ControlledBecomesBlocked(filter)
        | Trigger::AttacksAndIsntBlocked(filter)
        | Trigger::AbilityActivated { filter, .. }
        | Trigger::BecomesTapped(filter)
        | Trigger::BecomesTappedFirstTimeEachTurn(filter)
        | Trigger::TappedForMana { filter, .. }
        | Trigger::TappedForManaOf { filter, .. }
        | Trigger::ExiledFromBattlefield(filter)
        | Trigger::DiesOrExiled(filter)
        | Trigger::DealsCombatDamageToCreature(filter)
        | Trigger::DealsCombatDamageToPlayer(filter)
        | Trigger::DealsCombatDamageToPlayerWithout { source: filter, .. }
        | Trigger::DealsCombatDamageToPlayerOrPlaneswalker(filter)
        | Trigger::DealsCombatDamageToPlayerOrBattle(filter)
        | Trigger::DealsCombatDamage(filter)
        | Trigger::OneOrMoreDealCombatDamageToPlayer(filter)
        | Trigger::GroupDealsCombatDamageToPlayer(filter)
        | Trigger::DealtDamageFirstTimeEachTurn(filter)
        | Trigger::DealsCombatDamageToOpponent(filter)
        | Trigger::DealsDamageToPlayer { source: filter, .. }
        | Trigger::DealsNoncombatDamageToPlayer { source: filter, .. }
        | Trigger::DealsDamageToObject { source: filter, .. }
        | Trigger::DealsDamageToOpponent(filter)
        | Trigger::DealsDamage(filter)
        | Trigger::DealsDamageOfExactly { source: filter, .. }
        | Trigger::DealsExactDamageToPlayer { source: filter, .. }
        | Trigger::DealtDamage(filter)
        | Trigger::DealtCombatDamage(filter)
        | Trigger::Performs { filter, .. }
        | Trigger::CountersPut { filter, .. }
        | Trigger::CountersPutTogether { filter, .. }
        | Trigger::SpellCast(filter)
        | Trigger::SpellCastUsingSourceMana(filter)
        | Trigger::SpellCastWithHelp(filter)
        | Trigger::SpellCastOrCopied(filter)
        | Trigger::SpellCopied(filter)
        | Trigger::EntersFrom { filter, .. }
        | Trigger::EachCounterPut { filter, .. }
        | Trigger::RingBearerChosen(filter)
        | Trigger::Exerted(filter)
        | Trigger::Enlisted(filter)
        | Trigger::TappedForTeamwork(filter)
        | Trigger::Exploited {
            exploiter: filter, ..
        } => {
            // "This" narrowed by a condition is still this object: Bogardan
            // Phoenix's two dies triggers are `This` and with and without a
            // death counter, and both are "when this creature dies".
            let names_this =
                |f: &baylee_cards_dsl::Filter| matches!(f, baylee_cards_dsl::Filter::This);
            let this = match filter {
                baylee_cards_dsl::Filter::And(parts) => parts.iter().any(names_this),
                other => names_this(other),
            };
            if this {
                !about_someone_else()
            } else {
                !about_itself()
            }
        }
        _ => true,
    }
}

/// Could this printed line be the text of this compiled ability?
///
/// Shape says a line is *a* loyalty ability; this says it is *the* `+1`.
/// Without it the measurement is an upper bound rather than a count, and a
/// table built on the upper bound points a card's abilities at each
/// other's sentences while every number in the report stays green.
pub fn content_fits(ability: &baylee_cards_dsl::AbilityDef, line: &str) -> bool {
    use baylee_cards_dsl::AbilityDef as A;
    match ability {
        A::Loyalty { cost, .. } => loyalty_head(line) == Some(*cost),
        A::Activated {
            cost,
            effects,
            mana_ability: true,
            ..
        }
        | A::ActivatedConditional {
            cost,
            effects,
            mana_ability: true,
            ..
        } => cost_fits(cost, line) && mana_fits(effects, line),
        A::Activated { cost, effects, .. } | A::ActivatedConditional { cost, effects, .. } => {
            let printed = without_reminder(line);
            if printed == "Station" {
                return cost.mana == ManaCost::ZERO
                    && cost.parts == [CostPart::TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)]
                    && matches!(
                        *effects,
                        [Effect::AddCounter {
                            kind: CounterKind::Charge,
                            amount: Amount::TappedPower
                        }]
                    );
            }
            if equip_cost_head(&printed).is_some()
                && !effects
                    .iter()
                    .any(|effect| matches!(effect, Effect::AttachSelf { .. }))
            {
                return false;
            }
            let level = match *effects {
                [Effect::SetClassLevel(level)] => Some(*level),
                _ => None,
            };
            class_level_head(line) == level && cost_fits(cost, line)
        }
        A::ModalActivated { cost, .. } => class_level_head(line).is_none() && cost_fits(cost, line),
        _ if ability.is_saga_chapter() => {
            let wanted = ability.saga_chapters();
            chapter_head(line).is_some_and(|chapters| wanted.iter().any(|c| chapters.contains(c)))
        }
        A::Triggered {
            trigger: Trigger::ClassLevelGained(level),
            ..
        }
        | A::ModalTriggered {
            trigger: Trigger::ClassLevelGained(level),
            ..
        } => {
            without_reminder(line)
                .to_lowercase()
                .strip_prefix("when this class becomes level ")
                .and_then(|tail| tail.split_once(','))
                .and_then(|(printed, _)| printed.parse().ok())
                == Some(*level)
        }
        A::Triggered { trigger, .. } => {
            trigger_fits(trigger, &without_reminder(line).to_lowercase())
        }
        // Echo prints as the keyword line `Echo {3}{W}{W}`, which is not a
        // sentence and is not shaped like one. Saying so is what stops it
        // taking the neighbouring "When this creature enters" — which is
        // exactly what Karmic Guide's table did before this line existed.
        A::Echo { .. } => line.to_lowercase().contains("echo"),
        A::Ward { .. } => line.to_lowercase().starts_with("ward"),
        // A grant's cost is the one inside the quotation marks, which is the
        // granted ability's and printed as its head (CR 113.10a).
        A::Static(_) | A::CopyOnEnter { .. } | A::CopyOnEnterUntilEot { .. } | A::Spell { .. } => {
            match granted_cost(ability) {
                Some(cost) => {
                    quoted(line).any(|inside| cost_fits(&cost, inside))
                        || granted_crew_number(line).is_some_and(|n| {
                            cost.mana == baylee_core::mana::ManaCost::ZERO
                                && cost.parts == [CostPart::Crew(n)]
                        })
                }
                None => grants_keyword(ability)
                    .is_none_or(|phrase| line.to_lowercase().contains(phrase)),
            }
        }
        // A modal trigger's text is its modes; it carries no handle the
        // code can be held against, so it makes no claim.
        _ => true,
    }
}

/// Words a sentence carries when it is the text of this effect, as stems;
/// empty makes no claim. Coarse, for [`trigger_words`]' reason: it refuses a
/// swap and parses nothing.
///
/// `"equip "` and not `"equip"`: Lead Pipe's other sentence says "this
/// Equipment".
fn effect_words(effect: &Effect) -> &'static [&'static str] {
    match effect {
        Effect::Regenerate { .. } => &["regenerate"],
        Effect::DealDamage { .. } | Effect::DealDamageEach { .. } => &["damage"],
        Effect::DrawCards { .. } => &["draw", "cycling"],
        Effect::AttachSelf { .. } => &["equip ", "equip\u{2014}", "attach", "reconfigure"],
        Effect::ReturnToHand { .. } => &["return"],
        Effect::SacrificeAmountForPlayers { .. } => &["sacrifice"],
        Effect::AddCounter { .. } | Effect::AddCounterSource { .. } => &["counter"],
        Effect::TransformSource => &["transform"],
        Effect::CreateToken { .. } | Effect::CreateTokenN { .. } => &["create"],
        Effect::GainLife { .. } => &["gain"],
        Effect::Destroy { .. } | Effect::DestroyAllOf { .. } => &["destroy"],
        Effect::DiscardForPlayers { .. } | Effect::DiscardCount { .. } => &["discard"],
        Effect::ChooseCreatureType { .. } => &["creature type"],
        Effect::BecomeChosenCreatureType { .. } => &["becomes"],
        Effect::ShuffleGraveyardMatchingIntoLibrary { .. } => &["shuffle"],
        Effect::DeliverGift(_) => &["gift"],
        Effect::Incubate { .. } => &["incubate"],
        Effect::Empower { .. } | Effect::EmpowerJace { .. } => &["empower"],
        Effect::Exploit => &["exploit", "sacrifice"],
        Effect::ReturnCraftedTransformed => &["craft", "return"],
        Effect::Monstrosity(_) => &["monstrosity"],
        Effect::Suspect { .. } => &["suspect"],
        Effect::Unsuspect { .. } => &["unsuspect", "no longer suspected"],
        Effect::ConniveObject { .. } => &["connive"],
        Effect::Airbend { .. } => &["airbend"],
        Effect::GainControlOfSpell { .. } => &["gain control"],
        Effect::ExchangeLifeWithSource { .. } => &["exchange"],
        Effect::ChangeOneTarget { .. } => &["target"],
        Effect::ChooseNewTargetsOfEvent => &["new targets"],
        Effect::TimeTravel => &["time travel"],
        Effect::Conjure(_) => &["conjure"],
        Effect::BecomeDayOrNight(_) => &["becomes day", "becomes night"],
        Effect::PrepareAll(_) => &["prepared"],
        Effect::HarnessSource => &["harness"],
        Effect::BecomeUnprepared { .. } => &["unprepared"],
        Effect::EndTheTurn => &["end the turn"],
        Effect::EndCombatPhase => &["end the combat phase"],
        Effect::RingTemptsYou => &["the ring tempts"],
        Effect::Firebend(_) => &["firebend", "add"],
        Effect::Mobilize(_) => &["mobilize", "warrior"],
        Effect::Detain { .. } | Effect::DetainFilter { .. } => &["detain"],
        _ => &[],
    }
}

/// Whether the sentence says this effect, or makes no claim either way.
fn says_effect(effect: &Effect, lower: &str) -> bool {
    if let Effect::MayDo { effects } = effect {
        return effects.iter().all(|inner| says_effect(inner, lower));
    }
    if matches!(effect, Effect::DamagePermanentAndController { .. }) {
        return lower.contains("damage") && lower.contains("controller");
    }
    let words = effect_words(effect);
    words.is_empty() || words.iter().any(|word| lower.contains(word))
}

/// Whether a mana ability makes something no card prints a symbol for, read
/// off the board. A line printing a symbol is then not its text, as
/// [`mana_fits`] cannot say: it lets such an ability through every line.
/// `ChosenOr` prints the `{W}` beside its choice, so it is not one.
fn mana_has_no_symbol(effects: &[Effect]) -> bool {
    use baylee_cards_dsl::effect::ManaSource as S;
    effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::AddMana { source, .. }
                if !matches!(source, S::Fixed(_) | S::Choice(_) | S::ChosenOr(_))
        )
    })
}

/// Whether a sacrifice's sentence names the card type its filter asks for, or
/// the filter names none: Thaumatog's two costs differ by nothing else.
fn sacrifice_named(part: &CostPart, head: &str) -> bool {
    fn noun(filter: &Filter) -> Option<&'static str> {
        match filter {
            Filter::And(parts) => parts.iter().find_map(noun),
            Filter::HasType(kind) => [
                (TypeSet::LAND, "land"),
                (TypeSet::CREATURE, "creature"),
                (TypeSet::ARTIFACT, "artifact"),
                (TypeSet::ENCHANTMENT, "enchantment"),
            ]
            .into_iter()
            .find_map(|(printed, word)| (printed == *kind).then_some(word)),
            _ => None,
        }
    }
    let CostPart::Sacrifice(filter) = part else {
        return true;
    };
    noun(filter).is_none_or(|word| head.contains(word))
}

/// Of the sentences an ability fits, does this one say what it pays and what
/// it does?
///
/// [`cost_fits`] reads symbols, and a card printing two abilities at one
/// mana cost is where they run out. The walk then took them in the file's
/// order, which is free to differ from the card's, and each read the other's
/// sentence: Masticore's regeneration said "deals 1 damage". The file's order
/// is not to be moved, because a stored game's input names an index into it.
fn says_what_it_does(ability: &AbilityDef, line: &str) -> bool {
    use baylee_cards_dsl::AbilityDef as A;
    let lower = line.to_lowercase();
    let effects_said = |effects: &[Effect]| effects.iter().all(|e| says_effect(e, &lower));
    match ability {
        A::Activated { cost, effects, .. } | A::ActivatedConditional { cost, effects, .. } => {
            let printed = without_reminder(line).to_lowercase();
            let (head, body) = printed.split_once(':').unwrap_or((printed.as_str(), ""));
            cost.parts
                .iter()
                .all(|part| part_named(part, head).unwrap_or(true) && sacrifice_named(part, head))
                && effects_said(effects)
                && !(mana_has_no_symbol(effects) && body.contains('{'))
        }
        A::Triggered { effects, .. } => effects_said(effects),
        // Its effects are sentences of their own, so its event has to do.
        A::ModalTriggered { trigger, .. } => {
            trigger_fits(trigger, &without_reminder(line).to_lowercase())
        }
        _ => true,
    }
}

/// Which sentence each ability came from.
///
/// One entry per ability in `abilities`, in step with it — `None` where an
/// ability has no sentence of its own, which is an honest answer and not a
/// failure. A static is many-to-one with the printing by design, and evoke
/// and station are *printed* as keyword lines rather than as
/// sentences, so the client renders those from the registry the way
/// `abilities.rs` already renders "Equip {0}".
///
/// A **mana ability is placed**, though it is not a stack entry: only
/// [`LineShape::Other`] short-circuits here, and [`LineShape::stackable`]
/// is the separate question of whether it counts. See [`LineShape::Mana`].
///
/// A sentence may be claimed **twice**, and that is not a defect: "enters
/// or attacks" is one printed sentence and two `Trigger`s, so both of Sun
/// Titan's triggers belong to the same line. An invariant forbidding it
/// would report the DSL being *more precise* than the printing as a fault.
#[must_use]
pub fn map(abilities: &[AbilityDef], oracle: &str) -> Mapping {
    let lines: Vec<&str> = sentences(oracle).collect();
    let mut at = 0usize;
    let mut in_order = true;
    let mut ambiguous = 0usize;
    let mut found = Vec::with_capacity(abilities.len());
    for ability in abilities {
        // "When you do, choose one" is printed in the sentence of the ability
        // that makes it trigger, the one before it.
        if ability.is_reflexive() {
            found.push(found.last().copied().flatten());
            continue;
        }
        let want = ability_shape(ability);
        if want == LineShape::Other {
            found.push(None);
            continue;
        }
        let fits = |line: &str| {
            line_shape(line) == want && content_fits(ability, line)
                || grants::max_speed_fits(ability, line)
        };
        // Where several sentences fit, the one that says what the ability
        // does is the one. Only ever a tie-break: a line [`content_fits`]
        // takes is kept when none of them says so, so no ability loses its
        // sentence to a word this reader does not know.
        let said = |line: &str| fits(line) && says_what_it_does(ability, line);
        let tied = lines.iter().filter(|l| fits(l)).count() > 1;
        let decided = tied && lines.iter().any(|l| said(l));
        let fits = |line: &str| if decided { said(line) } else { fits(line) };
        // Two sentences this ability fits equally well means the content
        // check cannot tell them apart, and whichever the walk reaches
        // first is a coin toss the report would print as a hit. Counting
        // them is how the next discriminator gets found instead of guessed
        // at — `cost_fits` reads mana, `{T}` and `{Q}`, so two `{2}:`
        // abilities that neither tap are exactly this case.
        if lines.iter().filter(|l| fits(l)).count() > 1 {
            ambiguous += 1;
        }
        if let Some(offset) = lines[at..].iter().position(|l| fits(l)) {
            at += offset + 1;
            found.push(u8::try_from(at - 1).ok());
            continue;
        }
        // Looking backwards is what a table is allowed to do and a
        // bijection is not: the ability is still *somewhere*, and only the
        // order the code happens to list them in was different. A sentence
        // no ability holds comes first: Plaza of Heroes' last ability fits
        // the "any color" line its neighbour already has and the one after.
        let unclaimed = |at: &usize| !found.contains(&u8::try_from(*at).ok());
        let back = (0..lines.len())
            .filter(|at| fits(lines[*at]))
            .find(unclaimed)
            .or_else(|| lines.iter().position(|l| fits(l)));
        // Landing on the sentence just claimed is **not** disorder — it is
        // the shared sentence this module exists to allow. Sun Titan's
        // "enters or attacks" is one line and two triggers, and calling
        // that out of order left `in_order` unable to mean anything: three
        // of the pool's cards tripped it for being written correctly, so a
        // fourth that was genuinely scrambled would have looked the same.
        //
        // An ability with no sentence anywhere leaves `in_order` alone too.
        // It is not a walk that went backwards, it is a walk that found
        // nothing, and the `None` below is where that is already said — so
        // a caller must read the two together and not take `in_order` for
        // "every ability was placed".
        if let Some(j) = back
            && Some(j) != at.checked_sub(1)
        {
            in_order = false;
        }
        found.push(back.and_then(|j| u8::try_from(j).ok()));
    }
    Mapping {
        lines: found,
        in_order,
        ambiguous,
    }
}

/// What [`map`] found.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mapping {
    /// The sentence each ability came from, in step with the ability list.
    pub lines: Vec<Option<u8>>,
    /// Whether the walk found every ability its sentence without looking
    /// backwards at anything but the sentence it had just claimed. A table
    /// does not need this to be true — it records a mapping, not a march —
    /// so it is reported rather than required.
    pub in_order: bool,
    /// How many abilities fit more than one sentence equally well.
    ///
    /// A hit that could have gone either way is not a hit, and this is the
    /// only number here that says the *reader* needs work rather than the
    /// pool. It stays visible so the next discriminator is chosen against
    /// a count instead of a hunch.
    pub ambiguous: usize,
}

/// Which printed sentence each alternative cost came from.
///
/// The twin of [`map_modes`] for `CastModeKind::Alternative(i)`, and the
/// owner's own acceptance line for the cast chooser: a row reading
/// "Evoke—Exile a white card from your hand" is the card, and
/// "Alternative cost" is a category.
///
/// An alternative is printed in one of two ways. A card may write it out as
/// a sentence — "You may exile a blue card from your hand **rather than
/// pay** this spell's mana cost", "you may cast this spell **without paying
/// its mana cost**" — where the two templates are themselves the
/// discriminator: the second is the cost of nothing and the first is a cost
/// that was substituted. Or it prints it as a **keyword line**, `Evoke
/// {2}{U}` and `Evoke—Exile a white card from your hand.`, where the cost
/// stands alone behind one word.
///
/// Every part of the cost has to be found in the sentence ([`parts_fit`]),
/// and a sentence that fits two alternatives — or two sentences that fit
/// one — is refused rather than guessed at.
#[must_use]
pub fn map_alternatives(alts: &[AlternativeCost], oracle: &str) -> Vec<Option<u8>> {
    let lines: Vec<&str> = sentences(oracle).collect();
    let mut found: Vec<Option<u8>> = alts
        .iter()
        .map(|alt| {
            let hits: Vec<usize> = lines
                .iter()
                .enumerate()
                .filter(|(_, line)| alternative_fits(alt, line))
                .map(|(at, _)| at)
                .collect();
            match hits[..] {
                [only] => u8::try_from(only).ok(),
                _ => None,
            }
        })
        .collect();
    // One sentence cannot be two alternative costs. Where it looks like
    // both, neither is known — the same refusal the single-hit rule above
    // makes, seen from the sentence's side. The pair is read out of a
    // snapshot rather than out of the list being struck through: clearing
    // the first in place would leave the second one alone and hand it the
    // sentence both of them fit.
    let taken = found.clone();
    for (at, line) in found.iter_mut().enumerate() {
        if line.is_some() && taken.iter().filter(|other| *other == &taken[at]).count() > 1 {
            *line = None;
        }
    }
    found
}

/// Could this printed line be the alternative cost this card compiled?
fn alternative_fits(alt: &AlternativeCost, line: &str) -> bool {
    let text = without_reminder(line);
    let lower = text.to_lowercase();
    let free = lower.contains("without paying its mana cost");
    let instead = lower.contains("rather than pay");
    if free || instead {
        // The two templates are a fact about the cost and not only about
        // the words: "without paying its mana cost" is printed for a cost
        // of nothing, and "rather than pay" for one that was substituted.
        // A card printing both sentences is separated by exactly this.
        if free != (alt.cost.mana.is_empty() && alt.cost.parts.is_empty()) {
            return false;
        }
        return condition_fits(alt.condition, &lower)
            && cost_fits(&alt.cost, &text)
            && parts_fit(alt.cost.parts, &lower);
    }
    // The keyword form. `cost_fits` reads the mana; the words after an em
    // dash carry a cost that has no symbols, and both are held to the
    // single word in front — without which "When this creature enters,
    // exile up to one other target creature" is a line with no braces
    // fitting a cost with no mana, which is nothing compared against
    // nothing.
    let Some((kw, rest)) = keyword_cost(&text) else {
        return false;
    };
    match alt.condition {
        AltCondition::Always => {}
        AltCondition::If(baylee_cards_dsl::Condition::OpponentLostLifeThisTurn)
            if kw.eq_ignore_ascii_case("spectacle") => {}
        AltCondition::If(baylee_cards_dsl::Condition::Surge)
            if kw.eq_ignore_ascii_case("surge") => {}
        AltCondition::If(baylee_cards_dsl::Condition::Prowl)
            if kw.eq_ignore_ascii_case("prowl") => {}
        AltCondition::If(
            baylee_cards_dsl::Condition::DealtCombatDamageToPlayerByAssassinOrCommanderThisTurn,
        ) if kw.eq_ignore_ascii_case("freerunning") => {}
        AltCondition::NotYourTurn | AltCondition::CommanderControlled | AltCondition::If(_) => {
            return false;
        }
    }
    // Web-slinging's second part is the keyword's own (CR 702.188a): the line
    // prints the mana, and only the reminder names the creature returned.
    let said: &[CostPart] = match alt.cost.parts {
        [CostPart::ReturnToHand(_)] if kw.eq_ignore_ascii_case("web-slinging") => &[],
        parts => parts,
    };
    cost_fits(&alt.cost, &text) && parts_fit(said, &rest.to_lowercase())
}

/// A keyword line that prints a cost, split into the keyword and the cost.
///
/// `Evoke {2}{U}` and `Evoke—Exile a white card from your hand.` are the
/// two shapes, and both begin with a single word. That is the whole of what
/// keeps an ordinary sentence out, so it is a word and not merely a short
/// head: every English sentence on a card starts with a word and a space.
fn keyword_cost(line: &str) -> Option<(&str, &str)> {
    if let Some((head, rest)) = line.split_once('\u{2014}') {
        return one_word(head).then_some((head, rest.trim()));
    }
    let (head, rest) = line.split_once(' ')?;
    (one_word(head) && rest.starts_with('{')).then_some((head, rest))
}

/// Is this the whole of one printed word? "Web-slinging" is one.
fn one_word(head: &str) -> bool {
    head.split('-')
        .all(|word| !word.is_empty() && word.chars().all(char::is_alphabetic))
}

/// Does the sentence state the condition the alternative cost carries?
fn condition_fits(condition: AltCondition, lower: &str) -> bool {
    let clause = lower
        .split_once(" \u{2014} ")
        .map_or(lower, |(_, rest)| rest);
    // The condition is read in the permission's own sentence only: a later
    // sentence of the same line ("If the {1}{B} cost was paid, …") is a
    // different rule and says nothing about when the cost may be paid.
    let permission = clause
        .split(". ")
        .find(|sentence| {
            sentence.contains("rather than pay")
                || sentence.contains("without paying its mana cost")
        })
        .unwrap_or(clause);
    let has_if = permission.starts_with("if ") || permission.contains(" if ");
    match condition {
        // An unconditional alternative states no condition, and a conditional
        // one states an `if` clause — at the opening (possibly after an
        // ability word) or trailing the permission — which separates
        // Force of Will's "You may…" from Force of Negation's
        // "If it's not your turn, you may…" and Snuff Out's
        // "If you control a Swamp, you may…".
        AltCondition::Always => !has_if,
        AltCondition::NotYourTurn => lower.contains("not your turn"),
        AltCondition::CommanderControlled => lower.contains("control a commander"),
        AltCondition::If(_) => has_if && lower.contains("you may"),
    }
}

/// Is every non-mana part of a cost named in the printed words?
///
/// The honesty rule, in one function. A part this cannot read refuses the
/// whole sentence rather than letting the others carry it: a row labelled
/// with a cost that leaves out half of what it charges is worse than one
/// labelled "Alternative cost", because the player reads it as the card.
fn parts_fit(parts: &[CostPart], lower: &str) -> bool {
    parts
        .iter()
        .all(|part| part_named(part, lower).unwrap_or(false))
}

/// Whether the printed words name this part of a cost, or `None` for a part
/// this cannot read.
fn part_named(part: &CostPart, lower: &str) -> Option<bool> {
    Some(match part {
        // Printed in symbols, and read by `cost_fits` there; the prose says
        // nothing about either.
        CostPart::TapSelf | CostPart::UntapSelf => true,
        CostPart::ExertSelf => lower.contains("exert"),
        CostPart::RevealChosenPlayer => lower.contains("reveal"),
        CostPart::Teamwork(total) => lower.contains(&format!("teamwork {total}")),
        CostPart::PayLife(n) => lower.contains(&format!("pay {n} life")),
        CostPart::TapN { count, .. } => {
            let word = match *count {
                0 => Some("zero"),
                1 => Some("one"),
                2 => Some("two"),
                3 => Some("three"),
                4 => Some("four"),
                5 => Some("five"),
                6 => Some("six"),
                7 => Some("seven"),
                8 => Some("eight"),
                9 => Some("nine"),
                10 => Some("ten"),
                _ => None,
            };
            lower.contains(&format!("tap {count}"))
                || word.is_some_and(|word| lower.contains(&format!("tap {word}")))
                || (*count == 1 && (lower.contains("tap a ") || lower.contains("tap an ")))
        }
        CostPart::ExileFromHand(_) => lower.contains("exile") && lower.contains("from your hand"),
        CostPart::Discard(_) | CostPart::DiscardX(_) => lower.contains("discard"),
        CostPart::Sacrifice(_) | CostPart::SacrificeX(_) | CostPart::SacrificeSelf => {
            lower.contains("sacrifice")
        }
        CostPart::ExileSelf => lower.contains("exile") || lower.contains("craft"),
        CostPart::CraftMaterials { .. } => lower.contains("craft") || lower.contains("exile"),
        CostPart::DealDamageToYou(n) => lower.contains(&format!("deals {n} damage to you")),
        CostPart::Forage => lower.contains("forage"),
        // As loose as the two above it, and for the same reason: the word is
        // what the card prints, and a sentence whose *effect* also returns
        // something ("Return a Forest you control …: Untap target creature"
        // does not, but Flooded Shoreline's does) is still a sentence that
        // names this cost.
        CostPart::ReturnToHand(_) => lower.contains("return"),
        CostPart::ExileFromGraveyard(_) | CostPart::ExileFromGraveyardX(_) => {
            lower.contains("exile") && lower.contains("from your graveyard")
        }
        CostPart::PutSelfOnLibraryBottom => lower.contains("on the bottom of"),
        CostPart::MoveCard(moved) => match moved.to {
            CostTo::LibraryTop => lower.contains("on top of"),
            CostTo::LibraryBottom => lower.contains("on the bottom of"),
            CostTo::Graveyard => lower.contains("graveyard"),
            CostTo::Exile => lower.contains("exile"),
        },
        CostPart::Do(deed) => match deed {
            CostDeed::Mill(_) => lower.contains("mill"),
            CostDeed::UnattachSelf | CostDeed::UnattachGrantor => lower.contains("unattach"),
            CostDeed::OthersGainLife(_) => lower.contains("gain"),
            CostDeed::PayLife(_) => lower.contains("life"),
        },
        CostPart::UntapOther(_) => lower.contains("untap"),
        CostPart::Waterbend(n) => lower.contains(&format!("waterbend {{{n}}}")),
        CostPart::WaterbendX => lower.contains("waterbend {x}"),
        CostPart::Either(a, b) => {
            (a.parts.is_empty() || a.parts.iter().any(|p| part_named(p, lower).unwrap_or(true)))
                || (b.parts.is_empty()
                    || b.parts.iter().any(|p| part_named(p, lower).unwrap_or(true)))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
