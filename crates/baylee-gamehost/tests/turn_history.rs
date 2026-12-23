//! A game keeps, and hashes, what its cards ask about the turn so far.
//!
//! The engine finds out which records a card reads by searching its definition
//! (`baylee_engine::state::asked`). This test asks the same of every card of
//! the pool in another way: it prints the definition and looks for the names
//! of what reads a record. So a place the search does not know shows here, and
//! not in a game that counts nothing or whose hash says too little.

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards::dsl::CardDef;
use baylee_cards_pool as _;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::state::GameState;
use baylee_engine::state::asked::Record;
use baylee_gamehost::RegistryLookup;
use std::fmt::Write as _;

/// What a printed definition says where it reads a record. The second column
/// has to stand in the same braces, if there is one.
const READERS: &[(&str, &str, Record)] = &[
    (
        "FirstActivatedAbilityEachTurnCostLess",
        "",
        Record::AbilitiesActivated,
    ),
    ("FirstAttackWithTotalPower", "", Record::AttackPowers),
    ("PlayerAttackedYouThisTurn", "", Record::AttackedPlayers),
    ("BasePower", "", Record::BaseSizes),
    ("BaseToughness", "", Record::BaseSizes),
    ("PowerAgainstBase", "", Record::BaseSizes),
    ("CastFromZone(Exile)", "", Record::CastOrigins),
    ("CastFromZone(Library)", "", Record::CastOrigins),
    ("CastFromZone(Command)", "", Record::CastOrigins),
    ("SourceCastFromZone(Exile)", "", Record::CastOrigins),
    ("SourceCastFromZone(Library)", "", Record::CastOrigins),
    ("SourceCastFromZone(Command)", "", Record::CastOrigins),
    ("FirstCombatPhaseOfTurn", "", Record::CombatPhases),
    ("CountersPlacedThisTurn", "", Record::CounterPlacements),
    (
        "CountersPlacedOnSourceThisTurn",
        "by_you: true",
        Record::CounterPlacers,
    ),
    ("YouPutCounterOnThisTurn", "", Record::CounterPlacers),
    ("CommittedCrime", "", Record::Crimes),
    ("CommittedCrimeThisTurn", "", Record::Crimes),
    (
        "OneOrMoreCardsDiscarded",
        "first_this_turn: true",
        Record::DiscardBatches,
    ),
    ("CardsDiscardedThisTurn", "", Record::Discards),
    ("EnergyRemovedThisTurn", "", Record::EnergyRemoved),
    ("ExiledByYou", "", Record::Exilers),
    ("Expended", "", Record::Expended),
    ("ExpendedThisTurn", "", Record::Expended),
    ("ManaExpendedOnSpellsThisTurn", "", Record::Expended),
    (
        "ReplaceDrawWithDrawsThen",
        "first_extra_this_turn: true",
        Record::ExtraDraws,
    ),
    (
        "ForetellActionCostsLess",
        "first_each_turn_only: true",
        Record::Foretold,
    ),
    ("GraveyardCardsAbove", "", Record::GraveyardOrder),
    ("TopOfYourGraveyard", "", Record::GraveyardOrder),
    ("SpellCastWithHelp", "", Record::Helpers),
    (
        "OpponentNotAttackedBySourceLastCombat",
        "",
        Record::LastCombat,
    ),
    ("PlayerAttackedYouLastTurn", "", Record::LastTurnAttacks),
    ("PlayerAttackedYouLastTurn", "", Record::OpponentsAttacked),
    ("LifeLostLastTurn", "", Record::LifeLostLastTurn),
    ("ManaColorSpentToCast", "", Record::ManaTypes),
    ("ColorsOfManaSpentToCast", "", Record::ManaTypes),
    ("EventManaSpentToCast", "", Record::ManaTypes),
    ("EnteredCurrentZoneThisTurn", "", Record::Moves),
    ("LeftZoneThisTurn", "", Record::Moves),
    ("TokensCreatedThisTurn", "", Record::Moves),
    ("OpponentsAttackedThisTurn", "", Record::OpponentsAttacked),
    ("PermanentsSacrificedThisTurn", "", Record::Sacrifices),
    (
        "DistinctSacrificedCardTypesThisTurn",
        "",
        Record::Sacrifices,
    ),
    ("FirstMatchingSpellThisTurn", "", Record::SpellOrder),
    ("FirstSpellEachTurnCostAdjust", "", Record::SpellOrder),
    (
        "FirstSpellEachTurnCostAdjustByAmount",
        "",
        Record::SpellOrder,
    ),
    ("SpellsCastMatchingThisTurn", "", Record::SpellsCast),
    ("DistinctCardTypesCastThisTurn", "", Record::SpellsCast),
    ("SurveilledByYouThisTurn", "", Record::SurveilledCards),
    (
        "Surveilled",
        "first_this_turn: true",
        Record::SurveilledSeats,
    ),
    (
        "BecomesTargetEx",
        "first_time_each_turn: true",
        Record::Targeted,
    ),
];

/// `Amount::EnteredThisTurn` counts moves; the filter of the same name asks
/// for something every game keeps.
const COUNTED_ENTRIES: &str = "EnteredThisTurn { ";

/// A definition as text. One that contains itself would print for ever, so
/// this stops where no card gets to.
struct Printed(String);

impl std::fmt::Write for Printed {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        const ENOUGH: usize = 4 << 20;
        self.0.push_str(text);
        if self.0.len() < ENOUGH {
            Ok(())
        } else {
            Err(std::fmt::Error)
        }
    }
}

fn is_word(byte: Option<&u8>) -> bool {
    byte.is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}

/// Whether `text` has `name` as a word of its own and, in the braces behind
/// it, `field`.
fn says(text: &str, name: &str, field: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let end = at + name.len();
        let alone = !is_word(
            at.checked_sub(1)
                .and_then(|before| text.as_bytes().get(before)),
        ) && (name.ends_with(')') || !is_word(text.as_bytes().get(end)));
        alone && (field.is_empty() || braces(&text[end..]).contains(field))
    })
}

/// The braces `text` begins with.
fn braces(text: &str) -> &str {
    let mut depth = 0_usize;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 && at > 0 {
            return &text[..=at];
        }
    }
    text
}

fn game_with(card: &CardDef) -> GameState {
    let plains = baylee_cards::decks::by_name("Plains").expect("registered fixture");
    let mut preset = baylee_cards::decks::probe_preset(1, plains).expect("a preset");
    preset.house_rules.rules_revision = RULES_REVISION;
    for seat in &mut preset.seats {
        seat.starting_hand = Some(vec![]);
        seat.starting_battlefield.clear();
        seat.deck.truncate(1);
        seat.deck[0].card = card.index;
    }
    GameState::from_preset(&preset, &RegistryLookup)
        .unwrap_or_else(|error| panic!("{}: {error:?}", card.faces[0].name))
}

#[test]
fn every_record_a_card_of_the_pool_reads_is_kept() {
    let mut missing = String::new();
    let mut found = vec![0_usize; Record::ALL.len()];
    for card in baylee_cards::all() {
        let mut printed = Printed(String::new());
        // An error is the length limit; what was printed until then is there.
        let _ = write!(printed, "{card:?}");
        let mut reads: Vec<Record> = READERS
            .iter()
            .filter(|(name, field, _)| says(&printed.0, name, field))
            .map(|&(_, _, record)| record)
            .collect();
        if printed.0.contains(COUNTED_ENTRIES) {
            reads.push(Record::Moves);
        }
        if reads.is_empty() {
            continue;
        }
        let game = game_with(card);
        for record in reads {
            found[record as usize] += 1;
            if !game.keeps(record) {
                let _ = writeln!(missing, "{}: {record:?}", card.faces[0].name);
            }
        }
    }
    assert!(missing.is_empty(), "read and not kept:\n{missing}");
    // A name that has changed would find nothing.
    let never: Vec<_> = Record::ALL
        .into_iter()
        .filter(|record| found[*record as usize] == 0)
        .collect();
    assert!(never.is_empty(), "no card reads {never:?}");
}
