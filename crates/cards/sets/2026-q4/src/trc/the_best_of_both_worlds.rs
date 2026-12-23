//! The Best of Both Worlds — {4}{W}{U} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — Assimilate target nonartifact creature an opponent controls. (Gain control of it and put a +1/+1 counter on it. It's a Borg artifact creature and loses all other creature types.)
//! Oracle: II — Artifact creatures you control get +2/+2 until end of turn.
//! Oracle: III — Exile the Borg assimilated with this Saga, then return it to the battlefield under its owner's control.
//! Set: TRC #83 — Star Trek Commander | Scryfall ID: 3fb0d788-8e6a-4109-bd0a-d245866a6dcb | Oracle ID: a53d9c36-a033-450b-a095-7645876c9ef3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_NONARTIFACT: Filter = Filter::And(&[
    Filter::OPPONENT_CREATURE,
    Filter::LacksType(TypeSet::ARTIFACT),
]);
static YOUR_ARTIFACT_CREATURE: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ControlledByYou]);

const VICTIM: TargetSpec = TargetSpec::Object(&THEIR_NONARTIFACT);

card!(
    index = index::THE_BEST_OF_BOTH_WORLDS,
    oracle_id = "a53d9c36-a033-450b-a095-7645876c9ef3",
    scryfall_id = "3fb0d788-8e6a-4109-bd0a-d245866a6dcb",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Best of Both Worlds",
        mana_cost = mana!("{4}{W}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        // Assimilate a permanent (CR 701.72a), and keep it as the one
        // assimilated with this Saga (CR 701.72c).
        chapter!(
            1,
            &[
                Effect::continuous(&Filter::This, Modifier::GainControl, Duration::Indefinitely),
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::ModifyTargets {
                    modifier: Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
                    duration: Duration::Indefinitely
                },
                Effect::ModifyTargets {
                    modifier: Modifier::ReplaceCreatureTypes(subtypes::creature::BORG),
                    duration: Duration::Indefinitely
                },
                Effect::LinkPermanent { target: VICTIM },
            ],
            targets = Some(TargetReq::one(VICTIM))
        ),
        chapter!(
            2,
            &[Effect::PumpFilter {
                filter: &YOUR_ARTIFACT_CREATURE,
                controlled_by: None,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        chapter!(
            3,
            &[Effect::MoveAndModify {
                subject: MoveSubject::AllInZone {
                    zone: ZoneSel::LinkedPermanents,
                    filter: &Filter::Any
                },
                expected_origin: Some(ZoneRef::Battlefield),
                blink: true,
                owner_control: true,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }]
        ),
    ],
);
