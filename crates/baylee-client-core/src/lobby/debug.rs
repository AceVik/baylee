//! Diagnostic summaries must never expose credentials or private request payloads.

use super::{Lobby, LobbyEvent, LobbyRequest, Performer, SeatHandover};
use std::fmt;

impl fmt::Debug for SeatHandover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SeatHandover")
            .field("game_id", &self.game_id)
            .field("seat", &self.seat)
            .field("seat_token", &"<redacted>")
            .field("local", &self.local)
            .finish()
    }
}

impl fmt::Debug for Performer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Nobody => "Nobody",
            Self::Gateway(_) => "Gateway(<redacted>)",
            Self::Guest(_) => "Guest(<redacted>)",
            Self::Offline => "Offline",
            Self::Central => "Central",
        })
    }
}

impl fmt::Debug for Lobby {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // An allowlist also protects future form fields and pending requests.
        f.debug_struct("Lobby")
            .field("screen", &self.screen)
            .field("focus", &self.focus)
            .field("busy", &self.busy())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for LobbyRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Exhaustiveness makes new variants choose a diagnostic label explicitly.
        // No request payload is safe to log by default, including private decks.
        let name = match self {
            Self::Library(_) => "Library",
            Self::Register { .. } => "Register",
            Self::LogIn { .. } => "LogIn",
            Self::ChangePassword { .. } => "ChangePassword",
            Self::PlayAsGuest { .. } => "PlayAsGuest",
            Self::LogOut { .. } => "LogOut",
            Self::Depart { .. } => "Depart",
            Self::ListDecks => "ListDecks",
            Self::LoadPool => "LoadPool",
            Self::LoadPrintings { .. } => "LoadPrintings",
            Self::LoadDeck { .. } => "LoadDeck",
            Self::SaveDeck { .. } => "SaveDeck",
            Self::ListBanlists => "ListBanlists",
            Self::LoadBanlist { .. } => "LoadBanlist",
            Self::CopyBanlist { .. } => "CopyBanlist",
            Self::SaveBanlist { .. } => "SaveBanlist",
            Self::DeleteBanlist { .. } => "DeleteBanlist",
            Self::ChooseRoomList { .. } => "ChooseRoomList",
            Self::ChooseRoomRules { .. } => "ChooseRoomRules",
            Self::LoadRoomList { .. } => "LoadRoomList",
            Self::LoadChairDecks { .. } => "LoadChairDecks",
            Self::SetChairDecks { .. } => "SetChairDecks",
            Self::DeleteDeck { .. } => "DeleteDeck",
            Self::DeleteAccount { .. } => "DeleteAccount",
            Self::ListGames(_) => "ListGames",
            Self::ListSeats => "ListSeats",
            Self::CreateGame { .. } => "CreateGame",
            Self::JoinGame { .. } => "JoinGame",
            Self::TakeSeat { .. } => "TakeSeat",
            Self::SetSeat { .. } => "SetSeat",
            Self::Seating { .. } => "Seating",
            Self::RemovePlayer { .. } => "RemovePlayer",
            Self::McpOffer { .. } => "McpOffer",
            Self::RenameTeam { .. } => "RenameTeam",
            Self::ConfigureRoom { .. } => "ConfigureRoom",
            Self::SetReady { .. } => "SetReady",
            Self::StartGame { .. } => "StartGame",
            Self::HandOver { .. } => "HandOver",
            Self::LeaveGame { .. } => "LeaveGame",
            Self::Rematch { .. } => "Rematch",
            Self::HostedProfiles => "HostedProfiles",
            Self::OrderHosted { .. } => "OrderHosted",
            Self::CancelHosted { .. } => "CancelHosted",
        };
        f.debug_struct(name).finish_non_exhaustive()
    }
}

impl fmt::Debug for LobbyEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Library(_) => "Library",
            Self::Registered => "Registered",
            Self::LoggedIn { .. } => "LoggedIn",
            Self::BearerRenewed { .. } => "BearerRenewed",
            Self::GuestIn(_) => "GuestIn",
            Self::LoggedOut => "LoggedOut",
            Self::Decks(_) => "Decks",
            Self::Pool { .. } => "Pool",
            Self::BlockedCards(_) => "BlockedCards",
            Self::PoolFacts(_) => "PoolFacts",
            Self::PoolFactsUnavailable => "PoolFactsUnavailable",
            Self::Printings { .. } => "Printings",
            Self::DeckLoaded { .. } => "DeckLoaded",
            Self::Banlists(_) => "Banlists",
            Self::Banlist(..) => "Banlist",
            Self::Bans(_) => "Bans",
            Self::RoomList(_) => "RoomList",
            Self::ChairDecks(_) => "ChairDecks",
            Self::BanlistDeleted(_) => "BanlistDeleted",
            Self::DeckRefused(_) => "DeckRefused",
            Self::DeckSaved { .. } => "DeckSaved",
            Self::DeckDeleted => "DeckDeleted",
            Self::AccountDeleted => "AccountDeleted",
            Self::Left => "Left",
            Self::Games(_) => "Games",
            Self::Seats(_) => "Seats",
            Self::Moved => "Moved",
            Self::Seated(_) => "Seated",
            Self::ChallengeSeated { .. } => "ChallengeSeated",
            Self::TowerSeated { .. } => "TowerSeated",
            Self::HostedProfiles(_) => "HostedProfiles",
            Self::PasswordChangeNeeded => "PasswordChangeNeeded",
            Self::Banned { .. } => "Banned",
            Self::Failed(_) => "Failed",
            Self::TableGone => "TableGone",
            Self::GatewayLost => "GatewayLost",
        };
        f.debug_struct(name).finish_non_exhaustive()
    }
}
