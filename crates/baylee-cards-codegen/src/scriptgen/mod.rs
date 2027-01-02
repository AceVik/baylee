//! card-script reference card script → `CardDef` abilities.
//!
//! A card script is a line-oriented rules encoding:
//!
//! ```text
//! Name:Lightning Bolt
//! ManaCost:R
//! Types:Instant
//! A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 3 | SpellDescription$ …
//! ```
//!
//! Names, costs, types and P/T are not read here — those come from Scryfall,
//! which is the identity this project already keys on. What this module reads
//! is the rules half: `K:` keywords, `A:`/`T:`/`S:`/`R:` abilities, and the
//! `SVar:` sub-abilities they chain into.
//!
//! # Refusal is the feature
//!
//! [`transcode`] returns `Some` only when **every line, every effect in every
//! `SubAbility$` chain, and every parameter key** was consumed. An unknown
//! API, an unknown parameter, a computed `SVar` — any one of them and the
//! card is refused and stays a stub. That rule is what makes a generated
//! `Coverage::Generated` claim as much as a hand-written `Implemented`: an
//! ability quietly dropped because its `NoRegen$ True` was ignored would be
//! worse than no card at all, because the deckbuilder would offer it.
//!
//! That key is the worked example of why *consuming* a parameter is not the
//! same as reading one. It was consumed as vacuous for as long as this
//! engine had no regeneration — true then, and a card the reader would have
//! written wrongly the moment a shield existed. It is read now.
//!
//! The corpus is read as an automated lookup only; no file of it is copied into
//! this repository.

use crate::body::CardBody;
use crate::catalog::SubtypeCatalogs;
use crate::tokengen::TokenLookup;
use std::collections::BTreeMap;

mod activated;
mod alternative_cost;
mod animation;
mod archon_kismet;
mod as_printed;
mod atoms;
mod attachments;
mod attack_count;
mod captured_loop;
mod chains;
mod choices_players;
mod constants;
mod cost_modifiers;
mod counters;

mod copy;
mod copy_haste;
mod creature_type;
mod damage_pair;
mod delayed_sacrifice;
mod diagnose;
mod dig;
mod divided_damage;
mod earlier_step;
mod effects;
mod event_cards;
mod event_modes;
mod face_down_search;
mod filter_words;
mod final_portals;
mod first_draw_reveal;
mod goal_mem_slice_a;
mod gond_gate;
mod guardian52;
mod hand_and_draw;
mod horse_johan;
mod imprison;
mod instead;
mod keywords;
mod kicker;
mod lane_carried_count;
mod lane_effects;
mod lane_effects2;
mod lane_effects2_faced;
mod lane_effects2_hand;
mod lane_exiled_tops;
mod lane_faults;
mod lane_faults_damage;
mod lane_faults_deeds;
mod lane_faults_prices;
mod lane_faults_this_way;
mod lane_filter;
mod lane_filters;
mod lane_mixed2;
mod lane_newsets;
mod lane_reflexive;
mod lane_related;
mod lane_shield;
mod lane_static;
mod lane_static_decks;
mod lane_static_haunt;
mod lane_static_loses;
mod lane_static_rules;
mod lane_targets;
mod lane_triggers;
mod lane_triggers2;
mod lane_values;
mod lane_whole;
mod lane_zones;
mod lane_zones2;
mod lane_zones2_among;
mod lane_zones2_finds;
mod lane_zones2_kept;
mod lane_zones2_search;
mod lane_zones_by_name;
mod lane_zones_exiled_with;
mod lane_zones_later;
mod linked_steps;
mod mana;
mod meld;
mod names;
mod numeric_conditions;
mod offered_search;
mod paid_x;
mod planes;
mod player_count;
mod prevention;
mod printed;
pub(crate) mod printed_creature;
mod protection52;
mod put_into_graveyard;
mod regeneration;
mod reveal_top_rest_optional;
mod riftstone_portal;
mod saga_ward_convoke;
mod set_state;
mod several_players;
mod song52;
mod stack_targets;
mod statics;
mod support;
mod target_count;
mod targets;
mod teamwork;
mod trace;
mod transform48;
mod triggers;
mod unended_gains;
mod walk;
mod wall52;
mod wave16a;
mod wave16b;
mod wave16c;
mod wave17a;
mod wave17b;
mod wave17c;
mod wave18a;
mod wave18b;
mod wave18b_bookkeeping;
mod wave18c;
mod wave27a;
mod wave27b;
mod wave27c;
mod wave27d;
mod wave27e;
mod wave28_damage_draw;
mod wave28_dice_text;
mod wave28_effects;
mod wave28_filters_trig;
mod wave28_pump_copy;
mod wave28_zones;
mod wave28a;
mod wave28b;
mod wave28c;
mod wave28d;
mod wave29_becomes_target;
mod wave29_damage_counters;
mod wave29_effects;
mod wave29_modal_mana;
mod wave29_top;
mod wave29_zones;
mod wave29a;
mod wave29b;
mod wave29c;
mod wave29d;
mod wave30_mech;
mod wave30_top;
mod wave30_triggers_statics;
mod wave30a;
mod wave30b;
mod wave30c;
mod wave30d;
mod when_you_do;
mod zone_grants;
mod zones;

use atoms::{
    Bound, amount, color_atom, count_bound, hybrid_pair, keyword_atom, mana_color_const,
    named_atom, plain_number, pump_amount, stat_atom,
};
pub use atoms::{atoms, token_stems};
use constants::{
    card_type_const, color_const, color_word, cost_parts, counter_kind, keyword_const,
    keyword_enter_modifier, keyword_static, on_the_battlefield,
};
pub use constants::{keyword_const_of, keyword_enter_modifier_of, keyword_static_of};
pub use diagnose::{
    Blocker, Diagnosis, Evidence, Unjudged, diagnose, leaves_the_parameter_open, shared_wording,
};
use support::{CLUE_TOKEN_SCRIPT, asks_for_an_object, generic_mana, object_cost, printed_mana};
pub use support::{SUPPORTED_APIS, apis_used, is_supported_api, is_vanilla, refusal_reason};
use trace::Reader;

/// One parsed card script.
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent script-header rule markers
pub struct CardScript {
    /// Whether the type line explicitly names Land, for land-only permissions.
    pub is_land: bool,
    /// Whether the type line explicitly names Room (CR 709.5 split rooms use
    /// card-level concatenated door abilities and `UnlockDoor`).
    pub is_room: bool,
    /// Verbatim `Types:` header, used for card-type keyword guards (e.g.
    /// `Suspend` haste/timing restrictions and permanent-only keywords).
    pub type_line: String,
    /// Whether the `ManaCost:` line contains a variable `X`.
    pub has_x_mana_cost: bool,
    /// Verbatim `ManaCost:` header on this face, used for exact `EventManaValue` arithmetic.
    pub mana_cost: String,
    /// `Oracle:` line, when present, for cross-checking target player vs. opponent.
    pub oracle: String,
    /// `PT:` line (e.g. `*/4`, `2/1+*`), used by single-sided P/T CDAs.
    pub pt: Option<String>,
    /// `Colors:` line, used when constructing melded back-face `TokenDef`s.
    pub colors: Option<String>,
    /// `Loyalty:` line, used when constructing melded planeswalker `TokenDef`s.
    pub loyalty: Option<String>,
    /// `MeldPair:<partner>` header on meld cards (`CR 701.42`).
    pub meld_pair: Option<String>,
    /// `AlternateMode:<mode>` header on multi-face scripts (`Split`,
    /// `Adventure`, `Omen`, `Flip`, `Meld`, `Modal`, `DoubleFaced`, …).
    pub alternate_mode: Option<String>,
    /// Verbatim `Name:` header on this face, used when resolving `CopyFaceFrom:`.
    pub script_name: String,
    /// `CopyFaceFrom:<card>` on a Prepare alternate face referencing a standalone script.
    pub copy_face_from: Option<String>,
    /// Whether Forge declared `Text:CARDNAME can be your commander.` (checked
    /// against Scryfall's Oracle in `stubgen`).
    pub has_commander_text: bool,
    /// Second face parsed after an `ALTERNATE` separator line.
    pub alternate: Option<Box<Self>>,
    /// `K:` lines, verbatim.
    pub keywords: Vec<String>,
    /// Rules lines as `(kind, body)` — kind is `A`, `T`, `S` or `R`.
    pub rules: Vec<(char, String)>,
    /// `SVar:<name>:<body>` definitions.
    pub svars: BTreeMap<String, String>,
    /// A line whose prefix this module does not model at all.
    pub unknown_lines: Vec<String>,
}

/// Line prefixes whose content this project takes from Scryfall instead, or
/// that are the corpus's own deckbuilding/AI hints and carry no rules.
const IGNORED_PREFIXES: &[&str] = &[
    "Defense",
    "Colors",
    "DeckHas",
    "DeckHints",
    "DeckNeeds",
    "AI",
    "Draft",
    "HandLifeModifier",
];

/// Splits a card script into its rules-bearing lines.
#[must_use]
pub fn parse(text: &str) -> CardScript {
    let mut front_lines = Vec::new();
    let mut back_lines: Option<Vec<&str>> = None;
    for line in text.lines() {
        let line = line.trim_end();
        if line == "ALTERNATE" && back_lines.is_none() {
            back_lines = Some(Vec::new());
            continue;
        }
        if let Some(back) = &mut back_lines {
            back.push(line);
        } else {
            front_lines.push(line);
        }
    }
    let mut out = parse_face(&front_lines);
    if let Some(back) = back_lines {
        out.alternate = Some(Box::new(parse_face(&back)));
    }
    crate::tokengen::named::name_card_tokens(&mut out);
    if let Some(back) = &mut out.alternate {
        crate::tokengen::named::name_card_tokens(back);
    }
    out
}

/// `3 W W` as `{3}{W}{W}`, if it is a mana cost.
pub(crate) fn braced_mana_cost(raw: &str) -> Option<String> {
    Tx::format_mana_cost_braced(raw)
}

fn parse_face(lines: &[&str]) -> CardScript {
    let mut out = CardScript::default();
    let mut deferred_text_lines: Vec<(String, String)> = Vec::new();
    for &line in lines {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((prefix, rest)) = line.split_once(':') else {
            out.unknown_lines.push(line.to_string());
            continue;
        };
        match prefix {
            "Name" => out.script_name = rest.trim().to_string(),
            "CopyFaceFrom" => {
                if out.copy_face_from.is_none() {
                    out.copy_face_from = Some(rest.trim().to_string());
                } else {
                    out.unknown_lines.push(line.to_string());
                }
            }
            "Types" => {
                out.is_land = rest.split_whitespace().any(|word| word == "Land");
                out.is_room = rest.split_whitespace().any(|word| word == "Room");
                out.type_line = rest.to_string();
            }
            "ManaCost" => {
                out.has_x_mana_cost = rest.split_whitespace().any(|word| word == "X");
                out.mana_cost = rest.trim().to_string();
            }
            "PT" => out.pt = Some(rest.trim().to_string()),
            "Colors" => out.colors = Some(rest.trim().to_string()),
            "Oracle" => out.oracle = rest.to_string(),
            "MeldPair" => {
                if out.meld_pair.is_none() {
                    out.meld_pair = Some(rest.trim().to_string());
                } else {
                    out.unknown_lines.push(line.to_string());
                }
            }
            "AlternateMode" => match out.alternate_mode.as_deref() {
                None => out.alternate_mode = Some(rest.trim().to_string()),
                // A few scripts say it twice, and the same thing both times.
                Some(mode) if mode == rest.trim() => {}
                Some(_) => out.unknown_lines.push(line.to_string()),
            },
            "Variant" if rest.starts_with("UniversesWithin:FlavorName:") => {}
            "Loyalty" if rest.trim().parse::<u32>().is_ok() => {
                out.loyalty = Some(rest.trim().to_string());
            }
            "Text" if rest.trim() == "CARDNAME can be your commander." => {
                out.has_commander_text = true;
            }
            "Text" => deferred_text_lines.push((line.to_string(), rest.to_string())),
            "K" => out.keywords.push(rest.to_string()),
            // Read beside the keyword lines (`lane_static_decks`).
            "DeckRule" => out.keywords.push(line.to_string()),
            "A" | "T" | "S" | "R" => out.rules.push((
                prefix.chars().next().unwrap_or('A'),
                lane_effects::bars_apart(rest),
            )),
            "SVar" => {
                if let Some((name, body)) = rest.split_once(':') {
                    out.svars
                        .insert(name.to_string(), lane_effects::bars_apart(body));
                } else {
                    out.unknown_lines.push(line.to_string());
                }
            }
            _ if IGNORED_PREFIXES.contains(&prefix) => {}
            _ => out.unknown_lines.push(line.to_string()),
        }
    }
    for (raw_line, raw_rest) in deferred_text_lines {
        if !wave28_dice_text::text_line_is_verified(&out, &raw_rest) {
            out.unknown_lines.push(raw_line);
        }
    }
    as_printed::correct(&mut out);
    printed_creature::correct(&mut out);
    teamwork::in_known_words(&mut out);
    lane_filters::others_in_known_words(&mut out);
    attack_count::in_known_words(&mut out);
    lane_static_haunt::write_out(&mut out);
    out
}

/// Parameter keys that are pure prose or AI hints: they change no rule, so
/// consuming them silently is safe. Everything not on this list must be
/// claimed by a rule or the card is refused.
const PROSE_KEYS: &[&str] = &[
    "SpellDescription",
    "StackDescription",
    "Description",
    "TriggerDescription",
    "TgtPrompt",
    "AILogic",
    "AINoRecursiveCheck",
    "AICheckSVar",
    "AISVarCompare",
    "AIPreference",
    // Which mana the reference's own AI should rather spend — twelve
    // scripts, and every value it takes is a colour, `Treasure` or
    // `NotSameCard` (measured 2026-09-16). It changes no rule, which is
    // the only thing that puts a key on this list; it is here because
    // Basalt Monolith prints it beside `AILogic`, not to move a number.
    "AIManaPref",
    "AICurse",
    "AITgts",
    "PrecostDesc",
    "CostDesc",
    "References",
    "SpellDescriptionSVar",
    "UnlessAI",
    "AILifeThreshold",
    "AIXMax",
    "AITgtOwnCards",
    "AIActivateLast",
    "AIPhyrexianPayment",
    "AIMinTgts",
    "AIExpectAmount",
    "AIRespondsToOwnAbility",
    "AITgtsStrict",
    // Which permanent the reference's own AI sacrifices first (Braids,
    // Arisen Nightmare, beside `AILogic`; one script, 17.12.2026). The
    // player chooses; it changes no rule.
    "AIPermanentSacPreference",
];

/// An ordered `Key$ Value` list that records what has been read.
#[derive(Debug, Default, Clone)]
struct Params {
    entries: Vec<(String, String)>,
    opponents_only_lure: bool,
    /// What a diagnosis calls this line ([`trace::line`]); zero in a read.
    line: usize,
}

impl Params {
    /// Splits `"DealDamage | ValidTgts$ Any | NumDmg$ 3"` into the API name
    /// and its parameters.
    fn parse(spec: &str) -> Option<(String, Self)> {
        let mut parts = lane_filters::parameters(spec).into_iter();
        let head = parts.next()?.trim();
        // `AB$ DealDamage`, `DB$ …`, `SP$ …`, `ST$ …`, or a bare `Mode$ …`.
        // Every one of those has a `$`, and a head without one is none of
        // them: an `SVar` body is very often a bare number (`SVar:SacMe:1`,
        // `SVar:X:3`), which this read as an API called "1" with no
        // parameters and then removed a leading entry that was never
        // pushed. It panicked rather than refusing, and held only because
        // nothing walked *every* `SVar` — every caller asked about a body a
        // rules line had named. `token_stems` walks all of them.
        let api = head.split_once('$')?.1.trim().to_string();
        let mut entries = Vec::new();
        for part in parts {
            let (key, value) = part.split_once('$')?;
            entries.push((key.trim().to_string(), value.trim().to_string()));
        }
        let opponents_only_lure = entries.iter().any(|(k, v)| {
            k == "SpellDescription"
                && v.to_ascii_lowercase()
                    .contains("creatures your opponents control able to block")
        });
        Some((
            api,
            Self {
                entries,
                opponents_only_lure,
                line: trace::line(spec),
            },
        ))
    }

    fn take(&mut self, key: &str) -> Option<String> {
        let at = self.entries.iter().position(|(k, _)| k == key);
        let value = at.map(|i| self.entries.remove(i).1);
        trace::key(self.line, key, value.as_deref(), self.entries.len());
        value
    }

    /// Whether a parameter is present, without claiming it.
    fn has(&self, key: &str) -> bool {
        self.peek(key).is_some()
    }

    /// A parameter's value, without claiming it: for a rule that has to
    /// know one key before it can read another.
    fn peek(&self, key: &str) -> Option<&str> {
        let (_, value) = self.entries.iter().find(|(k, _)| k == key)?;
        trace::key(self.line, key, Some(value), self.entries.len());
        Some(value)
    }

    /// Claims a label that only restates the filter standing beside it.
    ///
    /// **Not a [`PROSE_KEYS`] entry, and the difference is the guard.** A key
    /// on that list is prose wherever it appears; this one is prose only
    /// while the parameter it describes is there to carry the meaning — so
    /// the same word would be refused on a line that wrote the label and no
    /// filter, where it would be the only thing said about what is being
    /// found.
    ///
    /// Measured before it was written, which is what the rule about that
    /// list asks for: `ChangeTypeDesc$` appears on 369 lines of the
    /// reference, every one of them a `ChangeZone`, and **not one** of them
    /// without a `ChangeType$` beside it. Its commonest value is `basic
    /// land` (257), which is `Land.Basic` spelled for a human.
    fn claim_label(&mut self, label: &str, filter: &str) {
        if self.has(filter) {
            self.take(label);
        }
    }

    fn drop_prose(&mut self) {
        self.entries
            .retain(|(k, _)| !PROSE_KEYS.contains(&k.as_str()));
    }

    /// The first parameter still unclaimed, for reporting.
    fn first_key(&self) -> Option<&str> {
        let key = self.entries.first().map(|(k, _)| k.as_str());
        trace::unclaimed(self.line, key, self.entries.len());
        key
    }

    /// True when every parameter has been claimed.
    fn exhausted(&self) -> bool {
        self.first_key().is_none()
    }
}

/// A chain of effects and its independently announced target instances.
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
struct Chain {
    effects: Vec<String>,
    target: Option<String>,
    target_is_x: bool,
    target_up_to_x: bool,
    target_times_kicked_plus: Option<u8>,
    target_up_to_times_kicked: bool,
    target_up_to: Option<u8>,
    target_exact: Option<u8>,
    target_range: Option<(u8, u8)>,
    target_unique: bool,
    target_distinct_mana_values: bool,
    target_constraint: Option<&'static str>,
    second_target: Option<String>,
    second_target_is_x: bool,
    second_target_up_to: Option<u8>,
    second_target_range: Option<(u8, u8)>,
    second_target_constraint: Option<&'static str>,
    third_target: Option<String>,
    third_target_up_to: Option<u8>,
    third_target_range: Option<(u8, u8)>,
    third_target_constraint: Option<&'static str>,
    could_add_mana: bool,
    moves_library: bool,
}

impl Chain {
    fn has_times_kicked_target(&self) -> bool {
        self.target_times_kicked_plus.is_some() || self.target_up_to_times_kicked
    }
}

/// "… unless <a player> pays <a price>" (CR 118.12a), read off one line.
struct Unless {
    /// Who is asked, as a `PlayerRel`.
    payer: &'static str,
    price: Price,
    /// `UnlessSwitched$ True`: the line's effect is what paying *buys*
    /// ("you may pay {1}. If you do, …"), not what refusing costs.
    switched: bool,
    /// `UnlessResolveSubs$ WhenNotPaid`: the line's `SubAbility$` chain is
    /// also gated behind the same refusal.
    resolve_subs: bool,
    /// Two-branch `UnlessResolveSubs$` (`WhenPaid` with `!switched` or
    /// `WhenNotPaid` with `switched`): subs run on the opposite outcome.
    opposite_subs: bool,
}

/// A price a player may pay as an ability resolves, in the shape the effect
/// that charges it carries.
enum Price {
    /// Generic mana, as an `Amount` expression: `PlayerMayPayOr`/`Then`.
    Generic(String),
    /// A printed cost with colour in it, spelled `{G}{G}`:
    /// `PlayerMayPayManaOr`/`Then`.
    Printed(String),
    /// One cost part the player pays by naming an object:
    /// `PlayerMayPayCostOr`.
    Part(String),
    /// Repeated colored mana cost (`UnlessColor$ G | UnlessCost$ Y`).
    RepeatedMana { each: String, times: String },
    /// Several like objects, life, or cards another player draws, paid
    /// together: `PlayerMayPayTogether` (lane "faults").
    Together(lane_faults::Together),
    /// The mana cost of the source itself: `PlayerMayPayItsManaCostOr` (lane
    /// "faults").
    ItsManaCost,
}

/// Which side of a block a `T:Mode$ AttackerBlockedByCreature` line puts
/// its source on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BlockRole {
    /// `ValidBlocker$ Card.Self`: "whenever this creature blocks …".
    Blocks,
    /// `ValidCard$ Card.Self`: "whenever this creature becomes blocked by …".
    Blocked,
}

/// One half of a "blocks or becomes blocked by" trigger, read and waiting
/// for its mirror ([`Tx::block_trigger`]).
struct BlockHalf {
    role: BlockRole,
    /// The valid-string of the other creature.
    other: String,
    /// Whether this half carried `Secondary$ True`.
    secondary: bool,
    /// Whether this half is the "one or more" form (`Blocks` + `AttackerBlocked`).
    one_or_more: bool,
    /// The ability this half wrote.
    ability: String,
}

#[allow(clippy::struct_excessive_bools)]
struct ScriptFlags {
    has_single_kicker: bool,
    has_hexproof_from_abilities_pair: bool,
    has_x_kicker: bool,
    has_flash: bool,
    has_delve: bool,
    cycles_for_x: bool,
    has_linked_named_card: bool,
    static_reads_exiled_with: bool,
    is_split_front: bool,
    is_double_faced_front: bool,
}

#[allow(clippy::struct_excessive_bools)]
struct Tx<'a> {
    rules: &'a [(char, String)],
    svars: &'a BTreeMap<String, String>,
    script_name: &'a str,
    oracle: &'a str,
    type_line: &'a str,
    has_mismatched_optional_trigger: bool,
    cats: &'a SubtypeCatalogs,
    /// The reference's token scripts, when a checkout is at hand. `None` is
    /// a run with no token corpus and not a gap in the DSL, which is why the
    /// refusal it produces says so in those words — a report that ranked a
    /// missing directory as the top blocker would send somebody to write a
    /// rule that already exists.
    tokens: Option<&'a TokenLookup>,
    /// Whether the rules line being read announces an `X` of its own.
    ///
    /// True for `A:` — a spell's X is chosen on the stack (CR 601.2b) and an
    /// activated ability's on activation, and the engine reads both back as
    /// `Amount::X`. False for `T:`, `S:` and `R:`, where nothing announced a
    /// number and `Amount::X` would silently evaluate to nought. Set per
    /// line rather than per script, because one card writes both.
    has_x: bool,
    /// Whether the rules line being read is a spell (`A:SP$`) rather than an
    /// activated ability or a trigger. A spell has no "itself" to act on
    /// once it resolves, so a clause that defaults to the source means
    /// nothing on one.
    on_a_spell: bool,
    /// The mode of the `T:` line being read (`Phase`, `ChangesZone`, …), and
    /// `None` on every other kind of line: what "that player" means is the
    /// trigger's to say.
    trigger_mode: Option<String>,
    /// Which side of a block the `T:` line being read puts its source on,
    /// and the half it read ([`Tx::block_trigger`]); `None` on every other
    /// line.
    block_line: Option<(BlockRole, String, bool)>,
    /// Whether `block_line` came from the one-or-more block trigger pair
    /// (`Blocks` + `AttackerBlocked`) rather than `AttackerBlockedByCreature`.
    block_line_one_or_more: bool,
    /// The first half of a "blocks or becomes blocked by" trigger, while its
    /// mirror has not been read. A script that ends with one here printed a
    /// sentence this reader does not say, and is refused.
    block_half: Option<BlockHalf>,
    /// Whether the chain being read is a delayed trigger's `Execute$`, where
    /// `Defined$ DelayTriggerRememberedLKI` is the object it remembers.
    in_delayed: bool,
    in_repeat_each_object: bool,

    /// True while reading a `TriggerZones$ Graveyard` trigger's `Execute$` chain.
    in_graveyard_trigger: bool,
    /// An earlier unconditional effect in this resolution chain chose a number.
    has_resolution_chosen_number: bool,
    /// This permanent or an earlier effect in this resolution chain chose a color.
    has_resolution_chosen_color: bool,
    /// An earlier effect in this resolution chain chose a card name.
    has_resolution_chosen_name: bool,
    /// Whether another ability than the one that names the card reads
    /// `NamedCard`: a static, a printed trigger, or a trigger another ability
    /// registers (Medomai's Prophecy). The source then keeps the name.
    has_linked_named_card: bool,
    /// Whether a static ability of this card speaks of the cards exiled with
    /// it, so the line that exiles them links them.
    static_reads_exiled_with: bool,
    /// Whether the activated ability being read sacrifices `CARDNAME` in its cost.
    cost_sacrifices_self: bool,
    /// Whether the activated ability being read sacrifices another object in its cost.
    cost_sacrifices_other: bool,
    /// Whether the spell/ability cost discards a single card (`Discard<1/...>`).
    cost_discards_single_for_cost: bool,
    /// Whether the activated ability cost exiles a single card from a graveyard
    /// (excluding graveyard-zone activations like `ExileFromGrave<1/CARDNAME>`).
    cost_exiles_single_from_grave_activated: bool,
    /// Whether the spell cast cost exiles a single card from a graveyard.
    cost_exiles_single_from_grave_spell: bool,
    /// Whether the chain reader is currently inside `RepeatEach` (`RepeatPlayers$`).
    in_repeat_player: bool,
    /// Whether the active damage trigger binds `event_object` to the damage source.
    damage_trigger_binds_source: bool,
    /// Whether the active damage trigger binds `event_object` to a single damage source.
    damage_trigger_binds_single_source: bool,
    /// Whether the active damage trigger binds `event_player` to the damaged player.
    damage_trigger_binds_player: bool,
    /// Whether the active damage trigger's `ValidSource$` is the attached permanent.
    damage_trigger_source_is_attached: bool,
    /// Whether the active trigger finds the sources of the damage it is about.
    damage_trigger_finds_sources: bool,
    /// Whether the active damage trigger is a combat-damage trigger.
    damage_trigger_is_combat: bool,
    /// Whether the active `BecomesTarget` trigger binds `EventObject` to the targeted permanent.
    becomes_target_binds_target: bool,
    /// Whether the active trigger/chapter body runs inside an optional `DiscardHand` payment.
    in_discard_hand_may: bool,
    /// Whether the active trigger/chapter body runs inside a `ChooseNumberEx` `X` payment.
    in_resolution_chosen_x: bool,
    /// Whether an earlier instruction in this chain emitted `Effect::LoseLife`.
    chain_prev_lose_life: bool,
    /// Whether the immediately preceding `RemoveCounter` line removed all counters
    /// with `RememberRemoved$ True` so `Count$RememberedSize` maps to
    /// `Amount::ThisWay(ThisWay::CountersRemovedFromTargets)`.
    chain_prev_removed_counters: bool,
    wave28_chain_has_object_target: bool,
    wave28_remembered_target_player: bool,
    /// Temporary `Amount::ThisWay(...)` binding while walking follow-up steps of a
    /// `RemoveCounter | RememberRemoved$/RememberAmount$` or `MoveCounter | RememberPut$/RememberAmount$` chain.
    chain_remembered_amount_expr: Option<&'static str>,
    /// Same remembered counter-removal binding for dynamic counter kinds (`CountersRemoved(k)`).
    wave29_remembered_amount_expr: Option<String>,
    /// What the line before an `ImmediateTrigger` did, for its "when you do".
    values_counted: Option<String>,
    /// Each player has revealed the top card of their library.
    values_revealed: bool,
    /// Whether the line currently being lowered has a single object target.
    single_object_target: bool,
    /// Whether the immediate `SubAbility$` of the current line unconditionally shuffles your library.
    next_sub_is_self_shuffle: bool,
    /// Whether the spell being read beholds or reveals a card in its `Cost$`.
    cost_beholds_or_reveals: bool,
    /// Whether the script's `ManaCost:` line contains a variable `X`.
    has_x_mana_cost: bool,
    /// Whether the script carries `K:Flash`, for timing-sensitive keyword guards.
    has_flash: bool,
    /// Whether the script declares exactly one single-cost `K:Kicker:` line
    /// (no dual kicker and no `K:Multikicker:`), so `times_kicked` is strictly
    /// 0 or 1.
    has_single_kicker: bool,
    /// Whether the script declares `K:Delve`: the one way a card is exiled
    /// "with" the permanent its spell becomes as it is cast (CR 607.2q).
    has_delve: bool,
    /// Maps 1-based script kicker slot (`1` -> `[0]`, `2` -> `[1]`) to the
    /// 0-based Oracle-ordered `FaceDef::additional_costs` index for dual
    /// kicker (`K:Kicker:<c1>:<c2>`, CR 702.33a–b). `None` on non-dual cards.
    dual_kicker_remap: Option<[u8; 2]>,
    /// Whether the triggered ability being read triggers on `Card.Self`.
    trigger_is_self: bool,
    /// Whether the `T:` line being read is "whenever this attacks", whose
    /// source is the attacker a defending player is asked of.
    trigger_about_self_attacking: bool,
    /// "That player" while the body of an `ImmediateTrigger` is read.
    lane_filter_reflexive_player: std::cell::Cell<Option<lane_filter::ReflexivePlayer>>,
    /// The variable that counts the players who said yes to the offer whose
    /// second half is being read ([`Self::lane_effects2_each_may`]).
    lane_effects2_yes: Option<String>,
    /// What the body of an `ImmediateTrigger` may ask while it is read.
    reflexive_kept: std::cell::Cell<lane_reflexive::Kept>,
    /// Whether the card is cycled for an X (`paid_x`).
    cycles_for_x: bool,
    /// Whether what was read compared something with an X paid on resolution.
    paid_x_compared: std::cell::Cell<bool>,
    /// Whether the body of a printed triggered ability is being read, which
    /// a reflexive ability with modes may stand after.
    reflexive_may_follow: bool,
    /// That ability, read and not yet written after the one that makes it.
    reflexive_ability: Option<String>,
    /// The name a damage instruction gives its excess damage, while what
    /// follows it is read.
    excess_damage_var: Option<String>,
    zones2: lane_zones2::State,
    /// Whether the triggered ability being read is a dies / battlefield-to-graveyard
    /// trigger (`Trigger::Dies(...)` / `Trigger::DiesThis`).
    trigger_changes_zone_to_graveyard: bool,
    trigger_changes_zone_to_graveyard_or_exile: bool,
    /// Whether the cost being read belongs to `S: Mode$ AlternativeCost`,
    /// where `cast_wizard` pays `ExileFromHand`, `TapN` and multi-return
    /// parts that an activated ability does not.
    in_alternative_cost: bool,
    /// Whether the script declares `K:Evoke:`, which claims `o.alt_cast` for
    /// `Trigger::EntersBattlefieldEvoked` and must not coexist with another
    /// `AlternativeCost`.
    has_evoke: bool,
    /// Whether the triggered ability being read is `Trigger::ETB` (exact
    /// `ValidCard$ Card.Self`), the only trigger whose stack object carries
    /// `times_kicked` for `Effect::IfKicked`.
    is_etb_self_trigger: bool,
    /// Whether the triggered ability being read is `Trigger::BlocksCreature`,
    /// whose `EventObject` is the blocked attacker (`TriggeredAttacker`).
    trigger_blocks_creature: bool,
    /// Set while reading "whenever you put one or more counters on ...": the
    /// event's player is the ability's controller.
    counters_put_by_you: bool,
    /// Set by `changes_zone_trigger` when `ValidCard$` is `Card.Self+kicked`,
    /// so `triggered()` still sets `trigger_is_self = true` even though the
    /// filter was hoisted into a static.
    trigger_self_etb_kicked: bool,
    /// Set by `changes_zone_trigger` when `ValidCard$` is
    /// `Card.Self+kicked <1|2>` on a dual-kicker permanent, carrying the
    /// remapped 0-based Oracle kicker index for `Condition::KickedWith`.
    trigger_self_etb_kicked_with: Option<u8>,
    /// The `SVar` an effect line repeats as its condition although the trigger
    /// already asks it (`lane_mixed2_outgrown_entry`).
    outgrown_check: Option<String>,
    /// The switch with which the card remembers that something happened "for the
    /// first time each turn", when a trigger of this reader asks that by itself
    /// (`lane_mixed2_find_switch`).
    first_time_switch: Option<String>,
    /// Whether a static ability of the face reaches creature spells and
    /// creature cards, so that the others have to say the battlefield
    /// (`lane_mixed2_on_the_battlefield`).
    has_static_elsewhere: bool,
    /// Set by `spell_cast_trigger` when a zoneless self-cast trigger carries an
    /// inline cast predicate (`+kicked`, `+wasCastFromYourHandByYou`,
    /// `+!wasCastFromExile`) alongside `Trigger::SpellCast(&Filter::This)`.
    trigger_self_spell_cond: Option<String>,
    /// What the line being read says of its "target player" beyond that
    /// (`Tx::rule`), and whether it has a "target player" said plainly.
    player_test: Option<String>,
    plain_player_target: bool,
    /// True while lowering a granted trigger inside `S:Mode$ Continuous | AddTrigger$`,
    /// whose battlefield zone is inherited from the granting static.
    in_granted_trigger: bool,
    /// Set for the trigger about to be read when it is one of the card's own
    /// `T:` lines; [`Tx::triggered`] takes it, so a granted, a delayed or an
    /// emblem's trigger read on the way never sees it.
    on_printed_trigger: bool,
    /// While splitting a line whose numeric parameter references a
    /// `Count$Kicked.<A>.<B>` `SVar` into `Effect::IfKicked { then, otherwise }`,
    /// holds `Some(true)` for the kicked arm and `Some(false)` for the
    /// unkicked arm; `None` everywhere else.
    kicked_branch: Option<bool>,
    /// Set when `kicked_branch` actually resolves a `Count$Kicked.<A>.<B>`
    /// parameter during line evaluation.
    kicked_branch_used: std::cell::Cell<bool>,
    /// The `PutCounter` line being read names the source while a later line of
    /// its chain declares the target (Sphinx-Bone Wand).
    counter_on_source: bool,
    /// Whether the chain being read follows `ChooseType | Type$ Creature`,
    /// enabling `ChosenType` filter atoms for resolution-chosen creature types.
    in_chosen_creature_type: bool,
    /// The card type `ChosenType` means in the lines being read, while a
    /// choice among card types is read once for each (lane "effects").
    chosen_card_type: Option<&'static str>,
    /// Whether the activated cost being read is activated from the graveyard
    /// (`ActivationZone$ Graveyard`), allowing `ExileFromGrave<1/CARDNAME>`.
    pub(super) in_graveyard_activation: bool,
    /// Whether the activated cost being read is activated from the hand
    /// (`ActivationZone$ Hand`), allowing self-discard and self-exile costs.
    pub(super) in_hand_activation: bool,
    /// Whether the activated cost being read is a `Forecast$ True` ability
    /// (`CR 702.57b`), allowing `Reveal<1/CARDNAME>` -> `RevealSelfFromHand`.
    pub(super) in_forecast_activation: bool,
    /// Whether this face is the front half of a `Split` card (`AlternateMode$ Split`).
    is_split_front: bool,
    /// When transcoding a Room split card (CR 709.5), the door index of this
    /// face (`Some(0)` left, `Some(1)` right); `None` on all non-Room cards.
    room_door: Option<u8>,
    /// Whether this face is the front face of a `DoubleFaced` transform card
    /// (`AlternateMode$ DoubleFaced`).
    is_double_faced_front: bool,
    /// `PT:` line on this face, for single-sided characteristic-defining P/T.
    pt: Option<&'a str>,
    /// Cached `(keywords_expr, grant_abilities_ref)` for repeated `K:Backup:<N>:<SVar>` lines.
    backup_grants: BTreeMap<String, (String, String)>,
    /// Next Class level bar expected in script order.
    class_next_level: u8,
    /// Stashed `K:Overload:<mana>` cost for post-rule modal rewriting in `apply_overload`.
    overload_cost: Option<String>,
    /// The cleave cost and the spell that is cast for it, until the whole
    /// card is read (`Tx::values_apply_cleave`).
    values_cleave: Option<(String, String)>,
    /// Whether the `Attached` trigger being read is about what this permanent
    /// has attached to it, so that the permanent's controller is "you".
    values_attached_to_this: bool,
    /// Active Wave 27c `Effect::CaptureAffected::then` scope, if any.
    capture_scope: Option<wave27c::CaptureScope>,
    /// Lane zones: how many time counters the exile just read puts on its
    /// card, for the step behind it that gives the card suspend.
    time_counters: Option<String>,
    /// The line before this one gives this permanent away, and this one
    /// happens if it did.
    given_away: Option<lane_effects::Given>,
    /// Player relation naming the chain's single targeted player while lowering
    /// a line (`Some("PlayerRel::Chosen")` on Slot 1, or
    /// `Some("PlayerRel::FirstTargetPlayerOrController")` inside Slot 2's
    /// `WithSecondTarget`, where `res.chosen_player` is overwritten).
    current_single_player_rel: Option<&'static str>,
    /// True while lowering a line whose chain targets exactly one opponent
    /// (`TargetSpec::AnyOpponent`, read back as `PlayerRel::Chosen`).
    current_opponent_target: bool,
    /// True while lowering a line/chain that targets an object (used to gate
    /// `Targeted.<Type>+Attached` and `Targeted.Other+<...>` battlefield filters).
    current_object_target: bool,
    /// True while lowering a line/chain targeting a single spell on the stack.
    pub(super) current_spell_target: bool,
    /// True while inside a chain opened by a leading `DB$ Cleanup | ClearRemembered$ True`
    /// (*Deathrender*).
    preceded_by_cleanup: bool,
    /// True while reading an ability whose `Cost$` contains `Sac<All/...>`.
    cost_sacrifices_all: bool,
    /// True while reading an ability whose `Cost$` contains `Sac<X/...>`.
    cost_sacrifices_x: bool,
    /// True while reading an ability whose `Cost$` returns `CARDNAME`/`NICKNAME` to hand.
    cost_returns_self: bool,
    /// True when the script declares `K:Kicker:X ...` without a mana-cost `X`.
    has_x_kicker: bool,
    /// True while lowering resolution effects inside `Tx::chain`.
    in_chain_resolution: bool,
    /// Verbatim `ManaCost:` line on this face.
    mana_cost: &'a str,
    /// True while reading a chain after `Counter | RememberCountered$ True | RememberCounteredSA$ True`.
    countered_this_way: bool,
    /// True while reading a chain after `Counter | RememberCounteredCMC$ True`.
    remembered_cmc: bool,
    /// True while reading a chain after `Counter | RememberTargets$ True` with
    /// one spell target: what it remembers is that target, so a delayed
    /// trigger's `RememberObjects$ RememberedController` is the target's
    /// controller (`TriggerRemember::TargetController`, Arcane Denial).
    counter_remembered_target: bool,
    /// True while reading the `Execute$` of a delayed trigger that remembers a
    /// player (`TriggerRemember::TargetController`): its
    /// `Defined$ DelayTriggerRemembered` is that player, `PlayerRel::EventPlayer`.
    delayed_remembers_player: bool,
    /// True while reading the `Execute$` of a reflexive trigger, inside a
    /// phase trigger, that remembers `TriggeredPlayer`: the player whose
    /// step began, so its `ControlledBy DelayTriggerRemembered` is the
    /// active player (Kitt Kanto, Mayhem Diva; upstream's spelling since
    /// November 2026 of `ActivePlayerCtrl`).
    reflexive_remembers_active_player: bool,
    /// The `ConditionPresent$` of the reflexive trigger being read, where it
    /// fires once for all that was done this way: "up to that many".
    reflexive_counts_this_way: Option<String>,
    /// The name of a number the delayed trigger being read brings with it
    /// (`lane_carried_count.rs`).
    carried_count: Option<String>,
    /// Set when such a body read `ControlledBy DelayTriggerRemembered` as the
    /// active player, so the remembered player may be dropped.
    reflexive_active_player_read: std::cell::Cell<bool>,
    /// Active vote option index while lowering a `StoreVoteNum$ True` option chain.
    vote_option_idx: Option<u8>,
    /// True while lowering `Effect | ImprintCards$ Targeted` delayed body or its trailing `Cleanup`.
    wave30a_allow_clear_imprinted: bool,
    /// True while inspecting optional trigger prices for `Trigger::Dies(&Filter::This)`.
    is_dies_self_trigger: bool,
    /// The same for a card's own way to the graveyard from anywhere or from a
    /// library (`Trigger::PutIntoGraveyard` of `Filter::This`).
    is_own_burial_trigger: bool,
    /// True while reading the body of a trigger whose controller may decline
    /// all of it.
    trigger_is_may: bool,
    /// Set in a trigger's body once `Effect::ExileEventCardFromGraveyard` was
    /// read: the event's object is the card in exile from there on, not the
    /// creature that died. With `true` the script calls it `Remembered`.
    exiled_the_event_card: Option<bool>,
    /// True while parsing an activated ability's `Cost$` whose `{X}` is
    /// defined by `SVar:X:Imprinted$CardManaCost` on `ChooseZone::LinkedExile`.
    pub(super) allow_defined_cost_x: bool,
    /// True while lowering sub-abilities inside `ChoosePlayerEx::then` (`ChosenPlayer` scope).
    in_chosen_player: bool,
    /// True while lowering follow-up arms after `SecretChooseNumbers` (`RememberHighest$ True`).
    in_secret_remembered_player: bool,
    /// True while lowering `SecretNumberGuess` arms (`RememberedPlayer` -> `PlayerRel::Chosen`).
    in_secret_guesser_ctx: bool,
    /// Active Join forces accumulator `SVar` name while lowering post-`RepeatEach` steps.
    join_forces_acc_var: Option<String>,
    /// Active `(min, max)` bounds while lowering `ChooseNumberAtRandom::then` (`Count$Random.<lo>.<hi>`).
    random_number_range: Option<(String, String)>,
    dice_even_odd: bool,
    dice_max_rolls: bool,
    dice_different: bool,
    /// Named `SetChosenMode$ True` ETB choices in prompt order (`0..n`).
    etb_chosen_modes: Vec<String>,
    /// Escalate's mana cost, for the modes read after it (`lane_static`).
    lane_escalate: Option<String>,
    /// Whether this spell ascends as it resolves (`lane_ascend_first`).
    lane_ascend: bool,
    /// Whether this spell has paradigm (`lane_paradigm_last`).
    lane_paradigm: bool,
    /// Named `NotedFor<Name>` tags for `ETBReplacement:Other` `EachPlayerChooseMode` (`0..n`).
    etb_player_chosen_modes: Vec<String>,
    /// True when the face declares the exact pair `K:Hexproof:Activated:...` and
    /// `K:Hexproof:Triggered:...` (*Volatile Stormdrake*, `CR 702.11d`).
    has_hexproof_from_abilities_pair: bool,
    /// Paired `ReduceCost` + `RaiseCost` for *Liesa, Shroud of Dusk* commander tax life replacement.
    commander_tax_pair: cost_modifiers::CommanderTaxLifePair,
    /// Melded back-face `(name, static_ident)` while transcoding a primary `AlternateMode:Meld` front face.
    melded_face: Option<(String, String)>,
    /// Extra casting conditions collected from spell-face self `S: Mode$ CantBeCast`.
    extra_spell_conditions: Vec<String>,
    body: CardBody,
    /// The first `Api.Key` no rule claimed, if that is why this
    /// script was refused. Recorded rather than derived, because a
    /// second list of each rule's keys would rot the first time a
    /// rule learned a new one.
    current_rule_idx: Option<usize>,
    paired_may_play: zone_grants::PairedMayPlayState,
    paired_gy_etb: wave29_modal_mana::PairedGyEtbState,
    unclaimed: std::cell::RefCell<Option<String>>,
}

impl<'a> Tx<'a> {
    /// Whether `ChosenType` in a filter refers to a creature type chosen either
    /// as this permanent entered (`EnterModifier::ChooseSubtype`) or earlier in
    /// the resolving effect chain (`Effect::ChooseCreatureType`).
    pub(super) fn has_chosen_creature_type(&self) -> bool {
        self.in_chosen_creature_type
            || self.body.enter_modifiers.iter().any(|m| {
                matches!(
                    m.as_str(),
                    "EnterModifier::ChooseSubtype"
                        | "EnterModifier::OpponentChoosesCreatureType"
                        | "EnterModifier::NoteMostPrevalentCreatureTypeInOpponentLibrary"
                )
            })
    }

    pub(super) fn has_chosen_basic_land_type(&self) -> bool {
        self.body.enter_modifiers.iter().any(|m| {
            matches!(
                m.as_str(),
                "EnterModifier::ChooseBasicLandType" | "EnterModifier::ChooseTwoBasicLandTypes"
            )
        })
    }

    fn scan_script_flags(script: &CardScript) -> ScriptFlags {
        let (mut single_kickers, mut multi_or_dual, mut hex_act, mut hex_trig) =
            (0usize, false, 0usize, 0usize);
        for kw in &script.keywords {
            if kw.starts_with("Hexproof:Activated") {
                hex_act += 1;
            } else if kw.starts_with("Hexproof:Triggered") {
                hex_trig += 1;
            }
            if let Some(rest) = kw.strip_prefix("Kicker:") {
                if rest.contains(':') {
                    multi_or_dual = true;
                } else {
                    single_kickers += 1;
                }
            } else if kw.starts_with("Multikicker:") {
                multi_or_dual = true;
            }
        }
        ScriptFlags {
            has_single_kicker: !multi_or_dual && single_kickers == 1,
            has_hexproof_from_abilities_pair: hex_act == 1 && hex_trig == 1,
            has_x_kicker: Self::wave29b_script_has_x_kicker(script),
            has_flash: script.keywords.iter().any(|k| k.trim() == "Flash"),
            has_delve: script.keywords.iter().any(|kw| kw == "Delve"),
            cycles_for_x: script.keywords.iter().any(|kw| paid_x::cycles_for_x(kw)),
            has_linked_named_card: script
                .rules
                .iter()
                .any(|(k, s)| matches!(k, 'S' | 'T') && s.contains("NamedCard"))
                || names::a_later_trigger_reads_the_name(script),
            static_reads_exiled_with: script.rules.iter().any(|(k, s)| {
                *k == 'S' && s.contains("ExiledWithSource") && s.contains("MayPlay$")
            }),
            is_split_front: script.alternate_mode.as_deref() == Some("Split"),
            is_double_faced_front: script.alternate_mode.as_deref() == Some("DoubleFaced"),
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn new(
        script: &'a CardScript,
        cats: &'a SubtypeCatalogs,
        tokens: Option<&'a TokenLookup>,
    ) -> Self {
        let f = Self::scan_script_flags(script);
        Self {
            rules: &script.rules,
            svars: &script.svars,
            script_name: &script.script_name,
            oracle: &script.oracle,
            type_line: &script.type_line,
            has_mismatched_optional_trigger: Self::has_mismatched_optional_trigger(&script.rules),
            cats,
            tokens,
            has_x: false,
            on_a_spell: false,
            trigger_mode: None,
            block_line: None,
            block_line_one_or_more: false,
            block_half: None,
            in_delayed: false,
            in_repeat_each_object: false,

            in_graveyard_trigger: false,
            has_resolution_chosen_number: false,
            has_resolution_chosen_color: false,
            has_resolution_chosen_name: false,
            has_linked_named_card: f.has_linked_named_card,
            static_reads_exiled_with: f.static_reads_exiled_with,
            cost_sacrifices_self: false,
            cost_sacrifices_other: false,
            cost_discards_single_for_cost: false,
            cost_exiles_single_from_grave_activated: false,
            cost_exiles_single_from_grave_spell: false,
            in_repeat_player: false,
            damage_trigger_binds_source: false,
            damage_trigger_binds_single_source: false,
            damage_trigger_binds_player: false,
            damage_trigger_finds_sources: false,
            damage_trigger_source_is_attached: false,
            damage_trigger_is_combat: false,
            becomes_target_binds_target: false,
            in_discard_hand_may: false,
            in_resolution_chosen_x: false,
            chain_prev_lose_life: false,
            chain_prev_removed_counters: false,
            wave28_chain_has_object_target: false,
            wave28_remembered_target_player: false,
            chain_remembered_amount_expr: None,
            wave29_remembered_amount_expr: None,
            values_counted: None,
            values_revealed: false,
            single_object_target: false,
            next_sub_is_self_shuffle: false,
            cost_beholds_or_reveals: false,
            cost_sacrifices_all: false,
            cost_sacrifices_x: false,
            cost_returns_self: false,
            has_x_kicker: f.has_x_kicker,
            in_chain_resolution: false,
            has_x_mana_cost: script.has_x_mana_cost,
            has_flash: f.has_flash,
            has_single_kicker: f.has_single_kicker,
            has_delve: f.has_delve,
            cycles_for_x: f.cycles_for_x,
            dual_kicker_remap: None,
            trigger_is_self: false,
            trigger_about_self_attacking: false,
            lane_filter_reflexive_player: std::cell::Cell::new(None),
            lane_effects2_yes: None,
            reflexive_may_follow: false,
            reflexive_ability: None,
            reflexive_kept: std::cell::Cell::default(),
            paid_x_compared: std::cell::Cell::default(),
            excess_damage_var: None,
            zones2: lane_zones2::State::default(),
            trigger_changes_zone_to_graveyard: false,
            trigger_changes_zone_to_graveyard_or_exile: false,
            in_alternative_cost: false,
            has_evoke: false,
            is_etb_self_trigger: false,
            trigger_blocks_creature: false,
            counters_put_by_you: false,
            trigger_self_etb_kicked: false,
            trigger_self_etb_kicked_with: None,
            outgrown_check: None,
            first_time_switch: None,
            has_static_elsewhere: false,
            trigger_self_spell_cond: None,
            player_test: None,
            plain_player_target: false,
            in_granted_trigger: false,
            on_printed_trigger: false,
            kicked_branch: None,
            kicked_branch_used: std::cell::Cell::new(false),
            counter_on_source: false,
            in_chosen_creature_type: false,
            chosen_card_type: None,
            in_graveyard_activation: false,
            in_hand_activation: false,
            in_forecast_activation: false,
            is_split_front: f.is_split_front,
            room_door: None,
            is_double_faced_front: f.is_double_faced_front,
            pt: script.pt.as_deref(),
            backup_grants: BTreeMap::new(),
            class_next_level: 2,
            overload_cost: None,
            values_cleave: None,
            values_attached_to_this: false,
            capture_scope: None,
            time_counters: None,
            given_away: None,
            current_single_player_rel: None,
            current_opponent_target: false,
            current_object_target: false,
            current_spell_target: false,
            preceded_by_cleanup: false,
            mana_cost: &script.mana_cost,
            countered_this_way: false,
            remembered_cmc: false,
            counter_remembered_target: false,
            delayed_remembers_player: false,
            reflexive_remembers_active_player: false,
            reflexive_counts_this_way: None,
            carried_count: None,
            reflexive_active_player_read: std::cell::Cell::new(false),
            vote_option_idx: None,
            wave30a_allow_clear_imprinted: false,
            is_dies_self_trigger: false,
            is_own_burial_trigger: false,
            trigger_is_may: false,
            exiled_the_event_card: None,
            allow_defined_cost_x: false,
            in_chosen_player: false,
            in_secret_remembered_player: false,
            in_secret_guesser_ctx: false,
            join_forces_acc_var: None,
            random_number_range: None,
            dice_even_odd: false,
            dice_max_rolls: false,
            dice_different: false,
            etb_chosen_modes: Vec::new(),
            lane_escalate: None,
            lane_ascend: false,
            lane_paradigm: false,
            etb_player_chosen_modes: Vec::new(),
            has_hexproof_from_abilities_pair: f.has_hexproof_from_abilities_pair,
            commander_tax_pair: cost_modifiers::CommanderTaxLifePair::default(),
            melded_face: None,
            extra_spell_conditions: Vec::new(),
            body: CardBody::default(),
            current_rule_idx: None,
            paired_may_play: zone_grants::PairedMayPlayState::detect(script),
            paired_gy_etb: wave29_modal_mana::PairedGyEtbState::detect(script),
            unclaimed: std::cell::RefCell::new(None),
        }
    }

    /// Whether `Effect::IfKicked` reads a live kicked flag from `res.on_stack`.
    ///
    /// The engine populates `times_kicked` on the stack object for spells
    /// (`A:SP$`) and for `Trigger::ETB` (`ValidCard$ Card.Self`) only;
    /// activated abilities, delayed triggers, and non-ETB triggers have
    /// `times_kicked == 0` on their stack objects and must never emit
    /// `Effect::IfKicked`.
    pub(super) fn can_check_kicked(&self) -> bool {
        !self.in_delayed && (self.on_a_spell || self.is_etb_self_trigger)
    }

    /// Whether `Condition::OptionalCostPaid` can read a live optional-cost flag
    /// for this face (`FaceDef::optional_cost`, CR 118.8b).
    pub(super) fn can_check_optional_cost(&self) -> bool {
        !self.in_delayed && self.body.optional_cost.is_some()
    }

    /// Lowers a self-spell `S: Mode$ OptionalCost` static ability into
    /// `FaceDef::optional_cost` (`CR 118.8b`).
    pub(super) fn lower_optional_cost_static(&mut self, spec: &str, is_land: bool) -> Option<()> {
        if is_land {
            return self.deny("`S: Mode$ OptionalCost` on a land".to_string());
        }
        if self.body.optional_cost.is_some() {
            return self.deny("a second `S: Mode$ OptionalCost` on one face".to_string());
        }
        let Some((mode, mut p)) = Params::parse(spec) else {
            return self.deny("an `S:` line with no `$` in it".to_string());
        };
        if mode != "OptionalCost" {
            return self.deny(format!("static ability `S: Mode$ {mode}`"));
        }
        p.drop_prose();
        if p.take("EffectZone").as_deref() != Some("All")
            || p.take("ValidCard").as_deref() != Some("Card.Self")
            || p.take("ValidSA").as_deref() != Some("Spell")
        {
            return self.deny("static ability `S: Mode$ OptionalCost`".to_string());
        }
        let Some(cost_raw) = p.take("Cost") else {
            return self.deny("`S: Mode$ OptionalCost` without `Cost$`".to_string());
        };
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `OptionalCost.{key}`"));
        }
        if let Some(res) = self.wave16b_try_waterbend_optional_cost(&cost_raw) {
            return res.ok();
        }
        let (cost_expr, uses_x) = self.parse_kicker_cost_expr(&cost_raw)?;
        if uses_x {
            return self.deny("a variable-X `S: Mode$ OptionalCost`".to_string());
        }
        self.body.optional_cost = Some(format!("Some({cost_expr})"));
        self.body.notes.push("optional additional cost".to_string());
        Some(())
    }

    /// Parses `SVar:<name>:Count$Kicked.<when_kicked>.<when_unkicked>` when
    /// both arms are plain non-negative whole numbers.
    pub(super) fn kicked_pair(&self, raw: &str) -> Option<(u32, u32)> {
        let def = self.svars.get(raw.trim())?.trim();
        let rest = def.strip_prefix("Count$Kicked.")?;
        let (kicked, unkicked) = rest.split_once('.')?;
        if unkicked.contains('.') {
            return None;
        }
        Some((kicked.parse().ok()?, unkicked.parse().ok()?))
    }

    /// [`amount`], resolving a `Count$Kicked.<A>.<B>` `SVar` when evaluating a
    /// kicked/unkicked branch (refusing a 0 arm so non-pump effects never emit
    /// vacuous zero-amount instructions).
    pub(super) fn amount_num(&self, raw: &str) -> Option<String> {
        trace::reading(Reader::Amount, raw, || self.amount_num_inner(raw))
    }

    fn amount_num_inner(&self, raw: &str) -> Option<String> {
        if let Some(kicked) = self.kicked_branch {
            let trimmed = raw.trim().trim_start_matches('+');
            if let Some((a, b)) = self.kicked_pair(trimmed) {
                let value = if kicked { a } else { b };
                if value == 0 {
                    return None;
                }
                self.kicked_branch_used.set(true);
                return Some(format!("Amount::Fixed({value})"));
            }
        }
        amount(raw, self.svars, self.has_x)
            .or_else(|| self.choices_amount_num(raw))
            .or_else(|| self.wave16a_amount_num(raw))
            .or_else(|| self.reflexive_amount(raw))
    }

    /// [`plain_number`], resolving a non-zero `Count$Kicked.<A>.<B>` `SVar` when
    /// evaluating a kicked/unkicked branch.
    pub(super) fn plain_num(&self, raw: &str) -> Option<i64> {
        if let Some(kicked) = self.kicked_branch {
            let trimmed = raw.trim().trim_start_matches('+');
            if let Some((a, b)) = self.kicked_pair(trimmed) {
                let value = if kicked { a } else { b };
                if value == 0 {
                    return None;
                }
                self.kicked_branch_used.set(true);
                return Some(i64::from(value));
            }
        }
        plain_number(raw, self.svars)
    }
}

impl Tx<'_> {
    /// Records the first reason this script was refused.
    ///
    /// A diagnostic side channel, which is why it is behind a `RefCell`:
    /// the refusal points are `&self` readers, and threading `&mut` through
    /// them to carry a message would put the report in the way of the rules.
    fn note(&self, what: String) {
        trace::note(&what);
        let mut slot = self.unclaimed.borrow_mut();
        if slot.is_none() {
            *slot = Some(what);
        }
    }

    /// Refuses, saying why.
    ///
    /// The spelling that makes a silent `?` visible at the point it happens.
    /// Every refusal that reaches [`refusal_reason`] with nothing recorded is
    /// reported as "no reason recorded", which is a worklist entry naming no
    /// work — the same fault [`crate::scriptgen`]'s own report was written to
    /// fix one level up.
    fn deny<T>(&self, what: String) -> Option<T> {
        self.note(what);
        None
    }

    /// The named constants on `Filter`, against what this reader would
    /// otherwise write out.
    ///
    /// Every pair is the **same bytes** — clause order included — which is
    /// what makes the substitution invisible to `pool-dump` and is why the
    /// table is a lookup rather than a second way of building a filter. A
    /// constant this reader cannot reach byte for byte is therefore absent
    /// rather than approximated: `BASIC_LAND` is supertype first, and
    /// `YOUR_BASIC_LAND` nests it, where a script filter reading
    /// `Land.Basic.YouCtrl` builds three flat clauses. `YOUR_LAND` is here
    /// because it is noun first, which is the order this reader writes.
    ///
    /// A valid-string names its clauses in an order of its own, and for a
    /// filter of two or more the corpus prints more than one — so a row is
    /// worth having only where the constant's order is the one the corpus
    /// predominantly writes. Measured over the reference corpus, in files,
    /// with a restriction counted under either joiner (`Land.nonBasic` and
    /// `Land+nonBasic` are one order written two ways):
    /// `Artifact,Creature` 247 against `Creature,Artifact` 80,
    /// `Artifact.YouCtrl` 432 against **nought** the other way,
    /// `Creature,Planeswalker` 247 against nought,
    /// `Artifact,Creature,Enchantment` 31 against `Artifact,Enchantment,
    /// Creature` 13, and `Land.nonBasic` 78 against nought.
    ///
    /// The commit that added these rows reported the artifact one as "432
    /// against `YouCtrl.Artifact` 27", and the 27 was a measurement with an
    /// unescaped dot: what it found was `YouCtrl,Artifact`, where the comma
    /// is the corpus's *or* and the string is a different filter entirely.
    /// No script in the corpus writes the control clause before the noun.
    ///
    /// `ANOTHER_CREATURE_YOU_CONTROL` is the one constant that fails the
    /// test, and the reason the rule is written down: its order is `your`
    /// before `another`, where the corpus writes `Creature.Other+YouCtrl`
    /// 381 times against `Creature.YouCtrl+Other` 170, so a row would name
    /// the rarer spelling and write the commoner one out — the table
    /// disagreeing with itself on one filter.
    const NAMED: &'static [(&'static str, &'static str)] = &[
        (
            "Filter::And(&[Filter::CREATURE, Filter::ControlledByYou])",
            "Filter::YOUR_CREATURE",
        ),
        (
            "Filter::And(&[Filter::CREATURE, Filter::ControlledByOpponent])",
            "Filter::OPPONENT_CREATURE",
        ),
        (
            "Filter::And(&[Filter::CREATURE, Filter::Another])",
            "Filter::ANOTHER_CREATURE",
        ),
        (
            "Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::IsToken)])",
            "Filter::NONTOKEN_CREATURE",
        ),
        (
            "Filter::And(&[Filter::CREATURE, Filter::HasSupertype(SupertypeSet::LEGENDARY)])",
            "Filter::LEGENDARY_CREATURE",
        ),
        (
            "Filter::And(&[Filter::CREATURE, Filter::Attacking])",
            "Filter::ATTACKING_CREATURE",
        ),
        (
            "Filter::And(&[Filter::LAND, Filter::ControlledByYou])",
            "Filter::YOUR_LAND",
        ),
        (
            "Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou])",
            "Filter::YOUR_ARTIFACT",
        ),
        (
            "Filter::And(&[Filter::LAND, Filter::Not(&Filter::HasSupertype(SupertypeSet::BASIC))])",
            "Filter::NONBASIC_LAND",
        ),
        (
            "Filter::Or(&[Filter::ARTIFACT, Filter::ENCHANTMENT])",
            "Filter::ARTIFACT_OR_ENCHANTMENT",
        ),
        (
            "Filter::Or(&[Filter::ARTIFACT, Filter::CREATURE])",
            "Filter::ARTIFACT_OR_CREATURE",
        ),
        (
            "Filter::Or(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ENCHANTMENT])",
            "Filter::ARTIFACT_CREATURE_OR_ENCHANTMENT",
        ),
        (
            "Filter::Or(&[Filter::CREATURE, Filter::PLANESWALKER])",
            "Filter::CREATURE_OR_PLANESWALKER",
        ),
        (
            "Filter::Or(&[Filter::HasType(TypeSet::INSTANT), Filter::HasType(TypeSet::SORCERY)])",
            "Filter::INSTANT_OR_SORCERY",
        ),
    ];
}

pub(super) fn is_vanilla_face(script: &CardScript) -> bool {
    script.keywords.is_empty()
        && script.rules.is_empty()
        && script.unknown_lines.is_empty()
        && !script.is_land
        && !script.has_commander_text
        && script.oracle.trim().is_empty()
}

pub(super) fn is_optional_cost_static(spec: &str) -> bool {
    Params::parse(spec).is_some_and(|(mode, _)| mode == "OptionalCost")
}

/// Whether a face's `Types:` line names only instant/sorcery card types (plus
/// optional supertypes), matching `CardDef::is_split_spell_card`.
pub(super) fn is_pure_spell_face(type_line: &str) -> bool {
    use baylee_core::types::{SupertypeSet, TypeSet};

    let mut has_spell = false;
    for word in type_line.split_whitespace() {
        if let Some(t) = TypeSet::from_word(word) {
            if !matches!(t, TypeSet::INSTANT | TypeSet::SORCERY) {
                return false;
            }
            has_spell = true;
        } else if SupertypeSet::from_word(word).is_none() {
            return false;
        }
    }
    has_spell
}

/// Validates cross-face invariants (`Fuse`, `Disturb`) after both halves of a
/// two-faced card have been transcoded, returning an honest refusal reason if
/// invalid and applying any cross-face propagation (e.g. `disturb` mana).
pub(super) fn finalize_two_face_bodies(
    mode: &str,
    script: &CardScript,
    back_script: &CardScript,
    front: &CardBody,
    back: &mut CardBody,
) -> Option<String> {
    if script.is_room || back_script.is_room {
        if mode != "Split" || !script.is_room || !back_script.is_room {
            return Some("Room card without two Room split halves".to_string());
        }
        if front.fuse
            || back.fuse
            || front.aftermath
            || back.aftermath
            || front.disturb.is_some()
            || back.disturb.is_some()
        {
            return Some("Room split card with incompatible split/DFC mechanic".to_string());
        }
    }
    // "(Cast only from your graveyard. Then exile it.)" is what aftermath says.
    if mode == "Vengeance" {
        if front.aftermath || back.aftermath {
            return Some("`Aftermath` beside a Vengeance face".to_string());
        }
        back.aftermath = true;
    }
    if back.copies.is_some() {
        return Some("a number of copies printed on a card's second face".to_string());
    }
    if !back.deck_rules.is_empty() {
        return Some("a deck rule printed on a card's second face".to_string());
    }
    // The engine reads the cost of the card in the graveyard, its front face.
    if back.beam_me_up.is_some() {
        return Some("`Beam me up` on a card's second face".to_string());
    }
    if front.fuse {
        if mode != "Split" || front.aftermath || back.aftermath || back.fuse {
            return Some(
                "`Fuse` combined with non-split or incompatible aftermath halves".to_string(),
            );
        }
        if !is_pure_spell_face(&script.type_line) || !is_pure_spell_face(&back_script.type_line) {
            return Some("`Fuse` on a split card with non-instant/non-sorcery half".to_string());
        }
    }
    if let Some(disturb) = front.disturb.clone() {
        let back_has_exile = back
            .abilities
            .iter()
            .any(|a| a.contains("ReplacementRule::ExileSelfInsteadOfGraveyard"));
        let back_is_permanent = !back_script.type_line.is_empty()
            && !back_script
                .type_line
                .split_whitespace()
                .any(|w| matches!(w, "Land" | "Instant" | "Sorcery"));
        if mode != "DoubleFaced" || back.disturb.is_some() || !back_has_exile || !back_is_permanent
        {
            return Some(
                "`Disturb` whose back face is not a non-land permanent with exile replacement"
                    .to_string(),
            );
        }
        back.disturb = Some(disturb);
    }
    None
}

/// Reads a whole card script, or refuses it.
///
/// # Errors
/// Never errors; an unreadable script is `None`, which is what keeps a
/// generated card honest.
#[must_use]
pub fn transcode(
    script: &CardScript,
    cats: &SubtypeCatalogs,
    tokens: Option<&TokenLookup>,
) -> Option<CardBody> {
    let printed = lane_values::as_printed(script);
    let script = printed.as_ref().unwrap_or(script);
    walk::walk_card(script, cats, tokens, &mut walk::Straight).or_else(|| {
        let named = lane_values::said_once(script)?;
        walk::walk_card(&named, cats, tokens, &mut walk::Straight)
    })
}

#[cfg(test)]
mod tests;

/// A card-script reference checkout, resolved by card name.
///
/// Held by `codegen` so a stub can be transcoded from the rules reference
/// when one is available locally, and generated exactly as before when it is
/// not — the checkout is never part of the build.
#[derive(Debug)]
pub struct ScriptLookup {
    root: std::path::PathBuf,
    index: BTreeMap<String, String>,
}

impl ScriptLookup {
    /// Wraps a cardsfolder and the name → relative-path index `codegen`
    /// already builds.
    #[must_use]
    pub fn new(root: std::path::PathBuf, index: BTreeMap<String, String>) -> Self {
        Self { root, index }
    }

    /// Name-to-path entries in this checkout, including its alternate names.
    #[must_use]
    pub fn index(&self) -> &BTreeMap<String, String> {
        &self.index
    }

    fn raw_script(&self, name: &str) -> Option<CardScript> {
        let key = self
            .index
            .get(name)
            .or_else(|| {
                let front = name.split(" // ").next()?;
                self.index.get(front)
            })
            .or_else(|| {
                self.index
                    .iter()
                    .find(|(k, _)| k.split(" // ").any(|half| half == name))
                    .map(|(_, path)| path)
            })
            .or_else(|| self.index.get(&crate::scripts::typed_spelling(name)))?;
        let text = std::fs::read_to_string(self.root.join(key)).ok()?;
        Some(parse(&text))
    }

    /// The script for a card, by its Scryfall name, resolving single-hop
    /// `CopyFaceFrom:<card>` links on `Prepare` alternate faces.
    #[must_use]
    pub fn script(&self, name: &str) -> Option<CardScript> {
        let mut out = self.raw_script(name)?;
        self.resolve_prepare(&mut out)?;
        Some(out)
    }

    /// Parse the file currently being measured, using this checkout for linked
    /// faces. A broken link stays on that face so the reader reports its refusal.
    #[must_use]
    pub fn parse(&self, text: &str) -> CardScript {
        let mut out = parse(text);
        let _ = self.resolve_prepare(&mut out);
        out
    }

    fn resolve_prepare(&self, out: &mut CardScript) -> Option<()> {
        if out.alternate_mode.as_deref() == Some("Prepare")
            && let Some(alt) = out.alternate.as_mut()
            && let Some(source_name) = alt.copy_face_from.as_deref()
        {
            // Replacing a face that also declares its own rules would lose them.
            if !is_vanilla_face(alt)
                || !alt.svars.is_empty()
                || alt.alternate_mode.is_some()
                || alt.meld_pair.is_some()
                || (!alt.script_name.is_empty()
                    && !alt.script_name.eq_ignore_ascii_case(source_name))
            {
                return None;
            }
            let mut copied = self.raw_script(source_name)?;
            let mut resolved = if copied.script_name.eq_ignore_ascii_case(source_name) {
                copied.alternate = None;
                copied.alternate_mode = None;
                copied
            } else if let Some(alt_face) = copied.alternate.take()
                && alt_face.script_name.eq_ignore_ascii_case(source_name)
            {
                *alt_face
            } else {
                return None;
            };
            if resolved.copy_face_from.is_some() {
                return None;
            }
            resolved.alternate = None;
            resolved.alternate_mode = None;
            resolved.copy_face_from = None;
            **alt = resolved;
        }
        Some(())
    }
}
