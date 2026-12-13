//! The change-deck dialog on the Play screen.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::surfaces::SheetWidth;

/// The deck picker (Change deck): the shelf's tiles, one press chooses.
#[allow(clippy::too_many_lines)] // one sheet, drawn top to bottom
pub(super) fn picker(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let bar = crate::lobby::deck_picker::toolbar(commands, kit, state, lang, None, true);
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                grid_template_columns: vec![RepeatedGridTrack::minmax(
                    GridTrackRepetition::AutoFill,
                    MinTrackSizingFunction::Px(kit.m.scaled(260.0)),
                    MaxTrackSizingFunction::Fraction(1.0),
                )],
                column_gap: px_fixed(kit.m.gap),
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let shown = crate::lobby::deck_picker::filter_and_sort(
        lobby.decks(),
        lobby.staged_delete(),
        None,
        lobby.field(Field::DeckSearch),
        &state.deck_picker,
    );
    for (walked, index) in shown.into_iter().enumerate() {
        let deck = &lobby.decks()[index];
        let chosen = lobby.selected() == Some(index);
        let tile = crate::lobby::deck_picker::deck_tile(
            commands,
            kit,
            lang,
            deck,
            crate::lobby::deck_picker::TileConfig {
                selected: chosen,
                enabled: true,
                press: Press::Play(PlayPress::PickDeck(index)),
                disabled_hint: None,
                rank_badge: None,
                extra_badge: None,
                compact: false,
            },
        );
        orders::item(commands, tile, &orders::PICKER, "tiles", walked);
        commands.entity(grid).add_child(tile);
    }
    let mut sheet_body = vec![bar, grid];
    let house = &lobby.library().house;
    if !house.is_empty() {
        let head = parts::caption(commands, kit, Phrase::ShellHouseDecks.text(lang));
        let house_grid = commands
            .spawn((
                Node {
                    display: Display::Grid,
                    grid_template_columns: vec![RepeatedGridTrack::minmax(
                        GridTrackRepetition::AutoFill,
                        MinTrackSizingFunction::Px(kit.m.scaled(240.0)),
                        MaxTrackSizingFunction::Fraction(1.0),
                    )],
                    column_gap: px_fixed(kit.m.gap),
                    row_gap: px_fixed(kit.m.gap),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (h_idx, deck) in house.iter().enumerate() {
            let tile = commands
                .spawn((
                    Role::Tile,
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: kit.m.px(4.0),
                        align_items: AlignItems::Stretch,
                        padding: UiRect::all(px_fixed(kit.m.scaled(8.0))),
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BorderColor::all(tokens::BORDER),
                    parts::identity_gradient(&deck.identity),
                    surfaces::elevation_control(),
                    Press::Decks(crate::lobby::decks::DecksPress::AddAndUse(h_idx)),
                    crate::ambience::Feel::new(Color::NONE),
                    crate::ambience::FeelShadow,
                ))
                .id();
            let art = deck.art();
            let format = shelf::format_label(lang, &deck.format);
            picker_tile_body(
                commands,
                kit,
                lang,
                tile,
                art.as_ref(),
                (&deck.name, &format, None),
            );
            commands.entity(house_grid).add_child(tile);
        }
        sheet_body.push(head);
        sheet_body.push(house_grid);
    }
    let cancel = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Play(PlayPress::CloseSheet),
    );
    // A shelf of decks can run past the sheet: the wheel moves it and a bar
    // says so (report 30.10.2026: neither did).
    let surface = surfaces::sheet_box_listed(
        commands,
        kit,
        SheetWidth::Medium,
        Phrase::PlayChangeDeck.text(lang),
        &sheet_body,
        &[cancel],
        (
            Scrollable(List::DeckPicker),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::DeckPicker))),
        ),
    );
    orders::stop(commands, cancel, &orders::PICKER, "cancel");
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Play(PlayPress::CloseSheet));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);
}

/// Fills one Change-deck tile: artwork beside the eliding title/format lines,
/// with the artist credit on its own full-width line underneath so a long
/// artist name never pushes the format label outside the tile's border.
fn picker_tile_body(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    tile: Entity,
    art: Option<&shelf::DeckArt>,
    (name, format, blocked): (&str, &str, Option<&str>),
) {
    let top = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(art) = art {
        let picture = parts::art_picture(commands, kit, art, 74.0);
        commands.entity(top).add_child(picture);
    }
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let line_node = || Node {
        min_width: px_fixed(0.0),
        flex_shrink: 1.0,
        ..default()
    };
    let name_node = parts::line(commands, kit, name, kit.m.text, tokens::INK);
    commands.entity(name_node).insert((
        line_node(),
        TextLayout::no_wrap(),
        crate::buildui::ElideText::new(name),
    ));
    let format_node = parts::line(commands, kit, format, kit.m.small, tokens::MUTED);
    commands.entity(format_node).insert((
        line_node(),
        TextLayout::no_wrap(),
        crate::buildui::ElideText::new(format),
    ));
    commands
        .entity(words)
        .add_children(&[name_node, format_node]);
    if let Some(said) = blocked {
        let blocked_node = parts::line(commands, kit, said, kit.m.small, tokens::DANGER);
        commands.entity(blocked_node).insert((
            line_node(),
            TextLayout::no_wrap(),
            crate::buildui::ElideText::new(said),
        ));
        commands.entity(words).add_child(blocked_node);
    }
    commands.entity(top).add_child(words);
    commands.entity(tile).add_child(top);
    if let Some(art) = art {
        let credit = parts::art_credit(commands, kit, lang, art);
        commands.entity(tile).add_child(credit);
    }
}
