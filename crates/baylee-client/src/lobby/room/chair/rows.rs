//! The rows of the chair's sheet that choose: the adapter, the model, the
//! effort and the deck, each one select whose menu hangs over the sheet,
//! and the sheet's foot.

#[allow(clippy::wildcard_imports)] // the sheet's vocabulary
use super::*;

/// The adapter's row: one of the file's profiles, and Add beside it.
pub(super) fn adapter(commands: &mut Commands, ctx: Drawn, hung: &mut Option<Hung>) -> Entity {
    let Drawn { state, kit, .. } = ctx;
    let lang = state.lobby.lang();
    let llm = &state.llm;
    let profiles = llm.profiles();
    let chosen = llm.draft_profile();
    let adapter_text = chosen.map_or_else(
        || Phrase::ChairAdapterNone.text(lang).to_string(),
        |(name, profile)| format!("{name} · {}", kind_of(profile, on_this_machine(profile)).1),
    );
    let adapter = controls::select(
        commands,
        kit,
        Some(chosen.map_or(crate::hud::glyph::AI_MODEL, |(_, profile)| {
            kind_of(profile, on_this_machine(profile)).0
        })),
        &adapter_text,
        ctx.is_open(ShellMenu::ChairAdapter),
        if profiles.is_empty() {
            Live::No(Phrase::ChairAdapterFirst.text(lang))
        } else {
            Live::Yes
        },
        opens(ShellMenu::ChairAdapter),
    );
    orders::stop(commands, adapter, &orders::CHAIR, "adapter");
    let addable = llm.addable();
    let add = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::PLUS,
        Phrase::ChairAdd.text(lang),
        if profiles.is_empty() {
            Weight::Primary
        } else {
            Weight::Secondary
        },
        if addable.is_empty() {
            Live::No(Phrase::ChairAddAll.text(lang))
        } else {
            Live::Yes
        },
        None,
        opens(ShellMenu::ChairAdd),
    );
    orders::stop(commands, add, &orders::CHAIR, "add");
    if ctx.is_open(ShellMenu::ChairAdapter) {
        *hung = Some(Hung {
            anchor: adapter,
            rows: profiles
                .iter()
                .enumerate()
                .map(|(at, (name, profile))| {
                    (
                        format!("{name} · {}", kind_of(profile, on_this_machine(profile)).1),
                        ctx.press(ChairPress::Adapter(at)),
                    )
                })
                .collect(),
            lit: chosen
                .and_then(|(name, _)| profiles.iter().position(|(n, _)| *n == name))
                .map(|at| ctx.press(ChairPress::Adapter(at))),
        });
    }
    if ctx.is_open(ShellMenu::ChairAdd) {
        *hung = Some(Hung {
            anchor: add,
            rows: addable
                .iter()
                .map(|preset| {
                    (
                        add_label(state, *preset),
                        ctx.press(ChairPress::Add(*preset)),
                    )
                })
                .collect(),
            lit: None,
        });
    }
    let line = form::beside(commands, kit, &[adapter, add]);
    form::row(commands, kit, Phrase::ChairAdapter.text(lang), &[line])
}

/// The model's row: the chosen adapter's models.
pub(super) fn model(commands: &mut Commands, ctx: Drawn, hung: &mut Option<Hung>) -> Entity {
    let Drawn { state, kit, .. } = ctx;
    let lang = state.lobby.lang();
    let llm = &state.llm;
    let chosen = llm.draft_profile();
    let current = llm.draft_current();
    let models = llm.draft_models();
    let no_adapter = Live::No(Phrase::ChairAdapterFirst.text(lang));
    let model = controls::select(
        commands,
        kit,
        Some(crate::hud::glyph::AI_MODEL),
        &current.as_ref().map_or_else(
            || "\u{2013}".to_string(),
            baylee_client_core::llmseat::models::Resolved::caption,
        ),
        ctx.is_open(ShellMenu::ChairModel),
        if chosen.is_some() {
            Live::Yes
        } else {
            no_adapter
        },
        opens(ShellMenu::ChairModel),
    );
    orders::stop(commands, model, &orders::CHAIR, "model");
    if ctx.is_open(ShellMenu::ChairModel) {
        *hung = Some(Hung {
            anchor: model,
            rows: models
                .iter()
                .enumerate()
                .map(|(at, model)| (model.caption(), ctx.press(ChairPress::Model(at))))
                .collect(),
            lit: current
                .as_ref()
                .and_then(|current| models.iter().position(|model| model.id == current.id))
                .map(|at| ctx.press(ChairPress::Model(at))),
        });
    }
    form::row(commands, kit, Phrase::SeatModel.text(lang), &[model])
}

/// The effort's row: only those the chosen model takes, and keeping model
/// and effort as the adapter's own under it.
pub(super) fn effort(
    commands: &mut Commands,
    ctx: Drawn,
    draft: &ChairDraft,
    hung: &mut Option<Hung>,
) -> Entity {
    let Drawn { state, kit, .. } = ctx;
    let lang = state.lobby.lang();
    let llm = &state.llm;
    let chosen = llm.draft_profile();
    let current = llm.draft_current();
    let no_adapter = Live::No(Phrase::ChairAdapterFirst.text(lang));
    let own = current
        .as_ref()
        .and_then(|current| current.default_effort)
        .map_or_else(
            || Phrase::RoomLlmEffortOwn.text(lang).to_string(),
            |def| format!("{} ({def})", Phrase::RoomLlmEffortOwn.text(lang)),
        );
    let efforts: &[&str] = current.as_ref().map_or(&[], |current| current.efforts);
    let effort_now = draft
        .model
        .as_ref()
        .and_then(|model| model.effort.as_deref());
    let effort = controls::select(
        commands,
        kit,
        Some(GAUGE),
        effort_now.unwrap_or(own.as_str()),
        ctx.is_open(ShellMenu::ChairEffort),
        if chosen.is_none() {
            no_adapter
        } else if efforts.is_empty() {
            Live::No(Phrase::RoomLlmNoEfforts.text(lang))
        } else {
            Live::Yes
        },
        opens(ShellMenu::ChairEffort),
    );
    orders::stop(commands, effort, &orders::CHAIR, "effort");
    if ctx.is_open(ShellMenu::ChairEffort) {
        let mut rows = vec![(own.clone(), ctx.press(ChairPress::Effort(None)))];
        rows.extend(efforts.iter().enumerate().map(|(at, effort)| {
            (
                (*effort).to_string(),
                ctx.press(ChairPress::Effort(Some(at))),
            )
        }));
        *hung = Some(Hung {
            anchor: effort,
            rows,
            lit: Some(ctx.press(ChairPress::Effort(
                effort_now.and_then(|now| efforts.iter().position(|effort| *effort == now)),
            ))),
        });
    }
    // Always drawn, so choosing a model never moves the rows under it.
    let keep = controls::button_with_icon(
        commands,
        kit,
        BOOKMARK,
        Phrase::ChairKeep.text(lang),
        Weight::Ghost,
        if chosen.is_none() {
            no_adapter
        } else if llm.draft_is_the_profiles() {
            Live::No(Phrase::ChairKeepNothing.text(lang))
        } else {
            Live::Yes
        },
        None,
        ctx.press(ChairPress::Keep),
    );
    orders::stop(commands, keep, &orders::CHAIR, "keep");
    let keep_line = commands
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(keep_line).add_child(keep);
    form::row(
        commands,
        kit,
        Phrase::SeatEffort.text(lang),
        &[effort, keep_line],
    )
}

/// The deck's row: what the chair has, and the way to the room's picker.
pub(super) fn deck(commands: &mut Commands, ctx: Drawn, chair: u32, game: &GameSummary) -> Entity {
    let Drawn { state, kit, .. } = ctx;
    let lang = state.lobby.lang();
    let seat = game.seats.iter().find(|seat| seat.seat == chair);
    let several = state.lobby.chair_decks(&game.id, chair).len();
    // Without a deck of the host's, the bridge brings one.
    let text = match seat {
        _ if several > 1 => Phrase::AiDecksOneOf.text_count(lang, several),
        Some(seat) if !seat.deck.is_empty() => seat.deck.clone(),
        _ => Phrase::ChairDeckBuiltIn.fill(lang, &[state.llm.deck(chair).unwrap_or(DECKS[0])]),
    };
    if !seat.is_some_and(|seat| can_pick_deck(game, seat, crate::lobby::lan::alone(state))) {
        let said = form::said(commands, kit, Tone::Plain, &text);
        return form::row(commands, kit, Phrase::ChairDeck.text(lang), &[said]);
    }
    let deck = controls::select(
        commands,
        kit,
        Some(crate::hud::glyph::LIBRARY),
        &text,
        false,
        Live::Yes,
        Press::Room(RoomPress::RoomDeckPicker(chair)),
    );
    orders::stop(commands, deck, &orders::CHAIR, "deck");
    form::row(commands, kit, Phrase::ChairDeck.text(lang), &[deck])
}

/// The sheet's foot: Remove (a seated chair), Cancel, and Seat or Apply.
pub(super) fn foot(commands: &mut Commands, ctx: Drawn, draft: &ChairDraft) -> Vec<Entity> {
    let Drawn { state, kit, .. } = ctx;
    let lang = state.lobby.lang();
    let llm = &state.llm;
    let planned = llm.planned(draft.chair);
    let mut footer = Vec::new();
    if planned.is_some() {
        let remove = controls::button(
            commands,
            kit,
            Phrase::RoomLlmRemove.text(lang),
            Weight::Danger,
            Live::Yes,
            None,
            ctx.press(ChairPress::Remove),
        );
        orders::stop(commands, remove, &orders::CHAIR, "remove");
        footer.push(remove);
    }
    let cancel = controls::button(
        commands,
        kit,
        Phrase::SheetCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Room(RoomPress::CloseChair),
    );
    orders::stop(commands, cancel, &orders::CHAIR, "cancel");
    footer.push(cancel);
    let seat_it = controls::button(
        commands,
        kit,
        if planned.is_some() {
            Phrase::SheetApply.text(lang)
        } else {
            Phrase::RoomSeat.text(lang)
        },
        Weight::Primary,
        if draft.model.is_none() {
            Live::No(Phrase::ChairSeatNoAdapter.text(lang))
        } else if !llm.draft_changes() {
            Live::No(Phrase::ChairNothingChanged.text(lang))
        } else {
            Live::Yes
        },
        None,
        ctx.press(ChairPress::Seat),
    );
    orders::stop(commands, seat_it, &orders::CHAIR, "seat");
    footer.push(seat_it);
    footer
}

/// What the list of adapters to add says of `preset`: an API with what it
/// needs.
fn add_label(state: &LobbyState, preset: Preset) -> String {
    let lang = state.lobby.lang();
    let name = crate::seatpanel::preset_label(preset, lang);
    if preset.profile().key_env.is_some() {
        Phrase::ChairAddApi.fill(lang, &[name])
    } else {
        name.to_string()
    }
}
