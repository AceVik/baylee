//! Adventure seam between the native connection, the HUD and 3D presentation.
//! Dropping the resource on logout also drops every outstanding intent.
#![forbid(unsafe_code)]
mod journal;
use baylee_world_protocol::{Appearance, ChatMessage, Command, Event, Notice, Snapshot};
use bevy::prelude::*;
pub use journal::LogEntry;
use std::collections::VecDeque;

/// Run HUD input before any world picking.
#[derive(SystemSet, Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct WorldUiSet;

/// Phase of the world presentation within Baylee.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub enum Phase {
    /// Dormant.
    #[default]
    Off,
    /// Waiting for an authenticated projection.
    Connecting,
    /// Creating a new character.
    Editor,
    /// Walking or interacting.
    Exploring,
    /// A table owns the screen.
    Duel,
    /// Connection interrupted.
    Failed,
}

/// Shared desktop presentation state. No authentication data lives here.
#[derive(Resource, Default)]
#[allow(clippy::struct_excessive_bools)] // Independent preferences, input capture and navigation.
pub struct WorldClient {
    /// Which presentation owns the screen.
    pub phase: Phase,
    /// True if the interface language is German.
    pub german: bool,
    /// Honor the desktop accessibility preference in the scene.
    pub reduce_motion: bool,
    /// Last confirmed projection.
    pub view: Option<Box<Snapshot>>,
    /// Live editor preview.
    pub appearance: Appearance,
    /// Selected deck.
    pub starter: u8,
    /// Editor zoom multiplier, zero means natural size.
    pub preview_zoom: f32,
    /// Rotation in radians relative to facing the viewer.
    pub preview_yaw: f32,
    /// HUD has captured pointer or keyboard input.
    pub blocked: bool,
    /// Active server-authorized conversation.
    pub dialogue: Option<u16>,
    /// Incremented on each approved conversation, even with the same speaker.
    pub conversation: u64,
    /// Most recent server status. UI may clear after displaying.
    pub notice: Option<Notice>,
    /// Player requested to return to the lobby.
    pub exit: bool,
    /// Monotonic revision for rebuilding HUD on a full snapshot or notice.
    pub revision: u64,
    /// Pending commands for the native transport.
    pub outbox: VecDeque<Command>,
    /// Recent live messages, oldest first. Never part of saved state.
    pub chat: VecDeque<ChatMessage>,
    /// Confirmed personal events for this visit, oldest first.
    pub log: VecDeque<LogEntry>,
    /// Separate invalidation for either feed, including pruned messages.
    pub chat_revision: u64,
    /// Total received messages this visit, including evicted ones.
    pub chat_received: u64,
    /// Total personal events this visit, including evicted ones.
    pub log_received: u64,
}

impl WorldClient {
    /// Queue intent without letting a path drag starve interaction commands.
    pub fn send(&mut self, command: Command) {
        if matches!(command, Command::Move(_))
            && matches!(self.outbox.back(), Some(Command::Move(_)))
        {
            self.outbox.pop_back();
        }
        if self.outbox.len() < 32 {
            self.outbox.push_back(command);
        } else {
            self.notice = Some(Notice::Interrupted);
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Apply a projection. The transport handles seat tickets directly.
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Create => {
                self.clear_history();
                self.view = None;
                self.dialogue = None;
                self.phase = Phase::Editor;
            }
            Event::View(view) => {
                self.record_view(&view);
                if self.phase != Phase::Duel {
                    self.phase = Phase::Exploring;
                }
                if self.view.as_ref().is_none_or(|v| v.me.zone != view.me.zone) || view.battling {
                    self.dialogue = None;
                }
                self.view = Some(view);
            }
            Event::Dialogue(id) => {
                self.dialogue = Some(id);
                self.conversation = self.conversation.wrapping_add(1);
            }
            Event::Notice(notice) => {
                self.record_notice(notice);
                self.notice = Some(notice);
            }
            Event::Chat(message) => {
                self.record_message(message);
                return;
            }
            Event::Seat { .. } => return,
            Event::Motion { zone, actors, npcs } => {
                let Some(view) = self.view.as_mut().filter(|v| v.me.zone == zone) else {
                    return;
                };
                for pos in actors {
                    if pos.id == view.me.id {
                        view.me.at = pos.at;
                    }
                    if let Some(actor) = view.actors.iter_mut().find(|a| a.id == pos.id) {
                        actor.at = pos.at;
                    }
                }
                for pos in npcs {
                    if let Some(npc) = view.npcs.iter_mut().find(|a| a.id == pos.id) {
                        npc.at = pos.at;
                    }
                }
                return;
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests;
