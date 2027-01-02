use super::{
    Action, Batch, BuildField, BuildPress, Env, Frame, Kit, Nav, Order, Phrase, Press, Zone,
    px_fixed, stop, tokens,
};
use crate::buildui::{
    BUILDER, cell, glyph, header::tool_icon_button, icon_button, legality, line, mark, spring,
    words,
};
use crate::hud::glyph as icons;
use crate::lobby::{FieldLook, HoverHint};
use crate::shellkit::{controls, focus::Stop};
use baylee_client_core::{deckbuilder::legality::Overview, textbuf::TextBuffer};
use baylee_core::preset::Finish;
use bevy::prelude::*;

pub(in crate::buildui) fn header(commands: &mut Commands, env: &Env, kids: &mut Vec<Entity>) {
    let board = &env.ui().board;
    let lang = env.lang();
    kids.push(controls::segmented_icons(
        commands,
        env.kit,
        &[
            (icons::VIEW_ROWS, Phrase::BuildViewList.text(lang)),
            (icons::VIEW_GRID, Phrase::BuildViewBoard.text(lang)),
        ],
        usize::from(board.active),
        |i| {
            (
                Action::View(i == 1).press(),
                Stop::item(BUILDER, "view", u8::from(i == 1)),
            )
        },
    ));
    for (redo, icon, id, label) in [
        (false, icons::UNDO, "undo", Phrase::ShellUndo),
        (true, '\u{f2f9}', "redo", Phrase::BuildRedo),
    ] {
        let detail = board.history.hint(env.deck(), redo);
        let hint = detail.as_ref().map_or_else(
            || label.text(lang).to_owned(),
            |d| format!("{} · {d}", label.text(lang)),
        );
        kids.push(tool_icon_button(
            commands,
            env.kit,
            icon,
            detail.is_some(),
            hint,
            &[],
            (Action::History(redo).press(), stop(id)),
        ));
    }
}

#[derive(PartialEq)]
#[allow(clippy::struct_excessive_bools)] // what the bar shows, side by side
pub(in crate::buildui) struct BarKey {
    order: Order,
    query: TextBuffer,
    focused: bool,
    overview: Overview,
    tray: bool,
    multi: bool,
    fitted: bool,
    selected: usize,
    colours: [(u16, u32); 5],
    hits: usize,
    lands: u32,
    average: Option<f64>,
    /// The cards no game takes yet, and how many copies they are.
    waiting: (u32, Vec<usize>),
}

pub(in crate::buildui) fn key(env: &Env) -> BarKey {
    let deck = env.deck();
    let ui = env.ui();
    let board = &ui.board;
    let query = deck.buffer(BuildField::DeckSearch).clone();
    let hits = if query.text().is_empty() {
        0
    } else {
        deck.board_hits(&deck.board_columns(board.order)).len()
    };
    BarKey {
        order: board.order,
        query,
        hits,
        focused: ui.nav == Nav::Field && deck.focus() == BuildField::DeckSearch,
        overview: deck.overview(env.lang()),
        tray: board.tray,
        multi: board.multi,
        fitted: board.size.is_none(),
        selected: board.selection.cards.len(),
        colours: deck.board_colours(),
        lands: deck.library_counts().lands,
        average: deck.statistics().average_mana,
        waiting: (deck.counts().waiting, deck.waiting_slots()),
    }
}

fn sign(order: Order) -> char {
    match order {
        Order::Mana => icons::CHART,
        Order::Type => icons::CREATURE,
        Order::Colour => icons::ARTIST,
        Order::Rarity => icons::DIAMOND,
        Order::Grid => icons::GRIP,
    }
}

fn caption(order: Order) -> Phrase {
    match order {
        Order::Mana => Phrase::BuildByManaValue,
        Order::Type => Phrase::BuildByType,
        Order::Colour => Phrase::BuildByColour,
        Order::Rarity => Phrase::FilterKeyRarity,
        Order::Grid => Phrase::BuildViewGrid,
    }
}

pub(in crate::buildui) fn toolbar(commands: &mut Commands, holder: Entity, env: &Env) {
    let model = key(env);
    let kit = env.kit;
    let lang = env.lang();
    let phone = kit.m.frame == Frame::Phone;
    let orders = Order::ALL.map(|order| (sign(order), caption(order).text(lang)));
    let mut row = vec![controls::segmented_icons(
        commands,
        kit,
        &orders,
        Order::ALL
            .iter()
            .position(|order| *order == model.order)
            .unwrap_or_default(),
        |i| {
            (
                Action::Order(Order::ALL[i]).press(),
                Stop::item(BUILDER, "board-group", u8::try_from(i).unwrap_or_default()),
            )
        },
    )];
    let search = crate::lobby::text_field(
        commands,
        kit.fonts,
        env.lobby_metrics(),
        "",
        &FieldLook {
            buffer: &model.query,
            focused: model.focused,
            mask: None,
            press: Press::Build(BuildPress::FocusBuild(BuildField::DeckSearch)),
            lead: Some(icons::MAGNIFIER),
            hint: Some(Phrase::BuildFindInDeck.text(lang)),
            tail: None,
        },
    );
    commands.entity(search).insert((
        Node {
            flex_grow: 1.,
            flex_basis: px_fixed(0.),
            min_width: px_fixed(0.),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        stop("deck-search"),
    ));
    row.push(search);
    if !model.query.text().is_empty() {
        row.push(controls::chip(
            commands,
            kit,
            &format!("{}  ›", model.hits),
            true,
            None,
            false,
            (Action::Next.press(), stop("board-hit")),
        ));
    }
    let slider = super::gestures::slider(commands, kit);
    row.push(slider);
    for (icon, on, action, id, hint) in [
        (
            icons::EXPAND,
            model.fitted,
            Action::Fit,
            "board-fit",
            Phrase::MemorialFit,
        ),
        (
            icons::CHECK,
            model.multi,
            Action::Multi,
            "board-select",
            Phrase::BuildMulti,
        ),
        (
            if model.tray { mark::CLOSE } else { icons::PLUS },
            model.tray,
            Action::Tray,
            "board-add",
            Phrase::SearchCards,
        ),
    ] {
        let b = icon_button(commands, kit, icon, on, (action.press(), stop(id)));
        commands
            .entity(b)
            .insert(HoverHint(hint.text(lang).to_owned()));
        row.push(b);
    }
    let top = line(commands, kit, &row);
    commands.entity(holder).add_child(top);
    if model.selected > 1 || model.multi && model.selected > 0 {
        let batch = batch_line(commands, kit, model.selected);
        commands.entity(holder).add_child(batch);
    } else if !phone || !model.tray {
        let status = summary(commands, env, &model);
        commands.entity(holder).add_child(status);
    }
}

fn summary(commands: &mut Commands, env: &Env, model: &BarKey) -> Entity {
    let kit = env.kit;
    let lang = kit.lang();
    let size = kit.m.small;
    let o = &model.overview;
    let (mark, ink) = legality::sign(o.standing);
    let mut hint = o.headline.clone();
    for issue in &o.problems {
        hint.push('\n');
        hint.push_str(&issue.text);
    }
    for note in &o.notices {
        hint.push('\n');
        hint.push_str(note);
    }
    let sign = glyph(commands, kit, mark, size, ink);
    let check = controls::hit(
        commands,
        kit,
        sign,
        (
            Press::Build(BuildPress::OpenCheck),
            stop("check"),
            HoverHint(hint),
        ),
    );
    let avg = model
        .average
        .map_or_else(|| "–".to_owned(), |a| format!("{a:.2}"));
    let data = format!(
        "{}   ·   {} {}   ·   Ø {avg}",
        o.count,
        model.lands,
        Phrase::GroupLands.text(lang)
    );
    let mut row = vec![check, cell(commands, kit, &data, size, tokens::INK, false)];
    row.extend(legality::waiting_button(commands, env));
    row.push(spring(commands));
    for (letter, (pips, lands)) in "WUBRG".chars().zip(model.colours) {
        if pips == 0 && lands == 0 {
            continue;
        }
        if let Some(pip) =
            crate::manaui::spawn_cost_or_text(commands, kit.fonts, &format!("{{{letter}}}"), size)
        {
            row.push(pip);
        }
        let count = words(
            commands,
            kit,
            &format!("{pips}/{lands}"),
            size,
            if lands == 0 {
                tokens::DANGER
            } else {
                tokens::MUTED
            },
        );
        commands
            .entity(count)
            .insert(HoverHint(Phrase::BuildPipsVsSources.text(lang).to_owned()));
        row.push(count);
    }
    line(commands, kit, &row)
}

fn batch_line(commands: &mut Commands, kit: Kit, n: usize) -> Entity {
    let mut items = vec![words(
        commands,
        kit,
        &format!("×{n}"),
        kit.m.text,
        tokens::GOLD,
    )];
    for (i, (phrase, edit)) in [
        (Phrase::BuildTabMain, Batch::Move(Zone::Main)),
        (Phrase::BuildTabSide, Batch::Move(Zone::Side)),
        (Phrase::FinishPlain, Batch::Finish(Finish::Normal)),
        (Phrase::FinishFoil, Batch::Finish(Finish::Foil)),
        (Phrase::FinishEtched, Batch::Finish(Finish::Etched)),
        (Phrase::BuildRemoveAll, Batch::Remove),
    ]
    .into_iter()
    .enumerate()
    {
        items.push(controls::chip(
            commands,
            kit,
            phrase.text(kit.lang()),
            false,
            None,
            false,
            (
                Action::Batch(edit).press(),
                Stop::item(BUILDER, "board-batch", u8::try_from(i).unwrap_or_default()),
            ),
        ));
    }
    line(commands, kit, &items)
}

pub(in crate::buildui) fn strip(commands: &mut Commands, holder: Entity, env: &Env) {
    let open = env.ui().board.side;
    let text = format!(
        "{}  {}  {}",
        if open { "−" } else { "+" },
        Phrase::BuildTabSide.text(env.lang()),
        env.deck().counts().side
    );
    let button = controls::chip(
        commands,
        env.kit,
        &text,
        open,
        None,
        false,
        (Action::Side.press(), stop("board-side")),
    );
    commands.entity(holder).add_child(button);
}
