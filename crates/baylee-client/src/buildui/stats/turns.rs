#[allow(clippy::wildcard_imports)] // The builder's dashboard vocabulary.
use super::*;

pub(super) fn draw(commands: &mut Commands, env: &Env, library: LibraryStatistics) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    // The chosen turn counts the opening seven and one draw on each later
    // turn, on the play. A land drawn is not necessarily a land played.
    let turn = env.ui().stats_turn.clamp(1, 10);
    let draws = u32::from(turn) + 6;
    let chance = deck
        .missing()
        .is_empty()
        .then(|| library.lands_at_least(draws, u32::from(turn)))
        .flatten();
    let title = caption(commands, kit, Phrase::BuildAnalysisTitle.text(lang));
    let turns = turn_picker(commands, env, turn);
    let shown = chance.map_or_else(
        || "—".to_owned(),
        |p| {
            Phrase::BuildAnalysisChance
                .fill(lang, &[&turn.to_string(), &format!("{:.1}", p * 100.0)])
        },
    );
    let result = wrapping(commands, kit, &shown, m.text, tokens::ACCENT);
    let note = wrapping(
        commands,
        kit,
        Phrase::BuildAnalysisAssumption.text(lang),
        m.small,
        tokens::MUTED,
    );
    let mut analysis_items = vec![title, turns, result];
    if let Some(probability) = chance {
        let track = bars::horizontal(
            commands,
            kit,
            bars::Series::Turn,
            probability as f32,
            tokens::ACCENT,
        );
        analysis_items.push(track);
        analysis_items.extend(source_odds(commands, env, library, draws));
    }
    analysis_items.push(note);
    if chance.is_some_and(|p| p < 0.5) {
        analysis_items.push(wrapping(
            commands,
            kit,
            Phrase::BuildAnalysisLowOdds.text(lang),
            m.small,
            tokens::GOLD,
        ));
    }
    let variants = env.prefs.variants_for_deck(deck.editing().unwrap_or("new"));
    if !variants.is_empty() {
        analysis_items.push(caption(
            commands,
            kit,
            Phrase::BuildAnalysisCompare.text(lang),
        ));
        for variant in variants {
            let text = deck
                .variant_library_statistics(variant)
                .and_then(|v| {
                    let p = v.lands_at_least(draws, u32::from(turn))?;
                    Some(Phrase::BuildAnalysisVariant.fill(
                        lang,
                        &[
                            &variant.label,
                            &v.lands.to_string(),
                            &v.cards.to_string(),
                            &format!("{:.0}", p * 100.0),
                        ],
                    ))
                })
                .unwrap_or_else(|| Phrase::BuildAnalysisUnavailable.fill(lang, &[&variant.label]));
            analysis_items.push(wrapping(commands, kit, &text, m.small, tokens::INK));
        }
    }
    stat_card(commands, kit, &analysis_items)
}

fn turn_picker(commands: &mut Commands, env: &Env, turn: u8) -> Entity {
    let kit = env.kit;
    let gap = kit.m.px(4.0);
    let turns = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: gap,
                row_gap: gap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for selected in 1_u8..=10 {
        let on = turn == selected;
        let chip = controls::chip(
            commands,
            kit,
            &selected.to_string(),
            on,
            None,
            false,
            (
                Press::Build(BuildPress::StatsTurn(selected)),
                Stop::item(scope(env), "stats-turn", selected - 1),
                Current(on),
            ),
        );
        commands.entity(turns).add_child(chip);
    }
    turns
}

fn source_odds(
    commands: &mut Commands,
    env: &Env,
    library: LibraryStatistics,
    draws: u32,
) -> Vec<Entity> {
    let Some(odds) = library.source_odds(draws) else {
        return Vec::new();
    };
    let kit = env.kit;
    let deck = env.deck();
    let (pips, leader) = (deck.pips(), deck.leader_pips());
    let mut items = Vec::new();
    for (at, colour) in "WUBRG".chars().enumerate() {
        if library.sources[at] == 0 && pips[at] == 0 && leader[at] == 0 {
            continue;
        }
        if items.is_empty() {
            items.push(wrapping(
                commands,
                kit,
                Phrase::AdvisorSourceOdds.text(env.lang()),
                kit.m.small,
                tokens::MUTED,
            ));
        }
        let symbol = crate::manaui::spawn_identity(
            commands,
            kit.fonts,
            &colour.to_string(),
            kit.m.scaled(16.0),
            px_fixed(0.0),
        );
        let chart = bars::horizontal(
            commands,
            kit,
            bars::Series::Source(at),
            odds[at] as f32,
            mana_tone(colour),
        );
        let number = cell(
            commands,
            kit,
            &format!("{:.1}%", odds[at] * 100.0),
            kit.m.small,
            tokens::INK,
            true,
        );
        let width = kit.m.px(66.0);
        commands
            .entity(number)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.width = width;
                node.flex_shrink = 0.0;
                node.justify_content = JustifyContent::FlexEnd;
            });
        items.push(line(commands, kit, &[symbol, chart, number]));
    }
    items
}
