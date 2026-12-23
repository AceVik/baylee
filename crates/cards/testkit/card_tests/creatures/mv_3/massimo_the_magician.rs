//! Massimo: every creature that enters may learn a spell for one mana.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const MASSIMO: CardIndex = index::MASSIMO_THE_MAGICIAN;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const BLESSING: CardIndex = index::CHAPLAIN_S_BLESSING;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const DIVINATION: CardIndex = index::DIVINATION;

/// Casts `creature`, which learns `spell` (or nothing) from the graveyard.
fn enters(
    e: &mut Engine<RegistryLookup>,
    creature: CardIndex,
    mana: &[(ManaColor, u32)],
    choices: &[ObjectId],
    spell: Option<ObjectId>,
) -> ObjectId {
    kit::float(e, P0, mana);
    cast_with_floating(e, P0, creature);
    assert_eq!(pass_until_targets(e, P0), choices);
    kit::aim(e, spell.as_slice(), &[]);
    kit::settle(e);
    kit::obj(e, P0, creature)
}

/// Both attack and hit; each ability offers its own card and no other.
fn both_hit(e: &mut Engine<RegistryLookup>, attackers: [ObjectId; 2], spells: [ObjectId; 2]) {
    kit::attack(e, &attackers);
    let mut offered = Vec::new();
    for _ in 0..2 {
        let (player, options) = kit::card_choice(e);
        assert_eq!((player, options.len()), (P0, 1));
        offered.push(options[0]);
        kit::choose(e, &options);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            kit::aim(e, &[], &[P1]);
        }
    }
    kit::through_combat(e);
    offered.sort_unstable();
    let mut spells = spells.to_vec();
    spells.sort_unstable();
    assert_eq!(offered, spells);
}

/// "Whenever Massimo or another creature you control enters, exile up to one
/// target instant or sorcery card with mana value 1 from your graveyard. If a
/// card is exiled this way, that creature gains '…copy the exiled card. You may
/// cast the copy without paying its mana cost.'" The card stays, for every hit.
#[test]
fn each_creature_casts_copies_of_the_card_it_learned() {
    let hand = [MASSIMO, BEARS, BLESSING, BOLT, DIVINATION];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let [blessing, bolt, _] =
        [BLESSING, BOLT, DIVINATION].map(|card| kit::into_graveyard(&mut e, P0, card));
    let mana = [ManaColor::Blue, ManaColor::Red, ManaColor::White].map(|color| (color, 1));
    let massimo = enters(&mut e, MASSIMO, &mana, &[blessing, bolt], Some(blessing));
    let bears = enters(&mut e, BEARS, &[(ManaColor::Green, 2)], &[bolt], Some(bolt));
    assert_eq!(
        [blessing, bolt].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );
    for turn in 1..=2 {
        kit::next_main(&mut e, P0);
        both_hit(&mut e, [massimo, bears], [blessing, bolt]);
        assert_eq!(kit::life(&e, P0), 20 + 5 * turn);
        assert_eq!(kit::life(&e, P1), 20 - (3 + 2 + 3) * turn);
        assert_eq!(
            [blessing, bolt].map(|id| kit::zone_of(&e, id)),
            [Zone::Exile; 2]
        );
    }
}

/// "Up to one", and "if a card is exiled this way": without one it gains
/// nothing.
#[test]
fn a_creature_that_learned_nothing_only_hits() {
    let mut e = kit::game_now(SEED, &[], &[], &[MASSIMO, BOLT], &[]);
    let bolt = kit::into_graveyard(&mut e, P0, BOLT);
    let mana = [ManaColor::Blue, ManaColor::Red, ManaColor::White].map(|color| (color, 1));
    let massimo = enters(&mut e, MASSIMO, &mana, &[bolt], None);
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[massimo]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
}
