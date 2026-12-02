//! `crates/cards/sets/2006/src/dis/sprouting_phytohydra.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sprouting_phytohydra() -> CardIndex {
    card_index("66847507-f8bb-4266-bd6e-a91c0baf0000")
}

/// Sprouting Phytohydra ({4}{G} 0/2 Plant Hydra):
/// "Defender."
/// "Whenever this creature is dealt damage, you may create a token that's a
/// copy of this creature."
#[test]
fn sprouting_phytohydra_defends_and_may_clone_itself_when_damaged() {
    for accept in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(accept),
            &[sprouting_phytohydra(), index::PRODIGAL_SORCERER],
            &[],
            &[],
            &[],
        );
        let hydra = lk::obj(&e, lk::P0, sprouting_phytohydra());
        assert!(keywords(&e, hydra).contains(KeywordSet::DEFENDER));

        // Ping Sprouting Phytohydra for 1 damage -> triggers MayDo copy creation.
        activate(&mut e, lk::P0, index::PRODIGAL_SORCERER, 0);
        lk::aim(&mut e, &[hydra], &[]);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, accept);
        lk::settle(&mut e);

        let token_copies: Vec<ObjectId> = e
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|id| e.state().object(*id).is_some_and(|o| o.is_token))
            .collect();
        if accept {
            assert_eq!(token_copies.len(), 1);
            assert_eq!(pt(&e, token_copies[0]), (0, 2));
            assert!(keywords(&e, token_copies[0]).contains(KeywordSet::DEFENDER));
        } else {
            assert!(token_copies.is_empty());
        }
    }
}
