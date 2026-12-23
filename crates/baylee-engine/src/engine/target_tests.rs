//! An ability that targets touches the target it was pointed at and nothing
//! else, swept over every implemented card in the pool.
//!
//! The fourth CR property sweep, and the **dynamic half of a bug the DSL
//! lints already look for statically**. `lints::target_reuse` reads a card's
//! data and finds an ability that picks a target with a filter and then hands
//! that *same filter* to an effect that sweeps everything matching it — the
//! mistake is invisible in the card's printed text and obvious in the
//! filter's name. This module asks the engine the same question by playing
//! the card: put a legal target on the table beside a **bystander** the same
//! filter would also accept, point the ability at one of them, and look at
//! the other.
//!
//! Two programs, two failure modes, one bug. The lint cannot see an effect
//! that reads a filter the *engine* widened; this sweep cannot see an ability
//! nothing on its board could reach. Neither is redundant.
//!
//! # The direction this module does not look
//!
//! It asks whether an ability reached **more** than its target, and there is
//! an opposite question it is blind to by construction: whether it reached
//! all of them. `Effect::AddCounter` read `this_object`, which answers
//! `res.targets.first()`, so Rishkar, Peema Renegade's "put a +1/+1 counter
//! on each of up to two target creatures" put one counter on the first
//! target and nothing on the second — and every bystander in this sweep came
//! back untouched, which is what it is built to report as clean. The card's
//! own test in `card_tests::creatures` is what caught it, and
//! `Effect::UntapTarget` had been walking `res.targets` since it was
//! written. Two cards in the pool name more than one target today, so a
//! sweep for the shape would carry a population of two; the note is here
//! because the blind spot is the module's, not the pool's.
//!
//! # Why the assertion is read off the object and not the journal
//!
//! The plan called for this one to be asserted from the journal, and the
//! journal is the wrong instrument for the *most likely* shape of the bug: a
//! continuous effect records nothing at all. `PumpFilter`, `SetPTFilter` and
//! `CreateContinuousEffect` are three of the seven filters
//! `lints::swept_filters` watches, and a `+1/+1` handed to every creature
//! instead of to the target produces exactly zero journal entries. So a
//! bystander is measured the way a player measures it — what zone it is in,
//! whether it is tapped, what counters and damage it carries, who controls
//! it, and what its **projected** characteristics are — before the ability is
//! pointed anywhere and again once the stack is empty. A pump that reached it
//! shows up in `power`; a destroy that reached it shows up in `zone`.
//!
//! # What is a bystander, and what is not
//!
//! The set starts as the options `Pending::ChooseTargets` itself enumerated —
//! the engine's own list of what this ability could legally have been pointed
//! at — and three rules take objects back out of it:
//!
//! - **Anything the driver picked**, at that prompt or any later one. A
//!   sacrifice cost asks `ChooseCards`, a second target asks `ChooseTargets`
//!   again, the legend rule asks `LegendChoice`; every answer this module
//!   gives is subtracted, so it never has to reason about which prompt could
//!   have reached a bystander.
//! - **The source's own objects**, both of them. Costs are paid after targets
//!   are chosen, so a `{T}` cost lands inside the measured window and is not
//!   an offence.
//! - **Anything else printed from the same card.** The board holds the card
//!   in hand *and* on the battlefield, so casting the hand copy of a legend
//!   kills the other one under CR 704.5j, which is the rules working.
//!
//! A card that prints a `Static` has the **characteristics** half of the
//! comparison switched off and the rest kept. A static ability does not
//! target (CR 115.1 is about spells and abilities that use the word), so a
//! creature whose anthem lifts every Elf on the table is not failing at
//! target locality — it is doing what it says, and its filter is
//! `lints::target_reuse`'s question rather than this one's. The switch is
//! counted, not silent.
//!
//! # What it cannot reach
//!
//! Only what the board can offer a second of. The bystanders here are
//! Llanowar Elves, Sol Rings and basic lands, so "target creature", "target
//! artifact", "target permanent", "target land" and "target creature card in
//! a graveyard" all find one, and "target enchantment", "target spell" and
//! "target player" find none — the last of those because a seat is not an
//! object and has no state this module knows how to photograph.
//!
//! The board earned its Sol Rings by measurement. Of the 152 implemented
//! cards in the pool that print a `TargetSpec`, 56 were watched here when the
//! bystanders were Elves and basics; the artifacts took that to **60 cards
//! and 377 bystanders** (from 336), which is the whole of what one more
//! permanent type is worth. An enchantment would be the next one and cannot
//! be had: every implemented enchantment in the pool prints a static, a
//! trigger or a replacement effect, so putting one here would put a rule on
//! the board — [`testkit::quiet_artifact`](quiet_artifact)
//! says so where the next person will look.
//!
//! What it *does* hold was measured rather than argued. Replacing the chosen
//! target list with the whole enumeration in `actions.rs` — one line, and
//! exactly the shape of the bug `lints::target_reuse` looks for — fails this
//! sweep with 120 named offenders across the pool.
//!
//! Those 120 are also the evidence for the paragraph above, which would
//! otherwise be an argument about what a journal *would* have missed. They
//! name five fields: 33 `zone`, 26 `status`, 16 `keywords`, 8 `power`, 4
//! `toughness`. The last three are 28 lines a journal-based sweep could not
//! have printed at all — Rogue's Passage handing its keyword to every
//! creature on the table, Skarrg pumping all of them +1/+0 and granting
//! trample — because a continuous effect is registered, not recorded.

use super::testkit::{
    Duel, RegistryLookup, Rest, SEED, answer_one, arena, at_rest, basic_forest, basics, in_hand,
    keep_mulligans, on_battlefield, presses, quiet_artifact, quiet_creature, tap_mana_where,
    walk_to_own_main,
};
use super::*;
use crate::object::{Characteristics, Status};
use crate::zone::Zone;
use baylee_cards_dsl::{AbilityDef, CardDef, CounterKind, KeywordSet};
use baylee_core::ids::{CardIndex, ObjectId, SubtypeId};

/// Everything a player's answer named, so it can be taken out of the
/// bystander set.
///
/// The match is exhaustive for the reason `answer_one`'s is: a new
/// `PlayerAction` that can name an object and is read here through a `_` arm
/// would put that object back among the bystanders and report it as an
/// offence the next time something legitimately picked it.
fn named(action: &PlayerAction) -> Vec<ObjectId> {
    match action {
        PlayerAction::ChooseTargetBatch { objects, .. } | PlayerAction::ChooseTargets { objects, .. } | PlayerAction::ChooseObjects { objects } => {
            objects.clone()
        }
        PlayerAction::Arrange { piles } => piles.concat(),
        PlayerAction::PlayLand { card }
        | PlayerAction::CastSpell { card }
        | PlayerAction::Suspend { card }
        | PlayerAction::Foretell { card } => vec![*card],
        PlayerAction::ActivateManaAbility { source }
        | PlayerAction::ActivateAbility { source, .. } => vec![*source],
        PlayerAction::DeclareAttackers { attackers } => {
            attackers.iter().map(|(id, _)| *id).collect()
        }
        PlayerAction::DeclareBlockers { blockers } => blockers
            .iter()
            .flat_map(|(blocker, attacker)| [*blocker, *attacker])
            .collect(),
        PlayerAction::ChooseDamageSource { source, .. } => vec![source.object],
        PlayerAction::PayWindow { steps } => steps
            .iter()
            .cloned()
            .flat_map(|step| named(&step.into()))
            .collect(),
        PlayerAction::MulliganKeep
        | PlayerAction::CancelCast
        | PlayerAction::ChooseDamageEffect { .. }
        | PlayerAction::AllocatePrevention { .. }
        | PlayerAction::MulliganTake
        | PlayerAction::PassPriority
        | PlayerAction::ChooseColor(_)
        | PlayerAction::ChooseSubtype(_)
        | PlayerAction::ChooseCardType(_)
        | PlayerAction::ChooseCounterKind(_)
        // A card name is a card of the pool, not an object of the game.
        | PlayerAction::ChooseCardName { .. }
        | PlayerAction::ChooseMode(_)
        | PlayerAction::ChooseNumber(_)
        | PlayerAction::ChoosePlayer(_)
        | PlayerAction::YesNo(_)
        | PlayerAction::Concede
        | PlayerAction::OfferDraw
        // A standing answer is addressed to an `AbilityRef` — a card and an
        // index — and a priority hold to a step. Neither names an object on
        // any board, so neither can pick a bystander.
        | PlayerAction::SetPriorityHold(_)
        | PlayerAction::SetAbilityYield { .. }
        | PlayerAction::SetAbilityPolicy { .. }
        | PlayerAction::ChooseManaAbility { .. }
        | PlayerAction::TakeGrantedAction { .. } => Vec::new(),
    }
}

/// Everything about one object a player could notice, at one moment.
///
/// `what` is the **projection** and not the base: a continuous effect that
/// reached this object is a difference here and nowhere else, which is the
/// whole reason the journal was not the instrument. `None` for an object the
/// arena no longer has, which is itself a difference.
struct Look {
    zone: Zone,
    zone_owner: Option<PlayerId>,
    controller: PlayerId,
    status: Status,
    counters: Vec<(CounterKind, u16)>,
    damage: u16,
    deathtouched: bool,
    attached_to: Option<ObjectId>,
    face_index: u8,
    what: Characteristics,
}

fn look(engine: &Engine<RegistryLookup>, id: ObjectId) -> Option<Look> {
    let object = engine.state().object(id)?;
    Some(Look {
        zone: object.zone,
        zone_owner: object.zone_owner,
        controller: object.controller,
        status: object.status,
        counters: object.counters.iter().collect(),
        damage: object.damage,
        deathtouched: object.deathtouched,
        attached_to: object.attached_to,
        face_index: object.face_index,
        what: object.characteristics().clone(),
    })
}

/// Every way `after` differs from `before`, each rendered as a sentence.
///
/// One arm per field and each of them renders its two values *after*
/// comparing them, never instead of comparing them: `SubtypeSet`'s `Debug` is
/// `SubtypeSet(..)`, so a comparison of what this function prints would pass
/// an Elf against a Forest. That mistake was made once already, in
/// [`printed_tests`](super::printed_tests), and caught by its counter-test.
#[allow(clippy::too_many_lines)] // one flat arm per field a player can see
fn differences(before: &Look, after: &Look, shield_characteristics: bool) -> Vec<String> {
    fn note(out: &mut Vec<String>, field: &str, was: &str, now: &str) {
        out.push(format!("its {field} was {was} and is {now}"));
    }
    fn status(bits: Status) -> String {
        let named = [
            (Status::TAPPED, "tapped"),
            (Status::FACE_DOWN, "face down"),
            (Status::PHASED_OUT, "phased out"),
            (Status::FLIPPED, "flipped"),
        ];
        let on: Vec<&str> = named
            .iter()
            .filter(|(bit, _)| bits.contains(*bit))
            .map(|(_, word)| *word)
            .collect();
        if on.is_empty() {
            "nothing".to_string()
        } else {
            on.join(" and ")
        }
    }
    fn subtypes(set: baylee_core::types::SubtypeSet) -> String {
        let mut ids: Vec<u16> = set.iter().map(SubtypeId::get).collect();
        ids.sort_unstable();
        format!("{ids:?}")
    }
    let mut out = Vec::new();
    if before.zone != after.zone {
        note(
            &mut out,
            "zone",
            &format!("{:?}", before.zone),
            &format!("{:?}", after.zone),
        );
    }
    if before.zone_owner != after.zone_owner {
        note(
            &mut out,
            "zone owner",
            &format!("{:?}", before.zone_owner),
            &format!("{:?}", after.zone_owner),
        );
    }
    if before.controller != after.controller {
        note(
            &mut out,
            "controller",
            &format!("{:?}", before.controller),
            &format!("{:?}", after.controller),
        );
    }
    if before.status != after.status {
        note(
            &mut out,
            "status",
            &status(before.status),
            &status(after.status),
        );
    }
    if before.counters != after.counters {
        note(
            &mut out,
            "counters",
            &format!("{:?}", before.counters),
            &format!("{:?}", after.counters),
        );
    }
    if before.damage != after.damage {
        note(
            &mut out,
            "damage",
            &before.damage.to_string(),
            &after.damage.to_string(),
        );
    }
    if before.deathtouched != after.deathtouched {
        note(
            &mut out,
            "deathtouched flag",
            &before.deathtouched.to_string(),
            &after.deathtouched.to_string(),
        );
    }
    if before.attached_to != after.attached_to {
        note(
            &mut out,
            "attachment",
            &format!("{:?}", before.attached_to),
            &format!("{:?}", after.attached_to),
        );
    }
    if before.face_index != after.face_index {
        note(
            &mut out,
            "face",
            &before.face_index.to_string(),
            &after.face_index.to_string(),
        );
    }
    if shield_characteristics {
        return out;
    }
    let (was, now) = (&before.what, &after.what);
    if was.name != now.name {
        note(
            &mut out,
            "name",
            &format!("{:?}", was.name),
            &format!("{:?}", now.name),
        );
    }
    if was.colors != now.colors {
        note(
            &mut out,
            "colors",
            &format!("{:?}", was.colors),
            &format!("{:?}", now.colors),
        );
    }
    if was.types != now.types {
        note(
            &mut out,
            "types",
            &format!("{:?}", was.types),
            &format!("{:?}", now.types),
        );
    }
    if was.supertypes != now.supertypes {
        note(
            &mut out,
            "supertypes",
            &format!("{:?}", was.supertypes),
            &format!("{:?}", now.supertypes),
        );
    }
    if was.subtypes != now.subtypes {
        note(
            &mut out,
            "subtypes",
            &subtypes(was.subtypes),
            &subtypes(now.subtypes),
        );
    }
    if was.keywords != now.keywords {
        note(
            &mut out,
            "keywords",
            &format!("{:?}", was.keywords),
            &format!("{:?}", now.keywords),
        );
    }
    if was.power != now.power {
        note(
            &mut out,
            "power",
            &format!("{:?}", was.power),
            &format!("{:?}", now.power),
        );
    }
    if was.toughness != now.toughness {
        note(
            &mut out,
            "toughness",
            &format!("{:?}", was.toughness),
            &format!("{:?}", now.toughness),
        );
    }
    if was.loyalty != now.loyalty {
        note(
            &mut out,
            "loyalty",
            &format!("{:?}", was.loyalty),
            &format!("{:?}", now.loyalty),
        );
    }
    out
}

/// The card a bystanding object was printed from, for the report.
///
/// A bystander is a Llanowar Elves, a Sol Ring or a basic today, so this is
/// one word — but a wider board would make "a bystander" ambiguous, and a
/// report nobody can act on is the failure mode this whole tier is written
/// against.
fn whose(engine: &Engine<RegistryLookup>, id: ObjectId) -> &'static str {
    engine
        .state()
        .object(id)
        .and_then(|o| o.card)
        .and_then(|c| baylee_cards::by_index(c.index))
        .map_or("object", CardDef::name)
}

/// What one press was watched doing.
struct Watch {
    /// The options `ChooseTargets` enumerated at the first prompt that
    /// offered more than one object.
    offered: Vec<ObjectId>,
    /// Each of those objects as it stood the instant before the choice.
    before: Vec<Look>,
}

/// Answers the game to a rest, intercepting the one question under test.
///
/// [`answer_one`] answers everything else, which is the whole point of the
/// split: a new `Pending` variant is decided once, in `testkit`, rather than
/// twice in two sweeps that both thought they were exhaustive.
///
/// The first `ChooseTargets` that offers two or more objects is where the
/// watch is set, and it is answered with the **fewest** targets the prompt
/// allows (one, when "up to" makes zero legal), so as many options as
/// possible are left standing to be measured.
fn drive_watching(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
) -> (Option<Watch>, Vec<ObjectId>, bool, Rest) {
    let mut watch: Option<Watch> = None;
    let mut chosen: Vec<ObjectId> = Vec::new();
    let mut prompted = false;
    for _ in 0..200 {
        if at_rest(engine, seat) {
            return (watch, chosen, prompted, Rest::Reached);
        }
        let (player, action) = match engine.pending().clone() {
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                min,
                max,
                reason: crate::choice::TargetPrompt::Targets,
            } => {
                prompted = true;
                if watch.is_none() && options.len() >= 2 {
                    watch = Some(Watch {
                        before: options.iter().filter_map(|id| look(engine, *id)).collect(),
                        offered: options.clone(),
                    });
                }
                let want = usize::try_from(min)
                    .unwrap()
                    .max(1)
                    .min(usize::try_from(max).unwrap());
                let objects: Vec<_> = options.into_iter().take(want).collect();
                let players = player_options
                    .into_iter()
                    .take(want.saturating_sub(objects.len()))
                    .collect();
                (player, PlayerAction::ChooseTargets { objects, players })
            }
            _ => match answer_one(engine) {
                Ok(pair) => pair,
                Err(rest) => return (watch, chosen, prompted, rest),
            },
        };
        chosen.extend(named(&action));
        if let Err(err) = engine.apply(player, action.clone()) {
            return (
                watch,
                chosen,
                prompted,
                Rest::Refused(format!(
                    "{action:?} came out of the question, then: {err:?}"
                )),
            );
        }
    }
    (watch, chosen, prompted, Rest::Stalled)
}

/// Cards allowed to reach a bystander, each with the sentence that makes it
/// legal.
///
/// A named list rather than a predicate, for the reason `offer_tests` keeps
/// one: an effect that legitimately touches more than its target is a fact
/// about *that card's* rules text, and a rule inferred from it would excuse
/// the next card by accident.
const REACHES_FURTHER: &[(&str, &str)] = &[
    (
        "Echoing Decay",
        "\"Target creature and all other creatures with the same name as that creature get \
         -2/-2\": the target is a Llanowar Elves, and so are the sweep's bystanders",
    ),
    (
        "Bile Blight",
        "\"Target creature and all other creatures with the same name as that creature get \
         -3/-3\": the target is a Llanowar Elves, and so are the sweep's bystanders",
    ),
    (
        "Homing Lightning",
        "\"4 damage to target creature and each other creature with the same name as that \
         creature\": the target is a Llanowar Elves, and so are the sweep's bystanders",
    ),
    (
        "Explosive Getaway",
        "\"deals 4 damage to each creature\": its second sentence, beside the one target it \
         exiles",
    ),
    (
        "Valley Rally",
        "\"Creatures you control get +2/+0 until end of turn\": its first sentence, beside \
         the one creature a promised gift lets it target",
    ),
    (
        "Maelstrom Pulse",
        "\"and all other permanents with the same name as that permanent\": the sweep's \
         bystanders are Llanowar Elves, and so is the target",
    ),
    (
        "Cryptic Command",
        "\"Tap all creatures your opponents control\" is a mode of its own: chosen beside \
         the bounce, it taps every opposing Elf the bounce did not take",
    ),
    (
        "Inner Demon",
        "\"When this Aura enters, all non-Demon creatures get -2/-2 until end of turn\": \
         casting the Aura targets one Elf, and its arrival kills every other Elf on the board",
    ),
    (
        "Mirrorform",
        "\"Each nonland permanent you control becomes a copy of target non-Aura permanent\": \
         targeting one non-Aura permanent turns every controlled Elf and Sol Ring into it",
    ),
    (
        "Storm the Seedcore",
        "\"Creatures you control gain vigilance and trample until end of turn\": after \
         distributing +1/+1 counters among targets, the spell grants vigilance and trample \
         to every controlled creature, including bystanding Elves",
    ),
    (
        "Undercity Upheaval",
        "\"Creatures you control gain vigilance until end of turn\": after distributing \
         +1/+1 counters among targets, the spell grants vigilance to every controlled \
         creature, including bystanding Elves",
    ),
    (
        "Overwhelming Victory",
        "\"Each creature you control gains trample and gets +X/+0 until end of turn\": \
         after dealing 5 damage to target creature, the spell pumps and grants trample to \
         every controlled creature, including bystanding Elves",
    ),
    (
        "Hostile Takeover",
        "\"Then Hostile Takeover deals 3 damage to each creature\": after changing base \
         power and toughness of up to two target creatures, the damage sweep hits \
         bystanding Llanowar Elves too",
    ),
    (
        "How to Start a Riot",
        "\"Creatures target player controls get +2/+0 until end of turn\": after granting \
         menace to a target creature, the second target chooses a player and pumps all \
         of that player's creatures, including bystanding Llanowar Elves",
    ),
    (
        "Sigil Blessing",
        "\"Until end of turn, target creature you control gets +3/+3 and other creatures \
         you control get +1/+1\": other creatures you control include bystanding Elves",
    ),
    (
        "Public Execution",
        "\"Destroy target creature an opponent controls. Each other creature that player \
         controls gets -2/-0 until end of turn\": the weaken sweep hits bystanding \
         opposing Llanowar Elves",
    ),
    (
        "Phalanx Tactics",
        "\"Target creature you control gets +2/+1 until end of turn. Each other creature \
         you control gets +1/+1 until end of turn\": other controlled creatures include \
         bystanding Llanowar Elves",
    ),
    (
        "Exhilarating Elocution",
        "\"Put two +1/+1 counters on target creature you control. Other creatures you \
         control get +1/+1 until end of turn\": other controlled creatures include \
         bystanding Llanowar Elves",
    ),
    (
        "Fear, Fire, Foes!",
        "\"Fear, Fire, Foes! deals X damage to target creature and 1 damage to each \
         other creature with the same controller\": the 1 damage sweep kills bystanding \
         1/1 Llanowar Elves with the same controller",
    ),
    (
        "Seismic Wave",
        "\"Seismic Wave deals 2 damage to any target and 1 damage to each nonartifact \
         creature that player or that permanent's controller controls\": the 1 damage \
         sweep kills bystanding 1/1 Llanowar Elves controlled by the target's controller",
    ),
    (
        "Fated Clash",
        "\"Target creature you control and target creature an opponent controls each gain \
         indestructible until end of turn. Then destroy all creatures\": the board wipe \
         destroys bystanding Llanowar Elves",
    ),
    (
        "Soulblast",
        "\"As an additional cost to cast this spell, sacrifice all creatures you control\": \
         paying the additional cast cost sacrifices bystanding Llanowar Elves",
    ),
    (
        "Grub's Command",
        "\"Creatures target player controls get +1/+1 and gain haste until end of turn\": \
         when chosen as a mode beside targeting an artifact/creature, the pump hits \
         bystanding Llanowar Elves",
    ),
    (
        "Loki, Lord of Misrule",
        "\"Choose target creature you control. Each creature you control other than the \
         chosen creature becomes a copy of that creature until end of turn, except it \
         isn't legendary\": targeting Loki turns bystanding Llanowar Elves into copies",
    ),
    (
        "Wake of Destruction",
        "\"Destroy target land and all other lands with the same name as that land\": \
         targeting one land destroys bystanding Plains with the same name",
    ),
    (
        "Echoing Ruin",
        "\"Destroy target artifact and all other artifacts with the same name as that \
         artifact\": targeting one artifact destroys bystanding Sol Rings with the same name",
    ),
    (
        "Undercity Uprising",
        "\"Creatures you control gain deathtouch until end of turn. Then target creature \
         you control fights target creature you don't control\": grants deathtouch to \
         every controlled creature, including bystanding Llanowar Elves",
    ),
    (
        "Strength of the Coalition",
        "\"Target creature you control gets +2/+2 until end of turn. If this spell was \
         kicked, put a +1/+1 counter on each creature you control\": when kicked, puts a \
         +1/+1 counter on bystanding Llanowar Elves",
    ),
    (
        "Blight Grenade",
        "\"Destroy target creature. All creatures get -3/-3 until end of turn\": the \
         global -3/-3 sweep kills bystanding Llanowar Elves alongside the target",
    ),
    (
        "Echoing Truth",
        "\"Return target nonland permanent and all other permanents with the same name as \
         that permanent to their owners' hands\": targeting one Llanowar Elves returns the \
         bystanding ones too",
    ),
    (
        "Sever the Bloodline",
        "\"Exile target creature and all other creatures with the same name as that \
         creature\": targeting one Llanowar Elves exiles the bystanding ones too",
    ),
    (
        "Detention Sphere",
        "\"exile target nonland permanent not named Detention Sphere and all other \
         permanents with the same name as that permanent\": targeting one Llanowar Elves \
         exiles the bystanding ones too",
    ),
    (
        "Echoing Return",
        "\"Return target creature card and all other cards with the same name as that card \
         from your graveyard to your hand\": targeting one Llanowar Elves card returns the \
         bystanding one from the graveyard too",
    ),
    (
        "Mists of Lórien",
        "\"Return target nonland permanent and each other nonland permanent with the same \
         mana value as that permanent to their owners' hands\": Llanowar Elves and Sol Ring \
         are both mana value 1, so targeting either returns every bystander",
    ),
    (
        "Chandra's Ignition",
        "\"deals damage equal to its power to each other creature and each opponent\": \
         the Elf aimed at deals 1 to every other Elf",
    ),
    (
        "Cleansing Beam",
        "\"Radiance — 2 damage to target creature and each other creature that shares \
         a color with it\": every Elf is green",
    ),
    (
        "Incite Hysteria",
        "\"Radiance — target creature and each other creature that shares a color \
         with it\" can't block: every Elf is green",
    ),
    (
        "Nibelheim Aflame",
        "\"It deals damage equal to its power to each other creature\": the Elf chosen \
         deals 1 to every other Elf",
    ),
    (
        "Nova Flame",
        "\"It deals damage equal to its power to each other creature\": the Elf aimed \
         at deals 1 and more to every other Elf",
    ),
    (
        "Rally the Righteous",
        "\"Radiance — target creature and each other creature that shares a color \
         with it\" get +2/+0: every Elf is green",
    ),
    (
        "Showstopping Surprise",
        "\"Then it deals damage equal to its power to each other creature\": the Elf \
         chosen deals 1 to every other Elf",
    ),
    (
        "Surge of Zeal",
        "\"Radiance — target creature and each other creature that shares a color \
         with it\" gain haste: every Elf is green",
    ),
    (
        "Waltz of Rage",
        "\"deals damage equal to its power to each other creature\": the Elf aimed at \
         deals 1 to every other Elf",
    ),
    (
        "Wojek Siren",
        "\"Radiance — target creature and each other creature that shares a color \
         with it\" get +1/+1: every Elf is green",
    ),
    // Read on 23.12.2026, with the third card bundle.
    (
        "Extirpate",
        "\"Search its owner's graveyard, hand, and library for all cards with the same \
         name as that card and exile them\": the card aimed at is a Llanowar Elves, \
         and so is the other one in that graveyard",
    ),
    (
        "Practiced Offense",
        "\"Put a +1/+1 counter on each creature target player controls\": its first \
         sentence, beside the one creature that gains an ability",
    ),
    (
        "Twisted Fates",
        "\"Put a +1/+1 counter on each creature target player controls\": its second \
         sentence, beside the one permanent it destroys",
    ),
];

/// How small the sweep may get before it has stopped measuring anything.
///
/// The count with the floor on it is *cards*, not presses, because a card is
/// the unit the pool grows in. Measured 2026-09-11 with the Sol Rings on the
/// board: 572 cards probed, 816 presses, 60 of them watched on 60 cards over
/// 377 bystanders. The floors are those less a tenth, so ordinary pool growth
/// never touches them and a setup change that stops part of the pool reaching
/// its main phase fails here instead of shrinking the sweep in silence.
const CARD_FLOOR: usize = 54;
/// The floor under bystanders actually compared, on the same measurement.
const BYSTANDER_FLOOR: usize = 339;

/// What one chunk of the pool managed.
#[derive(Default)]
struct Tally {
    /// Cards whose board came up at all.
    cards: usize,
    /// Presses made.
    presses: usize,
    /// Presses where a `ChooseTargets` offered two or more objects.
    watched: usize,
    /// Cards with at least one such press: the count the floor is on,
    /// because a card is the unit the pool grows in.
    cards_watched: usize,
    /// Bystanders compared, before and after.
    bystanders: usize,
    /// Presses that never asked for a target.
    silent: usize,
    /// Presses that asked for a target and never offered a second option.
    thin: usize,
    /// Presses where every option offered was one the driver had picked or
    /// one of the card's own objects, so none was left to measure.
    excluded: usize,
    /// Presses whose characteristics half was shielded by the card's own
    /// `Static`.
    shielded: usize,
    /// Questions [`answer_one`] has no arm for, by name.
    unanswered: Vec<&'static str>,
    /// Presses still asking when the step cap ran out.
    stalled: usize,
    /// Answers the engine enumerated and then refused. Reported, not
    /// asserted: that contradiction is `offer_tests`' finding.
    refused: usize,
}

impl Tally {
    fn absorb(&mut self, other: &mut Self) {
        self.cards += other.cards;
        self.presses += other.presses;
        self.watched += other.watched;
        self.cards_watched += other.cards_watched;
        self.bystanders += other.bystanders;
        self.silent += other.silent;
        self.thin += other.thin;
        self.excluded += other.excluded;
        self.shielded += other.shielded;
        self.unanswered.append(&mut other.unanswered);
        self.stalled += other.stalled;
        self.refused += other.refused;
    }
}

/// Whether the card prints a continuous effect of its own.
fn prints_a_static(def: &CardDef) -> bool {
    (0..def.faces.len()).any(|face| {
        def.abilities_for_face(face)
            .iter()
            .any(|a| matches!(a, AbilityDef::Static(_)))
    })
}

/// Recognize two independent, unconditional cast triggers: blue grants
/// flying to one creature, red damages each creature without flying. Extra
/// abilities or entry effects require a different fixture, not an exemption.
fn split_cast_trigger_fixture(def: &CardDef) -> bool {
    use baylee_cards_dsl::{
        Amount, Color, ColorSet, Duration, Effect, Filter, TargetReq, TargetSpec, Trigger,
    };
    const EXPECTED: [AbilityDef; 2] = [
        baylee_cards_dsl::triggered!(
            Trigger::SpellCast(&Filter::And(&[
                Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
                Filter::ControlledByYou
            ])),
            &[Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::FLYING,
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        baylee_cards_dsl::triggered!(
            Trigger::SpellCast(&Filter::And(&[
                Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
                Filter::ControlledByYou
            ])),
            &[Effect::DealDamageEach {
                amount: Amount::Fixed(1),
                filter: &Filter::And(&[
                    Filter::CREATURE,
                    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING))
                ])
            }]
        ),
    ];
    def.faces.len() == 1
        && def.faces[0].types == TypeSet::CREATURE
        && def.faces[0].toughness.is_some_and(|value| value > 1)
        && def.faces[0].enter_modifiers.is_empty()
        && def.keywords_for_face(0).is_empty()
        && def.abilities_for_face(0).len() == EXPECTED.len()
        && EXPECTED
            .iter()
            .all(|ability| def.abilities_for_face(0).contains(ability))
}

/// A quiet creature supplies a cast color or a flying bystander without
/// introducing any additional triggered, static, or activated effects.
fn quiet_fixture_creature(color: Option<baylee_cards_dsl::Color>, flying: bool) -> CardIndex {
    baylee_cards::all()
        .find(|def| {
            let face = &def.faces[0];
            def.is_fully_read()
                && def.faces.len() == 1
                && face.types == TypeSet::CREATURE
                && face.toughness.is_some_and(|value| value > 0)
                && face.enter_modifiers.is_empty()
                && def.abilities_for_face(0).is_empty()
                && def.keywords_for_face(0)
                    == if flying {
                        KeywordSet::FLYING
                    } else {
                        KeywordSet::EMPTY
                    }
                && color.is_none_or(|color| {
                    face.mana_cost.colors().union(face.color_indicator)
                        == baylee_cards_dsl::ColorSet::from_slice(&[color])
                })
        })
        .expect("the pool contains a quiet creature for this fixture")
        .index
}

/// A blue-only starter isolates the targeted trigger. Every comparison is
/// retained, while a separate population control exercises the red trigger.
fn target_arena(def: &CardDef) -> Option<(Engine<RegistryLookup>, Vec<ObjectId>)> {
    if split_cast_trigger_fixture(def) {
        let spell = quiet_fixture_creature(Some(baylee_cards_dsl::Color::Blue), false);
        Some(split_trigger_cast_board(def.index, spell))
    } else {
        arena(def.index)
    }
}

/// Both sides have ground creatures and a flyer, so the red trigger's
/// untargeted damage and its flying restriction can be checked separately.
fn split_trigger_cast_board(
    card: CardIndex,
    spell: CardIndex,
) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let seat = PlayerId::new(0);
    let bird = quiet_fixture_creature(None, true);
    let elf = quiet_creature();
    let rock = quiet_artifact();
    let mut field = vec![card, elf, elf, bird, rock];
    field.extend(basics());
    let mut engine = Duel::new(SEED, basic_forest())
        .battlefield(0, &field)
        .battlefield(1, &[elf, elf, bird, rock])
        .hand(0, &[spell])
        .start();
    assert!(walk_to_own_main(&mut engine, seat));
    let source = on_battlefield(&engine, seat, card).expect("the trigger source is standing");
    let hand = in_hand(&engine, seat, spell).expect("the starter is in hand");
    let lands: Vec<_> = engine
        .state()
        .battlefield_seen()
        .filter(|id| {
            engine
                .state()
                .object(*id)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::LAND)
        })
        .collect();
    tap_mana_where(&mut engine, seat, |id| lands.contains(&id));
    (engine, vec![source, hand])
}

/// Presses every button on one card that could make it target, and names the
/// bystanders it reached.
fn strays(def: &'static CardDef) -> (Vec<String>, Tally) {
    let seat = PlayerId::new(0);
    let mut offenders = Vec::new();
    let mut tally = Tally::default();
    let Some((engine, objects)) = target_arena(def) else {
        return (offenders, tally);
    };
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        return (offenders, tally);
    };
    let all = presses(&legal, &objects);
    if all.is_empty() {
        return (offenders, tally);
    }
    tally.cards += 1;
    let mut ever_watched = false;
    let shield = prints_a_static(def);
    let excused = REACHES_FURTHER.iter().any(|(name, _)| *name == def.name());
    for (slot, press) in all {
        // A board per press: the first one moves the game on, and asking the
        // second question of that state would be asking a different question.
        let Some((mut engine, objects)) = target_arena(def) else {
            continue;
        };
        let Some(object) = objects.get(slot).copied() else {
            continue;
        };
        if engine.apply(seat, press.action(object)).is_err() {
            continue; // `offer_tests`' finding, not this one's.
        }
        tally.presses += 1;
        let (watch, chosen, prompted, rest) = drive_watching(&mut engine, seat);
        match rest {
            Rest::Reached | Rest::Over => {}
            Rest::Unanswered(what) => tally.unanswered.push(what),
            Rest::Stalled => tally.stalled += 1,
            Rest::Refused(_) => tally.refused += 1,
        }
        let Some(watch) = watch else {
            if prompted {
                tally.thin += 1;
            } else {
                tally.silent += 1;
            }
            continue;
        };
        if shield {
            tally.shielded += 1;
        }
        let mut measured = 0;
        for (id, before) in watch.offered.iter().zip(&watch.before) {
            if chosen.contains(id) || objects.contains(id) {
                continue;
            }
            // Another object printed from the same card: CR 704.5j is
            // entitled to remove it and that is not this sweep's finding.
            if engine
                .state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == def.index))
            {
                continue;
            }
            measured += 1;
            let Some(after) = look(&engine, *id) else {
                offenders.push(format!(
                    "{}: {press:?} left a bystander the arena no longer has",
                    def.name()
                ));
                continue;
            };
            for said in differences(before, &after, shield) {
                if excused {
                    continue;
                }
                offenders.push(format!(
                    "{}: {press:?} — the bystanding {} {said}",
                    def.name(),
                    whose(&engine, *id)
                ));
            }
        }
        tally.bystanders += measured;
        if measured == 0 {
            tally.excluded += 1;
        } else {
            tally.watched += 1;
            ever_watched = true;
        }
    }
    if ever_watched {
        tally.cards_watched += 1;
    }
    (offenders, tally)
}

/// The sweep, cut into one chunk per core the way the other pool sweeps are.
fn sweep() -> (Vec<String>, Tally) {
    let cards: Vec<&'static CardDef> = baylee_cards::all().filter(|d| d.is_fully_read()).collect();
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    let chunk = cards.len().div_ceil(threads).max(1);
    let mut offenders = Vec::new();
    let mut tally = Tally::default();
    std::thread::scope(|scope| {
        let handles: Vec<_> = cards
            .chunks(chunk)
            .map(|slice| {
                crate::engine::testkit::spawn_named(scope, move || {
                    let mut found = Vec::new();
                    let mut counted = Tally::default();
                    for def in slice {
                        let (mut theirs, mut count) = strays(def);
                        found.append(&mut theirs);
                        counted.absorb(&mut count);
                    }
                    (found, counted)
                })
            })
            .collect();
        for handle in handles {
            let (mut found, mut counted) = handle.join().expect("a chunk does not panic");
            offenders.append(&mut found);
            tally.absorb(&mut counted);
        }
    });
    (offenders, tally)
}

#[test]
fn an_ability_that_targets_reaches_the_target_and_nothing_else() {
    let (offenders, tally) = sweep();
    println!(
        "{} cards probed, {} presses, {} of them watched on {} cards over {} bystanders; \
         {} never targeted, {} never offered a second option, {} had every option \
         excluded, {} shielded by a Static; \
         {} stalled, {} refused, unanswered: {:?}",
        tally.cards,
        tally.presses,
        tally.watched,
        tally.cards_watched,
        tally.bystanders,
        tally.silent,
        tally.thin,
        tally.excluded,
        tally.shielded,
        tally.stalled,
        tally.refused,
        tally.unanswered
    );
    assert!(
        offenders.is_empty(),
        "{} abilities reached past their target: {offenders:#?}",
        offenders.len()
    );
    assert!(
        tally.cards_watched >= CARD_FLOOR,
        "only {} cards had a press worth watching, under the floor of {CARD_FLOOR}",
        tally.cards_watched
    );
    assert!(
        tally.bystanders >= BYSTANDER_FLOOR,
        "only {} bystanders were compared, under the floor of {BYSTANDER_FLOOR}",
        tally.bystanders
    );
}

/// The counter-test the sweep is worth nothing without: proof that
/// [`differences`] reads **two** objects.
///
/// A comparison that rendered before it compared would agree with itself
/// however wrong it was — the mistake `printed_tests` made once, with
/// `SubtypeSet`'s opaque `Debug`, and caught here before this module ever ran
/// over the pool. So the same `Look` against itself has to say nothing, and a
/// Forest against an Elf has to name every field they genuinely differ in.
#[test]
fn the_comparison_notices_when_the_two_objects_are_not_the_same_card() {
    let seat = PlayerId::new(0);
    let elf = quiet_creature();
    let forest = basic_forest();
    let mut engine = Duel::new(SEED, forest)
        .battlefield(0, &[elf, forest])
        .start();
    keep_mulligans(&mut engine);
    let elf_id = on_battlefield(&engine, seat, elf).expect("the Elf is on the table");
    let forest_id = on_battlefield(&engine, seat, forest).expect("the Forest is on the table");
    let elf_look = look(&engine, elf_id).expect("the Elf can be photographed");
    let forest_look = look(&engine, forest_id).expect("the Forest can be photographed");

    assert!(
        differences(&elf_look, &elf_look, false).is_empty(),
        "an object differs from itself: {:?}",
        differences(&elf_look, &elf_look, false)
    );
    let said = differences(&elf_look, &forest_look, false);
    for field in ["name", "types", "subtypes", "power", "toughness"] {
        assert!(
            said.iter().any(|line| line.contains(field)),
            "an Elf and a Forest agree about {field}: {said:?}"
        );
    }
    // Both are untapped, undamaged and uncountered on the same battlefield,
    // so the shielded reading — everything a static cannot move — has
    // nothing to say about them, and that is the half the shield is allowed
    // to silence.
    assert!(
        differences(&elf_look, &forest_look, true).is_empty(),
        "the shield let a characteristic through: {:?}",
        differences(&elf_look, &forest_look, true)
    );
}

/// And the half the shield must **not** silence.
///
/// Shielding a card that prints a `Static` is this sweep's largest
/// concession, so what survives it has to be nailed down: an object that was
/// tapped, destroyed, moved, given a counter or taken over is a difference
/// whatever the card's own text says. A shield that swallowed those would
/// leave every anthem creature in the pool unmeasured while still counting
/// itself as swept.
#[test]
fn the_shield_hides_characteristics_and_nothing_else() {
    let seat = PlayerId::new(0);
    let elf = quiet_creature();
    let forest = basic_forest();
    let mut engine = Duel::new(SEED, forest).battlefield(0, &[elf]).start();
    keep_mulligans(&mut engine);
    let elf_id = on_battlefield(&engine, seat, elf).expect("the Elf is on the table");
    let before = look(&engine, elf_id).expect("the Elf can be photographed");
    engine
        .dev_state_mut(seat)
        .expect("a dev seat")
        .object_mut(elf_id)
        .expect("the Elf is in the arena")
        .status
        .insert(Status::TAPPED);
    let after = look(&engine, elf_id).expect("the Elf is still there");

    let said = differences(&before, &after, true);
    assert_eq!(
        said.len(),
        1,
        "tapping an object should be exactly one difference: {said:?}"
    );
    assert!(
        said[0].contains("status") && said[0].contains("tapped"),
        "the tap was reported as {said:?}"
    );
}

/// A blue spell has to change the chosen creature and leave every other
/// option alone. The same fixture must also reach the pool sweep's watcher.
fn check_blue_cast_trigger(def: &'static CardDef) {
    assert!(!prints_a_static(def));
    assert!(!REACHES_FURTHER.iter().any(|(name, _)| *name == def.name()));
    let (offenders, tally) = strays(def);
    assert!(offenders.is_empty(), "{offenders:?}");
    assert_eq!(tally.cards_watched, 1);
    assert!(tally.bystanders >= 4);

    let spell = quiet_fixture_creature(Some(baylee_cards_dsl::Color::Blue), false);
    let (mut engine, objects) = split_trigger_cast_board(def.index, spell);
    let seat = PlayerId::new(0);
    engine
        .apply(seat, PlayerAction::CastSpell { card: objects[1] })
        .unwrap();
    let (watch, chosen, _, rest) = drive_watching(&mut engine, seat);
    assert!(matches!(rest, Rest::Reached));
    let watch = watch.expect("the blue cast trigger offered multiple creatures");
    let target = chosen
        .iter()
        .find(|id| watch.offered.contains(id))
        .copied()
        .unwrap();
    let target_before = &watch.before[watch.offered.iter().position(|id| *id == target).unwrap()];
    assert!(
        !target_before.what.keywords.contains(KeywordSet::FLYING),
        "the chosen creature must gain a keyword it did not have"
    );
    assert!(
        engine
            .state()
            .object(target)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FLYING)
    );
    let mut compared = [0; 2];
    for (id, before) in watch.offered.iter().zip(&watch.before) {
        if chosen.contains(id) {
            continue;
        }
        let after = look(&engine, *id).unwrap();
        assert!(
            differences(before, &after, false).is_empty(),
            "blue-only trigger reached {}",
            whose(&engine, *id)
        );
        if !before.what.keywords.contains(KeywordSet::FLYING) {
            // An accidentally widened flying grant must still be caught.
            let mut widened = look(&engine, *id).unwrap();
            widened.what.keywords = widened.what.keywords.union(KeywordSet::FLYING);
            assert!(!differences(before, &widened, false).is_empty());
            compared[usize::from(before.controller.get())] += 1;
        }
    }
    assert!(
        compared.into_iter().all(|count| count > 0),
        "ground creatures on both sides remain adversarial bystanders"
    );
}

/// Red-only casts need no target, and the damage must reach both players'
/// ground creatures while leaving their flyers and artifacts untouched.
fn check_red_cast_trigger(def: &CardDef) {
    let spell = quiet_fixture_creature(Some(baylee_cards_dsl::Color::Red), false);
    let (mut engine, objects) = split_trigger_cast_board(def.index, spell);
    let before: Vec<_> = engine
        .state()
        .battlefield_seen()
        .map(|id| (id, look(&engine, id).unwrap()))
        .collect();
    let seat = PlayerId::new(0);
    engine
        .apply(seat, PlayerAction::CastSpell { card: objects[1] })
        .unwrap();
    let (watch, _, prompted, rest) = drive_watching(&mut engine, seat);
    assert!(matches!(rest, Rest::Reached));
    assert!(
        watch.is_none() && !prompted,
        "the red trigger has no targets"
    );
    let mut dead = [0; 2];
    let mut flyers = [0; 2];
    for (id, before) in before {
        let after = look(&engine, id).unwrap();
        let owner = usize::from(before.controller.get());
        if id == objects[0] {
            assert_eq!(after.zone, Zone::Battlefield);
            assert_eq!(after.damage, 1);
        } else if before.what.types.contains(TypeSet::CREATURE)
            && !before.what.keywords.contains(KeywordSet::FLYING)
        {
            assert_eq!(after.zone, Zone::Graveyard);
            dead[owner] += 1;
        } else {
            assert!(
                differences(&before, &after, false).is_empty(),
                "red trigger reached {}",
                whose(&engine, id)
            );
            if before.what.keywords.contains(KeywordSet::FLYING) {
                flyers[owner] += 1;
            }
        }
    }
    assert_eq!(dead, [2, 2]);
    assert_eq!(flyers, [1, 1]);
    assert_eq!(
        engine.state().object(objects[1]).unwrap().zone,
        Zone::Battlefield,
        "the red creature enters after the cast trigger resolves"
    );
}

#[test]
fn split_cast_trigger_fixture_population_keeps_targeting_and_bystander_damage_separate() {
    let population: Vec<_> = baylee_cards::all()
        .filter(|def| def.is_fully_read() && split_cast_trigger_fixture(def))
        .collect();
    assert!(
        !population.is_empty(),
        "the split cast trigger fixture population vanished"
    );
    println!(
        "split cast trigger fixture population: {}",
        population.len()
    );
    for def in population {
        check_blue_cast_trigger(def);
        check_red_cast_trigger(def);
    }
}

#[test]
fn convoke_choice_does_not_open_a_target_watch() {
    let def = baylee_cards::by_index(baylee_core::generated::index::OVERWHELM)
        .expect("Overwhelm is registered");
    let (offenders, tally) = strays(def);
    assert!(offenders.is_empty(), "{offenders:?}");
    assert_eq!(tally.watched, 0);
    assert!(tally.silent >= 1);
}
