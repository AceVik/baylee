//! Native shell focus, pointer and shortcut handling. A placement click
//! belongs to one surface even on the frame that a sheet closes.

use baylee_client_kit::controls::{self, Disabled};
use baylee_client_table::{
    outside::OuterKeys,
    shellkit::{
        KitHolds,
        focus::{Activated, Current, Stop, TabOrder},
        pointer::Clickable,
    },
    ui_button::{Clicks, UiButton},
};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Command as Intent, Notice, People};
use bevy::{
    ecs::system::SystemParam,
    input::keyboard::{Key, KeyboardInput},
    picking::hover::HoverMap,
    prelude::*,
};

use uuid::Uuid;

use crate::creator::{self, NameFocus, Pick};
use crate::hud::inventory::{BagGesture, Sale, Selection, has_consumable};
use crate::hud::market::{MarketAction, MarketDraft};
use crate::hud::{growth, social, trade};
use crate::{RequestReport, ToggleMusic, chat::WorldChatFocus, projection::npc, shell::Surface};

pub(crate) const DECK_SHORTCUT: &str = "B";
pub(crate) const PORTAL_SHORTCUT: &str = "T";

pub(crate) const ORDER: TabOrder = TabOrder {
    name: "adventure",
    stops: &[
        "hero",
        "hero-new",
        "hero-roster",
        "hero-name",
        "people",
        "look-random",
        "look-reset",
        "gender",
        "face",
        "age",
        "sculpt",
        "sculpt-back",
        "sculpt-before",
        "sculpt-after",
        "sculpt-width",
        "sculpt-jaw",
        "sculpt-chin",
        "sculpt-cheeks",
        "sculpt-eye-size",
        "sculpt-spacing",
        "sculpt-tilt",
        "sculpt-brow",
        "sculpt-nose-width",
        "sculpt-nose-length",
        "sculpt-mouth",
        "sculpt-lips",
        "sculpt-reset",
        "build",
        "height",
        "fullness",
        "cut-before",
        "cut-after",
        "beard",
        "skin",
        "hair",
        "eyes",
        "cloak",
        "deck-before",
        "deck-after",
        "rotate",
        "zoom",
        "enter",
        "interact",
        "town-portal",
        "atlas-trip",
        "atlas-waypoint",
        "journal",
        "quest-tracker",
        "quick-heal",
        "hero-sheet",
        "pouch",
        "character",
        "inventory",
        "growth",
        "growth-rest",
        "growth-plan",
        "growth-plan-path",
        "growth-deck",
        "expedition-expand",
        "expedition-size",
        "expedition-cancel",
        "expedition-confirm",
        "growth-attribute",
        "growth-reset-points",
        "growth-tree",
        "growth-zoom",
        "growth-stats",
        "growth-details",
        "growth-build",
        "growth-filter",
        "growth-jump",
        "growth-node",
        "growth-parent",
        "growth-rune",
        "growth-rune-out",
        "growth-refund",
        "growth-traditions",
        "growth-learn",
        "growth-focus",
        "growth-card",
        "growth-tradition",
        "growth-reset-talents",
        "growth-cancel",
        "growth-confirm",
        "party",
        "party-frame",
        "party-join",
        "party-pass",
        "party-player",
        "nearby-player",
        "friends",
        "friend-player",
        "profile",
        "player-watch",
        "player-rally",
        "player-whisper",
        "player-follow",
        "player-friend",
        "player-invite",
        "player-guild",
        "player-duel",
        "duel-accept",
        "duel-decline",
        "guild",
        "guild-player",
        "guild-nearby",
        "guild-name",
        "guild-found",
        "guild-answer",
        "guild-decline",
        "guild-invite",
        "guild-leave",
        "market",
        "market-refresh",
        "market-tab",
        "market-collect",
        "market-row",
        "market-back",
        "market-next",
        "market-price",
        "market-cancel",
        "market-confirm",
        "map",
        "report",
        "deck-pick",
        "decks",
        "chat-zone",
        "chat-party",
        "chat-guild",
        "chat-whisper",
        "chat-log",
        "chat-minimize",
        "chat-write",
        "chat-send",
        "chat-latest",
        "answer",
        "decline",
        "quest-detail",
        "quests",
        "offers",
        "equipment",
        "bag-item",
        "bag-consume",
        "sell-card",
        "sell-less",
        "sell-more",
        "sell-all",
        "sell",
        "trade",
        "trade-item",
        "trade-remove",
        "trade-select",
        "trade-gold",
        "trade-step",
        "trade-clear",
        "trade-all",
        "trade-done",
        "trade-back",
        "trade-review",
        "barter",
        "confirm",
        "reject",
        "invite",
        "leave",
        "close",
        "music",
        "menu",
        "resume",
        "settings",
        "graphics",
        "master",
        "score",
        "ambient",
        "dialogue",
        "effects",
        "interface",
        "chat-level",
        "battlefield",
        "mute",
        "background",
        "duck",
        "bloom",
        "vignette",
        "shadows",
        "back",
        "exit",
    ],
    modal: false,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Panel {
    #[default]
    None,
    Journal,
    Inventory,
    Growth(growth::Page),
    Party,
    Friends,
    Player(Uuid),
    Guild,
    Market,
    Map,
    Barter(Uuid),
}

impl Panel {
    pub(crate) fn shortcut(self) -> &'static str {
        match self {
            Self::Inventory => "I",
            Self::Growth(_) => "C",
            Self::Journal => "J",
            Self::Party => "P",
            Self::Friends => "F",
            Self::Guild => "G",
            Self::Market => "H",
            Self::Map => "M",
            Self::None | Self::Barter(_) | Self::Player(_) => "",
        }
    }

    fn for_key(key: &Key) -> Option<Self> {
        let Key::Character(letter) = key else {
            return None;
        };
        [
            Self::Journal,
            Self::Inventory,
            Self::Growth(growth::Page::default()),
            Self::Party,
            Self::Friends,
            Self::Guild,
            Self::Market,
            Self::Map,
        ]
        .into_iter()
        .find(|panel| letter.eq_ignore_ascii_case(panel.shortcut()))
    }
}

#[derive(Resource, Default)]
pub(crate) struct Draft {
    pub(crate) plan: Option<growth::Plan>,
    pub(crate) lens: Option<growth::Lens>,
    pub(crate) quest_detail: Option<(u64, u16)>,
    pub(crate) tracker_folded: bool,
    pub(crate) menu: Option<crate::menu::Page>,
    pub(crate) market: MarketDraft,
    pub(crate) guild_name: String,
    pub(crate) guild_confirm: Option<Uuid>,
    pub(crate) panel: Panel,
    pub(crate) selection: Selection,
    pub(crate) message: Option<Notice>,
    expires: f64,
    members: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Dye {
    Skin,
    Hair,
    Eyes,
    Cloak,
}

impl Dye {
    pub(crate) fn stop(self) -> &'static str {
        match self {
            Self::Skin => "skin",
            Self::Hair => "hair",
            Self::Eyes => "eyes",
            Self::Cloak => "cloak",
        }
    }
}

#[derive(Component, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    Menu(crate::menu::Page),
    Switch(crate::menu::Switch),
    Market(MarketAction),
    GuildName,
    FoundGuild,
    LeaveGuild(Uuid),
    DeckBuilder,
    Portal,
    AtlasTrip(baylee_world_client_core::AtlasTrip),
    Creator(Pick),
    People(People),
    Dye(Dye, u8),
    Haircut(bool),
    Starter(bool),
    Rotate,
    Zoom,
    GrowthLens(growth::Lens),
    Preview(growth::Preview),
    Enter,
    Open(Panel),
    Social(Uuid, social::Interaction),
    Sale(Sale),
    QuestDetail(u16),
    SelectConsumable {
        slot: u8,
        item: baylee_world_protocol::Item,
    },
    Trade(trade::Edit),
    Close,
    Music,
    Report,
    ToggleTracker,
    Exit,
    Send(Intent),
}

/// Background copies retain their visual state but never claim keyboard
/// focus or dispatch an action with the same stop as the foreground sheet.
pub(crate) fn read_only(commands: &mut Commands, root: Entity) {
    commands.queue(move |world: &mut World| {
        let descendants: Vec<_> = world
            .query::<&Children>()
            .query(world)
            .iter_descendants(root)
            .collect();
        for entity in descendants {
            if let Some(mut target) = world.get_mut::<Pickable>(entity) {
                *target = Pickable::IGNORE;
            }
            if world.get::<Stop>(entity).is_some() {
                world
                    .entity_mut(entity)
                    .remove::<(Stop, UiButton, Clickable, Action)>();
            }
        }
    });
}

pub(crate) fn button(id: &'static str, action: Action) -> impl Bundle {
    (UiButton, Clickable, Stop::new(ORDER.name, id), action)
}

pub(crate) fn choice(id: &'static str, i: u8, selected: bool, action: Action) -> impl Bundle {
    (
        UiButton,
        Clickable,
        Stop::item(ORDER.name, id, i),
        Current(selected),
        action,
    )
}

impl Draft {
    fn sync(&mut self, client: &mut WorldClient, now: f64) {
        let player = client.social.take();
        if let Some(message) = client.notice.take() {
            self.message = Some(message);
            self.expires = now + 4.0;
        } else if now >= self.expires {
            self.message = None;
        }
        let Some(view) = client
            .view
            .as_deref()
            .filter(|_| client.phase == Phase::Exploring)
        else {
            self.panel = Panel::None;
            self.selection = Selection::default();
            self.quest_detail = None;
            client.end_dialogue();
            return;
        };
        if self.members != view.party.len() {
            self.members = view.party.len();
            if self.message == Some(Notice::Invited) {
                self.message = None;
            }
        }
        if let Panel::Barter(with) = self.panel
            && (view.trade.is_some() || !trade::available(view, with))
        {
            self.panel = if view.party.iter().any(|m| m.id == with) {
                Panel::Party
            } else {
                Panel::None
            };
        }
        let busy = view.battling || view.paused || view.committed();
        let close = busy || client.dialogue.is_some_and(|id| npc(view, id).is_none());
        if self.quest_detail.is_some_and(|(conversation, id)| {
            close
                || client.dialogue.is_none()
                || conversation != client.conversation
                || view.quest.as_ref().map(|quest| quest.id) != Some(id)
        }) {
            self.quest_detail = None;
        }
        if busy || client.dialogue.is_some() {
            self.panel = Panel::None;
        } else if self.menu.is_none()
            && let Some(id) = player
            && id != view.me.id
            && client.player_name(id).is_some()
        {
            self.panel = Panel::Player(id);
        } else if let Panel::Player(id) = self.panel
            && (id == view.me.id || client.player_name(id).is_none())
        {
            self.panel = Panel::None;
        }
        self.selection
            .sync(view, self.panel, client.dialogue.filter(|_| !close));
        if close {
            client.end_dialogue();
        }
    }

    fn perform(&mut self, client: &mut WorldClient, action: Action) {
        match action {
            Action::AtlasTrip(trip)
                if self.panel == Panel::Map
                    && client.phase == Phase::Exploring
                    && client
                        .view
                        .as_deref()
                        .is_some_and(|view| trip.matches_view(view)) =>
            {
                client.atlas_trip = Some(trip);
                self.panel = Panel::None;
            }
            Action::Social(id, interaction) if self.panel == Panel::Player(id) => {
                if interaction.apply(client, id) {
                    self.panel = Panel::None;
                }
            }
            Action::Market(action) if self.panel == Panel::Market => {
                self.market.apply(client, action);
            }
            Action::FoundGuild if self.panel == Panel::Guild => {
                client.send(Intent::Guild(baylee_world_protocol::GuildCommand::Found(
                    self.guild_name.clone(),
                )));
            }
            Action::LeaveGuild(id) if self.panel == Panel::Guild => {
                if self.guild_confirm == Some(id) {
                    self.guild_confirm = None;
                    client.send(Intent::Guild(baylee_world_protocol::GuildCommand::Leave(
                        id,
                    )));
                } else {
                    self.guild_confirm = Some(id);
                }
                client.revision = client.revision.wrapping_add(1);
            }
            Action::Exit => client.exit = true,
            Action::Close => {
                client.end_dialogue();
                self.panel = Panel::None;
                self.selection = Selection::default();
            }
            action if client.phase == Phase::Editor => creator::edit(client, action),
            Action::GrowthLens(lens) if matches!(self.panel, Panel::Growth(_)) => {
                self.lens = Some(lens);
            }
            Action::Preview(edit) => {
                if let (Panel::Growth(page), Some(view)) = (self.panel, client.view.as_deref()) {
                    edit.apply(&mut self.plan, &view.me, page);
                    self.panel = Panel::Growth(page.after_change());
                }
            }
            Action::Open(panel) if client.phase == Phase::Exploring => {
                if panel == Panel::Market {
                    self.market.open(client);
                }
                client.end_dialogue();
                self.selection = Selection::default();
                self.panel = panel;
            }
            Action::Sale(sale) if client.dialogue == Some(sale.npc) => {
                self.selection.sale = Some(sale);
            }
            Action::QuestDetail(id)
                if client.dialogue.is_some()
                    && client
                        .view
                        .as_deref()
                        .and_then(|view| view.quest.as_ref())
                        .is_some_and(|quest| quest.id == id) =>
            {
                let selected = (client.conversation, id);
                self.quest_detail = (self.quest_detail != Some(selected)).then_some(selected);
            }
            Action::SelectConsumable { slot, item }
                if self.panel == Panel::Inventory && client.phase == Phase::Exploring =>
            {
                self.selection.consumable = Some((slot, item));
            }
            Action::Trade(edit) if matches!(self.panel, Panel::Barter(_)) => {
                if let Some(view) = client.view.as_deref() {
                    self.selection.barter.apply(&view.me, edit);
                }
            }
            Action::Send(intent) if client.phase == Phase::Exploring => {
                self.send(client, intent);
            }
            _ => {}
        }
    }

    fn send(&mut self, client: &mut WorldClient, intent: Intent) {
        if self.plan.is_some() && matches!(self.panel, Panel::Growth(_)) {
            return;
        }
        if let Intent::Barter { with, .. } = &intent {
            if self.panel != Panel::Barter(*with)
                || client
                    .view
                    .as_deref()
                    .and_then(|view| self.selection.barter.request(view, *with))
                    .as_ref()
                    != Some(&intent)
            {
                return;
            }
            self.selection.barter = trade::OfferDraft::default();
            self.panel = Panel::None;
        }
        if let Intent::Respond { offer, accept } = &intent
            && client.view.as_deref().is_none_or(|view| {
                view.trade.is_none_or(|deal| {
                    deal.id != *offer || (*accept && !trade::can_accept(view, deal))
                })
            })
        {
            return;
        }
        if let Intent::Ready { check, .. } = &intent
            && client.view.as_deref().is_none_or(|view| {
                view.committed() || view.proposal.is_none_or(|offer| offer.id != *check)
            })
        {
            return;
        }
        if let Intent::AnswerDuel {
            challenger,
            invitation,
            ..
        } = &intent
            && client
                .duel_invitation
                .as_ref()
                .is_none_or(|offer| offer.id != *invitation || offer.challenger.id != *challenger)
        {
            return;
        }
        if let Intent::Consume { slot, item } = &intent
            && (!matches!(self.panel, Panel::Inventory | Panel::None)
                || client.dialogue.is_some()
                || self.menu.is_some()
                || client.view.as_deref().is_none_or(|view| {
                    view.battling
                        || view.paused
                        || view.committed()
                        || view.me.current_life() == view.me.max_life()
                        || !has_consumable(&view.me, *slot, *item)
                }))
        {
            return;
        }
        if matches!(intent, Intent::Progress { .. } | Intent::ExpandDeck { .. }) {
            let Panel::Growth(page) = self.panel else {
                return;
            };
            let Some(view) = client.view.as_deref() else {
                return;
            };
            if !page.accepts_intent(view, &intent) {
                return;
            }
            self.panel = Panel::Growth(page.after_change());
        }
        if matches!(intent, Intent::Sell { .. } | Intent::SellCard { .. }) {
            if !self.selection.confirms(client, &intent) {
                return;
            }
            self.selection.sale = None;
        }
        let close = matches!(intent, Intent::Accept(_) | Intent::Challenge(_));
        client.send(intent);
        if close {
            client.end_dialogue();
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct Controls<'w, 's> {
    roots: Query<'w, 's, Entity, With<Surface>>,
    hover: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    clicks: Clicks<'w, 's, Action>,
    gestures: MessageReader<'w, 's, BagGesture>,
    stops: Query<'w, 's, &'static Action, Without<Disabled>>,
    activated: MessageReader<'w, 's, Activated>,
    keyboard: MessageReader<'w, 's, KeyboardInput>,
    keys: Option<Res<'w, ButtonInput<Key>>>,
    chat: Res<'w, WorldChatFocus>,
    name: Res<'w, NameFocus>,
    holds: Res<'w, KitHolds>,
    outside: Res<'w, OuterKeys>,
    toggle: MessageWriter<'w, ToggleMusic>,
    report: MessageWriter<'w, RequestReport>,
    settings: ResMut<'w, baylee_client_table::settings::ClientSettings>,
}

fn dismiss(client: &mut WorldClient, draft: &mut Draft, modal: bool) {
    if client.phase == Phase::Editor && client.face_editor.is_some() {
        client.close_face_editor();
    } else if client.phase == Phase::Editor
        && client.selected.is_none()
        && !client.roster.is_empty()
    {
        creator::edit(client, Action::Creator(Pick::Roster));
    } else if !modal && matches!(client.phase, Phase::Exploring | Phase::Editor) {
        draft.menu = Some(crate::menu::Page::Home);
        client.blocked = true;
        client.keyboard_blocked = true;
    } else {
        draft.perform(client, if modal { Action::Close } else { Action::Exit });
        client.bag_open = draft.panel == Panel::Inventory;
    }
}

#[derive(Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "one flag for each shortcut the frame saw"
)]
struct Shortcuts {
    amount: Vec<trade::Edit>,
    interact: bool,
    escape: bool,
    panel: Option<Panel>,
    quick: Option<u8>,
    builder: bool,
    portal: bool,
}

impl Shortcuts {
    /// Opening the deck builder or using a portal consumes the whole frame.
    fn exclusive_action(
        &self,
        client: &mut WorldClient,
        clicks: &[Action],
        modifiers: bool,
    ) -> bool {
        if client.keyboard_blocked {
            return false;
        }
        let shortcut = !modifiers && clicks.is_empty();
        if shortcut
            && self.interact
            && let Some(prompt) = client
                .view
                .as_deref()
                .and_then(crate::projection::Prompt::nearby)
        {
            use crate::projection::Prompt;
            match prompt {
                Prompt::Waypoint => client.open_atlas = true,
                Prompt::Talk(id) => client.send(Intent::Talk(id)),
                Prompt::Challenge(id) => client.send(Intent::Challenge(id)),
                Prompt::Watch(id) => client.send(Intent::Watch(id)),
                Prompt::Portal(_) => client.send(Intent::TownPortal),
                Prompt::Travel(_) => client.send(Intent::Travel),
                Prompt::Trail(trip) => client.atlas_trip = Some(trip),
            }
            client.blocked = true;
            client.keyboard_blocked = true;
            return true;
        }
        if clicks.contains(&Action::DeckBuilder) || (self.builder && shortcut) {
            client.deck_builder = true;
            client.blocked = true;
            client.keyboard_blocked = true;
            return true;
        }
        if (clicks.contains(&Action::Portal) || (self.portal && shortcut))
            && let Some(intent) = client
                .view
                .as_deref()
                .and_then(crate::projection::portal_action)
        {
            client.blocked = true;
            client.keyboard_blocked = true;
            client.send(intent);
            return true;
        }
        false
    }
}

impl Controls<'_, '_> {
    fn shortcuts(
        &self,
        client: &mut WorldClient,
        draft: &mut Draft,
        keys: &Shortcuts,
        clicks: &[Action],
        busy: bool,
        modal: bool,
    ) -> bool {
        if keys.escape {
            if !matches!(draft.panel, Panel::Barter(_)) || !draft.selection.barter.back() {
                dismiss(client, draft, modal);
            }
            return true;
        }
        let chord = self
            .keys
            .as_ref()
            .is_some_and(|keys| keys.any_pressed([Key::Control, Key::Alt, Key::Super, Key::Meta]));
        if draft.selection.barter.typing() {
            // Some layouts need Shift for digits. Enter commits the field
            // alone, even if a focused button was activated on this frame.
            if !chord {
                for &edit in &keys.amount {
                    draft.perform(client, Action::Trade(edit));
                }
            }
            return !keys.amount.is_empty() || clicks.is_empty();
        }
        let modifiers = chord
            || self
                .keys
                .as_ref()
                .is_some_and(|keys| keys.pressed(Key::Shift));
        if keys.exclusive_action(client, clicks, modifiers) {
            return true;
        }
        if !busy && clicks.is_empty() && !modifiers {
            if let Some(slot) = keys.quick
                && !modal
            {
                client.send(Intent::UseDeck(slot));
            }
            if let Some(panel) = keys.panel
                && client.dialogue.is_none()
            {
                client.blocked = true;
                let action = if panel == draft.panel
                    || matches!((panel, draft.panel), (Panel::Growth(_), Panel::Growth(_)))
                {
                    Action::Close
                } else {
                    Action::Open(panel)
                };
                draft.perform(client, action);
            }
        }
        false
    }

    fn read(&mut self) -> (Shortcuts, Vec<Action>) {
        let mut keys = Shortcuts::default();
        for event in self.keyboard.read().filter(|key| key.state.is_pressed()) {
            if let Some(edit) = trade::Edit::key(&event.logical_key)
                && (!event.repeat || edit == trade::Edit::Erase)
            {
                keys.amount.push(edit);
            }
            if event.repeat {
                continue;
            }
            keys.escape |= event.logical_key == Key::Escape;
            keys.panel = keys.panel.or_else(|| Panel::for_key(&event.logical_key));
            if let Key::Character(key) = &event.logical_key {
                keys.builder |= key.eq_ignore_ascii_case(DECK_SHORTCUT);
                keys.interact |= key.eq_ignore_ascii_case("e");
                keys.portal |= key.eq_ignore_ascii_case(PORTAL_SHORTCUT);
                keys.quick = keys.quick.or_else(|| match key.as_str() {
                    "1" => Some(0),
                    "2" => Some(1),
                    "3" => Some(2),
                    _ => None,
                });
            }
        }
        let mut clicks = self.clicks.read();
        clicks.extend(
            self.gestures
                .read()
                .map(|event| Action::Send(event.0.clone())),
        );
        let pressed = self
            .activated
            .read()
            .filter(|event| event.by_key)
            .filter_map(|event| self.stops.get(event.entity).ok().cloned());
        clicks.extend(pressed);
        (keys, clicks)
    }

    fn menu_input(
        &mut self,
        client: &mut WorldClient,
        draft: &mut Draft,
        page: crate::menu::Page,
        escape: bool,
        action: Option<&Action>,
    ) {
        client.blocked = true;
        client.keyboard_blocked = true;
        if !matches!(client.phase, Phase::Editor | Phase::Exploring)
            || client
                .view
                .as_ref()
                .is_some_and(|v| v.committed() || v.battling)
        {
            draft.menu = None;
        } else if !self.holds.0 {
            if escape {
                draft.menu = page.back();
            } else {
                match action {
                    Some(Action::Close) => draft.menu = None,
                    Some(Action::Menu(next)) => draft.menu = Some(*next),
                    Some(Action::Switch(switch)) => switch.apply(&mut self.settings),
                    Some(Action::Exit) => client.exit = true,
                    _ => {}
                }
            }
        }
    }
}

pub(crate) fn handle(
    client: Option<ResMut<WorldClient>>,
    time: Res<Time>,
    mut draft: ResMut<Draft>,
    mut controls: Controls,
) {
    let (keys, clicks) = controls.read();
    let Some(mut client) = client.filter(|c| !matches!(c.phase, Phase::Off | Phase::Duel)) else {
        if draft.menu.is_some()
            || draft.panel != Panel::None
            || draft.message.is_some()
            || draft.members != 0
        {
            *draft = Draft::default();
        }
        return;
    };
    // Drain our input readers even while the shell owns the screen. A
    // builder shortcut (especially Escape) must never replay on return.
    if client.deck_builder {
        client.blocked = true;
        client.keyboard_blocked = true;
        client.bag_open = false;
        return;
    }
    // The realm still advances underneath the report, including changes
    // that can invalidate a trade or close a conversation.
    draft.sync(&mut client, time.elapsed_secs_f64());
    // A click can also blur the chat composer. Honour it on that first
    // click, before the chat's one-frame shortcut guard, and consume it.
    if controls.outside.report || (!controls.holds.0 && clicks.contains(&Action::Report)) {
        if !controls.outside.report {
            controls.report.write(RequestReport);
        }
        client.blocked = true;
        client.keyboard_blocked = true;
        return;
    }
    if let Some(plan) = draft.plan
        && (!matches!(draft.panel, Panel::Growth(_))
            || client
                .view
                .as_deref()
                .is_none_or(|view| !plan.belongs_to(&view.me)))
    {
        draft.plan = None;
    }
    if std::mem::take(&mut client.open_atlas)
        && draft.panel == Panel::None
        && draft.menu.is_none()
        && client.dialogue.is_none()
        && client.phase == Phase::Exploring
        && client
            .view
            .as_ref()
            .is_some_and(|v| !v.battling && !v.paused && !v.committed())
    {
        draft.panel = Panel::Map;
    }
    if let Some(page) = draft.menu {
        controls.menu_input(&mut client, &mut draft, page, keys.escape, clicks.first());
        return;
    }
    if draft.panel != Panel::Guild {
        draft.guild_name.clear();
        draft.guild_confirm = None;
    }
    let modal = client.dialogue.is_some() || draft.panel != Panel::None;
    let hovered = controls.roots.iter().any(|root| {
        controls::hovered_has_ancestor(root, controls.hover.as_deref(), &controls.parents)
    });
    let busy = client.phase != Phase::Exploring
        || client
            .view
            .as_ref()
            .is_none_or(|v| v.battling || v.paused || v.committed());
    client.bag_open = draft.panel == Panel::Inventory;
    client.keyboard_blocked =
        busy || modal || controls.holds.0 || controls.chat.typing || controls.name.typing;
    client.blocked = busy
        || hovered
        || modal
        || !clicks.is_empty()
        || controls.holds.0
        || controls.chat.typing
        || controls.chat.hovered;
    if controls.holds.0 || controls.chat.typing || controls.name.typing {
        return;
    }
    if controls.shortcuts(&mut client, &mut draft, &keys, &clicks, busy, modal) {
        return;
    }
    for action in clicks {
        if let Action::Menu(page) = action {
            draft.menu = Some(page);
            client.keyboard_blocked = true;
            break;
        } else if action == Action::ToggleTracker {
            draft.tracker_folded = !draft.tracker_folded;
        } else if action == Action::Music {
            controls.toggle.write(ToggleMusic);
        } else {
            draft.perform(&mut client, action);
        }
    }
    client.bag_open = draft.panel == Panel::Inventory;
    client.keyboard_blocked |= client.dialogue.is_some() || draft.panel != Panel::None;
}
