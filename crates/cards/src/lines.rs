//! Which printed sentence each of a card's abilities came from.
//!
//! The engine carries no card text, so an ability on the stack reaches a
//! client as `AbilityRef { card, index }` and nothing else — and a client
//! that can only say "Jace's second ability" draws a stack a player cannot
//! read. What it *can* do is fetch the printed text of the printing and
//! language that player chose, and print one sentence of it; all it needs
//! is which one.
//!
//! That answer cannot be computed at runtime. It comes from reading the
//! **English** oracle text against the compiled ability list
//! (`baylee_cards_codegen::lines`), and no English oracle text exists
//! anywhere in a running game. So it is precomputed:
//! `cargo xtask codegen` writes [`generated_lines::ABILITY_LINES`] and
//! `codegen --check` is what keeps it from going stale.
//!
//! [`generated_lines::ABILITY_LINES`]: crate::generated_lines::ABILITY_LINES
//!
//! # The unit is a face
//!
//! A card's abilities are per face ([`CardDef::abilities_for_face`] — face
//! 0 falls back to the card-level list, a back face never inherits), and a
//! client renders one face's text at a time. An index into the two faces'
//! sentences joined together would point into the face nobody is reading.
//!
//! [`CardDef::abilities_for_face`]: baylee_cards_dsl::CardDef::abilities_for_face
//!
//! `AbilityRef` carries no face, and deliberately still does not: it is
//! also the handle a player's standing answer ("always say yes to this")
//! is filed under. Back faces can carry stack abilities too; their generated
//! mappings are checked alongside front faces.
//! Whoever looks a line up supplies the face it is asking about, which for
//! a stack entry is the face the source object is showing.
//!
//! # Why the sentence count travels with the index
//!
//! The index is into the **English** text; the client resolves it against
//! a *localized* one, which may be an older printing with pre-errata
//! wording or a translation that joins two lines into one. An index that
//! is merely out of range is caught by anyone; an index that is in range
//! and points one sentence off is shown to the player as precise text and
//! is worse than "+1". [`AbilityLine::of`] is what lets a client refuse
//! the whole answer when its own split came out a different length.

use baylee_cards_dsl::{AbilityDef, CopyMod, Effect, Modifier, Trigger};
use baylee_core::ids::CardIndex;

/// One face's answer: how many sentences it prints, and where each of its
/// abilities came from.
///
/// Written by `cargo xtask codegen` into [`crate::generated_lines`] — the
/// only thing that ever constructs one.
pub struct FaceLines {
    /// How many sentences this face's English oracle text is made of
    /// (`baylee_core::oracle::sentences`).
    pub sentences: u8,
    /// How many of this face's abilities can be on the stack at all — an
    /// activated, triggered, loyalty or saga-chapter ability. A static
    /// never goes on the stack, so it is not a miss when it has no
    /// sentence of its own; this is the denominator that says so.
    pub stackable: u8,
    /// Per ability of this face, in `abilities_for_face` order: which
    /// sentence it came from. `None` for an ability that is not a stack
    /// entry, and for one no sentence fits — a keyword-printed evoke trigger
    /// has no sentence of its own to point at.
    pub lines: &'static [Option<u8>],
    /// Per mode this face offers, in `SpellMode` order: which printed
    /// sentence the mode is.
    ///
    /// A mode is not an ability and has no row in `lines`: the whole
    /// ability is one sentence or one block of them, and what a player
    /// picks between are the sentences *inside* it. The engine names one
    /// as `CastModeKind::Mode(i)` and says nothing else about it, so
    /// without this a chooser can only offer two numbers.
    ///
    /// Both kinds of modal ability, which [`face_modes`] is the reading
    /// of: a modal **spell** (Cyclonic Rift's overload) and a modal
    /// **trigger** (Charming Prince's "choose one" on entering). Reading
    /// the spell alone is how every one of the pool's six modal triggers
    /// arrived here with no row — see #54.
    ///
    /// Empty for a face with no modal ability, and `None` per mode whose
    /// printing `baylee_cards_codegen::lines::map_modes` could not read
    /// whole — including, by construction, the effect-less mode a player
    /// declines "choose up to one" with, which a card prints nowhere.
    pub modes: &'static [Option<u8>],
    /// Per alternative cost of this face, in `alternative_costs` order:
    /// which printed sentence states it.
    ///
    /// The twin of `modes` for `CastModeKind::Alternative(i)` — "Evoke—Exile
    /// a white card from your hand" rather than "Alternative cost". An
    /// alternative cost is not an ability either; it is a field on the face.
    pub alternatives: &'static [Option<u8>],
}

/// Where one ability's text is, and how long the text it indexes is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AbilityLine {
    /// 0-based index into the face's sentences.
    pub line: u8,
    /// How many sentences the English text has. A client whose own split
    /// of the localized text yields a different number must not use
    /// `line` — see the module docs.
    pub of: u8,
}

/// Which printed sentence an ability came from, if it is known.
///
/// Every bound is checked here, so a caller may pass anything: a retired
/// card index, a face a card does not have, and the reserved ability
/// indices that count down from `u32::MAX` (`AbilityRef::SPELL`,
/// `ENTERS`, …) all answer `None` rather than panicking. A stack entry is
/// projected for every view of every frame; a lookup that could panic
/// there would take the game down over a cosmetic label.
#[must_use]
pub fn ability_line(card: CardIndex, face: usize, index: u32) -> Option<AbilityLine> {
    let face = crate::generated_lines::ABILITY_LINES
        .get(card.get() as usize)?
        .get(face)?;
    let line = (*face.lines.get(usize::try_from(index).ok()?)?)?;
    Some(AbilityLine {
        line,
        of: face.sentences,
    })
}

/// The modes one face offers, whichever kind of modal ability offers them.
///
/// Both variants, and that is the whole of the fix this function exists
/// for. [`baylee_cards_dsl::AbilityDef::ModalTriggered`] is `ModalSpell`'s
/// forgotten twin — the same shape as `Activated`/`ActivatedConditional`,
/// the same kind of miss — and reading only the spell left every modal
/// *trigger* in the pool with an empty [`FaceLines::modes`] row — six
/// cards, whose chooser drew "Mode 1 / Mode 2" over a card that prints the
/// sentences: Charming Prince; Aether Channeler; Ertai Resurrected;
/// Primaris Eliminator; and Inspirit, Flagship
/// Vessel. Nothing said so, because an empty row is also what a card with
/// no modal ability at all has. See #54.
///
/// It takes the **first** modal ability's modes and is right to, but only
/// because a lint says so. `CastModeKind::Mode(i)` names a mode and not
/// the ability it belongs to — the engine's `ChooseCastMode` carries an
/// `ObjectId` and nothing else — so a face whose modal abilities offered
/// *different* modes could not be labelled at all, whatever this table
/// held. `a_face_offers_one_set_of_modes` keeps that restriction true as
/// cards are added. Choices made during resolution are not top-level modes.
///
/// It lives here rather than in `xtask` because both ends need the same
/// reading: the walk that *writes* the table, and the tests that hold the
/// table against the pool. Two spellings of it is how the first one went
/// unnoticed.
#[must_use]
pub fn face_modes(
    abilities: &[baylee_cards_dsl::AbilityDef],
) -> &'static [baylee_cards_dsl::SpellMode] {
    use baylee_cards_dsl::AbilityDef;

    abilities
        .iter()
        .find_map(|a| match a {
            AbilityDef::ModalSpell { modes, .. }
            | AbilityDef::Modal { modes, .. }
            | AbilityDef::ModalTriggered { modes, .. }
            | AbilityDef::ModalActivated { modes, .. } => Some(*modes),
            _ => None,
        })
        .unwrap_or(&[])
}

/// Which printed sentence one **mode** is, if it is known.
///
/// The twin of [`ability_line`] for `CastModeKind::Mode(i)`, and every
/// bound is checked here for the same reason: a cast chooser builds its
/// rows from whatever the engine has just offered, so a card that has
/// since changed face, a mode index from a pool the client does not have,
/// and a card with no modal ability at all must all answer `None` rather
/// than take the game down over a label.
///
/// A mode of a modal **trigger** is asked for through here too — the
/// engine asks both with one `Pending::ChooseCastMode` — which is what
/// [`face_modes`] is the reading of.
///
/// The face is **0** for every caller there is today — `cast_wizard` reads
/// `def.abilities_for_face(0)` when it enumerates modes, and every modal
/// trigger in the pool is on a front face — but it is asked for rather
/// than assumed, because that is a fact about the callers and not about
/// this table.
#[must_use]
pub fn mode_line(card: CardIndex, face: usize, mode: usize) -> Option<AbilityLine> {
    let face = crate::generated_lines::ABILITY_LINES
        .get(card.get() as usize)?
        .get(face)?;
    let line = (*face.modes.get(mode)?)?;
    Some(AbilityLine {
        line,
        of: face.sentences,
    })
}

/// A modal ability whose choice is printed **inside** one sentence, and the
/// words of that sentence each mode is.
///
/// Inspirit prints "put your choice of a +1/+1 counter or two charge
/// counters" and Tireless Provisioner
/// "create a Food token or a Treasure token": one sentence carrying every
/// mode, so no mode *is* a sentence and [`mode_line`] rightly has nothing to
/// say. A chooser that had only that drew "Mode 1" and "Mode 2" (#319) — two
/// numbers on a card the player may never have seen.
///
/// What a row can say instead is the card's own words for the option, and
/// only those: every entry is a verbatim slice of the English Oracle sentence
/// the ability was printed as, which
/// `tests::every_inline_mode_is_printed_in_its_own_sentence` holds against
/// the compiled Oracle, so a reworded card or a typo here stops a build
/// rather than drawing a sentence the card never said. English, because that
/// is the only text this table can be checked against — the catalog can say
/// what a sentence is in German, not where inside it the choice sits — and
/// English is what a row falls back to whenever the player's language has
/// nothing to offer.
///
/// Hand-written, and the list is closed from the other side too:
/// `tests::every_mode_and_alternative_cost_knows_its_printed_sentence` names
/// every modal ability with a mode that knows no sentence, and each must be
/// here.
pub struct InlineModes {
    /// The card.
    pub card: CardIndex,
    /// The face the modal ability is on.
    pub face: u8,
    /// Per mode, in `SpellMode` order: the words that mode is.
    pub words: &'static [&'static str],
}

/// Every modal ability in the pool whose modes are printed inside one
/// sentence. See [`InlineModes`].
pub static MODES_PRINTED_INLINE: &[InlineModes] = &[
    InlineModes {
        card: baylee_core::generated::index::PRIMAL_CLAY,
        face: 0,
        words: &[
            "3/3 artifact creature",
            "2/2 artifact creature with flying",
            "1/6 Wall artifact creature with defender",
        ],
    },
    InlineModes {
        card: baylee_core::generated::index::URBORG,
        face: 0,
        words: &["first strike", "swampwalk"],
    },
    InlineModes {
        card: baylee_core::generated::index::URZA_S_AVENGER,
        face: 0,
        words: &["banding", "flying", "first strike", "trample"],
    },
    InlineModes {
        card: baylee_core::generated::index::GABRIEL_ANGELFIRE,
        face: 0,
        words: &["flying", "first strike", "trample", "rampage 3"],
    },
    InlineModes {
        card: baylee_core::generated::index::INSPIRIT_FLAGSHIP_VESSEL,
        face: 0,
        words: &["a +1/+1 counter", "two charge counters"],
    },
    InlineModes {
        card: baylee_core::generated::index::TIRELESS_PROVISIONER,
        face: 0,
        words: &["a Food token", "a Treasure token"],
    },
    InlineModes {
        card: baylee_core::generated::index::BOOT_NIPPER,
        face: 0,
        words: &["a deathtouch counter", "a lifelink counter"],
    },
    InlineModes {
        card: baylee_core::generated::index::FEROCIOUS_TIGORILLA,
        face: 0,
        words: &["a trample counter", "a menace counter"],
    },
    InlineModes {
        card: baylee_core::generated::index::FLYCATCHER_GIRAFFID,
        face: 0,
        words: &["a vigilance counter", "a reach counter"],
    },
    InlineModes {
        card: baylee_core::generated::index::HELICA_GLIDER,
        face: 0,
        words: &["a flying counter", "a first strike counter"],
    },
    InlineModes {
        card: baylee_core::generated::index::WINGFOLD_PTERON,
        face: 0,
        words: &["a flying counter", "a hexproof counter"],
    },
];

/// Choices made during resolution, separate from announcement-time modes.
pub static RESOLUTION_CHOICES_PRINTED_INLINE: &[InlineModes] = &[
    InlineModes {
        card: baylee_core::generated::index::DEREVI_EMPYRIAL_TACTICIAN,
        face: 0,
        words: &["tap", "untap"],
    },
    InlineModes {
        card: baylee_core::generated::index::AVATAR_OF_DISCORD,
        face: 0,
        words: &["discard two cards", "sacrifice it"],
    },
    InlineModes {
        card: baylee_core::generated::index::MAGMATIC_SPRINTER,
        face: 0,
        words: &[
            "remove two oil counters",
            "return this creature to its owner's hand",
        ],
    },
    InlineModes {
        card: baylee_core::generated::index::PILLAGING_HORDE,
        face: 0,
        words: &["discard a card at random", "sacrifice it"],
    },
    InlineModes {
        card: baylee_core::generated::index::PLAGUE_BOILER,
        face: 0,
        words: &["Put a plague counter", "remove a plague counter"],
    },
];

/// Names for resolution choices whose finite options are implicit in Oracle.
/// These are rule-defined names, rather than verbatim printed sentence slices.
static RESOLUTION_CHOICE_NAMES: &[InlineModes] = &[
    InlineModes {
        card: baylee_core::generated::index::UNSTABLE_FRONTIER,
        face: 0,
        words: &["Plains", "Island", "Swamp", "Mountain", "Forest"],
    },
    InlineModes {
        card: baylee_core::generated::index::GRIMDANCER,
        face: 0,
        words: &[
            "Menace and deathtouch",
            "Menace and lifelink",
            "Deathtouch and lifelink",
        ],
    },
];

/// English words for an inline mode or a named resolution choice.
/// Printed fragments use [`InlineModes`]; implicit options use rule-defined names.
///
/// Bound-checked like [`mode_line`]: an unknown card, face or mode answers
/// `None`.
#[must_use]
pub fn inline_mode_words(card: CardIndex, face: usize, mode: usize) -> Option<&'static str> {
    MODES_PRINTED_INLINE
        .iter()
        .chain(RESOLUTION_CHOICES_PRINTED_INLINE)
        .chain(RESOLUTION_CHOICE_NAMES)
        .find(|entry| entry.card == card && usize::from(entry.face) == face)
        .map_or_else(
            || {
                draw_kind_words(card, face)
                    .get(mode)
                    .copied()
                    .or_else(|| odd_or_even(card, face, mode))
                    .or_else(|| players_choice_labels(card, face)?.get(mode).copied())
            },
            |entry| entry.words.get(mode).copied(),
        )
}

/// Whether a mode is the choice of none: "choose up to one" as a trigger is
/// put on the stack (CR 700.2b). No card prints a sentence for it.
#[must_use]
pub fn mode_is_none(card: CardIndex, face: usize, mode: usize) -> bool {
    crate::by_index(card)
        .and_then(|def| face_modes(def.abilities_for_face(face)).get(mode))
        .is_some_and(|mode| mode.effects.is_empty())
}

/// "Choose odd or even" (CR 608.2d) names its options by the quality each of
/// the two sentences it chooses between looks for.
fn odd_or_even(card: CardIndex, face: usize, mode: usize) -> Option<&'static str> {
    use baylee_cards_dsl::{AbilityDef, Effect};
    let mut odd = None;
    for ability in crate::by_index(card)?.abilities_for_face(face) {
        let (AbilityDef::Spell { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }) = ability
        else {
            continue;
        };
        Effect::walk(effects, &mut 0, &mut |effect| {
            if let Effect::ChooseOne { choices } = effect
                && let Some(
                    Effect::DestroyAll { filter, .. }
                    | Effect::ExileAll { filter, .. }
                    | Effect::ReturnAllToHand { filter, .. },
                ) = choices.get(mode)
            {
                odd = filter.mana_value_parity();
            }
        });
    }
    odd.map(|odd| if odd { "odd" } else { "even" })
}

/// "Choose land or nonland", said of any card whose draw replacement asks it.
fn draw_kind_words(card: CardIndex, face: usize) -> &'static [&'static str] {
    use baylee_cards_dsl::{DrawInstead, ReplacementRule};
    let asks = crate::by_index(card).is_some_and(|def| {
        def.abilities_for_face(face).iter().any(|ability| {
            matches!(
                ability,
                AbilityDef::Replacement(ReplacementRule::DrawInstead {
                    instead: DrawInstead::RevealUntilKind { .. },
                    ..
                })
            )
        })
    });
    if asks { &["land", "nonland"] } else { &[] }
}

/// What `card` calls the options of the choice its players make as it
/// resolves ([`Effect::PlayersChooseMode`]). `None` for a face with two
/// different ones, or with modes of its own: the question names only the card.
fn players_choice_labels(card: CardIndex, face: usize) -> Option<&'static [&'static str]> {
    let mut found: Option<&'static [&'static str]> = None;
    let mut several = false;
    for ability in crate::by_index(card)?.abilities_for_face(face) {
        let effects = match ability {
            AbilityDef::Spell { effects, .. }
            | AbilityDef::Triggered { effects, .. }
            | AbilityDef::Activated { effects, .. }
            | AbilityDef::ActivatedConditional { effects, .. }
            | AbilityDef::SagaChapter { effects, .. }
            | AbilityDef::Loyalty { effects, .. } => *effects,
            AbilityDef::ModalSpell { .. }
            | AbilityDef::Modal { .. }
            | AbilityDef::ModalTriggered { .. }
            | AbilityDef::ModalActivated { .. } => return None,
            _ => continue,
        };
        Effect::walk(effects, &mut 0, &mut |effect| {
            if let Effect::PlayersChooseMode(choice) = effect {
                several |= found.is_some_and(|labels| labels != choice.labels);
                found = Some(choice.labels);
            }
        });
    }
    found.filter(|_| !several)
}

/// Which printed sentence one **alternative cost** is stated by, if it is
/// known.
///
/// The twin of [`mode_line`] for `CastModeKind::Alternative(i)`. A face's
/// `alternative_costs` is what the index counts, in printed order.
#[must_use]
pub fn alternative_line(card: CardIndex, face: usize, alt: usize) -> Option<AbilityLine> {
    let face = crate::generated_lines::ABILITY_LINES
        .get(card.get() as usize)?
        .get(face)?;
    let line = (*face.alternatives.get(alt)?)?;
    Some(AbilityLine {
        line,
        of: face.sentences,
    })
}

/// Which of the three ways a card writes an activated ability it grants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GrantDoor {
    /// The ability is a static whose modifier is the grant: Chromatic
    /// Lantern's lands, Great Divide Guide's.
    Static,
    /// An effect the ability resolves creates the grant: Urza's Saga's
    /// chapters, Spawning Pool's `{1}{B}:`.
    Effect,
    /// A copy clause gives it to the copy (CR 707.9a): Machine God's
    /// Effigy's `…except it has "{T}: Add {U}."`.
    Copy,
}

/// Every `Modifier::GrantActivated` one ability writes, and through which
/// door.
///
/// The one walk over the three doors, for the pool lint that holds a
/// granted ability to CR 605.1 and for [`grant_home`], which a view asks
/// whose sentence a grant is. Two walks would be a grant the lint checks
/// and the view cannot find, or the other way round. `seen` counts the
/// effects read, which is what makes a door that reports nought news
/// rather than silence (`Effect::walk`).
///
/// Every variant is matched by name, so a new kind of ability is a compile
/// error here and not a door this walk quietly never opens.
pub fn grants_in(
    ability: &'static AbilityDef,
    seen: &mut usize,
) -> Vec<(GrantDoor, &'static Modifier)> {
    grants_matching(ability, seen, |m| {
        matches!(
            m,
            Modifier::GrantActivated { .. }
                | Modifier::GrantsEncoreManaCost
                | Modifier::GrantsEmbalmManaCost
        )
    })
}

/// Whether `modifier` gives the object it applies to a triggered ability:
/// Sheltered by Ghosts' ward, a class level's trigger, Legolas's.
#[must_use]
pub const fn grants_a_trigger(modifier: &Modifier) -> bool {
    matches!(
        modifier,
        Modifier::GrantTriggered { .. }
            | Modifier::GrantTriggeredUpToOne { .. }
            | Modifier::GrantTriggeredDefinition(_)
    )
}

/// [`grants_in`]'s walk over the three doors, for the grants `is_grant`
/// accepts: every one `ability` writes, and through which door.
///
/// The walk is one and the question is the caller's, so a granted
/// *triggered* ability ([`grants_a_trigger`]) is found through the same
/// doors as a granted activated one, and a door added for one is a door
/// for both.
pub fn grants_matching(
    ability: &'static AbilityDef,
    seen: &mut usize,
    is_grant: impl Fn(&Modifier) -> bool,
) -> Vec<(GrantDoor, &'static Modifier)> {
    let mut found = Vec::new();
    let lists: Vec<&'static [Effect]> = match ability {
        AbilityDef::Static(rule) => {
            if is_grant(&rule.modifier) {
                found.push((GrantDoor::Static, &rule.modifier));
            }
            Vec::new()
        }
        AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } => {
            for m in *mods {
                if let CopyMod::Grant(modifier) = m
                    && is_grant(modifier)
                {
                    found.push((GrantDoor::Copy, *modifier));
                }
            }
            Vec::new()
        }
        AbilityDef::Spell { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::SagaChapter { effects, .. }
        | AbilityDef::Loyalty { effects, .. } => vec![*effects],
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. }
        | AbilityDef::ModalActivated { modes, .. } => modes.iter().map(|m| m.effects).collect(),
        // Nothing here resolves through an effect list a card wrote: a
        // keyword the engine synthesises, a cost, a replacement, a choice
        // made as the permanent enters.
        AbilityDef::Unimplemented
        | AbilityDef::StartYourEngines
        | AbilityDef::Ward { .. }
        | AbilityDef::WardWaterbend { .. }
        | AbilityDef::Toxic { .. }
        | AbilityDef::Prepared { .. }
        | AbilityDef::Echo { .. }
        | AbilityDef::Unearth { .. }
        | AbilityDef::Encore { .. }
        | AbilityDef::Splice { .. }
        | AbilityDef::Awaken { .. }
        | AbilityDef::Champion { .. }
        | AbilityDef::Replacement(_)
        | AbilityDef::PerExtraTargetCost(_)
        | AbilityDef::Suspend { .. } => Vec::new(),
    };
    for effects in lists {
        Effect::walk(effects, seen, &mut |effect| {
            if let Effect::CreateContinuousEffect { modifier, .. } = effect
                && is_grant(modifier)
            {
                found.push((GrantDoor::Effect, modifier));
            }
        });
    }
    found
}

/// Which of `abilities` writes `grant`: the index of the first whose
/// [`grants_in`] holds a modifier **equal** to it.
///
/// By value, and never by where the modifier lives in memory: two cards
/// that write the same grant share one constant, in release more than in
/// debug, so an address says nothing about which card wrote it
/// (`docs/card-identity.md`). Equal values on two cards are not a problem,
/// because the caller asks of one grantor's own list; equal values twice on
/// one face would be, and `every_grant_is_found_on_its_own_face` holds
/// that the pool has none.
///
/// `None` where no ability of the list writes it, and that is the answer
/// to pass on: a grant whose sentence is not found draws no sentence. It
/// is never the nearest one.
#[must_use]
pub fn grant_home(abilities: &'static [AbilityDef], grant: &Modifier) -> Option<usize> {
    abilities
        .iter()
        .position(|ability| {
            grants_in(ability, &mut 0)
                .iter()
                .any(|(_, found)| *found == grant)
        })
        .or_else(|| {
            abilities.iter().position(
                |ability| matches!(ability, AbilityDef::Static(rule) if &rule.modifier == grant),
            )
        })
        .or_else(|| {
            let Modifier::GrantActivatedDefinition(given) = grant else {
                return None;
            };
            abilities
                .iter()
                .position(|ability| ability_given(ability) == Some(*given))
        })
}

/// The activated ability `ability` gives to the one card it found ("That card
/// gains '…'", [`Effect::ModifyEvent`]). `None` for one that gives nothing.
#[must_use]
pub fn ability_given(ability: &'static AbilityDef) -> Option<&'static AbilityDef> {
    let (AbilityDef::Spell { effects, .. }
    | AbilityDef::Triggered { effects, .. }
    | AbilityDef::Activated { effects, .. }
    | AbilityDef::ActivatedConditional { effects, .. }) = ability
    else {
        return None;
    };
    let mut given = None;
    Effect::walk(effects, &mut 0, &mut |effect| {
        if let Effect::ModifyEvent {
            modifier: Modifier::GrantActivatedDefinition(definition),
            ..
        } = effect
        {
            given.get_or_insert(*definition);
        }
    });
    given
}

/// The sentence of `card`'s `face` that gives a permanent ward, for the ward
/// trigger that permanent puts on the stack (owner's QA 06.12.2026, #17).
///
/// Ward a card grants ("Enchanted creature gets +1/+0 and has lifelink and
/// ward {2}.") is a `Modifier::GrantTriggered` whose trigger is
/// `Trigger::Ward`, and its trigger goes on the stack as a synthetic ability
/// of the permanent that has it, which prints nothing about ward. The table
/// above has no line for a static that grants a *triggered* ability (only
/// the activated ones are placed, `LineShape::Grant`), so the line is read
/// off the compiled English Oracle instead: the one sentence that says
/// "ward" as a word, leaving out the face's own ward line, which the table
/// does place (Bronze Guardian prints `Ward {2}` and gives other artifacts
/// ward: two sentences say the word, and the second is the grant). Its own
/// is a keyword (`AbilityDef::Ward`) or, for ward with a cost that is not
/// mana ("Ward—Pay 2 life"), a printed trigger on `Trigger::Ward`.
///
/// Claimed only where nothing else could be meant: the face grants ward and
/// no other triggered ability (which of two granting sentences a trigger
/// came from is not something a sentence's words say), and exactly one of
/// its other sentences says the word. Everything else is `None`, and a
/// client then draws no sentence rather than a neighbour's.
/// `ward_grants_name_their_one_sentence` holds the pool to it and names the
/// faces it refuses.
#[must_use]
pub fn ward_grant_line(card: CardIndex, face: usize) -> Option<AbilityLine> {
    let def = crate::by_index(card)?;
    let abilities = def.abilities_for_face(face);
    let own: Vec<u8> = abilities
        .iter()
        .enumerate()
        .filter(|(_, ability)| {
            matches!(
                ability,
                AbilityDef::Ward { .. }
                    | AbilityDef::WardWaterbend { .. }
                    | AbilityDef::Triggered {
                        trigger: Trigger::Ward,
                        ..
                    }
            )
        })
        .filter_map(|(index, _)| ability_line(card, face, u32::try_from(index).ok()?))
        .map(|at| at.line)
        .collect();
    let mut ward = false;
    for ability in abilities {
        for (_, grant) in grants_matching(ability, &mut 0, grants_a_trigger) {
            if matches!(
                grant,
                Modifier::GrantTriggered {
                    trigger: Trigger::Ward,
                    ..
                }
            ) {
                ward = true;
            } else {
                return None;
            }
        }
    }
    if !ward {
        return None;
    }
    let oracle = crate::oracle::face(card, face)?;
    let of = u8::try_from(baylee_core::oracle::sentence_count(oracle)).ok()?;
    let mut saying =
        baylee_core::oracle::sentences(oracle)
            .enumerate()
            .filter(|(line, sentence)| {
                u8::try_from(*line).is_ok_and(|line| !own.contains(&line)) && says_ward(sentence)
            });
    let (line, _) = saying.next()?;
    if saying.next().is_some() {
        return None;
    }
    Some(AbilityLine {
        line: u8::try_from(line).ok()?,
        of,
    })
}

/// Whether `sentence` says "ward" as a word: "ward {2}", "Ward—Pay 3 life",
/// never "toward", "reward" or "Warden".
fn says_ward(sentence: &str) -> bool {
    let lower = sentence.to_lowercase();
    lower.match_indices("ward").any(|(at, word)| {
        let before = lower[..at].chars().next_back();
        let after = lower[at + word.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated_lines::ABILITY_LINES;

    /// A card file's order need not be the card's, and cannot be changed
    /// once games are stored: an input names an index into it. So the table
    /// is what must point each ability at its own sentence. Masticore's
    /// regeneration read "deals 1 damage", and a player who pressed it for
    /// the damage got no target.
    #[test]
    fn an_ability_listed_out_of_printed_order_reads_its_own_sentence() {
        for (name, index, words) in [
            ("Masticore", 1, "Regenerate this creature"),
            ("Masticore", 2, "deals 1 damage"),
            ("Lead Pipe", 0, "Equip {2}"),
            ("Lead Pipe", 3, "Sacrifice this Equipment"),
            ("Undead Gladiator", 0, "Cycling"),
            ("Undead Gladiator", 1, "Return this card"),
            ("Thaumatog", 0, "Sacrifice an enchantment"),
            ("Thaumatog", 1, "Sacrifice a land"),
            ("Smokestack", 0, "that player sacrifices"),
            ("Smokestack", 1, "you may put a soot counter"),
            ("Tidal Control", 0, "Cumulative upkeep"),
            ("Tidal Control", 1, "Counter target red or green spell"),
            ("Plaza of Heroes", 3, "among legendary permanents"),
        ] {
            let card = crate::all()
                .find(|def| def.name() == name)
                .unwrap_or_else(|| panic!("{name} is in the pool"))
                .index;
            let line = ability_line(card, 0, index).expect("it has a sentence");
            let sentence = crate::oracle::sentence(card, 0, line.line).expect("a printed line");
            assert!(
                sentence.contains(words),
                "{name} ability {index} reads {sentence:?}"
            );
        }
    }

    /// Every bound is the lookup's own, because a stack entry is projected
    /// for every view of every frame and the four things a caller can get
    /// wrong are all ordinary: a retired card, a face the card does not
    /// have, an ability list shorter than the index, and the reserved
    /// indices that count down from `u32::MAX` — which are not abilities
    /// at all and are the *common* case, since every spell on the stack
    /// arrives as one.
    #[test]
    fn a_lookup_out_of_any_bound_answers_nothing_rather_than_panicking() {
        let jace = crate::all()
            .find(|def| def.name() == "Jace, the Mind Sculptor")
            .expect("the pool has Jace");
        assert_eq!(
            ability_line(jace.index, 0, 0),
            Some(AbilityLine { line: 0, of: 4 })
        );
        assert_eq!(
            ability_line(jace.index, 0, baylee_core::ids::AbilityRef::SPELL),
            None
        );
        assert_eq!(ability_line(jace.index, 0, 4), None, "one past his last");
        assert_eq!(ability_line(jace.index, 1, 0), None, "he has one face");
        assert_eq!(ability_line(CardIndex::new(u32::MAX), 0, 0), None);
    }

    /// The floor, counted in **abilities**.
    ///
    /// Faces are the wrong unit: a face with four abilities and a face
    /// with one count the same, and the feature is about abilities. The
    /// number is a floor rather than an equality because the pool grows
    /// and a card that reads cleanly should not have to be added here —
    /// but it may not *fall*, which is what a regression in
    /// `baylee_cards_codegen::lines` would look like.
    ///
    /// Both halves are bounded. Without the second, the mapper could
    /// answer the first by simply deciding fewer abilities are stack
    /// entries at all.
    ///
    /// **A mana ability is placed and is not counted here.** It does not
    /// use the stack (CR 605.1), so [`FaceLines::stackable`] has never
    /// included one — and the table places one anyway now, for the ability
    /// sheet to draw the card's own sentence on a mana row. Adding those to
    /// `mapped` would make the ratio climb on its own, which is exactly the
    /// drift that hides a regression, so the walk asks the registry which
    /// abilities are mana and counts them separately.
    /// Echo goes on the stack (CR 702.30a), and its keyword line is the only
    /// thing that can say on the stack what it costs: every one of them has
    /// to know that line, and that line has to print the cost.
    #[test]
    fn every_echo_knows_the_line_that_prints_its_cost() {
        let mut echoes = 0usize;
        for def in crate::generated::BY_INDEX.iter().flatten() {
            for face in 0..def.faces.len() {
                for (index, ability) in def.abilities_for_face(face).iter().enumerate() {
                    let baylee_cards_dsl::AbilityDef::Echo { cost } = ability else {
                        continue;
                    };
                    echoes += 1;
                    let index = u32::try_from(index).expect("a short list");
                    let line = ability_line(def.index, face, index)
                        .unwrap_or_else(|| panic!("{} has no echo line", def.name()));
                    let sentence = crate::oracle::sentence(def.index, face, line.line)
                        .unwrap_or_else(|| panic!("{} points past its text", def.name()));
                    assert!(
                        sentence.starts_with(&format!("Echo {cost}")),
                        "{}: {sentence}",
                        def.name()
                    );
                }
            }
        }
        assert!(echoes >= 34, "the pool prints {echoes} echoes; it had 34");
    }

    /// A delayed trigger a card lists has to be where its spell says, on the
    /// card's own face and with a sentence of its own: that is all listing it
    /// is for.
    #[test]
    fn every_printed_delayed_ability_is_a_trigger_with_a_sentence() {
        use baylee_cards_dsl::{AbilityDef, Effect};
        let mut seen = 0usize;
        for def in crate::generated::BY_INDEX.iter().flatten() {
            for face in 0..def.faces.len() {
                let abilities = def.abilities_for_face(face);
                for ability in abilities {
                    let AbilityDef::Spell { effects, .. } = ability else {
                        continue;
                    };
                    for effect in *effects {
                        let Effect::AtNextUpkeepPrinted { ability } = effect else {
                            continue;
                        };
                        seen += 1;
                        assert!(
                            matches!(
                                abilities.get(*ability as usize),
                                Some(AbilityDef::Triggered { .. })
                            ),
                            "{}: ability {ability} is no trigger",
                            def.name()
                        );
                        assert!(
                            ability_line(def.index, face, *ability).is_some(),
                            "{}: ability {ability} has no sentence",
                            def.name()
                        );
                    }
                }
            }
        }
        assert!(seen >= 1, "Pact of Negation prints one");
    }

    #[test]
    fn nearly_every_stack_ability_knows_its_printed_sentence() {
        // A static or a copy clause that grants an ability is placed too
        // (#212), and is no more a stack entry than a mana ability is: it
        // is counted apart for the same reason.
        let grants_on_no_stack = |ability: &'static baylee_cards_dsl::AbilityDef| {
            grants_in(ability, &mut 0)
                .iter()
                .any(|(door, _)| *door != GrantDoor::Effect)
        };
        let mut stackable = 0usize;
        let mut mapped = 0usize;
        let mut mana = 0usize;
        let mut grants = 0usize;
        for (def, card) in crate::generated::BY_INDEX.iter().zip(ABILITY_LINES) {
            for (face, lines) in card.iter().enumerate() {
                stackable += lines.stackable as usize;
                let abilities = def.map_or(&[][..], |def| def.abilities_for_face(face));
                for (at, line) in lines.lines.iter().enumerate() {
                    if line.is_none() {
                        continue;
                    }
                    if abilities.get(at).is_some_and(is_mana_ability) {
                        mana += 1;
                    } else if abilities.get(at).is_some_and(grants_on_no_stack) {
                        grants += 1;
                    } else {
                        mapped += 1;
                    }
                }
            }
        }
        assert!(
            stackable >= 327,
            "the pool offers only {stackable} stack-capable abilities; it had 327"
        );
        assert!(
            mapped >= 318,
            "{mapped} of {stackable} stack abilities know their sentence; 318 did"
        );
        assert!(
            mana >= 400,
            "{mana} mana abilities know their printed sentence"
        );
        assert!(
            grants >= 6,
            "{grants} statics and copy clauses know the sentence that grants \
             their ability; six did (#212)"
        );
    }

    /// Every grant the pool writes is found again on its own face, and the
    /// face has a sentence for it (#212).
    ///
    /// A view answers "whose sentence is this granted ability" with
    /// [`grant_home`], by value, so two things have to be true of the pool
    /// for its answer to be the right sentence. Both are asserted for every
    /// grant [`grants_in`] finds: `grant_home` lands on the ability that
    /// wrote it, which fails if one face writes an equal grant twice (the
    /// first would answer for both), and the table has a line there, which
    /// a static or a copy clause did not before codegen's `LineShape::Grant`.
    ///
    /// The floor is the grantors this was written against, one card each:
    /// Chromatic Lantern, Machine God's Effigy, Wrenn and Realmbreaker,
    /// Urza's Saga (two chapters), Forgotten Monument, Spawning Pool,
    /// Wandering Fumarole, Enduring Vitality, Great Divide Guide.
    #[test]
    fn every_grant_is_found_on_its_own_face() {
        let mut grantors = 0usize;
        let mut grants = 0usize;
        let mut seen = 0usize;
        let mut wrong = Vec::new();
        for (def, card) in crate::generated::BY_INDEX.iter().zip(ABILITY_LINES) {
            let Some(def) = def else { continue };
            let before = grants;
            for (face, lines) in card.iter().enumerate() {
                let abilities = def.abilities_for_face(face);
                for (at, ability) in abilities.iter().enumerate() {
                    for (door, grant) in grants_in(ability, &mut seen) {
                        grants += 1;
                        let home = grant_home(abilities, grant);
                        if home != Some(at) {
                            wrong.push(format!(
                                "{} face {face}: the {door:?} grant of ability {at} is found at {home:?}",
                                def.name()
                            ));
                        }
                        if lines.lines.get(at).copied().flatten().is_none() {
                            wrong.push(format!(
                                "{} face {face}: ability {at} grants through {door:?} and has no line",
                                def.name()
                            ));
                        }
                    }
                }
            }
            grantors += usize::from(grants > before);
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(
            grantors >= 9,
            "{grantors} cards write {grants} grants over {seen} effects read; nine cards did"
        );
    }

    /// The lookup is exact: a grant no ability of the list writes has no
    /// home, even beside one that differs only in what it costs.
    ///
    /// The counter-test to the walk above, which could pass with a lookup
    /// that answered the first grant of a face for anything at all.
    #[test]
    fn a_grant_nobody_wrote_has_no_home() {
        let lantern = crate::all()
            .find(|def| def.name() == "Chromatic Lantern")
            .expect("the Lantern is in the pool");
        let abilities = lantern.abilities_for_face(0);
        let written = grants_in(&abilities[0], &mut 0)[0].1;
        assert_eq!(grant_home(abilities, written), Some(0));
        let Modifier::GrantActivated {
            effects,
            mana_ability,
            ..
        } = *written
        else {
            panic!("the Lantern grants an activated ability");
        };
        let dearer = Modifier::GrantActivated {
            cost: baylee_cards_dsl::Cost {
                mana: baylee_core::mana::ManaCost::parse("{1}"),
                ..baylee_cards_dsl::Cost::TAP
            },
            effects,
            mana_ability,
        };
        assert_eq!(grant_home(abilities, &dearer), None);
    }

    /// Every face that grants ward names its one sentence that says so
    /// (#17), and a face that grants another trigger beside it names none.
    ///
    /// Swept over the pool because the answer is read off words: a card
    /// whose ward sentence also said "toward", or whose name said "Ward",
    /// would have two and answer nothing, and only the pool says whether one
    /// does. Seven of the faces print ward as well as granting it (Bronze
    /// Guardian, Giant Ankheg, Hexing Squelcher), which is why the face's
    /// own keyword line is left out. The two refused grant another trigger
    /// beside ward, so a granted trigger of theirs could be either: Combat
    /// Research in a sentence of its own, Cultist of the Absolute in the
    /// same one. They are named, so a third stops the test rather than
    /// joining them. The floor and ceiling are the faces this was written
    /// against (44 named), so a reader that answered for nothing or for
    /// everything fails as loudly as one that answered wrong.
    #[test]
    fn ward_grants_name_their_one_sentence() {
        let mut named = 0usize;
        let mut refused = Vec::new();
        let mut wrong = Vec::new();
        for (def, card) in crate::generated::BY_INDEX.iter().zip(ABILITY_LINES) {
            let Some(def) = def else { continue };
            for face in 0..card.len() {
                let grants: Vec<&Modifier> = def
                    .abilities_for_face(face)
                    .iter()
                    .flat_map(|ability| grants_matching(ability, &mut 0, grants_a_trigger))
                    .map(|(_, grant)| grant)
                    .collect();
                let ward = grants.iter().any(|grant| {
                    matches!(
                        grant,
                        Modifier::GrantTriggered {
                            trigger: Trigger::Ward,
                            ..
                        }
                    )
                });
                let line = ward_grant_line(def.index, face);
                match line {
                    Some(at) => {
                        let sentence = crate::oracle::sentence(def.index, face, at.line)
                            .expect("the line is a sentence of the face");
                        if !ward || !sentence.to_lowercase().contains("ward") {
                            wrong.push(format!("{} face {face}: {sentence:?}", def.name()));
                        }
                        named += 1;
                    }
                    None if ward => refused.push(format!("{} face {face}", def.name())),
                    None => {}
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        refused.sort();
        assert_eq!(
            refused,
            ["Combat Research face 0", "Cultist of the Absolute face 0"],
            "faces that grant ward and name no sentence"
        );
        assert!(
            (40..=60).contains(&named),
            "{named} faces name the sentence that grants them ward; 44 did"
        );
        let sheltered = crate::all()
            .find(|def| def.name() == "Sheltered by Ghosts")
            .expect("Sheltered by Ghosts is in the pool");
        let at = ward_grant_line(sheltered.index, 0).expect("the Aura grants ward");
        assert_eq!(
            crate::oracle::sentence(sheltered.index, 0, at.line),
            Some("Enchanted creature gets +1/+0 and has lifelink and ward {2}.")
        );
        assert_eq!(at.of, 3);
    }

    /// "ward" is a word, not a run of letters.
    #[test]
    fn ward_is_read_as_a_word() {
        assert!(says_ward("Enchanted creature has lifelink and ward {2}."));
        assert!(says_ward("Ward—Pay 3 life."));
        assert!(says_ward("Creatures you control have ward {1}"));
        assert!(!says_ward("Put it toward the top."));
        assert!(!says_ward("Warden of the Gate gets +1/+1."));
        assert!(!says_ward("You get a reward."));
    }

    /// Whether an ability is one the stack never sees (CR 605.1).
    fn is_mana_ability(ability: &baylee_cards_dsl::AbilityDef) -> bool {
        matches!(
            ability,
            baylee_cards_dsl::AbilityDef::Activated {
                mana_ability: true,
                ..
            } | baylee_cards_dsl::AbilityDef::ActivatedConditional {
                mana_ability: true,
                ..
            }
        )
    }

    /// A sentence index has to be *in* the text it indexes.
    ///
    /// The two numbers are written from different expressions — one counts
    /// the face's sentences, the other walks its abilities — so a renderer
    /// that paired a face's abilities with the *other* face's text would
    /// pass every count above and fail here.
    #[test]
    fn no_ability_points_past_the_end_of_its_own_face() {
        for (index, card) in ABILITY_LINES.iter().enumerate() {
            for (face, lines) in card.iter().enumerate() {
                for (ability, line) in lines.lines.iter().enumerate() {
                    let Some(line) = line else { continue };
                    assert!(
                        *line < lines.sentences,
                        "card {index} face {face} ability {ability} points at sentence \
                         {line} of a face with {} of them",
                        lines.sentences
                    );
                }
            }
        }
    }

    /// How much the missing face on `AbilityRef` actually costs, as a
    /// number rather than as a guess.
    ///
    /// A pool-wide claim in a comment is a claim a test can hold (it has
    /// been wrong before), and this one decides a protocol change: if a
    /// second, a tenth, a hundredth card turns up whose back face puts an
    /// ability on the stack, the caller supplying the face is no longer
    /// obviously the cheaper answer and this should be read again.
    ///
    /// Read again on 20.09.2026, at **three**: one card batch added Hostile
    /// Hostel and Balamb Garden in a single round, which is the part that
    /// matters more than the number. One was a curiosity; three arriving two
    /// at a time from a generator says the population grows with the pool
    /// rather than with the years. Still not enough to pay for a face on
    /// every `AbilityRef` — the cost is on the wire and on every caller —
    /// so the answer stands and the trigger is now the rate, not the count.
    /// #162 carries the decision so it is scheduled rather than rediscovered
    /// by whoever this test stops next.
    ///
    /// Read again on 22.09.2026, at **twelve**, and the jump is not what it
    /// looks like: nine of the nine new names were already in the pool and
    /// the table had no row for them, because `generated_lines.rs` is
    /// rebuilt from the compiled pool by hand and nobody had rebuilt it.
    /// Three was never the population — it was what a stale table could
    /// see, and this pin under-reported by four times for as long as that
    /// lasted. So the number moves and the reading does not: what #162 asks
    /// is whether the population grows, and a count taken off a table that
    /// is only refreshed sometimes cannot answer that. The guard is in
    /// `the_table_is_parallel_to_the_registry`, which now refuses a card
    /// with abilities and no row at all.
    ///
    /// Read again on 24.09.2026, at **thirteen**: Metzali, Tower of Triumph,
    /// whose "deals 2 damage to each opponent" was written by hand in the
    /// commit that gave its front face `DealDamageEach`. One card, arriving
    /// with a DSL change rather than a generator round, so the rate #162
    /// watches did not move.
    ///
    /// Read again the same day, at **fourteen**: Grasping Shadows, whose
    /// Shadows' Lair spends a dread counter to draw once `counters::DREAD`
    /// gave the word an id. Hand-written again, one card, no generator
    /// round.
    ///
    /// Read again on 29.09.2026, at **fifteen**: Mirrorhall Mimic, whose
    /// Ghastly Mimicry (an Aura spell and an upkeep copy) was written by hand
    /// for Allytifact. One card, no generator round.
    ///
    /// Read again the same day, at **seventeen**: Huntmaster of the Fells and
    /// Archangel Avacyn, hand-written with `Trigger::TransformsIntoThis` —
    /// a transforming back face prints the trigger that fires as it turns
    /// up, so both backs reach the stack. Two cards, no generator round.
    ///
    /// Read again the same day, at **eighteen**: Fable of the Mirror-Breaker,
    /// whose Reflection of Kiki-Jiki copies a creature for `{1}, {T}` —
    /// written by hand once `CreateTokenCopyOfTarget` carried its haste and
    /// its end-step sacrifice. One card, no generator round.
    /// Read again the same day, at **nineteen**: Walk-In Closet, whose right
    /// half, Forgotten Cellar, prints "When you unlock this door" once Rooms
    /// were written. A Room's second half is its "back" here only because a
    /// card's second face is; it is cast as often as the first. One card,
    /// no generator round.
    ///
    /// Read again on 12.10.2026, at **twenty-six**: completing Tarrian's
    /// Journal adds the Tomb's activated graveyard-casting permission to
    /// the existing twenty-five backs. One card, no generator round.
    /// Batch 46 adds The Myriad Pools' spell-cast trigger as the twenty-seventh
    /// back: its mana ability stays off the stack, while its copy trigger uses it.
    ///
    /// Read again on 13.10.2026: Golden Guardian, whose Gold-Forge Garrison
    /// makes a 4/4 Golem for `{4}, {T}` once the front face's fight and
    /// transform-on-death could be written, so the back could be reached.
    /// One card, no generator round.
    /// Ojer Axonil adds Temple of Power's activated transform ability once
    /// its noncombat damage condition can be tracked.
    /// Batch wave 5 (1,000 cards) completes Bloodline Keeper, Cloistered Youth,
    /// Screeching Bat, Ravenous Demon, and Chalice of Life, adding their
    /// back-face stackable abilities.
    /// Batch wave 6 (1,000 cards) completes eleven Shadows over Innistrad /
    /// Eldritch Moon transforming cards whose back faces reach the stack
    /// (Avacynian Missionaries, Elusive Tormentor, Hanweir Militia Captain,
    /// Pious Evangel, Town Gossipmonger, Conduit of Storms, Docent of
    /// Perfection, Grizzled Angler, Shrill Howler, Vildin-Pack Outcast,
    /// and Voldaren Pariah).
    /// Batch wave 8 (994 generated cards) adds Thing in the Ice (Awoken
    /// Horror's transform trigger) and Esika, God of the Tree (The Prismatic
    /// Bridge's upkeep trigger).
    /// Batch wave 9 (996 generated cards) adds 29 Daybound/Nightbound,
    /// Saga, and Battle transforming cards whose back faces reach the stack
    /// (MID/VOW creatures, NEO Sagas, and MOM Battles).
    /// Pass E6 completes Kindly Stranger (Demon-Possessed Witch's transform
    /// trigger), Smoldering Werewolf (Erupting Dreadwolf's attack trigger),
    /// Lunarch Veteran (Luminous Phantom's leaves-battlefield trigger),
    /// Overwhelmed Archivist (Archive Haunt's attack trigger), and
    /// Ill-Tempered Loner (Howlpack Avenger's damage trigger and pump).
    /// Pass E7 adds eight FIN/ECL transforming/saga cards whose back faces
    /// reach the stack (Cecil, Crystal Fragments, Garland, Jecht, two
    /// Sidequests, Vincent Valentine, and Trystan, Callous Cultivator).
    /// Pass E8 adds seven transforming/battle cards whose back faces reach the
    /// stack (Daring Sleuth, Kessig Naturalist, The Long Reach of Night,
    /// Invasion of Ulgrotha, Venat, King T'Challa, and Monica Rambeau).
    /// Pass E13 adds transforming cards whose back faces reach the stack
    /// (Innistrad/Shadows over Innistrad transforming creatures and
    /// planeswalkers, March of the Machine incubators and transforming cards,
    /// The Legend of Roku, and Bruce Banner).
    /// Pass E14 adds Invasion of Muraganda, Invasion of Theros, Huatli, Poet of
    /// Unity, thirteen Wave 23c Duskmourn Rooms (Bottomless Pool through
    /// Unholy Annex), and Oko, Lorwyn Liege.
    /// Pass E15 adds Nissa, Vastwood Seer, Harvest Hand, Graveyard Trespasser,
    /// Biolume Egg, Ashling, Rekindled, and Sygg, Wanderwine Wisdom.
    /// Pass E16 adds Halvar, God of Battle, Henrika Domnathi, Ayara, Widow of
    /// the Realm, Sun-Blessed Guardian, and Eddie Brock.
    /// Pass E17 adds Rowan, Scholar of Sparks, Bereaved Survivor, Howlpack
    /// Piper, Volatile Arsonist, Invasion of Azgol, Greenhouse, and
    /// Sidequest: Hunt the Mark.
    /// The batch drain adds the Kamigawa flip cycle (Budoka Gardener
    /// through Kuon, Ogre Ascendant), Plargg, Poppet
    /// Stitcher, Concealing Curtains, Azusa's Many Journeys, Polukranos
    /// Reborn, and Tetzin, Gnome Champion.
    /// Card package 1 adds Aetherblade Agent, Invasion of Kamigawa and
    /// Jennifer Walters. The cards added for 0.5.0 bring Magik, Illyana
    /// Rasputin (Darkchild's upkeep trigger and ability).
    #[test]
    fn the_back_of_a_card_is_a_rarity() {
        let named: Vec<&str> = crate::generated::BY_INDEX
            .iter()
            .zip(ABILITY_LINES)
            .filter_map(|(def, card)| {
                let back = card.get(1..)?;
                back.iter()
                    .any(|face| face.stackable > 0)
                    .then(|| def.map_or("<retired>", |d| d.name()))
            })
            .collect();
        assert_eq!(
            named.as_slice(),
            STACKABLE_BACK_FACES,
            "the back faces that reach the stack"
        );
    }

    /// Cards whose back face adds a stackable ability, pinned by index order.
    const STACKABLE_BACK_FACES: &[&str] = &[
        "Budoka Gardener",
        "Bushi Tenderfoot",
        "Initiate of Blood",
        "Jushi Apprentice",
        "Kitsune Mystic",
        "Nezumi Graverobber",
        "Nezumi Shortfang",
        "Orochi Eggwatcher",
        "Budoka Pupil",
        "Callow Jushi",
        "Cunning Bandit",
        "Faithful Squire",
        "Hired Muscle",
        "Erayo, Soratami Ascendant",
        "Kuon, Ogre Ascendant",
        "Mayor of Avabruck",
        "Bloodline Keeper",
        "Civilized Scholar",
        "Cloistered Youth",
        "Daybreak Ranger",
        "Garruk Relentless",
        "Gatstaf Shepherd",
        "Grizzled Outcasts",
        "Hanweir Watchkeep",
        "Instigator Gang",
        "Kruin Outlaw",
        "Reckless Waif",
        "Screeching Bat",
        "Tormented Pariah",
        "Ulvenwald Mystics",
        "Village Ironsmith",
        "Villagers of Estwald",
        "Mondronen Shaman",
        "Ravenous Demon",
        "Chalice of Life",
        "Hinterland Hermit",
        "Huntmaster of the Fells",
        "Lambholt Elder",
        "Scorned Villager",
        "Wolfbitten Captive",
        "Jace, Vryn's Prodigy",
        "Nissa, Vastwood Seer",
        "Archangel Avacyn",
        "Arlinn Kord",
        "Avacynian Missionaries",
        "Breakneck Rider",
        "Convicted Killer",
        "Daring Sleuth",
        "Duskwatch Recruiter",
        "Elusive Tormentor",
        "Gatstaf Arsonists",
        "Geier Reach Bandit",
        "Hanweir Militia Captain",
        "Harvest Hand",
        "Hermit of the Natterknolls",
        "Hinterland Logger",
        "Kessig Forgemaster",
        "Kindly Stranger",
        "Lambholt Pacifist",
        "Pious Evangel",
        "Sage of Ancient Lore",
        "Solitary Hunter",
        "Startled Awake",
        "Thing in the Ice",
        "Town Gossipmonger",
        "Village Messenger",
        "Conduit of Storms",
        "Docent of Perfection",
        "Extricator of Sin",
        "Grizzled Angler",
        "Shrill Howler",
        "Smoldering Werewolf",
        "Ulrich of the Krallenhorde",
        "Vildin-Pack Outcast",
        "Voldaren Pariah",
        "Arguel's Blood Fast",
        "Conqueror's Galleon",
        "Legion's Landing",
        "Search for Azcanta",
        "Thaumatic Compass",
        "Treasure Map",
        "Vance's Blasting Cannons",
        "Golden Guardian",
        "Hadana's Climb",
        "Journey to Eternity",
        "Path of Mettle",
        "Profane Procession",
        "Nicol Bolas, the Ravager",
        "Birgi, God of Storytelling",
        "Esika, God of the Tree",
        "Halvar, God of Battle",
        "Reidane, God of the Worthy",
        "Plargg, Dean of Chaos",
        "Rowan, Scholar of Sparks",
        "Baneblade Scoundrel",
        "Bereaved Survivor",
        "Brutal Cathar",
        "Burly Breaker",
        "Covetous Castaway",
        "Deathbonnet Sprout",
        "Dennick, Pious Apprentice",
        "Fangblade Brigand",
        "Flame Channeler",
        "Graveyard Trespasser",
        "Heirloom Mirror",
        "Hostile Hostel",
        "Hound Tamer",
        "Jerren, Corrupted Bishop",
        "Kessig Naturalist",
        "Lunarch Veteran",
        "Mysterious Tome",
        "Outland Liberator",
        "Overwhelmed Archivist",
        "Poppet Stitcher",
        "Reckless Stormseeker",
        "Smoldering Egg",
        "Spellrune Painter",
        "Suspicious Stowaway",
        "Tovolar's Huntmaster",
        "Havengul Laboratory",
        "Avabruck Caretaker",
        "Ballista Watcher",
        "Biolume Egg",
        "Bloodsworn Squire",
        "Brine Comber",
        "Concealing Curtains",
        "Edgar, Charmed Groom",
        "Foreboding Statue",
        "Henrika Domnathi",
        "Howlpack Piper",
        "Ill-Tempered Loner",
        "Infestation Expert",
        "Lambholt Raconteur",
        "Mirrorhall Mimic",
        "Panicked Bystander",
        "Ragged Recluse",
        "Restless Bloodseeker",
        "Soulcipher Board",
        "Volatile Arsonist",
        "Wolfkin Outcast",
        "Azusa's Many Journeys",
        "Fable of the Mirror-Breaker",
        "Teachings of the Kirin",
        "The Kami War",
        "The Long Reach of Night",
        "The Restoration of Eiganjo",
        "Tribute to Horobi",
        "Casal, Lurkwood Pathfinder",
        "Aetherblade Agent",
        "Ayara, Widow of the Realm",
        "Blightreaper Thallid",
        "Captive Weird",
        "Etali, Primal Conqueror",
        "Gnottvold Hermit",
        "Herbology Instructor",
        "Invasion of Azgol",
        "Invasion of Eldraine",
        "Invasion of Ergamon",
        "Invasion of Innistrad",
        "Invasion of Ixalan",
        "Invasion of Kaladesh",
        "Invasion of Kaldheim",
        "Invasion of Kamigawa",
        "Invasion of Karsus",
        "Invasion of Mercadia",
        "Invasion of Moag",
        "Invasion of Muraganda",
        "Invasion of Segovia",
        "Invasion of Shandalar",
        "Invasion of Theros",
        "Invasion of Tolvada",
        "Invasion of Ulgrotha",
        "Invasion of Vryn",
        "Khenra Spellspear",
        "Nezumi Freewheeler",
        "Order of the Mirror",
        "Polukranos Reborn",
        "Pyretic Prankster",
        "Seraph of New Capenna",
        "Sheoldred",
        "Skyclave Aerialist",
        "Sun-Blessed Guardian",
        "Aclazotz, Deepest Betrayal",
        "Brass's Tunnel-Grinder",
        "Clay-Fired Bricks",
        "Dowsing Device",
        "Grasping Shadows",
        "Huatli, Poet of Unity",
        "Idol of the Deep King",
        "Inverted Iceberg",
        "Lodestone Needle",
        "Ojer Axonil, Deepest Might",
        "Ojer Kaslem, Deepest Growth",
        "Ojer Pakpatiq, Deepest Epoch",
        "Ojer Taq, Deepest Foundation",
        "Oteclan Landmark",
        "Spring-Loaded Sawblades",
        "Tarrian's Journal",
        "Tetzin, Gnome Champion",
        "The Everflowing Well",
        "Thousand Moons Smithy",
        "Tithing Blade",
        "Twists and Turns",
        "Visage of Dread",
        "Waterlogged Hulk",
        "Grist, Voracious Larva",
        "Sorin of House Markov",
        "Tamiyo, Inquisitive Student",
        "Bottomless Pool",
        "Defiled Crypt",
        "Derelict Attic",
        "Funeral Room",
        "Glassworks",
        "Grand Entryway",
        "Greenhouse",
        "Meat Locker",
        "Moldering Gym",
        "Painter's Studio",
        "Roaring Furnace",
        "Secret Arcade",
        "Surgical Suite",
        "Ticket Booth",
        "Underwater Tunnel",
        "Unholy Annex",
        "Walk-In Closet",
        "Balamb Garden, SeeD Academy",
        "Cecil, Dark Knight",
        "Clive, Ifrit's Dominant",
        "Crystal Fragments",
        "Dion, Bahamut's Dominant",
        "Garland, Knight of Cornelia",
        "Jecht, Reluctant Guardian",
        "Jill, Shiva's Dominant",
        "Sidequest: Card Collection",
        "Sidequest: Catch a Fish",
        "Sidequest: Hunt the Mark",
        "Sidequest: Raise a Chocobo",
        "Venat, Heart of Hydaelyn",
        "Vincent Valentine",
        "Eddie Brock",
        "The Legend of Kuruk",
        "The Legend of Roku",
        "Ashling, Rekindled",
        "Eirdu, Carrier of Dawn",
        "Oko, Lorwyn Liege",
        "Sygg, Wanderwine Wisdom",
        "Trystan, Callous Cultivator",
        "Bruce Banner",
        "Jennifer Walters",
        "King T'Challa",
        "Monica Rambeau",
        "Tony Stark",
        "Magik, Illyana Rasputin",
    ];

    /// The table is indexed by `CardIndex`, so a row that is not the card
    /// the index names is a lookup that answers with a stranger's text.
    #[test]
    fn the_table_is_parallel_to_the_registry() {
        assert!(
            ABILITY_LINES.len() <= crate::generated::BY_INDEX.len(),
            "the line table names more cards than the registry has"
        );
        for (index, card) in ABILITY_LINES.iter().enumerate() {
            let Some(def) = crate::generated::BY_INDEX[index] else {
                assert!(card.is_empty(), "retired card {index} has lines");
                continue;
            };
            assert!(
                card.is_empty() || card.len() == def.faces.len(),
                "{} has {} faces and {} rows",
                def.name(),
                def.faces.len(),
                card.len()
            );
            // An empty row is "this card has no abilities", and it was also
            // "nobody has rebuilt this table since the card was written" —
            // one spelling for two things, which is how nine cards sat here
            // with no row and `the_back_of_a_card_is_a_rarity` counted three
            // where the pool held twelve. The table is two-phase, so this is
            // red between the codegen run that adds a card and the one after
            // it; that is the same bargain `decks::name_table_tests` already
            // takes, and it is what makes the counts below measurements
            // rather than a reading of whatever was last written down.
            assert!(
                !card.is_empty() || def.abilities.is_empty(),
                "{} has {} abilities and no row at all — run \
                 `cargo run -p xtask -- codegen --tables` twice",
                def.name(),
                def.abilities.len()
            );
            for (face, lines) in card.iter().enumerate() {
                assert!(
                    lines.lines.len() == def.abilities_for_face(face).len(),
                    "{} face {face} has {} abilities and {} rows",
                    def.name(),
                    def.abilities_for_face(face).len(),
                    lines.lines.len()
                );
                // Both modal variants, which is what this line was missing:
                // counted over `ModalSpell` alone it agreed with a table
                // that had no row for a single modal *trigger* in the
                // pool, and said so for as long as both were wrong
                // together. See #54.
                let modes = super::face_modes(def.abilities_for_face(face)).len();
                assert!(
                    lines.modes.len() == modes,
                    "{} face {face} prints {modes} modes and {} rows",
                    def.name(),
                    lines.modes.len()
                );
                let alternatives = def.faces[face].alternative_costs.len();
                assert!(
                    lines.alternatives.len() == alternatives,
                    "{} face {face} prints {alternatives} alternative costs and {} rows",
                    def.name(),
                    lines.alternatives.len()
                );
            }
        }
    }

    /// The names of [`super::MODES_PRINTED_INLINE`], sorted — what the
    /// pool walk below must find, no more and no fewer.
    ///
    /// A named list rather than a tolerance, so that a modal card added
    /// tomorrow whose modes read as unknown stops a build and is looked at,
    /// rather than joining these in silence and drawing "Mode 1" (#319).
    /// Tireless Provisioner arrived exactly that way — "create a Food token
    /// or a Treasure token" is one sentence and two modes, read and admitted
    /// rather than tolerated.
    fn modes_printed_inline() -> Vec<&'static str> {
        let mut names: Vec<&str> = super::MODES_PRINTED_INLINE
            .iter()
            // Resolution-time inline choices have their own count assertion
            // below; this list is the population of actual modal abilities.
            .filter(|entry| {
                crate::by_index(entry.card).is_some_and(|def| {
                    !super::face_modes(def.abilities_for_face(usize::from(entry.face))).is_empty()
                })
            })
            .map(|entry| {
                crate::by_index(entry.card)
                    .expect("an inline-mode entry names a card of the pool")
                    .name()
            })
            .collect();
        names.sort_unstable();
        names
    }

    /// A choice its players make as a card resolves is asked with the words the
    /// card has for it, and a card with modes of its own keeps those.
    #[test]
    fn a_choice_of_the_players_is_asked_in_the_cards_words() {
        use baylee_core::generated::index;
        let words = |card, mode| super::inline_mode_words(card, 0, mode);
        assert_eq!(words(index::PRISONER_S_DILEMMA, 0), Some("Silence"));
        assert_eq!(words(index::PRISONER_S_DILEMMA, 1), Some("Snitch"));
        assert_eq!(words(index::PRISONER_S_DILEMMA, 2), None);
        assert_eq!(words(index::MASTER_OF_CEREMONIES, 2), Some("Secrets"));
    }

    /// Every entry of [`super::MODES_PRINTED_INLINE`] is the card's own
    /// words: one per mode, each a verbatim slice of the English Oracle
    /// sentence its modal ability was printed as, no two alike.
    ///
    /// This is what keeps the table from being a place to word a mode:
    /// retyped, abbreviated or translated words fail here, and so does a
    /// card whose Oracle text is reworded under the entry.
    #[test]
    fn derevis_resolution_choice_is_not_a_top_level_mode() {
        use baylee_cards_dsl::{AbilityDef, Effect};
        let card = baylee_core::generated::index::DEREVI_EMPYRIAL_TACTICIAN;
        let def = crate::by_index(card).expect("Derevi is registered");
        assert!(super::face_modes(def.abilities_for_face(0)).is_empty());
        let entry = super::RESOLUTION_CHOICES_PRINTED_INLINE
            .iter()
            .find(|entry| entry.card == card)
            .expect("Derevi has resolution labels");
        let mut found = 0;
        for ability in def.abilities_for_face(0) {
            if let AbilityDef::Triggered { effects, .. } = ability {
                Effect::walk(effects, &mut 0, &mut |effect| {
                    if let Effect::ChooseOne { choices } = effect {
                        assert!(matches!(*choices, [Effect::TapTarget, Effect::UntapTarget]));
                        found += 1;
                    }
                });
            }
        }
        assert_eq!(
            found, 2,
            "both triggers choose tap or untap during resolution"
        );
        assert_eq!(entry.words, &["tap", "untap"]);
        let oracle = crate::oracle::face(card, 0).expect("Derevi Oracle");
        let sentences = u8::try_from(baylee_core::oracle::sentence_count(oracle)).unwrap();
        assert!(
            (0..sentences)
                .filter_map(|line| crate::oracle::sentence(card, 0, line))
                .any(|sentence| entry.words.iter().all(|word| sentence.contains(word)))
        );
        for (mode, words) in entry.words.iter().enumerate() {
            assert_eq!(super::inline_mode_words(card, 0, mode), Some(*words));
        }
        assert_eq!(super::inline_mode_words(card, 0, entry.words.len()), None);
    }

    #[test]
    fn unstable_frontier_names_basic_land_types_in_resolution_order() {
        use baylee_cards_dsl::{AbilityDef, Effect, Filter, Modifier, TargetSpec};
        use baylee_core::generated::{index, subtypes::land};
        let card = index::UNSTABLE_FRONTIER;
        let def = crate::by_index(card).expect("Frontier registered");
        assert!(super::face_modes(def.abilities_for_face(0)).is_empty());
        let AbilityDef::Activated {
            effects, targets, ..
        } = &def.abilities_for_face(0)[1]
        else {
            panic!("land type activation")
        };
        assert_eq!(
            targets.expect("one land target").spec,
            TargetSpec::Object(&Filter::YOUR_LAND)
        );
        let [Effect::ChooseOne { choices }] = *effects else {
            panic!("resolution choice")
        };
        for (mode, (name, subtype)) in [
            ("Plains", land::PLAINS),
            ("Island", land::ISLAND),
            ("Swamp", land::SWAMP),
            ("Mountain", land::MOUNTAIN),
            ("Forest", land::FOREST),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(super::inline_mode_words(card, 0, mode), Some(name));
            assert!(matches!(choices[mode], Effect::ModifyTargets {
                modifier: Modifier::SetLandType(actual),
                duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
            } if actual == subtype));
        }
        assert_eq!(choices.len(), 5);
        assert_eq!(super::inline_mode_words(card, 0, 5), None);
        assert_eq!(super::inline_mode_words(card, 1, 0), None);
    }

    #[test]
    fn every_inline_mode_is_printed_in_its_own_sentence() {
        assert!(
            !super::MODES_PRINTED_INLINE.is_empty(),
            "the pool prints modes inside a sentence (Inspirit, Tireless Provisioner)"
        );
        for entry in super::MODES_PRINTED_INLINE {
            let def = crate::by_index(entry.card).expect("a card of the pool");
            let face = usize::from(entry.face);
            let abilities = def.abilities_for_face(face);
            let modes = super::face_modes(abilities);
            let inline_choices = abilities.iter().find_map(|ability| {
                let (baylee_cards_dsl::AbilityDef::Triggered { effects, .. }
                | baylee_cards_dsl::AbilityDef::Activated { effects, .. }
                | baylee_cards_dsl::AbilityDef::ActivatedConditional { effects, .. }
                | baylee_cards_dsl::AbilityDef::Spell { effects, .. }) = ability
                else {
                    return None;
                };
                effects.iter().find_map(|effect| match effect {
                    baylee_cards_dsl::Effect::ChooseOne { choices } => Some(choices.len()),
                    _ => None,
                })
            });
            assert_eq!(
                entry.words.len(),
                inline_choices
                    .or_else(
                        || def.faces[face].enter_modifiers.iter().find_map(
                            |modifier| match modifier {
                                baylee_cards_dsl::EnterModifier::ChooseShape(choices) =>
                                    Some(choices.len()),
                                _ => None,
                            }
                        )
                    )
                    .unwrap_or(modes.len()),
                "{}: one entry per mode",
                def.name()
            );
            // The sentence carrying every mode at once. Looked for rather
            // than taken from the table: Inspirit's trigger is printed
            // behind its station threshold ("1+ | At the beginning of …")
            // and has no line of its own there.
            let oracle = crate::oracle::face(entry.card, face).expect("a pool card has its Oracle");
            let count = u8::try_from(baylee_core::oracle::sentence_count(oracle))
                .expect("a face has few sentences");
            let sentence = (0..count)
                .filter_map(|line| crate::oracle::sentence(entry.card, face, line))
                .find(|sentence| entry.words.iter().all(|words| sentence.contains(words)))
                .unwrap_or_else(|| {
                    panic!(
                        "{}: no one sentence of {oracle:?} carries all of {:?}",
                        def.name(),
                        entry.words
                    )
                });
            for (mode, words) in entry.words.iter().enumerate() {
                assert!(
                    !words.trim().is_empty(),
                    "{} mode {mode}: words, not a blank",
                    def.name()
                );
                assert!(
                    sentence.contains(words),
                    "{} mode {mode}: {words:?} is not in {sentence:?}",
                    def.name()
                );
                assert_eq!(
                    super::inline_mode_words(entry.card, face, mode),
                    Some(*words),
                    "{} mode {mode}: the lookup answers the entry",
                    def.name()
                );
            }
            let mut distinct = entry.words.to_vec();
            distinct.sort_unstable();
            distinct.dedup();
            assert_eq!(
                distinct.len(),
                entry.words.len(),
                "{}: two modes, two different rows",
                def.name()
            );
            assert_eq!(
                super::inline_mode_words(entry.card, face, entry.words.len()),
                None,
                "one past the last mode"
            );
        }
    }

    /// Every mode and every alternative cost in the pool knows which
    /// sentence it is, or there is a printed reason it cannot.
    ///
    /// An alternative cost is an **equality**, which is what separates it
    /// from `nearly_every_stack_ability_knows_its_printed_sentence` above.
    /// An ability is allowed to have no sentence of its own — a static is
    /// many-to-one with the printing, and evoke's trigger is printed as a
    /// keyword line — while an alternative cost *is* a printed sentence by
    /// construction: a card states what you may do instead, or it does not
    /// offer the option at all. A miss there is the reader needing work
    /// rather than a fact about the pool, and what it costs is the thing
    /// this table exists to remove — a chooser row reading "Mode 2".
    ///
    /// A **mode** was the same equality until modal triggers reached this
    /// table at all (#54), and the wider population is what showed the
    /// claim to be a fact about modal *spells* rather than about modes.
    /// Two printings answer to nothing this table can hold: a mode that
    /// does nothing, which is how a player declines "choose up to one" and
    /// which is printed nowhere (Ertai Resurrected's third), and a choice
    /// stated inside one sentence ([`super::MODES_PRINTED_INLINE`]). Both are
    /// asserted from the side that says which — an effect-less mode must
    /// know *no* sentence, and the inline ones are named — so the
    /// exception cannot quietly widen.
    #[test]
    fn every_mode_and_alternative_cost_knows_its_printed_sentence() {
        let mut modes_known = 0usize;
        let mut modal_faces = 0usize;
        let mut alternatives_known = 0usize;
        let mut inline: Vec<&str> = Vec::new();
        for (def, card) in crate::generated::BY_INDEX.iter().zip(ABILITY_LINES) {
            let Some(def) = def else { continue };
            for (face, lines) in card.iter().enumerate() {
                let abilities = def.abilities_for_face(face);
                let modes = super::face_modes(abilities);
                let is_spell = abilities.iter().any(|a| a.modal_spell().is_some());
                if !modes.is_empty() {
                    modal_faces += 1;
                }
                for (at, line) in lines.modes.iter().enumerate() {
                    let mode = modes.get(at).unwrap_or_else(|| {
                        panic!("{} face {face} has a row for no mode {at}", def.name())
                    });
                    if mode.effects.is_empty() {
                        assert!(
                            line.is_none(),
                            "{} face {face} mode {at} does nothing, and a card prints no sentence for declining",
                            def.name()
                        );
                        continue;
                    }
                    if line.is_some() {
                        modes_known += 1;
                    } else {
                        assert!(
                            !is_spell,
                            "{} face {face} mode {at} knows no sentence",
                            def.name()
                        );
                        inline.push(def.name());
                    }
                }
                for (at, line) in lines.alternatives.iter().enumerate() {
                    assert!(
                        line.is_some(),
                        "{} face {face} alternative cost {at} knows no sentence",
                        def.name()
                    );
                    alternatives_known += 1;
                }
            }
        }
        inline.sort_unstable();
        inline.dedup();
        assert_eq!(
            inline,
            modes_printed_inline(),
            "a modal trigger whose modes have no printed sentence is named in \
             `MODES_PRINTED_INLINE`, with its words, or it is a defect"
        );
        assert!(
            modal_faces >= 10,
            "only {modal_faces} faces carry a row of modes; the pool has 10 \
             (four modal spells and six modal triggers)"
        );
        assert!(
            modes_known >= 19,
            "only {modes_known} modes know their sentence; the pool printed 19"
        );
        assert!(
            alternatives_known >= 8,
            "only {alternatives_known} alternative costs know their sentence; the pool printed 8"
        );
    }

    /// A mode index counts the modes of **one** set.
    ///
    /// `cast_wizard` walks every `AbilityDef::ModalSpell` on the face and
    /// enumerates each one's modes from zero, so a face carrying two of
    /// them would offer two different modes under the same
    /// `CastModeKind::Mode(0)`. That is an ambiguity in the engine's own
    /// handle before it is one in this table. The pool has never printed
    /// such a card; this is what says so rather than the comment that used
    /// to.
    ///
    /// The second half is the same argument for *modes* rather than for
    /// abilities, and it is what makes [`super::face_modes`] — which takes
    /// the first modal ability's — a contract instead of a guess. A modal
    /// trigger is not cast, so two of them on one face is a shape the
    /// engine allows. They may share a face because they offer the *same*
    /// modes; two that differed would put
    /// one ability's sentence on the other's mode, and nothing downstream
    /// could tell, because `Mode(i)` names no ability.
    #[test]
    fn a_face_offers_one_set_of_modes() {
        use baylee_cards_dsl::AbilityDef;

        let mut seen = 0usize;
        for def in crate::all() {
            for face in 0..def.faces.len() {
                let abilities = def.abilities_for_face(face);
                let spells = abilities
                    .iter()
                    .filter(|a| a.modal_spell().is_some())
                    .count();
                assert!(
                    spells <= 1,
                    "{} face {face} prints {spells} modal spells, and `Mode(i)` names one",
                    def.name()
                );
                let sets: Vec<&'static [baylee_cards_dsl::SpellMode]> = abilities
                    .iter()
                    .filter_map(|a| match a {
                        AbilityDef::ModalSpell { modes, .. }
                        | AbilityDef::Modal { modes, .. }
                        | AbilityDef::ModalTriggered { modes, .. }
                        | AbilityDef::ModalActivated { modes, .. } => Some(*modes),
                        _ => None,
                    })
                    .collect();
                let Some(first) = sets.first() else { continue };
                seen += 1;
                assert!(
                    sets.iter().all(|modes| modes == first),
                    "{} face {face} carries {} modal abilities offering different modes, \
                     and `Mode(i)` names no ability",
                    def.name(),
                    sets.len()
                );
            }
        }
        assert!(
            seen >= 10,
            "only {seen} faces carry a modal ability at all, so this proves nothing; \
             the pool has 10"
        );
    }
}
