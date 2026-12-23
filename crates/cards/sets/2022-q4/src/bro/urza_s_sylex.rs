//! Urza's Sylex — {3} — Legendary Artifact
//! Oracle: {2}{W}{W}, {T}, Exile Urza's Sylex: Each player chooses six lands they control. Destroy all other permanents. Activate only as a sorcery.
//! Oracle: When Urza's Sylex is put into exile from the battlefield, you may pay {2}. If you do, search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
//! Set: BRO #40 — The Brothers' War | Scryfall ID: 3000d1c6-dbb3-4e65-b428-dbf167bb8797 | Oracle ID: fb4d99c2-daec-430a-9ca2-5a178a96618b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// Six lands each, and everything else goes at once.
static SIX_LANDS: GroupChoice = GroupChoice {
    players: PlayerRel::EachPlayer,
    you_choose: false,
    from_you: false,
    picks: &[GroupPick {
        filter: &Filter::LAND,
        count: Amount::Fixed(6),
        up_to: false,
        or_hand: false,
    }],
    falls_on: FallsOn::TheRest(&Filter::Any),
    fate: Fate::Destroy,
};

card!(
    index = index::URZA_S_SYLEX,
    oracle_id = "fb4d99c2-daec-430a-9ca2-5a178a96618b",
    scryfall_id = "3000d1c6-dbb3-4e65-b428-dbf167bb8797",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Urza's Sylex",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        activated!(
            cost!("{2}{W}{W}", TapSelf, ExileSelf),
            &[Effect::ChooseThenAllAtOnce(&SIX_LANDS)],
            timing = ActivationTiming::SorcerySpeed
        ),
        triggered!(
            Trigger::ExiledFromBattlefield(&Filter::This),
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{2}"),
                effects: &[Effect::SearchLibrary {
                    filter: &Filter::PLANESWALKER,
                    finds: &[Find::HAND],
                    optional: false
                }]
            }]
        ),
    ],
);
