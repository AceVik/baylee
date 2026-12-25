//! The Stats tab (§7): KPI overview cards (average mana value, land share,
//! instant-speed interaction, Central play/win record & achievement rank),
//! interactive mana curve, colour pips vs. mana sources, card type and rarity
//! breakdowns, hypergeometric opening-hand odds, and the 7-card sample hand
//! simulator.

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::shellkit::focus::Current;
use crate::shellkit::{surfaces, text::wrapping};
use baylee_client_core::deckbuilder::statistics::LibraryStatistics;
use baylee_client_core::deckbuilder::{Rarity, STAT_GROUPS};

mod advisor;
mod bars;
mod curve;
mod lab;
mod mana;
mod observed;
mod overview;
mod sample;
mod turns;
mod types;

pub(crate) use bars::install;

/// On a phone the same controls live in the modal sheet's focus order.
fn scope(env: &Env) -> &'static str {
    if env.ui().stats_sheet {
        BUILDER_SHEET
    } else {
        BUILDER
    }
}

/// Wraps a statistics section in a styled elevated card.
fn stat_card(commands: &mut Commands, kit: Kit, children: &[Entity]) -> Entity {
    let m = kit.m;
    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(6.0),
                padding: UiRect::all(m.px(10.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.42)),
            BorderColor::all(tokens::BORDER.with_alpha(0.75)),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_children(children);
    card
}

/// The numbers, as one column of rich cards.
pub(crate) fn draw(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let column = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                flex_shrink: 0.0,
                padding: UiRect::bottom(m.px(8.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let counts = deck.library_counts();
    if counts.main == 0 {
        let said = crate::shellkit::states::empty(
            commands,
            kit,
            crate::hud::glyph::LIBRARY,
            Phrase::BuildStatsEmpty.text(lang),
            None,
        );
        commands.entity(column).add_child(said);
        return column;
    }

    // Full-width deck makeup line at the top of Stats (kept out of the tab
    // strip so switching tabs never changes the header height).
    let mut makeup_text = Phrase::DeckMakeup.fill(
        lang,
        &[
            &counts.lands.to_string(),
            &counts.creatures.to_string(),
            &counts.spells.to_string(),
        ],
    );
    // Every number below is of the cards beside the commander, as the deck
    // list's own headings are and as an opening hand is drawn.
    if !deck.commanders().is_empty() {
        makeup_text.push_str(" \u{b7} ");
        makeup_text.push_str(Phrase::BuildStatsBesideCommander.text(lang));
    }
    let makeup = commands
        .spawn((
            Text::new(makeup_text),
            tf(kit.fonts, m.small),
            TextColor(tokens::MUTED),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordBoundary),
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(column).add_child(makeup);

    let library = deck.library_statistics();
    let (kpi, rarities) = overview::draw(commands, env);
    commands.entity(column).add_child(kpi);
    if let Some(roles) = advisor::panel(commands, env, library) {
        commands.entity(column).add_child(roles);
    }
    if !deck.adventure()
        && let Some(experiment) = lab::draw(commands, env, library)
    {
        commands.entity(column).add_child(experiment);
    }
    let curve = curve::draw(commands, env);
    commands.entity(column).add_child(curve);
    if let Some(mana) = mana::draw(commands, env, library.sources) {
        commands.entity(column).add_child(mana);
    }
    let odds = turns::draw(commands, env, library);
    commands.entity(column).add_child(odds);
    if !deck.adventure()
        && let Some(report) = observed::draw(commands, env)
    {
        commands.entity(column).add_child(report);
    }
    let groups = types::draw(commands, env, rarities);
    let sample = sample::draw(commands, env, library);
    commands.entity(column).add_children(&[groups, sample]);
    column
}
