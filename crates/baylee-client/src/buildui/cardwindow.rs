//! The card window (windows-b6 §A.3): one sheet over the builder for one
//! card, opened through two doors — the row (`Inspect`, focus on the
//! primary) and the picture (`PickPrint` / `PickRowPrint`, focus on the
//! printing strip). It replaced the card sheet and, in the builder, the
//! printing picker: the picture, the text in the player's language, the
//! printing, the counts and what can be done, on one pane.
//!
//! Nothing is drawn on the print (Scryfall image rules): every label of
//! ours stands beside it, the strip's ring outside its thumbnail.

mod counts;
use counts::counts;

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use crate::shellkit::surfaces::{self, SheetWidth};
use baylee_client_core::deckbuilder::{BuildField, Door, Picker, PoolCard};

/// The card window's own Tab order (modal, KEYBOARD §7.7 "card window").
pub(crate) const CARD: &str = "builder-card";

/// The stops, in Tab order.
pub(crate) const CARD_ORDER: TabOrder = TabOrder {
    name: CARD,
    stops: &[
        "flip",
        "printings",
        "set",
        "langs",
        "finishes",
        "any-finish",
        "main",
        "side",
        "commander",
        "sell",
        "close",
        "add-other",
        "add",
    ],
    modal: true,
};

const fn stop(id: &'static str) -> Stop {
    Stop::new(CARD, id)
}

/// The stop a door opens the window on (§1.7: `AutoFocus` by door).
pub(crate) fn first_stop(door: Door) -> &'static str {
    match door {
        Door::Row => "add",
        Door::Picture => "printings",
    }
}

/// The rules text the window shows, and whether it is the compiled English
/// Oracle standing in for the player's language (§A.3 "the text chain"):
/// the pool's text (the catalog's, or the Scryfall door's once it answered)
/// first, then the compiled Oracle, which is always there, offline too.
/// Never blank: a card with no text at all says so.
pub(crate) fn rules_text(card: &PoolCard, lang: Lang) -> (String, bool) {
    if !card.oracle_text.trim().is_empty() {
        return (card.oracle_text.clone(), false);
    }
    let compiled = baylee_cards::generated_oracle::ORACLE
        .get(card.index as usize)
        .map_or_default(|faces| faces.join("\n\n"));
    if compiled.trim().is_empty() {
        return (Phrase::NoRulesText.text(lang).to_string(), false);
    }
    (compiled, lang != Lang::En)
}

/// What the window is drawn from; a change to any of it is a redraw.
#[derive(Clone, PartialEq)]
pub(crate) struct WindowKey {
    picker: Picker,
    held: (u16, u16),
    commander: bool,
    fav: (bool, bool),
    card: Option<(String, String, String)>,
    back: bool,
    lang: Lang,
    set: String,
    sell: crate::buildui::TowerSellStatus,
}

/// The window's key, or `None` while it is shut.
pub(crate) fn key(env: &Env) -> Option<WindowKey> {
    let deck = env.deck();
    let picker = deck.picker()?;
    let slot = picker.slot();
    let deck_key = deck.editing().unwrap_or("new");
    let fav = deck.card(slot).map_or((false, false), |c| {
        (
            env.prefs.deck_card_favourite(deck_key, &c.english_name),
            env.prefs.card_favourite(&c.english_name),
        )
    });
    Some(WindowKey {
        picker: picker.clone(),
        held: (
            deck.count_of(slot, Zone::Main),
            deck.count_of(slot, Zone::Side),
        ),
        commander: deck.is_commander(slot),
        fav,
        card: deck
            .card(slot)
            .map(|c| (c.name.clone(), c.type_line.clone(), c.oracle_text.clone())),
        back: env.ui().window_back,
        lang: env.lang(),
        set: deck.buffer(BuildField::PickerSet).text().to_string(),
        sell: crate::buildui::tower_sell_status(env.state, slot),
    })
}

/// The window over its scrim.
#[allow(clippy::too_many_lines)] // one window, read top to bottom
pub(crate) fn window(
    commands: &mut Commands,
    env: &Env,
    assets: Option<&AssetServer>,
    cards: Option<&mut UiCards<'_>>,
) -> Option<Entity> {
    let env = &env.card_controls();
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let deck = env.deck();
    let picker = deck.picker()?;
    let slot = picker.slot();
    let card = deck.card(slot)?;
    let phone = m.frame == Frame::Phone;
    let print_w = if phone { 186.0 } else { 308.0 };

    // ---- the left column: the print, Flip, the strip, the set field
    let left = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                width: px_fixed(print_w),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let print = picture(commands, env, picker, card, print_w, assets, cards);
    commands.entity(left).add_child(print);
    let two_faced = picker
        .current()
        .is_some_and(baylee_client_core::deckbuilder::Printing::has_back_image);
    if two_faced {
        let flip = controls::button(
            commands,
            kit,
            Phrase::CardFlip.text(lang),
            Weight::Secondary,
            Live::Yes,
            (!m.touch()).then_some("F"),
            (Press::Build(BuildPress::WindowFlip), stop("flip")),
        );
        commands.entity(left).add_child(flip);
    }
    if deck.limited().is_none() {
        let strip = strip(commands, env, picker);
        commands.entity(left).add_child(strip);
    }
    if !deck.adventure() && picker.from_catalog() && picker.sets().len() > 1 {
        let sets = super::print_picker::set_search(
            commands,
            kit.fonts,
            env.lobby_metrics(),
            lang,
            deck,
            picker,
        );
        commands.entity(sets).insert(stop("set"));
        commands.entity(left).add_child(sets);
    }

    // ---- the right column: oracle card, printing & finish card, deck & favourites card
    let right = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: m.px(10.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // First of all: nothing else about the card matters as much.
    if let Some(why) = card.waiting() {
        let replaced = deck.limited().is_none() && deck.copies_everywhere(slot) > 0;
        let said = waiting_panel(commands, kit, card, why, replaced.then_some(slot));
        commands.entity(right).add_child(said);
    }

    let oracle_box = oracle(commands, kit, card);
    commands.entity(right).add_child(oracle_box);

    if deck.limited().is_none() {
        let printing = printing(commands, env, picker);
        commands.entity(right).add_child(printing);
    }

    let deck_box = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                padding: UiRect::all(m.px(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.42)),
            BorderColor::all(tokens::BORDER.with_alpha(0.75)),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    let counts = counts(commands, env, slot);
    commands.entity(deck_box).add_child(counts);
    if !deck.adventure() {
        let deck_key = deck.editing().unwrap_or("new");
        let is_deck_fav = env.prefs.deck_card_favourite(deck_key, &card.english_name);
        let is_global_fav = env.prefs.card_favourite(&card.english_name);
        let deck_fav_label = Phrase::BuildCardFavDeckChip.text(lang);
        let global_fav_label = Phrase::BuildCardFavGlobalChip.text(lang);
        let fav_deck_chip = deck.limited().is_none().then(|| {
            controls::chip(
                commands,
                kit,
                deck_fav_label,
                is_deck_fav,
                None,
                false,
                Press::Build(BuildPress::ToggleCardFavDeck(slot)),
            )
        });
        let fav_global_chip = controls::chip(
            commands,
            kit,
            global_fav_label,
            is_global_fav,
            None,
            false,
            Press::Build(BuildPress::ToggleCardFavGlobal(slot)),
        );
        let chips: Vec<_> = fav_deck_chip.into_iter().chain([fav_global_chip]).collect();
        let fav_row = line(commands, kit, &chips);
        commands.entity(deck_box).add_child(fav_row);
    }
    commands.entity(right).add_child(deck_box);
    if card.plays()
        && let Some(untested) = coverage_tag(commands, kit, card)
    {
        commands.entity(right).add_child(untested);
    }
    if let Some(block) = deck.blocked(card.index) {
        let said = commands
            .spawn((
                Text::new(block.sentence(lang)),
                tf(kit.fonts, m.small),
                TextColor(tokens::DANGER),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(right).add_child(said);
    }
    for sentence in deck.card_problems(slot, lang) {
        let said = commands
            .spawn((
                Text::new(sentence),
                tf(kit.fonts, m.small),
                TextColor(tokens::DANGER),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(right).add_child(said);
    }

    let pane = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: m.px(24.0),
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(pane).add_children(&[left, right]);

    let foot = foot(commands, env, picker, slot, card.commander);
    let title = if card.english_name.is_empty() || card.english_name == card.name {
        card.name.clone()
    } else {
        format!("{} \u{b7} {}", card.english_name, card.name)
    };
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        SheetWidth::Large,
        surfaces::SheetHeader::new(&title)
            .icon('\u{f03e}')
            .close(Press::Build(BuildPress::PickerClose)),
        &[pane],
        &foot,
        (),
    );
    // A press inside the window is not a press on the scrim behind it.
    commands
        .entity(surface)
        .insert(Press::Shared(crate::lobby::SharedPress::PickerNothing));
    let scrim = surfaces::sheet(commands, surface);
    // Click outside closes (§A.3 "Pointer and touch").
    commands
        .entity(scrim)
        .insert(Press::Build(BuildPress::PickerClose));
    // Mount the Set dropdown directly on the scrim so neither the scrolling
    // body nor the clipped sheet cuts it off behind the footer.
    if picker.from_catalog()
        && picker.sets().len() > 1
        && let Some(popup) = super::print_picker::set_popup(
            commands,
            kit.fonts,
            env.lobby_metrics(),
            lang,
            picker,
            Some(print_w),
        )
    {
        commands.entity(scrim).add_child(popup);
    }
    Some(scrim)
}

/// Full Oracle text, mana and stats shared with the read-only import view.
pub(super) fn oracle(commands: &mut Commands, kit: Kit, card: &PoolCard) -> Entity {
    let m = kit.m;
    let lang = kit.lang();
    let phone = m.frame == Frame::Phone;
    let oracle_box = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                padding: UiRect::all(m.px(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.42)),
            BorderColor::all(tokens::BORDER.with_alpha(0.75)),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    let mut top = Vec::new();
    if let Some(cost) =
        crate::manaui::spawn_cost_or_text(commands, kit.fonts, &card.mana_cost, m.text * 1.1)
    {
        top.push(cost);
    }
    let type_node = cell(commands, kit, &card.type_line, m.small, tokens::INK, true);
    top.push(type_node);
    top.push(spring(commands));
    if let Some(stats) = card.stats.as_deref().filter(|s| !s.is_empty()) {
        let stat_pill = commands
            .spawn((
                Node {
                    padding: UiRect::axes(m.px(7.0), m.px(2.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(6.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                BorderColor::all(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        let stat_txt = cell(commands, kit, stats, m.small * 0.92, tokens::INK, true);
        commands.entity(stat_pill).add_child(stat_txt);
        top.push(stat_pill);
    }
    let top = line(commands, kit, &top);
    commands.entity(oracle_box).add_child(top);

    let (text, english) = rules_text(card, lang);
    // The rules with their symbols in the Mana font, each a span the door
    // may fall back from (owner, beta.6): `{T}: Add {W}` was set as braces.
    let rule_size = if m.touch() {
        m.text.max(18.)
    } else if phone {
        13.
    } else {
        14.
    };
    let serif = crate::hud::tf_serif(kit.fonts, rule_size, 400);
    let rules = commands
        .spawn((
            Text::default(),
            serif.clone(),
            TextColor(tokens::INK),
            Node {
                width: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    crate::manaui::spawn_inline_spans(commands, kit.fonts, rules, &text, &serif, tokens::INK);
    commands.entity(oracle_box).add_child(rules);
    if english {
        let tag = cell(
            commands,
            kit,
            Phrase::CardEnglishText.text(lang),
            m.small,
            tokens::MUTED,
            false,
        );
        commands.entity(oracle_box).add_child(tag);
    }
    oracle_box
}

/// The chosen printing, whole; its text face where no picture is known or
/// the player reads text, and under the picture until its texture lands —
/// never an empty box.
#[allow(clippy::too_many_lines)] // one section, top to bottom
fn picture(
    commands: &mut Commands,
    env: &Env,
    picker: &Picker,
    card: &PoolCard,
    width: f32,
    assets: Option<&AssetServer>,
    cards: Option<&mut UiCards<'_>>,
) -> Entity {
    let lang = env.lang();
    let reads_text = env.ui().reads_text;
    // How the printing is read (owner, 13.10.2026): a split card or a battle
    // lies across the pane, as wide as an upright card is, and a flip or an
    // Aftermath card rotates to its other half. Only a scan is turned.
    let reading = if reads_text {
        crate::flip::Reading::UPRIGHT
    } else {
        crate::flip::Reading::of(
            baylee_cards::sides::quarter_turns(baylee_core::ids::CardIndex::new(card.index)),
            0,
            picker
                .current()
                .is_some_and(baylee_client_core::deckbuilder::Printing::has_back_image),
        )
    };
    let width = if reading.lies_across() {
        width * baylee_client_core::layout::CARD_ASPECT
    } else {
        width
    };
    let height = width / baylee_client_core::layout::CARD_ASPECT;
    let frame = commands
        .spawn((
            Role::Art,
            crate::flip::Flip {
                turn: if env.ui().window_back { 1.0 } else { 0.0 },
                held: env.ui().window_back,
                reading,
            },
            crate::flip::rest_transform(reading),
            Node {
                width: px_fixed(width),
                height: px_fixed(height),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(12.0)),
                ..default()
            },
            surfaces::elevation_card(),
            Pickable::IGNORE,
        ))
        .id();
    // A card lying across stands in a landscape box, centred, and is turned
    // into it.
    let outer = if reading.lies_across() {
        let holder = commands
            .spawn((
                Node {
                    width: px_fixed(height),
                    height: px_fixed(width),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(holder).add_child(frame);
        holder
    } else {
        frame
    };
    let Some(cards) = cards else {
        return outer;
    };
    let finish = treatment(picker.finish());
    // The text face first: it is what stands there while a picture loads,
    // and what stands there when there is none.
    let face = crate::face::of_pool(card);
    let laid = crate::face::UiFace::lay(
        &face,
        lang,
        width,
        crate::face::Detail::Full,
        &crate::face::Widths::of(None),
        0,
    );
    let look = crate::cardmat::CardLook::back(finish)
        .faced(crate::face::table_color(face.colors), laid.word);
    let node = commands
        .spawn((
            MaterialNode(cards.get(look, None)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(px_fixed(12.0)),
                ..default()
            },
            crate::flip::Side::Front,
            Visibility::Inherited,
            Pickable::IGNORE,
        ))
        .id();
    crate::face::spawn_ui(commands, node, lang, &face, &laid, env.kit.fonts);
    commands.entity(frame).add_child(node);
    if reads_text {
        return outer;
    }
    let entry = |p: &baylee_client_core::deckbuilder::Printing| {
        let held = baylee_view::PrintEntry {
            scryfall_id: p.scryfall_id.clone(),
            lang: p.lang.clone(),
            finish: baylee_view::Finish::Normal,
        };
        if env.deck().limited().is_some() && !env.deck().adventure() {
            crate::towerprints::entry(&held, lang).into_owned()
        } else {
            held
        }
    };
    let url = picker.current().and_then(|p| {
        baylee_client_core::images::image_url(
            &entry(p),
            baylee_client_core::images::Face::Front,
            baylee_client_core::images::ArtSize::Normal,
        )
    });
    let (Some(url), Some(assets)) = (url, assets) else {
        return outer;
    };
    let back = picker
        .current()
        .filter(|p| p.has_back_image())
        .and_then(|p| {
            baylee_client_core::images::image_url(
                &entry(p),
                baylee_client_core::images::Face::Back,
                baylee_client_core::images::ArtSize::Normal,
            )
        });
    let mut sides = vec![(url, crate::flip::Side::Front)];
    if let Some(back) = back {
        sides.push((back, crate::flip::Side::Back));
    }
    for (url, side) in sides {
        let material = cards.preview(&url, finish, assets.load(url.clone()));
        commands.entity(frame).with_child((
            MaterialNode(material),
            side,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(px_fixed(12.0)),
                ..default()
            },
            if side == crate::flip::Side::Back {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            Pickable::IGNORE,
        ));
    }
    outer
}

/// The printing strip. A touch target is wider, so fewer prints fit on a
/// page. The selected print always stays in view while stepping through it.
#[allow(clippy::too_many_lines)] // one section, top to bottom
fn strip(commands: &mut Commands, env: &Env, picker: &Picker) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let thumbs = commands
        .spawn((
            Node {
                column_gap: px_fixed(6.0),
                padding: UiRect::all(px_fixed(4.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            // Enter on the strip is the window's primary (§A.3 keyboard);
            // held as `Primary` rather than `Press` so clicking empty space
            // between thumbnails never adds a card.
            (
                crate::lobby::Primary(Press::Build(if picker.replacing() {
                    BuildPress::PickerConfirm
                } else {
                    BuildPress::WindowAdd(picker.zone())
                })),
                stop("printings"),
            ),
        ))
        .id();
    let (page, thumb_w) = match (m.touch(), m.frame) {
        (true, Frame::Phone) => (2, 60.),
        (true, _) => (4, 60.),
        (false, Frame::Phone) => (3, 48.),
        (false, _) => (5, 48.),
    };
    let start = (picker.at() / page) * page;
    for (at, print) in picker.visible().iter().enumerate().skip(start).take(page) {
        let thumb = crate::lobby::thumbnails::spawn(
            commands,
            &crate::lobby::HoverCard {
                url: baylee_client_core::images::image_url(
                    &baylee_view::PrintEntry {
                        scryfall_id: print.scryfall_id.clone(),
                        lang: print.lang.clone(),
                        finish: baylee_view::Finish::Normal,
                    },
                    baylee_client_core::images::Face::Front,
                    baylee_client_core::images::ArtSize::Small,
                ),
                back_url: None,
                finish: treatment(picker.finish()),
                index: Some(picker_index(env, picker)),
                waiting: None,
            },
        );
        commands.entity(thumb).insert((
            Press::Build(BuildPress::PickerGo(at)),
            Pickable::default(),
            Node {
                width: px_fixed(thumb_w),
                height: px_fixed((thumb_w / baylee_client_core::layout::CARD_ASPECT).round()),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(4.0)),
                ..default()
            },
            surfaces::elevation_control(),
            // The ring stands outside the print, never on it.
            Outline::new(
                px_fixed(2.0),
                px_fixed(2.0),
                if at == picker.at() {
                    tokens::ACCENT
                } else {
                    Color::NONE
                },
            ),
        ));
        commands.entity(thumbs).add_child(thumb);
    }
    commands.entity(column).add_child(thumbs);
    if picker.len() > 1 {
        let back = controls::button(
            commands,
            kit,
            "\u{2039}",
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Build(BuildPress::PickerStep(-1)),
        );
        let said = cell(
            commands,
            kit,
            &format!("{}/{}", picker.at() + 1, picker.len()),
            m.small,
            tokens::MUTED,
            false,
        );
        let forward = controls::button(
            commands,
            kit,
            "\u{203a}",
            Weight::Ghost,
            Live::Yes,
            None,
            Press::Build(BuildPress::PickerStep(1)),
        );
        let row = line(commands, kit, &[back, said, forward]);
        commands.entity(column).add_child(row);
    }
    if picker.widening() {
        // The gateway's one printing stands; Scryfall is asked for the rest,
        // for a bounded time (`print_catalog::DEADLINE`), and the window says so.
        let spin = crate::card_loading::spinner(commands, 18.0);
        let said = surfaces::prose(commands, kit, Phrase::LookingForPrintings.text(lang), true);
        let row = line(commands, kit, &[spin, said]);
        commands.entity(column).add_child(row);
    } else if picker.loading() {
        let spin = crate::card_loading::spinner(commands, 18.0);
        commands.entity(column).add_child(spin);
    } else if !picker.from_catalog() {
        // Offline, or a gateway with no catalog: a sentence, not grey chips.
        let more = surfaces::prose(commands, kit, Phrase::CardMorePrintings.text(lang), true);
        commands.entity(column).add_child(more);
    }
    column
}

fn picker_index(env: &Env, picker: &Picker) -> u32 {
    env.deck().card(picker.slot()).map_or(0, |c| c.index)
}

/// PRINTING: the chosen one in words, its language and finish.
#[allow(clippy::too_many_lines)] // one section, top to bottom
fn printing(commands: &mut Commands, env: &Env, picker: &Picker) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let lang = env.lang();
    let section = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.0),
                padding: UiRect::all(m.px(12.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.48)),
            BorderColor::all(tokens::PRIMARY_EDGE.with_alpha(0.45)),
            surfaces::elevation_subcard(),
            Pickable::IGNORE,
        ))
        .id();
    let head_icon = glyph(commands, kit, '\u{f03e}', m.small, tokens::ACCENT);
    let head = cell(
        commands,
        kit,
        Phrase::CardHeadPrinting.text(lang),
        m.small,
        tokens::INK,
        true,
    );
    let mut head_items = vec![head_icon, head, spring(commands)];
    if let Some(current) = picker.current() {
        if !current.set.is_empty() {
            let mut set_str = current.set.to_uppercase();
            if !current.collector_number.is_empty() {
                set_str = format!("{set_str} #{}", current.collector_number);
            }
            let set_pill = commands
                .spawn((
                    Node {
                        padding: UiRect::axes(m.px(8.0), m.px(2.0)),
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(tokens::SELECTED),
                    BorderColor::all(tokens::ACCENT.with_alpha(0.55)),
                    Pickable::IGNORE,
                ))
                .id();
            let set_txt = cell(
                commands,
                kit,
                &set_str,
                m.small * 0.88,
                tokens::ACCENT,
                true,
            );
            commands.entity(set_pill).add_child(set_txt);
            head_items.push(set_pill);
        }
        let head_row = line(commands, kit, &head_items);
        commands.entity(section).add_child(head_row);

        let mut meta_words = Vec::new();
        if !current.artist.is_empty() {
            meta_words.push(current.artist.clone());
        }
        if !current.released_at.is_empty() {
            meta_words.push(current.released_at.clone());
        }
        if !meta_words.is_empty() {
            let said = cell(
                commands,
                kit,
                &meta_words.join(" \u{b7} "),
                m.small * 0.92,
                tokens::MUTED,
                false,
            );
            let credit = if current.artist.is_empty() {
                said
            } else {
                let brush = glyph(
                    commands,
                    kit,
                    crate::hud::glyph::ARTIST,
                    m.small * 0.8,
                    tokens::GOLD,
                );
                line(commands, kit, &[brush, said])
            };
            commands.entity(section).add_child(credit);
        }
    } else {
        let head_row = line(commands, kit, &head_items);
        commands.entity(section).add_child(head_row);
    }
    // A language with no printing is not a chip; one language is no choice.
    if picker.from_catalog() && picker.langs().len() > 1 {
        let mut chips = vec![cell(
            commands,
            kit,
            Phrase::CardLanguage.text(lang),
            m.small,
            tokens::MUTED,
            false,
        )];
        let mut order: Vec<(usize, &String)> = picker.langs().iter().enumerate().collect();
        let mine = lang.catalog_code();
        order.sort_by_key(|(_, code)| {
            (
                code.as_str() != "en",
                code.as_str() != mine,
                (*code).clone(),
            )
        });
        for (i, code) in order {
            chips.push(controls::chip(
                commands,
                kit,
                &code.to_uppercase(),
                picker.lang() == Some(code.as_str()),
                None,
                false,
                (
                    Press::Build(BuildPress::PickerLang(Some(i))),
                    Stop::item(CARD, "langs", u8::try_from(i).unwrap_or(u8::MAX)),
                ),
            ));
        }
        let row = wrap(commands, kit, &chips);
        commands.entity(section).add_child(row);
    }
    let offered = picker.finishes();
    let mut chips = vec![cell(
        commands,
        kit,
        Phrase::CardFinish.text(lang),
        m.small,
        tokens::MUTED,
        false,
    )];
    for (n, (finish, label)) in [
        (Finish::Normal, Phrase::FinishPlain),
        (Finish::Foil, Phrase::FinishFoil),
        (Finish::Etched, Phrase::FinishEtched),
        (Finish::Holographic, Phrase::FinishHolographic),
        (Finish::Glitter, Phrase::FinishGlitter),
        (Finish::Galaxy, Phrase::FinishGalaxy),
    ]
    .into_iter()
    .enumerate()
    {
        // What the printing sold, or everything under "any finish".
        if !offered.contains(&finish) {
            continue;
        }
        chips.push(controls::chip(
            commands,
            kit,
            label.text(lang),
            picker.finish() == finish,
            None,
            false,
            (
                Press::Build(BuildPress::PickerFinish(finish)),
                Stop::item(CARD, "finishes", u8::try_from(n).unwrap_or(0)),
            ),
        ));
    }
    chips.push(controls::chip(
        commands,
        kit,
        Phrase::CardAnyFinish.text(lang),
        picker.force_finish(),
        None,
        false,
        (
            Press::Build(BuildPress::PickerForceFinish),
            stop("any-finish"),
        ),
    ));
    let row = wrap(commands, kit, &chips);
    commands.entity(section).add_child(row);
    section
}

/// The footer: Set as commander, Close, Add to the other zone, the primary.
#[allow(clippy::too_many_lines)] // Flat footer row across commander, sell, zone-move, and primary buttons.
fn foot(
    commands: &mut Commands,
    env: &Env,
    picker: &Picker,
    slot: usize,
    commander: bool,
) -> Vec<Entity> {
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    let mut out = Vec::new();
    if commander && !deck.adventure() {
        let leading = deck.is_commander(slot);
        out.push(controls::button(
            commands,
            kit,
            if leading {
                Phrase::CardIsCommander
            } else {
                Phrase::CardSetCommander
            }
            .text(lang),
            Weight::Secondary,
            Live::Yes,
            Some("C"),
            (
                Press::Build(if leading {
                    BuildPress::ClearCommander
                } else {
                    BuildPress::SetCommander(slot)
                }),
                stop("commander"),
            ),
        ));
    }
    match crate::buildui::tower_sell_status(env.state, slot) {
        crate::buildui::TowerSellStatus::Hidden => {}
        crate::buildui::TowerSellStatus::Sellable { gold, busy } => {
            out.push(controls::button(
                commands,
                kit,
                &Phrase::EchoesSellCardBtn.fill(lang, &[&gold.to_string()]),
                Weight::Gold,
                if busy {
                    Live::No(Phrase::BuildSaving.text(lang))
                } else {
                    Live::Yes
                },
                None,
                (
                    Press::Build(BuildPress::AskSellTowerCard(slot)),
                    stop("sell"),
                ),
            ));
        }
        crate::buildui::TowerSellStatus::SaveRefitFirst { gold } => {
            out.push(controls::button(
                commands,
                kit,
                &Phrase::EchoesSellCardBtn.fill(lang, &[&gold.to_string()]),
                Weight::Secondary,
                Live::No(Phrase::EchoesSellSaveFirstTip.text(lang)),
                None,
                (Press::Build(BuildPress::TransferNothing), stop("sell")),
            ));
        }
    }
    out.push(controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Secondary,
        Live::Yes,
        Some("Esc"),
        (Press::Build(BuildPress::PickerClose), stop("close")),
    ));
    if !deck.adventure() {
        let other = match picker.zone() {
            Zone::Main => Zone::Side,
            Zone::Side => Zone::Main,
        };
        out.push(controls::button(
            commands,
            kit,
            match other {
                Zone::Side => Phrase::BuildAddToSide,
                Zone::Main => Phrase::BuildAddToMain,
            }
            .text(lang),
            Weight::Secondary,
            Live::Yes,
            Some("Shift+Enter"),
            (
                Press::Build(BuildPress::WindowAdd(other)),
                stop("add-other"),
            ),
        ));
    }
    // The primary is the door's: Apply printing through a picture door on a
    // deck row, Add to deck everywhere else (the chosen print rides along).
    let apply = !deck.adventure() && picker.replacing() && picker.door() == Door::Picture;
    out.push(controls::button(
        commands,
        kit,
        if apply {
            Phrase::CardApplyPrinting
        } else {
            Phrase::CardAddToDeck
        }
        .text(lang),
        Weight::Primary,
        rows::add_limit(deck, slot).map_or(Live::Yes, |why| Live::No(why.text(lang))),
        Some("Enter"),
        (
            Press::Build(if apply {
                BuildPress::PickerConfirm
            } else {
                BuildPress::WindowAdd(picker.zone())
            }),
            stop("add"),
        ),
    ));
    out
}

/// A row that wraps.
fn wrap(commands: &mut Commands, kit: Kit, children: &[Entity]) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.0),
                row_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(children);
    row
}

/// Why no game takes the card, in a red panel: the sign and its word, the
/// reason, what the card's author noted is missing, and at the side the way to
/// replace it in the deck that holds it.
fn waiting_panel(
    commands: &mut Commands,
    kit: Kit,
    card: &PoolCard,
    why: baylee_client_core::deckbuilder::Waiting,
    held: Option<usize>,
) -> Entity {
    let m = kit.m;
    let lang = kit.lang();
    let mut kids = vec![waiting::tag(commands, kit, why, m.text)];
    let reason = why.phrase().text(lang).to_owned();
    let soon = why.soon().map(|soon| soon.text(lang).to_owned());
    let says_soon = soon.is_some();
    for line in std::iter::once(reason).chain(card.note.clone()).chain(soon) {
        kids.push(
            commands
                .spawn((
                    Text::new(line),
                    tf(kit.fonts, m.small),
                    TextColor(tokens::INK),
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                row_gap: m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&kids)
        .id();
    if says_soon {
        commands.entity(words).insert(waiting::Soon);
    }
    let panel = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: m.px(12.0),
                padding: UiRect::axes(m.px(12.0), m.px(9.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(waiting::GROUND),
            BorderColor::all(tokens::MISSING),
            Pickable::IGNORE,
        ))
        .add_child(words)
        .id();
    if let Some(slot) = held {
        let replace = controls::button_compact_squared(
            commands,
            kit,
            None,
            Phrase::CardReplace.text(lang),
            Weight::Secondary,
            Live::Yes,
            (
                Press::Build(BuildPress::Replace(slot)),
                crate::lobby::HoverHint(Phrase::CardReplaceTip.text(lang).to_owned()),
            ),
        );
        commands.entity(panel).add_child(replace);
    }
    panel
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(index: u32, text: &str) -> PoolCard {
        PoolCard {
            index,
            name: "x".into(),
            oracle_text: text.into(),
            ..PoolCard::default()
        }
    }

    /// The text chain (§A.3): the pool's text first; the compiled English
    /// Oracle when it has none, tagged only where the player reads another
    /// language; never blank.
    #[test]
    fn the_text_chain_is_never_blank_and_tags_only_the_fallback() {
        let (text, english) = rules_text(&card(0, "Fliegend."), Lang::De);
        assert_eq!(text, "Fliegend.");
        assert!(!english, "the pool's own text is not a fallback");
        let index = baylee_cards::generated_oracle::ORACLE
            .iter()
            .position(|faces| faces.iter().any(|f| !f.trim().is_empty()))
            .expect("a card with text");
        let index = u32::try_from(index).expect("an index");
        let (text, english) = rules_text(&card(index, ""), Lang::De);
        assert!(!text.trim().is_empty(), "offline, the compiled Oracle");
        assert!(english, "and the German player is told it is English");
        let (_, english) = rules_text(&card(index, ""), Lang::En);
        assert!(!english, "no tag for an English reader");
        let (text, _) = rules_text(&card(u32::MAX, ""), Lang::En);
        assert!(!text.trim().is_empty(), "a card with no text says so");
    }

    /// The doors' first stops are in the window's Tab order.
    #[test]
    fn each_door_opens_on_a_stop_of_the_window() {
        for door in [Door::Row, Door::Picture] {
            assert!(CARD_ORDER.stops.contains(&first_stop(door)));
        }
    }
}
