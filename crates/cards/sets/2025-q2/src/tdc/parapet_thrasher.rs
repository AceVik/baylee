//! Parapet Thrasher — {2}{R}{R} — Creature — Dragon
//! Oracle: Flying
//! Oracle: Whenever one or more Dragons you control deal combat damage to an opponent, choose one that hasn't been chosen this turn —
//! Oracle: • Destroy target artifact that opponent controls.
//! Oracle: • This creature deals 4 damage to each other opponent.
//! Oracle: • Exile the top card of your library. You may play it this turn.
//! Set: TDC #36 — Tarkir: Dragonstorm Commander | Scryfall ID: 6d3ba135-e8d6-443a-952b-5c93edb4523c | Oracle ID: 722e23d5-4f2a-43cd-bbd5-baf56b76e68d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_DRAGONS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DRAGON),
    Filter::ControlledByYou,
]);

card!(
    index = index::PARAPET_THRASHER,
    oracle_id = "722e23d5-4f2a-43cd-bbd5-baf56b76e68d",
    scryfall_id = "6d3ba135-e8d6-443a-952b-5c93edb4523c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Parapet Thrasher",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[modal_triggered!(
        Trigger::DamageAtOnce {
            source: &YOUR_DRAGONS,
            to: DealtTo::Player(PlayerRel::Opponent),
            combat: Some(true),
            once: OncePer::Recipient
        },
        &[
            mode!(
                &[Effect::destroy(TargetSpec::ObjectOfEventPlayer(
                    &Filter::ARTIFACT
                ))],
                targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
                    &Filter::ARTIFACT
                )))
            ),
            mode!(&[Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::Player(PlayerRel::OtherOpponents)
            }]),
            mode!(&[Effect::ExileTopWithPermission {
                who: PlayerRel::You,
                count: Amount::Fixed(1),
                permission: ExilePermission::play(PlayWindow::ThisTurn)
            }])
        ],
        restriction = ModalRestriction::OncePerTurn
    ),],
);
