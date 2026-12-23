//! Jadzi, Oracle of Arcavios // Journey to the Oracle — {6}{U}{U} — Legendary Creature — Human Wizard // Sorcery
//! Oracle: Discard a card: Return Jadzi to its owner's hand.
//! Oracle: Magecraft — Whenever you cast or copy an instant or sorcery spell, reveal the top card of your library. If it's a nonland card, you may cast it by paying {1} rather than paying its mana cost. If it's a land card, put it onto the battlefield.
//! Oracle: You may put any number of land cards from your hand onto the battlefield. Then if you control eight or more lands, you may discard a card. If you do, return Journey to the Oracle to its owner's hand.
//! Set: STX #151 — Strixhaven: School of Mages | Scryfall ID: d7148d24-373e-4485-860b-c3429c2337f2 | Oracle ID: ca79cd3f-13ba-4d11-b885-48a504ae69aa
//! Face: Jadzi, Oracle of Arcavios — {6}{U}{U} — Legendary Creature — Human Wizard
//! Face: Journey to the Oracle — {2}{G}{G} — Sorcery
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_INSTANT_OR_SORCERY: Filter =
    Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::ControlledByYou]);

card!(
    index = index::JADZI_ORACLE_OF_ARCAVIOS,
    oracle_id = "ca79cd3f-13ba-4d11-b885-48a504ae69aa",
    scryfall_id = "d7148d24-373e-4485-860b-c3429c2337f2",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Jadzi, Oracle of Arcavios",
            mana_cost = mana!("{6}{U}{U}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
            power = Some(5),
            toughness = Some(5),
            abilities = &[
                activated!(
                    cost!(Discard(&Filter::Any)),
                    &[Effect::bounce(TargetSpec::ThisObject)]
                ),
                triggered!(
                    Trigger::SpellCastOrCopied(&YOUR_INSTANT_OR_SORCERY),
                    &[Effect::RevealTop {
                        player: PlayerRel::You,
                        count: Amount::Fixed(1),
                        filter: &Filter::NONLAND,
                        if_matches: &[Effect::Play {
                            source: PlaySource::Subject(TargetSpec::EventObject),
                            filter: &Filter::Any,
                            controller: PlayerRel::You,
                            count: PlayCount::One,
                            cost: PlayCostMode::Alternative(mana!("{1}")),
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        }],
                        otherwise: &[Effect::MoveAndModify {
                            subject: MoveSubject::Target(TargetSpec::EventObject),
                            expected_origin: Some(ZoneRef::Library),
                            blink: false,
                            owner_control: false,
                            tapped: false,
                            face: None,
                            counters: None,
                            modifiers: &[],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
                        }]
                    }]
                ),
            ],
        ),
        face!(
            name = "Journey to the Oracle",
            mana_cost = mana!("{2}{G}{G}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(&[
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::LAND,
                    min: 0,
                    max: Amount::Fixed(255),
                    reveal_chosen: false,
                    movement: ChooseMove::Battlefield { tapped: false },
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                },
                Effect::IfCondition {
                    condition: Condition::ControlCount(&Filter::LAND, 8),
                    then: &[Effect::PlayerMayPayCostThen {
                        player: PlayerRel::You,
                        cost: &CostPart::Discard(&Filter::Any),
                        effect: &Effect::bounce(TargetSpec::ThisObject)
                    }],
                    otherwise: &[]
                },
            ])],
        ),
    ],
);
