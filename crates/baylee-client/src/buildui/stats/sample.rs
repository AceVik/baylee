#[allow(clippy::wildcard_imports)] // The builder's dashboard vocabulary.
use super::*;

#[allow(clippy::too_many_lines)] // Build the controls in display order.
pub(super) fn draw(commands: &mut Commands, env: &Env, library: LibraryStatistics) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let ui = env.ui();
    let stop = |id| Stop::new(scope(env), id);
    let pop = library.cards;
    let odds = library.opening_odds().filter(|_| deck.missing().is_empty());
    let shown =
        [0, 1, 2].map(|i| odds.map_or_else(|| "—".to_owned(), |p| format!("{:.0}", p[i] * 100.0)));

    let odds_head = wrapping(
        commands,
        kit,
        Phrase::BuildOddsHead.text(lang),
        m.text,
        tokens::INK,
    );
    let odds_text = wrapping(
        commands,
        kit,
        &Phrase::BuildOddsText.fill(lang, &[&shown[0], &shown[1], &shown[2]]),
        m.small,
        tokens::ACCENT,
    );

    let draw = controls::button(
        commands,
        kit,
        Phrase::BuildDrawSeven.text(lang),
        Weight::Primary,
        Live::Yes,
        None,
        (Press::Build(BuildPress::DrawSeven), stop("draw")),
    );
    let note = wrapping(
        commands,
        kit,
        Phrase::BuildDrawNote.text(lang),
        m.small,
        tokens::MUTED,
    );
    let mut sim_items = vec![odds_head];
    if let Some([at_least_two, middle, _]) = odds {
        let groups = [1.0 - at_least_two, middle, (at_least_two - middle).max(0.0)];
        sim_items.push(caption(commands, kit, Phrase::AdvisorLandSplit.text(lang)));
        sim_items.push(land_split(commands, kit, groups));
    }
    sim_items.extend([odds_text, draw, note]);

    let sim = &ui.hand_sim;
    let valid = sim.valid(deck);
    if odds.is_some() && (7..=1_000).contains(&pop) {
        if !(10..=baylee_client_core::deckbuilder::MAX_DECK_CARDS).contains(&pop) {
            let run = controls::button(
                commands,
                kit,
                Phrase::SampleRunStats.text(lang),
                Weight::Secondary,
                Live::Yes,
                None,
                (
                    Press::Build(BuildPress::SampleStatistics),
                    stop("sample-statistics"),
                ),
            );
            sim_items.push(run);
        }
        if valid && let Some(counts) = sim.measured {
            let values = counts
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(" / ");
            sim_items.push(wrapping(
                commands,
                kit,
                &Phrase::SampleStatsResult.fill(lang, &[&values]),
                m.small,
                tokens::INK,
            ));
            sim_items.push(wrapping(
                commands,
                kit,
                Phrase::SampleStatsNote.text(lang),
                m.small,
                tokens::MUTED,
            ));
        }
    }
    if valid && (!sim.hand.is_empty() || sim.kept) {
        let mut actions = Vec::new();
        if sim.kept {
            sim_items.push(cell(
                commands,
                kit,
                &Phrase::SampleKept.fill(lang, &[&sim.remaining().to_string()]),
                m.small,
                tokens::MUTED,
                false,
            ));
            if sim.remaining() > 0 {
                actions.push(controls::button(
                    commands,
                    kit,
                    Phrase::SampleDraw.text(lang),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    (Press::Build(BuildPress::SampleDraw), stop("sample-draw")),
                ));
            }
        } else {
            if sim.mulligans < sim.hand.len() {
                actions.push(controls::button(
                    commands,
                    kit,
                    Phrase::SampleMulligan.text(lang),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    (
                        Press::Build(BuildPress::SampleMulligan),
                        stop("sample-mulligan"),
                    ),
                ));
            }
            if sim.bottom.len() == sim.mulligans {
                actions.push(controls::button(
                    commands,
                    kit,
                    Phrase::SampleKeep.text(lang),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    (Press::Build(BuildPress::SampleKeep), stop("sample-keep")),
                ));
            }
            if sim.mulligans > 0 {
                sim_items.push(wrapping(
                    commands,
                    kit,
                    &Phrase::SampleBottomPrompt.fill(
                        lang,
                        &[&sim.mulligans.to_string(), &sim.bottom.len().to_string()],
                    ),
                    m.small,
                    tokens::INK,
                ));
            }
        }
        if !actions.is_empty() {
            sim_items.push(line(commands, kit, &actions));
        }
        let mut hand_lands = 0_u32;
        let hand = commands
            .spawn((
                crate::buildui::sample_hand::SampleHand,
                Node {
                    width: Val::Percent(100.0),
                    column_gap: m.px(6.0),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: m.px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mut drawn_per_slot = std::collections::BTreeMap::<usize, usize>::new();
        for (index, &slot) in sim.hand.iter().enumerate() {
            let Some(card) = deck.card(slot) else {
                continue;
            };
            if card.is("Land") {
                hand_lands += 1;
            }
            let seen = drawn_per_slot.entry(slot).or_insert(0);
            let copy_index = *seen;
            *seen += 1;
            let print = main_print_for_copy(deck, slot, copy_index);
            let hover = crate::buildui::print_hover(deck, card, print, lang);
            let thumb = crate::lobby::thumbnails::spawn(commands, &hover);
            let height = m.scaled(82.0);
            commands.entity(thumb).insert((
                Node {
                    width: px_fixed((height * 5.0 / 7.0).round()),
                    height: px_fixed(height.round()),
                    flex_shrink: 0.0,
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(4.0)),
                    ..default()
                },
                BorderColor::all(if sim.bottom.contains(&index) {
                    tokens::GOLD
                } else {
                    tokens::BORDER
                }),
                surfaces::elevation_control(),
                crate::ambience::Feel::new(crate::shellkit::tokens::PANEL),
                crate::ambience::FeelShadow,
                hover,
                Pickable::default(),
                Stop::item(
                    scope(env),
                    "sample-card",
                    u8::try_from(index).unwrap_or(u8::MAX),
                ),
                Press::Build(if !sim.kept && sim.mulligans > 0 {
                    BuildPress::SampleBottom(index)
                } else {
                    BuildPress::Inspect(slot)
                }),
            ));
            commands.entity(hand).add_child(thumb);
        }
        let hand_spells = u32::try_from(sim.hand.len())
            .unwrap_or(0)
            .saturating_sub(hand_lands);
        let hand_summary = cell(
            commands,
            kit,
            &Phrase::BuildHandSummary
                .fill(lang, &[&hand_lands.to_string(), &hand_spells.to_string()]),
            m.small * 0.9,
            tokens::GOLD,
            true,
        );
        sim_items.push(hand_summary);
        sim_items.push(hand);
    }
    stat_card(commands, kit, &sim_items)
}

/// Three mutually exclusive opening-hand outcomes. The percentages belong
/// to the columns and are always visible, even if a bar has zero length.
fn land_split(commands: &mut Commands, kit: Kit, groups: [f64; 3]) -> Entity {
    let mut columns = Vec::new();
    for (i, label) in ["0–1", "2–4", "5–7"].into_iter().enumerate() {
        let colour = if i == 1 { tokens::READY } else { tokens::GOLD };
        let title = words(commands, kit, label, kit.m.small, tokens::MUTED);
        let value = cell(
            commands,
            kit,
            &format!("{:.1}%", groups[i] * 100.0),
            kit.m.text,
            colour,
            true,
        );
        let bar = bars::horizontal(
            commands,
            kit,
            bars::Series::Opening(i),
            groups[i] as f32,
            colour,
        );
        let column = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_basis: px_fixed(0.0),
                    flex_grow: 1.0,
                    min_width: px_fixed(0.0),
                    row_gap: kit.m.px(3.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[title, value, bar])
            .id();
        columns.push(column);
    }
    line(commands, kit, &columns)
}

/// The chosen printing for the `copy`-th non-commander copy of `slot` in Main.
fn main_print_for_copy(
    deck: &DeckBuilder,
    slot: usize,
    mut copy: usize,
) -> Option<&baylee_core::deckrow::PrintChoice> {
    let mut skip_commander = usize::from(deck.is_commander(slot));
    let mut fallback = None;
    for entry in deck.entries(Zone::Main) {
        if entry.slot != slot {
            continue;
        }
        fallback = Some(&entry.print);
        let mut available = usize::from(entry.count);
        if skip_commander > 0 {
            let skipped = available.min(skip_commander);
            available -= skipped;
            skip_commander -= skipped;
        }
        if copy < available {
            return Some(&entry.print);
        }
        copy -= available;
    }
    fallback
}
