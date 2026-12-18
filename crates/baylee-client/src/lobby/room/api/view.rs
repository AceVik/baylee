use super::super::{
    FieldLook, Kit, Live, Masked, Metrics, RoomPress, ShellMenu, Weight, controls, surfaces,
    text_field,
};
use super::{
    ADAPTERS, Adapter, DeckChoice, Field, PRESETS, Press, Sheet, TextBuffer, action, icons,
    key_fault,
};
use crate::lobby::{
    self, List, LobbyState, Phrase, Scrollable, Scrolled, SharedPress,
    form::{self, Tone},
    menus, orders,
};
use bevy::prelude::*;

fn emblems(c: &mut Commands, kit: Kit, anchor: Entity, items: &[(String, Press)]) {
    let badges: Vec<_> = items
        .iter()
        .filter_map(|(name, press)| {
            let mark = match *press {
                Press::Preset(_) => icons::provider(name),
                Press::Adapter(i) => icons::protocol(ADAPTERS[i]),
                _ => return None,
            };
            Some((action(*press), icons::badge(c, kit, mark)))
        })
        .collect();
    c.queue(move |world: &mut World| {
        let rows = world
            .query::<(&menus::MenuAnchor, &Children)>()
            .iter(world)
            .find(|(a, _)| a.0 == anchor)
            .map_or_else(Vec::new, |(_, children)| {
                children.iter().collect::<Vec<_>>()
            });
        for (press, pill) in badges {
            let Some(&row) = rows
                .iter()
                .find(|&&row| world.get::<lobby::Press>(row) == Some(&press))
            else {
                world.despawn(pill);
                continue;
            };
            // Replace the generic menu glyph. Keep the selection tick at
            // the trailing edge so each name starts at the same position.
            if let Some(lead) = world
                .get::<Children>(row)
                .and_then(|list| list.first().copied())
                && let Some(glyph) = world
                    .get::<Children>(lead)
                    .and_then(|list| list.first().copied())
                && let Some(text) = world.get::<Text>(glyph)
            {
                if text.0 == "\u{f00c}" {
                    world.entity_mut(row).add_child(glyph);
                } else {
                    world.despawn(glyph);
                }
                world.entity_mut(lead).insert_child(0, pill);
            } else {
                world.entity_mut(row).add_child(pill);
            }
        }
    });
}

#[allow(clippy::too_many_lines)]
pub(in crate::lobby::room) fn draw(
    c: &mut Commands,
    root: Entity,
    kit: Kit,
    m: Metrics,
    scroll: &Scrolled,
    s: &Sheet,
    state: &LobbyState,
) {
    let lang = kit.lang();
    let mut body = vec![form::status(
        c,
        kit,
        Tone::Plain,
        Phrase::ApiSeatDisclosure.text(lang),
    )];
    let mut menu = None;
    let busy = Phrase::SeatKeyAsking.text(lang);
    let live = if s.pending.is_some() {
        Live::No(busy)
    } else {
        Live::Yes
    };
    let mut select =
        |label: &str, text: &str, which: ShellMenu, items: &dyn Fn() -> Vec<(String, Press)>| {
            let open = state.menu == Some(which);
            let button =
                controls::select(c, kit, None, text, open, live, action(Press::Menu(which)));
            let id = match which {
                ShellMenu::ChairAdapter => "provider",
                ShellMenu::ChairModel => "protocol",
                ShellMenu::ChairEffort => "effort",
                _ => "deck",
            };
            orders::stop(c, button, &super::ORDER, id);
            if open {
                menu = Some((button, items()));
            }
            let mark = match which {
                ShellMenu::ChairAdapter => Some(icons::provider(text)),
                ShellMenu::ChairModel => Some(icons::protocol(s.adapter)),
                _ => None,
            };
            let control = if let Some(mark) = mark {
                let pill = icons::badge(c, kit, mark);
                form::beside(c, kit, &[pill, button])
            } else {
                button
            };
            body.push(form::row(c, kit, label, &[control]));
        };
    let preset = PRESETS[s.preset];
    let name = if preset.1 == s.adapter && preset.2 == s.base.text() {
        preset.0
    } else {
        Phrase::ApiSeatCustom.text(lang)
    };
    select("API", name, ShellMenu::ChairAdapter, &|| {
        PRESETS
            .iter()
            .enumerate()
            .map(|(i, p)| (p.0.to_owned(), Press::Preset(i)))
            .collect()
    });
    let protocol = |a| match a {
        Adapter::OpenAi => Phrase::SeatProviderOpenAi.text(lang),
        Adapter::Anthropic => "Anthropic",
        Adapter::Gemini => "Gemini",
        Adapter::Bedrock => "AWS Bedrock",
    };
    select(
        Phrase::SeatProvider.text(lang),
        protocol(s.adapter),
        ShellMenu::ChairModel,
        &|| {
            ADAPTERS
                .iter()
                .enumerate()
                .map(|(i, &a)| (protocol(a).to_owned(), Press::Adapter(i)))
                .collect()
        },
    );
    if let Some(default) = s.efforts().first() {
        select(
            Phrase::SeatEffort.text(lang),
            s.effort.unwrap_or(default),
            ShellMenu::ChairEffort,
            &|| {
                s.efforts()
                    .iter()
                    .enumerate()
                    .map(|(i, &e)| (e.into(), Press::Effort(i)))
                    .collect()
            },
        );
    }
    let deck = match &s.deck {
        Some(DeckChoice::Agent) => Phrase::ApiSeatAgentDeck.text(lang),
        Some(DeckChoice::Library { name, .. } | DeckChoice::Locked(name)) => name.as_str(),
        None => Phrase::RoomPickDeck.text(lang),
    };
    if !matches!(s.deck, Some(DeckChoice::Locked(_)))
        && (state.central_handle().is_some() || state.offline.is_some())
    {
        select(
            Phrase::ChairDeck.text(lang),
            deck,
            ShellMenu::ChairDeck,
            &|| {
                std::iter::once((
                    Phrase::ApiSeatAgentDeck.text(lang).to_owned(),
                    Press::AgentDeck,
                ))
                .chain(
                    state
                        .lobby
                        .decks()
                        .iter()
                        .enumerate()
                        .filter(|(_, d)| d.blocked.is_empty())
                        .map(|(i, d)| (d.name.clone(), Press::Deck(i))),
                )
                .collect()
            },
        );
    } else {
        let shown = form::said(c, kit, Tone::Plain, deck);
        body.push(form::row(c, kit, Phrase::ChairDeck.text(lang), &[shown]));
    }
    let mask = TextBuffer::new(&"*".repeat(s.key.len()));
    for (field, caption, buffer, icon) in [
        (Field::Base, Phrase::SeatBaseUrl, &s.base, '\u{f0c1}'),
        (
            Field::Model,
            Phrase::SeatModel,
            &s.model,
            crate::hud::glyph::AI_MODEL,
        ),
        (Field::Key, Phrase::SeatKeyBox, &mask, '\u{f084}'),
    ] {
        let secret = field == Field::Key;
        let hint = if s.kept == Some(true) {
            Phrase::SeatKeyReplaceHint
        } else if s.adapter == Adapter::Bedrock {
            Phrase::ApiSeatAwsKey
        } else {
            Phrase::SeatKeyHint
        };
        let edit = text_field(
            c,
            kit.fonts,
            m,
            "",
            &FieldLook {
                buffer,
                focused: s.focus == Some(field),
                mask: secret.then(Masked::sealed),
                press: action(Press::Focus(field)),
                tail: None,
                lead: Some(icon),
                hint: secret.then_some(hint.text(lang)),
            },
        );
        let id = match field {
            Field::Base => "url",
            Field::Model => "model",
            Field::Key => "key",
        };
        orders::field(c, edit, &super::ORDER, id);
        c.entity(edit).entry::<Node>().and_modify(|mut node| {
            node.width = percent(100.);
            node.min_width = px(0);
        });
        let control = if field == Field::Model && !s.models().is_empty() {
            let open = state.menu == Some(ShellMenu::ChairAdd);
            let button = controls::select(
                c,
                kit,
                None,
                Phrase::SeatModel.text(lang),
                open,
                live,
                action(Press::Menu(ShellMenu::ChairAdd)),
            );
            orders::stop(c, button, &super::ORDER, "models");
            let width = kit.m.px(155.);
            c.entity(button)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.width = width;
                    node.flex_shrink = 0.;
                });
            if open {
                menu = Some((
                    button,
                    s.models()
                        .iter()
                        .enumerate()
                        .map(|(i, &m)| (m.into(), Press::Model(i)))
                        .collect(),
                ));
            }
            form::beside(c, kit, &[edit, button])
        } else {
            edit
        };
        body.push(form::row(c, kit, caption.text(lang), &[control]));
    }
    let invalid = Phrase::ApiSeatInvalid.text(lang);
    let (tone, text) = if s.pending.is_some() {
        (Tone::Plain, busy.to_owned())
    } else if !s.valid() {
        (Tone::Bad, invalid.to_owned())
    } else if let Some(reason) = s.failure {
        (Tone::Bad, reason.text(lang).into())
    } else if s.kept == Some(true) {
        (
            Tone::Good,
            Phrase::ChairKeyKept.fill(lang, &[s.base.text()]),
        )
    } else {
        (
            Tone::Warn,
            Phrase::ChairKeyMissing.fill(lang, &[s.base.text()]),
        )
    };
    let save = controls::button(
        c,
        kit,
        Phrase::SeatKeyKeep.text(lang),
        Weight::Secondary,
        if !s.valid() {
            Live::No(invalid)
        } else if key_fault(&s.key).is_some() {
            Live::No(Phrase::SeatKeyHint.text(lang))
        } else {
            live
        },
        None,
        action(Press::Save),
    );
    let forget = controls::button(
        c,
        kit,
        if s.confirm_forget {
            Phrase::GrowthConfirm
        } else {
            Phrase::SeatKeyForget
        }
        .text(lang),
        Weight::Ghost,
        if s.kept == Some(true) {
            live
        } else {
            Live::No(&text)
        },
        None,
        action(Press::Forget),
    );
    orders::stop(c, save, &super::ORDER, "save");
    orders::stop(c, forget, &super::ORDER, "forget");
    let buttons = form::beside(c, kit, &[save, forget]);
    body.push(form::row(c, kit, "", &[buttons]));
    body.push(form::status(c, kit, tone, &text));
    let start = controls::button(
        c,
        kit,
        Phrase::RoomSeat.text(lang),
        Weight::Primary,
        if s.deck.is_none() {
            Live::No(Phrase::RoomPickDeck.text(lang))
        } else if !s.key.is_empty() {
            Live::No(Phrase::SeatKeyKeep.text(lang))
        } else if !s.valid() || s.kept != Some(true) {
            Live::No(&text)
        } else {
            live
        },
        None,
        action(Press::Start),
    );
    orders::stop(c, start, &super::ORDER, "seat");
    let title = format!(
        "{}   ·   P{}",
        Phrase::ApiSeatSetup.text(lang),
        u16::from(s.seat) + 1
    );
    let close = lobby::Press::Room(RoomPress::CloseDetail);
    let surface = surfaces::sheet_box_headed(
        c,
        form::table_sheet(kit),
        surfaces::SheetWidth::Large,
        surfaces::SheetHeader::new(&title)
            .icon(crate::hud::glyph::AI_MODEL)
            .close(close),
        &body,
        &[start],
        (
            Scrollable(List::ChairSheet),
            ScrollPosition(Vec2::new(0., scroll.get(List::ChairSheet))),
        ),
    );
    let scrim = surfaces::sheet(c, surface);
    c.entity(scrim).insert(close);
    c.entity(surface)
        .insert(lobby::Press::Shared(SharedPress::PickerNothing));
    c.entity(root).add_child(scrim);
    if let Some((anchor, items)) = menu {
        menus::draw_select(
            c,
            root,
            kit,
            anchor,
            items.iter().map(|(name, p)| menus::item(name, action(*p))),
            scroll,
        );
        if state.menu == Some(ShellMenu::ChairAdapter) {
            if name == preset.0 {
                menus::selected(c, action(Press::Preset(s.preset)));
            }
            emblems(c, kit, anchor, &items);
        }
        if state.menu == Some(ShellMenu::ChairModel) {
            if let Some(i) = ADAPTERS.iter().position(|&a| a == s.adapter) {
                menus::selected(c, action(Press::Adapter(i)));
            }
            emblems(c, kit, anchor, &items);
        }
        if state.menu == Some(ShellMenu::ChairDeck) && matches!(s.deck, Some(DeckChoice::Agent)) {
            menus::selected(c, action(Press::AgentDeck));
        }
    }
}
