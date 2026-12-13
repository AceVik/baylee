//! An explicit simulation request, kept separate from observed games.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::deckbuilder::{
    MAX_DECK_CARDS,
    goldfish::{Goldfish, Link, RUNS},
};

pub(super) fn draw(
    commands: &mut Commands,
    env: &Env,
    library: LibraryStatistics,
) -> Option<Entity> {
    let deck = env.deck();
    if !(10..=MAX_DECK_CARDS).contains(&library.cards) || !deck.missing().is_empty() {
        return None;
    }
    let kit = env.kit;
    let lang = env.lang();
    let policy = wrapping(
        commands,
        kit,
        Phrase::LabPolicy.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    let sim = &env.ui().hand_sim;
    let Some(study) = sim.goldfish.as_ref().filter(|_| sim.valid(deck)) else {
        let run = controls::button_with_icon(
            commands,
            kit,
            crate::hud::glyph::LIBRARY,
            Phrase::LabRun.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (
                Press::Build(BuildPress::SampleStatistics),
                Stop::new(scope(env), "goldfish"),
            ),
        );
        return Some(stat_card(commands, kit, &[run, policy]));
    };
    let mut items = vec![wrapping(
        commands,
        kit,
        Phrase::LabKeep.text(lang),
        kit.m.text,
        tokens::INK,
    )];
    for (i, &count) in study.kept.iter().enumerate() {
        let size = cell(
            commands,
            kit,
            &(7 - i).to_string(),
            kit.m.small,
            tokens::INK,
            true,
        );
        let (bar, value) = rate(commands, kit, bars::Series::Keep(i), count, tokens::GOLD);
        items.push(line(commands, kit, &[size, bar, value]));
    }
    items.push(wrapping(
        commands,
        kit,
        Phrase::LabCycle.text(lang),
        kit.m.text,
        tokens::INK,
    ));
    for (i, (&land, &spell)) in study.drops.iter().zip(&study.paid).enumerate() {
        let turn = cell(
            commands,
            kit,
            &(i + 1).to_string(),
            kit.m.small,
            tokens::INK,
            true,
        );
        let (left, drops) = rate(commands, kit, bars::Series::Drop(i), land, tokens::GOLD);
        let (right, pays) = rate(commands, kit, bars::Series::Paid(i), spell, tokens::ACCENT);
        items.push(line(commands, kit, &[turn, left, drops, right, pays]));
    }
    items.push(policy);
    diagnostics(commands, env, study, &mut items);
    Some(stat_card(commands, kit, &items))
}

fn rate(
    commands: &mut Commands,
    kit: Kit,
    key: bars::Series,
    count: u32,
    color: Color,
) -> (Entity, Entity) {
    let share = count as f32 / RUNS as f32;
    let bar = bars::horizontal(commands, kit, key, share, color);
    let value = cell(
        commands,
        kit,
        &format!("{:.1}%", share * 100.0),
        kit.m.small,
        color,
        true,
    );
    let width = kit.m.px(58.0);
    commands
        .entity(value)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.width = width;
            n.flex_shrink = 0.0;
            n.justify_content = JustifyContent::FlexEnd;
        });
    (bar, value)
}

fn diagnostics(commands: &mut Commands, env: &Env, study: &Goldfish, items: &mut Vec<Entity>) {
    let kit = env.kit;
    let lang = env.lang();
    let mut index = 0_u8;
    let mut button = |commands: &mut Commands, slot, detail: &str| {
        let stop = Stop::item(scope(env), "lab-card", index);
        index += 1;
        card_link(commands, env, slot, detail, stop)
    };
    for (title, count, examples) in [
        (Phrase::LabDelayed, study.slow, &study.sources[0][..]),
        (Phrase::LabNoTap, study.uncertain, &study.sources[1][..]),
        (Phrase::LabNoCost, study.skipped, &[][..]),
    ] {
        if count == 0 {
            continue;
        }
        let text = format!("{} · {count}", title.text(lang));
        items.push(wrapping(commands, kit, &text, kit.m.small, tokens::GOLD));
        for &slot in examples {
            items.push(button(commands, slot, ""));
        }
    }
    if !study.blocked.is_empty() {
        items.push(wrapping(
            commands,
            kit,
            Phrase::LabColor.text(lang),
            kit.m.small,
            tokens::GOLD,
        ));
        for card in &study.blocked {
            let text = format!("{} / {}", card.blocked, card.attempts);
            items.push(button(commands, card.slot, &text));
        }
    }
    let links = &study.connections;
    if !links.missing.is_empty() {
        items.push(wrapping(
            commands,
            kit,
            Phrase::LabUnpaired.text(lang),
            kit.m.small,
            tokens::GOLD,
        ));
        for &slot in &links.missing {
            items.push(button(commands, slot, ""));
        }
    }
    if !links.pairs.is_empty() {
        items.push(wrapping(
            commands,
            kit,
            Phrase::LabPairs.text(lang),
            kit.m.text,
            tokens::ACCENT,
        ));
        for &(reason, first, second) in &links.pairs {
            let label = match reason {
                Link::Named => Phrase::LabNamed,
                Link::Sacrifice => Phrase::LabSac,
                Link::Graveyard => Phrase::LabGrave,
                Link::Tokens => Phrase::LabTokens,
            };
            items.push(wrapping(
                commands,
                kit,
                label.text(lang),
                kit.m.small,
                tokens::MUTED,
            ));
            let left = button(commands, first, "");
            let right = button(commands, second, "");
            let plus = words(commands, kit, "+", kit.m.small, tokens::GOLD);
            items.push(line(commands, kit, &[left, plus, right]));
        }
    }
}

/// A localized, clipped card name. Inspects the card without editing it.
pub(super) fn card_link(
    commands: &mut Commands,
    env: &Env,
    slot: usize,
    detail: &str,
    stop: Stop,
) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let Some(card) = env.deck().card(slot) else {
        return words(commands, kit, "—", m.small, tokens::MUTED);
    };
    let name = cell(commands, kit, &card.name, m.small, tokens::INK, true);
    commands.entity(name).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.flex_basis = px_fixed(0.0);
    });
    let mut parts = vec![name];
    if !detail.is_empty() {
        let value = words(commands, kit, detail, m.small, tokens::ACCENT);
        commands
            .entity(value)
            .entry::<Node>()
            .and_modify(|mut n| n.flex_shrink = 0.0);
        parts.push(value);
    }
    let face = line(commands, kit, &parts);
    let tone = tokens::CONTROL.with_alpha(0.58);
    commands.entity(face).insert((
        BackgroundColor(tone),
        crate::ambience::Feel::rising_to(tone, tokens::HOVER),
    ));
    commands
        .entity(face)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.min_height = m.px(30.0);
            n.padding = UiRect::axes(m.px(6.0), m.px(3.0));
            n.border_radius = BorderRadius::all(m.px(5.0));
        });
    let hit = controls::hit(
        commands,
        kit,
        face,
        (
            Press::Build(BuildPress::Inspect(slot)),
            stop,
            crate::lobby::hover_of_card(card),
        ),
    );
    commands.entity(hit).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.flex_basis = Val::Auto;
        n.flex_shrink = 1.0;
        n.min_width = px_fixed(0.0);
    });
    hit
}
