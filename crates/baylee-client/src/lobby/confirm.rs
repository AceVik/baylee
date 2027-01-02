//! Destructive actions are named and confirmed in a modal, never on a list
//! row; so is what a `baylee:` link proposes, which changes the player's list
//! on a stranger's word (`links`).
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::ambience::{Feel, FeelBorder};
use crate::hud::tf_bold;
use crate::shellkit::{Role, px_fixed, sheen::Sheen, tokens};

#[derive(Clone, Debug)]
pub(crate) enum Destructive {
    Clear(Option<String>),
    /// Delete the deck currently open in the deckbuilder.
    DeleteBuildDeck(Option<String>),
    /// A saved gateway leaving this device's list, by address.
    ForgetGateway(String),
    /// A guest signing out, which is the end of it (#269). Carried out by
    /// the sign-out itself, not by [`accept`]. `to_gateways` is the same end
    /// by way of Switch gateway: the list follows, and Central stays signed
    /// in (`clicks::to_the_gateways`). `then` is the gateway the player chose
    /// in the header before that was asked, by address: a yes goes there.
    SignOutGuest {
        to_gateways: bool,
        then: Option<String>,
    },
    /// The host leaving their table, which passes it on or closes it
    /// (DESIGN-v5 §5 "Leaving"), by game id.
    LeaveHosting(String),
    /// The host sending a player away from their waiting table: the game, the
    /// chair, and who sat in it as the question was asked. The gateway
    /// removes nobody else.
    RemovePlayer {
        game: String,
        seat: u32,
        player: String,
    },
    /// A gateway a `baylee:` link proposes, by its origin: not destructive,
    /// but asked the same way, with "Not now" as what `Esc` and a tap beside
    /// the panel do. Carried out by the press itself, which has the mailbox
    /// the address is asked through.
    // Constructed by `lobby::links`; `baylee:` deep links are native-only.
    AddGateway(String),
    WatchFriend(Box<crate::social::friend_table::Follow>),
    /// A friend invite a `baylee:` link brings (`invites::link`), once Central
    /// said who made it: asked as a gateway is, "Not now" what `Esc` and a
    /// tap beside the panel do. Carried out by the press itself, which
    /// takes it up at Central; the question stands until Central answers.
    FriendInvite(Box<super::invites::link::Asked>),
    /// What a draft asks before it does it: leaving, registering the deck for
    /// good, and putting the suggested deck over the player's own.
    Draft(super::drafting::Ask),
    /// Resetting a settings section back to its defaults. Carried out by
    /// `press.rs`, which has `Prefs` and `ClientSettings`.
    ResetSettingsSection(baylee_client_core::settings_map::Section),
    /// The profile picture, which nobody sees any more afterwards
    /// (`account`).
    // PLATFORM(browser): asked by the account page of a Central session.
    RemovePicture,
    /// This display name, which is the account's for good (`account`).
    // PLATFORM(browser): asked by the account page of a Central session.
    TakeName(String),
    /// Every sign-in of the account but this one, and how many there are
    /// (`account`).
    // PLATFORM(browser): asked by the account page of a Central session.
    SignOutOthers(usize),
    /// The deck for the next game holds cards no game takes yet: not a loss
    /// to confirm but a way on, which opens the deck to replace them.
    NotReady {
        deck: String,
    },
    /// Signing out with a chair or an unfinished deck.
    SignOut {
        at_table: bool,
        unsaved: bool,
    },
}

impl Destructive {
    /// What kind of question this is, without what it names (dev-control's
    /// `/state`).
    #[cfg(feature = "dev-control")]
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Destructive::Clear(_) => "clear-deck",
            Destructive::DeleteBuildDeck(_) => "delete-deck",
            Destructive::ForgetGateway(_) => "forget-gateway",
            Destructive::SignOutGuest { .. } => "sign-out-guest",
            Destructive::LeaveHosting(_) => "leave-hosting",
            Destructive::RemovePlayer { .. } => "remove-player",
            Destructive::AddGateway(_) => "add-gateway",
            Destructive::WatchFriend(_) => "watch-friend",
            Destructive::FriendInvite(_) => "friend-invite",
            Destructive::Draft(_) => "draft",
            Destructive::ResetSettingsSection(_) => "reset-settings-section",
            Destructive::RemovePicture => "remove-picture",
            Destructive::TakeName(_) => "take-name",
            Destructive::SignOutOthers(_) => "sign-out-others",
            Destructive::NotReady { .. } => "deck-not-ready",
            Destructive::SignOut { .. } => "sign-out",
        }
    }
}

/// Whether the deck for the next game cannot be taken to one. Asks then
/// whether to repair it, in place of a request the gateway would refuse.
pub(super) fn not_ready(state: &mut LobbyState) -> bool {
    let Some(deck) = state
        .lobby
        .next_deck()
        .filter(|deck| deck.unplayable > 0)
        .map(|deck| deck.id.clone())
    else {
        return false;
    };
    state.confirmation = Some(Destructive::NotReady { deck });
    true
}

pub(super) fn accept(state: &mut LobbyState) -> Option<LobbyRequest> {
    match state.confirmation.take()? {
        Destructive::Clear(id) => {
            if state.lobby.builder().editing() == id.as_deref() {
                state.lobby.builder_mut().clear_deck();
            }
            None
        }
        Destructive::DeleteBuildDeck(id) => {
            // A deck whose first save landed under the question has an id now.
            let deck = state.lobby.builder();
            let visit = deck.visit();
            let id = id.or_else(|| deck.editing().map(str::to_owned));
            state.deck_saves.throw_away(visit);
            state.drafts.forget(&[id.as_deref()]);
            state.lobby.builder_mut().discard_edits();
            state.confirm_leave = false;
            state.read_book(Chapter::Decks);
            let refresh = state.lobby.close_builder();
            if let Some(id) = id {
                if let Some(index) = state.lobby.decks().iter().position(|d| d.id == id) {
                    let _ = state.lobby.stage_delete(index);
                    state.undo = Some(super::decks::Undo {
                        kind: super::decks::UndoKind::Delete,
                        left: super::decks::UNDO_SECS,
                    });
                    refresh
                } else {
                    Some(LobbyRequest::DeleteDeck { deck_id: id })
                }
            } else {
                refresh
            }
        }
        Destructive::ForgetGateway(url) => {
            state.forget_gateway(&url);
            None
        }
        Destructive::SignOutGuest { .. }
        | Destructive::SignOut { .. }
        | Destructive::AddGateway(_)
        | Destructive::WatchFriend(_)
        | Destructive::ResetSettingsSection(_)
        | Destructive::FriendInvite(_) => None,
        Destructive::Draft(ask) => {
            super::drafting::answer(state, ask);
            None
        }
        Destructive::LeaveHosting(game) => state.lobby.leave_table(&game),
        Destructive::NotReady { deck } => {
            let index = state.lobby.decks().iter().position(|d| d.id == deck)?;
            state.commander_pick = None;
            state.build = crate::buildui::BuildUi::opened();
            state.build.repair = true;
            state.lobby.edit_deck(index)
        }
        Destructive::RemovePlayer { game, seat, player } => {
            let request = state.lobby.remove_player(&game, seat, &player);
            if request.is_none() && state.lobby.busy() {
                // Something else is under way, the list's own reading for
                // one: the question stands until it can be answered.
                state.confirmation = Some(Destructive::RemovePlayer { game, seat, player });
            } else if request.is_none() {
                state
                    .lobby
                    .tell_refusal(Phrase::RemovePlayerGone, &[&player]);
            }
            request
        }
        Destructive::RemovePicture => {
            crate::account::remove_picture(state);
            None
        }
        Destructive::TakeName(name) => {
            crate::account::take_name(state, name);
            None
        }
        Destructive::SignOutOthers(_) => {
            crate::account::sign_out_others(state);
            None
        }
    }
}

/// The handle of the guest a question is about.
fn guest_handle(state: &LobbyState) -> &str {
    state
        .lobby
        .kept_guest()
        .map_or("", |kept| kept.handle.as_str())
}

#[allow(clippy::too_many_lines)]
pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
) {
    let Some(action) = &state.confirmation else {
        return;
    };
    let lang = state.lobby.lang();
    if let Destructive::AddGateway(url) = action {
        draw_proposal(commands, root, state, fonts, metrics, url);
        return;
    }
    if let Destructive::Draft(ask) = action {
        draw_draft(commands, root, state, fonts, metrics, *ask);
        return;
    }
    let mut chosen = String::new();
    let deck_title = {
        let trimmed = state.lobby.builder().name().trim();
        if trimmed.is_empty() {
            Phrase::BuildUntitled.text(lang)
        } else {
            trimmed
        }
    };
    let many = match action {
        Destructive::SignOutOthers(many) => many.to_string(),
        _ => String::new(),
    };
    let (phrase, name, said) = match action {
        Destructive::Clear(_) => (
            Phrase::ClearDeckQuestion,
            deck_title,
            Phrase::DestructiveHint,
        ),
        Destructive::DeleteBuildDeck(_) => (
            Phrase::DeleteDeckQuestion,
            deck_title,
            Phrase::DestructiveHint,
        ),
        Destructive::ForgetGateway(url) => {
            chosen = super::gateway::title_of(state, url);
            (
                Phrase::ForgetGatewayQuestion,
                chosen.as_str(),
                Phrase::ForgetGatewayHint,
            )
        }
        Destructive::SignOutGuest {
            to_gateways: false, ..
        } => (
            Phrase::GuestSignOutQuestion,
            guest_handle(state),
            Phrase::GuestSignOutHint,
        ),
        Destructive::SignOutGuest {
            to_gateways: true, ..
        } => (
            Phrase::GuestSwitchGatewayQuestion,
            "",
            Phrase::GuestSwitchGatewayHint,
        ),
        Destructive::SignOut { at_table: true, .. } => {
            (Phrase::SignOutAtTable, "", Phrase::SignOutTableHint)
        }
        Destructive::SignOut { .. } => (Phrase::BuildDiscardQuestion, "", Phrase::BuildDiscardBody),
        Destructive::LeaveHosting(game) => (
            Phrase::LeaveHostingQuestion,
            state
                .lobby
                .games()
                .iter()
                .find(|g| &g.id == game)
                .map_or("", |g| g.name.as_str()),
            Phrase::LeaveHostingHint,
        ),
        Destructive::NotReady { .. } => (Phrase::DeckNotReady, "", Phrase::DeckNotReadyHint),
        Destructive::RemovePlayer { player, .. } => (
            Phrase::RemovePlayerQuestion,
            player.as_str(),
            Phrase::RemovePlayerHint,
        ),
        Destructive::ResetSettingsSection(section) => (
            Phrase::SettingsResetSectionQuestion,
            section.name().text(lang),
            Phrase::SettingsResetSectionHint,
        ),
        Destructive::RemovePicture => {
            (Phrase::PictureRemoveQuestion, "", Phrase::PictureRemoveHint)
        }
        Destructive::TakeName(name) => (Phrase::NameQuestion, name.as_str(), Phrase::NameHint),
        Destructive::SignOutOthers(_) => (
            Phrase::SignOutOthersQuestion,
            many.as_str(),
            Phrase::SignOutOthersHint,
        ),
        Destructive::Draft(_) => unreachable!("drawn by `draw_draft`"),
        Destructive::AddGateway(_) => unreachable!("drawn by `draw_proposal`"),
        Destructive::WatchFriend(visit) => {
            let kind = DialogKind::Proposal;
            let panel = modal(
                commands,
                root,
                metrics,
                Press::Shared(SharedPress::CancelDestructive),
                kind,
            );
            let head = dialog_header(
                commands,
                fonts,
                metrics,
                &visit.question(lang),
                Some(&visit.gateway),
                kind,
            );
            let cancel = split_button(
                commands,
                fonts,
                metrics,
                Phrase::ActCancel.text(lang),
                Press::Shared(SharedPress::CancelDestructive),
                SplitTone::Neutral,
                true,
            );
            let yes = split_button(
                commands,
                fonts,
                metrics,
                baylee_client_core::social::ChatPhrase::WatchFriendGame.text(lang),
                Press::Shared(SharedPress::ConfirmDestructive),
                SplitTone::Accent,
                !state.lobby.busy(),
            );
            let actions = dialog_actions(commands, &[cancel, yes]);
            commands.entity(panel).add_children(&[head, actions]);
            return;
        }
        Destructive::FriendInvite(asked) => {
            draw_invite(commands, root, state, fonts, metrics, asked);
            return;
        }
    };
    let unready = match action {
        Destructive::NotReady { deck } => state.lobby.decks().iter().find(|d| &d.id == deck),
        _ => None,
    };
    // None of them deletes anything, though a name is taken for good.
    let (kind, tone) = match action {
        Destructive::TakeName(_) | Destructive::SignOutOthers(_) | Destructive::NotReady { .. } => {
            (DialogKind::Warning, SplitTone::Accent)
        }
        _ => (DialogKind::Destructive, SplitTone::Danger),
    };
    let panel = modal(
        commands,
        root,
        metrics,
        Press::Shared(SharedPress::CancelDestructive),
        kind,
    );
    if unready.is_some() {
        // It names cards, and a phone on its side has more room across.
        commands
            .entity(panel)
            .entry::<Node>()
            .and_modify(|mut node| node.max_width = px(620));
    }
    let subtitle = match action {
        Destructive::ForgetGateway(url) if chosen != *url => Some(url.as_str()),
        Destructive::SignOutGuest {
            to_gateways: true, ..
        } => Some(guest_handle(state)),
        _ => unready.map(|deck| deck.name.as_str()),
    };
    let head = dialog_header(
        commands,
        fonts,
        metrics,
        &phrase.fill(lang, &[name]),
        subtitle,
        kind,
    );
    let (both, ready, comes);
    let mut body = said.text(lang);
    if matches!(
        action,
        Destructive::SignOut {
            at_table: true,
            unsaved: true
        }
    ) {
        both = format!("{body}\n{}", Phrase::BuildDiscardBody.text(lang));
        body = &both;
    }
    if let Some(deck) = unready {
        let many = client_core::lobby::shelf::unplayable_badge(lang, deck.unplayable);
        // An older gateway says how many, and not which.
        let names = super::http::named_cards(
            deck.missing
                .iter()
                .map(|card| baylee_core::ids::CardIndex::new(*card)),
        );
        ready = if names.is_empty() {
            format!("{many}\n{body}")
        } else {
            format!("{many}: {names}\n{body}")
        };
        body = &ready;
    }
    let soon = unready.is_some_and(|deck| super::preview::any_comes(&deck.missing));
    if soon {
        comes = format!("{body}\n{}", Phrase::CardsSoon.text(lang));
        body = &comes;
    }
    let hint = dialog_body(commands, fonts, metrics, body);
    if soon {
        commands.entity(hint).insert(crate::shellkit::waiting::Soon);
    }
    if let Some(deck) = unready.filter(|deck| !deck.missing.is_empty()) {
        let strip = missing_strip(commands, &deck.missing);
        commands.entity(hint).insert_child(0, strip);
    }
    let cancel = split_button(
        commands,
        fonts,
        metrics,
        Phrase::ActCancel.text(lang),
        Press::Shared(SharedPress::CancelDestructive),
        SplitTone::Neutral,
        true,
    );
    let yes_phrase = match action {
        Destructive::ForgetGateway(_) | Destructive::RemovePlayer { .. } => Phrase::SeatRemove,
        Destructive::DeleteBuildDeck(_) => Phrase::Delete,
        Destructive::NotReady { .. } => Phrase::DeckRepair,
        Destructive::SignOutGuest {
            to_gateways: true, ..
        } => Phrase::ShellSwitchGateway,
        Destructive::RemovePicture => Phrase::PictureRemove,
        Destructive::TakeName(_) => Phrase::NameTake,
        Destructive::SignOutOthers(_) | Destructive::SignOut { .. } => Phrase::ShellSignOut,
        Destructive::ResetSettingsSection(_) => Phrase::SettingsResetSectionConfirm,
        _ => Phrase::ConfirmOk,
    };
    let can_confirm = !state.lobby.busy() || matches!(action, Destructive::ResetSettingsSection(_));
    let yes = split_button(
        commands,
        fonts,
        metrics,
        yes_phrase.text(lang),
        Press::Shared(SharedPress::ConfirmDestructive),
        tone,
        can_confirm,
    );
    if !can_confirm {
        commands.entity(yes).insert((
            crate::shellkit::controls::Disabled,
            super::hint::HoverHint(Phrase::VeilTalking.text(lang).to_string()),
        ));
    }
    let actions = dialog_actions(commands, &[cancel, yes]);
    commands.entity(panel).add_children(&[head, hint, actions]);
}

/// A draft's question: what follows in one sentence, and the way that changes
/// nothing first.
fn draw_draft(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    ask: super::drafting::Ask,
) {
    use super::drafting::Ask;
    let lang = state.lobby.lang();
    let dealt = state.draft.dealt();
    let (kind, tone, title, said, stay, go) = match ask {
        // Nothing is given up any more, only the way back to the results.
        Ask::Leave if state.draft.finished() => (
            DialogKind::Proposal,
            SplitTone::Accent,
            Phrase::DraftDone,
            Phrase::DraftLeaveDone,
            Phrase::DraftStay,
            Phrase::DraftLeave,
        ),
        Ask::Leave => (
            DialogKind::Destructive,
            SplitTone::Danger,
            Phrase::DraftTitle,
            if dealt {
                Phrase::DraftLeaveAsk
            } else {
                Phrase::DraftLeavePod
            },
            Phrase::DraftStay,
            Phrase::DraftLeave,
        ),
        Ask::Ready => (
            DialogKind::Proposal,
            SplitTone::Accent,
            Phrase::DraftBuildTitle,
            Phrase::DraftReadyAsk,
            Phrase::DraftKeepBuilding,
            Phrase::DraftReady,
        ),
        Ask::Suggest => (
            DialogKind::Proposal,
            SplitTone::Accent,
            Phrase::DraftBuildTitle,
            Phrase::DraftAutoAsk,
            Phrase::DraftKeepBuilding,
            Phrase::DraftReplace,
        ),
    };
    let cancel = Press::Shared(SharedPress::CancelDestructive);
    let panel = modal(commands, root, metrics, cancel, kind);
    let head = dialog_header(commands, fonts, metrics, title.text(lang), None, kind);
    let hint = dialog_body(commands, fonts, metrics, said.text(lang));
    let stay = split_button(
        commands,
        fonts,
        metrics,
        stay.text(lang),
        cancel,
        SplitTone::Neutral,
        true,
    );
    let go = split_button(
        commands,
        fonts,
        metrics,
        go.text(lang),
        Press::Shared(SharedPress::ConfirmDestructive),
        tone,
        true,
    );
    let actions = dialog_actions(commands, &[stay, go]);
    commands.entity(panel).add_children(&[head, hint, actions]);
}

/// A link's gateway, asked about: the address in full as it would be saved,
/// what a gateway is and is not given, which list it joins; "Not now" and
/// "Add gateway". Nothing in it comes from the link but the address.
fn draw_proposal(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    url: &str,
) {
    let lang = state.lobby.lang();
    let panel = modal(
        commands,
        root,
        metrics,
        Press::Shared(SharedPress::CancelDestructive),
        DialogKind::Proposal,
    );
    let head = dialog_header(
        commands,
        fonts,
        metrics,
        &Phrase::LinkGatewayQuestion.fill(lang, &[url]),
        None,
        DialogKind::Proposal,
    );
    let hint = dialog_body(commands, fonts, metrics, Phrase::LinkGatewayHint.text(lang));
    let joins = if state.central_ready() {
        Phrase::LinkGatewayJoinsAccount
    } else {
        Phrase::LinkGatewayJoinsDevice
    };
    let list = note(commands, fonts, metrics, joins.text(lang));
    let not_now = split_button(
        commands,
        fonts,
        metrics,
        Phrase::LinkNotNow.text(lang),
        Press::Shared(SharedPress::CancelDestructive),
        SplitTone::Neutral,
        true,
    );
    let can_add = !state.lobby.busy() && state.adding.is_none();
    let add = split_button(
        commands,
        fonts,
        metrics,
        Phrase::LinkGatewayAdd.text(lang),
        Press::Shared(SharedPress::ConfirmDestructive),
        SplitTone::Accent,
        can_add,
    );
    if !can_add {
        commands.entity(add).insert((
            crate::shellkit::controls::Disabled,
            super::hint::HoverHint(Phrase::VeilTalking.text(lang).to_string()),
        ));
    }
    let actions = dialog_actions(commands, &[not_now, add]);
    commands
        .entity(panel)
        .add_children(&[head, hint, list, actions]);
}

/// A friend invite a link brought (`invites::link`), asked about: who made
/// it, with their disc, until when it holds, what being friends means and
/// the greeting they wrote; "Not now" and "Accept". The name, the greeting
/// and the date are Central's, never the link's: the link carries only the
/// code. Accept is held, with the veil's hint, while Central takes it up.
fn draw_invite(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    asked: &super::invites::link::Asked,
) {
    use baylee_client_core::social::invites;
    let lang = state.lobby.lang();
    let inviter = asked.inviter();
    let panel = modal(
        commands,
        root,
        metrics,
        Press::Shared(SharedPress::CancelDestructive),
        DialogKind::Proposal,
    );
    let disc = crate::shellkit::avatar::disc(commands, fonts, &inviter, 44.0);
    let valid = Phrase::InviteLinkValid.fill(
        lang,
        &[&invites::when(
            asked.preview.expires_at,
            super::invites::link::local_offset(),
            lang,
        )],
    );
    let head = headed(
        commands,
        fonts,
        metrics,
        disc,
        &Phrase::InviteLinkTitle.fill(lang, &[&inviter]),
        Some(&valid),
    );
    let body = dialog_body(commands, fonts, metrics, Phrase::InviteLinkBody.text(lang));
    let mut kids = vec![head, body];
    // The greeting is the inviter's own words: plain text in quotes under
    // its caption, never a link or anything the client acts on.
    if let Some(greeting) = asked.preview.note.as_deref() {
        kids.push(note(
            commands,
            fonts,
            metrics,
            Phrase::InviteLinkNote.text(lang),
        ));
        kids.push(
            commands
                .spawn((
                    Text::new(Phrase::InviteLinkGreeting.fill(lang, &[greeting])),
                    tf(fonts, metrics.text),
                    TextColor(tokens::INK.with_alpha(0.86)),
                    Node {
                        width: percent(100),
                        padding: UiRect::left(px(12)),
                        border: UiRect::left(px_fixed(2.0)),
                        ..default()
                    },
                    BorderColor::all(tokens::ACCENT.with_alpha(0.55)),
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
    let not_now = split_button(
        commands,
        fonts,
        metrics,
        Phrase::LinkNotNow.text(lang),
        Press::Shared(SharedPress::CancelDestructive),
        SplitTone::Neutral,
        true,
    );
    let can_accept = !state.invite_link.taking();
    let accept = split_button(
        commands,
        fonts,
        metrics,
        Phrase::InviteLinkAccept.text(lang),
        Press::Shared(SharedPress::ConfirmDestructive),
        SplitTone::Accent,
        can_accept,
    );
    if !can_accept {
        commands.entity(accept).insert((
            crate::shellkit::controls::Disabled,
            super::hint::HoverHint(Phrase::VeilTalking.text(lang).to_string()),
        ));
    }
    kids.push(dialog_actions(commands, &[not_now, accept]));
    commands.entity(panel).add_children(&kids);
}

/// The sign-in from baylee.app (`central::pairing`), over Central's sign-in:
/// while the page is asked, the code it shows beside its Approve; then whom
/// the session signs in as, with Cancel and Sign in. Cancel is what `Esc`
/// and a tap beside the panel do, at every stage; no key says yes. Nothing
/// in it comes from the link: the code is the client's own, the name
/// Central's.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn draw_pairing(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
) {
    use super::central::pairing::Stage;
    let Some(pairing) = state.pairing() else {
        return;
    };
    let lang = state.lobby.lang();
    let cancel_press = Press::Shared(SharedPress::PairCancel);
    let panel = modal(commands, root, metrics, cancel_press, DialogKind::Proposal);
    let (title, body, code) = match &pairing.stage {
        Stage::Claiming => (
            Phrase::PairTitle.fill(lang, &[]),
            Phrase::PairClaiming,
            None,
        ),
        Stage::Finishing => (
            Phrase::PairTitle.fill(lang, &[]),
            Phrase::PairFinishing,
            None,
        ),
        Stage::Waiting { code } => (
            Phrase::PairWaitingTitle.fill(lang, &[]),
            Phrase::PairWaitingHint,
            Some(code.as_str()),
        ),
        Stage::Asking { who } => (
            Phrase::PairQuestion.fill(lang, &[who.as_str()]),
            Phrase::PairQuestionHint,
            None,
        ),
    };
    let mut kids = vec![
        dialog_header(commands, fonts, metrics, &title, None, DialogKind::Proposal),
        dialog_body(commands, fonts, metrics, body.text(lang)),
    ];
    if let Some(code) = code {
        kids.push(code_line(commands, fonts, metrics, code));
    }
    if let Some(gateway) = pairing.gateway.as_deref() {
        kids.push(note(commands, fonts, metrics, gateway));
    }
    let mut buttons = vec![split_button(
        commands,
        fonts,
        metrics,
        Phrase::ActCancel.text(lang),
        cancel_press,
        SplitTone::Neutral,
        true,
    )];
    if matches!(pairing.stage, Stage::Asking { .. }) {
        buttons.push(split_button(
            commands,
            fonts,
            metrics,
            Phrase::SignIn.text(lang),
            Press::Shared(SharedPress::PairSignIn),
            SplitTone::Accent,
            true,
        ));
    }
    kids.push(dialog_actions(commands, &buttons));
    commands.entity(panel).add_children(&kids);
}

/// The pairing's comparison code, large and centred: the one thing the
/// player compares with the page.
// PLATFORM(browser): a page signs in by itself and is never paired.
#[cfg(not(target_arch = "wasm32"))]
fn code_line(commands: &mut Commands, fonts: &UiFonts, metrics: Metrics, code: &str) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(14), px(10)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(code),
            tf_bold(fonts, metrics.head * 1.6),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id()
}

/// Why a table's list turned a deck away, a line a reason. It stands over
/// whatever screen the deck was brought from, because the door may be a
/// room's, the Play screen's or an invite's.
pub(super) fn draw_refusal(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
) {
    let Some(refusal) = state.lobby.refusal() else {
        return;
    };
    let lang = state.lobby.lang();
    let panel = modal(
        commands,
        root,
        metrics,
        Press::Shared(SharedPress::CloseRefusal),
        DialogKind::Warning,
    );
    let name = baylee_client_core::deckcheck::format_name(&refusal.list, lang);
    let title = dialog_header(
        commands,
        fonts,
        metrics,
        &Phrase::RefusedTitle.fill(lang, &[name]),
        None,
        DialogKind::Warning,
    );
    // A hundred-card deck can bring a hundred reasons: they scroll between
    // the heading and the way out.
    let reasons = commands
        .spawn((
            Node {
                width: percent(100),
                max_height: Val::Vh(62.0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::axes(px(14), px(12)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            BorderColor::all(tokens::BORDER),
            super::Scrollable(super::List::Check),
            ScrollPosition::default(),
        ))
        .id();
    for line in state.lobby.refusal_lines() {
        let said = note(commands, fonts, metrics, &line);
        commands.entity(reasons).add_child(said);
    }
    let advice = note(
        commands,
        fonts,
        metrics,
        Phrase::RulesRefusedAdvice.text(lang),
    );
    commands.entity(reasons).add_child(advice);
    commands.entity(reasons).insert(Pickable::default());
    let reasons_band = super::scrollbars::band_when_needed(
        commands,
        reasons,
        metrics.frame == super::Frame::Compact,
    );
    let close = split_button(
        commands,
        fonts,
        metrics,
        Phrase::ShellClose.text(lang),
        Press::Shared(SharedPress::CloseRefusal),
        SplitTone::Accent,
        true,
    );
    let actions = dialog_actions(commands, &[close]);
    commands
        .entity(panel)
        .add_children(&[title, reasons_band, actions]);
}

#[derive(Clone, Copy)]
enum DialogKind {
    Destructive,
    Proposal,
    Warning,
}

#[derive(Clone, Copy)]
enum SplitTone {
    Neutral,
    Danger,
    Accent,
}

/// A confirmation's shade over the whole screen (`surfaces::sheet`), which
/// cancels when tapped, and the opaque panel on it.
fn modal(
    commands: &mut Commands,
    root: Entity,
    metrics: Metrics,
    cancel: Press,
    kind: DialogKind,
) -> Entity {
    let rim = match kind {
        DialogKind::Destructive => BorderColor {
            top: tokens::DANGER.with_alpha(0.54),
            right: tokens::DANGER.with_alpha(0.34),
            bottom: tokens::DANGER.with_alpha(0.34),
            left: tokens::DANGER.with_alpha(0.34),
        },
        DialogKind::Warning => BorderColor {
            top: tokens::GOLD.with_alpha(0.54),
            right: tokens::GOLD.with_alpha(0.34),
            bottom: tokens::GOLD.with_alpha(0.34),
            left: tokens::GOLD.with_alpha(0.34),
        },
        DialogKind::Proposal => crate::shellkit::glass::rim(),
    };
    let panel = commands
        .spawn((
            Role::Opaque,
            Node {
                width: percent(100),
                max_width: px(460),
                flex_direction: FlexDirection::Column,
                row_gap: px(14),
                padding: UiRect::all(px(22)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground(crate::shellkit::glass::Density::Reading),
            rim,
            crate::shellkit::surfaces::elevation_card(),
            Press::Shared(SharedPress::PickerNothing),
        ))
        .id();
    let shade = crate::shellkit::surfaces::sheet(commands, panel);
    commands
        .entity(shade)
        .insert((GlobalZIndex(tokens::z::SHEET + 2), cancel))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.padding = UiRect {
                left: px_fixed(metrics.pad),
                right: px_fixed(metrics.pad),
                top: px_fixed(56.0 + metrics.pad),
                bottom: px_fixed(metrics.pad),
            };
        });
    commands.entity(root).add_child(shade);
    panel
}

fn dialog_header(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    title_text: &str,
    subtitle: Option<&str>,
    kind: DialogKind,
) -> Entity {
    let (badge_bg, badge_border, badge_fg, glyph) = match kind {
        DialogKind::Destructive => (
            tokens::DANGER.with_alpha(0.16),
            tokens::DANGER.with_alpha(0.44),
            tokens::DANGER,
            "\u{f2ed}",
        ),
        DialogKind::Proposal => (
            tokens::PRIMARY.with_alpha(0.55),
            tokens::PRIMARY_EDGE.with_alpha(0.65),
            tokens::ACCENT,
            "\u{f0c1}",
        ),
        DialogKind::Warning => (
            tokens::GOLD.with_alpha(0.16),
            tokens::GOLD.with_alpha(0.46),
            tokens::GOLD,
            "\u{f071}",
        ),
    };
    let badge = commands
        .spawn((
            Node {
                width: px(38),
                height: px(38),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(badge_bg),
            BorderColor::all(badge_border),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(glyph),
            crate::hud::icon_tf(fonts, (metrics.head - 1.0).max(14.0)),
            TextColor(badge_fg),
            Pickable::IGNORE,
        ))
        .id();
    headed(commands, fonts, metrics, badge, title_text, subtitle)
}

/// A dialog's head: `badge` (a kind's glyph, or a person's disc) beside
/// the title and, under it, a quieter line.
fn headed(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    badge: Entity,
    title_text: &str,
    subtitle: Option<&str>,
) -> Entity {
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(12),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let col = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(title_text),
            tf_bold(fonts, metrics.head),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(col).add_child(title);
    if let Some(sub) = subtitle {
        let sub_node = commands
            .spawn((
                Text::new(sub),
                tf(fonts, (metrics.small - 1.0).max(11.0)),
                TextColor(tokens::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(col).add_child(sub_node);
    }
    commands.entity(head).add_children(&[badge, col]);
    head
}

/// The cards a deck waits for, small and side by side; pointing at one shows
/// it large.
fn missing_strip(commands: &mut Commands, cards: &[u32]) -> Entity {
    let pictures: Vec<Entity> = cards
        .iter()
        .take(baylee_core::deckdigest::MISSING)
        .map(|card| {
            let hover = super::hover_of_index(*card);
            let picture =
                super::thumbnails::spawn_sized(commands, &hover, px(30), px(42), px_fixed(3.0));
            commands
                .entity(picture)
                .insert((hover, Pickable::default()));
            picture
        })
        .collect();
    commands
        .spawn((
            Node {
                width: percent(100),
                column_gap: px(5),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&pictures)
        .id()
}

fn dialog_body(commands: &mut Commands, fonts: &UiFonts, metrics: Metrics, text: &str) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                padding: UiRect::axes(px(14), px(12)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.058, 0.040, 0.024, 0.52)),
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(text),
            tf(fonts, metrics.text),
            TextColor(tokens::INK.with_alpha(0.90)),
            Pickable::IGNORE,
        ))
        .id()
}

fn dialog_actions(commands: &mut Commands, buttons: &[Entity]) -> Entity {
    let row = commands
        .spawn((
            crate::shellkit::surfaces::ModalFoot,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(10),
                margin: UiRect::top(px(4)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(buttons);
    row
}

fn split_tone_colors(tone: SplitTone, enabled: bool) -> (Color, Color, Color, Color, Color) {
    let fg = if enabled {
        tokens::INK
    } else {
        tokens::DISABLED
    };
    match tone {
        SplitTone::Neutral => (
            tokens::CONTROL,
            tokens::SELECTED,
            tokens::BORDER,
            tokens::ACCENT,
            fg,
        ),
        SplitTone::Danger => (
            if enabled {
                tokens::DANGER
            } else {
                tokens::CONTROL
            },
            Color::srgba(0.92, 0.28, 0.36, 0.98),
            if enabled {
                tokens::DANGER.with_alpha(0.75)
            } else {
                tokens::BORDER
            },
            tokens::INK,
            fg,
        ),
        SplitTone::Accent => (
            if enabled {
                tokens::PRIMARY
            } else {
                tokens::CONTROL
            },
            tokens::SELECTED,
            if enabled {
                tokens::PRIMARY_EDGE
            } else {
                tokens::BORDER
            },
            tokens::ACCENT,
            fg,
        ),
    }
}

fn split_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    label: &str,
    press: Press,
    tone: SplitTone,
    enabled: bool,
) -> Entity {
    let (bg, hover_bg, border, hover_border, fg) = split_tone_colors(tone, enabled);
    let mut node = commands.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(100),
            height: px(metrics.tap.max(40.0)),
            padding: UiRect::axes(px(14), px(8)),
            column_gap: px(8),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px_fixed(1.0)),
            border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    ));
    if enabled {
        node.insert((
            press,
            Role::Button,
            crate::shellkit::surfaces::elevation_control(),
            Feel::tinting_to(bg, hover_bg),
            FeelBorder {
                rest: border,
                hot: hover_border,
                press: hover_border,
            },
            crate::ambience::FeelShadow,
            Sheen,
        ));
    } else {
        node.insert((
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::shellkit::surfaces::elevation_control_disabled(),
            crate::shellkit::controls::Disabled,
        ));
    }
    let id = node
        .with_child((
            Text::new(label),
            tf_bold(fonts, metrics.text),
            TextColor(fg),
            Pickable::IGNORE,
        ))
        .id();
    super::button_style::icon(commands, fonts, id, press, metrics.small);
    id
}

/// The account's deletion (#292), over the settings screen: the question,
/// what goes, the password box for an account that has one, what the
/// gateway said to the last try, and the two answers.
///
/// Drawn from the lobby's own state ([`Lobby::deleting_account`]) rather
/// than from [`Destructive`], because it types into a field and answers the
/// gateway, and both of those are the lobby's.
pub(super) fn draw_deletion(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
) {
    let lobby = &state.lobby;
    let Some(deletion) = lobby.deleting_account() else {
        return;
    };
    let lang = lobby.lang();
    let panel = modal(
        commands,
        root,
        metrics,
        Press::Settings(SettingsPress::CancelAccountDeletion),
        DialogKind::Destructive,
    );
    let question = Phrase::DeleteAccountQuestion.fill(lang, &[lobby.account_name()]);
    let title = dialog_header(
        commands,
        fonts,
        metrics,
        &question,
        None,
        DialogKind::Destructive,
    );
    let said = if lobby.guest() {
        Phrase::DeleteGuestHint
    } else if lobby.central_bound() {
        Phrase::DeleteGatewayDataHint
    } else {
        Phrase::DeleteAccountHint
    };
    let hint = dialog_body(commands, fonts, metrics, said.text(lang));
    commands.entity(panel).add_children(&[title, hint]);
    if lobby.deletion_needs_password() {
        let field = Field::AccountPassword;
        let box_ = text_field(
            commands,
            fonts,
            metrics,
            Phrase::Password.text(lang),
            &FieldLook {
                buffer: lobby.buffer(field),
                focused: lobby.focus() == field,
                mask: Some(super::Masked {
                    field: Some(field),
                    shown: lobby.showing(field),
                }),
                press: Press::Shared(SharedPress::Focus(field)),
                lead: Some(super::field::lead_glyph::LOCK),
                hint: None,
                tail: None,
            },
        );
        commands.entity(panel).add_child(box_);
    }
    if let Some(refusal) = &deletion.refusal {
        let refusal = commands
            .spawn((
                Text::new(refusal.clone()),
                tf(fonts, metrics.small),
                TextColor(tokens::DANGER),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(panel).add_child(refusal);
    }
    let cancel = split_button(
        commands,
        fonts,
        metrics,
        Phrase::ActCancel.text(lang),
        Press::Settings(SettingsPress::CancelAccountDeletion),
        SplitTone::Neutral,
        true,
    );
    let can_delete = !lobby.busy();
    let yes = split_button(
        commands,
        fonts,
        metrics,
        Phrase::DeleteAccountConfirm.text(lang),
        Press::Settings(SettingsPress::ConfirmAccountDeletion),
        SplitTone::Danger,
        can_delete,
    );
    if !can_delete {
        commands.entity(yes).insert((
            crate::shellkit::controls::Disabled,
            super::hint::HoverHint(Phrase::VeilTalking.text(lang).to_string()),
        ));
    }
    let actions = dialog_actions(commands, &[cancel, yes]);
    commands.entity(panel).add_child(actions);
}
