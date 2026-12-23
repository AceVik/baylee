//! The one walk over a script: which units there are, in which order they are
//! read, and what is checked once they all are.
//!
//! [`super::transcode`] stops at the first unit that does not read. A report
//! that asks *why* walks the same units through its own [`Walk`], so it
//! cannot drift from the reader it reports on.

use super::{
    CardBody, CardScript, SubtypeCatalogs, TokenLookup, Tx, finalize_two_face_bodies,
    is_optional_cost_static, is_vanilla_face, meld, song52,
};

/// The reason given for a script that reads in full and says nothing.
const EMPTY_CARD: &str = "a script that reads as an empty card";

/// One thing the walk reads or refuses on its own.
#[derive(Clone, Copy)]
pub(super) enum Unit<'a> {
    /// A line whose prefix the parser does not model.
    Unknown(&'a str),
    /// A `K:` line.
    Keyword(&'a str),
    /// The ability a `K:Chapter` line gives the chapters naming this `SVar`.
    Chapter(&'a str, &'a [u8]),
    /// An `A:`, `T:`, `S:` or `R:` line.
    Rule(char, &'a str),
    /// A check on the whole face.
    Face(&'static str),
    /// What the lines of a face have to agree on.
    Closing,
}

/// What happens at each unit.
pub(super) trait Walk {
    /// Reads one unit. `None` ends the walk.
    fn step(
        &mut self,
        tx: &mut Tx<'_>,
        unit: Unit<'_>,
        read: impl FnOnce(&mut Tx<'_>) -> Option<()>,
    ) -> Option<()>;

    /// The card is refused as a whole, before or after its faces are read.
    /// `None` ends the walk.
    fn refuse(&mut self, why: String) -> Option<()>;

    /// Whether every unit so far was read. Without that a card that says
    /// nothing is no reason to refuse it.
    fn whole(&self) -> bool {
        true
    }
}

/// The reader's own walk: read, and stop at the first refusal.
pub(super) struct Straight;

impl Walk for Straight {
    fn step(
        &mut self,
        tx: &mut Tx<'_>,
        _: Unit<'_>,
        read: impl FnOnce(&mut Tx<'_>) -> Option<()>,
    ) -> Option<()> {
        read(tx)
    }

    fn refuse(&mut self, _: String) -> Option<()> {
        None
    }
}

/// The reader's walk, keeping the reason it stopped for.
#[derive(Default)]
pub(super) struct FirstReason(pub(super) Option<String>);

impl Walk for FirstReason {
    fn step(
        &mut self,
        tx: &mut Tx<'_>,
        _: Unit<'_>,
        read: impl FnOnce(&mut Tx<'_>) -> Option<()>,
    ) -> Option<()> {
        let read = read(tx);
        if read.is_none() {
            self.0 = tx.unclaimed.take();
        }
        read
    }

    fn refuse(&mut self, why: String) -> Option<()> {
        self.0 = Some(why);
        None
    }
}

/// The faces a script is read as.
pub(super) enum Faces<'a> {
    One,
    Meld {
        partner: &'a str,
        back: Option<&'a CardScript>,
    },
    Two {
        mode: &'a str,
        back: &'a CardScript,
        room: bool,
    },
}

/// How the faces belong together, or why this reader cannot join them.
pub(super) fn faces(script: &CardScript) -> Result<Faces<'_>, String> {
    if script.alternate_mode.is_none() && script.alternate.is_none() {
        return if script.is_room {
            Err("single-face Room card".to_string())
        } else {
            Ok(Faces::One)
        };
    }
    let Some(mode) = script.alternate_mode.as_deref() else {
        return Err("ALTERNATE face without AlternateMode".to_string());
    };
    let back = script.alternate.as_deref();
    let nested = back.is_some_and(|b| b.alternate_mode.is_some() || b.alternate.is_some());
    if mode == "Meld" {
        let partner = script.meld_pair.as_deref().unwrap_or_default().trim();
        if partner.is_empty() {
            return Err("`AlternateMode:Meld` without `MeldPair:`".to_string());
        }
        if nested {
            return Err("more than two faces".to_string());
        }
        return Ok(Faces::Meld { partner, back });
    }
    if !matches!(
        mode,
        "Split" | "Adventure" | "Omen" | "Flip" | "Modal" | "DoubleFaced" | "Prepare" | "Vengeance"
    ) {
        return Err(format!("unsupported alternate mode `{mode}`"));
    }
    let Some(back) = back else {
        return Err("alternate mode without an ALTERNATE face".to_string());
    };
    if mode == "Omen" && !back.type_line.split_whitespace().any(|w| w == "Omen") {
        return Err("Omen alternate face without Omen subtype".to_string());
    }
    if mode == "Vengeance"
        && (!back.type_line.split_whitespace().any(|w| w == "Vengeance")
            || !super::is_pure_spell_face(&back.type_line.replace("Vengeance", "")))
    {
        return Err("Vengeance alternate face that is no Vengeance spell".to_string());
    }
    let room = script.is_room || back.is_room;
    if room && (mode != "Split" || !script.is_room || !back.is_room) {
        return Err("Room card without two Room split halves".to_string());
    }
    if nested {
        return Err("more than two faces".to_string());
    }
    if back.copy_face_from.is_some() {
        return Err("unresolved `CopyFaceFrom` face".to_string());
    }
    Ok(Faces::Two { mode, back, room })
}

/// What a face is read with beside its own lines.
#[derive(Default)]
pub(super) struct FaceContext {
    /// The statics the face before it already declared.
    pub(super) statics: String,
    /// Whether the face may say nothing, because the other one does.
    pub(super) allow_vanilla: bool,
    pub(super) room_door: Option<u8>,
    pub(super) melded_face: Option<(String, String)>,
}

/// The reason for a line whose prefix the parser does not model.
pub(super) fn unknown_line_reason(line: &str) -> String {
    let head = line.split(':').next().unwrap_or(line);
    format!("unmodelled line kind `{head}:`")
}

/// Reads one face, unit by unit.
pub(super) fn walk_face<W: Walk>(
    script: &CardScript,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
    context: FaceContext,
    walk: &mut W,
) -> Option<CardBody> {
    let mut tx = Tx::new(script, cats, tokens);
    let tx = &mut tx;
    tx.room_door = context.room_door;
    tx.melded_face = context.melded_face;
    tx.body.statics = context.statics;
    for line in &script.unknown_lines {
        walk.step(tx, Unit::Unknown(line), |tx| {
            tx.deny(unknown_line_reason(line))
        })?;
    }
    walk.step(tx, Unit::Face("face header"), |tx| {
        // Costless Mayhem is supported only as a land-play permission.
        if script.keywords.iter().any(|word| word == "Mayhem") && !script.is_land {
            return tx.deny("costless Mayhem without a land type line".to_string());
        }
        if script.has_commander_text
            && !script.oracle.trim().is_empty()
            && !script
                .oracle
                .to_ascii_lowercase()
                .contains("can be your commander")
        {
            return tx.deny("commander `Text:` without matching `Oracle:` line".to_string());
        }
        Some(())
    })?;
    if song52::song_candidate(script) {
        walk.step(tx, Unit::Face("song"), |tx| tx.song_whole_card(script))?;
        return Some(std::mem::take(&mut tx.body));
    }
    let optional_cost =
        |(kind, spec): &&(char, String)| *kind == 'S' && is_optional_cost_static(spec);
    // Read `K:Kicker:` lines before other keywords so `dual_kicker_remap` is
    // already established when `K:ETBReplacement:` references `kicked 1`/`2`.
    let (kickers, keywords): (Vec<_>, Vec<_>) = script
        .keywords
        .iter()
        .partition(|line| line.starts_with("Kicker:"));
    for line in kickers {
        walk.step(tx, Unit::Keyword(line), |tx| tx.keyword(line))?;
    }
    // Read `S: Mode$ OptionalCost` before non-Kicker keywords and rules so
    // `self.body.optional_cost` (and any cost filter static) is established
    // before `K:etbCounter` / `A:` / `T:` lines check `Condition::OptionalCostPaid`
    // or Tarkir `Count$Presence_<Subtype>.1.0`.
    for (kind, spec) in script.rules.iter().filter(optional_cost) {
        walk.step(tx, Unit::Rule(*kind, spec), |tx| {
            tx.lower_optional_cost_static(spec, script.is_land)
        })?;
    }
    for line in keywords {
        let Some(rest) = line.strip_prefix("Chapter:") else {
            walk.step(tx, Unit::Keyword(line), |tx| tx.keyword(line))?;
            continue;
        };
        let mut groups = Vec::new();
        walk.step(tx, Unit::Keyword(line), |tx| {
            groups = tx.chapter_groups(rest)?;
            Some(())
        })?;
        let mut abilities = Vec::with_capacity(groups.len());
        let line = tx.swap_line_context((false, false, true));
        for (name, chapters) in &groups {
            walk.step(tx, Unit::Chapter(name, chapters), |tx| {
                abilities.push(tx.chapter_group(name, chapters)?);
                Some(())
            })?;
        }
        tx.swap_line_context(line);
        tx.body.abilities.extend(abilities);
    }
    tx.lane_mixed2_find_switch(&script.rules);
    tx.lane_mixed2_find_elsewhere(&script.rules);
    if !tx.wave29_effects_try_idle_last_turn_rules(&script.rules) {
        for (idx, rule) in script.rules.iter().enumerate() {
            if !optional_cost(&rule) {
                let (kind, spec) = rule;
                walk.step(tx, Unit::Rule(*kind, spec), |tx| {
                    tx.rule_with_index(idx, *kind, spec)
                })?;
            }
        }
    }
    let whole = walk.whole();
    walk.step(tx, Unit::Closing, |tx| {
        tx.lane_link_donors(&script.rules)?;
        close_face(tx)?;
        tx.ask_before_searching(&script.oracle);
        tx.gains_without_an_end(&script.oracle);
        tx.sacrifices_as_printed(&script.oracle);
        let says_something =
            tx.body.has_own_rules() || context.allow_vanilla && is_vanilla_face(script);
        if whole && !says_something {
            return tx.deny(EMPTY_CARD.to_string());
        }
        if whole && !tx.zones_random_targets_kept(&script.rules) {
            return tx.deny("a target chosen at random that a player would choose".to_string());
        }
        Some(())
    })?;
    Some(std::mem::take(&mut tx.body))
}

/// What the lines of a face have to agree on.
fn close_face(tx: &mut Tx<'_>) -> Option<()> {
    tx.paired_may_play_all_consumed()?;
    tx.paired_gy_etb_all_consumed()?;
    tx.wave30_apply_extra_spell_conditions()?;
    tx.lane_ascend_first()?;
    tx.lane_paradigm_last()?;
    let abilities = &tx.body.abilities;
    if abilities
        .iter()
        .any(|a| a.contains("AltCastZones::LinkedExile"))
        && abilities.iter().any(|a| {
            a.contains("Effect::ExileTop {")
                || (a.contains("Effect::ExileGraveyard {") && !a.contains("Effect::LinkRemembered"))
                || a.contains("Effect::exile(")
        })
    {
        return tx.deny("linked-exile `MayPlay` beside an unlinked exile producer".to_string());
    }
    tx.block_halves_paired()?;
    tx.commander_tax_pair_complete()?;
    tx.align_dual_kicker_order();
    tx.values_apply_cleave()?;
    tx.apply_overload()
}

/// Reads a whole card: its faces, and what joins them.
pub(super) fn walk_card<W: Walk>(
    script: &CardScript,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
    walk: &mut W,
) -> Option<CardBody> {
    let plan = match faces(script) {
        Ok(plan) => plan,
        Err(why) => {
            walk.refuse(why);
            return None;
        }
    };
    let mut front = match plan {
        Faces::One => walk_face(script, cats, tokens, FaceContext::default(), walk)?,
        Faces::Meld { partner, back } => {
            let mut context = FaceContext::default();
            if let Some(back) = back {
                let vanilla = FaceContext {
                    allow_vanilla: true,
                    ..FaceContext::default()
                };
                let body = walk_face(back, cats, tokens, vanilla, walk)?;
                context.melded_face = Some((
                    back.script_name.trim().to_string(),
                    meld::MELDED_STATIC.to_string(),
                ));
                match meld::build_melded_token_static(back, cats, body) {
                    Some(statics) => context.statics = statics,
                    None => walk.refuse("a melded face this reader cannot write".to_string())?,
                }
            }
            let mut front = walk_face(script, cats, tokens, context, walk)?;
            front.meld_partner = Some(partner.to_string());
            front
        }
        Faces::Two { mode, back, room } => {
            let context = |statics, door| FaceContext {
                statics,
                allow_vanilla: true,
                room_door: room.then_some(door),
                melded_face: None,
            };
            let mut front = walk_face(script, cats, tokens, context(String::new(), 0), walk)?;
            let statics = std::mem::take(&mut front.statics);
            let mut back_body = walk_face(back, cats, tokens, context(statics, 1), walk)?;
            front.statics = std::mem::take(&mut back_body.statics);
            let refusal = finalize_two_face_bodies(mode, script, back, &front, &mut back_body)
                .or_else(|| {
                    let empty = !front.has_own_rules() && !back_body.has_own_rules();
                    (walk.whole() && empty).then(|| EMPTY_CARD.to_string())
                });
            if let Some(why) = refusal {
                walk.refuse(why)?;
            }
            front.back_is_adventure = mode == "Adventure";
            front.back_is_flip = mode == "Flip";
            front.back_is_omen = mode == "Omen";
            front.back_is_prepare = mode == "Prepare";
            front.back = Some(Box::new(back_body));
            front
        }
    };
    super::instead::join(&mut front);
    front.prune_unused_statics();
    front.notes.push("transcoded from the card's rules".into());
    Some(front)
}
