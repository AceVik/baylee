//! `cards/creatures/mv_5/jean_luc_mon_capitaine.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn jean_luc() -> CardIndex {
    card_index("3855cb66-2e29-4d4b-a752-214843b647ff")
}

fn plus(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    counters_on(e, id, CounterKind::P1P1)
}

/// Casts `card` for this much mana of one colour and lets it resolve.
fn cast(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    mana: (ManaColor, u32),
) -> ObjectId {
    let id = in_hand(e, seat, card).unwrap();
    kit::float(e, seat, &[mana]);
    cast_with_floating(e, seat, card);
    kit::settle(e);
    id
}

/// One counter for each type, not for each creature: the Captain is a Human
/// Officer, the Visionary an Elf Shaman, and the Faerie counts only for the
/// next one. An opponent's creatures count for nothing, and only Faeries of
/// yours get counters.
#[test]
fn each_faerie_gets_a_counter_for_each_type_you_already_had() {
    let mut e = kit::game_now(
        SEED,
        &[
            jean_luc(),
            index::ELVISH_VISIONARY,
            index::LLANOWAR_ELVES,
            index::GLORIOUS_ANTHEM,
        ],
        &[index::SERRA_ANGEL],
        &[
            index::FAERIE_SEER,
            index::SPELLSTUTTER_SPRITE,
            index::SPECTRAL_SAILOR,
        ],
        &[index::FAERIE_MISCREANT],
    );
    // Human Officer, Elf Shaman, Elf Druid: five types.
    let seer = in_hand(&e, P0, index::FAERIE_SEER).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_until_asked(&mut e, P0, index::FAERIE_SEER);
    assert_eq!(plus(&e, seer), 5);
    assert_eq!(pt(&e, seer), (7, 7), "1/1, the Anthem and five counters");
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        panic!("the Seer scries, got {:?}", e.pending());
    };
    assert_eq!(cards.len(), 2);
    e.apply(P0, look_answer(&cards, &[])).unwrap();
    // A Faerie Wizard is there now as well.
    let sprite = in_hand(&e, P0, index::SPELLSTUTTER_SPRITE).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_until_asked(&mut e, P0, index::SPELLSTUTTER_SPRITE);
    assert_eq!(plus(&e, sprite), 7);
    kit::settle(&mut e);
    let sailor = cast(&mut e, P0, index::SPECTRAL_SAILOR, (ManaColor::Blue, 1));
    assert_eq!(plus(&e, sailor), 0, "a Spirit Pirate is no Faerie");
    kit::next_main(&mut e, P1);
    let theirs = cast(&mut e, P1, index::FAERIE_MISCREANT, (ManaColor::Blue, 1));
    assert_eq!(plus(&e, theirs), 0);
}

/// A Borg isn't asked about its types at all, so neither a Drone nor a
/// changeling adds one; a type a Borg shares with another creature counts
/// through the other (ruling). A changeling is a Faerie too.
#[test]
fn a_borg_adds_nothing() {
    let mut e = kit::game_now(
        SEED,
        &[jean_luc(), index::ASSAULT_DRONE, index::AVIAN_CHANGELING],
        &[],
        &[
            index::MOTHDUST_CHANGELING,
            index::SHAPESHARER,
            index::FAERIE_MISCREANT,
        ],
        &[],
    );
    let moth = cast(&mut e, P0, index::MOTHDUST_CHANGELING, (ManaColor::Blue, 1));
    assert_eq!(plus(&e, moth), 2, "Human and Officer");
    let miscreant = cast(&mut e, P0, index::FAERIE_MISCREANT, (ManaColor::Blue, 1));
    assert_eq!(plus(&e, miscreant), 2);
    let sharer = cast(&mut e, P0, index::SHAPESHARER, (ManaColor::Blue, 2));
    assert_eq!(plus(&e, sharer), 4, "and Faerie and Rogue");
}

/// "Already": two that enter together don't see each other, whether they are
/// cards or tokens (ruling). One that came before is seen.
#[test]
fn faeries_entering_together_do_not_count_each_other() {
    let mut e = kit::game_now(
        SEED,
        &[jean_luc()],
        &[],
        &[
            index::RETURN_TO_THE_RANKS,
            index::FAERIE_MISCREANT,
            index::SPELLSTUTTER_SPRITE,
        ],
        &[],
    );
    let miscreant = kit::into_graveyard(&mut e, P0, index::FAERIE_MISCREANT);
    let sprite = kit::into_graveyard(&mut e, P0, index::SPELLSTUTTER_SPRITE);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, index::RETURN_TO_THE_RANKS);
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    kit::aim(&mut e, &[miscreant, sprite], &[]);
    kit::aim(&mut e, &[], &[]); // nobody convokes
    kit::settle(&mut e);
    for faerie in [miscreant, sprite] {
        assert_eq!(kit::zone_of(&e, faerie), Zone::Battlefield);
        assert_eq!(plus(&e, faerie), 2, "Human and Officer, no Rogue or Wizard");
    }

    let mut e = kit::game_now(SEED, &[jean_luc()], &[], &[index::SHADOW_PUPPETEERS], &[]);
    let first = cast(&mut e, P0, index::SHADOW_PUPPETEERS, (ManaColor::Blue, 7));
    assert_eq!(plus(&e, first), 2);
    let tokens: Vec<u16> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|id| e.state().object(**id).unwrap().card.is_none())
        .map(|id| plus(&e, *id))
        .collect();
    assert_eq!(tokens, [4, 4], "a Faerie Wizard more, and no Rogue yet");
}

/// The ability has to be there already: put onto the battlefield together with
/// the Captain a Faerie gets nothing. A Captain who is a Faerie gets nothing
/// from that ability either (ruling).
#[test]
fn the_captain_has_to_be_there_first() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[jean_luc(), index::FAERIE_MISCREANT, index::LIVING_DEATH],
        &[],
    );
    let captain = kit::into_graveyard(&mut e, P0, jean_luc());
    let miscreant = kit::into_graveyard(&mut e, P0, index::FAERIE_MISCREANT);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 3)],
    );
    kit::cast_at(&mut e, P0, index::LIVING_DEATH, &[], &[]);
    assert_eq!(kit::zone_of(&e, captain), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, miscreant), Zone::Battlefield);
    assert_eq!(plus(&e, miscreant), 0);

    let mut e = kit::game_now(
        SEED,
        &[index::MASKWOOD_NEXUS],
        &[],
        &[jean_luc(), index::GRIZZLY_BEARS],
        &[],
    );
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    let captain = in_hand(&e, P0, jean_luc()).unwrap();
    cast_with_floating(&mut e, P0, jean_luc());
    kit::settle(&mut e);
    assert_eq!(plus(&e, captain), 0);
}

/// What counts is what it enters as (CR 614.12): a Clone of a Faerie is one.
#[test]
fn a_clone_enters_as_a_faerie() {
    let mut e = kit::game_now(
        SEED,
        &[jean_luc()],
        &[index::FAERIE_MISCREANT],
        &[index::CLONE],
        &[],
    );
    let theirs = kit::obj(&e, P1, index::FAERIE_MISCREANT);
    let clone = in_hand(&e, P0, index::CLONE).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_until_asked(&mut e, P0, index::CLONE);
    kit::resolve_with(&mut e, &[theirs]);
    assert_eq!(pt(&e, clone), (3, 3), "1/1 and two counters");
}

/// A Faerie that is no creature is a Faerie you control too. Doubling Season
/// doubles what the Captain adds, and a Faerie entering under your control
/// for an opponent's card counts as yours.
#[test]
fn any_faerie_permanent_and_any_more_counters() {
    let mut e = kit::game_now(
        SEED,
        &[jean_luc(), index::DOUBLING_SEASON],
        &[],
        &[index::BITTERBLOSSOM],
        &[],
    );
    let blossom = cast(&mut e, P0, index::BITTERBLOSSOM, (ManaColor::Black, 2));
    assert_eq!(plus(&e, blossom), 4, "twice Human and Officer");
}

/// Flying, 5/3.
#[test]
fn the_captain_flies() {
    let mut e = kit::game_now(SEED, &[jean_luc()], &[index::GRIZZLY_BEARS], &[], &[]);
    let captain = kit::obj(&e, P0, jean_luc());
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, captain), (5, 3));
    let offer = kit::attack(&mut e, &[captain]);
    assert!(!kit::may_block(&offer, bears, captain));
}
