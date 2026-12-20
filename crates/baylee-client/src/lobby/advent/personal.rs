//! Show personal awards, one at a time, after login. A cache marker is only a
//! presentation hint. The session's current inventory always decides access.
use super::{Book, Id, Screen, api::collection::Source};
use crate::shellkit::surfaces::ModalScrim;
use bevy::prelude::*;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Gifts {
    checked: Vec<Id>,
    inspected: Option<u64>,
    showing: Option<Id>,
}

fn marker(root: &Path, digest: &[u8; 32]) -> PathBuf {
    use std::fmt::Write as _;
    let mut name = String::from("gift-");
    for byte in digest {
        let _ = write!(name, "{byte:02x}");
    }
    root.join(name)
}

impl Gifts {
    fn next(&mut self, book: &Book, root: Option<&Path>) -> Option<Id> {
        for item in &book.inventory {
            if item.source != Source::Personal || self.checked.contains(&item.id) {
                continue;
            }
            self.checked.push(item.id);
            if !root.is_some_and(|dir| marker(dir, &item.asset.digest).is_file()) {
                return Some(item.id);
            }
        }
        None
    }
}

pub(super) fn present(
    mut book: ResMut<Book>,
    mut gifts: Local<Gifts>,
    modals: Query<&InheritedVisibility, With<ModalScrim>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    if book.owner.is_none() || !book.inventory_loaded || book.inventory_error.is_some() {
        gifts.showing = None;
        gifts.inspected = None;
        return;
    }
    if phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed) {
        return;
    }
    if let Some(id) = gifts.showing {
        if book.screen == Screen::Item(id) {
            if book.image(id).is_some()
                && let Some(item) = book.inventory.iter().find(|i| i.id == id)
                && let Some(root) = crate::artreader::cache_home()
            {
                let _ = std::fs::create_dir_all(&root)
                    .and_then(|()| std::fs::File::create_new(marker(&root, &item.asset.digest)));
                gifts.showing = None;
            }
            return;
        }
        gifts.showing = None;
    }
    if book.holds_keys()
        || gifts.inspected == Some(book.inventory_revision)
        || modals.iter().any(|v| v.get())
    {
        return;
    }
    if !book.inventory.iter().any(|i| i.source == Source::Personal) {
        gifts.inspected = Some(book.inventory_revision);
        return;
    }
    if let Some(id) = gifts.next(&book, crate::artreader::cache_home().as_deref()) {
        gifts.showing = Some(id);
        book.screen = Screen::Item(id);
        book.load_owned(id);
        book.touch();
    } else {
        gifts.inspected = Some(book.inventory_revision);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_personal_items_are_presented_and_only_once() {
        let mut book = super::super::collection::tests::collection();
        let mut gifts = Gifts::default();
        assert_eq!(gifts.next(&book, None), None);
        book.inventory[0].source = Source::Personal;
        book.inventory[1].source = Source::Personal;
        assert_eq!(gifts.next(&book, None), Some(book.inventory[0].id));
        assert_eq!(gifts.next(&book, None), Some(book.inventory[1].id));
        assert_eq!(gifts.next(&book, None), None);
    }

    #[test]
    fn seen_on_this_device_skips_only_that_image_after_restart() {
        let root = std::env::temp_dir().join(format!("baylee-gifts-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir(&root).unwrap();
        let mut book = super::super::collection::tests::collection();
        book.inventory[0].source = Source::Personal;
        book.inventory[1].source = Source::Personal;
        let file = marker(&root, &book.inventory[0].asset.digest);
        std::fs::File::create_new(&file).unwrap();
        let mut gifts = Gifts::default();
        assert_eq!(gifts.next(&book, Some(&root)), Some(book.inventory[1].id));
        assert_eq!(gifts.next(&book, Some(&root)), None);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
