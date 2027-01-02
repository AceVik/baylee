//! Exact population of target checks that require information outside the view.

use super::*;

/// The first leaf of a filter tree that the target count cannot read, if any.
///
/// Structural rather than object-fed, because [`Filter::And`] stops at the
/// first part that does not match. That is sound where it lives — a false
/// part makes the whole false whatever the rest would have said — and
/// wrong for a census, which would count the parts it skipped as read. So
/// the composites are walked here and *which leaves are unreadable* stays
/// [`matches_at`]'s own answer, in one place, rather than a second list that
/// could drift away from it. It is asked as `count` asks it, with X still
/// open; behind an attachment as the reader asks there, with no X at all.
pub(super) fn unreadable_leaf<'f>(
    view: &PlayerView,
    probe: &PublicObject,
    filter: &'f Filter,
) -> Option<&'f Filter> {
    unreadable_leaf_at(view, probe, filter, Walk::BEFORE_X)
}

fn unreadable_leaf_at<'f>(
    view: &PlayerView,
    probe: &PublicObject,
    filter: &'f Filter,
    walk: Walk,
) -> Option<&'f Filter> {
    match filter {
        Filter::And(parts) | Filter::Or(parts) => parts
            .iter()
            .find_map(|p| unreadable_leaf_at(view, probe, p, walk)),
        Filter::ByGift {
            ordinary,
            promised: other,
        }
        | Filter::ByOptionalCost {
            ordinary,
            paid: other,
        } => unreadable_leaf_at(view, probe, ordinary, walk)
            .or_else(|| unreadable_leaf_at(view, probe, other, walk)),
        Filter::Not(f) | Filter::SharesNameWithPermanent(f) => {
            unreadable_leaf_at(view, probe, f, walk)
        }
        Filter::AttachedTo(f) | Filter::HasAttached(f) => {
            unreadable_leaf_at(view, probe, f, Walk::STRICT)
        }
        leaf => matches_at(view, probe, leaf, walk)
            .is_none()
            .then_some(leaf),
    }
}

/// The structural census must distinguish readable and unknown leaves in
/// both directions, even when another predicate short-circuits first. An
/// injection that only went red would show an assertion runs, not that it
/// discriminates.
///
/// The unreadable one is deliberately hidden *behind a leaf that does not
/// match*, which is the case an object-fed census misses. The third
/// assertion is why this test is not paranoia: it shows [`matches`]
/// answering that same filter `Some(false)` without complaint, because
/// [`Filter::And`] returns at the first false part and never reaches the
/// history leaf. The structural census must find it even though
/// the probe already failed the first leaf.
///
/// The X leaf was the unreadable one here until the count learnt to ask
/// "for some X" (CR 601.2b before CR 601.2c); it is held as readable now.
#[test]
fn the_census_tells_a_filter_it_can_read_from_one_it_cannot() {
    // Both first in the body, where clippy wants an item, and where they
    // read as the two cases this test is about.
    static READABLE: Filter =
        Filter::And(&[Filter::HasType(TypeSet::CREATURE), Filter::ControlledByYou]);

    static BLIND: Filter = Filter::And(&[
        // False for the probe, so a short-circuiting reader stops here
        // and never asks about the turn's damage behind it.
        Filter::HasType(TypeSet::LAND),
        Filter::DealtDamageThisTurn,
    ]);
    static OPEN_X: Filter = Filter::And(&[Filter::HasType(TypeSet::LAND), Filter::CmcExactlyX]);
    static RELATIVE_PAIR: Filter = Filter::And(&[
        Filter::HasType(TypeSet::LAND),
        Filter::SharesCreatureTypeWithOtherTarget,
    ]);

    let probe = printed(1, 0, "Grizzly Bears", 0);
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![probe.clone()])
        .build();

    assert!(unreadable_leaf(&view, &probe, &READABLE).is_none());
    assert!(unreadable_leaf(&view, &probe, &OPEN_X).is_none());

    assert!(matches!(
        unreadable_leaf(&view, &probe, &BLIND),
        Some(Filter::DealtDamageThisTurn)
    ));

    // The hazard is real and not hypothetical: asking `matches` alone
    // reads the same filter as a clean `false`.
    assert_eq!(matches(&view, &probe, &BLIND), Some(false));
    assert_eq!(
        matches(&view, &probe, &Filter::SharesCreatureTypeWithOtherTarget),
        None
    );
    assert!(matches!(
        unreadable_leaf(&view, &probe, &RELATIVE_PAIR),
        Some(Filter::SharesCreatureTypeWithOtherTarget)
    ));
}

/// Exact unread spell-target membership (`min >= 1`) that genuinely requires
/// turn history (`DealtDamageThisTurn`, `EnteredThisTurn`, `EnteredCurrentZoneThisTurn`,
/// `PutIntoGraveyardThisTurn`, `BlockedThisTurn`, `BlockedThisTurnBy`,
/// `PlayerWhoAttackedThisTurn`, `CastFromZone`), the source of an activated
/// ability on the stack (`ActivatedAbilityFrom` and `AbilityFrom` with a filter
/// of their own), what a spell targets (`TargetsYou`), a keyword ability
/// (`WithAbility`),
/// team membership (`ControlledByYourTeam`), or wire-untranslated counters (`CountersAtLeast`).
///
/// An X the spell has not announced is none of these: the count asks for some
/// X, and [`crate::xpreview`] lights what the number on the dial would take.
/// Nor is the kind of an ability on the stack, where a card or token prints
/// it (`super::stack_ability`).
const EXPECTED_BLIND: [&str; 21] = [
    "Avenging Arrow",
    "Backslide",
    "Combo Attack",
    "Cradle to Grave",
    "Crushing Pain",
    "Emerald Dragon",
    "Executioner's Swing",
    "Fatal Blow",
    "Fire and Brimstone",
    "Glyph of Delusion",
    "Grim Return",
    "Hindering Light",
    "Interdict",
    "Laquatus's Disdain",
    "Mirrodin Avenged",
    "Mutant's Prey",
    "Reenact the Crime",
    "Rust",
    "Sizzling Barrage",
    "Thraben Exorcism",
    "You Are Already Dead",
];

/// How much of the pool [`provably_targetless`] can actually reach.
///
/// This replaces three frozen numbers that used to sit in the module
/// header and in `docs/client.md`. They were measured once and a card
/// batch moved the pool under them the same week, which is the argument
/// for measuring here instead: the population is what the claim is about,
/// so the test re-counts it and the prose names the buckets.
///
/// The unit is a **spell ability**, not a card: one card may carry two,
/// and `blind` below is deduplicated for the report alone and never
/// counted, because three numbers in two units look exactly like three
/// numbers in one.
/// **Both numbers, because a fix that erases what it fixed leaves its own
/// size invisible.** The `CardInGraveyard` arm landed in the same commit
/// as this sweep and took the blind bucket from **2 to 0**: Reanimate and
/// Sevinne's Reclamation, the two spells in this pool that target a card
/// in a graveyard and require at least one. Entreat the Dead is not among
/// them and that is correct — it asks for `x_targets`, so `min` is 0 and
/// "up to X" is cast with none.
///
/// Measured 20.09.2026: 218 spell abilities require a target, 31 can
/// never be targetless, provable 185 -> 187, blind 2 -> 0.
#[test]
fn the_pools_targets_are_a_population_this_client_can_read() {
    // Two seats, because `Filter::ControlledByOpponent` refuses to answer
    // at any other table size. And one well-formed permanent, because on
    // an empty battlefield `count` never calls `matches` at all and would
    // report every filter in the pool as readable — a census that
    // inspected nothing, which is the failure this test exists to notice.
    //
    // And an activated ability on the stack, for the specs that point at
    // one: asked of a creature, "activated ability from an artifact" is
    // answered "no, a creature" without a word about its source.
    let probe = printed(1, 0, "Grizzly Bears", 0);
    let activated = stack_ability::tests::row(
        "Prodigal Sorcerer",
        stack_ability::tests::index_of("Prodigal Sorcerer", |def| {
            matches!(def, AbilityDef::Activated { .. })
        }),
    );
    let view = ViewBuilder::new(2)
        .with_battlefield(0, vec![probe.clone()])
        .with_stack(vec![activated.clone()])
        .build();

    let (mut always, mut provable, mut unread) = (0usize, 0usize, 0usize);
    let mut blind: Vec<String> = Vec::new();
    let mut blind_names = Vec::new();

    for def in baylee_cards::all() {
        for face in 0..def.faces.len() {
            for ability in def.abilities_for_face(face) {
                let AbilityDef::Spell {
                    targets: Some(req), ..
                } = ability
                else {
                    continue;
                };
                // "Up to one target" is cast with none (CR 601.2c), the
                // same reason `provably_targetless` skips it.
                if req.min == 0 {
                    continue;
                }
                // Exhaustive on purpose, with no wildcard: a new
                // `TargetSpec` variant must be a compile error here and
                // not drift silently into the bucket below, which claims
                // a spell can never be targetless.
                let filter = match &req.spec {
                    // A player is always there to point at, and the other
                    // two name something the spell already holds, so none
                    // of these can ever be targetless. The proof is
                    // refused for them by construction, not by a gap.
                    TargetSpec::Player(_)
                    | TargetSpec::AnyPlayer
                    | TargetSpec::AnyOpponent
                    | TargetSpec::OpponentOrObject(_)
                    | TargetSpec::PlayerOrObject(_)
                    | TargetSpec::AnyTarget
                    | TargetSpec::ThisObject
                    | TargetSpec::EventObject => {
                        always += 1;
                        continue;
                    }
                    TargetSpec::Object(f)
                    | TargetSpec::ObjectOfEachOpponent(f)
                    | TargetSpec::ObjectOfFirstTargetsPlayer(f)
                    | TargetSpec::ObjectControlledBy(f, _)
                    | TargetSpec::ObjectOfEventPlayer(f)
                    | TargetSpec::Spell(f)
                    | TargetSpec::StackOrBattlefield(f)
                    | TargetSpec::AbilityOnStack(f)
                    | TargetSpec::SpellOrAbility(f)
                    | TargetSpec::CardInGraveyard(f, _)
                    | TargetSpec::CardInFirstTargetsGraveyard(f)
                    | TargetSpec::CardInPlayersGraveyard(f, _)
                    | TargetSpec::CardInGraveyardBelowEvent(f, _)
                    | TargetSpec::CardInGraveyardBelowValue(f, _, _)
                    | TargetSpec::ObjectOrCardInAnyGraveyard(f)
                    | TargetSpec::PermanentOrSuspended(f) => *f,
                    TargetSpec::PlayerWhoAttackedThisTurn
                    | TargetSpec::ActiveOpponent
                    | TargetSpec::OpponentWithMoreThanActivePlayer(_)
                    | TargetSpec::AnyTeammate
                    | TargetSpec::PlayerWho(_)
                    | TargetSpec::OpponentWithMoreThanPlayer(..) => &Filter::Any,
                };
                let probe = match &req.spec {
                    TargetSpec::AbilityOnStack(_) => &activated,
                    _ => &probe,
                };
                let name = def.faces[0].name;
                if legal_targets(&view, &req.spec).is_none() {
                    unread += 1;
                    blind_names.push(name);
                    blind.push(format!("{name} — spec {:?} has no arm", req.spec));
                } else if let Some(leaf) = unreadable_leaf(&view, probe, filter) {
                    unread += 1;
                    blind_names.push(name);
                    blind.push(format!("{name} — filter {leaf:?}"));
                } else {
                    provable += 1;
                }
            }
        }
    }
    blind.sort();
    blind.dedup();
    let total = always + provable + unread;

    // The floor, for the reason the pool sweeps in `baylee-cards` and
    // `cross-read` carry one: a sweep that inspected nothing reports the
    // same clean result as one that found nothing wrong.
    assert!(
        total >= 200,
        "the sweep read only {total} spell abilities requiring a target, \
         which is too few to be reading this pool at all"
    );

    blind_names.sort_unstable();
    assert_eq!(
        blind_names,
        EXPECTED_BLIND,
        "the exact unread target population changed:\n  {}",
        blind.join("\n  ")
    );
    assert_eq!(
        unread,
        EXPECTED_BLIND.len(),
        "count abilities before deduplication"
    );
}

/// An X nobody has announced is some X (CR 601.2b, CR 601.2c): one object the
/// rest of the filter takes ends the proof whatever its mana value, and with
/// none of those the spell is proved targetless, which no reader of the
/// number could have said.
#[test]
fn an_open_x_leaves_the_rest_of_the_filter_to_decide() {
    let of = |slot, types: TypeSet, mana_value| {
        let mut o = printed(slot, 1, "X fixture", 3);
        o.types = types;
        o.mana_value = mana_value;
        o
    };
    let over = |objects: Vec<PublicObject>| {
        ViewBuilder::new(2)
            .with_battlefield(1, objects)
            .with_battlefield(0, vec![of(9, TypeSet::LAND, 0)])
            .build()
    };
    for (name, takes, leaves) in [
        ("Repeal", TypeSet::ENCHANTMENT, TypeSet::LAND),
        ("Molder", TypeSet::ARTIFACT, TypeSet::CREATURE),
        ("Molder", TypeSet::ENCHANTMENT, TypeSet::CREATURE),
        ("Disembowel", TypeSet::CREATURE, TypeSet::ARTIFACT),
        ("Killing Glare", TypeSet::CREATURE, TypeSet::ARTIFACT),
    ] {
        for mana_value in [0, 2, 16] {
            let mut left = of(1, leaves, mana_value);
            left.power = None;
            assert!(
                provably_targetless(&over(vec![left.clone()]), in_hand(name)),
                "{name}: nothing here is a target at any X"
            );
            assert!(
                !provably_targetless(&over(vec![left, of(2, takes, mana_value)]), in_hand(name)),
                "{name}: mana value {mana_value} is one at X = {mana_value}"
            );
        }
    }
}

/// "Target activated ability" with a trigger alone on the stack has nothing
/// to point at, and the same spell over an activated ability has (CR 113.3).
/// Where the view does not say the kind, the spell stays offered.
#[test]
fn a_spell_for_an_activated_ability_reads_the_kind_of_the_one_on_the_stack() {
    use stack_ability::tests::{index_of, row};
    let ping = row(
        "Prodigal Sorcerer",
        index_of("Prodigal Sorcerer", |def| {
            matches!(def, AbilityDef::Activated { .. })
        }),
    );
    let draw = row(
        "Elvish Visionary",
        index_of("Elvish Visionary", |def| {
            matches!(def, AbilityDef::Triggered { .. })
        }),
    );
    let mut unknown = draw.clone();
    let Some(StackItem::Ability { ability, .. }) = unknown.stack_item.as_mut() else {
        unreachable!("an ability")
    };
    *ability = None;
    let over = |rows| ViewBuilder::new(2).with_stack(rows).build();
    let mut single = ping.clone();
    single.targets = vec![baylee_core::ids::TargetRef::Player(PlayerId::new(0))];
    for (name, takes) in [("Bind", &ping), ("Squelch", &ping), ("Reroute", &single)] {
        assert!(
            provably_targetless(&over(vec![draw.clone()]), in_hand(name)),
            "{name}: a triggered ability is no target"
        );
        assert!(
            !provably_targetless(&over(vec![draw.clone(), takes.clone()]), in_hand(name)),
            "{name}: an activated one is"
        );
        let mut unknown = unknown.clone();
        unknown.targets.clone_from(&takes.targets);
        assert!(
            !provably_targetless(&over(vec![unknown]), in_hand(name)),
            "{name}: an ability of no known kind keeps the offer"
        );
    }
    // Reroute asks for a single target as well (CR 115.7a).
    assert!(provably_targetless(&over(vec![ping]), in_hand("Reroute")));
}

#[test]
fn history_and_unannounced_x_do_not_prove_an_existing_creature_illegal() {
    let mut creature = printed(3, 1, "Grizzly Bears", 3);
    creature.damage = 0;
    creature.mana_value = 2;
    let view = ViewBuilder::new(2)
        .with_battlefield(1, vec![creature])
        .build();
    for name in ["Fatal Blow", "Kaervek's Purge"] {
        assert!(
            !provably_targetless(&view, in_hand(name)),
            "{name}: zero marked damage is not a history, and X is not announced"
        );
        let empty = ViewBuilder::new(2).build();
        assert!(
            provably_targetless(&empty, in_hand(name)),
            "{name}: no battlefield objects still proves that no creature can be targeted"
        );
        let mut land = printed(4, 0, "Forest", 4);
        land.types = TypeSet::LAND;
        let noncreature = ViewBuilder::new(2).with_battlefield(0, vec![land]).build();
        assert!(provably_targetless(&noncreature, in_hand(name)));
    }
}

#[test]
fn an_empty_current_combat_does_not_prove_no_player_attacked_this_turn() {
    let view = ViewBuilder::new(2).build();
    assert!(view.combat.attackers.is_empty());
    assert!(!provably_targetless(&view, in_hand("Fire and Brimstone")));
}

/// What the preview counts is what stands on the table: a copy's token is
/// one of the Allies, whoever's face-down creature is none of the player's,
/// and only the player's own hidden one leaves the number open (CR 708.2).
#[test]
fn an_amount_counts_every_visible_ally_and_says_so_where_one_may_be_hidden() {
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_view::ObjectStatus;
    let allies = baylee_cards_dsl::Amount::CountOf {
        filter: &Filter::And(&[
            Filter::HasSubtype(baylee_core::generated::subtypes::creature::ALLY),
            Filter::ControlledByYou,
        ]),
        zone: baylee_cards_dsl::ZoneSel::Battlefield,
    };
    let ally = |slot, seat| {
        let mut copy = token(slot, seat, "Copy", 1, 1);
        copy.subtypes = baylee_core::types::SubtypeSet::from_slice(&[
            baylee_core::generated::subtypes::creature::ALLY,
        ]);
        copy
    };
    let hidden = |slot, seat| {
        let mut face_down = token(slot, seat, "", 2, 2);
        face_down.status = ObjectStatus::FACE_DOWN;
        face_down
    };
    let mut away = ally(6, 0);
    away.status = ObjectStatus::PHASED_OUT;
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![ally(1, 0), ally(2, 0), away])
        .with_battlefield(1, vec![ally(3, 1), hidden(4, 1)])
        .build();
    assert_eq!(count_now(&view, &allies), Some(2));
    view.battlefield.push(hidden(5, 0));
    assert_eq!(count_now(&view, &allies), None);
}
