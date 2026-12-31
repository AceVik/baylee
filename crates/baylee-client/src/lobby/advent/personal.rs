//! Show personal gifts, one at a time, after login, in the reward viewer.
//!
//! Only the session's current inventory grants access: a gift is offered
//! because Central listed it for the signed-in account, and its picture is
//! fetched through that account. What this device keeps is which gifts it has
//! already shown to which account, so a gift is shown once per account and
//! device and never because of something kept here
//! (`docs/client-lobby/events.md` §"Personal gifts").
//!
//! The picture is fetched first and the viewer opens on it, on an idle lobby
//! screen. A gift whose picture cannot be fetched never opens an empty
//! viewer; a new media catalog and the next sign-in try again.
use super::{Book, Id, Screen, api::collection::Source};
use crate::{
    notices::place::ModalProbe,
    shellkit::{KitHolds, keys::ShellStack},
};
use baylee_client_core::shellkeys::Context;
use bevy::prelude::*;
use sha2::{Digest as _, Sha256};
use std::collections::BTreeSet;

/// The document this device keeps beside its settings (`settings::store`).
const SEEN: &str = "seen-gifts.json";

/// Which gifts this device has shown, one opaque line per account and gift.
///
/// A line is a digest of the pair, so the file names neither an account nor a
/// gift, and confers nothing: a gift Central no longer lists is not shown,
/// whatever the file says, and a gift it lists is shown when the file has no
/// line for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Seen {
    shown: BTreeSet<String>,
}

impl Seen {
    fn load() -> Self {
        crate::settings::store::read_named(SEEN)
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save(&self) {
        if let Ok(text) = serde_json::to_string(self) {
            crate::settings::store::write_named(SEEN, &text);
        }
    }

    fn line(account: &[u8; 16], gift: &Id) -> String {
        let mut hash = Sha256::new();
        hash.update(b"baylee personal gift shown\0");
        hash.update(account);
        hash.update(gift);
        hex(&hash.finalize())
    }

    fn contains(&self, account: &[u8; 16], gift: &Id) -> bool {
        self.shown.contains(&Self::line(account, gift))
    }

    /// Whether the line was new.
    fn insert(&mut self, account: &[u8; 16], gift: &Id) -> bool {
        self.shown.insert(Self::line(account, gift))
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

/// How far a gift's picture is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Picture {
    #[default]
    Missing,
    Ready,
    Failed,
}

/// What the presenter sees this frame.
#[derive(Clone, Debug, Default)]
struct Look {
    /// The signed-in account, once Central has said who it is.
    account: Option<[u8; 16]>,
    /// The inventory was read and holds the session's answer.
    ready: bool,
    /// The lobby stands on one of its hub screens and nothing has the player.
    idle: bool,
    /// The item the viewer shows, if any.
    viewing: Option<Id>,
    /// The signed media catalog's revision: a newer one may approve a picture
    /// that was refused.
    catalog: u64,
    /// The personal gifts in the inventory, in its order.
    gifts: Vec<(Id, Picture)>,
}

/// What the presenter does about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Wait,
    /// Ask for this gift's picture.
    Fetch(Id),
    /// Open the viewer on this gift.
    Show(Id),
    /// This gift was seen: keep that.
    Shown(Id),
}

/// The presenter's memory between frames.
#[derive(Default)]
pub(super) struct Gifts {
    /// The account `done` belongs to.
    account: Option<[u8; 16]>,
    /// The gifts of that account once each of them was seen, so an idle lobby
    /// does not look them up every frame.
    done: Vec<Id>,
    /// The catalog the refused pictures were last asked for under, and the
    /// ones still to ask for again.
    catalog: u64,
    retry: Vec<Id>,
    /// What this device has shown, read once.
    seen: Option<Seen>,
}

impl Gifts {
    fn step(&mut self, look: &Look) -> Step {
        if look.account != self.account {
            self.account = look.account;
            self.done.clear();
            self.retry.clear();
        }
        let Some(account) = look.account.filter(|_| !look.gifts.is_empty()) else {
            return Step::Wait;
        };
        if look.gifts.iter().map(|(gift, _)| gift).eq(&self.done) {
            return Step::Wait;
        }
        let seen = self.seen.get_or_insert_with(Seen::load);
        // A gift whose picture stands in the viewer was seen, whether this
        // opened it or the player did from the collection. A refresh that
        // failed meanwhile changes nothing about that.
        if let Some(gift) = look.viewing
            && look.gifts.contains(&(gift, Picture::Ready))
            && !seen.contains(&account, &gift)
        {
            return Step::Shown(gift);
        }
        if !look.ready {
            return Step::Wait;
        }
        let mut unseen = look
            .gifts
            .iter()
            .filter(|(gift, _)| !seen.contains(&account, gift))
            .peekable();
        if unseen.peek().is_none() {
            self.done = look.gifts.iter().map(|(gift, _)| *gift).collect();
            return Step::Wait;
        }
        if self.catalog != look.catalog {
            self.catalog = look.catalog;
            self.retry = look
                .gifts
                .iter()
                .filter(|(gift, picture)| {
                    *picture == Picture::Failed && !seen.contains(&account, gift)
                })
                .map(|(gift, _)| *gift)
                .collect();
        }
        if let Some(gift) = self.retry.pop() {
            return Step::Fetch(gift);
        }
        match unseen.find(|(_, picture)| *picture != Picture::Failed) {
            Some(&(gift, Picture::Missing)) => Step::Fetch(gift),
            Some(&(gift, _)) if look.idle => Step::Show(gift),
            _ => Step::Wait,
        }
    }

    fn keep(&mut self, gift: &Id) {
        if let Some(account) = self.account {
            // Read again: a second client on this device may have added a line.
            let mut seen = Seen::load();
            seen.shown
                .append(&mut self.seen.take().unwrap_or_default().shown);
            if seen.insert(&account, gift) {
                seen.save();
            }
            self.seen = Some(seen);
        }
    }
}

/// Whether the player is on a hub screen with nothing open and no caret in a
/// field: the shell's own stack, which stands down for the arrival, the
/// sign-in flight, the report form and the chat (`shortcuts::write_stack`).
fn idle(shell: ShellStack) -> bool {
    let stack = &shell.stack;
    shell.live
        && !stack.modal
        && !stack.menu
        && !stack.field
        && matches!(
            stack.screen,
            Some(Context::Play | Context::Decks | Context::Replays)
        )
}

pub(super) fn present(
    mut book: ResMut<Book>,
    mut gifts: Local<Gifts>,
    shell: Res<ShellStack>,
    holds: Option<Res<KitHolds>>,
    modals: ModalProbe,
) {
    let viewing = match book.screen {
        Screen::Item(id) => Some(id),
        _ => None,
    };
    let look = Look {
        account: book.account(),
        ready: book.inventory_loaded && book.inventory_error.is_none(),
        idle: idle(*shell) && !book.holds_keys() && !holds.is_some_and(|kit| kit.0) && !modals.up(),
        viewing,
        catalog: crate::media::revision(),
        gifts: book
            .inventory
            .iter()
            .filter(|item| item.source == Source::Personal)
            .map(|item| {
                let picture = if book.image(item.id).is_some() {
                    Picture::Ready
                } else if book.image_error(item.id).is_some() {
                    Picture::Failed
                } else {
                    Picture::Missing
                };
                (item.id, picture)
            })
            .collect(),
    };
    match gifts.step(&look) {
        Step::Wait => {}
        // Asked every frame until it is here: the queue takes it once.
        Step::Fetch(gift) => book.bypass_change_detection().load_owned(gift),
        Step::Show(gift) => {
            book.screen = Screen::Item(gift);
            book.touch();
        }
        Step::Shown(gift) => gifts.keep(&gift),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lobby::central::Handle, shellkit::surfaces::ModalScrim};
    use baylee_account::advent::{
        AssetMeta, AssetScope, Finish, Kind, Mime, Text as ApiText, collection::Item,
    };
    use baylee_client_core::shellkeys::Stack;
    use bevy::ecs::system::SystemId;

    const ANNA: [u8; 16] = [1; 16];
    const BEN: [u8; 16] = [2; 16];
    const SLEEVE: Id = [10; 16];
    const MAT: Id = [11; 16];

    /// An idle lobby where every picture has arrived.
    fn look(account: [u8; 16], gifts: &[Id]) -> Look {
        Look {
            account: Some(account),
            ready: true,
            idle: true,
            gifts: gifts.iter().map(|gift| (*gift, Picture::Ready)).collect(),
            ..Look::default()
        }
    }

    /// Plays the viewer: the gift opens, is seen, and the player closes it.
    fn watch(gifts: &mut Gifts, look: &mut Look, gift: Id) {
        assert_eq!(gifts.step(look), Step::Show(gift));
        look.idle = false;
        look.viewing = Some(gift);
        assert_eq!(gifts.step(look), Step::Shown(gift));
        gifts.keep(&gift);
        look.idle = true;
        look.viewing = None;
    }

    #[test]
    fn two_gifts_come_one_after_the_other_and_each_once() {
        let mut gifts = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE, MAT]);
        watch(&mut gifts, &mut look, SLEEVE);
        watch(&mut gifts, &mut look, MAT);
        assert_eq!(gifts.step(&look), Step::Wait);
        // A third arrives with a refresh: only that one is new.
        look.gifts.push(([12; 16], Picture::Ready));
        watch(&mut gifts, &mut look, [12; 16]);
        assert_eq!(gifts.step(&look), Step::Wait);
    }

    #[test]
    fn the_picture_is_fetched_first_and_the_viewer_opens_on_it() {
        let mut gifts = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE]);
        look.gifts[0].1 = Picture::Missing;
        look.idle = false;
        assert_eq!(
            gifts.step(&look),
            Step::Fetch(SLEEVE),
            "loading needs no idle lobby"
        );
        look.gifts[0].1 = Picture::Ready;
        assert_eq!(gifts.step(&look), Step::Wait, "showing does");
        look.idle = true;
        assert_eq!(gifts.step(&look), Step::Show(SLEEVE));
    }

    #[test]
    fn a_gift_closed_before_it_was_seen_comes_back() {
        let mut gifts = Gifts::default();
        let look = look(ANNA, &[SLEEVE]);
        assert_eq!(gifts.step(&look), Step::Show(SLEEVE));
        // A game opened in the same frame and took the viewer away.
        assert_eq!(gifts.step(&look), Step::Show(SLEEVE));
    }

    #[test]
    fn a_failed_picture_holds_up_no_other_gift_and_is_tried_again_with_a_new_catalog() {
        let mut gifts = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE, MAT]);
        look.catalog = 7;
        look.gifts[0].1 = Picture::Failed;
        assert_eq!(gifts.step(&look), Step::Fetch(SLEEVE));
        watch(&mut gifts, &mut look, MAT);
        assert_eq!(gifts.step(&look), Step::Wait, "not again on its own");
        look.catalog = 8;
        assert_eq!(gifts.step(&look), Step::Fetch(SLEEVE));
        assert_eq!(gifts.step(&look), Step::Wait, "once per catalog");
        look.gifts[0].1 = Picture::Ready;
        watch(&mut gifts, &mut look, SLEEVE);
    }

    #[test]
    fn a_restart_remembers_what_was_seen_and_nothing_else() {
        let mut first = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE, MAT]);
        watch(&mut first, &mut look, SLEEVE);
        // The device's record survives the process; nothing else does.
        let mut second = Gifts {
            seen: first.seen.clone(),
            ..Gifts::default()
        };
        assert_eq!(second.step(&look), Step::Show(MAT));
    }

    #[test]
    fn another_account_sees_its_own_gift_even_with_the_same_id() {
        let mut gifts = Gifts::default();
        let mut anna = look(ANNA, &[SLEEVE]);
        watch(&mut gifts, &mut anna, SLEEVE);
        assert_eq!(gifts.step(&anna), Step::Wait);
        let mut ben = look(BEN, &[SLEEVE]);
        watch(&mut gifts, &mut ben, SLEEVE);
        assert_eq!(gifts.step(&anna), Step::Wait, "Anna has seen hers");
    }

    #[test]
    fn a_gift_the_player_opened_from_the_collection_counts_as_shown() {
        let mut gifts = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE, MAT]);
        look.idle = false;
        look.viewing = Some(MAT);
        // The refresh behind the open viewer failed: seen is seen.
        look.ready = false;
        assert_eq!(gifts.step(&look), Step::Shown(MAT));
        gifts.keep(&MAT);
        look.ready = true;
        look.idle = true;
        look.viewing = None;
        watch(&mut gifts, &mut look, SLEEVE);
        assert_eq!(gifts.step(&look), Step::Wait, "both are seen now");
    }

    #[test]
    fn an_item_of_another_source_is_not_a_gift() {
        let mut gifts = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE]);
        look.idle = false;
        look.viewing = Some(MAT);
        assert_eq!(gifts.step(&look), Step::Wait);
    }

    #[test]
    fn nothing_is_shown_before_the_inventory_or_the_account_is_known() {
        let mut gifts = Gifts::default();
        let mut look = look(ANNA, &[SLEEVE]);
        look.ready = false;
        assert_eq!(
            gifts.step(&look),
            Step::Wait,
            "an unread or failed inventory"
        );
        look.ready = true;
        look.account = None;
        assert_eq!(gifts.step(&look), Step::Wait, "no account to keep it for");
    }

    #[test]
    fn the_record_names_neither_account_nor_gift_and_reads_back() {
        let mut seen = Seen::default();
        assert!(seen.insert(&ANNA, &SLEEVE));
        assert!(!seen.insert(&ANNA, &SLEEVE));
        let text = serde_json::to_string(&seen).unwrap();
        assert!(!text.contains(&hex(&ANNA)) && !text.contains(&hex(&SLEEVE)));
        let back: Seen = serde_json::from_str(&text).unwrap();
        assert!(back.contains(&ANNA, &SLEEVE));
        assert!(!back.contains(&BEN, &SLEEVE));
    }

    fn gift(id: Id) -> Item {
        Item {
            id,
            kind: Kind::Sleeve,
            title: ApiText {
                de: "Hülle".into(),
                en: "Sleeve".into(),
            },
            earned_at: 0,
            source: Source::Personal,
            asset: AssetMeta {
                mime: Mime::Webp,
                tier: Finish::Standard,
                size: 64,
                width: 180,
                height: 252,
                digest: [id[0]; 32],
                mat_framing: None,
            },
        }
    }

    /// A signed-in lobby on the Play hub whose book holds `items`, their
    /// pictures fetched.
    fn lobby(items: &[Id]) -> (World, SystemId) {
        let mut world = World::new();
        let (mut owner, jobs) = Handle::queued_for_test();
        std::mem::forget(jobs);
        owner.public_id = Some(ANNA);
        let mut book = Book {
            owner: Some(owner),
            inventory: items.iter().map(|id| gift(*id)).collect(),
            inventory_loaded: true,
            ..Default::default()
        };
        for id in items {
            book.media.insert_ready_for_test(
                AssetScope::Owned { item: *id },
                gift(*id).asset,
                default(),
            );
        }
        world.insert_resource(book);
        world.insert_resource(hub());
        let present = world.register_system(present);
        (world, present)
    }

    fn hub() -> ShellStack {
        ShellStack {
            stack: Stack {
                screen: Some(Context::Play),
                ..Default::default()
            },
            live: true,
            ..ShellStack::default()
        }
    }

    fn frame(world: &mut World, present: SystemId) -> Screen {
        world.run_system(present).unwrap();
        world.resource::<Book>().screen
    }

    #[test]
    fn a_gift_waits_for_the_arrival_a_menu_a_field_the_builder_and_the_room() {
        let busy = |change: fn(&mut ShellStack)| {
            let mut shell = hub();
            change(&mut shell);
            shell
        };
        for (what, shell) in [
            // `write_stack` stands down for the sign-in flight, the arrival
            // and return covers, the report form and the chat's composer.
            ("a cover", ShellStack::default()),
            ("a sheet", busy(|s| s.stack.modal = true)),
            ("a menu", busy(|s| s.stack.menu = true)),
            ("a field", busy(|s| s.stack.field = true)),
            (
                "the builder",
                busy(|s| s.stack.screen = Some(Context::Builder)),
            ),
            ("a room", busy(|s| s.stack.screen = Some(Context::Room))),
        ] {
            let (mut world, present) = lobby(&[SLEEVE]);
            world.insert_resource(shell);
            assert_eq!(frame(&mut world, present), Screen::Closed, "{what}");
            world.insert_resource(hub());
            assert_eq!(
                frame(&mut world, present),
                Screen::Item(SLEEVE),
                "after {what}"
            );
        }
    }

    #[test]
    fn a_gift_waits_for_a_sheet_of_the_same_frame_and_for_the_kit() {
        let (mut world, present) = lobby(&[SLEEVE]);
        world.insert_resource(KitHolds(true));
        assert_eq!(frame(&mut world, present), Screen::Closed, "the kit holds");
        world.insert_resource(KitHolds(false));
        let scrim = world.spawn((ModalScrim, Node::default())).id();
        assert_eq!(
            frame(&mut world, present),
            Screen::Closed,
            "the sheet stands"
        );
        world.entity_mut(scrim).insert(Node {
            display: Display::None,
            ..default()
        });
        assert_eq!(
            frame(&mut world, present),
            Screen::Item(SLEEVE),
            "a sheet nobody sees holds nothing up"
        );
    }

    #[test]
    fn the_presenter_opens_marks_and_moves_on_in_the_real_book() {
        let (mut world, present) = lobby(&[SLEEVE, MAT]);
        assert_eq!(frame(&mut world, present), Screen::Item(SLEEVE));
        assert_eq!(frame(&mut world, present), Screen::Item(SLEEVE));
        world.resource_mut::<Book>().screen = Screen::Closed;
        assert_eq!(frame(&mut world, present), Screen::Item(MAT));
        assert_eq!(frame(&mut world, present), Screen::Item(MAT));
        world.resource_mut::<Book>().screen = Screen::Closed;
        assert_eq!(frame(&mut world, present), Screen::Closed, "each once");
    }
}
