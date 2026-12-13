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
    let turns = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: m.px(4.0),
                row_gap: m.px(4.0),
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
                Stop::item(BUILDER, "stats-turn", selected - 1),
                Current(on),
            ),
        );
        commands.entity(turns).add_child(chip);
    }
    let shown = chance.map_or_else(|| "—".to_owned(), |p| format!("{:.0}", p * 100.0));
    let result = cell(
        commands,
        kit,
        &Phrase::BuildAnalysisChance.fill(lang, &[&turn.to_string(), &shown]),
        m.small,
        tokens::ACCENT,
        true,
    );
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
        commands
            .entity(track)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_basis = Val::Auto;
                node.flex_grow = 0.0;
                node.width = Val::Percent(100.0);
            });
        analysis_items.push(track);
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
