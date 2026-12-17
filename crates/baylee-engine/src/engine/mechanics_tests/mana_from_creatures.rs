//! `Filter::ManaFromSpentAtLeast` (CR 106.3, 601.2h): "whenever you cast a
//! creature spell, if three or more mana from creatures was spent to cast it"
//! (Inga and Esika), and "if mana from a Treasure was spent to cast it". Each
//! unit of mana keeps whether its source was a creature or a Treasure as it
//! made the mana (`ManaProvenance::from_creature`, `from_treasure`), and the
//! cast trigger counts the units the spell's payment spent.
//!
//! The creature fact is kept at every rules revision and hashed only from
//! revision 3 (`COMPAT(rules_revision 3)`): a record from before keeps every
//! hash, which the last test holds.

use super::*;
use baylee_cards_dsl::{CostPart, Filter, SpentManaSource, Trigger};
use baylee_core::generated::subtypes;

const DORK: u32 = 7720;
const WATCHER: u32 = 7721;
const BIG: u32 = 7722;
const TREASURE: u32 = 7723;
const BAUBLE_WATCHER: u32 = 7724;
const TRINKET: u32 = 7725;
const ARBOR: u32 = 7726;
const PET: u32 = 7727;

/// "Sacrifice this creature: Add {G}." (a Blood Pet's shape)
static PET_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::mana_ability!(
    Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::SacrificeSelf],
    },
    &[Effect::mana(baylee_core::mana::ManaColor::Green, 1)]
)];

static DORK_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::mana_ability!(
    baylee_cards_dsl::cost!(TapSelf),
    &[Effect::mana(baylee_core::mana::ManaColor::Green, 1)]
)];

static THREE_FROM_CREATURES: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ManaFromSpentAtLeast(SpentManaSource::Creature, 3),
]);
/// "Whenever a creature spell is cast, if three or more mana from creatures
/// was spent to cast it, you gain 1 life."
static WATCHER_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::triggered!(
    Trigger::SpellCast(&THREE_FROM_CREATURES),
    &[Effect::gain_life(1)]
)];

static TREASURE_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::mana_ability!(
    Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::TapSelf, CostPart::SacrificeSelf],
    },
    &[Effect::mana(baylee_core::mana::ManaColor::Colorless, 1)]
)];

static ONE_FROM_A_TREASURE: Filter = Filter::ManaFromSpentAtLeast(SpentManaSource::Treasure, 1);
/// "Whenever a spell is cast, if mana from a Treasure was spent to cast it,
/// you gain 5 life."
static BAUBLE_WATCHER_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::triggered!(
    Trigger::SpellCast(&ONE_FROM_A_TREASURE),
    &[Effect::gain_life(5)]
)];

fn defs() -> Vec<&'static CardDef> {
    let mut treasure = face("Treasure", "{0}", TypeSet::ARTIFACT);
    treasure.subtypes = Box::leak(Box::new([subtypes::artifact::TREASURE]));
    // A land that is a creature (Dryad Arbor's shape), tapping for {G}.
    let mut arbor = land_face("Arbor");
    arbor.types = TypeSet::LAND.union(TypeSet::CREATURE);
    arbor.power = Some(1);
    arbor.toughness = Some(1);
    vec![
        card(
            DORK,
            creature_face("Dork", "{0}", 1, 1),
            KeywordSet::EMPTY,
            DORK_ABILITIES,
        ),
        card(
            WATCHER,
            face("Watcher", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            WATCHER_ABILITIES,
        ),
        card(
            BIG,
            creature_face("Big", "{3}", 3, 3),
            KeywordSet::EMPTY,
            &[],
        ),
        card(TREASURE, treasure, KeywordSet::EMPTY, TREASURE_ABILITIES),
        card(
            BAUBLE_WATCHER,
            face("Bauble Watcher", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            BAUBLE_WATCHER_ABILITIES,
        ),
        card(
            TRINKET,
            face("Trinket", "{1}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(ARBOR, arbor, KeywordSet::EMPTY, DORK_ABILITIES),
        card(
            PET,
            creature_face("Pet", "{0}", 1, 1),
            KeywordSet::EMPTY,
            PET_ABILITIES,
        ),
    ]
}

/// Taps each of `sources` for its printed mana ability (ability 0).
fn tap(engine: &mut Bench, sources: &[ObjectId]) {
    for &source in sources {
        activate(engine, me(), source, 0);
    }
}

fn cast(engine: &mut Bench, index: u32) {
    let card = objects(engine, ZoneLocation::Hand(me()), index)[0];
    let (_, legal) = offer(engine);
    assert!(legal.castable.contains(&card), "{index} is castable");
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the spell is cast");
    settle(engine, me());
}

fn board(revision: u16, battlefield: &[u32], hand: &[u32]) -> Bench {
    let mut engine = bench_at(
        revision,
        7720,
        defs(),
        [Seat::with(battlefield).holding(hand), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

/// Three mana, each from a creature's own ordinary {T}: Add {G}: the cast
/// trigger's "if" holds, at revision 0 as at the current one.
#[test]
fn three_creature_mana_spent_on_a_creature_spell_meets_the_bound() {
    for revision in [0, baylee_core::preset::RULES_REVISION] {
        let mut engine = board(revision, &[WATCHER, DORK, DORK, DORK], &[BIG]);
        let dorks = objects(&engine, ZoneLocation::Battlefield, DORK);
        tap(&mut engine, &dorks);
        let before = life(&engine, me());
        cast(&mut engine, BIG);
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BIG).len(),
            1,
            "Big resolved"
        );
        assert_eq!(life(&engine, me()), before + 1, "revision {revision}");
    }
}

/// Two creature mana and a land's: two from creatures, not three.
#[test]
fn two_creature_mana_and_a_lands_fall_short() {
    let mut engine = board(
        baylee_core::preset::RULES_REVISION,
        &[WATCHER, DORK, DORK, forest()],
        &[BIG],
    );
    let dorks = objects(&engine, ZoneLocation::Battlefield, DORK);
    tap(&mut engine, &dorks);
    float_all(&mut engine, me());
    let before = life(&engine, me());
    cast(&mut engine, BIG);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, BIG).len(), 1);
    assert_eq!(
        life(&engine, me()),
        before,
        "two from creatures is not three"
    );
}

/// A Treasure's mana is mana from a Treasure, though the Treasure is gone by
/// the time it is spent (sacrificed to make it); a land's is not.
#[test]
fn mana_from_a_sacrificed_treasure_is_from_a_treasure() {
    let mut engine = board(
        baylee_core::preset::RULES_REVISION,
        &[BAUBLE_WATCHER, TREASURE, forest()],
        &[TRINKET, TRINKET],
    );
    float_all(&mut engine, me());
    let before = life(&engine, me());
    cast(&mut engine, TRINKET);
    assert_eq!(life(&engine, me()), before, "a Forest is no Treasure");

    let treasure = the(&engine, ZoneLocation::Battlefield, TREASURE);
    tap(&mut engine, &[treasure]);
    assert!(objects(&engine, ZoneLocation::Battlefield, TREASURE).is_empty());
    cast(&mut engine, TRINKET);
    assert_eq!(life(&engine, me()), before + 5);
}

/// The PM's condition for rules revision 3: a game below it hashes exactly
/// as before, the creature fact present or not; from revision 3 the hash
/// tells the two apart. Three Dorks' mana floats, unspent, while it is
/// asked.
#[test]
fn the_creature_fact_is_hashed_only_from_revision_3() {
    for (revision, hashed) in [(0, false), (2, false), (3, true)] {
        let mut engine = board(revision, &[DORK, DORK, DORK], &[]);
        let dorks = objects(&engine, ZoneLocation::Battlefield, DORK);
        tap(&mut engine, &dorks);
        let kept: Vec<(u32, crate::mana_provenance::ManaProvenance)> = engine
            .state()
            .restriction_info
            .iter()
            .filter(|(_, p)| p.from_creature)
            .map(|(id, p)| (*id, *p))
            .collect();
        assert_eq!(kept.len(), 3, "each Dork's mana remembers its creature");
        // Both hashes are taken of the same handle, after the one
        // invalidation the harness's access makes.
        let state = engine.dev_state_mut(me()).expect("the harness may set up");
        let with_fact = state.snapshot_hash();
        for (id, provenance) in &kept {
            state.keep_provenance(*id, *provenance);
        }
        assert_eq!(
            state.snapshot_hash(),
            with_fact,
            "keeping it again changes nothing"
        );
        for (id, mut provenance) in kept {
            provenance.from_creature = false;
            state.keep_provenance(id, provenance);
        }
        let without_fact = state.snapshot_hash();
        assert_eq!(
            with_fact != without_fact,
            hashed,
            "revision {revision}: the creature fact is hashed: {hashed}"
        );
    }
}

/// A land that is a creature makes mana from a creature; so does a creature
/// sacrificed to make it, though it is gone by the time the mana is spent
/// (the fact is taken as the mana is made).
#[test]
fn a_creature_land_and_a_sacrificed_creature_make_mana_from_creatures() {
    let mut engine = board(
        baylee_core::preset::RULES_REVISION,
        &[WATCHER, ARBOR, PET, DORK],
        &[BIG],
    );
    let arbor = the(&engine, ZoneLocation::Battlefield, ARBOR);
    let pet = the(&engine, ZoneLocation::Battlefield, PET);
    let dork = the(&engine, ZoneLocation::Battlefield, DORK);
    tap(&mut engine, &[arbor, pet, dork]);
    assert!(
        objects(&engine, ZoneLocation::Battlefield, PET).is_empty(),
        "the Pet was sacrificed for its mana"
    );
    let before = life(&engine, me());
    cast(&mut engine, BIG);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, BIG).len(), 1);
    assert_eq!(life(&engine, me()), before + 1, "three mana from creatures");
}
