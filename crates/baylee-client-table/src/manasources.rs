//! What the seat can tap for mana, read off the choice the engine offered.
//!
//! [`baylee_client_core::manaplan`] decides *which* sources to tap; this is
//! the half that cannot live there, because knowing that ability 2 of a
//! Command Tower makes mana takes the compiled card registry, and
//! `baylee-client-core` deliberately does not link it.
//!
//! The list is built from `LegalActions` and nothing else, so a source that
//! is tapped, summoning sick, or otherwise unavailable never appears — the
//! engine already answered that question and this does not second-guess it.
//! What the registry adds is only *what comes out*.

use std::borrow::Cow;

use baylee_client_core::manaplan::{Source, Tap, basic_land_color};
use baylee_core::mana::{ManaColor, ManaCost};
use baylee_engine::choice::{CastModeKind, LegalActions, Spend, cost_part_needs_choice};
use baylee_view::PlayerView;

use baylee_cards_dsl::effect::TargetReq;
use baylee_cards_dsl::{AbilityDef, Cost, CostPart, Effect, TargetSpec};

/// Every mana source the seat may tap right now.
///
/// **One entry per permanent**, which is the whole subtlety here. A Forest
/// appears twice in `LegalActions` — once in `mana_abilities` as the CR 305.6
/// shortcut and once in `abilities` as the `{T}: Add {G}` printed on the card
/// — and it can still only be tapped once. Two entries would let the planner
/// pay `{G}{G}` with one Forest, which is a plan the engine refuses after the
/// land is already tapped.
///
/// **The expensive mode is kept beside the cheap one** when it makes one
/// mana of a colour the cheap one cannot (`manaplan::Dear`): Adarkar Wastes'
/// coloured tap beside its `{C}`, Vivid Crag's any colour beside its red.
/// The planner reaches for it only when no plan exists without it, and then
/// only for the pip that needs it (owner, 08.10.2026: a `{W}{U}` spell
/// beside a Plains and a painland could not be cast). A priced mode that
/// makes **more** mana than the free one is still out of reach, Havenwood
/// Battleground's `{G}{G}` for a sacrifice, and
/// `the_expensive_mode_is_out_of_reach_and_that_is_the_bargain` pins it.
/// Before #165 the one-entry rule pointed the other way and was worse: all
/// such modes *always* paid, and an over-eager planner strands a half-tapped
/// board mid-cast with no way back.
#[must_use]
pub fn sources(view: &PlayerView, legal: &LegalActions) -> Vec<Source> {
    sources_in(view, legal, true)
}

/// [`sources`] for paying `spell`: ranked by what the rest of the hand
/// wants ([`wanted`] without the spell), because the spell's own colours
/// are the ones being paid now. Counted with them, the Plains paying Ajani's
/// Pridemate's `{W}` were valued for that `{W}` too, and kept against the
/// only black source an Eaten Alive beside it needed (report 01a26509).
#[must_use]
fn sources_for_spell(
    view: &PlayerView,
    legal: &LegalActions,
    spell: baylee_core::ids::ObjectId,
) -> Vec<Source> {
    sources_ranked(view, legal, true, Some(spell))
}

/// [`sources`], with or without the taps that ask the player something
/// ([`add_taps_that_ask`]). A payment window is answered in one action and
/// has no answer for the question such a tap raises, so it is planned
/// without them, and so is what stages a tap in it (a pip, a row of the
/// sheet): such a tap is sent on its own, as any other activation is.
#[must_use]
pub fn sources_in(view: &PlayerView, legal: &LegalActions, asking: bool) -> Vec<Source> {
    sources_ranked(view, legal, asking, None)
}

/// [`sources_in`], ranked by every card in hand but `except`.
fn sources_ranked(
    view: &PlayerView,
    legal: &LegalActions,
    asking: bool,
    except: Option<baylee_core::ids::ObjectId>,
) -> Vec<Source> {
    let mut sources = Vec::new();

    // The CR 305.6 shortcut. The colours follow from the *projected* subtypes
    // — an animated Dryad Arbor still taps for green — and a land with two
    // basic types and no printed tap of its own (Blooming Marsh made a Swamp
    // by Evil Presence, then a Forest by Yavimaya) makes either.
    for &id in &legal.mana_abilities {
        if legal.activation_increase(id) > 0 {
            continue;
        }
        let Some(object) = view.battlefield.iter().find(|o| o.id == id) else {
            continue;
        };
        if let Some(source) = baylee_client_core::manaplan::intrinsic_source(id, &object.subtypes) {
            sources.push(source);
        }
    }

    // Printed mana abilities: Command Tower, a Llanowar Elf, a Sol Ring —
    // and the one printed on no card the permanent has, which the view
    // carries instead.
    for &(id, index) in &legal.abilities {
        if legal.activation_increase(id) > 0 {
            continue;
        }
        let source = match baylee_engine::choice::granted_slot(index) {
            Some(slot) => {
                granted_source(view, id, slot).or_else(|| printed_source(view, id, index))
            }
            None => printed_source(view, id, index),
        };
        if let Some(source) = source {
            sources.push(source);
        }
    }

    // A permanent taps once, so it is one source: the cheapest of what it
    // offered, and the roomiest of those.
    //
    // **Price outranks everything else**, which is the whole of #165. "Best"
    // used to mean more mana and then more colours, and what the tap *cost*
    // was not in the comparison at all — `mana_shape` reads `cost.mana` and
    // never looks at `cost.parts`, so `{T}, Sacrifice this land: Add {G}{G}`
    // is a shape this client accepts, and it also wins on amount. The
    // planner sacrificed Havenwood Battleground every time it tapped it.
    // Measured over the pool on 20.09.2026: 61 readable mana abilities carry
    // a cost part beyond the tap, 32 faces offer both a free and a priced
    // one, and on 25 of those the priced one won.
    //
    // Below it the old order stands unchanged: more mana, then more colours,
    // and the intrinsic shortcut wins a tie because it costs one fewer round
    // trip and is never asked for a colour.
    //
    // This ranks the modes of one permanent. Which *permanent* pays a pip is
    // the matcher's, and it reads the same `priced` off the surviving entry.
    sources.sort_by(|a, b| {
        a.id.cmp(&b.id)
            .then_with(|| a.priced.cmp(&b.priced))
            .then_with(|| b.amount.cmp(&a.amount))
            .then_with(|| b.colors.len().cmp(&a.colors.len()))
            .then_with(|| matches!(a.tap, Tap::Ability(_)).cmp(&matches!(b.tap, Tap::Ability(_))))
    });
    // A tap that sets off a trigger of the permanent's own is priced, whatever
    // its mana ability says: City of Brass' damage is a trigger, and a trigger
    // on the stack before the spell is cast leaves a sorcery-speed spell
    // uncastable with its mana floating.
    for source in &mut sources {
        if view
            .object(source.id)
            .is_some_and(|o| taps_set_off_a_trigger(view, o))
        {
            source.priced = true;
        }
    }
    // The taps that cost more than the tap, read before one tap per
    // permanent folds a second mode into `dear`, which keeps no price.
    let priced: Vec<(baylee_core::ids::ObjectId, Tap)> = sources
        .iter()
        .filter(|source| source.priced)
        .map(|source| (source.id, source.tap))
        .collect();
    baylee_client_core::manaplan::keep_one_per_permanent(&mut sources);
    for source in &mut sources {
        if let Some(object) = view.object(source.id) {
            baylee_ai::apply_triggered_mana_bonus(view, object, source);
        }
    }
    // A filter land's or a Signet's paid mana, which the planner reaches for
    // only when nothing pays without it (`manaplan/convert.rs`).
    baylee_client_core::manaplan::add_converters(
        &mut sources,
        baylee_ai::mana_converters(view, legal)
            .into_iter()
            .chain(counted_converters(view, legal)),
    );
    let costs = wanted(view, legal, except);
    for source in &mut sources {
        source.snow = view.object(source.id).is_some_and(|o| {
            o.supertypes
                .contains(baylee_core::types::SupertypeSet::SNOW)
        });
    }
    // Every colour a permanent's free taps make: a land whose second colour
    // is its other tap (Bleachbone Verge's `{W}` beside its `{B}`) is worth
    // both; a painland's coloured tap, priced, is not counted.
    baylee_client_core::manaplan::prioritize_every_tap(
        &mut sources,
        view,
        &costs,
        &crate::cardart::taps_beyond_mana,
        &|id, tap| !priced.contains(&(id, tap)),
    );
    keep_what_restricted_mana_is_for(&mut sources, view, legal);
    baylee_client_core::manaplan::keep_the_larger_price(&mut sources);
    if asking {
        add_taps_that_ask(&mut sources, view, legal);
    }
    sources
}

/// The permanents whose mana ability asks the player something as its cost (a
/// creature to sacrifice, a permanent to tap: Ashnod's Altar, Urza, Lord High
/// Artificer, Springleaf Drum) are left out of [`read_mana_ability`], which
/// reads colours and nothing the player decides. The seat's reading counts
/// them, with the permanents their cost may spend ([`Source::fodder`]) and
/// never more sacrifices than there are permanents to sacrifice
/// ([`baylee_ai::seat_mana_sources`]). Where any such tap is on offer, this
/// adds every source of the seat's reading whose permanent this reading has
/// no source for: the asking taps, and with them any other permanent the
/// seat reads and this does not. Discards are not capped here: how many
/// cards a discard may take depends on the spell paid for, and
/// `restrained` counts them per payment.
fn add_taps_that_ask(sources: &mut Vec<Source>, view: &PlayerView, legal: &LegalActions) {
    let asks = legal.abilities.iter().any(|&(id, index)| {
        matches!(
            ability_at(view, id, index),
            Some(
                AbilityDef::Activated { cost, mana_ability: true, .. }
                    | AbilityDef::ActivatedConditional { cost, mana_ability: true, .. }
            ) if cost.parts.iter().any(cost_part_needs_choice)
        )
    });
    if !asks {
        return;
    }
    for extra in baylee_ai::seat_mana_sources(view, legal) {
        if !sources.iter().any(|source| source.id == extra.id) {
            sources.push(extra);
        }
    }
}

/// Keeps back a permanent whose *restricted* tap is what a card in hand
/// needs (Cavern of Souls' one mana of any colour, for a creature of the
/// chosen type).
///
/// The plain reading of such a permanent is its unrestricted `{C}`; to
/// [`baylee_client_core::manaplan::prioritize`] it is a land that makes only
/// colourless mana, the *least* flexible source there is, and so the first
/// the matcher taps for a generic pip (QA 15.12.2026: the Cavern was tapped
/// for a creature that needed no green and the green 2-drop it was named for
/// had no green left). The colours of the restricted tap are valued here
/// exactly as `prioritize` values a source's own: by the pips the hand asks
/// of them, over the permanents that make them, for the cards the engine
/// that the restriction admits (`baylee_ai::mana_sources_in_view_for`).
fn keep_what_restricted_mana_is_for(
    sources: &mut [Source],
    view: &PlayerView,
    legal: &LegalActions,
) {
    let restricted = restricted_sources(view, legal);
    for tap in &restricted {
        let wanted: Vec<baylee_core::mana::ManaSymbol> = view
            .hand
            .iter()
            .filter(|hand| {
                // The view alone, as the window offers no statement of what
                // the Cavern is for until the spell is cast.
                baylee_ai::mana_sources_in_view_for(view, hand.id)
                    .1
                    .contains(&(tap.id, tap.tap))
            })
            .filter_map(hand_cost)
            .flat_map(|cost| cost.symbols().collect::<Vec<_>>())
            .filter(|symbol| {
                baylee_client_core::manaplan::colors_of(symbol.colors())
                    .iter()
                    .any(|color| tap.colors.contains(color))
            })
            .collect();
        if wanted.is_empty() {
            continue;
        }
        let makes = |colors: &[ManaColor]| {
            wanted.iter().any(|symbol| {
                baylee_client_core::manaplan::colors_of(symbol.colors())
                    .iter()
                    .any(|color| colors.contains(color))
            })
        };
        let mut makers: Vec<baylee_core::ids::ObjectId> = sources
            .iter()
            .filter(|source| makes(&source.colors))
            .map(|source| source.id)
            .chain(restricted.iter().filter(|r| makes(&r.colors)).map(|r| r.id))
            .collect();
        makers.sort_unstable();
        makers.dedup();
        let value = 100_u32.saturating_mul(u32::try_from(wanted.len()).unwrap_or(u32::MAX))
            / u32::try_from(makers.len()).unwrap_or(u32::MAX).max(1);
        for source in sources.iter_mut().filter(|source| source.id == tap.id) {
            source.preserve = source.preserve.saturating_add(value.min(9_000));
        }
    }
}

/// The costs the seat's colours are valued by: every card in hand but
/// `except` (the one being paid for, whose colours are being paid now), and
/// what the abilities on the board still wait for, as the seat ranks it:
/// the only Mountain an `{R}` ability needs is kept as a scarce colour of
/// the hand is (`baylee_ai::board_claims`, Carbon b6). What [`sources`]
/// ranks sources by, and what a hand-tapped mana that pays only generic is
/// made in (`manaplan::colour_the_hand_wants`).
#[must_use]
pub fn wanted(
    view: &PlayerView,
    legal: &LegalActions,
    except: Option<baylee_core::ids::ObjectId>,
) -> Vec<ManaCost> {
    view.hand
        .iter()
        .filter(|object| Some(object.id) != except)
        .filter_map(|object| {
            let card = object.card;
            baylee_cards::by_index(card.index)?
                .faces
                .get(usize::from(card.face))
                .map(|face| {
                    if let Some(color) = face.x_mana_color {
                        face.mana_cost.combine(&ManaCost::from_symbol(
                            baylee_core::mana::ManaSymbol::of_color(color),
                        ))
                    } else {
                        face.mana_cost
                    }
                })
        })
        .chain(baylee_ai::board_claims(view, legal))
        .collect()
}

/// The restricted taps on offer (CR 106.6), as this client reads what they
/// make: the sources [`baylee_ai::spend`] takes them from, beside the
/// engine's word on what each may pay for (`LegalActions::restricted_taps`).
fn restricted_sources(view: &PlayerView, legal: &LegalActions) -> Vec<Source> {
    let mut out = Vec::new();
    for &(id, index) in &legal.abilities {
        if legal.activation_increase(id) > 0 {
            continue;
        }
        let Some(ability) = ability_at(view, id, index) else {
            continue;
        };
        let (AbilityDef::Activated {
            cost,
            effects,
            mana_ability: true,
            ..
        }
        | AbilityDef::ActivatedConditional {
            cost,
            effects,
            mana_ability: true,
            ..
        }) = ability
        else {
            continue;
        };
        if baylee_cards_dsl::mana_with_riders(cost, effects).is_none() {
            continue;
        }
        if baylee_ai::mana_restriction(effects).is_none() {
            continue;
        }
        let Some(mut source) = read_mana_ability_with_restrictions(
            view,
            id,
            index,
            ability,
            true,
            |colors, amount, bundle, priced| Source {
                id,
                tap: Tap::Ability(index),
                colors: colors.into_owned(),
                amount,
                bundle,
                priced,
                preserve: 0,
                snow: view.object(id).is_some_and(|o| {
                    o.supertypes
                        .contains(baylee_core::types::SupertypeSet::SNOW)
                }),
                dear: None,
                converter: None,
                bonus: Vec::new(),
                fodder: None,
            },
        ) else {
            continue;
        };
        if let Some(object) = view.object(id) {
            if taps_set_off_a_trigger(view, object) {
                source.priced = true;
            }
            // What a triggered mana ability adds, as the unrestricted taps
            // are read in [`sources`]: without Kinnan's mana beside it,
            // Delighted Halfling's legendary mana was worth less than its
            // own `{C}{C}`, which `spend::beside` kept in its place, and
            // Koma went dark (report 01a23c32).
            baylee_ai::apply_triggered_mana_bonus(view, object, &mut source);
        }
        out.push(source);
    }
    out
}

/// Plans the taps that pay `cost` for `spend` ([`baylee_ai::spend::plan_for`]):
/// this client's reading of what each source makes, and the engine's of what
/// restricted mana may pay for. A counter-paid mana ability counts once per
/// activation its counters pay (Druids' Repository), and an activation
/// leaves another permanent whose own tapping ability waits for mana
/// untapped where the rest pays both (the second Rishadan Port), as the
/// seat plans (`baylee_ai::spend::plan_keeping`).
#[allow(clippy::too_many_arguments)] // the payment, its price, the mana, and the two limits
fn plan_spend_own(
    spend: Spend,
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    plain: &[Source],
    life: Option<i32>,
    except: Option<baylee_core::ids::ObjectId>,
    admit: Option<&dyn Fn(baylee_core::ids::ObjectId) -> bool>,
) -> Option<baylee_client_core::manaplan::Plan> {
    let mut restricted = restricted_sources(view, legal);
    let mut plain = plain.to_vec();
    // The Mana-AI's pick is planned over its permanents alone (`mana_ai`).
    if let Some(admit) = admit {
        plain.retain(|source| admit(source.id));
        restricted.retain(|source| admit(source.id));
    }
    baylee_ai::spend::repeat_counter_sources(view, &mut plain);
    let keep = match spend {
        Spend::Activate(source) => baylee_ai::spend::keepers(view, legal, Some(source)),
        _ => Vec::new(),
    };
    let run = |plain_slice: &[Source], restricted_slice: &[Source]| {
        baylee_ai::spend::plan_keeping(
            spend,
            cost,
            baylee_ai::spend::Mana {
                pool,
                plain: plain_slice,
                restricted: restricted_slice,
            },
            legal,
            life,
            except,
            &keep,
        )
    };
    if let Spend::Cast(spell, way) = spend
        && let Some(guard) = baylee_ai::spend::CostGuard::for_spell(view, spell, way)
    {
        guard.plan_with(view, &plain, &restricted, run)
    } else {
        run(&plain, &restricted)
    }
}

/// [`plan_spend_own`], and for a spell with convoke or improvise, where this
/// client's reading of the sources finds no payment, the seat's planner that
/// counts what they pay (CR 702.51a, 702.126a): [`baylee_ai::plan_for_spell_assisted`].
/// Their creatures and artifacts are tapped when the spell is cast, which the
/// engine asks; the plan is the mana alone. A card they pay for was refused by
/// the highlight although the engine casts it.
///
/// (A tap that asks the player something, Ashnod's Altar or Urza, is read
/// into [`sources`] itself, [`add_taps_that_ask`].)
///
/// The client's plan is tried first and kept wherever it exists, so nothing
/// that was payable before is paid differently. The seat's plan only ever
/// *adds* a payment, and it is the same plan the click arms and the run
/// taps, so a card is never lit that the click cannot pay for.
///
/// What the seat's planner cannot read stays refused (an ability that makes
/// mana from a count the view does not show, a paid ability whose payment
/// needs another paid ability first): the highlight withholds rather than
/// guesses.
#[allow(clippy::too_many_arguments)] // `plan_spend_own`'s
fn plan_spend(
    spend: Spend,
    paying: Paying,
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    plain: &[Source],
    life: Option<i32>,
    except: Option<baylee_core::ids::ObjectId>,
    admit: Option<&dyn Fn(baylee_core::ids::ObjectId) -> bool>,
) -> Option<baylee_client_core::manaplan::Plan> {
    let Restrained {
        waits,
        kept: plain,
        dropped,
        touched,
    } = restrained(view, paying, plain);
    // This client's planner reads `plain` as kept, and a permanent dropped
    // whole stays out of its restricted taps too.
    let admit_whole = |id: baylee_core::ids::ObjectId| {
        !dropped.contains(&id) && admit.is_none_or(|admit| admit(id))
    };
    let admit_own: Option<&dyn Fn(baylee_core::ids::ObjectId) -> bool> =
        if admit.is_some() || !dropped.is_empty() {
            Some(&admit_whole)
        } else {
            None
        };
    // The seat's planner reads the board itself: every permanent a mode of
    // which was left out stays out of it whole.
    let admit_kept = |id: baylee_core::ids::ObjectId| {
        !touched.contains(&id) && admit.is_none_or(|admit| admit(id))
    };
    plan_spend_own(
        spend, cost, pool, view, legal, &plain, life, except, admit_own,
    )
    .or_else(|| {
        // A Phyrexian symbol is settled with life only where the caller
        // offered the life: the seat's planner always has it to give.
        if life.is_none() && cost.phyrexian_count() > 0 {
            return None;
        }
        match spend {
            Spend::Cast(spell, way) => {
                baylee_ai::plan_for_spell_assisted(cost, pool, view, legal, spell, way, &admit_kept)
            }
            _ => None,
        }
    })
    .and_then(|plan| sacrifices_last(view, plan))
    .filter(|plan| leaves_the_deed_its_fodder(view, paying, plan))
    // What `restrained` left out cannot ask; this holds the seat's planner,
    // which reads the board itself, to the same.
    .filter(|plan| !(waits && plan_asks(Some(view), plan)))
}

/// The cost parts of the ability `tap` activates on `id`; none for the
/// CR 305.6 shortcut.
fn tap_parts(view: &PlayerView, id: baylee_core::ids::ObjectId, tap: Tap) -> &'static [CostPart] {
    match tap {
        Tap::Ability(index) => match ability_at(view, id, index) {
            Some(
                AbilityDef::Activated { cost, .. } | AbilityDef::ActivatedConditional { cost, .. },
            ) => cost.parts,
            _ => &[],
        },
        Tap::Intrinsic => &[],
    }
}

/// Whether a cost part takes a card out of the hand: a discard, or a card
/// exiled from it.
const fn spends_a_hand_card(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Discard(_)
            | CostPart::DiscardX(_)
            | CostPart::DiscardRandom
            | CostPart::DiscardHand
            | CostPart::DiscardLastDrawnThisTurn
            | CostPart::ExileFromHand(_)
    )
}

/// What [`restrained`] leaves a payment.
struct Restrained {
    /// Whether the deed waits for an empty stack beside something that may
    /// hear a tap that asks, so that no such tap may pay for it.
    waits: bool,
    /// The sources, less what the payment may not spend.
    kept: Vec<Source>,
    /// The permanents left out whole.
    dropped: Vec<baylee_core::ids::ObjectId>,
    /// The permanents any mode of which was left out, for a planner that
    /// reads the board itself ([`baylee_ai::plan_for_spell_assisted`]).
    touched: Vec<baylee_core::ids::ObjectId>,
}

/// `plain` less what this payment may not spend:
///
/// - **a discard that would take the card paid for**: the cards a discard (or
///   an exile from hand) may take are the hand's other cards, never the spell
///   being cast (CR 601.2b: it is on the stack before the costs are paid, and
///   a mana ability activated before the cast cannot discard it either
///   without losing it), nor the card being suspended or foretold. Skirge
///   Familiar with Doom Blade the only card in hand lit Doom Blade, and the
///   discard could only be Doom Blade. Discards are counted against the
///   other cards, one each, as sacrifices are against the permanents
///   (`baylee_ai::policy::cap_shared_sacrifices`); a random discard, a whole
///   hand or "the last card drawn" may take the card and is never planned
///   for it; a discard by a filter this reading does not check ("discard a
///   land card") is planned only for a payment whose card is not in hand,
///   within the hand's size;
/// - **any tap that asks, ahead of a deed that waits for an empty stack**: a
///   plan with such a tap is made before the deed ([`plan_asks`]), and what
///   its taps set off (Blood Artist hearing the Altar's sacrifice, Megrim
///   the Skirge's discard, Manabarbs the land's tap, City of Brass its own
///   damage) stands on the stack when the deed is begun, which a sorcery,
///   a sorcery-speed ability or a suspend then cannot be (CR 307.1, 602.5d,
///   702.62a), with the mana floating and the creature gone. Which taps set
///   something off is not read: where anything the view shows could
///   ([`something_may_trigger`]), none that asks pays such a deed.
fn restrained(view: &PlayerView, paying: Paying, plain: &[Source]) -> Restrained {
    let hand = baylee_client_core::decision::hand(view);
    let paid = paying.paid_for();
    let card_in_hand = hand.iter().any(|card| card.id == paid);
    let mut spare = hand.len() - usize::from(card_in_hand);
    let waits = paying.waits_for_an_empty_stack(view) && something_may_trigger(view);
    // Whether the ability `tap` of `id` may be planned, taking the cards its
    // discard spends out of `spare`.
    let allowed = |id: baylee_core::ids::ObjectId, tap: Tap, spare: &mut usize| {
        let parts = tap_parts(view, id, tap);
        if waits && parts.iter().any(cost_part_needs_choice) {
            return false;
        }
        let mut wanted = 0;
        for part in parts.iter().filter(|part| spends_a_hand_card(part)) {
            match part {
                CostPart::Discard(baylee_cards_dsl::Filter::Any)
                | CostPart::ExileFromHand(baylee_cards_dsl::Filter::Any) => wanted += 1,
                CostPart::Discard(_) | CostPart::ExileFromHand(_) | CostPart::DiscardX(_)
                    if !card_in_hand =>
                {
                    wanted += 1;
                }
                CostPart::DiscardHand if !card_in_hand => {}
                _ => return false,
            }
        }
        if wanted > *spare {
            return false;
        }
        *spare -= wanted;
        true
    };
    let mut out = Restrained {
        waits,
        kept: Vec::with_capacity(plain.len()),
        dropped: Vec::new(),
        touched: Vec::new(),
    };
    for source in plain {
        let mut source = source.clone();
        let whole = allowed(source.id, source.tap, &mut spare);
        if source
            .dear
            .as_ref()
            .is_some_and(|dear| dear.tap != source.tap && !allowed(source.id, dear.tap, &mut spare))
        {
            source.dear = None;
            out.touched.push(source.id);
        }
        if source.converter.as_ref().is_some_and(|converter| {
            converter.tap != source.tap && !allowed(source.id, converter.tap, &mut spare)
        }) {
            source.converter = None;
            out.touched.push(source.id);
        }
        if whole {
            out.kept.push(source);
        } else {
            out.dropped.push(source.id);
            out.touched.push(source.id);
        }
    }
    out
}

/// Whether a tap that asks might set off a triggered ability, as far as the
/// seat's view shows: anything that prints or grants one where a sacrifice,
/// a discard or a tap could be heard.
///
/// - a permanent on any battlefield, the fodder included, that prints a
///   triggered ability (Blood Artist, Megrim, Manabarbs, City of Brass, Syr
///   Vondam), grants one by a static, or has a keyword that triggers on a
///   death (persist, undying, modular, afterlife, champion);
/// - any emblem (an object of the command zone that is no card);
/// - any card in a command zone that prints a triggered ability (a
///   commander's), and any card in a graveyard printing one that works
///   from the graveyard (Bridge from Below; not Eternal Witness's ETB).
///
/// What prints no trigger and grants none is read as silent: the activated
/// abilities, a spell's text, a static, a replacement. A trigger an effect
/// grants until end of turn is not in the view and is not read (a gap).
fn something_may_trigger(view: &PlayerView) -> bool {
    use baylee_cards_dsl::KeywordSet;
    let deaths = KeywordSet::PERSIST
        .union(KeywordSet::UNDYING)
        .union(KeywordSet::MODULAR)
        .union(KeywordSet::AFTERLIFE)
        .union(KeywordSet::CHAMPION)
        .bits();
    // A card in a graveyard is heard only through a trigger printed to work
    // from there (`TriggerZone::Graveyard`: Bridge from Below); its other
    // triggers, an ETB or a death on the battlefield, are silent where it
    // lies (CR 113.6), as are the kinds that only a permanent has.
    let buried = |object: &baylee_view::PublicObject| {
        use baylee_cards_dsl::TriggerZone;
        printed_abilities(object)
            .iter()
            .any(|ability| match ability {
                AbilityDef::Triggered { zone, .. } | AbilityDef::ModalTriggered { zone, .. } => {
                    *zone == TriggerZone::Graveyard
                }
                AbilityDef::Ward { .. }
                | AbilityDef::WardWaterbend { .. }
                | AbilityDef::Toxic { .. }
                | AbilityDef::SagaChapter { .. }
                | AbilityDef::Echo { .. }
                | AbilityDef::Champion { .. }
                | AbilityDef::CopyOnEnter { .. }
                | AbilityDef::CopyOnEnterUntilEot { .. } => false,
                other => prints(other),
            })
    };
    let prints_one =
        |object: &baylee_view::PublicObject| printed_abilities(object).iter().any(prints);
    view.battlefield
        .iter()
        .any(|object| object.keywords & deaths != 0 || prints_one(object))
        || view
            .command
            .iter()
            .flatten()
            .any(|object| object.card.is_none() || prints_one(object))
        || view.graveyards.iter().flatten().any(buried)
}

/// Whether a printed ability of a permanent or a command-zone card may be a
/// trigger: a triggered ability, a static granting one, or a kind
/// [`something_may_trigger`] does not open (the side that withholds).
fn prints(ability: &AbilityDef) -> bool {
    match ability {
        AbilityDef::Spell { .. }
        | AbilityDef::ModalSpell { .. }
        | AbilityDef::Modal { .. }
        | AbilityDef::Activated { .. }
        | AbilityDef::ActivatedConditional { .. }
        | AbilityDef::ModalActivated { .. }
        | AbilityDef::Loyalty { .. }
        | AbilityDef::Replacement { .. }
        | AbilityDef::Splice { .. }
        | AbilityDef::Unearth { .. }
        | AbilityDef::Encore { .. }
        | AbilityDef::PerExtraTargetCost { .. }
        | AbilityDef::Suspend { .. } => false,
        AbilityDef::Static(granted) => grants_a_trigger(&granted.modifier),
        // Triggered and every other kind: a trigger, or a kind this
        // reading does not open (the side that withholds).
        _ => true,
    }
}

/// Whether a static ability's modifier grants a triggered ability.
fn grants_a_trigger(modifier: &baylee_cards_dsl::static_ability::Modifier) -> bool {
    use baylee_cards_dsl::static_ability::Modifier;
    match modifier {
        Modifier::GrantTriggered { .. }
        | Modifier::GrantTriggeredUpToOne { .. }
        | Modifier::GrantTriggeredDefinition(_) => true,
        Modifier::GrantStatic { modifier, .. } => grants_a_trigger(modifier),
        _ => false,
    }
}

/// What a payment pays for: the deed the mana goes to, which decides what the
/// payment may spend ([`restrained`]) and what its sacrifices may take
/// ([`leaves_the_deed_its_fodder`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paying {
    /// Casting a spell the way the engine names.
    Cast(baylee_core::ids::ObjectId, CastModeKind),
    /// Activating the ability `index` of a permanent.
    Ability(baylee_core::ids::ObjectId, u32),
    /// Suspending a card from the hand (CR 702.62a).
    Suspend(baylee_core::ids::ObjectId),
    /// Foretelling a card from the hand (CR 702.143a).
    Foretell(baylee_core::ids::ObjectId),
}

impl Paying {
    /// The card or permanent the mana is for.
    const fn paid_for(self) -> baylee_core::ids::ObjectId {
        match self {
            Self::Cast(id, _) | Self::Ability(id, _) | Self::Suspend(id) | Self::Foretell(id) => id,
        }
    }

    /// Whether the deed is done only with the stack empty: a sorcery-speed
    /// spell (CR 307.1), a sorcery-speed ability (CR 602.5d), a suspend of a
    /// card that is cast so (CR 702.62a: "any time you could begin to cast
    /// this card"), and a foretell. A foretell may be made with a trigger on
    /// the stack (CR 702.143a; `Engine::may_foretell_now`), but is held to
    /// the empty-stack rule until a scene shows a foretell paid by a tap
    /// that asks working. Unknown reads as waiting: the side that withholds.
    fn waits_for_an_empty_stack(self, view: &PlayerView) -> bool {
        match self {
            Self::Cast(spell, way) => waits_for_an_empty_stack(view, spell, way),
            Self::Ability(source, index) => !matches!(
                ability_at(view, source, index),
                Some(
                    AbilityDef::Activated { timing, .. }
                        | AbilityDef::ActivatedConditional { timing, .. }
                        | AbilityDef::ModalActivated { timing, .. }
                ) if !matches!(timing, baylee_cards_dsl::ActivationTiming::SorcerySpeed)
            ),
            Self::Suspend(card) => waits_for_an_empty_stack(view, card, CastModeKind::Normal),
            Self::Foretell(_) => true,
        }
    }

    /// The targets the deed must find on announcement (CR 601.2c, 602.2b),
    /// or `None` where the view cannot list them (a modal spell, a mode it
    /// does not read, a least number of targets that is counted). A suspend
    /// or a foretell targets nothing.
    fn targets(self, view: &PlayerView) -> Option<Vec<&'static TargetReq>> {
        match self {
            Self::Suspend(_) | Self::Foretell(_) => Some(Vec::new()),
            Self::Ability(source, index) => match ability_at(view, source, index)? {
                AbilityDef::Activated {
                    targets,
                    second_targets,
                    third_targets,
                    ..
                }
                | AbilityDef::ActivatedConditional {
                    targets,
                    second_targets,
                    third_targets,
                    ..
                } => required([targets, second_targets, third_targets]),
                _ => None,
            },
            Self::Cast(spell, way) => {
                let card = baylee_client_core::decision::known_cards(view)
                    .find(|c| c.id == spell)
                    .map(|c| c.card)
                    .or_else(|| view.object(spell).and_then(|o| o.card))?;
                let face = match way {
                    CastModeKind::Face(face)
                    | CastModeKind::EscapeGranted { face, .. }
                    | CastModeKind::LibraryTopLife { face, .. } => face,
                    _ => usize::from(card.face),
                };
                let def = baylee_cards::by_index(card.index)?;
                let printed = def.faces.get(face)?;
                let mut out = Vec::new();
                // A kicker's target is asked for only when kicked; counted
                // always, the side that withholds.
                if let Some(req) = printed.kicked_targets.as_ref().filter(|req| req.min > 0) {
                    out.push(req);
                }
                for ability in def.abilities_for_face(face) {
                    match ability {
                        AbilityDef::Spell {
                            targets,
                            second_targets,
                            third_targets,
                            ..
                        } => out.extend(required([targets, second_targets, third_targets])?),
                        AbilityDef::ModalSpell { .. } | AbilityDef::Modal { .. } => return None,
                        _ => {}
                    }
                }
                Some(out)
            }
        }
    }
}

/// The clauses among `reqs` that must find a target, or `None` when the
/// least number of one of them is a count only the engine takes.
fn required(reqs: [&Option<TargetReq>; 3]) -> Option<Vec<&TargetReq>> {
    let mut out = Vec::new();
    for req in reqs.into_iter().flatten() {
        if let Some((least, _)) = req.counted_bounds()
            && !matches!(least, baylee_cards_dsl::Amount::Fixed(_))
        {
            return None;
        }
        if req.min > 0 {
            out.push(req);
        }
    }
    Some(out)
}

/// Whether the target `req` asks for is still there whatever the
/// sacrifices take out of `fodder`, as the view can prove it (CR 601.2c: a
/// deed with too few legal targets cannot be begun).
///
/// - A spec a player answers keeps its target: a player is no permanent to
///   sacrifice (Lightning Bolt beside Phyrexian Altar), unless a static on
///   the battlefield shields players or permanents from targets
///   ([`shields_targets`]), which this does not weigh.
/// - So does a spec for a spell, an ability, a card in a graveyard, the
///   source itself or each opponent's permanent: a sacrifice takes none of
///   them (the engine offered the deed, so they are there).
/// - A spec for a permanent keeps its target where `req.min` permanents
///   outside `fodder` provably match its filter and carry no hexproof,
///   shroud or protection keyword: Doom Blade with the opponent's Bears
///   beside the Altar's own creature; not Giant Growth when the Bears it is
///   for are the only creature.
/// - Anything else the view cannot prove, and no sacrifice is made.
fn keeps_a_target(
    view: &PlayerView,
    req: &TargetReq,
    fodder: &[baylee_core::ids::ObjectId],
) -> bool {
    // Every keyword that keeps a permanent from being targeted. Protection
    // from black is the only protection with a keyword bit; every other
    // (Kor Firewalker's from red) is a printed `Modifier::ProtectionFrom`,
    // which [`shields_targets`] answers for the whole board.
    let shield = baylee_cards_dsl::KeywordSet::HEXPROOF
        .union(baylee_cards_dsl::KeywordSet::SHROUD)
        .union(baylee_cards_dsl::KeywordSet::PROTECTION_BLACK)
        .bits();
    let outside = |filter: &baylee_cards_dsl::Filter,
                   controlled: Option<baylee_core::ids::PlayerId>| {
        view.battlefield
            .iter()
            .filter(|object| {
                !fodder.contains(&object.id)
                    && object.keywords & shield == 0
                    && controlled.is_none_or(|player| object.controller == player)
                    && crate::targeting::matches(view, object, filter) == Some(true)
            })
            .count()
            >= usize::from(req.min)
    };
    match &req.spec {
        TargetSpec::AnyTarget
        | TargetSpec::PlayerOrObject(_)
        | TargetSpec::OpponentOrObject(_)
        | TargetSpec::Player(_)
        | TargetSpec::AnyPlayer
        | TargetSpec::AnyOpponent
        | TargetSpec::PlayerWhoAttackedThisTurn
        | TargetSpec::ActiveOpponent
        | TargetSpec::AnyTeammate
        | TargetSpec::PlayerWho(_)
        | TargetSpec::OpponentWithMoreThanActivePlayer(_)
        | TargetSpec::OpponentWithMoreThanPlayer(..) => !shields_targets(view),
        TargetSpec::Spell(_)
        | TargetSpec::AbilityOnStack(_)
        | TargetSpec::SpellOrAbility(_)
        | TargetSpec::CardInGraveyard(..)
        | TargetSpec::CardInFirstTargetsGraveyard(_)
        | TargetSpec::CardInPlayersGraveyard(..)
        | TargetSpec::CardInGraveyardBelowEvent(..)
        | TargetSpec::CardInGraveyardBelowValue(..)
        | TargetSpec::ThisObject
        | TargetSpec::ObjectOfEachOpponent(_) => true,
        TargetSpec::Object(filter)
        | TargetSpec::StackOrBattlefield(filter)
        | TargetSpec::ObjectOrCardInAnyGraveyard(filter)
        | TargetSpec::PermanentOrSuspended(filter) => {
            !shields_targets(view) && outside(filter, None)
        }
        TargetSpec::ObjectControlledBy(filter, player) => {
            !shields_targets(view) && outside(filter, Some(*player))
        }
        TargetSpec::ObjectOfFirstTargetsPlayer(_)
        | TargetSpec::ObjectOfEventPlayer(_)
        | TargetSpec::EventObject => false,
    }
}

/// Whether a permanent on the battlefield prints a static that keeps a
/// player or a permanent from being targeted: protection, hexproof, "can't
/// be the target of". [`keeps_a_target`] does not weigh whom it covers and
/// proves nothing beside one.
fn shields_targets(view: &PlayerView) -> bool {
    use baylee_cards_dsl::static_ability::Modifier;
    fn shields(modifier: &Modifier) -> bool {
        match modifier {
            Modifier::PlayerProtectionFromEverything { .. }
            | Modifier::PlayerProtectionFrom { .. }
            | Modifier::PlayerProtectionFromOpponents { .. }
            | Modifier::PlayerHexproof { .. }
            | Modifier::PlayerShroud { .. }
            | Modifier::PlayerHexproofFrom { .. }
            | Modifier::ProtectionFrom(_)
            | Modifier::ProtectionFromExiledWithSourceTypes
            | Modifier::CantBeTargetedBy(_)
            | Modifier::CantBeTargetedByWallOnly
            | Modifier::CantBeTargetedByAbilitiesFrom(_)
            | Modifier::HexproofFrom(_)
            | Modifier::HexproofFromOwnColors
            | Modifier::HexproofFromAbilities => true,
            Modifier::GrantStatic { modifier, .. } => shields(modifier),
            _ => false,
        }
    }
    view.battlefield.iter().any(|object| {
        printed_abilities(object)
            .iter()
            .any(|ability| match ability {
                AbilityDef::Static(granted) => shields(&granted.modifier),
                _ => false,
            })
    })
}

/// The seat this view is for.
fn you(view: &PlayerView) -> baylee_core::ids::PlayerId {
    baylee_client_core::decision::resource_player(view)
}

/// Whether every sacrifice `plan` makes leaves the deed what it needs:
///
/// - never the permanent whose ability is being paid for (Dragon Engine fed
///   to the Ashnod's Altar that pays for its pump, Walking Ballista to the
///   one that pays for its counter): each sacrifice must have a permanent of
///   its own beside it, for all of them at once (a matching, Kuhn's);
/// - never the deed's last target: every target the deed asks for must be
///   left whatever the sacrifices take ([`keeps_a_target`], the Giant Growth
///   meant for the Bears Phyrexian Altar would eat). Where the view cannot
///   list or prove the deed's targets, no sacrifice is made.
///
/// A sacrifice of a count (`SacrificeX`) is not read and keeps no plan.
fn leaves_the_deed_its_fodder(
    view: &PlayerView,
    paying: Paying,
    plan: &baylee_client_core::manaplan::Plan,
) -> bool {
    let mut wants: Vec<Vec<baylee_core::ids::ObjectId>> = Vec::new();
    let mut fodder: Vec<baylee_core::ids::ObjectId> = Vec::new();
    for step in &plan.steps {
        for part in tap_parts(view, step.source, step.tap) {
            let filter = match part {
                CostPart::Sacrifice(filter) => *filter,
                CostPart::SacrificeX(_) => return false,
                _ => continue,
            };
            let may_take: Vec<&baylee_view::PublicObject> = view
                .battlefield
                .iter()
                .filter(|object| {
                    object.controller == you(view)
                        && baylee_ai::battlefield_may_match(view, filter, object, step.source)
                })
                .collect();
            fodder.extend(may_take.iter().map(|object| object.id));
            wants.push(
                may_take
                    .iter()
                    .filter(|object| object.id != paying.paid_for() && object.id != step.source)
                    .map(|object| object.id)
                    .collect(),
            );
        }
    }
    if wants.is_empty() {
        return true;
    }
    let Some(targets) = paying.targets(view) else {
        return false;
    };
    if !targets.iter().all(|req| keeps_a_target(view, req, &fodder)) {
        return false;
    }
    let mut taken: Vec<(baylee_core::ids::ObjectId, usize)> = Vec::new();
    (0..wants.len()).all(|want| {
        let mut seen = Vec::new();
        give(&wants, want, &mut taken, &mut seen)
    })
}

/// Kuhn's augmenting path for [`leaves_the_deed_its_fodder`]: a permanent of
/// its own for the sacrifice `want`, moving earlier answers where needed.
fn give(
    wants: &[Vec<baylee_core::ids::ObjectId>],
    want: usize,
    taken: &mut Vec<(baylee_core::ids::ObjectId, usize)>,
    seen: &mut Vec<baylee_core::ids::ObjectId>,
) -> bool {
    for &id in &wants[want] {
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        match taken.iter().position(|&(taken_id, _)| taken_id == id) {
            None => {
                taken.push((id, want));
                return true;
            }
            Some(at) => {
                let holder = taken[at].1;
                if give(wants, holder, taken, seen) {
                    // The holder moved on to another permanent; this one is
                    // `want`'s now.
                    if let Some(slot) = taken.iter_mut().find(|(t, w)| *t == id && *w == holder) {
                        slot.1 = want;
                    }
                    return true;
                }
            }
        }
    }
    false
}

/// Whether `spell`, cast the way `way` says, may be cast only with the
/// stack empty: neither an instant nor a card with flash printed on the face
/// cast. A flash an effect grants is not read, so such a spell is taken to
/// wait (the side that withholds).
fn waits_for_an_empty_stack(
    view: &PlayerView,
    spell: baylee_core::ids::ObjectId,
    way: CastModeKind,
) -> bool {
    let Some(card) = baylee_client_core::decision::known_cards(view)
        .find(|c| c.id == spell)
        .map(|c| c.card)
        .or_else(|| view.object(spell).and_then(|o| o.card))
    else {
        return true;
    };
    let face = match way {
        CastModeKind::Face(face)
        | CastModeKind::EscapeGranted { face, .. }
        | CastModeKind::LibraryTopLife { face, .. } => face,
        _ => usize::from(card.face),
    };
    let Some(def) = baylee_cards::by_index(card.index) else {
        return true;
    };
    let Some(printed) = def.faces.get(face) else {
        return true;
    };
    !(printed.types.contains(baylee_core::types::TypeSet::INSTANT)
        || def
            .keywords_for_face(face)
            .contains(baylee_cards_dsl::KeywordSet::FLASH))
}

/// `plan` with each step that sacrifices another permanent after every step
/// that permanent could be: a creature tapped for its own mana and then
/// sacrificed is two steps that work in that order and in no other
/// (Ashnod's Altar beside Llanowar Elves). The sacrifice is the player's
/// answer, so the run must not leave a later step a permanent the answer
/// may take. A plan whose converter chain fixes the order (the Altar's
/// mana pays a Signet's `{1}`, and the Elves tap after it) keeps its order,
/// and where a sacrifice still stands before a step whose permanent it may
/// take, there is no plan: the highlight withholds.
fn sacrifices_last(
    view: &PlayerView,
    mut plan: baylee_client_core::manaplan::Plan,
) -> Option<baylee_client_core::manaplan::Plan> {
    let takes = |step: &baylee_client_core::manaplan::Step| {
        tap_parts(view, step.source, step.tap)
            .iter()
            .find_map(|part| match part {
                CostPart::Sacrifice(filter) | CostPart::SacrificeX(filter) => Some(*filter),
                _ => None,
            })
    };
    if plan.steps.iter().all(|step| takes(step).is_none()) {
        return Some(plan);
    }
    let chained = plan.steps.iter().any(|step| {
        matches!(
            step.tap,
            Tap::Ability(index) if matches!(
                ability_at(view, step.source, index),
                Some(
                    AbilityDef::Activated { cost, .. }
                        | AbilityDef::ActivatedConditional { cost, .. }
                ) if cost.mana != ManaCost::ZERO
            )
        )
    });
    if !chained {
        // A stable sort: the other steps keep their order, and so do these.
        plan.steps.sort_by_key(|step| takes(step).is_some());
    }
    for (at, step) in plan.steps.iter().enumerate() {
        let Some(filter) = takes(step) else {
            continue;
        };
        let in_the_way = plan.steps[at + 1..].iter().any(|later| {
            later.source != step.source
                && view.object(later.source).is_some_and(|object| {
                    baylee_ai::battlefield_may_match(view, filter, object, step.source)
                })
        });
        if in_the_way {
            return None;
        }
    }
    Some(plan)
}

/// The taps that cast `spell` the way `way` says at `cost`: the ordinary
/// sources, and every restricted tap and restricted mana floating the engine
/// says may pay for that cast (CR 106.6). A non-Ally spell can never borrow
/// the Tea Shop's coloured Ally mana.
#[must_use]
pub fn plan_for_spell(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    spell: baylee_core::ids::ObjectId,
    way: CastModeKind,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_spend(
        Spend::cast(spell, way),
        Paying::Cast(spell, way),
        cost,
        pool,
        view,
        legal,
        &sources_for_spell(view, legal, spell),
        None,
        None,
        None,
    )
}

/// [`plan_for_spell`] over only the permanents `admit` admits, with `life` to
/// settle a Phyrexian symbol where given: how the Mana-AI's pick becomes
/// taps (`mana_ai::to_play`). The planner is the same one; it is only shown
/// fewer permanents.
#[must_use]
#[allow(clippy::too_many_arguments)] // `plan_for_spell`'s, the life and the pick
pub fn plan_for_spell_among(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    spell: baylee_core::ids::ObjectId,
    way: CastModeKind,
    life: Option<i32>,
    admit: &dyn Fn(baylee_core::ids::ObjectId) -> bool,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_spend(
        Spend::cast(spell, way),
        Paying::Cast(spell, way),
        cost,
        pool,
        view,
        legal,
        &sources_for_spell(view, legal, spell),
        life,
        None,
        Some(admit),
    )
}

/// [`plan_for_spell`], settling a Phyrexian symbol with 2 life only where
/// no mana pays it.
#[must_use]
pub fn plan_with_life_for_spell(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    spell: baylee_core::ids::ObjectId,
    way: CastModeKind,
    life: i32,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_spend(
        Spend::cast(spell, way),
        Paying::Cast(spell, way),
        cost,
        pool,
        view,
        legal,
        &sources_for_spell(view, legal, spell),
        Some(life),
        None,
        None,
    )
}

/// The mana for `source`'s own activation of its ability `index`. The source
/// itself stays reserved, and restricted mana pays only where the engine says
/// it may pay for an ability of this permanent: never mana "only to cast" a
/// spell (CR 106.6), and an Ally source's only for an Ally. A Phyrexian
/// symbol no source pays is left out of the taps and stands in the plan's
/// cost, where the pay row shows it open: the life is the player's to choose
/// (`phyrexian`).
#[must_use]
pub fn plan_for_activation(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    source: baylee_core::ids::ObjectId,
    index: u32,
) -> Option<baylee_client_core::manaplan::Plan> {
    plan_for_deed(cost, pool, view, legal, Paying::Ability(source, index))
}

/// The mana a suspend or a foretell of `card` costs, planned as an
/// activation of the card's is ([`plan_for_activation`]): restricted mana
/// pays only where the engine says it may pay for the card's own action
/// (`SpendFor::OtherFrom`, never mana "only to cast" a spell), and the card
/// is never a discard the payment makes.
#[must_use]
pub fn plan_for_special(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    paying: Paying,
) -> Option<baylee_client_core::manaplan::Plan> {
    debug_assert!(matches!(paying, Paying::Suspend(_) | Paying::Foretell(_)));
    plan_for_deed(cost, pool, view, legal, paying)
}

/// [`plan_for_activation`] and [`plan_for_special`]: the mana for a deed of
/// `paying`'s card or permanent, which stays reserved.
fn plan_for_deed(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    paying: Paying,
) -> Option<baylee_client_core::manaplan::Plan> {
    let source = paying.paid_for();
    // Read for an ability's Phyrexian symbols and nothing else.
    let life = matches!(paying, Paying::Ability(..))
        .then(|| {
            view.seat(baylee_client_core::decision::resource_player(view))
                .map(|seat| seat.life)
        })
        .flatten();
    let plain: Vec<Source> = sources(view, legal)
        .into_iter()
        .filter(|candidate| candidate.id != source)
        .collect();
    plan_spend(
        Spend::Activate(source),
        paying,
        cost,
        pool,
        view,
        legal,
        &plain,
        life,
        Some(source),
        None,
    )
}

/// The mana an open payment window is planned from: what floats and every
/// source, a counter-paid mana ability once per activation its counters
/// pay, with the restricted mana the engine says may pay what the window
/// owes (`Spend::Owed`) earmarked for it (`paystage::WindowMana`). The
/// window pays what the reach lit ([`plan_for_spell`] plans the same way):
/// Hymn to Tourach beside Great Hall's black and Study Hall, Prowling
/// Nightstalker with a Repository's two counters.
#[must_use]
pub fn window_inputs(
    view: &PlayerView,
    legal: &LegalActions,
    pool: &baylee_view::ManaPoolView,
) -> baylee_client_core::paystage::WindowMana {
    spend_inputs(view, legal, pool, Spend::Owed)
}

/// The mana a payment for `spend` is planned from, as [`window_inputs`]
/// reads the window's: what floats and every source, with the restricted
/// mana the engine names for `spend` in `legal` earmarked for it. The X
/// question of a cast reads the cast's (`Duel::cap_x`), out of the offer the
/// cast was begun from: X is announced before any mana ability is activated
/// (CR 601.2b, 601.2g), so what floats and what may tap are that offer's.
#[must_use]
pub fn spend_inputs(
    view: &PlayerView,
    legal: &LegalActions,
    pool: &baylee_view::ManaPoolView,
    spend: Spend,
) -> baylee_client_core::paystage::WindowMana {
    let mut plain = sources_in(view, legal, false);
    baylee_ai::spend::repeat_counter_sources(view, &mut plain);
    let restricted = restricted_sources(view, legal);
    baylee_ai::spend::inputs_for(
        legal,
        spend,
        baylee_ai::spend::Mana {
            pool,
            plain: &plain,
            restricted: &restricted,
        },
    )
}

/// Whether tapping `object` sets off a non-mana trigger (City of Brass,
/// Psychic Venom, Blight, Manabarbs, Lifetap).
fn taps_set_off_a_trigger(view: &PlayerView, object: &baylee_view::PublicObject) -> bool {
    baylee_ai::taps_set_off_a_trigger(view, object)
}

/// Whether tapping this source costs anything **beyond** the tap.
///
/// Deliberately not a sixth reader in [`baylee_cards_dsl`]'s family: all five
/// of those answer what comes *out* of an ability and every one of them is
/// about the `AddMana`. This asks what goes *in*, and it is a planner's
/// question — a label and a mana bubble do not care what a tap costs. It is
/// in this module for the reason the module exists: reading a cost off a card
/// takes the compiled registry.
///
/// **A positive list of exactly one.** Anything that is not
/// [`CostPart::TapSelf`] is a price, so a `CostPart` added tomorrow is priced
/// without anyone remembering this function. Listing what counts as expensive
/// instead would go silent on the next variant, and silent here means free.
///
/// Asked only of a printed ability, where the cost is on the card. The CR
/// 305.6 shortcut is the tap and nothing else ([`Source::fixed`]), and a
/// granted ability is free by construction — see [`granted_source`].
fn priced(cost: &Cost, effects: &[Effect]) -> bool {
    // The two halves of a price, and they sit in different places on the
    // card. One is written in the cost — a land sacrificed, a counter
    // removed, a life paid. The other is written in the effects, beside the
    // mana: Adarkar Wastes charges nothing to tap and deals you a damage for
    // the privilege. Both are reasons to reach for a different land first,
    // and neither is visible to the other.
    let costs_more_than_a_tap = cost
        .parts
        .iter()
        .any(|part| !matches!(part, CostPart::TapSelf));
    // A rider is an effect that is not mana. Counting effects instead read a
    // Karoo's second `AddMana` as a rider, which the dedup never noticed —
    // a Karoo has one mode — and the matcher would have: a free land ranked
    // behind every other free land.
    let does_more_than_add = effects
        .iter()
        .any(|effect| !matches!(effect, Effect::AddMana { .. }));
    costs_more_than_a_tap || does_more_than_add
}

/// Ability `index` of `object`, out of the registry — see
/// [`printed_abilities`] for which list.
#[must_use]
pub fn ability_at(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    index: u32,
) -> Option<&'static AbilityDef> {
    if let Some(object) = view.object(object) {
        if let Some(slot) = baylee_engine::choice::granted_slot(index) {
            let grant = object.grant(slot)?;
            let rules = grant.rules?;
            return baylee_cards::by_index(rules.card)?
                .abilities_for_face(usize::from(rules.face))
                .get(usize::try_from(grant.ability?).ok()?);
        }
        return printed_abilities(object).get(usize::try_from(index).ok()?);
    }
    let held = baylee_client_core::decision::known_cards(view).find(|c| c.id == object)?;
    baylee_cards::by_index(held.card.index)?
        .abilities_for_face(usize::from(held.card.face))
        .get(usize::try_from(index).ok()?)
}

/// Every ability `object` prints, from the list the engine's ability index
/// points into, in the engine's own order (`Object::abilities`).
///
/// First the card the abilities are *printed on*
/// ([`baylee_view::PublicObject::rules`]): a copy's is the copied card's, and
/// reading the copy's own card for it named the wrong ability, or none. The
/// face matters for the same reason — an MDFC's back has its own abilities,
/// and reading the front's list for it would name the wrong one.
///
/// Then the token definition ([`baylee_view::PublicObject::token`]), because
/// a token has no card and so no `rules`. While this read `rules` alone,
/// nothing on this client could read a single token ability: a Treasure was
/// never a mana source, and seventeen of them left a four-mana spell neither
/// castable nor reachable with the lands tapped (#210, measured in play).
///
/// Two copies of a registry token are out of its reach, because the host
/// fills `rules` only from a card and `token` only from the object's own
/// definition: a card copying a Treasure has neither and answers nothing,
/// and a registry token that has become a copy of *another* registry token
/// answers its own definition rather than the copied one. Closing either
/// needs the view to name the token a copied list came from.
#[must_use]
pub fn printed_abilities(object: &baylee_view::PublicObject) -> &'static [AbilityDef] {
    if let Some(rules) = object.rules {
        return baylee_cards::by_index(rules.card)
            .map_or(&[], |def| def.abilities_for_face(rules.face as usize));
    }
    // Face down, a token has no text (CR 708.2), and the host names its
    // definition whether or not the seat may know it.
    object
        .token
        .filter(|_| !object.status.is_face_down())
        .and_then(baylee_cards::tokens::by_token_id)
        .map_or(&[], |token| token.abilities)
}

/// Whether this printed ability is the **same button** as the CR 305.6
/// shortcut the engine already offered for this permanent.
///
/// The ability chooser's question, and it is not the planner's. A Forest
/// prints `{T}: Add {G}` and the engine offers the shortcut for the same tap,
/// so listing both is listing one button twice — that is the whole of what
/// this is for, and it is why it compares what comes *out* rather than
/// trusting that anything readable must be a duplicate.
///
/// Asking "is this readable as a source" instead was a defect with two faces.
/// A ridered tap became readable with #149, so Yavimaya Coast's `{T}: Add
/// {G} or {U}. This land deals 1 damage to you.` was struck off the menu the
/// day the planner learned to read it — and the planner will not choose it
/// either, because `priced` ranks it behind the clean tap, so the land's
/// coloured half was reachable by no route at all. The same sentence had been
/// quietly true of every priced tap since #165: Havenwood Battleground's
/// `{T}, Sacrifice this land: Add {G}{G}` is read, so it was struck off, and
/// once the clean tap won the dedup nothing offered it either.
///
/// So the strict reader is the right one here and the relaxed one is not.
/// CR 305.6 mana is a free, single-effect, one-colour tap by definition, so
/// an ability that is anything else cannot be the shortcut wearing a card's
/// clothes.
#[must_use]
pub fn duplicates_intrinsic(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    index: u32,
) -> bool {
    let Some(intrinsic) = view
        .object(object)
        .and_then(|o| basic_land_color(&o.subtypes))
    else {
        // No basic land type, so there is no shortcut to duplicate.
        return false;
    };
    let Some(ability) = ability_at(view, object, index) else {
        return false;
    };
    let (AbilityDef::Activated {
        cost,
        effects,
        mana_ability: true,
        ..
    }
    | AbilityDef::ActivatedConditional {
        cost,
        effects,
        mana_ability: true,
        ..
    }) = ability
    else {
        return false;
    };
    // The strict door on purpose: a tap that also does something else is a
    // different button from the shortcut, whatever mana it happens to make.
    let Some((source, amount, restricted)) = baylee_cards_dsl::mana_shape(cost, effects) else {
        return false;
    };
    if restricted || amount != Some(1) {
        return false;
    }
    produced_colors(view, object, index, source).as_deref() == Some(&[intrinsic][..])
}

/// The source that ability `index` of `object` is, when it is one this client
/// can read.
///
/// Also the answer to "is this a mana ability" for the ability chooser, which
/// has to leave them out: a Forest's printed `{T}: Add {G}` is the same tap as
/// the CR 305.6 shortcut, and offering both is offering the same button twice.
#[must_use]
pub fn printed_source(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    index: u32,
) -> Option<Source> {
    mana_ability(view, object, index, ability_at(view, object, index)?)
}

/// Builds an owned planner source from the shared ability reading.
fn mana_ability(
    view: &PlayerView,
    id: baylee_core::ids::ObjectId,
    index: u32,
    ability: &'static AbilityDef,
) -> Option<Source> {
    read_mana_ability(
        view,
        id,
        index,
        ability,
        |colors, amount, bundle, priced| Source {
            id,
            tap: Tap::Ability(index),
            colors: colors.into_owned(),
            amount,
            bundle,
            priced,
            preserve: 0,
            snow: false,
            dear: None,
            converter: None,
            bonus: Vec::new(),
            fodder: None,
        },
    )
}

/// Reads one ability as a mana source, or decides it is not one this can use.
///
/// The reading itself is [`baylee_cards_dsl::mana_with_riders`], which is where it
/// has to live: the same question is asked of an ability a continuous effect
/// *grants*, and that one is not printed on any card, so this module cannot
/// be the one that knows the answer. What the shape leaves open is which
/// colours a source that depends on the board makes, and that is this
/// module's to answer — it is the one with a [`PlayerView`] in its hand.
fn read_mana_ability<T>(
    view: &PlayerView,
    id: baylee_core::ids::ObjectId,
    index: u32,
    ability: &'static AbilityDef,
    read: impl FnOnce(Cow<'_, [ManaColor]>, u8, bool, bool) -> T,
) -> Option<T> {
    read_mana_ability_with_restrictions(view, id, index, ability, false, read)
}

/// The same reading, with restricted mana admitted only when the caller can
/// prove its purpose is legal. Context-free planning keeps the refusal above.
fn read_mana_ability_with_restrictions<T>(
    view: &PlayerView,
    id: baylee_core::ids::ObjectId,
    index: u32,
    ability: &'static AbilityDef,
    allow_restricted: bool,
    read: impl FnOnce(Cow<'_, [ManaColor]>, u8, bool, bool) -> T,
) -> Option<T> {
    // `ActivatedConditional` belongs here beside `Activated`, and the
    // condition is deliberately not re-checked: this list is built from
    // `LegalActions` and nothing else, and the engine offers a conditional
    // ability only once its condition holds. Reading the first variant alone
    // meant a permanent whose *only* mana ability has a condition on it
    // counted for nothing — Mox Opal is exactly that card, so a player with
    // metalcraft up had the planner tap around a mana it was being offered.
    let (AbilityDef::Activated {
        cost,
        effects,
        mana_ability: true,
        ..
    }
    | AbilityDef::ActivatedConditional {
        cost,
        effects,
        mana_ability: true,
        ..
    }) = ability
    else {
        return None;
    };
    // A plan and a mana pip carry colour choices only. Activating a source
    // such as Urza still belongs in the ability sheet, where the normal
    // activation can ask which permanent to tap.
    if cost.parts.iter().any(cost_part_needs_choice) {
        return None;
    }
    // The single-clause reader and bundles are disjoint: `mana_written`
    // refuses a second AddMana, and `mana_bundle` requires multiple. Ask the
    // common question first, avoiding a bundle Vec that a plain land would
    // immediately discard. Riders remain accepted by both DSL readers.
    let Some((source, amount, restricted)) = baylee_cards_dsl::mana_with_riders(cost, effects)
    else {
        // One "if" for a whole ability (Gemstone Caverns, River of Tears):
        // the host ran it, and the `if` itself is no rider, so only the
        // cost can price this tap.
        if let Some(branched) = baylee_cards_dsl::mana_branched(cost, effects) {
            let colors = host_colors(view, id, index)?;
            return Some(read(
                Cow::Borrowed(colors),
                branched.amount,
                false,
                priced(cost, &[]),
            ));
        }
        // "For each color among permanents you control" (Bloom Tender): a
        // bundle whose colours the host read off the board.
        if baylee_cards_dsl::mana_of_each_color(cost, effects).is_some() {
            let colors = host_colors(view, id, index)?;
            let amount = u8::try_from(colors.len()).ok()?;
            return Some(read(Cow::Borrowed(colors), amount, true, priced(cost, &[])));
        }
        // Bundle colours are fixed in the definition, not projected from
        // the board. Keep this already-owned Vec for the planner and read
        // it directly for the table's colour tally.
        let colors = baylee_cards_dsl::mana_bundle(cost, effects)?;
        let amount = u8::try_from(colors.len()).unwrap_or(u8::MAX);
        return Some(read(
            Cow::Owned(colors),
            amount,
            true,
            priced(cost, effects),
        ));
    };
    // Context-free planning still refuses restricted mana: what a Cavern of
    // Souls' mana may pay for is a rules question. The purpose-specific
    // caller below proves it before admitting this source.
    if restricted && !allow_restricted {
        return None;
    }
    // A noted activation's types are one fixed package, including repetitions,
    // not an ordinary choice of one colour. Its projected length is its amount.
    if source == baylee_cards_dsl::ManaSource::NotedActivationMana {
        let colors = produced_colors(view, id, index, source)?;
        let amount = u8::try_from(colors.len()).ok()?;
        return Some(read(
            Cow::Owned(colors),
            amount,
            true,
            priced(cost, effects),
        ));
    }
    // An amount only the board can count is read off the board, where the
    // view shows all of it: Harabaz Druid's X is the Allies its controller
    // has (`baylee_ai::mana_poured`, the house AI's reading too). What the
    // view cannot count — an announced X, a target's mana value — is still
    // refused, because a plan that guessed would leave a board half tapped.
    // A bubble asks a smaller question and takes it — see [`offers`]. A tap
    // that pours nothing at this board is no source at all.
    let amount = amount
        .or_else(|| baylee_ai::mana_poured(view, id, effects))
        .filter(|amount| *amount > 0)?;
    with_produced_colors(view, id, index, source, |colors| {
        read(Cow::Borrowed(colors), amount, false, priced(cost, effects))
    })
}

/// What the host says ability `index` of `object` makes now, for an ability
/// [`baylee_cards_dsl::mana_branched`] or
/// [`baylee_cards_dsl::mana_of_each_color`] reads: the answer is the board's,
/// so the colours are read and not worked out.
fn host_colors(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    index: u32,
) -> Option<&[ManaColor]> {
    let board = view.object(object)?.board_mana.as_ref()?;
    (board.index == index).then_some(board.colors.as_slice())
}

/// Which colours a read mana source actually makes, at this board.
///
/// The half of the reading that needs a game. Two of the four sources have no
/// answer without one, which is why [`baylee_cards_dsl::mana_shape`] stops
/// one step earlier and hands the `ManaSource` back for a caller holding a
/// [`PlayerView`] to finish.
///
/// Those two are finished by **reading the answer**, not by working it out.
/// Reflecting Pool, Exotic Orchard and Fellwar Stone want the union of
/// `produced_colors` over the lands of one side of the table, and that is a
/// *projected* characteristic — a Chromatic Lantern's grant is in it and so
/// is a land that has lost its abilities — which no registry carries and no
/// client can compute. So `baylee-gamehost` resolves both through the
/// engine's own `resolve::colors_of` and puts the result on the permanent
/// (`PublicObject::board_mana`), exactly as it does for a granted ability.
/// Before that existed this arm answered `None` and a Reflecting Pool was
/// dead mana: it counted for nothing in a plan, lit up for nothing in hand,
/// and could not be tapped by hand either.
///
/// `object` and `index` are what turn the view's answer back into *this*
/// ability's: the host named which printed ability it resolved, and a
/// permanent with a second mana ability beside it must not read the first
/// one's colours onto the second's row.
pub fn produced_colors(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    index: u32,
    source: baylee_cards_dsl::ManaSource,
) -> Option<Vec<baylee_core::mana::ManaColor>> {
    with_produced_colors(view, object, index, source, <[ManaColor]>::to_vec)
}

/// Lends colours only for this synchronous call, including the stack-local
/// fixed colour. Choices and host projections keep their existing storage.
fn with_produced_colors<T>(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    index: u32,
    source: baylee_cards_dsl::ManaSource,
    read: impl FnOnce(&[ManaColor]) -> T,
) -> Option<T> {
    match source {
        baylee_cards_dsl::ManaSource::Fixed(color) => Some(read(std::slice::from_ref(&color))),
        baylee_cards_dsl::ManaSource::Choice(colors) => Some(read(colors)),
        // These are the host's to answer, and the chosen colour is the
        // one the client could not have derived with the whole board in
        // front of it: the answer is on the object, printed on no card.
        baylee_cards_dsl::ManaSource::IntrinsicBasicLandTypes
        | baylee_cards_dsl::ManaSource::CommanderIdentity
        | baylee_cards_dsl::ManaSource::ColorsAmong { .. }
        | baylee_cards_dsl::ManaSource::CircledColors
        | baylee_cards_dsl::ManaSource::ExiledWithSource
        | baylee_cards_dsl::ManaSource::LandColor { .. }
        | baylee_cards_dsl::ManaSource::NotedActivationMana
        | baylee_cards_dsl::ManaSource::Chosen
        | baylee_cards_dsl::ManaSource::ChosenOr(_) => {
            let board = view.object(object)?.board_mana.as_ref()?;
            (board.index == index).then(|| read(&board.colors))
        }
    }
}

/// Every tap `object` has for mana, **one per ability** rather than one per
/// permanent.
///
/// The mirror image of [`sources`], and the two differences are both the
/// mana bubble's doing.
///
/// It does **not** dedupe. `sources` reduces a permanent to the one tap a
/// plan may spend, because two entries would let the planner pay `{G}{G}`
/// with one Forest. A bubble has the opposite problem: a Plains under an
/// effect granting it any colour makes `{W}` without asking and the other
/// four by asking, and a list that kept only the grant would put the player
/// through a colour prompt to get the white the land already prints.
/// [`baylee_client_core::manaplan::pours`] does the reducing instead, and it
/// reduces per *colour*.
///
/// And it reads each ability through [`baylee_cards_dsl::mana_offer`], which
/// asks only what colours are on offer — see there for why a bubble may draw
/// two abilities a planner must refuse, and why it is told whether the amount
/// behind one of them is a number.
#[must_use]
pub fn offers(
    view: &PlayerView,
    legal: &LegalActions,
    object: baylee_core::ids::ObjectId,
) -> Vec<baylee_client_core::manaplan::Offer> {
    use baylee_client_core::manaplan::Offer;
    let mut out = Vec::new();
    if legal.mana_abilities.contains(&object)
        && let Some(permanent) = view.battlefield.iter().find(|o| o.id == object)
        && let Some(source) =
            baylee_client_core::manaplan::intrinsic_source(object, &permanent.subtypes)
    {
        out.push(Offer {
            tap: Tap::Intrinsic,
            colors: source.colors,
            // One mana of a colour its land types give it, by CR 305.6 and by
            // nothing else: there is no card text to read and no amount to doubt.
            amount: Some(1),
            plain: true,
        });
    }
    for &(id, index) in &legal.abilities {
        if id != object {
            continue;
        }
        let read = match baylee_engine::choice::granted_slot(index) {
            // A grant is on no card the permanent has, so there is no ability
            // to read: the host has already reduced it to colours *and* a
            // count, which is why a grant is always a number here. It does so
            // for a bare tap only (`baylee_cards_dsl::tap_only`).
            Some(slot) => granted_source(view, object, slot)
                .map(|source| (source.colors, Some(source.amount), true)),
            None => match ability_at(view, object, index) {
                Some(
                    AbilityDef::Activated {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }
                    | AbilityDef::ActivatedConditional {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    },
                ) if !cost.parts.iter().any(cost_part_needs_choice) => {
                    baylee_cards_dsl::mana_offer(cost, effects)
                        .and_then(|(source, amount)| {
                            Some((produced_colors(view, object, index, source)?, amount))
                        })
                        .or_else(|| {
                            let branched = baylee_cards_dsl::mana_branched(cost, effects)?;
                            Some((
                                host_colors(view, object, index)?.to_vec(),
                                Some(branched.amount),
                            ))
                        })
                        .map(|(colors, amount)| (colors, amount, plain(cost, effects)))
                }
                _ => None,
            },
        };
        if let Some((colors, amount, plain)) = read.filter(|(colors, ..)| !colors.is_empty()) {
            out.push(Offer {
                tap: Tap::Ability(index),
                colors,
                amount,
                plain,
            });
        }
    }
    out
}

/// Whether a printed mana ability is the tap and nothing else, for mana like
/// any other: [`baylee_client_core::manaplan::Offer::plain`].
///
/// Asked of an ability [`offers`] has read, so what else it could do beside
/// the mana is ruled out; what is left is a price in its cost and a rider on
/// the mana (`ManaRestriction` without `restricts`), which the readers of
/// colours and amounts leave out.
fn plain(cost: &Cost, effects: &'static [Effect]) -> bool {
    let mut rides = false;
    Effect::walk(effects, &mut 0, &mut |effect| {
        rides |= matches!(
            effect,
            Effect::AddMana {
                restriction: Some(_),
                ..
            }
        );
    });
    cost.parts == [CostPart::TapSelf] && !rides
}

/// Whether one press of this tap pours a number this side of the wire can
/// name.
///
/// It is whether [`offers`] gives an amount, asked of one tap and without a
/// `LegalActions` in hand — because its two callers ask *after* the pips are
/// built: what prefix a bubble carries, and whether a written mana row opens a
/// bubble of its own rather than being sent.
///
/// Everything but a printed ability answers yes. The CR 305.6 shortcut is one
/// mana of the land's own colour and there is no text to doubt; a grant has
/// already been reduced to colours and a count by the host.
pub fn countable(view: &PlayerView, object: baylee_core::ids::ObjectId, tap: Tap) -> bool {
    let Tap::Ability(index) = tap else {
        return true;
    };
    if baylee_engine::choice::granted_slot(index).is_some() {
        return true;
    }
    match ability_at(view, object, index) {
        Some(
            AbilityDef::Activated {
                cost,
                effects,
                mana_ability: true,
                ..
            }
            | AbilityDef::ActivatedConditional {
                cost,
                effects,
                mana_ability: true,
                ..
            },
        ) => baylee_cards_dsl::mana_offer(cost, effects).is_none_or(|(_, amount)| amount.is_some()),
        // Not a mana ability at all, or a card this client cannot read.
        // Being unable to say "this is X" is not the same as saying it is.
        _ => true,
    }
}

/// The mana a continuous effect grants `object` the ability to make.
///
/// Read off the view rather than the registry, because there is nothing in
/// the registry to read: a land under a Chromatic Lantern has an ability its
/// printed card does not mention. `baylee-gamehost` projects what it makes
/// (see `PublicObject::granted_mana`) precisely so this client can plan
/// through it instead of leaving the player to tap those lands by hand.
///
/// `slot` is which granted ability is being asked about, and the answer is
/// `None` for every slot but the one the view named: Urza's Saga is granted
/// two abilities and only one of them makes mana. Saying otherwise would tap
/// the permanent for a Construct and then try to pay a spell with it.
#[must_use]
pub fn granted_source(
    view: &PlayerView,
    object: baylee_core::ids::ObjectId,
    slot: u32,
) -> Option<Source> {
    let granted = view.object(object)?.granted_mana_for(slot)?;
    Some(Source {
        id: object,
        tap: Tap::Ability(baylee_engine::choice::granted_ability(slot)),
        colors: granted.colors.clone(),
        amount: granted.amount,
        // Never a bundle, and by construction rather than by observation:
        // `GrantedMana` is filled from `baylee_cards_dsl::simple_mana`, which
        // is the strictest reader in the family and refuses a second
        // `AddMana` outright. A grant that could bundle would have to come
        // through a different door than this one.
        bundle: false,
        // Free, and for the same reason: `GrantedMana` carries colours and an
        // amount and **no cost**, so free is the only thing this can say, and
        // it is right for the card that grants them — a Chromatic Lantern's
        // is `{T}` and nothing more. Saying otherwise would be worse than
        // imprecise: a Lantern'd Mountain offers the intrinsic tap *and* the
        // grant, and a priced grant would lose the dedup to the intrinsic and
        // leave the land making red only, the Lantern's whole point undone.
        priced: false,
        preserve: 0,
        snow: false,
        dear: None,
        converter: None,
        bonus: Vec::new(),
        fodder: None,
    })
}

/// How many abilities the face this object is showing prints.
///
/// The bound [`table_mana`] walks, rather than a number chosen by hand: a
/// scan that stopped at eight would miss the ninth ability of whatever card
/// eventually has one, and it would miss it in silence.
#[must_use]
pub fn ability_count(view: &PlayerView, object: baylee_core::ids::ObjectId) -> usize {
    view.object(object)
        .map_or(0, |o| printed_abilities(o).len())
}

/// The five basic land types and the mana CR 305.6 gives them.
///
/// Deliberately **not** [`basic_land_color`], which answers `None` for a
/// land with two basic types because a planner has to know which single
/// colour a tap produces. The hearth is asking a different question — what
/// colours are standing on this table — and a Taiga is an honest answer of
/// two.
const BASIC_MANA: [(baylee_core::ids::SubtypeId, baylee_core::mana::ManaColor); 5] = {
    use baylee_core::generated::subtypes::land;
    use baylee_core::mana::ManaColor;
    [
        (land::PLAINS, ManaColor::White),
        (land::ISLAND, ManaColor::Blue),
        (land::SWAMP, ManaColor::Black),
        (land::MOUNTAIN, ManaColor::Red),
        (land::FOREST, ManaColor::Green),
    ]
};

#[cfg(test)]
std::thread_local! {
    /// Per-test-thread count of full mana reads, including the registry walk.
    /// The table tests exercise real frame systems without timing assertions.
    pub static TABLE_MANA_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How much of each colour of mana stands on the whole table.
///
/// Indexed the way [`ManaColor`] is numbered and `tabletop::PIE` is ordered
/// — white, blue, black, red, green — so it feeds the five flames at the
/// middle of the table straight off.
///
/// **A count of permanents, not of mana.** A Sol Ring makes two and a
/// Nykthos makes as many as your devotion; neither is a colour, and a tally
/// that summed amounts would be answering "how big is the biggest turn
/// possible here" rather than "what is this table made of". So each
/// permanent that can make coloured mana is worth exactly **one**, split
/// between the colours it may make: a Forest is a whole green, a Command
/// Tower is a fifth of each. Splitting is the honest reading of a colour
/// nobody has chosen yet — a Command Tower that lit all five fires at full
/// height would say there is a table's worth of white here when there is
/// one land.
///
/// **Presence, not availability.** A tapped land counts and so does a
/// summoning-sick dork. The question is what colours are at this table, and
/// a fire that went out every time its controller spent their mana would be
/// a second, noisier turn indicator — which the rail already is. It is also
/// what makes the reading cheap: no `LegalActions`, so the same walk answers
/// for every seat's permanents and not only for the one holding priority.
///
/// A **token** counts through its definition ([`printed_abilities`]), so a
/// Treasure feeds every fire a fifth; until #210 it counted for nothing. A
/// **face-down** permanent's basic types count for nothing, which is right:
/// nobody at the table knows what it makes.
#[must_use]
pub fn table_mana(view: &PlayerView) -> [f32; 5] {
    #[cfg(test)]
    TABLE_MANA_READS.with(|reads| reads.set(reads.get() + 1));
    let mut tally = [0.0_f32; 5];
    for object in &view.battlefield {
        // One permanent, one union of colours, counted once. Building the
        // set first is what stops a land being counted twice — a printed
        // `{T}: Add {G}` beside the type line's own green — and it is the
        // same rule `sources` enforces by deduplicating on `id`.
        let mut colors = [false; 5];
        if !object.status.is_face_down() {
            for (subtype, color) in BASIC_MANA {
                if object.subtypes.contains(subtype) {
                    colors[color as usize] = true;
                }
            }
        }
        for granted in object.granted_mana_options() {
            for color in &granted.colors {
                if let Some(slot) = colors.get_mut(*color as usize) {
                    *slot = true;
                }
            }
        }
        for (index, ability) in printed_abilities(object).iter().enumerate() {
            let Ok(index) = u32::try_from(index) else {
                continue;
            };
            let _ = read_mana_ability(view, object.id, index, ability, |made, _, _, _| {
                for &color in made.as_ref() {
                    if let Some(slot) = colors.get_mut(color as usize) {
                        *slot = true;
                    }
                }
            });
        }

        let made = colors.iter().filter(|on| **on).count();
        if made == 0 {
            continue;
        }
        #[allow(clippy::cast_precision_loss)] // five at the most
        let share = 1.0 / made as f32;
        for (slot, on) in tally.iter_mut().zip(colors) {
            if on {
                *slot += share;
            }
        }
    }
    tally
}

/// The printed cost of a card in hand.
#[must_use]
pub fn hand_cost(card: &baylee_view::HandObject) -> Option<ManaCost> {
    let def = baylee_cards::by_index(card.card.index)?;
    let face = def
        .faces
        .get(card.card.face as usize)
        .or(def.faces.first())?;
    Some(face.mana_cost)
}
/// The paid mana abilities whose output is a count of the board, which
/// [`baylee_ai::mana_converters`] reads only as a fixed number: Cabal Coffers'
/// "`{2}`, `{T}`: Add `{B}` for each Swamp you control", and every land and
/// artifact written the same way. What it makes is counted by the same
/// reader every other source of this kind is ([`baylee_ai::mana_poured`]),
/// which answers `None` for a count the view cannot show, and then the
/// ability is no converter at all.
///
/// The cost is the mana and the tap and nothing else, as for any converter,
/// and the planner reaches for it only when nothing pays without it.
fn counted_converters(
    view: &PlayerView,
    legal: &LegalActions,
) -> Vec<(
    baylee_core::ids::ObjectId,
    baylee_client_core::manaplan::Converter,
)> {
    let life = view
        .seat(baylee_client_core::decision::resource_player(view))
        .map_or(i32::MAX, |seat| seat.life);
    legal
        .abilities
        .iter()
        .copied()
        .chain(
            legal
                .unpaid_abilities
                .iter()
                .map(|&(id, index, _)| (id, index)),
        )
        .filter(|&(id, _)| legal.activation_increase(id) == 0)
        .filter_map(|(id, index)| {
            let (AbilityDef::Activated {
                cost,
                effects,
                mana_ability: true,
                timing,
                ..
            }
            | AbilityDef::ActivatedConditional {
                cost,
                effects,
                mana_ability: true,
                timing,
                ..
            }) = ability_at(view, id, index)?
            else {
                return None;
            };
            // As the seat's converters are read (`baylee_ai::mana_converters`):
            // "activate only as an instant" is no payment's, and a tap the
            // seat's life could not survive is no source.
            if cost.mana == ManaCost::ZERO
                || cost.mana.has_variable()
                || !matches!(cost.parts, [baylee_cards_dsl::CostPart::TapSelf])
                || matches!(timing, baylee_cards_dsl::ActivationTiming::PriorityOnly)
            {
                return None;
            }
            let harm = baylee_ai::mana_ability_harm(view, id, index);
            if harm > 0 && harm >= life {
                return None;
            }
            let [
                Effect::AddMana {
                    source: baylee_cards_dsl::ManaSource::Fixed(color),
                    amount,
                    distribution: baylee_cards_dsl::ManaDistribution::OneColor,
                    restriction: None,
                },
            ] = *effects
            else {
                return None;
            };
            if matches!(amount, baylee_cards_dsl::Amount::Fixed(_)) {
                return None;
            }
            let poured = baylee_ai::mana_poured(view, id, effects).filter(|n| *n > 0)?;
            Some((
                id,
                baylee_client_core::manaplan::Converter {
                    tap: Tap::Ability(index),
                    cost: cost.mana,
                    colors: vec![*color; usize::from(poured)],
                    bundle: true,
                    picks: 0,
                },
            ))
        })
        .collect()
}

/// Whether a step of `plan` taps a permanent whose cost asks the player
/// something (a creature to sacrifice, a permanent to tap).
///
/// Such a plan is not paid in a payment window: the window is answered in
/// one action and has no answer for the question the tap raises, so the
/// engine would hand the whole of it back. It is tapped first instead, one
/// step at a time, and the question reaches the player as any other does.
#[must_use]
pub fn plan_asks(view: Option<&PlayerView>, plan: &baylee_client_core::manaplan::Plan) -> bool {
    let Some(view) = view else {
        return false;
    };
    plan.steps.iter().any(|step| match step.tap {
        Tap::Ability(index) => matches!(
            ability_at(view, step.source, index),
            Some(
                AbilityDef::Activated { cost, .. } | AbilityDef::ActivatedConditional { cost, .. }
            ) if cost.parts.iter().any(cost_part_needs_choice)
        ),
        Tap::Intrinsic => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, token};

    /// A sacrifice is only proposed where the view proves the target stays.
    /// A least number the view cannot count is no such proof; "up to" a
    /// counted number needs none.
    #[test]
    fn a_counted_least_number_of_targets_is_not_provable() {
        use baylee_cards_dsl::{Amount, Condition, Filter, TargetSpec};
        const WHAT: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
        const WITH_GIFT: Amount = Amount::IfCondition {
            condition: &Condition::GiftWasPromised,
            then: &Amount::Fixed(0),
            otherwise: &Amount::Fixed(1),
        };
        let one = Some(TargetReq::one(WHAT));
        let up_to = Some(TargetReq::up_to_amount(WHAT, &WITH_GIFT));
        let exactly = Some(TargetReq::exactly_amount(WHAT, &WITH_GIFT));
        assert_eq!(
            required([&one, &up_to, &None]),
            Some(vec![&TargetReq::one(WHAT)])
        );
        assert_eq!(required([&one, &exactly, &None]), None);
    }
    use baylee_core::ids::ObjectId;
    use baylee_core::mana::ManaColor;
    use baylee_engine::choice::{GRANTED_ABILITY, RestrictedTaps};

    mod borrowed;

    #[test]
    fn urzas_mana_is_an_ordinary_activation_with_an_object_choice() {
        use baylee_client_core::{Lang, interaction::Interaction};
        use baylee_core::ids::PlayerId;
        use baylee_engine::choice::{Pending, PlayerAction};

        let urza = card(1, 0, "Urza, Lord High Artificer");
        let id = urza.id;
        let view = ViewBuilder::new(2).with_battlefield(0, [urza]).build();
        let legal = LegalActions {
            abilities: vec![(id, 1)],
            ..Default::default()
        };
        // The seat's reading counts the tap, with the permanents its cost may
        // tap (none here), and the pips and the bubble still have none.
        let read = sources(&view, &legal);
        assert_eq!(read.len(), 1);
        assert!(
            read[0]
                .fodder
                .as_ref()
                .is_some_and(|f| f.candidates.is_empty())
        );
        assert!(offers(&view, &legal, id).is_empty());

        let seat = PlayerId::new(0);
        let interaction = Interaction::new(
            Pending::Priority {
                player: seat,
                legal: Box::new(legal),
            },
            seat,
        );
        let options = crate::abilities::options_for(Lang::En, &view, &interaction, id, None);
        assert_eq!(options.len(), 1);
        assert!(options[0].mana && options[0].pour.is_none());
        assert_eq!(
            options[0].action,
            PlayerAction::ActivateAbility {
                source: id,
                ability_index: 1
            },
        );
    }

    #[test]
    fn intrinsic_mana_reads_hacked_land_colors_from_the_host() {
        let mut land = card(7, 0, "Tropical Island");
        let id = land.id;
        land.subtypes = baylee_core::types::SubtypeSet::from_slice(&[
            baylee_core::generated::subtypes::land::ISLAND,
        ]);
        land.board_mana = Some(projected(&[ManaColor::Blue], 0));
        let view = ViewBuilder::new(2).with_battlefield(0, [land]).build();
        let legal = LegalActions {
            abilities: vec![(id, 0)],
            ..LegalActions::default()
        };

        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].colors, vec![ManaColor::Blue]);
        assert_eq!(sources[0].tap, Tap::Ability(0));
        assert_eq!(sources[0].amount, 1);
        let offers = offers(&view, &legal, id);
        assert_eq!(offers.len(), 1);
        assert_eq!(offers[0].colors, vec![ManaColor::Blue]);
        assert!(duplicates_intrinsic(&view, id, 0));
    }

    #[test]
    fn intrinsic_mana_refuses_missing_or_mismatched_projection() {
        for projection in [None, Some(projected(&[ManaColor::Green], 1))] {
            let mut land = card(7, 0, "Tropical Island");
            let id = land.id;
            land.board_mana = projection;
            let view = ViewBuilder::new(2).with_battlefield(0, [land]).build();
            let legal = LegalActions {
                abilities: vec![(id, 0)],
                ..LegalActions::default()
            };

            assert!(sources(&view, &legal).is_empty());
            assert!(offers(&view, &legal, id).is_empty());
        }
    }

    /// A land under a Chromatic Lantern, as the seat is shown it: a Mountain
    /// with an ability that is on no card, and the engine offering it.
    fn lantern_land() -> (PlayerView, LegalActions) {
        let id = ObjectId::new(7, 0);
        let mut land = token(7, 0, "Mountain", 0, 0);
        land.types = baylee_core::types::TypeSet::LAND;
        land.power = None;
        land.toughness = None;
        land.granted_mana = Some(baylee_view::GrantedMana {
            slot: 0,
            colors: vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green,
            ],
            amount: 1,
        });
        let view = ViewBuilder::new(2).with_battlefield(0, [land]).build();
        let legal = LegalActions {
            abilities: vec![(id, GRANTED_ABILITY)],
            mana_abilities: vec![id],
            ..LegalActions::default()
        };
        (view, legal)
    }

    /// A real card off the registry, so the ability walk has something to
    /// read.
    fn card(slot: u32, controller: u8, name: &str) -> baylee_view::PublicObject {
        let index = baylee_cards::decks::by_name(name)
            .unwrap_or_else(|| panic!("{name} is in the registry"));
        let def = baylee_cards::by_index(index).expect("a card at that index");
        let mut obj = baylee_client_core::test_support::printed(slot, controller, name, 0);
        obj.card = Some(baylee_view::CardIdentity {
            index,
            print: baylee_core::ids::PrintRef::new(0),
            face: 0,
        });
        obj.rules = obj.card.map(baylee_view::RulesFace::from);
        obj.subtypes = baylee_core::types::SubtypeSet::from_slice(def.faces[0].subtypes);
        obj.types = def.faces[0].types;
        obj
    }

    /// A land with two basic types feeds both its fires, and each gets
    /// **half** of it.
    ///
    /// Which is the split rule doing the thing it is for: a Taiga taps once
    /// and the mana is red *or* green. Counted whole on both, five Taigas
    /// would say this table holds ten sources of coloured mana, and the two
    /// tallest flames on it would be as tall as ten Forests.
    ///
    /// `basic_land_color` answers `None` here, which is why [`BASIC_MANA`]
    /// exists beside it: a planner has to know which single colour a tap
    /// gives and the hearth has to know which colours are on the table, and
    /// those are different questions about the same land.
    #[test]
    fn a_dual_land_feeds_both_its_fires_and_each_gets_half() {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [card(1, 0, "Taiga")])
            .build();
        let tally = table_mana(&view);
        assert!(
            (tally[ManaColor::Red as usize] - 0.5).abs() < 1e-5,
            "red is {tally:?}"
        );
        assert!(
            (tally[ManaColor::Green as usize] - 0.5).abs() < 1e-5,
            "green is {tally:?}"
        );
        assert!(tally[ManaColor::White as usize].abs() < 1e-5, "{tally:?}");
        // And the land is worth one land, however many fires it feeds.
        assert!(
            (tally.iter().sum::<f32>() - 1.0).abs() < 1e-5,
            "a Taiga came to {tally:?}"
        );
    }

    /// And a permanent that may make any colour is worth one permanent, not
    /// five — which is the whole reason the share is a division.
    #[test]
    fn a_source_of_every_colour_is_split_between_them() {
        let (view, _) = lantern_land();
        let tally = table_mana(&view);
        for (index, share) in tally.iter().enumerate() {
            assert!(
                (share - 0.2).abs() < 1e-5,
                "colour {index} took {share} of a Lantern's land: {tally:?}"
            );
        }
    }

    /// A Forest prints no mana ability — CR 305.6 does — so the two readings
    /// must not both fire. One permanent is one, however it was recognised.
    #[test]
    fn one_permanent_is_counted_once_however_it_was_read() {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [card(1, 0, "Forest"), card(2, 1, "Forest")])
            .build();
        let tally = table_mana(&view);
        assert!(
            (tally[ManaColor::Green as usize] - 2.0).abs() < 1e-5,
            "two Forests, one each side of the table: {tally:?}"
        );
        // And the reading crosses the table: the second Forest belongs to
        // the opponent, and the hearth is the whole table's fire.
        assert!(tally.iter().sum::<f32>() > 1.5, "{tally:?}");
    }

    /// The gap this closes. `GRANTED_ABILITY` is `u32::MAX`, so the registry
    /// lookup that reads every other ability finds nothing there — a land
    /// under a Lantern counted for zero and the player tapped it by hand.
    #[test]
    fn a_granted_mana_ability_is_a_source_the_planner_can_see() {
        let (view, legal) = lantern_land();
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent, one source");
        let source = &sources[0];
        assert_eq!(source.amount, 1);
        assert_eq!(source.colors.len(), 5, "any colour, as the Lantern says");
        assert_eq!(
            source.tap,
            Tap::Ability(GRANTED_ABILITY),
            "tapped through the handle the engine offered it under"
        );
    }

    /// A real Mountain under the Lantern: both producers fire — the CR 305.6
    /// shortcut says red, the grant says any colour — and the permanent still
    /// taps once. Two entries would let the planner pay `{R}{U}` with one
    /// land, which is a plan the engine refuses after it is already tapped.
    #[test]
    fn a_basic_under_a_lantern_is_one_source_and_it_is_the_better_one() {
        let (mut view, legal) = lantern_land();
        view.battlefield[0]
            .subtypes
            .insert(baylee_core::generated::subtypes::land::MOUNTAIN);

        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "a land taps once, however many ways");
        assert_eq!(
            sources[0].colors.len(),
            5,
            "the grant wins: the Lantern makes this land strictly better"
        );
    }

    /// The same land with nothing granting it anything. Worth its own test
    /// because the failure it guards is the loud one: a source invented out
    /// of an empty field is a plan the engine refuses halfway through, with
    /// the lands already tapped.
    #[test]
    fn a_land_with_no_grant_offers_nothing() {
        let (mut view, legal) = lantern_land();
        view.battlefield[0].granted_mana = None;
        assert!(sources(&view, &legal).is_empty());
    }

    /// Mox Opal, whose only mana ability is behind metalcraft.
    ///
    /// `registry_printed` looks the index up by name, which is what
    /// makes the ability reading reach the real card.
    fn mox_opal() -> (PlayerView, LegalActions) {
        let id = ObjectId::new(3, 0);
        let mut mox = crate::registry_printed(3, 0, "Mox Opal");
        mox.types = baylee_core::types::TypeSet::ARTIFACT;
        mox.power = None;
        mox.toughness = None;
        let view = ViewBuilder::new(2).with_battlefield(0, [mox]).build();
        let legal = LegalActions {
            abilities: vec![(id, 0)],
            ..LegalActions::default()
        };
        (view, legal)
    }

    /// A Command Tower on the table and the engine offering its one printed
    /// ability, with `commanders` for the viewing seat left to the caller.
    fn command_tower() -> (PlayerView, LegalActions) {
        let id = ObjectId::new(5, 0);
        let mut tower = crate::registry_printed(5, 0, "Command Tower");
        tower.types = baylee_core::types::TypeSet::LAND;
        tower.power = None;
        tower.toughness = None;
        let view = ViewBuilder::new(2).with_battlefield(0, [tower]).build();
        let legal = LegalActions {
            abilities: vec![(id, 0)],
            ..LegalActions::default()
        };
        (view, legal)
    }

    /// What the host projected onto a permanent for ability `index`.
    ///
    /// The colours are the caller's, because that is the point of every test
    /// below: this side of the wire no longer derives them from anything, so
    /// a test that computed them here would be asserting about its own
    /// arithmetic. Whether the projection is *right* is
    /// `baylee-gamehost`'s question, and is asked there against a real board.
    fn projected(colors: &[baylee_core::mana::ManaColor], index: u32) -> baylee_view::BoardMana {
        baylee_view::BoardMana {
            index,
            colors: colors.to_vec(),
            restricted_to: None,
        }
    }

    #[test]
    fn a_noted_activation_mana_mixture_is_one_fixed_bundle() {
        let (mut view, mut legal) = offering("Ice Cauldron", &[1]);
        let exiled = ObjectId::new(41, 0);
        view.battlefield[0].board_mana = Some(baylee_view::BoardMana {
            index: 1,
            colors: vec![ManaColor::Red, ManaColor::Red, ManaColor::Colorless],
            restricted_to: Some(exiled),
        });
        legal.payable = vec![exiled];
        view.exile[0] = vec![crate::registry_printed(41, 0, "Gray Ogre")];

        // What it makes is this reader's; what it may pay for (the exiled
        // card alone) is the engine's `restricted_taps`.
        let sources = restricted_sources(&view, &legal);
        let source = sources
            .iter()
            .find(|source| source.id == ObjectId::new(1, 0))
            .expect("the Cauldron's restricted tap is read");
        assert_eq!(source.amount, 3);
        assert!(
            source.bundle,
            "two red and one colorless, not a colour choice"
        );
        assert_eq!(
            source.colors,
            vec![ManaColor::Red, ManaColor::Red, ManaColor::Colorless]
        );
    }

    /// Kinnan, Bonder Prodigy adds a mana to every nonland tap, the
    /// restricted ones too: Delighted Halfling's legendary mana is two of a
    /// colour under Kinnan, as its `{C}` is two `{C}`. Read as one beside
    /// the `{C}{C}`, `spend::beside` kept the `{C}{C}` for the Halfling and
    /// Koma, Cosmos Serpent went dark with its green in reach (report
    /// 01a23c32).
    #[test]
    fn kinnans_mana_rides_on_the_halflings_legendary_tap_too() {
        let halfling = card(1, 0, "Delighted Halfling");
        let kinnan = card(2, 0, "Kinnan, Bonder Prodigy");
        let id = halfling.id;
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [halfling, kinnan])
            .build();
        let legal = LegalActions {
            abilities: vec![(id, 0), (id, 1)],
            ..LegalActions::default()
        };
        let plain = sources(&view, &legal);
        assert_eq!(
            plain.iter().find(|s| s.id == id).map(|s| s.amount),
            Some(2),
            "the {{C}} and Kinnan's"
        );
        let restricted = restricted_sources(&view, &legal);
        assert_eq!(
            restricted.iter().find(|s| s.id == id).map(|s| s.amount),
            Some(2),
            "the legendary mana and Kinnan's: {restricted:?}"
        );

        // The join: with the engine naming the Halfling's legendary mana for
        // Koma, the pool's {U}{U}{C}{C}{C}{C} and the Halfling's two greens
        // pay {3}{G}{G}{U}{U}, the Halfling tapped for green.
        let koma = ObjectId::new(10, 0);
        let legal = LegalActions {
            restricted_taps: vec![RestrictedTaps {
                taps: vec![(id, 1)],
                spends: vec![Spend::Cast(koma, CastModeKind::Normal)],
            }],
            ..legal
        };
        let pool = baylee_view::ManaPoolView {
            blue: 2,
            colorless: 4,
            ..baylee_view::ManaPoolView::default()
        };
        let plan = plan_for_spell(
            &mana_cost("{3}{G}{G}{U}{U}"),
            &pool,
            &view,
            &legal,
            koma,
            CastModeKind::Normal,
        )
        .expect("the pool and the Halfling pay Koma");
        assert_eq!(
            plan.steps
                .iter()
                .map(|step| (step.source, step.tap, step.color))
                .collect::<Vec<_>>(),
            vec![(id, Tap::Ability(1), Some(ManaColor::Green))]
        );
    }

    /// The owner's own game: General Tazri's `{W}{U}{B}{R}{G}` ability puts
    /// all five colours in her identity (CR 903.4), so the Tower is the
    /// five-colour deck's only green source — and the planner could not see
    /// it at all, because the reading stopped at "the board knows". The
    /// Harabaz Druid in hand cost `{1}{G}` and the Tower had to be tapped by
    /// hand.
    #[test]
    fn a_command_tower_makes_what_the_host_projected_onto_it() {
        use baylee_core::mana::ManaColor::{Black, Blue, Green, Red, White};
        let (mut view, legal) = command_tower();
        view.battlefield[0].board_mana = Some(projected(&[White, Blue, Black, Red, Green], 0));

        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent, one source");
        assert_eq!(sources[0].amount, 1);
        assert_eq!(
            sources[0].colors.len(),
            5,
            "Tazri's activated ability costs one of each"
        );
        assert!(
            sources[0].colors.contains(&Green),
            "the green the Druid needed"
        );
    }

    /// A narrower identity, so the same land makes fewer colours. Worth its
    /// own test because a five-colour answer that happened to be a constant
    /// would pass the one above and would tap the Tower for green in a deck
    /// that has none — which is the plan the engine refuses at the colour
    /// prompt, with the land already tapped.
    ///
    /// Aminatou, the Fateshifter is `{W}{U}{B}` and is the other seat's
    /// commander in the game this was reported from.
    #[test]
    fn the_land_says_what_it_was_told_and_not_the_rainbow() {
        use baylee_core::mana::ManaColor::{Black, Blue, White};
        let (mut view, legal) = command_tower();
        view.battlefield[0].board_mana = Some(projected(&[White, Blue, Black], 0));
        let colors = &sources(&view, &legal)[0].colors;
        assert_eq!(colors, &vec![White, Blue, Black]);
    }

    /// The offline house duel, which is not a commander game at all: the
    /// ability still resolves and colourless is what is left (the engine's
    /// own fallback, which the host projects like any other answer). A
    /// refusal here would be the common case failing.
    #[test]
    fn a_tower_projected_colorless_taps_for_colorless() {
        let (mut view, legal) = command_tower();
        view.battlefield[0].board_mana =
            Some(projected(&[baylee_core::mana::ManaColor::Colorless], 0));
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1);
        assert_eq!(
            sources[0].colors,
            vec![baylee_core::mana::ManaColor::Colorless]
        );
    }

    /// And the opposite answer to the one above, which is the whole reason
    /// they are two tests: no projection at all is a *refusal*. The host
    /// leaves the field empty only when there is nothing to plan with — a
    /// Reflecting Pool beside no lands — and a client that read that as `{C}`
    /// would stall the run at the colour prompt with the land already tapped.
    #[test]
    fn a_land_the_host_projected_nothing_for_is_not_a_source() {
        let (view, legal) = command_tower();
        assert!(view.battlefield[0].board_mana.is_none());
        assert!(sources(&view, &legal).is_empty());
    }

    /// The projection names *which* ability it resolved, and that index is
    /// read rather than trusted. A permanent with a second mana ability
    /// beside the board-dependent one would otherwise wear the first one's
    /// colours on the second one's row — one field on the object, two rows
    /// that could claim it.
    #[test]
    fn a_projection_for_another_ability_is_not_this_ones_colours() {
        let (mut view, legal) = command_tower();
        view.battlefield[0].board_mana = Some(projected(&[baylee_core::mana::ManaColor::Green], 1));
        assert!(
            sources(&view, &legal).is_empty(),
            "the engine offered ability 0 and the host answered about ability 1"
        );
    }

    /// A mana ability with a condition on it is still a mana ability
    /// (CR 605.1), and the engine has already decided the condition holds —
    /// it would not be in `LegalActions` otherwise. Reading only
    /// `AbilityDef::Activated` here counted a Mox Opal for zero, and it is
    /// the whole of what that card does.
    #[test]
    fn a_conditional_mana_ability_is_a_source_the_planner_can_see() {
        let (view, legal) = mox_opal();
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent, one source");
        assert_eq!(sources[0].amount, 1);
        assert_eq!(
            sources[0].colors.len(),
            5,
            "one mana of any colour, as the Mox says"
        );
        assert_eq!(
            sources[0].tap,
            Tap::Ability(0),
            "tapped through the handle the engine offered it under"
        );
    }

    /// A land offering both of its printed mana abilities, which is the
    /// shape #165 is about.
    fn both_modes(name: &str) -> (PlayerView, LegalActions) {
        offering(name, &[0, 1])
    }

    fn mana_cost(src: &str) -> baylee_core::mana::ManaCost {
        baylee_core::mana::ManaCost::try_parse(src).expect("a valid cost")
    }

    /// #165. Havenwood Battleground prints `{T}: Add {G}` beside `{T},
    /// Sacrifice this land: Add {G}{G}`, and the second makes more mana — so
    /// the comparator that ranked on amount alone kept the sacrifice and
    /// threw the free tap away. A player who asked the client for one green
    /// was handed a plan that gave up the land.
    #[test]
    fn havenwood_is_tapped_for_its_printed_green_and_not_sacrificed() {
        let (view, legal) = both_modes("Havenwood Battleground");
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent is one source");
        assert_eq!(
            sources[0].tap,
            Tap::Ability(0),
            "kept the sacrifice over the free tap"
        );
        assert_eq!(sources[0].amount, 1, "one green, which is what was asked");

        // And the half a player would actually see.
        let plan = baylee_client_core::manaplan::plan(
            &mana_cost("{G}"),
            &baylee_view::ManaPoolView::default(),
            &sources,
        )
        .expect("a land that taps for green pays {G}");
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(
            plan.steps[0].tap,
            Tap::Ability(0),
            "the plan sacrifices the land for one green"
        );
    }

    /// The same defect wearing its other face, and the commoner one: 18 of
    /// the 25 lose a **colour** rather than an amount. Vivid Crag prints
    /// `{T}: Add {R}` beside `{T}, Remove a charge counter: Add one mana of
    /// any color`, equal amounts, and the second offers five colours — so it
    /// won on breadth and the land burned a counter to make the red it
    /// prints.
    #[test]
    fn a_vivid_land_is_planned_as_the_colour_it_prints_and_keeps_its_counter() {
        let (view, legal) = both_modes("Vivid Crag");
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent is one source");
        assert_eq!(
            sources[0].tap,
            Tap::Ability(0),
            "spent a charge counter for the colour already printed on the land"
        );
        assert_eq!(
            sources[0].colors,
            vec![ManaColor::Red],
            "the printed red and nothing else"
        );
    }

    /// **A pinned limitation, not an assertion of correctness.**
    ///
    /// `{G}{G}` off a lone Havenwood Battleground is payable at the table —
    /// the card prints exactly that — and this client will not offer it,
    /// because one entry per permanent means the comparator chose the free
    /// mode and the planner never learns the other exists. That is the price
    /// of #165 and it is the right way round: a shy planner costs a player
    /// some clicks, an over-eager one strands a half-tapped board mid-cast
    /// with no way back.
    ///
    /// **It is a schedule.** It goes red the day `manaplan::Source` carries
    /// modes and `assign` picks one per permanent, and that redness is the
    /// success. A limitation test deleted when the limitation lifts was never
    /// a test.
    ///
    /// **Half of it lifted on 08.10.2026.** A priced mode that makes one
    /// mana of a colour the free one cannot is kept as the permanent's
    /// `Dear` mode, and the planner reaches for it when nothing else pays:
    /// Adarkar Wastes is planned for white, Vivid Crag for blue
    /// (`a_painland_is_tapped_for_its_colour_only_when_the_colour_needs_it`).
    /// What is still out of reach is a priced mode that makes **more** mana
    /// than the free one, which is Havenwood's, and that is what this pins.
    #[test]
    fn the_expensive_mode_is_out_of_reach_and_that_is_the_bargain() {
        let (view, legal) = both_modes("Havenwood Battleground");
        let sources = sources(&view, &legal);
        assert!(
            baylee_client_core::manaplan::plan(
                &mana_cost("{G}{G}"),
                &baylee_view::ManaPoolView::default(),
                &sources,
            )
            .is_none(),
            "the second mode became reachable — see the doc on this test"
        );
        // The counter-proof that the assertion above is about the *mode* and
        // not about the land being unreadable: one green is planned, so the
        // source is there and it is the cheap one.
        assert!(
            baylee_client_core::manaplan::plan(
                &mana_cost("{G}"),
                &baylee_view::ManaPoolView::default(),
                &sources,
            )
            .is_some(),
            "the land pays no mana at all, so the test above proves nothing"
        );
    }

    /// The owner's report (08.10.2026): Adarkar Wastes' coloured tap was out
    /// of reach, so a `{W}{U}` spell beside a Plains could not be cast at all.
    /// Its free `{C}` still pays a generic pip, and its coloured mode is taken
    /// only for the colour nothing clean makes.
    #[test]
    fn a_painland_is_tapped_for_its_colour_only_when_the_colour_needs_it() {
        let (view, legal) = both_modes("Adarkar Wastes");
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent is one source");
        assert_eq!(sources[0].tap, Tap::Ability(0), "the free {{C}} first");
        assert!(!sources[0].priced, "and the free mode costs nothing");
        let plan = |cost: &str| {
            baylee_client_core::manaplan::plan(
                &mana_cost(cost),
                &baylee_view::ManaPoolView::default(),
                &sources,
            )
            .map(|p| p.steps)
        };
        let id = sources[0].id;
        assert_eq!(
            plan("{1}"),
            Some(vec![baylee_client_core::manaplan::Step {
                source: id,
                tap: Tap::Ability(0),
                color: None,
                second: None,
            }]),
            "a generic pip is paid the painless way"
        );
        assert_eq!(
            plan("{U}"),
            Some(vec![baylee_client_core::manaplan::Step {
                source: id,
                tap: Tap::Ability(1),
                color: Some(baylee_core::mana::ManaColor::Blue),
                second: None,
            }]),
            "blue only the coloured tap makes, for its damage"
        );
    }

    /// City of Brass prints its damage as a trigger, not beside its mana:
    /// "Whenever this land becomes tapped, it deals 1 damage to you". The tap
    /// is priced all the same, so a clean land pays ahead of it.
    #[test]
    fn city_of_brass_is_priced_by_its_own_tap_trigger() {
        let (view, legal) = offering("City of Brass", &[1]);
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1);
        assert!(sources[0].priced, "its tap sets off its own damage");
    }

    /// A land offering the mana abilities named by index, as the engine
    /// would.
    fn offering(name: &str, indices: &[u32]) -> (PlayerView, LegalActions) {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [card(1, 0, name)])
            .build();
        let legal = LegalActions {
            abilities: indices
                .iter()
                .map(|&index| (ObjectId::new(1, 0), index))
                .collect(),
            ..LegalActions::default()
        };
        (view, legal)
    }

    /// Gemstone Caverns' tap is one "if", so what it makes is the host's to
    /// say. Read, it is a free tap: the `if` is no rider. Without the host's
    /// word there is nothing to count, and a press still asks the engine.
    #[test]
    fn a_tap_written_as_one_if_makes_what_the_host_says() {
        let (mut view, legal) = offering("Gemstone Caverns", &[0]);
        assert!(sources(&view, &legal).is_empty(), "no word from the host");

        view.battlefield[0].board_mana = Some(projected(&[ManaColor::White, ManaColor::Red], 0));
        let read = sources(&view, &legal);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].colors, [ManaColor::White, ManaColor::Red]);
        assert_eq!(read[0].amount, 1);
        assert!(!read[0].priced, "an `if` costs nothing");

        let bubble = offers(&view, &legal, ObjectId::new(1, 0));
        assert_eq!(bubble.len(), 1);
        assert_eq!(bubble[0].colors, [ManaColor::White, ManaColor::Red]);
        assert_eq!(bubble[0].amount, Some(1), "one mana, whichever side runs");
    }

    /// Bloom Tender makes one of each colour the host names: a bundle, so a
    /// plan counts them all and the engine asks nothing.
    #[test]
    fn a_tap_for_each_colour_is_a_bundle_of_what_the_host_says() {
        let (mut view, legal) = offering("Bloom Tender", &[0]);
        assert!(sources(&view, &legal).is_empty(), "no word from the host");

        view.battlefield[0].board_mana = Some(projected(&[ManaColor::White, ManaColor::Green], 0));
        let read = sources(&view, &legal);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].colors, [ManaColor::White, ManaColor::Green]);
        assert_eq!(read[0].amount, 2);
        assert!(read[0].bundle);
        assert!(!read[0].priced);
    }

    /// Metalworker adds {C}{C} for each artifact card its player reveals, so
    /// how much is known only once that is answered: its row says X, and no
    /// plan counts on it, whatever lies in the hand.
    #[test]
    fn mana_a_reveal_counts_is_offered_and_never_planned() {
        use baylee_client_core::{Interaction, Lang};
        use baylee_engine::choice::Pending;

        let (view, legal) = offering("Metalworker", &[0]);
        assert!(sources(&view, &legal).is_empty(), "no number to plan with");

        let priority = Pending::Priority {
            player: view.seat,
            legal: Box::new(legal),
        };
        let asked = Interaction::new(priority, view.seat);
        let rows = crate::abilities::options(Lang::En, &view, &asked, ObjectId::new(1, 0));
        assert_eq!(rows.len(), 1);
        assert!(rows[0].mana);
        assert_eq!(rows[0].label, "Tap for X mana ({C})");
    }

    /// #149, and the whole of what it buys. Ancient Tomb prints one mana
    /// ability — `{T}: Add {C}{C}. This land deals 2 damage to you.` — and
    /// the strict reader refused it for the damage, so the land was not a
    /// source at all. It counted for nothing in every plan and a player
    /// tapped it by hand each time.
    #[test]
    fn a_land_whose_only_mana_ability_has_a_rider_is_a_source_at_all() {
        let (view, legal) = offering("Ancient Tomb", &[0]);
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "Ancient Tomb is still invisible");
        assert_eq!(sources[0].amount, 2, "two colourless, as printed");
        assert_eq!(sources[0].colors, vec![ManaColor::Colorless]);

        let plan = baylee_client_core::manaplan::plan(
            &mana_cost("{2}"),
            &baylee_view::ManaPoolView::default(),
            &sources,
        )
        .expect("one tap of Ancient Tomb pays {2}");
        assert_eq!(plan.steps.len(), 1, "one tap");
    }

    /// The guard, and the reason the two halves of #149 are one commit.
    ///
    /// Adarkar Wastes prints `{T}: Add {C}` beside `{T}: Add {W} or {U}.
    /// This land deals 1 damage to you.` — and **both cost only `{T}`**, so
    /// the cost half of `priced` cannot tell them apart. Teach the reader to
    /// accept riders without teaching `priced` that an effect beside the
    /// mana is a price too, and the two-colour tap wins the dedup on
    /// breadth: the client would pay a life to make colourless for a generic
    /// cost.
    ///
    /// Green before #149 for a different reason — the reader refused the
    /// coloured tap outright — so this discriminates only against the half
    /// of the change it is here to guard. Strip `does_more_than_add` from
    /// `priced` and it goes red.
    #[test]
    fn a_painland_pays_a_generic_cost_without_dealing_itself_damage() {
        let (view, legal) = offering("Adarkar Wastes", &[0, 1]);
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "one permanent is one source");
        assert_eq!(
            sources[0].tap,
            Tap::Ability(0),
            "took the damaging tap over the free one"
        );
        assert_eq!(
            sources[0].colors,
            vec![ManaColor::Colorless],
            "the clean colourless tap, which is what a generic cost asks for"
        );
    }

    /// A Karoo's second `AddMana` is its mana, not a rider. `priced` counted
    /// effects, so Azorius Chancery read as priced — which nothing noticed
    /// while price only chose between one permanent's modes, a Karoo having
    /// one, and which would have ranked a free land behind every other free
    /// land the day the matcher began reading the same flag. Ancient Tomb is
    /// the counter-proof that a real rider still prices.
    #[test]
    fn a_karoo_taps_for_free_and_a_rider_still_costs() {
        let (view, legal) = offering("Azorius Chancery", &[0]);
        let karoo = &sources(&view, &legal)[0];
        assert!(karoo.bundle, "not read as a bundle, so this proves nothing");
        assert!(!karoo.priced, "a Karoo's second mana was read as a rider");

        let (view, legal) = offering("Ancient Tomb", &[0]);
        assert!(sources(&view, &legal)[0].priced, "two damage is a price");
    }

    /// **The reader family's relation, made a build failure.**
    ///
    /// `mana_shape` is documented as `mana_with_riders` with one clause put
    /// back, and a sentence is not a check. Over every ability in the pool:
    /// what the strict reader accepts, the loose one accepts *identically*;
    /// and what the loose one accepts with something beside the mana, the
    /// strict one refuses. Either half failing means the two have drifted
    /// into different answers about one ability, which is the fault the
    /// module header says this family exists to prevent.
    ///
    /// The population is bounded at both ends for the reason `cross-read`'s
    /// is: a reader that goes blind reports agreement over nothing.
    #[test]
    fn the_strict_reader_is_the_loose_one_with_its_clause_put_back() {
        let (mut agreed, mut riders) = (0usize, 0usize);
        for def in baylee_cards::all() {
            for face in 0..def.faces.len() {
                for ability in def.abilities_for_face(face) {
                    let (AbilityDef::Activated {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }
                    | AbilityDef::ActivatedConditional {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }) = ability
                    else {
                        continue;
                    };
                    let strict = baylee_cards_dsl::mana_shape(cost, effects);
                    let loose = baylee_cards_dsl::mana_with_riders(cost, effects);
                    if let Some(strict) = strict {
                        assert_eq!(
                            Some(strict),
                            loose,
                            "the loose reader lost an ability the strict one reads"
                        );
                        agreed += 1;
                    } else if loose.is_some() {
                        assert!(
                            effects.len() > 1,
                            "the strict reader refused for something other than a rider"
                        );
                        riders += 1;
                    }
                }
            }
        }
        assert!(
            agreed > 800,
            "only {agreed} abilities read alike — the walk went blind"
        );
        assert!(
            riders > 30,
            "only {riders} ridered abilities found — the walk went blind"
        );
    }

    /// Every tap in the pool that says "add" more than once.
    ///
    /// **24** when this was written, and the bound is a window rather than a
    /// floor because both directions are defects and they are different ones.
    /// Fewer means the reader stopped seeing a family it used to read. More
    /// means it began admitting something still undecided — a choice, a
    /// computed amount — and that is the direction that taps a board which
    /// then cannot pay.
    ///
    /// The population is two cycles and three strays: the Karoo/bounce lands,
    /// the Mirage lands that sacrifice themselves (which is why a bundle may
    /// carry a non-mana cost part), plus Composite Golem, Morgue Toad and
    /// Nantuko Elder. **None of the 24 carries a rider**, which is the measured
    /// answer to a question `mana_bundle` had to settle anyway: it allows one,
    /// on the family rule that it may relax exactly the clause between it and
    /// `mana_with_riders`, and this pool cannot currently tell the difference.
    #[test]
    fn a_tap_that_says_add_twice_is_read_as_the_pair_it_makes() {
        let mut bundles = 0usize;
        let mut ridered = 0usize;
        let mut chancery = None;
        for def in baylee_cards::all() {
            for face in 0..def.faces.len() {
                for ability in def.abilities_for_face(face) {
                    let (AbilityDef::Activated {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }
                    | AbilityDef::ActivatedConditional {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }) = ability
                    else {
                        continue;
                    };
                    let Some(colors) = baylee_cards_dsl::mana_bundle(cost, effects) else {
                        continue;
                    };
                    bundles += 1;
                    assert!(colors.len() > 1, "a bundle of one is not a bundle");
                    if effects.len() > colors.len() {
                        ridered += 1;
                    }
                    if def.faces[face].name == "Azorius Chancery" {
                        chancery = Some(colors);
                    }
                }
            }
        }
        assert!(
            (20..=35).contains(&bundles),
            "{bundles} bundles read — the window was 20..=35 and 31 was measured"
        );
        assert_eq!(
            ridered, 0,
            "{ridered} bundles carry a rider — the doc comment above says none do"
        );
        assert_eq!(
            chancery.as_deref(),
            Some(&[ManaColor::White, ManaColor::Blue][..]),
            "the colours arrive in the order the card prints them"
        );
    }

    /// What #149 is worth, counted rather than claimed: the cards that had
    /// **no** readable mana ability at all and now have one.
    ///
    /// A card with a clean tap beside a ridered one gains nothing here — the
    /// dedup keeps one entry per permanent and `priced` gives it to the
    /// clean one — so Adarkar Wastes is a colourless source before and
    /// after. The yield is entirely the lands whose *only* mana ability has
    /// something beside the mana.
    #[test]
    fn the_cards_this_makes_visible_are_the_ones_with_no_clean_tap() {
        let mut gained: Vec<&str> = Vec::new();
        for def in baylee_cards::all() {
            for face in 0..def.faces.len() {
                let (mut strict, mut loose) = (false, false);
                for ability in def.abilities_for_face(face) {
                    let (AbilityDef::Activated {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }
                    | AbilityDef::ActivatedConditional {
                        cost,
                        effects,
                        mana_ability: true,
                        ..
                    }) = ability
                    else {
                        continue;
                    };
                    strict |= baylee_cards_dsl::mana_shape(cost, effects).is_some();
                    loose |= baylee_cards_dsl::mana_with_riders(cost, effects).is_some();
                }
                if loose && !strict {
                    gained.push(def.faces[face].name);
                }
            }
        }
        gained.sort_unstable();
        assert!(
            gained.contains(&"Ancient Tomb"),
            "the card the change was written for is not among {gained:?}"
        );
        // A pin on a known population: a card added with a rider and no clean
        // tap moves it, and wants reading before the number follows.
        //
        // Read on 23.09.2026 at 21, up from the 8..=16 it was written for,
        // and every one of the 21 is the same shape: a threshold land's
        // "deals 1 damage to you", a depletion land's counter, Ancient
        // Tomb's two damage, Gemstone Mine's mining counter and Trenzalore
        // Clocktower's time counter — a single mana ability with a rider
        // beside it. The card batches of 21–22.09 added them, and no gate
        // that built this crate ran in between.
        //
        // Read on 14.10.2026 at 30 with the full corpus: the new ones are
        // the same shape (more threshold and depletion lands, Elves of Deep
        // Shadow's damage, Pristine Talisman's life, the Urza lands' amount,
        // Rainbow Vale's control change).
        //
        // Read on 22.11.2026 at 37 after Pass E14 added Vulshok Factory (tap
        // mana ability with a counter rider and no clean tap), and at 41 after
        // the batch drain added Sacellum Godspeaker, Solar Array, and Temple of
        // Cyclical Time.
        //
        // Read on 22.12.2026 at 47, and a pin from here on: Black Tom Cassidy's
        // life and Twitching Doll's nest counter came with that day's cards,
        // each printed beside the mana. The other 45 were in the pool before.
        //
        // Read on 23.12.2026 at 48: Cryptolith Fragment, whose mana costs each
        // player 1 life. At 49 the same day: Metalworker, whose mana follows a
        // reveal and is counted by it
        // (`mana_a_reveal_counts_is_offered_and_never_planned`).
        //
        // Read on 02.01.2027 at 50: Strixhaven Stadium, whose mana puts a
        // point counter on it. At 51 the same day: Yuna, Grand Summoner,
        // whose mana helps the next creature spell.
        assert_eq!(
            gained.len(),
            51,
            "{} cards gained a source: {gained:?}",
            gained.len()
        );
    }

    /// A Treasure on the battlefield, as the host sends one: no card, so no
    /// `rules`, and the registry's token id beside the name.
    fn treasure(slot: u32) -> baylee_view::PublicObject {
        let mut obj = token(slot, 0, "Treasure", 0, 0);
        obj.types = baylee_core::types::TypeSet::ARTIFACT;
        obj.power = None;
        obj.toughness = None;
        obj.token = Some(baylee_cards::tokens::token_id(
            &baylee_cards::tokens::TREASURE,
        ));
        obj
    }

    /// Treasures on the battlefield and their one ability each, offered.
    fn treasures(slots: &[u32]) -> (PlayerView, LegalActions) {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, slots.iter().map(|&slot| treasure(slot)))
            .build();
        let legal = LegalActions {
            abilities: slots
                .iter()
                .map(|&slot| (ObjectId::new(slot, 0), 0))
                .collect(),
            ..LegalActions::default()
        };
        (view, legal)
    }

    /// #210, measured in play: with every land tapped and seventeen
    /// Treasures untapped, a four-mana spell was neither castable nor
    /// reachable, because a token has no `rules` and the ability lookup read
    /// nothing else. The Treasure was no source at all.
    #[test]
    fn a_treasure_is_a_source_the_planner_can_see() {
        let (view, legal) = treasures(&[1]);
        let sources = sources(&view, &legal);
        assert_eq!(sources.len(), 1, "the Treasure is still invisible");
        assert_eq!(sources[0].tap, Tap::Ability(0));
        assert_eq!(sources[0].amount, 1, "one mana, as printed");
        assert_eq!(
            sources[0].colors,
            vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green
            ],
            "one mana of any colour"
        );
        assert!(
            sources[0].priced,
            "sacrificing it is a price beyond the tap"
        );
    }

    /// And the half a player sees: four Treasures pay `{4}`, each asked for
    /// a colour, since the engine asks which one a Treasure makes.
    #[test]
    fn four_treasures_pay_four() {
        let (view, legal) = treasures(&[1, 2, 3, 4]);
        let plan = baylee_client_core::manaplan::plan(
            &mana_cost("{4}"),
            &baylee_view::ManaPoolView::default(),
            &sources(&view, &legal),
        )
        .expect("four Treasures pay {4}");
        assert_eq!(plan.steps.len(), 4, "one sacrifice per mana");
        assert!(
            plan.steps.iter().all(|step| step.color.is_some()),
            "a Treasure asks for its colour: {:?}",
            plan.steps
        );
    }

    /// A Treasure is spent only when a land cannot pay instead: it makes any
    /// colour, so the planner reaches for it after every source that makes
    /// fewer, and a Mountain pays a generic pip while the Treasure stays.
    #[test]
    fn a_mountain_pays_before_a_treasure_is_sacrificed() {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [card(1, 0, "Mountain"), treasure(2)])
            .build();
        let legal = LegalActions {
            mana_abilities: vec![ObjectId::new(1, 0)],
            abilities: vec![(ObjectId::new(2, 0), 0)],
            ..LegalActions::default()
        };
        let plan = baylee_client_core::manaplan::plan(
            &mana_cost("{1}"),
            &baylee_view::ManaPoolView::default(),
            &sources(&view, &legal),
        )
        .expect("a Mountain pays {1}");
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(
            plan.steps[0].source,
            ObjectId::new(1, 0),
            "sacrificed the Treasure with a Mountain untapped"
        );
    }

    /// The hearth counts a Treasure as the planner does: one permanent that
    /// may make any colour, a fifth to every fire.
    #[test]
    fn a_treasure_feeds_every_fire_a_fifth() {
        let view = ViewBuilder::new(2)
            .with_battlefield(0, [treasure(1)])
            .build();
        let tally = table_mana(&view);
        for color in [
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red,
            ManaColor::Green,
        ] {
            assert!(
                (tally[color as usize] - 0.2).abs() < 1e-5,
                "{color:?} is {tally:?}"
            );
        }
    }

    fn hand_card(
        slot: u32,
        name: &str,
        mana_value: u32,
        colors: &[baylee_core::color::Color],
    ) -> baylee_view::HandObject {
        let index = baylee_cards::decks::by_name(name).expect("a card in the registry");
        baylee_view::HandObject {
            id: ObjectId::new(slot, 0),
            card: baylee_view::CardIdentity {
                index,
                print: baylee_core::ids::PrintRef::new(slot as u16),
                face: 0,
            },
            name: name.to_string(),
            mana_value,
            colors: baylee_core::color::ColorSet::from_slice(colors),
            types: baylee_core::types::TypeSet::CREATURE,
            commander: false,
        }
    }

    /// Jasmine Dragon Tea Shop and a Mountain, with an Ally and a non-Ally in
    /// hand. The restricted ability is offered at index 1; the Mountain's
    /// intrinsic tap is the only other coloured source.
    fn jasmine_mana_board() -> (PlayerView, LegalActions) {
        let mut view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                [
                    card(1, 0, "Jasmine Dragon Tea Shop"),
                    card(2, 0, "Mountain"),
                    card(20, 0, "Ondu Cleric"),
                ],
            )
            .build();
        view.hand = vec![
            hand_card(10, "Ondu Cleric", 2, &[baylee_core::color::Color::White]),
            hand_card(11, "Savannah Lions", 1, &[baylee_core::color::Color::White]),
        ];
        // The engine names the Tea Shop's Ally mana for the Ally and for
        // nothing else (`LegalActions::restricted_taps`).
        let legal = LegalActions {
            mana_abilities: vec![ObjectId::new(2, 0)],
            abilities: vec![(ObjectId::new(1, 0), 0), (ObjectId::new(1, 0), 1)],
            restricted_taps: vec![RestrictedTaps {
                taps: vec![(ObjectId::new(1, 0), 1)],
                spends: vec![Spend::Cast(ObjectId::new(10, 0), CastModeKind::Normal)],
            }],
            ..LegalActions::default()
        };
        (view, legal)
    }

    #[test]
    fn restricted_ally_mana_pays_an_ally_spell_last_and_nothing_else() {
        let (view, legal) = jasmine_mana_board();
        let pool = baylee_view::ManaPoolView::default();
        assert_eq!(sources(&view, &legal).len(), 2, "only the free taps");

        let ally = ObjectId::new(10, 0);
        let plan = plan_for_spell(
            &mana_cost("{1}{W}"),
            &pool,
            &view,
            &legal,
            ally,
            CastModeKind::Normal,
        )
        .expect("the Mountain pays generic and the Tea Shop pays white");
        assert_eq!(plan.steps.len(), 2, "{plan:?}");
        let last = plan.steps.last().expect("the restricted tap is last");
        assert_eq!(last.source, ObjectId::new(1, 0));
        assert_eq!(last.tap, Tap::Ability(1));
        assert_eq!(last.color, Some(ManaColor::White));

        let lions = ObjectId::new(11, 0);
        assert!(
            plan_for_spell(
                &mana_cost("{W}"),
                &pool,
                &view,
                &legal,
                lions,
                CastModeKind::Normal,
            )
            .is_none(),
            "a non-Ally creature cannot spend the Ally-only mana"
        );
        assert!(
            plan_with_life_for_spell(
                &mana_cost("{1}{W}"),
                &pool,
                &view,
                &legal,
                ally,
                CastModeKind::Normal,
                20,
            )
            .is_some(),
            "the cast-mode planner uses the same restricted fallback"
        );
    }

    /// The Tea Shop's choice mana is written spell-only (`restricted`, so
    /// `ManaUse::Spells`): its card says the "or activate an ability of an Ally
    /// source" half is not built, and the engine spends it on no ability
    /// (`mana_provenance::admits`, CR 106.6). This test used to expect a plan
    /// for Ondu Cleric's ability off it, one the payment then refused; the
    /// planner follows the engine (NEW-05). When the card gains the ability
    /// half (`ManaUse::SpellsOrAbilities`), this is where the plan returns.
    #[test]
    fn restricted_ally_mana_pays_no_ability_while_its_card_says_spells_only() {
        let (view, legal) = jasmine_mana_board();
        let pool = baylee_view::ManaPoolView::default();
        assert!(
            plan_for_activation(
                &mana_cost("{W}"),
                &pool,
                &view,
                &legal,
                ObjectId::new(20, 0),
                0,
            )
            .is_none(),
            "spell-only Ally mana does not pay an Ally source's ability"
        );
        assert!(
            plan_for_activation(
                &mana_cost("{W}"),
                &pool,
                &view,
                &legal,
                ObjectId::new(2, 0),
                0
            )
            .is_none(),
            "a Mountain is not an Ally source"
        );
    }

    #[test]
    fn a_restricted_source_is_enough_when_no_other_source_can_pay() {
        let mut view = ViewBuilder::new(2)
            .with_battlefield(0, [card(1, 0, "Jasmine Dragon Tea Shop")])
            .build();
        view.hand = vec![hand_card(
            10,
            "Ondu Cleric",
            2,
            &[baylee_core::color::Color::White],
        )];
        let legal = LegalActions {
            abilities: vec![(ObjectId::new(1, 0), 0), (ObjectId::new(1, 0), 1)],
            restricted_taps: vec![RestrictedTaps {
                taps: vec![(ObjectId::new(1, 0), 1)],
                spends: vec![Spend::Cast(ObjectId::new(10, 0), CastModeKind::Normal)],
            }],
            ..LegalActions::default()
        };
        let plan = plan_for_spell(
            &mana_cost("{W}"),
            &baylee_view::ManaPoolView::default(),
            &view,
            &legal,
            ObjectId::new(10, 0),
            CastModeKind::Normal,
        )
        .expect("the only coloured tap is the restricted Ally tap");
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(plan.steps[0].tap, Tap::Ability(1));
    }

    #[test]
    fn tinker_auto_tap_preserves_sole_black_lotus_and_taps_lands() {
        let mut view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                [
                    card(1, 0, "Black Lotus"),
                    card(2, 0, "Ancient Tomb"),
                    card(3, 0, "Underground Sea"),
                ],
            )
            .build();
        view.hand = vec![hand_card(
            10,
            "Tinker",
            3,
            &[baylee_core::color::Color::Blue],
        )];
        let legal = LegalActions {
            mana_abilities: vec![ObjectId::new(2, 0), ObjectId::new(3, 0)],
            abilities: vec![(ObjectId::new(1, 0), 0), (ObjectId::new(2, 0), 0)],
            ..LegalActions::default()
        };
        let plan = plan_for_spell(
            &mana_cost("{2}{U}"),
            &baylee_view::ManaPoolView::default(),
            &view,
            &legal,
            ObjectId::new(10, 0),
            CastModeKind::Normal,
        )
        .expect("Tinker must auto-tap Ancient Tomb + Underground Sea");
        assert!(
            plan.steps.iter().all(|s| s.source != ObjectId::new(1, 0)),
            "client auto-tap must not sacrifice sole artifact Black Lotus for Tinker: {:?}",
            plan.steps
        );
    }
}
