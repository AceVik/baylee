//! The builder's retained tree (the shell design, §10 #2): every section is
//! drawn into a holder of its own and redrawn only when its own key changes.
//!
//! A key is what its section draws *from*, compared and never read off a
//! change flag: the toolbar's is the search box and the chips, the pool
//! list's the results, the deck body's the shown list. So a letter typed
//! into the search redraws the toolbar and the list; adding a card redraws
//! the deck side and leaves the pool where it was (its count badges follow
//! the deck by a system of their own, `virtual_rows::in_deck`).
//!
//! What no section can absorb — the language, the shape, the pane a
//! one-pane frame shows, a header popover — makes the whole tree be drawn
//! again ([`Retained::fits`]).

use super::{BuildMenu, BuildUi, DeckTab, Env, Layout, Nav, Pane, SaveState};
use crate::cardmat::UiCards;
use baylee_client_core::deckbuilder::{
    BuildField, DeckBuilder, Entry, Grouping, Offer, Rarity, SectionKey, Sort, SortDir, Zone,
    transfer::Transfer,
};
use baylee_client_core::deckled::Led;
use baylee_client_core::filterdialog::FilterPanel;
use baylee_client_core::i18n::Lang;
use baylee_client_core::textbuf::TextBuffer;
use bevy::prelude::*;

/// The holders the tree was drawn with; `None` where this shape has no such
/// section.
pub(crate) struct Holders {
    pub(super) board: Option<Entity>,
    pub(super) strip: Option<Entity>,
    pub(crate) header: Entity,
    pub(crate) toolbar: Option<Entity>,
    pub(crate) pool_list: Option<Entity>,
    pub(crate) pool_over: Option<Entity>,
    pub(crate) deck_head: Option<Entity>,
    pub(crate) deck_body: Option<Entity>,
    pub(crate) deck_foot: Option<Entity>,
    pub(crate) rail: Option<Entity>,
    pub(crate) tabbar: Option<Entity>,
    pub(crate) veil: Option<Entity>,
    pub(crate) menu: Option<Entity>,
    pub(crate) sheet: Option<Entity>,
    pub(crate) picker: Option<Entity>,
    pub(crate) transfer: Option<Entity>,
    pub(crate) replace: Option<Entity>,
}

impl Default for Holders {
    fn default() -> Self {
        Self {
            header: Entity::PLACEHOLDER,
            board: None,
            strip: None,
            toolbar: None,
            pool_list: None,
            pool_over: None,
            deck_head: None,
            deck_body: None,
            deck_foot: None,
            rail: None,
            tabbar: None,
            veil: None,
            menu: None,
            sheet: None,
            picker: None,
            transfer: None,
            replace: None,
        }
    }
}

/// What makes the whole tree be drawn again.
#[derive(Clone, PartialEq, Debug)]
struct Whole {
    board: bool,
    visit: u64,
    lang: Lang,
    adventure: bool,
    layout: Layout,
    /// The pane, where one pane stands at a time.
    pane: Option<Pane>,
    /// The header popover (drawn by the lobby's header, outside these
    /// sections), as its `Debug` spelling.
    popover: String,
    /// What a draft says over its builder (drawn there as well).
    draft: String,
    /// The formats' lists behind the rows' marks.
    bans: Option<String>,
}

impl Whole {
    fn of(env: &Env) -> Self {
        Self {
            lang: env.lang(),
            board: env.ui().board.active,
            visit: env.deck().visit(),
            adventure: env.deck().adventure(),
            layout: env.layout,
            pane: (env.layout.one_pane() && !env.ui().board.active).then_some(env.ui().pane),
            popover: format!("{:?}|{}", env.state.header_menu, env.state.front_menu),
            draft: crate::lobby::drafting::over_the_builder(env.state, env.lang()),
            bans: env.state.lobby.bans_version().map(str::to_owned),
        }
    }
}

/// The header bar's key (excluding the title slot, which updates in place).
#[derive(Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent facts the bar shows
struct HeaderKey {
    history: [Option<String>; 2],
    /// A draft's clock stands in the header.
    clock: bool,
    adventure_edits: Option<u32>,
    editing: Option<String>,
    dirty: bool,
    saveable: bool,
    first_problem: Option<String>,
    busy: bool,
    save: SaveState,
    signed_in: bool,
    offline: bool,
    feed_down: bool,
    unread: usize,
    social_unread: usize,
    handle: Option<String>,
    chat_header: Option<bool>,
    menu: bool,
    has_cards: bool,
    can_delete: bool,
    pane: Pane,
}

/// The header title slot's key, updated in place inside [`super::header::HeaderTitleSlot`].
#[derive(Clone, PartialEq)]
struct TitleKey {
    name: TextBuffer,
    renaming: bool,
}

/// The pool toolbar's key.
#[derive(Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent facts the toolbar shows
struct ToolbarKey {
    /// Drafted cards that are not in the deck.
    left_over: usize,
    text: TextBuffer,
    typing: bool,
    panel_open: bool,
    gear_active: u32,
    colors: Vec<char>,
    kind: Option<String>,
    cmc: Option<u32>,
    rarity: Option<Rarity>,
    hide_in_deck: bool,
    hide_in_sideboard: bool,
    offer: Offer,
    fav_deck: bool,
    fav_global: bool,
    fav_counts: (usize, usize),
    sort: Sort,
    sort_dir: SortDir,
    sort_menu: bool,
    filtered: bool,
    rail: bool,
    syntax: bool,
    pool_view: super::PoolView,
    pool_grouped: bool,
    /// Whether the gateway's table has arrived: what the builder offers.
    facts: bool,
    loaded: bool,
    commander_pick: Option<bool>,
    /// The assistant's wand and the line its answer left.
    assist: Option<super::assist::BarKey>,
}

/// The pool list's key.
#[derive(Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent flags that affect the pool list
struct ListKey {
    revision: u64,
    // Adventure additions affect the availability of other rows at 80.
    adventure_edits: Option<u32>,
    results: Vec<usize>,
    pool_len: usize,
    commander_pick: Option<bool>,
    loaded: bool,
    has_text: bool,
    pool_view: super::PoolView,
    pool_grouped: bool,
    pool_collapsed: Vec<SectionKey>,
    fav_deck: bool,
    fav_global: bool,
    deck_favs: Vec<String>,
    global_favs: Vec<String>,
    tower_sell: (u64, bool, u32),
    dirty: bool,
}

/// Full-window click-outside catcher key for floating pool popovers.
#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // one for each overlay the veil closes
struct VeilKey {
    gear: bool,
    rail: bool,
    syntax: bool,
    assist: bool,
}

/// The pool's overlays: the Filters rail, the floating Search Filter Gear
/// Overlay, and the syntax popover.
#[derive(Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent facts the rail and popover show
struct OverKey {
    panel: Option<FilterPanel>,
    rail: bool,
    syntax: bool,
    kind: Option<String>,
    cmc: Option<u32>,
    rarity: Option<Rarity>,
    hide_in_deck: bool,
    hide_in_sideboard: bool,
    offer: Offer,
    fav_deck: bool,
    fav_global: bool,
    colors: Vec<char>,
    sort: Sort,
    sort_dir: SortDir,
    filtered: bool,
    facts: bool,
    lists_known: bool,
    assist: Option<super::assist::PopKey>,
    main_nonempty: bool,
    side_nonempty: bool,
}

/// The deck head's key: the commander slot, the tabs, the grouping.
#[derive(Clone, PartialEq)]
struct HeadKey {
    /// The lands put in by themselves can be taken out again.
    undo: bool,
    commanders: Vec<usize>,
    commander_rows: Vec<Option<Entry>>,
    /// The commander's place wears the check's mark.
    faults: Vec<baylee_cardtext::Problem>,
    counts: (u32, u32, u32, u32, u32),
    expedition_copies: Option<(u16, u16)>,
    tab: DeckTab,
    grouping: Grouping,
    grouping_menu: bool,
    all_folded: bool,
    revision: u64,
    pick: Option<bool>,
}

/// The deck body's key: the shown list, or the numbers.
#[derive(Clone, PartialEq)]
struct BodyKey {
    advisor_off: Option<baylee_client_core::i18n::Phrase>,
    tab: DeckTab,
    entries: Vec<Entry>,
    main: Vec<Entry>,
    only_waiting: bool,
    grouping: Grouping,
    collapsed: Vec<SectionKey>,
    lit: Option<baylee_client_core::deckbuilder::Group>,
    stats_turn: u8,
    observed_page: usize,
    hand_sim: std::sync::Arc<baylee_client_core::deckbuilder::SampleSimulation>,
    revision: u64,
    commanders: Vec<usize>,
    /// What the check found, because a row wears it.
    faults: Vec<baylee_cardtext::Problem>,
    deck_favs: Vec<String>,
    global_favs: Vec<String>,
}

/// What the check said, as far as anything drawn depends on it.
#[derive(Clone, PartialEq)]
struct CheckKey {
    report: baylee_cardtext::Report,
    format: String,
    list: Option<String>,
    choices: Vec<String>,
    pending: bool,
    lists: Vec<baylee_cardtext::ListRow>,
    editor: Option<baylee_client_core::banlist::ListEditor>,
    focus: Option<BuildField>,
    variants: Vec<baylee_client_core::prefs::DeckFormatVariant>,
}

/// The deck foot's key.
#[derive(Clone, PartialEq)]
struct FootKey {
    problems: Vec<(bool, String)>,
    waiting: (u32, bool),
    missing: Vec<String>,
    check: CheckKey,
    counted: Led,
}

/// The phone rail's key.
#[derive(Clone, PartialEq)]
struct RailKey {
    commanders: Vec<usize>,
    commander_rows: Vec<Option<Entry>>,
    faults: Vec<baylee_cardtext::Problem>,
    counts: (u32, u32),
    listed: Vec<u16>,
    tab: DeckTab,
    last: Vec<usize>,
    revision: u64,
}

/// The tab bar's key (Narrow).
#[derive(Clone, PartialEq)]
struct TabbarKey {
    pane: Pane,
    size: Led,
}

/// The open menu's key, with what its items read.
#[derive(Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent menu availability flags
struct MenuKey {
    menu: Option<BuildMenu>,
    grouping: Grouping,
    sort: Sort,
    zone: Zone,
    entries: Vec<Entry>,
    commanders: Vec<usize>,
    busy: bool,
    history: bool,
    has_cards: bool,
    can_delete: bool,
    deck_favs: Vec<String>,
    global_favs: Vec<String>,
    tower_sell: (u64, bool, u32),
}

/// The open sheet's key.
#[derive(Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // one sheet at a time, each its own fact
struct SheetKey {
    advisor_off: Option<baylee_client_core::i18n::Phrase>,
    stats_commanders: Vec<usize>,
    check: Option<CheckKey>,
    leaving: bool,
    confirm_sell: Option<(usize, super::TowerSellStatus)>,
    inspecting: Option<usize>,
    held: Option<(u16, u16)>,
    stats: bool,
    filters: bool,
    tab: DeckTab,
    main: Vec<Entry>,
    lit: Option<baylee_client_core::deckbuilder::Group>,
    stats_turn: u8,
    observed_page: usize,
    hand_sim: std::sync::Arc<baylee_client_core::deckbuilder::SampleSimulation>,
    kind: Option<String>,
    cmc: Option<u32>,
    rarity: Option<Rarity>,
    hide_in_deck: bool,
    hide_in_sideboard: bool,
    offer: Offer,
    fav_deck: bool,
    fav_global: bool,
    colors: Vec<char>,
    commanders: Vec<usize>,
}

/// The import or export dialog's key.
#[derive(PartialEq, Eq)]
struct TransferKey {
    transfer: Transfer,
    missing: Vec<String>,
    loaded: bool,
    busy: bool,
    assist: Option<super::transfer::AssistKey>,
    /// The review's box with the caret, while the keyboard is in it.
    typing: Option<BuildField>,
    /// The pool the review's rows are read against: its cards as shown.
    pool: u64,
    /// Whether there is a deck in the builder to add the rows to, and what
    /// it is called.
    target: Option<String>,
}

#[allow(clippy::struct_field_names)] // one key per section, named for it
#[derive(Default)]
#[allow(clippy::option_option)] // not drawn yet, or drawn from no dialog
struct Keys {
    board: Option<super::board::BarKey>,
    strip: Option<(bool, u32)>,
    header: Option<HeaderKey>,
    title: Option<TitleKey>,
    toolbar: Option<ToolbarKey>,
    list: Option<ListKey>,
    veil: Option<VeilKey>,
    over: Option<OverKey>,
    head: Option<HeadKey>,
    body: Option<BodyKey>,
    foot: Option<FootKey>,
    rail: Option<RailKey>,
    tabbar: Option<TabbarKey>,
    menu: Option<MenuKey>,
    sheet: Option<SheetKey>,
    picker: Option<Option<super::cardwindow::WindowKey>>,
    transfer: Option<Option<TransferKey>>,
    replace: Option<Option<super::replace::Key>>,
}

/// The builder as drawn: its holders, and what each section was drawn from.
pub(crate) struct Retained {
    holders: Holders,
    whole: Whole,
    keys: Keys,
}

impl Retained {
    /// Draws every section into its holder.
    pub(crate) fn new(
        commands: &mut Commands,
        env: &Env,
        holders: Holders,
        assets: Option<&AssetServer>,
        cards: Option<&mut UiCards<'_>>,
    ) -> Self {
        let mut retained = Self {
            holders,
            whole: Whole::of(env),
            keys: Keys::default(),
        };
        retained.patch(commands, env, assets, cards);
        retained
    }

    /// Whether the tree can be patched in place for `env`, rather than
    /// drawn again whole.
    pub(crate) fn fits(&self, env: &Env) -> bool {
        self.whole == Whole::of(env)
    }

    /// Redraws the sections whose keys changed; returns how many did.
    #[allow(clippy::too_many_lines)] // one arm per section, in drawing order
    pub(crate) fn patch(
        &mut self,
        commands: &mut Commands,
        env: &Env,
        assets: Option<&AssetServer>,
        cards: Option<&mut UiCards<'_>>,
    ) -> u32 {
        let mut drawn = 0;
        let h = &self.holders;
        let k = &mut self.keys;
        if let Some(at) = h.board {
            drawn += redraw(
                commands,
                Some(at),
                &mut k.board,
                super::board::key(env),
                |c, at| {
                    super::board::toolbar(c, at, env);
                },
            );
            drawn += redraw(
                commands,
                h.strip,
                &mut k.strip,
                (env.ui().board.side, env.deck().counts().side),
                |c, at| {
                    super::board::strip(c, at, env);
                },
            );
        }
        let header_redrawn = redraw(
            commands,
            Some(h.header),
            &mut k.header,
            header_key(env),
            |c, at| {
                super::header::draw(c, at, env);
            },
        );
        drawn += header_redrawn;
        let now_title = title_key(env);
        if header_redrawn > 0 {
            k.title = Some(now_title);
        } else if k.title.as_ref() != Some(&now_title) {
            super::header::patch_title(commands, env);
            k.title = Some(now_title);
            drawn += 1;
        }
        if !env.ui().board.active || env.ui().board.tray {
            drawn += redraw(
                commands,
                h.toolbar,
                &mut k.toolbar,
                toolbar_key(env),
                |c, at| {
                    super::pool::toolbar(c, at, env);
                },
            );
            drawn += redraw(
                commands,
                h.pool_list,
                &mut k.list,
                list_key(env),
                |c, at| {
                    super::pool::list(c, at, env);
                },
            );
        }
        let keep_gear_scroll = k.over.as_ref().is_some_and(|old| old.panel.is_some())
            && env.deck().pool_panel().is_some();
        let now_over = over_key(env);
        if k.over.as_ref() != Some(&now_over) {
            commands.queue(move |world: &mut World| {
                let y = if keep_gear_scroll {
                    world
                        .query_filtered::<&ScrollPosition, With<super::pool::GearScroll>>()
                        .iter(world)
                        .next()
                        .map_or(0.0, |pos| pos.0.y)
                } else {
                    0.0
                };
                world.insert_resource(GearScrollMemory(y));
            });
        }
        let over_redrawn = redraw(commands, h.pool_over, &mut k.over, now_over, |c, at| {
            super::pool::over(c, at, env);
        });
        if over_redrawn > 0 && keep_gear_scroll {
            commands.queue(|world: &mut World| {
                let y = world
                    .get_resource::<GearScrollMemory>()
                    .map_or(0.0, |mem| mem.0);
                if y > 0.0 {
                    let mut q = world
                        .query_filtered::<&mut ScrollPosition, With<super::pool::GearScroll>>();
                    for mut pos in q.iter_mut(world) {
                        pos.0.y = y;
                    }
                }
            });
        }
        drawn += over_redrawn;
        drawn += redraw(commands, h.veil, &mut k.veil, veil_key(env), |c, at| {
            super::pool::veil(c, at, env);
        });
        drawn += redraw(
            commands,
            h.deck_head,
            &mut k.head,
            head_key(env),
            |c, at| {
                super::deck::head(c, at, env);
            },
        );
        drawn += redraw(
            commands,
            h.deck_body,
            &mut k.body,
            body_key(env),
            |c, at| {
                super::deck::body(c, at, env);
            },
        );
        drawn += redraw(
            commands,
            h.deck_foot,
            &mut k.foot,
            foot_key(env),
            |c, at| {
                super::deck::foot(c, at, env);
            },
        );
        drawn += redraw(commands, h.rail, &mut k.rail, rail_key(env), |c, at| {
            super::deck::rail(c, at, env);
        });
        drawn += redraw(
            commands,
            h.tabbar,
            &mut k.tabbar,
            tabbar_key(env),
            |c, at| {
                super::deck::tabbar(c, at, env);
            },
        );
        drawn += redraw(commands, h.menu, &mut k.menu, menu_key(env), |c, at| {
            super::sheets::menu(c, at, env);
        });
        drawn += redraw(commands, h.sheet, &mut k.sheet, sheet_key(env), |c, at| {
            super::sheets::sheet(c, at, env);
        });
        let deck = env.deck();
        drawn += redraw(
            commands,
            h.picker,
            &mut k.picker,
            super::cardwindow::key(env),
            |c, at| {
                if let Some(window) = super::cardwindow::window(c, env, assets, cards) {
                    c.entity(at).add_child(window);
                }
            },
        );
        drawn += redraw(
            commands,
            h.transfer,
            &mut k.transfer,
            transfer_key(env),
            |c, at| match deck.transfer().filter(|_| deck.export_version().is_none()) {
                Some(Transfer::Import(importing)) => super::transfer::import_dialog(
                    c,
                    at,
                    env,
                    importing,
                    super::transfer::assist_shown(env.state).then_some(&env.state.assist),
                ),
                Some(Transfer::Export(exporting)) => {
                    let dialog = super::transfer::export_dialog(
                        c,
                        env.kit.fonts,
                        env.lobby_metrics(),
                        env.lang(),
                        deck,
                        exporting,
                        env.scrolled,
                    );
                    c.entity(at).add_child(dialog);
                }
                None => {}
            },
        );
        drawn += redraw(
            commands,
            h.replace,
            &mut k.replace,
            super::replace::key(env),
            |c, at| super::replace::sheet(c, at, env),
        );
        drawn
    }
}

#[derive(Resource, Default, Clone, Copy)]
struct GearScrollMemory(f32);

/// Draws `draw` into `holder` when `now` differs from what it was drawn
/// from; 1 when it did.
fn redraw<K: PartialEq>(
    commands: &mut Commands,
    holder: Option<Entity>,
    drawn: &mut Option<K>,
    now: K,
    draw: impl FnOnce(&mut Commands, Entity),
) -> u32 {
    let Some(holder) = holder else {
        return 0;
    };
    if drawn.as_ref() == Some(&now) {
        return 0;
    }
    commands
        .entity(holder)
        .queue_silenced(|mut e: EntityWorldMut| {
            e.despawn_related::<Children>();
        });
    draw(commands, holder);
    *drawn = Some(now);
    1
}

fn header_key(env: &Env) -> HeaderKey {
    let deck = env.deck();
    let state = env.state;
    HeaderKey {
        history: [false, true].map(|redo| env.ui().board.history.hint(deck, redo)),
        clock: state.draft_clock(),
        adventure_edits: deck.adventure().then(|| deck.changes()),
        editing: deck.editing().map(str::to_owned),
        dirty: deck.dirty(),
        saveable: deck.saveable(),
        first_problem: deck
            .problems(env.lang())
            .into_iter()
            .find(|p| p.blocking)
            .map(|p| p.message),
        busy: state.lobby.busy(),
        save: env.ui().save,
        signed_in: state.lobby.token().is_some(),
        offline: state.lobby.offline(),
        feed_down: state.feed_down,
        unread: state.bell.unread(),
        social_unread: state.social_unread,
        handle: crate::lobby::handle(state),
        chat_header: state.chat_header,
        menu: env.ui().menu == Some(BuildMenu::Header),
        has_cards: !deck.entries(Zone::Main).is_empty() || !deck.entries(Zone::Side).is_empty(),
        can_delete: deck.editing().is_some() || state.deck_save_out(),
        pane: env.ui().pane,
    }
}

fn title_key(env: &Env) -> TitleKey {
    let deck = env.deck();
    TitleKey {
        name: deck.buffer(BuildField::Name).clone(),
        renaming: env.ui().nav == Nav::Field && deck.focus() == BuildField::Name,
    }
}

fn toolbar_key(env: &Env) -> ToolbarKey {
    let deck = env.deck();
    let state = env.state;
    let deck_key = deck.editing().unwrap_or("new");
    ToolbarKey {
        left_over: deck.left_over(),
        text: deck.buffer(BuildField::Search).clone(),
        typing: super::pool::search_has_caret(env),
        panel_open: deck.pool_panel().is_some(),
        gear_active: super::pool::active_gear_filters(env),
        colors: deck.colors().to_vec(),
        kind: deck.kind().map(str::to_owned),
        cmc: deck.cmc(),
        rarity: deck.rarity(),
        hide_in_deck: deck.hide_in_deck(),
        hide_in_sideboard: deck.hide_in_sideboard(),
        offer: deck.offer(),
        fav_deck: env.ui().fav_deck,
        fav_global: env.ui().fav_global,
        fav_counts: (
            env.prefs.deck_card_favourites_for(deck_key).len(),
            env.prefs.card_favourites.len(),
        ),
        sort: deck.sort(),
        sort_dir: deck.sort_dir(),
        sort_menu: env.ui().menu == Some(BuildMenu::Sort),
        filtered: deck.filtered(),
        rail: env.ui().rail,
        syntax: env.ui().syntax,
        pool_view: env.ui().pool_view,
        pool_grouped: env.ui().pool_grouped,
        facts: deck.pool_facts().is_some(),
        loaded: deck.loaded(),
        commander_pick: state.commander_pick,
        assist: (!deck.adventure()).then(|| super::assist::bar_key(env)),
    }
}

fn list_key(env: &Env) -> ListKey {
    let deck = env.deck();
    let deck_key = deck.editing().unwrap_or("new");
    ListKey {
        revision: deck.pool_revision(),
        adventure_edits: deck.adventure().then(|| deck.changes()),
        results: deck.results().to_vec(),
        pool_len: deck.pool().len(),
        commander_pick: env.state.commander_pick,
        loaded: deck.loaded(),
        has_text: deck.has_text(),
        pool_view: env.ui().pool_view,
        pool_grouped: env.ui().pool_grouped,
        pool_collapsed: env.ui().pool_collapsed.clone(),
        fav_deck: env.ui().fav_deck,
        fav_global: env.ui().fav_global,
        deck_favs: env.prefs.deck_card_favourites_for(deck_key).to_vec(),
        global_favs: env.prefs.card_favourites.clone(),
        tower_sell: super::tower_sell_signature(env.state),
        dirty: env.state.lobby.scoped_builder() && deck.dirty(),
    }
}

fn veil_key(env: &Env) -> VeilKey {
    VeilKey {
        gear: env.deck().pool_panel().is_some(),
        rail: env.ui().rail && env.layout != Layout::Rail && env.layout != Layout::PhoneSingle,
        syntax: env.ui().syntax,
        assist: !env.deck().adventure() && env.state.assist.search.open,
    }
}

fn over_key(env: &Env) -> OverKey {
    let deck = env.deck();
    OverKey {
        panel: deck.pool_panel().cloned(),
        rail: env.ui().rail && env.layout != Layout::Rail && env.layout != Layout::PhoneSingle,
        syntax: env.ui().syntax,
        kind: deck.kind().map(str::to_owned),
        cmc: deck.cmc(),
        rarity: deck.rarity(),
        hide_in_deck: deck.hide_in_deck(),
        hide_in_sideboard: deck.hide_in_sideboard(),
        offer: deck.offer(),
        fav_deck: env.ui().fav_deck,
        fav_global: env.ui().fav_global,
        colors: deck.colors().to_vec(),
        sort: deck.sort(),
        sort_dir: deck.sort_dir(),
        filtered: deck.filtered(),
        facts: deck.pool_facts().is_some(),
        lists_known: deck.surface().lists().is_some(),
        assist: if deck.adventure() {
            None
        } else {
            super::assist::pop_key(env)
        },
        main_nonempty: !deck.entries(Zone::Main).is_empty() || !deck.commanders().is_empty(),
        side_nonempty: !deck.entries(Zone::Side).is_empty(),
    }
}

fn counts(env: &Env) -> (u32, u32, u32, u32, u32) {
    let c = env.deck().library_counts();
    (c.main, c.side, c.lands, c.creatures, c.spells)
}

/// The deck rows the commanders' own place draws, printings included.
fn commander_rows(deck: &DeckBuilder) -> Vec<Option<Entry>> {
    deck.commanders()
        .iter()
        .map(|slot| {
            deck.commander_row(*slot)
                .and_then(|at| deck.entries(Zone::Main).get(at).cloned())
        })
        .collect()
}

fn head_key(env: &Env) -> HeadKey {
    let deck = env.deck();
    let ui = env.ui();
    HeadKey {
        undo: env.state.draft_undoes(),
        commanders: deck.commanders().to_vec(),
        commander_rows: commander_rows(deck),
        faults: deck.report().problems.clone(),
        counts: counts(env),
        expedition_copies: deck.expedition_copies(),
        tab: ui.tab,
        grouping: ui.grouping,
        grouping_menu: ui.menu == Some(BuildMenu::Grouping),
        all_folded: super::deck::all_folded(env),
        revision: deck.pool_revision(),
        pick: env.state.commander_pick,
    }
}

fn body_key(env: &Env) -> BodyKey {
    let deck = env.deck();
    let ui: &BuildUi = env.ui();
    let shown = super::deck::shown_zone(env);
    let deck_key = deck.editing().unwrap_or("new");
    BodyKey {
        advisor_off: if super::deck::stats_shown(env) {
            crate::lobby::assistant::search::advisor_off(env.state)
        } else {
            None
        },
        tab: if env.layout.one_pane() && ui.pane == Pane::Stats {
            DeckTab::Stats
        } else {
            ui.tab
        },
        entries: deck.entries(shown).to_vec(),
        main: deck.entries(Zone::Main).to_vec(),
        only_waiting: deck.only_waiting(),
        grouping: ui.grouping,
        collapsed: ui.collapsed.clone(),
        lit: ui.lit,
        stats_turn: ui.stats_turn,
        observed_page: ui.observed_page,
        hand_sim: std::sync::Arc::clone(&ui.hand_sim),
        revision: deck.pool_revision(),
        commanders: deck.commanders().to_vec(),
        faults: deck.report().problems.clone(),
        deck_favs: env.prefs.deck_card_favourites_for(deck_key).to_vec(),
        global_favs: env.prefs.card_favourites.clone(),
    }
}

fn check_key(env: &Env) -> CheckKey {
    let deck = env.deck();
    let focus = deck.focus();
    let deck_key = deck.editing().unwrap_or("new");
    CheckKey {
        report: deck.report().clone(),
        format: deck.format().to_string(),
        list: deck.list().map(|list| list.id.clone()),
        choices: deck.format_choices(),
        pending: deck.standing() != deck.report().standing(),
        lists: deck.lists().to_vec(),
        editor: deck.list_editor().cloned(),
        focus: matches!(focus, BuildField::ListName | BuildField::ListSearch).then_some(focus),
        variants: env.prefs.variants_for_deck(deck_key).to_vec(),
    }
}

fn foot_key(env: &Env) -> FootKey {
    let deck = env.deck();
    FootKey {
        problems: deck
            .problems(env.lang())
            .into_iter()
            .map(|p| (p.blocking, p.message))
            .collect(),
        waiting: (deck.counts().waiting, deck.only_waiting()),
        missing: deck.missing().to_vec(),
        check: check_key(env),
        counted: deck.led(),
    }
}

fn rail_key(env: &Env) -> RailKey {
    let deck = env.deck();
    let c = deck.library_counts();
    let zone = env.ui().zone().unwrap_or(Zone::Main);
    RailKey {
        commanders: deck.commanders().to_vec(),
        commander_rows: commander_rows(deck),
        faults: deck.report().problems.clone(),
        counts: (c.main, c.side),
        listed: deck
            .last_added()
            .iter()
            .map(|slot| deck.listed_of(*slot, zone))
            .collect(),
        tab: env.ui().tab,
        last: deck.last_added().to_vec(),
        revision: deck.pool_revision(),
    }
}

fn tabbar_key(env: &Env) -> TabbarKey {
    TabbarKey {
        pane: env.ui().pane,
        size: env.deck().led(),
    }
}

fn menu_key(env: &Env) -> MenuKey {
    let deck = env.deck();
    let zone = super::deck::shown_zone(env);
    let deck_key = deck.editing().unwrap_or("new");
    MenuKey {
        menu: env.ui().menu,
        grouping: env.ui().grouping,
        sort: deck.sort(),
        zone,
        entries: deck.entries(zone).to_vec(),
        commanders: deck.commanders().to_vec(),
        busy: env.state.lobby.busy(),
        history: env.state.lobby.token().is_some() && deck.editing().is_some(),
        has_cards: !deck.entries(Zone::Main).is_empty() || !deck.entries(Zone::Side).is_empty(),
        can_delete: deck.editing().is_some() || env.state.deck_save_out(),
        deck_favs: env.prefs.deck_card_favourites_for(deck_key).to_vec(),
        global_favs: env.prefs.card_favourites.clone(),
        tower_sell: super::tower_sell_signature(env.state),
    }
}

fn sheet_key(env: &Env) -> SheetKey {
    let deck = env.deck();
    let ui = env.ui();
    let phone_filters =
        ui.rail && (ui.board.active || matches!(env.layout, Layout::Rail | Layout::PhoneSingle));
    SheetKey {
        check: (ui.check_sheet || deck.list_editor().is_some()).then(|| check_key(env)),
        leaving: env.state.confirm_leave,
        confirm_sell: ui
            .confirm_sell
            .map(|slot| (slot, super::tower_sell_status(env.state, slot))),
        inspecting: deck.inspecting(),
        held: deck.inspecting().map(|slot| {
            (
                deck.count_of(slot, Zone::Main),
                deck.count_of(slot, Zone::Side),
            )
        }),
        stats: ui.stats_sheet,
        advisor_off: if ui.stats_sheet {
            crate::lobby::assistant::search::advisor_off(env.state)
        } else {
            None
        },
        stats_commanders: if ui.stats_sheet {
            deck.commanders().to_vec()
        } else {
            Vec::new()
        },
        filters: phone_filters,
        tab: ui.tab,
        main: if ui.stats_sheet {
            deck.entries(Zone::Main).to_vec()
        } else {
            Vec::new()
        },
        lit: ui.lit,
        stats_turn: ui.stats_turn,
        observed_page: ui.observed_page,
        hand_sim: std::sync::Arc::clone(&ui.hand_sim),
        kind: deck.kind().map(str::to_owned),
        cmc: deck.cmc(),
        rarity: deck.rarity(),
        hide_in_deck: deck.hide_in_deck(),
        hide_in_sideboard: deck.hide_in_sideboard(),
        offer: deck.offer(),
        fav_deck: ui.fav_deck,
        fav_global: ui.fav_global,
        colors: deck.colors().to_vec(),
        commanders: deck.commanders().to_vec(),
    }
}

fn transfer_key(env: &Env) -> Option<TransferKey> {
    let deck = env.deck();
    // A saved version's export stands over the history sheet, which draws it.
    if deck.export_version().is_some() {
        return None;
    }
    deck.transfer().map(|transfer| TransferKey {
        transfer: transfer.clone(),
        missing: deck.missing().to_vec(),
        loaded: deck.loaded(),
        busy: env.state.lobby.busy(),
        assist: super::transfer::assist_key(env.state),
        typing: (env.ui().nav == Nav::Field && deck.import_typing()).then(|| deck.focus()),
        pool: deck.pool_revision(),
        target: (deck.import_review().is_some() && deck.import_has_deck())
            .then(|| deck.name().to_owned()),
    })
}
