//! Personal events are changes between successive owner projections. Never
//! infer a purchase from a click, duplicate a reward on a refresh or quote
//! text from another player's chat in the system log.
use crate::WorldClient;
use baylee_world_protocol::{ChatChannel, ChatMessage, Item, Notice, Snapshot, Words, Zone};
use std::collections::VecDeque;

const HISTORY_LIMIT: usize = 100;

/// Keep structured facts so rendering can use the current language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogEntry {
    /// Initial area or successful travel.
    Entered(Zone),
    /// Accepted a quest.
    QuestAccepted(Words),
    /// The required battle has been won.
    QuestObjective(Words),
    /// Turned in a quest.
    QuestCompleted(Words),
    /// An item was added and its price debited.
    Purchased {
        /// Received gear.
        item: Item,
        /// Amount spent.
        gold: u32,
    },
    /// An encounter awarded a previously unowned item.
    Loot(Item),
    /// Put on an owned item.
    Equipped(Item),
    /// Returned an item to inventory.
    Unequipped(Item),
    /// The two changes were committed together.
    Exchanged {
        /// Item given up.
        give: Item,
        /// Item received.
        receive: Item,
    },
    /// Net proceeds, including quest and encounter rewards.
    Gold(u32),
    /// Earned the starter upgrade.
    Card,
    /// Invitation from the named leader.
    Invitation(String),
    /// A companion entered the group.
    Joined(String),
    /// A companion left the group.
    Left(String),
    /// No longer in a group.
    PartyEnded,
    /// Ready check against this enemy.
    Challenge(Words),
    /// A server status with no corresponding inventory or quest delta.
    Notice(Notice),
}

fn append<T>(entries: &mut VecDeque<T>, value: T) {
    if entries.len() >= HISTORY_LIMIT {
        entries.pop_front();
    }
    entries.push_back(value);
}

impl WorldClient {
    fn record(&mut self, entry: LogEntry) {
        append(&mut self.log, entry);
        self.log_received = self.log_received.wrapping_add(1);
        self.chat_revision = self.chat_revision.wrapping_add(1);
    }

    pub(super) fn record_notice(&mut self, notice: Notice) {
        // These three acknowledgements precede a richer owner projection.
        if !matches!(
            notice,
            Notice::Completed | Notice::Purchased | Notice::Exchanged
        ) {
            self.record(LogEntry::Notice(notice));
        }
    }

    pub(super) fn record_message(&mut self, message: ChatMessage) {
        let Some(view) = &self.view else { return };
        if view.battling {
            return;
        }
        // The gateway authenticates the account handle. Only the public
        // avatar ID joins that handle to a possibly different hero name.
        let visible = match message.channel {
            ChatChannel::Zone => view.actors.iter().any(|a| a.id == message.author),
            ChatChannel::Party => {
                view.party.iter().any(|m| m.id == view.me.id)
                    && view.party.iter().any(|m| m.id == message.author)
            }
        };
        if visible && message.valid() {
            append(&mut self.chat, message);
            self.chat_received = self.chat_received.wrapping_add(1);
            self.chat_revision = self.chat_revision.wrapping_add(1);
        }
    }

    /// Remove lines no longer in scope, including newly blocked senders.
    pub fn retain_chat(&mut self, keep: impl FnMut(&ChatMessage) -> bool) {
        let old = self.chat.len();
        self.chat.retain(keep);
        if old != self.chat.len() {
            self.chat_revision = self.chat_revision.wrapping_add(1);
        }
    }

    pub(super) fn clear_history(&mut self) {
        self.chat.clear();
        self.log.clear();
        self.chat_revision = self.chat_revision.wrapping_add(1);
    }

    pub(super) fn record_view(&mut self, next: &Snapshot) {
        let Some(old) = self.view.as_deref() else {
            self.record(LogEntry::Entered(next.me.zone));
            return;
        };
        if old.me.id != next.me.id {
            self.clear_history();
            self.record(LogEntry::Entered(next.me.zone));
            return;
        }
        let moved = old.me.zone != next.me.zone;
        let disbanded = old.party.first().map(|m| m.id) != next.party.first().map(|m| m.id);
        let mut changes = Vec::new();
        if moved {
            changes.push(LogEntry::Entered(next.me.zone));
        }
        progress(old, next, &mut changes);
        party(old, next, &mut changes);
        if moved || disbanded {
            self.retain_chat(|line| match line.channel {
                ChatChannel::Zone => !moved,
                ChatChannel::Party => !disbanded,
            });
        }
        for entry in changes {
            self.record(entry);
        }
    }
}

fn progress(old: &Snapshot, next: &Snapshot, changes: &mut Vec<LogEntry>) {
    let (a, b) = (&old.me, &next.me);
    if a.active != b.active {
        if let Some(q) = old
            .quest
            .as_ref()
            .filter(|q| a.active == Some(q.id) && b.completed.contains(&q.id))
        {
            changes.push(LogEntry::QuestCompleted(q.title.clone()));
        }
        if let Some(q) = next.quest.as_ref().filter(|q| b.active == Some(q.id)) {
            changes.push(LogEntry::QuestAccepted(q.title.clone()));
        }
    }
    if !a.won
        && b.won
        && let Some(q) = &next.quest
    {
        changes.push(LogEntry::QuestObjective(q.title.clone()));
    }
    if let Some(&receive) = b.inventory.iter().find(|i| !a.inventory.contains(i)) {
        if let Some(&give) = a.inventory.iter().find(|i| !b.inventory.contains(i)) {
            changes.push(LogEntry::Exchanged { give, receive });
        } else if a.gold > b.gold {
            changes.push(LogEntry::Purchased {
                item: receive,
                gold: a.gold - b.gold,
            });
        } else if b.victories > a.victories {
            changes.push(LogEntry::Loot(receive));
        }
    }
    // A replacement is committed in one snapshot. List the displaced gear
    // first so the final line describes what the character now wears.
    for &item in &a.equipped {
        if !b.equipped.contains(&item) {
            changes.push(LogEntry::Unequipped(item));
        }
    }
    for &item in &b.equipped {
        if !a.equipped.contains(&item) {
            changes.push(LogEntry::Equipped(item));
        }
    }
    if b.gold > a.gold {
        changes.push(LogEntry::Gold(b.gold - a.gold));
    }
    if b.earned && !a.earned {
        changes.push(LogEntry::Card);
    }
}

fn party(old: &Snapshot, next: &Snapshot, changes: &mut Vec<LogEntry>) {
    if let Some(from) = &next.invitation
        && old.invitation.as_ref().map(|m| m.id) != Some(from.id)
    {
        changes.push(LogEntry::Invitation(from.name.clone()));
    }
    if !old.party.is_empty() && next.party.is_empty() {
        changes.push(LogEntry::PartyEnded);
    } else {
        for who in &next.party {
            if who.id != next.me.id && !old.party.iter().any(|m| m.id == who.id) {
                changes.push(LogEntry::Joined(who.name.clone()));
            }
        }
        for who in &old.party {
            if who.id != next.me.id && !next.party.iter().any(|m| m.id == who.id) {
                changes.push(LogEntry::Left(who.name.clone()));
            }
        }
    }
    if let Some(check) = next.proposal
        && old.proposal != Some(check)
        && let Some(npc) = next.npcs.iter().find(|n| n.id == check.enemy)
    {
        changes.push(LogEntry::Challenge(npc.name.clone()));
    }
}
