use super::*;

/// The crate's sources in the order their declarations were written, then
/// `lib.rs`, each down to where its own tests begin: cut only once, the first
/// module with tests would hide every one after it.
fn declarations() -> String {
    [
        include_str!("../turn.rs"),
        include_str!("../counters.rs"),
        include_str!("../status.rs"),
        include_str!("../game_static.rs"),
        include_str!("../objects/mod.rs"),
        include_str!("../objects/ability.rs"),
        include_str!("../seats.rs"),
        include_str!("../combat.rs"),
        include_str!("../player_view.rs"),
        include_str!("../table.rs"),
        include_str!("../shown_hands.rs"),
        include_str!("../log.rs"),
        include_str!("../lib.rs"),
    ]
    .map(|source| {
        source
            .split_once("\n#[cfg(test)]")
            .map_or(source, |(head, _)| head)
    })
    .concat()
}

/// Every line that decides the **shape** of what a client receives: the
/// `pub struct` and `pub enum` declarations, their fields and variants,
/// and the attributes on either. Doc comments and blank lines are not
/// shape, so writing down what a field means costs nothing.
fn wire_shape() -> Vec<String> {
    let mut shape: Vec<String> = Vec::new();
    let mut attributes: Vec<String> = Vec::new();
    let mut depth = 0usize;
    for line in declarations().lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if depth > 0 {
            shape.push(line.to_string());
            depth += line.matches('{').count();
            depth = depth.saturating_sub(line.matches('}').count());
        } else if line.starts_with("#[") {
            attributes.push(line.to_string());
        } else if line.starts_with("pub struct ") || line.starts_with("pub enum ") {
            shape.append(&mut attributes);
            shape.push(line.to_string());
            depth = line.matches('{').count();
        } else {
            attributes.clear();
        }
    }
    shape
}

/// What an administrator is shown is a type of its own (`administrator.rs`): no
/// view, table payload or log line of anybody else has a field that could hold
/// a card of it.
#[test]
fn no_seat_or_spectator_type_can_hold_an_administrators_card() {
    let shape = wire_shape().join("\n");
    let spectator = include_str!("../spectator.rs");
    for theirs in ["HiddenCard", "HiddenSeat", "Administrator", "AskedSeat"] {
        assert!(!shape.contains(theirs), "{theirs}");
        assert!(!spectator.contains(theirs), "{theirs}");
    }
}

/// FNV-1a, spelled out, because this number is written down below.
/// `DefaultHasher` is documented as free to change between compiler
/// releases, and a recorded value that moved on a toolchain upgrade
/// would be a failure about nothing at all.
fn fingerprint(shape: &[String]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in shape.join("\n").bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Every `baylee_core` type this file names outside a comment, in its
/// `use` lines or by path: the types a client is sent inside the view's
/// own, whose shape [`wire_shape`] cannot read because it is written in
/// another crate.
fn core_types_named() -> std::collections::BTreeSet<String> {
    let is_type = |segment: &str| {
        segment.starts_with(|c: char| c.is_ascii_uppercase())
            && segment.contains(|c: char| c.is_ascii_lowercase())
    };
    let mut named = std::collections::BTreeSet::new();
    for line in declarations().lines().map(str::trim) {
        if line.starts_with("//") {
            continue;
        }
        if let Some(path) = line.strip_prefix("use baylee_core::") {
            let path = path.trim_end_matches(';');
            let list = path.split_once('{').map_or(path, |(_, group)| group);
            for item in list.trim_end_matches('}').split(',') {
                let item = item.trim().rsplit("::").next().unwrap_or("");
                if is_type(item) {
                    named.insert(item.to_string());
                }
            }
            continue;
        }
        for (at, prefix) in line.match_indices("baylee_core::") {
            let path: String = line[at + prefix.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':')
                .collect();
            if let Some(ty) = path.split("::").find(|segment| is_type(segment)) {
                named.insert(ty.to_string());
            }
        }
    }
    named
}

/// What each of those types looks like on the wire, as a client reads
/// it: values serialized the way the view serializes them, one line per
/// type. A type's serde can change without a line of this file moving
/// (43 was one: [`ManaCost`] went from a slot list to its notation in
/// `baylee-core`), and its sample moves with it.
///
/// Named constants rather than raw numbers where a number means
/// something, so a renumbered subtype table moves the samples too — for
/// the three subtypes sampled. Every variant of an enum the view carries
/// is sampled, and the `match` beside each list stops the build on a new
/// one until it is added.
#[allow(clippy::too_many_lines)] // One sample table pins every external wire type.
fn core_samples() -> Vec<(&'static str, String)> {
    use baylee_core::color::Color;
    use baylee_core::generated::subtypes;
    use baylee_core::ids::SubtypeId;
    use baylee_core::mana::ManaColor;
    use baylee_core::planar::PlanarFace;
    use baylee_core::preset::{GameType, Role, TraitorTable};
    let roles = [Role::Baron, Role::Peasant, Role::Traitor];
    for role in roles {
        match role {
            Role::Baron | Role::Peasant | Role::Traitor => {}
        }
    }
    let json = |value: serde_json::Value| value.to_string();
    let defenders = [
        Defender::Player(PlayerId::new(1)),
        Defender::Planeswalker(ObjectId::new(12, 3)),
        Defender::Battle(ObjectId::new(13, 2)),
    ];
    for defender in defenders {
        match defender {
            Defender::Player(_) | Defender::Planeswalker(_) | Defender::Battle(_) => {}
        }
    }
    for face in PlanarFace::ALL {
        match face {
            PlanarFace::Blank | PlanarFace::Chaos | PlanarFace::Planeswalk => {}
        }
    }
    for color in ManaColor::ALL {
        match color {
            ManaColor::White
            | ManaColor::Blue
            | ManaColor::Black
            | ManaColor::Red
            | ManaColor::Green
            | ManaColor::Colorless => {}
        }
    }
    let costs = mana_cost_samples();
    let mut subtypes_set = SubtypeSet::default();
    for id in [
        subtypes::creature::ALLY,
        subtypes::creature::ELF,
        subtypes::land::FOREST,
    ] {
        subtypes_set.insert(id);
    }
    let mut seats = SeatSet::new();
    seats.insert(PlayerId::new(0));
    seats.insert(PlayerId::new(2));
    vec![
        (
            "AbilityRef",
            json(serde_json::json!([
                AbilityRef::new(CardIndex::new(7), 1),
                AbilityRef::new(CardIndex::new(7), u32::MAX),
            ])),
        ),
        ("CardIndex", json(serde_json::json!(CardIndex::new(4096)))),
        (
            "TargetRef",
            json(serde_json::json!([
                TargetRef::Object(baylee_core::ids::DamageSourceRef {
                    object: ObjectId::new(7, 2),
                    version: 3
                }),
                TargetRef::Player(PlayerId::new(1)),
            ])),
        ),
        (
            "DamageSourceRef",
            json(serde_json::json!(baylee_core::ids::DamageSourceRef {
                object: ObjectId::new(12, 3),
                version: 70_001
            })),
        ),
        (
            "ColorSet",
            json(serde_json::json!([
                ColorSet::EMPTY,
                ColorSet::from_slice(&[Color::White, Color::Blue]),
                ColorSet::ALL,
            ])),
        ),
        ("Defender", json(serde_json::json!(defenders))),
        ("ManaColor", json(serde_json::json!(ManaColor::ALL))),
        ("ManaCost", json(serde_json::json!(costs))),
        ("ManaPayment", json(serde_json::json!(payment_samples()))),
        ("GameType", json(serde_json::json!(GameType::ALL))),
        ("Role", json(serde_json::json!(roles))),
        (
            "TraitorTable",
            json(serde_json::json!(TraitorTable {
                baron: PlayerId::new(0),
                truce: 2,
                revealed: Some(PlayerId::new(1)),
                shared: true,
            })),
        ),
        ("ManaSpending", json(serde_json::json!(spending_samples()))),
        ("ObjectId", json(serde_json::json!(ObjectId::new(12, 3)))),
        ("PlanarFace", json(serde_json::json!(PlanarFace::ALL))),
        ("PlayerId", json(serde_json::json!(PlayerId::new(3)))),
        ("PrintRef", json(serde_json::json!(PrintRef::new(5)))),
        ("SeatSet", json(serde_json::json!(seats))),
        (
            "SubtypeId",
            json(serde_json::json!([
                subtypes::creature::ALLY,
                SubtypeId::new(0),
            ])),
        ),
        ("SubtypeSet", json(serde_json::json!(subtypes_set))),
        (
            "SupertypeSet",
            json(serde_json::json!([
                SupertypeSet::LEGENDARY,
                SupertypeSet::BASIC.union(SupertypeSet::SNOW),
            ])),
        ),
        (
            "TargetSide",
            json(serde_json::json!([
                baylee_core::types::TargetSide::Harmful,
                baylee_core::types::TargetSide::Helpful,
            ])),
        ),
        (
            "TypeSet",
            json(serde_json::json!([
                TypeSet::CREATURE,
                TypeSet::ARTIFACT.union(TypeSet::LAND),
            ])),
        ),
    ]
}

fn mana_cost_samples() -> Vec<ManaCost> {
    let costs: Vec<ManaCost> = ["", "{2}{U}{U}", "{X}{R}", "{2}{W/U}{B/P}", "{16}{G}"]
        .iter()
        .map(|text| ManaCost::try_parse(text).expect("a cost the notation spells"))
        .collect();
    for cost in &costs {
        let back: ManaCost =
            serde_json::from_value(serde_json::to_value(cost).expect("serializes"))
                .expect("and reads back");
        assert_eq!(&back, cost, "a cost survives the wire");
    }
    costs
}

fn payment_samples() -> [ManaPayment; 3] {
    let payments = [
        ManaPayment::Fixed(ManaCost::parse("{2}{B}")),
        ManaPayment::AnyAmount {
            preventable_damage: 2,
        },
        ManaPayment::Variable { min: 1, max: 4 },
    ];
    for payment in payments {
        match payment {
            ManaPayment::Fixed(_)
            | ManaPayment::AnyAmount { .. }
            | ManaPayment::Variable { .. } => {}
        }
    }
    payments
}

fn spending_samples() -> [baylee_core::mana::ManaSpending; 3] {
    use baylee_core::mana::{ManaColor, ManaSpending};
    let mut white_as_red = ManaSpending::EXACT;
    white_as_red.allow(ManaColor::White, ManaColor::Red);
    [ManaSpending::EXACT, ManaSpending::ANY_COLOR, white_as_red]
}

#[test]
fn an_old_stack_ability_payload_defaults_to_no_token_provenance() {
    let ability = StackItem::Ability {
        source: ObjectId::new(1, 0),
        ability: None,
        text: None,
        rules: None,
        token: Some(TokenAbility { token: 0, index: 0 }),
    };
    let mut wire = serde_json::to_value(ability).unwrap();
    wire["Ability"].as_object_mut().unwrap().remove("token");
    let restored: StackItem = serde_json::from_value(wire).unwrap();
    assert!(matches!(restored, StackItem::Ability { token: None, .. }));
}

#[test]
fn did_not_resolve_ability_flag_defaults_and_omits_in_json_and_round_trips_in_frames() {
    let legacy: LogEvent =
        serde_json::from_str(r#"{"DidNotResolve":{"object":"Hidden"}}"#).unwrap();
    let spell = LogEvent::DidNotResolve {
        object: LogObject::Hidden,
        ability: false,
    };
    assert_eq!(legacy, spell);
    let spell_json = serde_json::to_value(&spell).unwrap();
    assert!(spell_json["DidNotResolve"].get("ability").is_none());

    let ability = LogEvent::DidNotResolve {
        object: LogObject::Hidden,
        ability: true,
    };
    let ability_json = serde_json::to_value(&ability).unwrap();
    assert_eq!(
        ability_json["DidNotResolve"]["ability"],
        serde_json::json!(true)
    );
    assert_eq!(
        serde_json::from_value::<LogEvent>(ability_json).unwrap(),
        ability
    );

    for sample in [spell, ability] {
        let bytes = baylee_core::wire::encode(&sample);
        let decoded: LogEvent = baylee_core::wire::decode(&bytes).unwrap();
        assert_eq!(decoded, sample);
    }
}

/// **The shape on the wire and the number that names it move together.**
///
/// [`VIEW_VERSION`] is what lets a client refuse a host it cannot
/// render, and every reader of it in this workspace compares it against
/// itself — the gateway's two e2e tests, the client's handshake, a dozen
/// client fixtures. Not one of them can see the case the constant exists
/// for: a field added, renamed or retyped here while the number stays
/// where it was. Both ends then say 26 and one of them is wrong about
/// what 26 means, which is the failure this constant was introduced to
/// make impossible and the one failure it cannot catch by itself.
///
/// So the shape is recorded beside the version, and a change to either
/// stops here with both numbers in front of whoever made it. The
/// question it asks is the one [`VIEW_VERSION`]'s own doc comment asks:
/// was that breaking? If it was, bump the constant and say why in the
/// changelog above it. Either way, record the pair.
///
/// Every type in this file is `pub` — there are no others, so reaching
/// every declaration is reaching every field a client is sent.
///
/// The types a field here names from `baylee-core` are on the wire too,
/// and their shape is written there: 43 changed [`ManaCost`]'s serde and
/// not a line of this file. So each of them is sampled
/// ([`core_samples`]) into the same fingerprint, and every one this file
/// names has to have a sample ([`core_types_named`]).
///
/// This is a second guard and not a better one. What it cannot see is
/// written down one screen up: a renumbered
/// [`baylee_core::types::SubtypeSet`] leaves every struct in this file
/// exactly as it was, and two builds then agree on the shape and
/// disagree on what a number in it means. The samples see a renumbering
/// only where it moves one of the three subtypes they name.
#[test]
fn the_shape_on_the_wire_and_the_number_that_names_it_move_together() {
    // Damage decisions carry event identities, effect metadata, and allocations.
    // `PlayerView::sorceries_have_flash` is additive and defaulted: an
    // older client skips it and stays conservative, so 53 still names it.
    // 54: a `PublicObject` field at its default is no longer written.
    // 55: `LogEvent::BecameMonarch`, a variant a reader of 54 cannot parse.
    // `PlayerView::casting` is additive, defaulted and skipped when `None`:
    // a reader of 55 without it ignores it, so 55 still names the shape.
    // `PlayerView::clocks` (and its `SeatClock`) likewise: additive,
    // defaulted, skipped while empty.
    // 57: a new `LogEvent` variant (the coin flip), which a reader of 56
    // cannot parse.
    // 58: resolution color choices; defaulted public hand visibility fields.
    // 59: saddle choice, with the public view shape unchanged.
    // 62: revealed-discard choice; the prompt is imported from the engine.
    // 68: sacrifice count prompt for entry replacements.
    // 71: behold, numeric and restricted-name prompts imported from the engine.
    // 72: finality counters and the casting choices in package 45.
    // 74: regeneration replacement choice prompt.
    // 75: explicit PayLife amount widens to u32 in the imported engine prompt.
    // 76: Bore counters and optional exact tap-group payment prompt.
    // 78: public speed totals on each seat.
    // 79: Shield counter variant; imported damage and counter-replacement
    // choices also require a reader that understands their new variants.
    // 80: imported damage-clearing replacement prompt; local view shape unchanged.
    // 81: Battle defender/Defense counter variants and public battle protector.
    // 82: imported dungeon and mutate choices and physical-card/token status bits.
    // Composed ability sources: additive, default-empty and omitted when empty.
    // `announced_cast`: additive owner-only opt-in context, default None and
    // omitted when absent. Existing/default wire payloads remain identical;
    // old readers ignore the field, so this does not require a version bump.
    // `announced_x` has the same default/omission compatibility, and is only
    // populated by a separate experimental native projection, never sockets.
    // Version 83 adds public ballots and the Voted log variant; old readers
    // cannot decode that variant. The version changelog names the wire change.
    // `PlayerView::flash_types` (Alchemist's Refuge and the like) is additive,
    // defaulted and omitted while empty: a reader of 83 without it ignores it
    // and stays conservative, so 83 still named the shape.
    // 84: Liar's Pendulum's guess as its own imported engine prompt.
    // `PlayerView::controls` and `SpectatorView::controls`: additive, defaulted
    // and omitted while empty, so 84 still names the shape.
    // `PlayerView::foreign_targets`: additive and omitted while empty, likewise.
    // 85: buyback and multikicker as imported engine prompts, and what a spell
    // on the stack was cast with, additive and omitted when there is none.
    // `BoardMana::restricted_to` is likewise additive, optional and omitted at
    // `None`: old payloads acquire the default and old readers ignore the field,
    // so this addition also leaves VIEW_VERSION at 85.
    // `GrantSource::taps`: additive and omitted while false, likewise; a reader
    // without it plans as it did.
    // `TargetingContext::side`: additive and omitted when absent, so 85 still
    // names the shape.
    // 86: the order of triggers, imported engine variants a reader of 85 cannot
    // parse; `PlayerView::trigger_order` beside them is additive.
    // `SeatIdentity::guest` is additive and omitted while false, so 86 still
    // names the shape.
    // `PublicObject::name` is a `SharedName`: the same string on the wire
    // (`shared_name.rs` tests it), so 86 still names the shape.
    // 90: madness as imported engine variants a reader of 89 cannot parse; the
    // view's own declarations are unchanged, so only the number moves.
    // `PublicObject::chosen_color` and `PublicObject::chosen_x` are additive,
    // defaulted and omitted when `None`, so 90 still names the shape.
    // `GameStatic::table_seed` is additive, defaulted and omitted when zero, so
    // 90 still names the shape.
    // `SeatSetting::ShareHandOnce` is a variant a client sends and never
    // reads, and `HouseRules::hand_sharing` is additive, defaulted and omitted
    // at its default: a reader of 90 decodes every view and static as before,
    // so 90 still names the shape.
    // `PlayerView::divided` and `SpectatorView::divided`, what each spell on
    // the stack announced it divides its damage into (CR 601.2d, `Division`),
    // are additive, defaulted and omitted while empty: a JSON reader of 90
    // reads every tape and record as before, so 90 still names the shape.
    // Frames are positional, so it is protocol 44.
    // `YesNoPrompt::PayLife::permanent`, the permanent an imported engine
    // prompt's life payment is for (Cleansing's land), is additive, defaulted
    // and omitted at `None`: a JSON reader of 90 reads every tape and record
    // as before, so 90 still names the shape. Frames are positional, so it is
    // protocol 45.
    // 91: the library-top cast mode paid with life equal to mana value is an
    // imported engine variant a reader of 90 cannot parse.
    // 92: `ChoicePrompt::SearchLibraryTappedAndHand` and
    // `YesNoPrompt::RevealHandForGuess` are imported engine variants a reader
    // of 91 cannot parse; `LogEvent::DidNotResolve::ability` beside them is
    // additive, defaulted and omitted at `false` in JSON, and protocol 46 on
    // binary frames.
    // 93: `LogEvent::CardsChosen` (with `ChosenAction`) is a new gamelog
    // variant a reader of 92 cannot parse; `PublicObject::second_chosen_subtype`,
    // `chosen_card_type`, `chosen_number`, `linked_exile` and
    // `PlayerView`/`SpectatorView::held_choices` (`HeldChoice`, `ViewField::HeldChoices`)
    // beside it are additive, defaulted and omitted at empty/`None` in JSON,
    // and protocol 47 on binary frames.
    // 94: `YesNoPrompt::KickerOption` is an imported engine prompt variant a
    // reader of 93 cannot decode (protocol 50 on binary frames).
    // 95: `ChoicePrompt::Amplify` is an imported engine prompt variant a
    // reader of 94 cannot decode (protocol 51 on binary frames).
    // 96: `CastModeKind::Bestow` and `CastModeKind::JumpStart` are imported
    // engine cast-mode variants a reader of 95 cannot decode (protocol 52 on
    // binary frames).
    // 97: `CastModeKind::Blitz` is an imported engine cast-mode variant a
    // reader of 96 cannot decode (protocol 53 on binary frames).
    // 98: `CastModeKind::Emerge` and `YesNoPrompt::Bargain` are imported
    // engine variants a reader of 97 cannot decode (protocol 54 on binary
    // frames).
    // 99: `CastModeKind::Fused`, `NumberPrompt::Squad`,
    // `YesNoPrompt::Offspring`, and `ChoicePrompt::ManifestDread` are imported
    // engine variants a reader of 98 cannot decode (protocol 55 on binary
    // frames).
    // 100: `CastModeKind::Plot` and `YesNoPrompt::Casualty` are imported
    // engine variants a reader of 99 cannot decode, alongside additive
    // `PublicObject::plotted` (protocol 56 on binary frames).
    // 101: `CastModeKind::Impending` and `YesNoPrompt::Gift` are imported
    // engine variants a reader of 100 cannot decode (protocol 58 on binary
    // frames).
    // 102: `CastModeKind::Warp` and `ChoicePrompt::Devour` are imported engine
    // variants a reader of 101 cannot decode, alongside `PublicObject::warped`
    // and `ManaPoolView::snow` (protocol 59 on binary frames).
    // 103: `CastModeKind::Retrace`, `YesNoPrompt::{Riot, Unleash}`, and
    // additive `PublicObject::suspected` (protocol 60 on binary frames).
    // 104–107: Engine Waves 9a–10b (`AssignDamageAsThoughUnblocked`, `ClashBottom`,
    // `ChooseRingBearer`, `ChooseFirstCostBranch`, `OpeningHandBattlefield`,
    // `OpeningHandReveal`, `Sneak`, `Endure`, `Awaken`, `Splice`, `CipherEncode`,
    // `Champion`, `Conspire`, and `Tribute`; protocol 64 on binary frames).
    // 108: `PublicObject::class_level` and `LogEvent::ClassLevel` (CR 717;
    // protocol 65 on binary frames).
    // 109: `LogEvent::VotedOption`, `CastModeKind::VoteOption`,
    // `ChoicePrompt::CostRemoveCounter`, and `YesNoPrompt::AdditionalVote`
    // (CR 701.38, CR 118.8; protocol 66 on binary frames).
    // 110: `PlayerView/SpectatorView::initiative`, `LogEvent::TookInitiative`,
    // and `Dungeon::Undercity` (CR 725; protocol 67 on binary frames).
    // 111: `CastModeKind::RepeatedModes` (CR 700.2d) and
    // `NumberPrompt::DivideCounters` (CR 601.2d; protocol 68 on binary frames).
    // 112: `CounterKind::{FirstStrike, DoubleStrike, Haste, Hexproof, Menace,
    // Reach, Trample, Vigilance}` (CR 122.1b), `CastModeKind::OptionalCost`
    // (CR 118.8b), `ChoicePrompt::CollectEvidence` (CR 701.59a), and
    // `Pending/PlayerAction::ChooseCounterKind` (CR 122.1),
    // `ManaPayment::Variable`, and `NumberPrompt::VariableManaPayment`
    // (CR 605.3a; protocol 69 on binary frames).
    // 113: `Pending::ChooseCardName.excluded_supertypes` (CR 201.3; protocol 70
    // on binary frames) and `ManaPoolView::until_end_of_turn`. The explicit
    // serde hooks retain the current layout and read the earlier version-113
    // layout when a seat is hosted by a frozen worker.
    // 114: `ManaPoolView::until_end_of_combat` so combat-scoped mana (e.g.
    // firebending, CR 702.189a) is distinguished from turn-scoped mana.
    // 115: `PublicObject::does_not_untap` (CR 502.3), left out of and read as
    // `false` on the frozen version-113 layout; protocol 70 unchanged.
    // 116: `ManaPoolView::colorless_first` (`HouseRules::colorless_pays_generic_first`),
    // left out of and read as `false` on the frozen version-113 layout;
    // protocol 70 unchanged. Before 116 shipped it also took the imported
    // engine prompt `YesNoPrompt::RevealForMiracle` (rules revision 1).
    // 117: Player and spectator views include the active partner in a
    // shared team turn. The frozen v113 layout omits this field.
    // 118: A player's experience counters and those of kinds a card named, how
    // often the Ring tempted them, their Ring-bearer and their completed
    // dungeons, and a permanent's marks, none of which the frozen v113 layout
    // has, and `LogEvent::RingTempted` at the end.
    // 119: `LogEvent::PlanarDieRolled` and `LogEvent::Planeswalked` at the end
    // of a Planechase table's log (CR 901). No field.
    // The fingerprint reads `log.rs` and `lib.rs` again from here on, which it
    // had missed since `shown_hands.rs` before them has tests.
    // 120: public table facts and final deal, the seat's own role and the reveal offer.
    // 121: the forced Traitor's action expires on passing; public team
    // reveals and the host's hand sharing permissions; Emperor's public
    // range, defender and draw masks, and loss cause; the remaining count
    // in a planeswalk line.
    // 122: the Archenemy payload occupies the specialized table's fourth field.
    // A revealed line carries the zone and the public card it came from.
    // A held card can be chosen for a change of control.
    const RECORDED: (u32, u64) = (122, 10_222_100_986_019_298_125);

    let samples = core_samples();
    let sampled: std::collections::BTreeSet<String> =
        samples.iter().map(|(ty, _)| (*ty).to_string()).collect();
    assert_eq!(
        core_types_named(),
        sampled,
        "every baylee-core type this file names is sampled in \
         core_samples, and nothing else is: a type added to the view \
         from baylee-core needs its sample before its shape is guarded"
    );

    let mut shape = wire_shape();
    let declared = declarations().matches("\npub struct ").count()
        + declarations().matches("\npub enum ").count();

    assert!(
        shape.len() >= 150 && declared >= 15,
        "read {} lines and {declared} declarations out of this file — \
         the reader is broken, not the view. The equality below is \
         the door; this is only the floor",
        shape.len()
    );
    assert_eq!(
        shape
            .iter()
            .filter(|line| line.starts_with("pub struct ") || line.starts_with("pub enum "))
            .count(),
        declared,
        "every declaration in this file is one the reader reached"
    );
    shape.extend(samples.iter().map(|(ty, json)| format!("core {ty} {json}")));
    assert_eq!(
        (VIEW_VERSION, fingerprint(&shape)),
        RECORDED,
        "the view's shape and VIEW_VERSION no longer agree with what was \
         recorded here. If what changed is breaking for a client — a \
         field renamed, retyped or removed, a variant added to an enum a \
         client matches on — bump VIEW_VERSION and say why in the \
         changelog on it. Then record the pair above, whichever it was"
    );
}
