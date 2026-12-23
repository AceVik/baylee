use bevy::prelude::Resource;

/// The lists that remember where they were left.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum List {
    /// The searchable card pool.
    Pool,
    /// The deck check's sheet.
    Check,
    /// The page of ban lists.
    Bans,
    /// The deck being built.
    Deck,
    /// The tables and decks on the lobby screen.
    Table,
    Draft,
    Planes,
    /// Tower shop details, independent of the stock/inventory surface.
    EchoesInspector,
    /// The saved gateways on the front door.
    Gateways,
    /// Gateway information and discovery actions.
    Discovery,
    Games,
    RoomCards,
    Library,
    PickerSets,
    PickerPanel,
    Settings,
    /// The import or export dialog.
    Transfer,
    /// The import dialog's review: the read deck's rows.
    ImportRows,
    /// The import dialog's search: the pool cards it found.
    ImportFound,
    /// The terms sheet's text (WP1).
    Terms,
    /// The About sheet's text (WP1).
    About,
    /// The donation sheet's body.
    Donate,
    /// Baylee's story, independent of its photograph selection.
    Memorial,
    /// A language-model profile's sheet (WP5).
    ProfileSheet,
    /// The settings screen's section list (WP5).
    SettingsNav,
    /// The Replays tab's list.
    Replays,
    #[cfg(not(target_arch = "wasm32"))]
    Ranked,
    /// The Ranked page's left matchmaking desk.
    #[cfg(not(target_arch = "wasm32"))]
    RankedDesk,
    /// The waiting room's rules, beside seats that scroll by themselves.
    RoomRules,
    /// Play's deck picker (Change deck).
    DeckPicker,
    /// The Create table / Edit rules sheet, independent of the deck check.
    TableRules,
    /// A Daily or Weekly task's ranking, beside the page it stands on.
    Standings,
    /// The chair sheet of a room (a language model's adapter, model, effort
    /// and deck).
    ChairSheet,
    /// The open select's menu (`menus::draw_select`): where its rows were
    /// left while the page behind it is rebuilt, and from the top again for
    /// the next menu opened.
    Menu,
}

/// Where each list was left, across rebuilds of the node tree.
///
/// Deliberately not part of [`LobbyState`]: the tree is rebuilt whenever that
/// changes, so keeping the offsets there would rebuild sixty rows on every
/// notch of the wheel. Kept apart, adding a card rebuilds the list *and*
/// leaves it where the player was reading — which is the only reason they
/// scrolled there.
#[derive(Resource, Default)]
pub(crate) struct Scrolled {
    pool: f32,
    check: f32,
    bans: f32,
    deck: f32,
    table: f32,
    draft: f32,
    planes: f32,
    echoes_inspector: f32,
    gateways: f32,
    discovery: f32,
    games: f32,
    room_cards: f32,
    library: f32,
    picker_panel: f32,
    settings: f32,
    transfer: f32,
    import_rows: f32,
    import_found: f32,
    terms: f32,
    about: f32,
    donate: f32,
    memorial: f32,
    profile_sheet: f32,
    settings_nav: f32,
    replays: f32,
    #[cfg(not(target_arch = "wasm32"))]
    ranked: f32,
    #[cfg(not(target_arch = "wasm32"))]
    ranked_desk: f32,
    room_rules: f32,
    deck_picker: f32,
    table_rules: f32,
    standings: f32,
    chair_sheet: f32,
    menu: f32,
    /// The lists whose bar stood when they were last laid out, a bit each
    /// ([`Self::bar`]).
    bars: u64,
}

impl Scrolled {
    /// Whether `list`'s scrollbar stood when its screen was last laid out:
    /// what the bar of the list a rebuild puts in its place starts as
    /// (`scrollbars::BarWasUp`).
    pub(crate) fn bar(&self, list: List) -> bool {
        self.bars & (1 << list as u64) != 0
    }

    pub(crate) fn set_bar(&mut self, list: List, up: bool) {
        if up {
            self.bars |= 1 << list as u64;
        } else {
            self.bars &= !(1 << list as u64);
        }
    }

    pub(crate) fn get(&self, list: List) -> f32 {
        match list {
            List::Pool => self.pool,
            List::Check => self.check,
            List::Bans => self.bans,
            List::Deck => self.deck,
            List::Table => self.table,
            List::Draft => self.draft,
            List::Planes => self.planes,
            List::EchoesInspector => self.echoes_inspector,
            List::Gateways => self.gateways,
            List::Discovery => self.discovery,
            List::Games => self.games,
            List::RoomCards => self.room_cards,
            List::PickerSets => 0.0,
            List::Library => self.library,
            List::PickerPanel => self.picker_panel,
            List::Settings => self.settings,
            List::Transfer => self.transfer,
            List::ImportRows => self.import_rows,
            List::ImportFound => self.import_found,
            List::Terms => self.terms,
            List::About => self.about,
            List::Donate => self.donate,
            List::Memorial => self.memorial,
            List::ProfileSheet => self.profile_sheet,
            List::SettingsNav => self.settings_nav,
            List::Replays => self.replays,
            #[cfg(not(target_arch = "wasm32"))]
            List::Ranked => self.ranked,
            #[cfg(not(target_arch = "wasm32"))]
            List::RankedDesk => self.ranked_desk,
            List::RoomRules => self.room_rules,
            List::DeckPicker => self.deck_picker,
            List::TableRules => self.table_rules,
            List::Standings => self.standings,
            List::ChairSheet => self.chair_sheet,
            List::Menu => self.menu,
        }
    }

    pub(crate) fn set(&mut self, list: List, at: f32) {
        match list {
            List::Pool => self.pool = at,
            List::Check => self.check = at,
            List::Bans => self.bans = at,
            List::Deck => self.deck = at,
            List::Table => self.table = at,
            List::Draft => self.draft = at,
            List::Planes => self.planes = at,
            List::EchoesInspector => self.echoes_inspector = at,
            List::Gateways => self.gateways = at,
            List::Discovery => self.discovery = at,
            List::Games => self.games = at,
            List::RoomCards => self.room_cards = at,
            List::PickerSets => {}
            List::Library => self.library = at,
            List::PickerPanel => self.picker_panel = at,
            List::Settings => self.settings = at,
            List::Transfer => self.transfer = at,
            List::ImportRows => self.import_rows = at,
            List::ImportFound => self.import_found = at,
            List::Terms => self.terms = at,
            List::About => self.about = at,
            List::Donate => self.donate = at,
            List::Memorial => self.memorial = at,
            List::ProfileSheet => self.profile_sheet = at,
            List::SettingsNav => self.settings_nav = at,
            List::Replays => self.replays = at,
            #[cfg(not(target_arch = "wasm32"))]
            List::Ranked => self.ranked = at,
            #[cfg(not(target_arch = "wasm32"))]
            List::RankedDesk => self.ranked_desk = at,
            List::RoomRules => self.room_rules = at,
            List::DeckPicker => self.deck_picker = at,
            List::TableRules => self.table_rules = at,
            List::Standings => self.standings = at,
            List::ChairSheet => self.chair_sheet = at,
            List::Menu => self.menu = at,
        }
    }
}
