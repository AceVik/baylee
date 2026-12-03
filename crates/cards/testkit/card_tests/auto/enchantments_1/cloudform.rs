//! `Cloudform` — ETB becomes an Aura with enchant creature, manifests top card
//! of your library, attaches to it, and grants flying and hexproof.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::{index, subtypes};

#[test]
fn cloudform_manifests_becomes_aura_attaches_and_grants_flying_and_hexproof() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(921, index::GRIZZLY_BEARS)
        .battlefield(0, &[island(), island(), island()])
        .hand(0, &[index::CLOUDFORM])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p0));

    let lib_before = library_size(&engine, p0);
    for source in all_on_battlefield(&engine, p0, island()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source })
            .unwrap();
    }
    let spell = in_hand(&engine, p0, index::CLOUDFORM).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        library_size(&engine, p0),
        lib_before - 1,
        "Cloudform's ETB must manifest the top card of P0's library",
    );
    let cloudform = on_battlefield(&engine, p0, index::CLOUDFORM)
        .expect("Cloudform stays on battlefield attached to the manifested creature");
    let cf_chars = engine.state().object(cloudform).unwrap().characteristics();
    assert!(
        cf_chars.subtypes.contains(subtypes::enchantment::AURA),
        "Cloudform must gain the Aura subtype",
    );

    let manifested = engine
        .state()
        .object(cloudform)
        .unwrap()
        .attached_to
        .expect("Cloudform must be attached to the manifested creature");
    let m_obj = engine.state().object(manifested).unwrap();
    assert!(m_obj.status.contains(baylee_engine::object::Status::FACE_DOWN), "manifested permanent enters face down");
    assert_eq!(m_obj.controller, p0);

    let m_chars = engine.state().object(manifested).unwrap().characteristics();
    assert_eq!((m_chars.power, m_chars.toughness), (Some(2), Some(2)));
    assert!(
        m_chars.keywords.contains(KeywordSet::FLYING),
        "enchanted manifested creature must have flying",
    );
    assert!(
        m_chars.keywords.contains(KeywordSet::HEXPROOF),
        "enchanted manifested creature must have hexproof",
    );
}
