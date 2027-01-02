//! One line of a list (§7): a pool row, a deck row, a deck section's
//! heading. Every cell is one line, cut and never wrapped, inside a row of a
//! fixed height that clips — so the row's height is the pitch whatever its
//! words are, and two rows can never overlap (§10 #6).

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::lobby::print_mark;
use baylee_client_core::deckbuilder::PoolCard;

mod deck;
mod import;
pub(crate) mod pool;
pub(super) mod quantity;
pub(crate) use deck::{card_ink, check_mark, deck_row};
pub(crate) use import::{import_found, import_head, import_row};
pub(crate) use pool::{pool_compact_row, pool_grid_row, pool_row_at};

/// A pool row's place in the shown results, for the cursor's highlight.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct PoolRowAt(pub(crate) usize);

/// A deck row's place in the drawn list, for the cursor's highlight, and the
/// ground it goes back to.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct DeckRowAt(pub(crate) usize, pub(crate) Color);

/// The count badge on a pool row: how many of this card the deck holds,
/// kept by `virtual_rows::in_deck` without redrawing the row.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct InDeck(pub(crate) usize);

/// Adventure has finite stock even for basic lands.
pub(super) fn available(deck: &DeckBuilder, slot: usize) -> Option<u16> {
    if !deck.adventure() {
        return None;
    }
    let card = deck.card(slot)?;
    deck.limited()?.stock.get(&card.index).map(|h| h.copies)
}

pub(super) fn add_limit(deck: &DeckBuilder, slot: usize) -> Option<Phrase> {
    if !deck.adventure() || deck.can_add(slot, Zone::Main) {
        return None;
    }
    Some(if deck.fixed_commander(slot) {
        Phrase::ExpeditionBuilderFixedCommander
    } else if available(deck, slot).is_some_and(|owned| deck.count_of(slot, Zone::Main) >= owned) {
        Phrase::WorldDeckLimit
    } else if deck.expedition_copy_limit(slot) {
        Phrase::ExpeditionBuilderCopyBudgetFull
    } else if deck.expedition() {
        Phrase::ExpeditionBuilderFull
    } else {
        Phrase::WorldDeckGuide
    })
}

/// The ground a row rests at.
pub(crate) const ROW_GROUND: Color = Color::srgba(1.0, 1.0, 1.0, 0.03);
/// The ground a row is lit to under the pointer.
pub(crate) const ROW_HOT: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);

/// The grounds of a deck's row, at rest and under the pointer: a red breath
/// behind a card no game takes, so that the row is found down a long list.
pub(super) fn row_ground(card: &PoolCard) -> (Color, Color) {
    if card.plays() {
        (ROW_GROUND, ROW_HOT)
    } else {
        (
            tokens::MISSING.with_alpha(0.14),
            tokens::MISSING.with_alpha(0.24),
        )
    }
}

/// A pool row's second line: type line · P/T · first keyword — never rules
/// text (§7: the Huntmaster reads `Creature — Human Werewolf // Creature —
/// Werewolf · 2/2 // 4/4 · Transform`).
#[must_use]
pub(crate) fn subline(card: &PoolCard) -> String {
    let mut parts = vec![card.type_line.clone()];
    if let Some(stats) = card.stats.as_ref().filter(|s| !s.is_empty()) {
        parts.push(stats.clone());
    }
    if let Some(keyword) = first_keyword(card) {
        parts.push(keyword);
    }
    parts.join(" \u{b7} ")
}

/// The card's first keyword, read off its front face's keyword lines in the
/// card's own words (the gateway's, else the compiled English Oracle): the
/// row stands for the face it is filed under, so a Huntmaster does not read
/// as its back face's Trample.
fn first_keyword(card: &PoolCard) -> Option<String> {
    let oracle: String = if card.oracle_text.is_empty() {
        baylee_cards::generated_oracle::ORACLE
            .get(card.index as usize)
            .and_then(|faces| faces.first())
            .map_or_else(String::new, |face| (*face).to_owned())
    } else {
        card.oracle_text
            .split("\n//")
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    baylee_client_core::textface::keyword_chips(oracle.lines())
        .into_iter()
        .next()
}

/// The row frame every list line stands in: absolute at its top, its own
/// height, clipping.
fn frame(kit: Kit, top: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: px_fixed(top),
        left: px_fixed(0.0),
        width: Val::Percent(100.0),
        height: px_fixed(height),
        align_items: AlignItems::Center,
        column_gap: kit.m.px(10.0),
        padding: UiRect::axes(kit.m.px(6.0), px_fixed(0.0)),
        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
        overflow: Overflow::clip(),
        ..default()
    }
}

/// A card's print at a height, at its own aspect.
fn print(commands: &mut Commands, hover: &crate::lobby::HoverCard, height: f32) -> Entity {
    let thumb = crate::lobby::thumbnails::spawn(commands, hover);
    commands.entity(thumb).insert(Node {
        width: px_fixed((height * 5.0 / 7.0).round()),
        height: px_fixed(height.round()),
        flex_shrink: 0.0,
        border_radius: BorderRadius::all(px_fixed(4.0)),
        ..default()
    });
    thumb
}

/// A section's heading (shared by deck sections and pool type sections):
/// its caret, its name and count; a press folds it or opens it again.
#[allow(clippy::too_many_arguments)]
fn spawn_section_head(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    key: SectionKey,
    cards: u32,
    folded: bool,
    top: f32,
    height: f32,
    press: BuildPress,
) -> Entity {
    let m = kit.m;
    let row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(top),
                left: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: px_fixed(height),
                align_items: AlignItems::Center,
                column_gap: m.px(6.0),
                padding: UiRect::axes(m.px(4.0), px_fixed(0.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Press::Build(press),
        ))
        .id();
    let caret = glyph(
        commands,
        kit,
        if folded { mark::FOLDED } else { mark::OPEN },
        m.small * 0.9,
        tokens::MUTED,
    );
    let name = caption(
        commands,
        kit,
        &format!("{} \u{b7} {cards}", key.heading(lang)),
    );
    commands.entity(row).add_children(&[caret, name]);
    row
}

/// A deck section's heading: its caret, its name and count; a press folds
/// it or opens it again.
#[allow(clippy::too_many_arguments)] // one heading: where, which, and what it says
pub(crate) fn section_head(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    key: SectionKey,
    cards: u32,
    folded: bool,
    top: f32,
    height: f32,
) -> Entity {
    spawn_section_head(
        commands,
        kit,
        lang,
        key,
        cards,
        folded,
        top,
        height,
        BuildPress::ToggleSection(key),
    )
}

/// A pool section's heading when the pool is grouped by card type.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pool_section_head(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    key: SectionKey,
    cards: u32,
    folded: bool,
    top: f32,
    height: f32,
) -> Entity {
    spawn_section_head(
        commands,
        kit,
        lang,
        key,
        cards,
        folded,
        top,
        height,
        BuildPress::TogglePoolSection(key),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shellkit::{ShellMetrics, TextSize, Viewport};

    #[test]
    fn pool_and_deck_rows_keep_space_between_complete_mana_symbols() {
        let mut world = World::new();
        let fonts = crate::hud::UiFonts::default();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1600.0, 900.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.lobby.builder_mut().set_pool(
            vec![PoolCard {
                name: "Mana spacing fixture".into(),
                mana_cost: "{1}{W/U}{G/P}".into(),
                oracle_text: "Fixture".into(),
                ..PoolCard::default()
            }],
            true,
        );
        assert!(state.lobby.builder_mut().add(0, Zone::Main));
        let mut commands = world.commands();
        let pool = pool_row_at(&mut commands, kit, &state, None, 0, 0, 0.0, 72.0).unwrap();
        let deck = deck_row(
            &mut commands,
            kit,
            &state,
            None,
            Zone::Main,
            0,
            0,
            0.0,
            72.0,
        )
        .unwrap();
        world.flush();
        for row in [pool, deck] {
            let cost = world
                .get::<Children>(row)
                .unwrap()
                .iter()
                .find(|child| {
                    world.get::<Children>(*child).is_some_and(|pips| {
                        pips.len() == 3
                            && pips.iter().all(|pip| {
                                world.get::<Node>(pip).is_some_and(|node| {
                                    matches!(node.width, Val::Px(side) if side > 0.0)
                                        && node.width == node.height
                                })
                            })
                    })
                })
                .expect("generic, hybrid and Phyrexian remain three complete pips");
            let node = world.get::<Node>(cost).unwrap();
            assert!(
                matches!(node.column_gap, Val::Px(gap) if (1.0..4.0).contains(&gap)),
                "rows must preserve the mana renderer's small scaled gap"
            );
        }
    }
}
