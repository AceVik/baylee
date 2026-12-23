//! Q, Stacking the Deck — {2}{R}{R} — Legendary Creature — Q
//! Oracle: When Q enters, shuffle your library, then exile cards from the top of your library until you exile a nonland card. That nonland card gains "Exile a card from your hand: Create a copy of this card. You may cast the copy. Activate only during your turn and only if this card is exiled."
//! Set: TRK #165 — Star Trek | Scryfall ID: dcbe34db-0065-4960-92b8-3ea1d336e803 | Oracle ID: 6866f0a4-5fe6-40d9-bbfc-6f116f4e415d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// What the exiled card gains. The copy is cast for its mana cost while the
/// ability resolves; the card itself stays in exile and can do it again.
/// (`CostPart::ExileFromHand` is paid by the casting of a spell alone.)
static CAST_A_COPY: AbilityDef = activated!(
    cost!(MoveCard(&MoveCost {
        from: CostFrom::YourHand,
        to: CostTo::Exile,
        filter: &Filter::Any
    })),
    &[Effect::Play {
        source: PlaySource::Subject(TargetSpec::ThisObject),
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::Normal,
        cast_only: true,
        copy: true,
        exile_instead_of_graveyard: false,
        optional: true
    }],
    zone = ActivationZone::Exile,
    condition = Some(Condition::YourTurn)
);

card!(
    index = index::Q_STACKING_THE_DECK,
    oracle_id = "6866f0a4-5fe6-40d9-bbfc-6f116f4e415d",
    scryfall_id = "dcbe34db-0065-4960-92b8-3ea1d336e803",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Q, Stacking the Deck",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::Q],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::ShuffleLibrary {
                who: PlayerRel::You
            },
            Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::NONLAND,
                count: Amount::Fixed(1),
                max_revealed: None,
                exile_while_revealing: true,
                found: RevealUntilFound::Exile,
                rest: RevealUntilRest::Exile,
                then: &[Effect::ModifyEvent {
                    modifier: Modifier::GrantActivatedDefinition(&CAST_A_COPY),
                    duration: Duration::Indefinitely
                }]
            }
        ]
    ),],
);
