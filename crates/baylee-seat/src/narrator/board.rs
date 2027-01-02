//! The seats and the board, whole, as one seat sees them.

use super::{Table, object_name, tag, words};
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_core::mana::ManaColor;
use baylee_core::types::{SubtypeSet, TypeSet};
use baylee_view::{
    DayNight, HandObject, ManaPoolView, ObjectStatus, OrderedTrigger, PublicObject, SeatView,
    StackItem, Step, TargetRef,
};
use std::fmt::Write as _;

/// The most cards one graveyard or exile line names; older ones are
/// counted.
const ZONE_NAMES: usize = 12;

/// Keep the plane above the board even on a delta wake. The command
/// zone supplies its printed text to the usual first-sight list.
pub(super) fn modes(table: &Table<'_>, out: &mut String) {
    let view = table.view;
    if let Some(plane) = view
        .command
        .iter()
        .flatten()
        .find(|o| o.types.contains(TypeSet::PLANE))
    {
        let _ = writeln!(
            out,
            "Planechase. The plane is {}. {} controls its abilities, including chaos.",
            plane.name,
            Table::player_id(plane.controller)
        );
    }
    if view.turn <= 1
        && !view.seats.is_empty()
        && view.seats.iter().all(|seat| {
            baylee_cards::decks::basic_lands().iter().all(|land| {
                view.battlefield_of(seat.player)
                    .any(|o| o.card.is_some_and(|c| Some(c.index) == *land))
            })
        })
    {
        out.push_str(
            "Each player has all five basic lands in play. They do not use up your land play.\n",
        );
    }
}

/// One line per seat: life, library, hand, graveyard, pool, commanders.
pub(super) fn seats(table: &Table<'_>, out: &mut String) {
    let view = table.view;
    for seat in &view.seats {
        let p = seat.player;
        // No display name: the prefix carries each once, and a name a
        // person chose never stands in a message a model reads each turn.
        let who = if p == table.me() {
            format!("You ({})", Table::player_id(p))
        } else if table.ally(p) {
            format!("{} (teammate)", Table::player_id(p))
        } else if view
            .table
            .is_some_and(|facts| !facts.opponents(table.me(), p))
        {
            format!("{} (neutral)", Table::player_id(p))
        } else {
            format!("{} (opponent)", Table::player_id(p))
        };
        let mut facts = vec![
            format!("{} life", seat.life),
            format!("library {}", seat.library_count),
            format!("hand {}", seat.hand_count),
            format!("graveyard {}", seat.graveyard_count),
        ];
        if seat.poison > 0 {
            facts.push(format!("poison {}", seat.poison));
        }
        if seat.speed > 0 {
            facts.push(if seat.speed == 4 {
                "max speed 4/4".to_string()
            } else {
                format!("speed {}/4", seat.speed)
            });
        }
        if seat.rad > 0 {
            facts.push(format!("radiation {}", seat.rad));
        }
        if seat.experience > 0 {
            facts.push(format!("experience {}", seat.experience));
        }
        for held in &seat.named_counters {
            let noun = format!("{} counter", words::counter(held.kind));
            facts.push(words::count(usize::from(held.count), &noun));
        }
        if seat.energy > 0 {
            facts.push(format!("energy {}", seat.energy));
        }
        if let Some(ring) = ring(table, seat) {
            facts.push(ring);
        }
        if seat.dungeons_completed > 0 {
            let done = words::count(usize::from(seat.dungeons_completed), "dungeon");
            facts.push(format!("{done} completed"));
        }
        // An empty pool, which a pool almost always is at a decision, is
        // said by saying nothing.
        if !seat.mana_pool.is_empty() {
            facts.push(pool(&seat.mana_pool));
        }
        for commander in &seat.commanders {
            let tax = commander.casts.saturating_mul(2);
            let mut fact = format!(
                "commander {} {} ({}, cast {} from the command zone",
                commander.name,
                tag(commander.object),
                zone(table, commander.object, None),
                words::count(commander.casts as usize, "time"),
            );
            if tax > 0 {
                let _ = write!(fact, "; tax {{{tax}}}");
            }
            fact.push(')');
            facts.push(fact);
        }
        for damage in &seat.commander_damage {
            facts.push(format!(
                "commander damage taken: {} from {}",
                damage.amount,
                table.named(damage.source)
            ));
        }
        if view.monarch == Some(p) {
            facts.push("the monarch".into());
        }
        if view.initiative == Some(p) {
            facts.push("has the initiative".into());
        }
        if seat.loss.is_some() {
            facts.push("has lost the game".into());
        }
        let _ = writeln!(out, "{who}: {}", facts.join(" · "));
    }
    match view.day_night {
        Some(DayNight::Day) => out.push_str("It is day.\n"),
        Some(DayNight::Night) => out.push_str("It is night.\n"),
        None => {}
    }
    held_choices(table, out);
}

/// What the players chose for the action that is being carried out, while it
/// is held back.
fn held_choices(table: &Table<'_>, out: &mut String) {
    let view = table.view;
    if view.held_choices.is_empty() {
        return;
    }
    let items: Vec<String> = view
        .held_choices
        .iter()
        .map(|choice| {
            let who = table.player(choice.player);
            let verb = chosen_action_verb(choice.action);
            match choice.object {
                Some(id) if choice.action == baylee_view::ChosenAction::ChangeControl => {
                    format!("{who} to {verb} of {}", table.named(id))
                }
                Some(id) => format!("{who} to {verb} {}", table.named(id)),
                None => format!("{who} to {verb} a card"),
            }
        })
        .collect();
    let _ = writeln!(out, "Choices held so far: {}.", items.join(", "));
}

/// What the Ring is to a player it has tempted: how often, who bears it, and
/// what its abilities in force say (CR 701.54c), which no card on the table
/// says.
fn ring(table: &Table<'_>, seat: &SeatView) -> Option<String> {
    if seat.ring_temptations == 0 {
        return None;
    }
    let times = words::count(usize::from(seat.ring_temptations), "time");
    let bearer = seat.ring_bearer.map_or_else(
        || "no Ring-bearer".to_string(),
        |id| format!("Ring-bearer {}", table.named(id)),
    );
    Some(format!(
        "tempted by the Ring {times}, {bearer}, the Ring says to its owner: \"{}\"",
        baylee_core::ring::in_force(seat.ring_level()).join(" ")
    ))
}

const fn chosen_action_verb(action: baylee_view::ChosenAction) -> &'static str {
    match action {
        baylee_view::ChosenAction::Sacrifice => "sacrifice",
        baylee_view::ChosenAction::Discard => "discard",
        baylee_view::ChosenAction::Destroy => "destroy",
        baylee_view::ChosenAction::ReturnToHand => "return to hand",
        baylee_view::ChosenAction::ChangeControl => "give up control",
    }
}

fn chosen_card_type_word(card_type: TypeSet) -> Option<&'static str> {
    [
        (TypeSet::ARTIFACT, "artifact"),
        (TypeSet::BATTLE, "battle"),
        (TypeSet::CREATURE, "creature"),
        (TypeSet::ENCHANTMENT, "enchantment"),
        (TypeSet::INSTANT, "instant"),
        (TypeSet::KINDRED, "kindred"),
        (TypeSet::LAND, "land"),
        (TypeSet::PLANESWALKER, "planeswalker"),
        (TypeSet::SORCERY, "sorcery"),
    ]
    .into_iter()
    .find_map(|(t, word)| card_type.contains(t).then_some(word))
}

/// A mana pool that holds something: "pool {R}{R}{G}", and its restricted
/// mana by colour, which the view counts so (CR 106.6): "pool {W} (+{B}
/// restricted to some spells)". It was a bare count, so a model that had
/// named black off Great Hall of the Biblioplex could not read its black
/// back (Carbon b9).
fn pool(pool: &ManaPoolView) -> String {
    let symbols = |count: &dyn Fn(ManaColor) -> u64| {
        let mut out = String::new();
        for color in ManaColor::ALL {
            for _ in 0..count(color) {
                let _ = write!(out, "{{{}}}", words::color_letter(color));
            }
        }
        out
    };
    let plain = symbols(&|color| {
        u64::from(match color {
            ManaColor::White => pool.white,
            ManaColor::Blue => pool.blue,
            ManaColor::Black => pool.black,
            ManaColor::Red => pool.red,
            ManaColor::Green => pool.green,
            ManaColor::Colorless => pool.colorless,
        })
    });
    let restricted = symbols(&|color| pool.restricted[color.index()]);
    let base = match (plain.is_empty(), restricted.is_empty()) {
        (_, true) => format!("pool {plain}"),
        (true, false) => format!("pool {restricted} (restricted to some spells)"),
        (false, false) => format!("pool {plain} (+{restricted} restricted to some spells)"),
    };
    let snow = pool.snow_total();
    let mut out = if snow > 0 {
        format!("{base} ({snow} snow)")
    } else {
        base
    };
    let turn_kept = pool.until_end_of_turn_total();
    let combat_kept = pool.until_end_of_combat_total();
    let total = pool.total();
    match (turn_kept > 0, combat_kept > 0) {
        (true, false) => {
            if turn_kept >= total {
                out.push_str(" (stays until end of turn)");
            } else {
                let kept = symbols(&|color| u64::from(pool.until_end_of_turn[color.index()]));
                let _ = write!(out, " ({kept} stays until end of turn)");
            }
        }
        (false, true) => {
            if combat_kept >= total {
                out.push_str(" (stays until end of combat)");
            } else {
                let kept = symbols(&|color| u64::from(pool.until_end_of_combat[color.index()]));
                let _ = write!(out, " ({kept} stays until end of combat)");
            }
        }
        (true, true) => {
            let turn_sym = symbols(&|color| u64::from(pool.until_end_of_turn[color.index()]));
            let combat_sym = symbols(&|color| u64::from(pool.until_end_of_combat[color.index()]));
            let _ = write!(
                out,
                " ({turn_sym} stays until end of turn, {combat_sym} stays until end of combat)"
            );
        }
        (false, false) => {}
    }
    out
}

/// Which zone an object is in, in words.
///
/// A card the seat is being shown out of a hidden zone (`looking_at`) is
/// where `shown` says, which is what the question knows of it (a library it
/// searches, a hand it looks at); without that it is one "shown to you",
/// never "somewhere you cannot see", since the seat is looking at it. A
/// library's public top card is on top of its owner's library.
pub(super) fn zone(table: &Table<'_>, id: ObjectId, shown: Option<String>) -> String {
    let view = table.view;
    if view.battlefield.iter().any(|o| o.id == id) {
        "on the battlefield".into()
    } else if view.stack.iter().any(|o| o.id == id) {
        "on the stack".into()
    } else if view.command.iter().flatten().any(|o| o.id == id) {
        "in the command zone".into()
    } else if view.graveyards.iter().flatten().any(|o| o.id == id) {
        "in a graveyard".into()
    } else if view.exile.iter().flatten().any(|o| o.id == id) {
        "in exile".into()
    } else if let Some(owner) = hand_owner(table, id) {
        format!("in {} hand", table.whose(owner))
    } else if view.casting == Some(id) && view.looking_at.iter().any(|o| o.id == id) {
        "outside the game".into()
    } else if view.looking_at.iter().any(|o| o.id == id) {
        shown.unwrap_or_else(|| "shown to you".into())
    } else if let Some(top) = view.library_tops.iter().find(|o| o.id == id) {
        format!("on top of {} library", table.whose(top.owner))
    } else {
        "somewhere you cannot see".into()
    }
}

/// Whose hand a card the seat sees in a hand is in: its own, a hand shown
/// to it, or the hand of a player whose turn it controls.
pub(super) fn hand_owner(table: &Table<'_>, id: ObjectId) -> Option<PlayerId> {
    let view = table.view;
    if view.hand.iter().any(|c| c.id == id) {
        return Some(table.me());
    }
    view.controlled_hands
        .iter()
        .chain(&view.shared_hands)
        .find(|h| h.cards.iter().any(|c| c.id == id))
        .map(|h| h.player)
}

/// The battlefield per controller, the stack, the hand, the other zones and
/// the combat. At `priority` the cards shown to the seat are ones from outside
/// the game that it may play (The Holodeck).
pub(super) fn board(table: &Table<'_>, priority: bool, out: &mut String) {
    let view = table.view;
    let mut order = vec![table.me()];
    order.extend(view.opponents_in_turn_order());
    for p in order {
        battlefield(table, p, out);
    }
    stack(table, out);
    hand(table, "Your hand", table.me(), &view.hand, out);
    for shared in &view.shared_hands {
        let title = format!("{} hand (shown to you)", table.whose(shared.player));
        hand(
            table,
            &capitalised(&title),
            shared.player,
            &shared.cards,
            out,
        );
    }
    for controlled in &view.controlled_hands {
        let title = format!(
            "{} hand (you decide for this player)",
            table.whose(controlled.player)
        );
        hand(
            table,
            &capitalised(&title),
            controlled.player,
            &controlled.cards,
            out,
        );
    }
    zones(table, priority, out);
    combat(table, out);
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn battlefield(table: &Table<'_>, p: PlayerId, out: &mut String) {
    let title = capitalised(&format!("{} battlefield", table.whose(p)));
    let objects: Vec<&PublicObject> = table
        .view
        .battlefield
        .iter()
        .filter(|o| o.controller == p)
        .collect();
    if objects.is_empty() {
        let _ = writeln!(out, "{title}: empty");
        return;
    }
    let _ = writeln!(out, "{title}:");
    let (lands, others): (Vec<&PublicObject>, Vec<&PublicObject>) =
        objects.into_iter().partition(|o| {
            o.types.contains(TypeSet::LAND)
                && !o.types.contains(TypeSet::CREATURE)
                && !o.status.is_face_down()
        });
    if !lands.is_empty() {
        let listed: Vec<String> = lands.iter().map(|o| land(table, o)).collect();
        let _ = writeln!(out, "  lands: {}", listed.join(", "));
    }
    for object in others {
        let _ = writeln!(out, "  {}", permanent(table, object));
    }
}

/// A land on the compact line: "Forest #21 (tapped)".
fn land(table: &Table<'_>, object: &PublicObject) -> String {
    let mut out = format!("{} {}", object_name(object), tag(object.id));
    let mut notes = Vec::new();
    if object.status.is_tapped() {
        notes.push("tapped".to_string());
    }
    let printed_subtypes = object
        .rules
        .map(|r| (r.card, r.face))
        .or_else(|| object.card.map(|c| (c.index, c.face)))
        .and_then(|(index, face)| {
            baylee_cards::by_index(index)?
                .faces
                .get(usize::from(face))
                .map(|f| SubtypeSet::from_slice(f.subtypes))
        });
    let subtypes_changed = printed_subtypes.is_some_and(|printed| printed != object.subtypes);
    if object.status.has_no_abilities() {
        let subtypes = words::subtypes(object.subtypes);
        if subtypes.is_empty() {
            notes.push("no abilities".to_string());
        } else {
            notes.push(format!("now {subtypes}, lost other abilities"));
        }
    } else if subtypes_changed {
        let subtypes = words::subtypes(object.subtypes);
        if !subtypes.is_empty() {
            notes.push(format!("now {subtypes}"));
        }
    }
    notes.extend(details(table, object));
    if !notes.is_empty() {
        let _ = write!(out, " ({})", notes.join(", "));
    }
    out
}

/// A nonland permanent's line: "#45 Serra Angel · Creature — Angel · 4/4 ·
/// flying, vigilance · tapped".
pub(super) fn permanent(table: &Table<'_>, object: &PublicObject) -> String {
    let mut parts = vec![format!("{} {}", tag(object.id), object_name(object))];
    parts.push(type_line(object));
    if let Some(stats) = stats(object) {
        parts.push(stats);
    }
    let keywords = words::keywords(object.keywords);
    if !keywords.is_empty() {
        parts.push(keywords.join(", "));
    }
    let mut status = Vec::new();
    if object.status.is_tapped() {
        status.push("tapped".to_string());
    }
    if object.summoning_sick && object.types.contains(TypeSet::CREATURE) {
        status.push("summoning sick".into());
    }
    status.extend(details(table, object));
    if !status.is_empty() {
        parts.push(status.join(", "));
    }
    parts.join(" · ")
}

/// An object's type line as the view projects it: "Legendary Creature —
/// Goblin Warrior". Spelt as printed while the projection is the printed
/// face's (the view keeps subtypes as a set, which has no printed order); a
/// face-down permanent is what CR 708.2a makes it, and not a token.
pub(super) fn type_line(object: &PublicObject) -> String {
    if let Some(rules) = object.rules
        && !object.status.is_face_down()
        && let Some(face) = baylee_cards::by_index(rules.card)
            .and_then(|def| def.faces.get(usize::from(rules.face)))
        && face.types == object.types
        && face.supertypes == object.supertypes
        && SubtypeSet::from_slice(face.subtypes) == object.subtypes
    {
        return baylee_cards::pool::type_line(face).clone();
    }
    let mut line: Vec<&str> = object.supertypes.words().collect();
    line.extend(object.types.words());
    let mut out = line.join(" ");
    let subtypes = words::subtypes(object.subtypes);
    if !subtypes.is_empty() {
        let _ = write!(out, " — {subtypes}");
    }
    let face_down = object.status.is_face_down();
    // A melded permanent wears a token definition's art and is two cards.
    let melded = object.status.contains(ObjectStatus::MELDED_CARD);
    if !melded
        && (object.token.is_some()
            || (object.card.is_none() && object.rules.is_none() && !face_down))
    {
        out.push_str(" token");
    }
    out
}

/// Power and toughness, or loyalty.
pub(super) fn stats(object: &PublicObject) -> Option<String> {
    match (object.power, object.toughness, object.loyalty) {
        (Some(p), Some(t), _) if object.types.contains(TypeSet::CREATURE) => {
            Some(format!("{p}/{t}"))
        }
        (_, _, Some(loyalty)) => Some(format!("loyalty {loyalty}")),
        _ => None,
    }
}

/// What else a permanent carries: counters, damage, what it is attached
/// to, combat, a controller who is not its owner, choices made for it.
fn details(table: &Table<'_>, object: &PublicObject) -> Vec<String> {
    let mut out = Vec::new();
    if object.status.is_phased_out() {
        out.push("phased out".into());
    }
    if object.commander {
        out.push(format!("{} commander", table.whose(object.owner)));
    }
    if let Some(protector) = object.battle_protector {
        out.push(format!("protected by {}", table.player(protector)));
    }
    if object.suspected {
        out.push("suspected".into());
    }
    out.extend(object.marks.iter().map(|mark| words::mark(mark).into()));
    if let Some(seat) = table.view.seat_of_ring_bearer(object.id) {
        out.push(format!("{} Ring-bearer", table.whose(seat.player)));
    }
    if object.does_not_untap {
        out.push("doesn't untap during its controller's next untap step".into());
    }
    if let Some(level) = object.class_level {
        out.push(format!("Class level {level}"));
    }
    for counter in &object.counters {
        if counter.kind == baylee_view::CounterKind::Loyalty {
            continue;
        }
        let noun = format!("{} counter", words::counter(counter.kind));
        out.push(words::count(usize::from(counter.count), &noun));
    }
    if object.damage > 0 {
        out.push(format!("{} damage marked", object.damage));
    }
    if let Some(host) = object.attached_to {
        out.push(format!("attached to {}", table.named(host)));
    } else if let Some(player) = object.attached_player() {
        out.push(format!("attached to {}", table.player(player)));
    }
    if let Some(partner) = object.paired_with() {
        out.push(format!("paired with {}", table.named(partner)));
    }
    let combat = &table.view.combat;
    if let Some(attack) = combat.attackers.iter().find(|a| a.creature == object.id) {
        out.push(format!("attacking {}", defender(table, attack.defending)));
        if attack.blocked {
            out.push("blocked".into());
        }
    }
    for block in combat.blockers.iter().filter(|b| b.blocker == object.id) {
        out.push(format!("blocking {}", table.named(block.attacker)));
    }
    if object.controller != object.owner {
        out.push(format!("owned by {}", table.player(object.owner)));
    }
    push_chosen_details(table, object, &mut out);
    for choice in table
        .view
        .held_choices
        .iter()
        .filter(|c| c.object == Some(object.id))
    {
        out.push(format!(
            "chosen by {} to {}",
            table.player(choice.player),
            chosen_action_verb(choice.action)
        ));
    }
    if let Some([left, right]) = object.unlocked_doors {
        let open: Vec<&str> = [(left, "left"), (right, "right")]
            .into_iter()
            .filter_map(|(open, side)| open.then_some(side))
            .collect();
        if !open.is_empty() {
            out.push(format!("unlocked: {}", open.join(" and ")));
        }
    }
    out
}

fn push_chosen_details(table: &Table<'_>, object: &PublicObject, out: &mut Vec<String>) {
    match (
        object
            .chosen_subtype
            .and_then(baylee_core::generated::subtypes::name),
        object
            .second_chosen_subtype
            .and_then(baylee_core::generated::subtypes::name),
    ) {
        (Some(first), Some(second)) => out.push(format!("chosen types {first}, {second}")),
        (Some(only), None) | (None, Some(only)) => out.push(format!("chosen type {only}")),
        (None, None) => {}
    }
    if let Some(card_type) = object.chosen_card_type
        && let Some(word) = chosen_card_type_word(card_type)
    {
        out.push(format!("chosen card type {word}"));
    }
    if let Some(number) = object.chosen_number {
        out.push(format!("chosen number {number}"));
    }
    if let Some(named) = object.chosen_name
        && let Some(def) = baylee_cards::by_index(named.card)
        && let Some(face) = def.faces.get(usize::from(named.face))
    {
        out.push(format!("chosen name {}", face.name));
    }
    // The colour and the opponent chosen as it entered (an "as it enters"
    // replacement, CR 614.1c, 614.12) are shown as the type and the name
    // are: Ward Sliver's colour is what every Sliver has protection from
    // (CR 702.16a), which the projection carries as no keyword at all
    // (Carbon b6, attempt 63, q252).
    if let Some(color) = object.chosen_color {
        out.push(format!("chosen color {}", words::color_name(color)));
    }
    if let Some(opponent) = object.chosen_opponent {
        out.push(format!("chosen opponent {}", table.player(opponent)));
    }
    if !object.linked_exile.is_empty() {
        let exiled: Vec<String> = object
            .linked_exile
            .iter()
            .map(|&id| table.named(id))
            .collect();
        out.push(format!("exiled: {}", exiled.join(", ")));
    }
}

/// What an attack is aimed at: "you", "P2", "Jace #90".
pub(super) fn defender(table: &Table<'_>, defending: Defender) -> String {
    match defending {
        Defender::Player(p) => table.player(p),
        Defender::Planeswalker(id) | Defender::Battle(id) => table.named(id),
    }
}

fn stack(table: &Table<'_>, out: &mut String) {
    let view = table.view;
    if view.stack.is_empty() {
        out.push_str("Stack: empty\n");
        return;
    }
    out.push_str("Stack (top first; the top resolves next):\n");
    for object in view.stack.iter().rev() {
        let _ = writeln!(out, "  {}", stack_line(table, object));
    }
}

/// What a revealed miracle's trigger does as it resolves (CR 702.94a).
const MIRACLE_TRIGGER: &str = "Miracle. You may cast the revealed card for its miracle cost.";

/// The printed sentence of an ability on the stack or going there, where a
/// card prints one, or a token's verified text says it
/// (`baylee_cards::tokens::ability_text`).
fn ability_sentence(item: StackItem) -> Option<&'static str> {
    let StackItem::Ability {
        ability,
        text,
        rules,
        token,
        ..
    } = item
    else {
        return None;
    };
    // A revealed miracle's trigger (CR 702.94a; from rules revision 1, the
    // only games that put one on the stack): the card may print the keyword
    // or have been granted it (Lorehold, the Historian), and neither prints
    // the trigger as a sentence of its own.
    if ability.is_some_and(|ability| ability.index == baylee_core::ids::AbilityRef::MIRACLE) {
        return Some(MIRACLE_TRIGGER);
    }
    let Some(rules) = rules else {
        return token
            .and_then(|token| baylee_cards::tokens::ability_text(token.token, token.index));
    };
    text.and_then(|t| baylee_cards::oracle::sentence(rules.card, usize::from(t.face), t.line))
        .or_else(|| {
            let index = ability?.index;
            let at = baylee_cards::lines::ability_line(rules.card, usize::from(rules.face), index)?;
            baylee_cards::oracle::sentence(rules.card, usize::from(rules.face), at.line)
        })
}

/// The card a granted trigger's sentence is printed on, by name, where that
/// is not the card of the permanent whose ability it is.
///
/// The host names the grantor's face as `rules` and keeps the synthetic
/// handle of the permanent that has the ability as `ability`
/// (`baylee_gamehost`'s `view::stack`), and nothing else makes the two name
/// different cards: a copy's ability names the copied card in both.
fn grantor_name(item: StackItem) -> Option<&'static str> {
    let StackItem::Ability {
        ability: Some(ability),
        rules: Some(rules),
        token: None,
        ..
    } = item
    else {
        return None;
    };
    if ability.card == rules.card {
        return None;
    }
    baylee_cards::by_index(rules.card)?
        .faces
        .get(usize::from(rules.face))
        .map(|face| face.name)
}

/// Whether the sentence the host names for a synthetic trigger is ward's
/// (CR 702.21a): a granted ward's granting sentence
/// ([`baylee_cards::lines::ward_grant_line`]), or the permanent's own
/// `Ward {2}` line. Read off the host's line and nothing else, so a
/// permanent's other synthetic triggers (prowess, a reflexive "when you
/// do") are never taken for it.
fn names_ward(
    ability: baylee_core::ids::AbilityRef,
    rules: Option<baylee_view::RulesFace>,
    text: Option<baylee_view::StackText>,
) -> bool {
    use baylee_cards_dsl::AbilityDef;
    let (Some(rules), Some(text)) = (rules, text) else {
        return false;
    };
    let face = usize::from(rules.face);
    // A grantor may be the permanent's own card too ("creatures you control
    // have ward {1}" on a creature), so the granting sentence is asked
    // whichever card `rules` is.
    if baylee_cards::lines::ward_grant_line(rules.card, face).is_some_and(|at| at.line == text.line)
    {
        return true;
    }
    rules.card == ability.card
        && baylee_cards::by_index(rules.card).is_some_and(|def| {
            def.abilities_for_face(face)
                .iter()
                .enumerate()
                .any(|(index, printed)| {
                    matches!(
                        printed,
                        AbilityDef::Ward { .. } | AbilityDef::WardWaterbend { .. }
                    ) && u32::try_from(index)
                        .ok()
                        .and_then(|index| {
                            baylee_cards::lines::ability_line(rules.card, face, index)
                        })
                        .is_some_and(|at| at.line == text.line)
                })
        })
}

/// A triggered ability waiting for its place on the stack (CR 603.3b): whose
/// it is, what it says and, for two of one card's, what tells them apart.
/// `rows` is the whole question, for the ones that need no order against it.
pub(super) fn trigger_line(
    table: &Table<'_>,
    row: &OrderedTrigger,
    rows: &[OrderedTrigger],
) -> String {
    // A row the host could not name is named by what the ability came from:
    // the token's own name (CR 111.4), or the card it is printed on. A Pest
    // that died read "#T6  · about you" (Carbon block 3, attempt 20, q140).
    let name = Some(row.name.clone())
        .filter(|name| !name.is_empty())
        .or_else(|| match row.item {
            StackItem::Ability { token, rules, .. } => token
                .and_then(|token| baylee_cards::tokens::by_token_id(token.token))
                .map(|token| token.name.to_string())
                .or_else(|| {
                    let rules = rules?;
                    let def = baylee_cards::by_index(rules.card)?;
                    Some(def.faces.get(usize::from(rules.face))?.name.to_string())
                }),
            StackItem::Spell => None,
        })
        .unwrap_or_else(|| "an ability whose source is gone".to_string());
    let mut line = format!("{} {name}", tag(row.handle));
    // The trigger id orders the ability. The source id tells two copies
    // apart, but only while the seat can see that source by this name.
    if let StackItem::Ability { source, .. } = row.item
        && table.name(source).as_deref() == Some(name.as_str())
    {
        let _ = write!(line, " {}", tag(source));
    }
    if let Some(sentence) = ability_sentence(row.item) {
        let _ = write!(line, ": \"{sentence}\"");
    }
    match (&row.about_name, row.about_player) {
        (Some(object), Some(player)) => {
            let _ = write!(line, " · about {object} ({})", table.player(player));
        }
        (Some(object), None) => {
            let _ = write!(line, " · about {object}");
        }
        (None, Some(player)) => {
            let _ = write!(line, " · about {}", table.player(player));
        }
        (None, None) => {}
    }
    if let Some(amount) = row.amount {
        let _ = write!(line, " · that much is {amount}");
    }
    if row.modal {
        line.push_str(" · its mode is chosen as it goes on the stack");
    }
    if row.asks_targets {
        line.push_str(" · its targets are chosen as it goes on the stack");
    }
    if let Some(first) = rows.iter().find(|other| other.twin == row.twin)
        && first.handle != row.handle
    {
        let _ = write!(
            line,
            " · separate trigger with the same effect as {}",
            tag(first.handle)
        );
    }
    line
}

/// The counters an ability on the stack goes on about: "3 -1/-1 counters".
pub(super) fn counters_about(ability: &PublicObject) -> String {
    let named: Vec<_> = ability
        .counters
        .iter()
        .map(|entry| {
            let noun = format!("{} counter", words::counter(entry.kind));
            words::count(usize::from(entry.count), &noun)
        })
        .collect();
    named.join(", ")
}

/// A stack object: a spell with its targets, or an ability with its text,
/// and the X announced for either (CR 601.2b, 107.3a: the value stands
/// while it is on the stack, and every player may know it).
pub(super) fn stack_line(table: &Table<'_>, object: &PublicObject) -> String {
    let owner = table.whose(object.controller);
    let mut line = if let Some(item @ StackItem::Ability { source, .. }) = object.stack_item {
        // A source the view no longer shows (a token that died, a card gone
        // to a hidden zone) is named as the ability knows it, with the handle
        // the seat was shown it by (`Table::ability_source`). A Pest's "When
        // this token dies" read "an unnamed object" (Carbon b2).
        let from = if table.visible(source) {
            table.named(source)
        } else {
            table.ability_source(object, item).map_or_else(
                || format!("{} (no longer in view)", tag(source)),
                |name| format!("{name} {}", tag(source)),
            )
        };
        let mut line = format!("{} {owner} ability of {from}", tag(object.id));
        // A granted trigger's sentence is its grantor's (Sheltered by
        // Ghosts' "… has lifelink and ward {2}" on the creature it
        // enchants, #17), and says "enchanted creature": the grantor's name
        // says which permanent gave it.
        if let Some(grantor) = grantor_name(item) {
            let _ = write!(line, ", granted by {grantor}");
        }
        // No card prints an emblem's ability, so the host names no sentence.
        let emblem = || {
            let mut all = table.view.command.iter().flatten();
            all.find(|o| o.id == source).and_then(emblem_words)
        };
        if let Some(sentence) = ability_sentence(item).or_else(emblem) {
            let _ = write!(line, ": \"{sentence}\"");
        }
        if let Some(x) = object.chosen_x {
            let _ = write!(line, " · X is {x}");
        }
        if !object.counters.is_empty() {
            let _ = write!(line, " · about {}", counters_about(object));
        }
        line
    } else {
        let kind = words::types(object.types, baylee_core::types::SupertypeSet::EMPTY);
        let mut line = format!(
            "{} {} · {owner} {kind} spell",
            tag(object.id),
            object_name(object)
        );
        match object.times_kicked {
            0 => {}
            1 => line.push_str(", kicked"),
            times => {
                let _ = write!(line, ", kicked {times} times");
            }
        }
        if let Some(x) = object.chosen_x {
            let _ = write!(line, ", X is {x}");
        }
        // A colour chosen as the spell was cast is announced with it, as
        // its X is.
        if let Some(color) = object.chosen_color {
            let _ = write!(line, ", chosen color {}", words::color_name(color));
        }
        if let Some(card_type) = object.chosen_card_type
            && let Some(word) = chosen_card_type_word(card_type)
        {
            let _ = write!(line, ", chosen card type {word}");
        }
        if let Some(number) = object.chosen_number {
            let _ = write!(line, ", chosen number {number}");
        }
        if object.bought_back {
            line.push_str(", buyback paid: it returns to its owner's hand as it resolves");
        }
        line
    };
    let name = |target: TargetRef| match target {
        TargetRef::Object(source) => table.named_target(source),
        TargetRef::Player(p) => table.player(p),
    };
    // Each target's share of a division, announced as the spell was cast
    // (CR 601.2d): public, and the one thing that says which target dies.
    // Fire Covenant's 5 among two Zombies and a Bloodflow Connoisseur read
    // as three names (Carbon block 3, attempt 18, q210).
    let division = table.view.division(object.id);
    let share = |target: &TargetRef| {
        division
            .iter()
            .find(|(divided, _)| divided == target)
            .map(|(_, share)| *share)
    };
    if !object.targets.is_empty() {
        let targets: Vec<String> = object
            .targets
            .iter()
            .map(|target| match share(target) {
                Some(share) => format!("{} ({})", name(*target), share_words(object, share)),
                None => name(*target),
            })
            .collect();
        if names_without_targeting(object) {
            let _ = write!(line, " · about {} (not a target)", targets.join(", "));
        } else {
            let _ = write!(line, " · targets {}", targets.join(", "));
        }
    }
    // A share the targets do not name (none does today) is still said.
    let unnamed: Vec<String> = division
        .iter()
        .filter(|(target, _)| !object.targets.contains(target))
        .map(|(target, share)| format!("{share} to {}", name(*target)))
        .collect();
    if !unnamed.is_empty() {
        let _ = write!(line, " · divides its damage: {}", unnamed.join(", "));
    }
    line
}

/// One target's share of what `object` divides: damage, unless its card says
/// that it is damage prevented or counters.
fn share_words(object: &PublicObject, share: u32) -> String {
    use baylee_client_core::division::{Divided, of_stack_object};
    match of_stack_object(object) {
        Some(Divided::Prevention) => format!("{share} damage prevented"),
        Some(Divided::Counters(kind)) => format!(
            "{share} {}",
            baylee_client_core::interaction::counter_label_counted(
                kind,
                baylee_client_core::i18n::Lang::En,
                share as usize,
            )
        ),
        Some(Divided::Damage) | None => format!("{share} damage"),
    }
}

/// Whether the objects a stack ability carries as its targets are ones it
/// is about without targeting them (CR 115.1): the object its trigger
/// event was about, "that creature" or the enchanted creature, which a
/// card's script writes as `TargetSpec::EventObject` (exalted, Spirit
/// Shackle); a ward trigger's spell; or the card a rule's own trigger is
/// about, the dying card for undying and persist, the creature for prowess
/// (`AbilityRef::SYNTHETIC`). The engine binds those as the ability's
/// targets and the view shows them so; nothing makes them illegal, and
/// "targets" sent models to report the triggers as targeting (LLM reports,
/// 2-3 Nov 2026). The game log says the same of them (an `Aimed` line,
/// `baylee_gamehost::log`).
fn names_without_targeting(object: &PublicObject) -> bool {
    use baylee_cards_dsl::{AbilityDef, TargetReq, TargetSpec};
    let Some(StackItem::Ability {
        source,
        ability,
        rules,
        token,
        text,
    }) = object.stack_item
    else {
        return false;
    };
    let objects = || {
        object.targets.iter().map(|target| match target {
            TargetRef::Object(reference) => Some(reference.object),
            TargetRef::Player(_) => None,
        })
    };
    let Some(ability) = ability else {
        // A token has no card to name: the host sends its keyword triggers
        // (a Monk's prowess) with no handle at all, and a token's printed
        // ability carries `token` instead. What is left is a rule's trigger
        // about its own source.
        return token.is_none() && rules.is_none() && objects().all(|id| id == Some(source));
    };
    if ability.index == baylee_core::ids::AbilityRef::SYNTHETIC {
        // A rule's trigger about its own source, or ward's about the spell
        // that targeted its permanent, which the host names by ward's own
        // sentence (#17: it said "targets Lightning Strike"). Granted and
        // reflexive abilities are synthetic too and may target, so nothing
        // else is read as untargeted here.
        return objects().all(|id| id == Some(source))
            || (names_ward(ability, rules, text) && objects().all(|id| id.is_some()));
    }
    let face = rules
        .filter(|rules| rules.card == ability.card)
        .map_or(0, |rules| usize::from(rules.face));
    let Some(def) = baylee_cards::by_index(ability.card).and_then(|def| {
        def.abilities_for_face(face)
            .get(usize::try_from(ability.index).ok()?)
    }) else {
        return false;
    };
    let untargeted =
        |req: &Option<TargetReq>| req.is_none_or(|req| matches!(req.spec, TargetSpec::EventObject));
    let objects_only = objects().all(|id| id.is_some());
    match def {
        AbilityDef::Ward { .. } | AbilityDef::WardWaterbend { .. } => objects_only,
        AbilityDef::Triggered {
            targets,
            second_targets,
            ..
        } => objects_only && untargeted(targets) && untargeted(second_targets),
        _ => false,
    }
}

fn hand(table: &Table<'_>, title: &str, owner: PlayerId, cards: &[HandObject], out: &mut String) {
    if cards.is_empty() {
        let _ = writeln!(out, "{title}: empty");
        return;
    }
    let _ = writeln!(out, "{title}:");
    for card in cards {
        let _ = writeln!(out, "  {}", hand_line(table, card, owner));
    }
}

/// A card in `owner`'s hand: "#50 Lightning Bolt {R} · Instant", and a
/// split card by both halves, each castable on its own (CR 709.3): "#13
/// Fire // Ice {1}{R} // {1}{U} · Instant // Instant".
pub(super) fn hand_line(table: &Table<'_>, card: &HandObject, owner: PlayerId) -> String {
    let def = baylee_cards::by_index(card.card.index);
    if let Some(def) = def.filter(|def| def.is_split_spell_card())
        && let [left, right] = def.faces
    {
        let mut line = format!(
            "{} {} // {} {} // {} · {} // {}",
            tag(card.id),
            left.name,
            right.name,
            left.mana_cost,
            right.mana_cost,
            baylee_cards::pool::type_line(left),
            baylee_cards::pool::type_line(right),
        );
        if card.commander {
            let _ = write!(line, " · {} commander", table.whose(owner));
        }
        return line;
    }
    let printed = def.and_then(|def| def.faces.get(usize::from(card.card.face)));
    let mut line = format!("{} {}", tag(card.id), card.name);
    let type_line = printed.map_or_else(
        || words::types(card.types, baylee_core::types::SupertypeSet::EMPTY),
        baylee_cards::pool::type_line,
    );
    if let Some(face) = printed {
        let cost = face.mana_cost.to_string();
        if !cost.is_empty() {
            let _ = write!(line, " {cost}");
        }
    }
    let _ = write!(line, " · {type_line}");
    if let Some(stats) = printed.and_then(baylee_cards::pool::stats) {
        let _ = write!(line, " · {stats}");
    }
    if card.commander {
        let _ = write!(line, " · {} commander", table.whose(owner));
    }
    line
}

/// What an emblem says, in the words its source prints. An emblem has the name
/// of its source and no card (CR 114.3), and a card that makes two of them
/// doesn't tell which one this is.
fn emblem_words(object: &PublicObject) -> Option<&'static str> {
    if !baylee_client_core::board::is_emblem(object) {
        return None;
    }
    let source = baylee_cards::decks::by_name(&object.name)?;
    let mut said = baylee_cards::oracle::face(source, 0)?
        .split("emblem with \"")
        .skip(1)
        .filter_map(|rest| rest.split_once('"'));
    let (words, _) = said.next()?;
    said.next().is_none().then_some(words)
}

/// Whose emblem it is and what it says. "You" in it is that player, who need
/// not be the one whose card made it (CR 114.2).
fn emblem_note(table: &Table<'_>, object: &PublicObject) -> Option<String> {
    if !baylee_client_core::board::is_emblem(object) {
        return None;
    }
    let whose = table.whose(object.owner);
    let Some(words) = emblem_words(object) else {
        return Some(format!("{whose} emblem"));
    };
    Some(if object.owner == table.me() {
        format!("{whose} emblem: \"{words}\"")
    } else {
        let player = table.player(object.owner);
        format!("{whose} emblem, \"you\" in it is {player}: \"{words}\"")
    })
}

/// Graveyards, exile, the command zone, and cards being looked at.
fn zones(table: &Table<'_>, priority: bool, out: &mut String) {
    let view = table.view;
    for (seat, cards) in view.graveyards.iter().enumerate() {
        if cards.is_empty() {
            continue;
        }
        let p = PlayerId::new(u8::try_from(seat).unwrap_or(u8::MAX));
        let title = capitalised(&format!("{} graveyard", table.whose(p)));
        zone_line(table, &title, cards, ZONE_NAMES, out);
    }
    for (seat, cards) in view.exile.iter().enumerate() {
        if cards.is_empty() {
            continue;
        }
        let p = PlayerId::new(u8::try_from(seat).unwrap_or(u8::MAX));
        let title = format!("Exiled cards {} owns", table.player(p)).replace("you owns", "you own");
        zone_line(table, &title, cards, ZONE_NAMES, out);
    }
    for (seat, cards) in view.command.iter().enumerate() {
        if cards.is_empty() {
            continue;
        }
        let p = PlayerId::new(u8::try_from(seat).unwrap_or(u8::MAX));
        let title = capitalised(&format!("{} command zone", table.whose(p)));
        zone_line(table, &title, cards, ZONE_NAMES, out);
    }
    if !view.looking_at.is_empty() {
        zone_line(
            table,
            if view.looking_at.iter().all(|it| view.casting == Some(it.id)) {
                "You are casting from outside the game"
            } else if priority {
                "Outside the game, for you to play now"
            } else {
                "You are looking at"
            },
            &view.looking_at,
            view.looking_at.len(),
            out,
        );
    }
    if !view.library_tops.is_empty() {
        zone_line(
            table,
            "Known top of a library",
            &view.library_tops,
            ZONE_NAMES,
            out,
        );
    }
}

/// One zone on one line, newest last: "Your graveyard (3): Shock #12, …".
fn zone_line(
    table: &Table<'_>,
    title: &str,
    cards: &[PublicObject],
    max_names: usize,
    out: &mut String,
) {
    let older = cards.len().saturating_sub(max_names);
    let mut named: Vec<String> = cards[older..]
        .iter()
        .map(|object| {
            let mut name = format!("{} {}", object_name(object), tag(object.id));
            let mut notes = Vec::new();
            if let Some(cost) = object.flashback {
                notes.push(flashback_note(object.card, cost));
            }
            if object.suspended {
                let time = object.counter_count(baylee_view::CounterKind::Time);
                notes.push(format!(
                    "suspended, {}",
                    words::count(usize::from(time), "time counter")
                ));
            }
            if object.plotted {
                notes.push("plotted".to_string());
            }
            if object.warped {
                notes.push("warped".to_string());
            }
            if object.commander {
                notes.push(format!("{} commander", table.whose(object.owner)));
            }
            notes.extend(emblem_note(table, object));
            if !notes.is_empty() {
                let _ = write!(name, " ({})", notes.join(", "));
            }
            name
        })
        .collect();
    if older > 0 {
        named.insert(0, format!("{older} older"));
    }
    let _ = writeln!(out, "{title} ({}): {}", cards.len(), named.join(", "));
}

/// How a card's flashback cost is written in short zone and menu notes.
///
/// A pure mana flashback prints as `"flashback {1}{R}"`, while a zero-mana or
/// compound flashback (`Lava Dart`: `"Flashback—Sacrifice a Mountain."`) reads
/// the printed `"Flashback..."` clause from the face's Oracle text so it never
/// degrades to `"flashback {0}"`.
pub(super) fn flashback_note(
    card: Option<baylee_view::CardIdentity>,
    cost: baylee_core::mana::ManaCost,
) -> String {
    if let Some(id) = card
        && let Some(face) =
            baylee_cards::by_index(id.index).and_then(|def| def.faces.get(usize::from(id.face)))
        && (cost == baylee_core::mana::ManaCost::ZERO || !face.flashback_parts.is_empty())
        && let Some(oracle) = baylee_cards::oracle::face(id.index, usize::from(id.face))
        && let Some(line) = oracle
            .lines()
            .find(|line| line.trim_start().starts_with("Flashback"))
    {
        let clause = line.split_once(" (").map_or(line, |(head, _)| head).trim();
        let clause = clause.strip_suffix('.').unwrap_or(clause);
        if let Some(rest) = clause.strip_prefix("Flashback") {
            return format!("flashback{rest}");
        }
    }
    format!("flashback {cost}")
}

fn combat(table: &Table<'_>, out: &mut String) {
    let combat = &table.view.combat;
    if !combat.is_active() {
        return;
    }
    out.push_str("Combat:\n");
    for attack in &combat.attackers {
        let blockers: Vec<String> = combat
            .blockers_of(attack.creature)
            .map(|id| table.named(id))
            .collect();
        // "Not blocked" only once blocks are declared: before that it reads
        // as a fact about a block nobody has chosen yet.
        let declared = matches!(
            table.view.step,
            Step::CombatDamageFirst | Step::CombatDamage | Step::CombatEnd
        );
        let state = if !blockers.is_empty() {
            format!(" · blocked by {}", blockers.join(", "))
        } else if attack.blocked {
            " · blocked".into()
        } else if declared {
            " · not blocked".into()
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "  {} attacks {}{state}",
            table.named(attack.creature),
            defender(table, attack.defending)
        );
    }
}
