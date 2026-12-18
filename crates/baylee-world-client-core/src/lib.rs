//! Adventure seam between the native connection, the HUD and 3D presentation.
//! Dropping the resource on logout also drops every outstanding intent.
#![forbid(unsafe_code)]
mod journal;
use baylee_world_protocol::{
    Appearance, ChatMessage, Command, Event, Notice, NpcPosition, Position, Snapshot, Words,
};
use bevy::prelude::*;
pub use journal::LogEntry;
use std::collections::VecDeque;

/// Run HUD input before any world picking.
#[derive(SystemSet, Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct WorldUiSet;

/// Prize under the cursor in the active region, cleared on capture or exit.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq)]
pub struct GroundHover(pub Option<baylee_world_protocol::Prize>);

/// Which four landmarks the creator is adjusting in the close-up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FaceGroup {
    /// Face, jaw, chin and cheeks.
    Contours,
    /// Eye shape and brow position.
    Eyes,
    /// Nose and mouth.
    Profile,
}

/// A temporary close-up of the current draft. No saved hero enters this mode.
#[derive(Clone, Copy)]
pub struct FaceEditor {
    /// Active group of controls.
    pub group: FaceGroup,
    /// Restore the previous framing when returning to the outfit.
    pub previous_zoom: f32,
}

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

/// Safe, local explanation of a refused world connection. Neither response
/// text nor credentials cross from the network into the presentation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionFailure {
    /// The gateway did not accept the current session.
    Unauthorized,
    /// The session may not enter the world.
    Forbidden,
    /// The world protocol differs from the client's.
    Incompatible,
    /// The gateway is limiting new connections.
    Busy,
    /// The world is not currently accepting connections.
    Unavailable,
}

/// Local atlas selection. The server still chooses both travel endpoints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AtlasTrip {
    /// Approach a particular exit in the current region.
    Exit(baylee_world_protocol::Zone, baylee_world_protocol::Zone),
    /// Approach this hero's temporary gate before returning.
    Return(baylee_world_protocol::ReturnPortal),
    /// Travel between discovered waypoints, anchored to the region that opened the map.
    Waypoint(baylee_world_protocol::Zone, baylee_world_protocol::Zone),
}

impl AtlasTrip {
    /// Recheck a displayed choice against the latest owner projection.
    #[must_use]
    pub fn matches_view(self, view: &Snapshot) -> bool {
        self.departure(view).is_some()
    }

    /// Site to approach and the one command to issue there. The realm
    /// chooses the landing point and authorises each transfer.
    #[must_use]
    pub fn departure(self, view: &Snapshot) -> Option<(baylee_world_protocol::Point, Command)> {
        if view.battling || view.paused || view.committed() {
            return None;
        }
        let here = view.me.zone;
        match self {
            Self::Exit(from, to) if from == here => {
                let gate = view.exits.iter().find(|gate| gate.to == to)?;
                let edge = gate.trail_end();
                let action = if edge == gate.at {
                    Command::Travel
                } else {
                    Command::Move(edge)
                };
                Some((gate.at, action))
            }
            Self::Return(place)
                if here == baylee_world_protocol::Zone::Town && view.me.portal == Some(place) =>
            {
                Some((place.town, Command::TownPortal))
            }
            Self::Waypoint(from, to)
                if from == here
                    && to != here
                    && view.routes.contains(to)
                    && view.me.has_waypoint(to) =>
            {
                Some((view.waypoint(), Command::Waypoint(to)))
            }
            _ => None,
        }
    }
}

/// Shared desktop presentation state. No authentication data lives here.
#[derive(Resource, Default)]
#[allow(clippy::struct_excessive_bools)] // Independent preferences, input capture and navigation.
pub struct WorldClient {
    /// A portal click requests the destination picker on the next HUD frame.
    pub open_atlas: bool,
    /// One-shot handoff from the map to the movement controller.
    pub atlas_trip: Option<AtlasTrip>,
    /// Public avatar requested by a scene, roster or chat click.
    pub social: Option<uuid::Uuid>,
    /// Private bookmarks of the current hero.
    pub friends: Vec<baylee_world_protocol::Friend>,
    /// Incoming friendly challenge.
    pub duel_invitation: Option<baylee_world_protocol::DuelInvitation>,
    /// One-shot request to open the whisper composer.
    pub whisper: Option<(uuid::Uuid, String)>,
    /// Local movement target. No movement authority is transferred.
    pub following: Option<uuid::Uuid>,
    /// Private guild directory and invitation for the selected character.
    pub guild: Option<baylee_world_protocol::GuildView>,
    /// Which presentation owns the screen.
    pub phase: Phase,
    /// Last admission error, cleared on the next authenticated projection.
    pub connection_failure: Option<ConnectionFailure>,
    /// True if the interface language is German.
    pub german: bool,
    /// Honor the desktop accessibility preference in the scene.
    pub reduce_motion: bool,
    /// Last confirmed projection.
    pub view: Option<Box<Snapshot>>,
    /// Town market projection for the current character only.
    pub market: Option<baylee_world_protocol::MarketView>,
    /// Live editor preview.
    pub appearance: Appearance,
    /// Local detail controls, present only during creation.
    pub face_editor: Option<FaceEditor>,
    /// Owner-private summaries, present only in selection mode.
    pub roster: Vec<baylee_world_protocol::Hero>,
    /// Present while previewing a previously created character.
    pub selected: Option<uuid::Uuid>,
    /// Unsubmitted name, never shared with other players.
    pub name: String,
    /// Selected deck.
    pub starter: u8,
    /// Editor zoom multiplier, zero means natural size.
    pub preview_zoom: f32,
    /// Rotation in radians relative to facing the viewer.
    pub preview_yaw: f32,
    /// HUD has captured pointer or keyboard input.
    pub blocked: bool,
    /// Text entry and modal sheets intercept steering independently of pointer hover.
    pub keyboard_blocked: bool,
    /// Render the offscreen equipment preview only while the sheet is visible.
    pub bag_open: bool,
    /// The shell's deck builder owns input until it returns to Adventure.
    /// The connection keeps receiving projections in the exploring phase.
    pub deck_builder: bool,
    /// Active server-authorized conversation.
    pub dialogue: Option<u16>,
    /// The current speaker's contextual line, replacing their usual opener.
    pub greeting: Option<Words>,
    /// Quest to show directly after a confirmed handover in this conversation.
    pub follow_up: Option<u16>,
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
    /// Resolve a public ID, preferring current character names over chat handles.
    pub fn player_name(&self, id: uuid::Uuid) -> Option<&str> {
        let view = self.view.as_ref()?;
        view.actors
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.as_str())
            .or_else(|| {
                view.party
                    .iter()
                    .find(|m| m.id == id)
                    .map(|m| m.name.as_str())
            })
            .or_else(|| {
                self.friends
                    .iter()
                    .find(|f| f.id == id)
                    .map(|f| f.name.as_str())
            })
            .or_else(|| {
                self.guild
                    .as_ref()?
                    .guild
                    .as_ref()?
                    .members
                    .iter()
                    .find(|m| m.id == id)
                    .map(|m| m.name.as_str())
            })
            .or_else(|| {
                self.chat
                    .iter()
                    .rev()
                    .find(|line| line.author == id)
                    .map(|line| line.name.as_str())
            })
    }

    /// An editor or a different owner ends the previous session. Do not send
    /// even an `EndDialogue` for the old speaker on the new hero's connection.
    fn clear_owner(&mut self) {
        self.outbox.clear();
        self.dialogue = None;
        self.greeting = None;
        self.follow_up = None;
        self.market = None;
        self.open_atlas = false;
        self.atlas_trip = None;
        self.social = None;
        self.friends.clear();
        self.duel_invitation = None;
        self.following = None;
        self.whisper = None;
        self.clear_history();
        self.view = None;
    }

    /// Leave the close-up, preserving the sculpted appearance.
    pub fn close_face_editor(&mut self) {
        if let Some(editor) = self.face_editor.take() {
            self.preview_zoom = editor.previous_zoom;
        }
    }

    fn enter_editor(&mut self) {
        self.clear_owner();
        self.close_face_editor();
        self.name.clear();
        self.phase = Phase::Editor;
    }

    fn open_dialogue(&mut self, id: u16, greeting: Option<Words>) {
        self.follow_up = None;
        self.greeting = greeting;
        self.dialogue = Some(id);
        self.conversation = self.conversation.wrapping_add(1);
    }

    /// Release a conversation exactly once, including a walking NPC's hold.
    pub fn end_dialogue(&mut self) {
        if let Some(id) = self.dialogue.take() {
            self.greeting = None;
            self.follow_up = None;
            self.send(Command::EndDialogue(id));
        }
    }

    fn update_dialogue(&mut self, view: &Snapshot) {
        let Some(id) = self.dialogue else { return };
        if view.battling
            || view.committed()
            || view.paused
            || self
                .view
                .as_ref()
                .is_none_or(|v| v.me.zone != view.me.zone || v.me.id != view.me.id)
            || !in_reach(view, id)
        {
            self.end_dialogue();
            return;
        }
        // The server can decline a handover. Only its committed snapshot
        // advances the quest and starts the next voice line.
        if let Some(old) = &self.view
            && let Some(previous) = &old.quest
            && previous.to == id
            && old.me.active == Some(previous.id)
            && view.me.completed.contains(&previous.id)
        {
            self.follow_up = view.quest.as_ref().map(|q| q.id);
            self.conversation = self.conversation.wrapping_add(1);
        }
    }

    /// Queue intent without letting a path drag starve interaction commands.
    pub fn send(&mut self, command: Command) {
        if matches!(command, Command::Move(_) | Command::Steer(_))
            && matches!(
                self.outbox.back(),
                Some(Command::Move(_) | Command::Steer(_))
            )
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

    fn install_view(&mut self, view: Box<Snapshot>) {
        if self.view.as_ref().is_none_or(|old| old.me.id != view.me.id) {
            self.clear_owner();
        }
        if view.battling
            || self
                .view
                .as_ref()
                .is_some_and(|old| old.me.zone != view.me.zone)
        {
            self.social = None;
            self.following = None;
            self.duel_invitation = None;
        }
        self.close_face_editor();
        if !view.me.zone.is_town() {
            self.market = None;
        }
        self.roster.clear();
        self.name.clear();
        self.selected = None;
        self.update_dialogue(&view);
        self.record_view(&view);
        if self.phase != Phase::Duel {
            self.phase = Phase::Exploring;
        }
        self.view = Some(view);
    }

    fn speaker_visible(&self, id: u16) -> bool {
        self.view.as_ref().is_some_and(|view| {
            !view.battling
                && !view.paused
                && !view.committed()
                && view.npcs.iter().any(|npc| npc.id == id)
        })
    }

    /// Apply a projection after the transport has checked [`Event::valid`].
    /// The transport handles seat tickets directly. References to the current
    /// roster and speaker can only be resolved against this visit.
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Market(market) => {
                if self.view.as_ref().is_none_or(|v| !v.me.zone.is_town()) {
                    return;
                }
                self.market = Some(market);
            }
            Event::Create => {
                self.enter_editor();
                self.roster.clear();
                self.selected = None;
            }
            Event::Roster(heroes) => {
                let Some(first) = heroes.first() else { return };
                self.enter_editor();
                self.selected = Some(first.id);
                self.appearance = first.appearance;
                self.starter = first.starter;
                self.roster = heroes;
            }
            Event::View(view) => self.install_view(view),
            Event::Dialogue(id) | Event::Reunion { id, .. } if !self.speaker_visible(id) => {
                return;
            }
            Event::Dialogue(id) => self.open_dialogue(id, None),
            Event::Reunion { id, greeting } => self.open_dialogue(id, Some(greeting)),
            Event::Greeting { id, greeting } => {
                if self.dialogue != Some(id) {
                    return;
                }
                self.greeting = Some(greeting);
            }
            Event::Notice(notice) => {
                self.record_notice(notice);
                self.notice = Some(notice);
            }
            Event::Chat(message) => {
                self.record_message(message);
                return;
            }
            Event::Friends { me, entries } => {
                if self.view.as_ref().is_none_or(|v| v.me.id != me) {
                    return;
                }
                self.friends = entries;
            }
            Event::DuelInvitation(invite) => {
                if let Some(offer) = &invite {
                    let Some(view) = &self.view else { return };
                    let other = &offer.challenger;
                    if view.battling
                        || other.id == view.me.id
                        || other.zone != view.me.zone
                        || !view.actors.iter().any(|a| a.id == other.id && !a.busy)
                    {
                        return;
                    }
                }
                self.duel_invitation = invite;
            }
            Event::Guild(view) => {
                if self.view.as_ref().is_none_or(|v| v.me.id != view.me) || !view.valid() {
                    return;
                }
                let old = self
                    .guild
                    .as_ref()
                    .and_then(|v| v.guild.as_ref())
                    .map(|g| g.id);
                if old != view.guild.as_ref().map(|g| g.id) {
                    self.retain_chat(|line| {
                        line.channel != baylee_world_protocol::ChatChannel::Guild
                    });
                }
                self.guild = Some(view);
            }
            Event::Seat { .. } | Event::Watch { .. } => return,
            Event::Motion { zone, actors, npcs } => {
                let Some(view) = self.view.as_mut().filter(|v| v.me.zone == zone) else {
                    return;
                };
                // A pre-v4 realm still uses compact outdoor maps. Discard
                // the entire delta if even one position exceeds its edge.
                let radius = view.routes.radius(zone);
                if actors.iter().any(|p| !p.at.within(radius))
                    || npcs.iter().any(|p| !p.at.within(radius))
                {
                    return;
                }
                update_positions(view, &actors, &npcs);
                if self.dialogue.is_some_and(|id| !in_reach(view, id)) {
                    self.end_dialogue();
                } else {
                    return;
                }
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }
}

fn in_reach(view: &Snapshot, id: u16) -> bool {
    view.npcs
        .iter()
        .any(|npc| npc.id == id && baylee_world_protocol::near(view.me.at, npc.at))
}

fn update_positions(view: &mut Snapshot, actors: &[Position], npcs: &[NpcPosition]) {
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
}

#[cfg(test)]
mod tests;
