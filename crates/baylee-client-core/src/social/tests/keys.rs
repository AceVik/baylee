//! The key cache: devices are trusted on first use, checked against their account's tag, and changes are diffed (§4.1, §4.4, §4.5).

use baylee_protocol::social::{AccountKeys, DeviceKey};
use baylee_seal::b64::url;
use baylee_seal::testkit::registered;

use crate::social::keys::{KeyCache, grouped_id};

/// The row the gateway would serve for the device drawn from `seed`, its
/// statement made for `tag`.
fn row(tag: &str, seed: u64) -> DeviceKey {
    let (_secrets, public) = registered(tag, seed);
    DeviceKey {
        id: public.id.clone(),
        ik: url::encode(&public.ik),
        dk: url::encode(&public.dk),
        dsig: url::encode(&public.dsig),
        label: "macOS".to_string(),
        added_at: seed,
    }
}

fn account(tag: &str, devices: Vec<DeviceKey>) -> AccountKeys {
    AccountKeys {
        tag: tag.to_string(),
        handle: format!("Bob#{tag}"),
        devices,
    }
}

fn ids(devices: &[crate::social::keys::CachedDevice]) -> Vec<String> {
    devices.iter().map(|d| d.id.clone()).collect()
}

fn verify(cache: &mut KeyCache, tag: &str) -> bool {
    let expected = cache
        .get(tag)
        .map_or_default(crate::social::keys::ContactKeys::public_keys);
    cache.verify(tag, &expected)
}

/// `original` with another agreement key, signed by the same identity.
fn rotated(tag: &str, seed: u64) -> DeviceKey {
    let (secret, _) = registered(tag, seed);
    let mut bytes = secret.to_bytes();
    bytes[40] ^= 1;
    let rotated = baylee_seal::DeviceSecrets::from_bytes(&bytes)
        .public(tag)
        .unwrap();
    assert_eq!(rotated.ik, secret.ik());
    assert_ne!(rotated.dk, secret.dk());
    DeviceKey {
        dk: url::encode(&rotated.dk),
        dsig: url::encode(&rotated.dsig),
        ..row(tag, seed)
    }
}

#[test]
fn whoever_was_never_verified_by_hand_is_written_to_under_any_change() {
    let (a, b) = (row("0012", 1), row("0012", 2));
    for change in [
        vec![b.clone()],
        vec![a.clone(), b.clone()],
        vec![rotated("0012", 1)],
    ] {
        let mut cache = KeyCache::default();
        cache.take(&account("0012", vec![a.clone()]), 1);
        let diff = cache.take(&account("0012", change.clone()), 2);
        assert!(diff.changed() && !diff.was_verified);
        let keys = cache.get("0012").unwrap();
        assert!(!keys.requires_confirmation && !keys.verified());
        assert!(change.iter().all(|device| {
            let pinned = keys.pinned_device(&device.id).unwrap();
            url::encode(&pinned.dk) == device.dk
        }));
        assert!(
            keys.pinned_device(&a.id).is_some(),
            "what the older device sent still opens"
        );
    }
}

#[test]
fn a_change_of_somebody_verified_by_hand_asks_for_exactly_what_was_shown() {
    for change in [row("0012", 2), rotated("0012", 1)] {
        let mut cache = KeyCache::default();
        let original = row("0012", 1);
        cache.take(&account("0012", vec![original.clone()]), 1);
        assert!(verify(&mut cache, "0012"));
        let old = cache.get("0012").unwrap().public_keys();
        let diff = cache.take(&account("0012", vec![change.clone()]), 2);
        assert!(diff.changed() && diff.was_verified);
        let keys = cache.get("0012").unwrap();
        assert!(keys.requires_confirmation && keys.by_hand());
        assert_eq!(
            keys.pinned_device(&original.id)
                .map(|pin| url::encode(&pin.dk)),
            Some(original.dk),
            "the new keys open nothing unmarked"
        );
        assert!(
            !cache.verify("0012", &old) && !cache.accept("0012", &old),
            "a click on what was shown before agrees to nothing"
        );
        assert!(cache.get("0012").unwrap().requires_confirmation);
        let mut accepted = cache.clone();
        let shown = accepted.get("0012").unwrap().public_keys();
        assert!(accepted.accept("0012", &shown));
        let keys = accepted.get("0012").unwrap();
        assert!(!keys.requires_confirmation && !keys.by_hand());
        assert!(verify(&mut cache, "0012"));
        assert!(cache.get("0012").unwrap().verified());
        assert!(!cache.get("0012").unwrap().requires_confirmation);
    }
}

#[test]
fn a_directory_that_names_one_device_twice_or_too_many_changes_nothing() {
    let original = row("0012", 1);
    for devices in [
        vec![original.clone(), original.clone()],
        (1..=6).map(|seed| row("0012", seed)).collect(),
    ] {
        for by_hand in [false, true] {
            let mut cache = KeyCache::default();
            cache.take(&account("0012", vec![original.clone()]), 1);
            if by_hand {
                assert!(verify(&mut cache, "0012"));
            }
            let before = cache.clone();
            let refused = cache.take(&account("0012", devices.clone()), 2);
            assert_eq!(refused.refused, devices.len());
            assert!(!refused.changed());
            assert_eq!(cache, before);
        }
    }
}

#[test]
fn the_barrier_of_somebody_verified_by_hand_survives_refetch_reload_and_healing() {
    let mut cache = KeyCache::default();
    cache.take(&account("0012", vec![row("0012", 1)]), 1);
    assert!(verify(&mut cache, "0012"));
    for answer in [vec![row("0012", 2)], Vec::new(), vec![row("0012", 2)]] {
        cache.take(&account("0012", answer), 2);
    }
    let json = serde_json::to_vec(&cache).unwrap();
    let mut cache: KeyCache = serde_json::from_slice(&json).unwrap();
    cache.heal();
    let keys = cache.get("0012").unwrap();
    assert!(keys.requires_confirmation && keys.by_hand());
    assert!(keys.pinned_device(&row("0012", 1).id).is_some());
    assert!(keys.pinned_device(&row("0012", 2).id).is_none());
    cache.take(&account("0012", vec![row("0012", 1)]), 3);
    assert!(
        cache.get("0012").unwrap().verified(),
        "the verified set came back"
    );
}

/// `cache` as a client of before 0.5.3 stored it: a barrier for everybody
/// whose keys changed or who had none at first, and at one time neither field.
fn stored_before(cache: &KeyCache, tag: &str, fields: bool) -> KeyCache {
    let mut old = serde_json::to_value(cache).unwrap();
    let contact = old["accounts"][tag].as_object_mut().unwrap();
    if fields {
        contact.insert("requires_confirmation".into(), true.into());
        contact.insert("pinned_devices".into(), serde_json::json!([]));
    } else {
        contact.remove("requires_confirmation");
        contact.remove("pinned_devices");
    }
    serde_json::from_value(old).unwrap()
}

#[test]
fn a_state_from_before_holds_nobody_who_was_not_verified_by_hand() {
    for fields in [true, false] {
        let mut cache = KeyCache::default();
        cache.take(&account("0012", vec![row("0012", 1)]), 1);
        let mut restored = stored_before(&cache, "0012", fields);
        assert!(restored.get("0012").unwrap().requires_confirmation);
        restored.heal();
        let keys = restored.get("0012").unwrap();
        assert!(!keys.requires_confirmation && !keys.verified());
        assert!(keys.pinned_device(&row("0012", 1).id).is_some());
    }
}

#[test]
fn a_state_from_before_keeps_a_verification_by_hand() {
    let mut cache = KeyCache::default();
    cache.take(&account("0012", vec![row("0012", 1)]), 1);
    assert!(verify(&mut cache, "0012"));
    let mut restored = stored_before(&cache, "0012", false);
    restored.heal();
    assert!(restored.get("0012").unwrap().verified());
    restored.take(&account("0012", vec![row("0012", 2)]), 2);
    let keys = restored.get("0012").unwrap();
    assert!(keys.requires_confirmation && !keys.verified());
}

#[test]
fn an_account_of_many_devices_over_time_keeps_the_newest_ones() {
    let mut cache = KeyCache::default();
    for seed in 1..=40 {
        cache.take(&account("0012", vec![row("0012", seed)]), seed);
    }
    let keys = cache.get("0012").unwrap();
    assert_eq!(keys.pinned_devices.as_ref().map(Vec::len), Some(16));
    assert!(keys.pinned_device(&row("0012", 40).id).is_some());
    assert!(keys.pinned_device(&row("0012", 25).id).is_some());
    assert!(keys.pinned_device(&row("0012", 24).id).is_none());
}

#[test]
fn a_verification_among_contacts_holds_at_a_table_s_gateway() {
    let mut contacts = KeyCache::default();
    contacts.take(&account("0012", vec![row("0012", 1)]), 1);
    let mut game = KeyCache::default();
    game.take(&account("0012", vec![row("0012", 2)]), 1);
    game.hold_to("0012", contacts.get("0012").unwrap());
    assert!(
        !game.get("0012").unwrap().requires_confirmation,
        "nothing was verified yet"
    );
    assert!(verify(&mut contacts, "0012"));
    game.hold_to("0012", contacts.get("0012").unwrap());
    assert!(game.get("0012").unwrap().requires_confirmation);
    game.take(&account("0012", vec![row("0012", 1)]), 2);
    assert!(game.get("0012").unwrap().verified());
}

/// Flips one bit of a base64url-encoded value.
fn corrupt(value: &str) -> String {
    let mut bytes: Vec<u8> = url::decode_array::<32>(value).map_or_else(
        |_| url::decode_array::<64>(value).expect("64 bytes").to_vec(),
        |a| a.to_vec(),
    );
    bytes[0] ^= 1;
    url::encode(&bytes)
}

#[test]
fn the_first_fetch_caches_every_device_and_is_not_a_change() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    let diff = cache.take(&account("0012", vec![a.clone(), b.clone()]), 500);
    assert!(diff.first);
    assert!(!diff.changed(), "a first fetch is no change");
    assert_eq!(diff.tag, "0012");
    assert_eq!(diff.refused, 0);
    assert!(!diff.was_verified);
    assert_eq!(diff.added.len(), 2);
    assert!(diff.removed.is_empty());
    let keys = cache.get("0012").expect("cached");
    assert_eq!(ids(&keys.devices), [a.id.clone(), b.id.clone()]);
    assert_eq!(keys.first_seen, 500);
    assert_eq!(keys.handle, "Bob#0012");
    assert_eq!(keys.device(&a.id).map(|d| d.added_at), Some(1));
    assert!(cache.has("0012"));
    assert!(!cache.has("0013"));
    assert!(cache.get("0013").is_none());
}

#[test]
fn a_second_identical_fetch_has_no_diff() {
    let mut cache = KeyCache::default();
    let acc = account("0012", vec![row("0012", 1), row("0012", 2)]);
    cache.take(&acc, 500);
    let diff = cache.take(&acc, 900);
    assert!(!diff.first);
    assert!(!diff.changed());
    assert!(diff.added.is_empty() && diff.removed.is_empty());
    assert_eq!(
        cache.get("0012").unwrap().first_seen,
        500,
        "first seen stays"
    );
}

#[test]
fn a_device_added_later_is_in_the_diff() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone()]), 1);
    let diff = cache.take(&account("0012", vec![a.clone(), b.clone()]), 2);
    assert!(diff.changed());
    assert_eq!(ids(&diff.added), std::slice::from_ref(&b.id));
    assert!(diff.removed.is_empty());
    assert_eq!(cache.get("0012").unwrap().devices.len(), 2);
}

#[test]
fn a_device_removed_later_is_in_the_diff() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone(), b.clone()]), 1);
    let diff = cache.take(&account("0012", vec![b.clone()]), 2);
    assert!(diff.changed());
    assert_eq!(ids(&diff.removed), [a.id]);
    assert!(diff.added.is_empty());
    assert_eq!(ids(&cache.get("0012").unwrap().devices), [b.id]);
}

#[test]
fn a_swapped_device_is_both_added_and_removed() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone()]), 1);
    let diff = cache.take(&account("0012", vec![b.clone()]), 2);
    assert_eq!(ids(&diff.added), [b.id]);
    assert_eq!(ids(&diff.removed), [a.id]);
}

#[test]
fn a_statement_made_for_another_tag_is_refused_and_counted() {
    let mut cache = KeyCache::default();
    let stolen = row("0099", 1);
    let diff = cache.take(&account("0012", vec![stolen]), 1);
    assert_eq!(diff.refused, 1);
    assert!(diff.added.is_empty());
    assert!(!cache.lists("0012"));
}

#[test]
fn an_id_that_is_not_the_identity_keys_is_refused() {
    let mut cache = KeyCache::default();
    let mut forged = row("0012", 1);
    forged.id = "0123456789abcdef".to_string();
    assert_ne!(forged.id, row("0012", 1).id);
    let diff = cache.take(&account("0012", vec![forged]), 1);
    assert_eq!(diff.refused, 1);
    assert!(!cache.lists("0012"));
}

#[test]
fn an_id_of_the_wrong_shape_is_refused() {
    let mut cache = KeyCache::default();
    let mut forged = row("0012", 1);
    forged.id = forged.id.to_uppercase();
    let diff = cache.take(&account("0012", vec![forged]), 1);
    assert_eq!(diff.refused, 1);
}

#[test]
fn a_damaged_signature_or_key_is_refused() {
    let good = row("0012", 1);
    let mut bad_sig = good.clone();
    bad_sig.dsig = corrupt(&good.dsig);
    let mut bad_dk = good.clone();
    bad_dk.dk = corrupt(&good.dk);
    let mut bad_ik = good.clone();
    bad_ik.ik = corrupt(&good.ik);
    let mut short = good.clone();
    short.ik = url::encode(&[1, 2, 3]);
    let mut garbage = good.clone();
    garbage.dsig = "!!not base64!!".to_string();
    for (case, device) in [bad_sig, bad_dk, bad_ik, short, garbage]
        .into_iter()
        .enumerate()
    {
        let mut cache = KeyCache::default();
        let diff = cache.take(&account("0012", vec![device]), 1);
        assert_eq!(diff.refused, 1, "case {case}");
        assert!(!cache.lists("0012"), "case {case}");
    }
}

#[test]
fn a_bad_device_is_left_out_and_the_others_stand() {
    let mut cache = KeyCache::default();
    let good = row("0012", 1);
    let stolen = row("0099", 2);
    let both = account("0012", vec![stolen.clone(), good.clone()]);
    let diff = cache.take(&both, 1);
    assert_eq!(diff.refused, 1);
    assert_eq!(ids(&diff.added), std::slice::from_ref(&good.id));
    let keys = cache.get("0012").unwrap();
    assert!(keys.device(&stolen.id).is_none() && keys.pinned_device(&stolen.id).is_none());
    assert!(verify(&mut cache, "0012"));
    assert!(!cache.take(&both, 2).changed());
    assert!(cache.get("0012").unwrap().verified());
}

#[test]
fn a_fetch_of_nothing_but_bad_devices_still_counts_as_the_first() {
    let mut cache = KeyCache::default();
    let diff = cache.take(&account("0012", vec![row("0099", 1), row("0098", 2)]), 1);
    assert!(diff.first);
    assert_eq!(diff.refused, 2);
    assert!(!diff.changed());
}

#[test]
fn verifying_marks_the_current_devices_and_a_new_device_drops_the_mark() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone()]), 1);
    assert!(!cache.get("0012").unwrap().verified());
    assert!(verify(&mut cache, "0012"));
    assert!(cache.get("0012").unwrap().verified());

    let diff = cache.take(&account("0012", vec![a, b]), 2);
    assert!(diff.was_verified, "it was verified before the change");
    assert!(diff.changed());
    assert!(!cache.get("0012").unwrap().verified());
}

#[test]
fn a_removed_device_also_drops_the_verified_mark() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone(), b]), 1);
    verify(&mut cache, "0012");
    cache.take(&account("0012", vec![a]), 2);
    assert!(!cache.get("0012").unwrap().verified());
}

#[test]
fn a_device_that_goes_holds_no_send_and_neither_does_a_verified_one_that_comes_back() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    let both = account("0012", vec![a.clone(), b.clone()]);
    cache.take(&both, 1);
    assert!(verify(&mut cache, "0012"));
    let gone = cache.take(&account("0012", vec![a]), 2);
    assert!(gone.changed(), "the conversation still hears of it");
    let keys = cache.get("0012").unwrap();
    assert!(!keys.requires_confirmation && !keys.verified());
    cache.take(&both, 3);
    assert!(cache.get("0012").unwrap().verified());
}

#[test]
fn an_emptied_account_keeps_what_was_known_of_it() {
    for by_hand in [false, true] {
        let mut cache = KeyCache::default();
        cache.take(&account("0012", vec![row("0012", 1)]), 1);
        if by_hand {
            assert!(verify(&mut cache, "0012"));
        }
        cache.take(&account("0012", Vec::new()), 2);
        assert!(!cache.get("0012").unwrap().requires_confirmation);
        assert_eq!(cache.without_devices().collect::<Vec<_>>(), ["0012"]);
        let next = cache.take(&account("0012", vec![row("0012", 9)]), 3);
        assert!(!next.first, "an emptied account is no first use");
        let keys = cache.get("0012").unwrap();
        assert_eq!(keys.requires_confirmation, by_hand);
        assert!(keys.pinned_device(&row("0012", 1).id).is_some());
    }
}

#[test]
fn a_refetch_of_the_same_devices_in_another_order_stays_verified() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone(), b.clone()]), 1);
    verify(&mut cache, "0012");
    let diff = cache.take(&account("0012", vec![b, a]), 2);
    assert!(!diff.changed());
    assert!(diff.was_verified);
    assert!(cache.get("0012").unwrap().verified());
}

#[test]
fn verifying_again_after_a_change_marks_the_new_set() {
    let mut cache = KeyCache::default();
    let (a, b) = (row("0012", 1), row("0012", 2));
    cache.take(&account("0012", vec![a.clone()]), 1);
    verify(&mut cache, "0012");
    cache.take(&account("0012", vec![a, b]), 2);
    assert!(!cache.get("0012").unwrap().verified());
    assert!(verify(&mut cache, "0012"));
    assert!(cache.get("0012").unwrap().verified());
}

#[test]
fn verifying_an_account_that_was_never_fetched_does_nothing() {
    let mut cache = KeyCache::default();
    assert!(!verify(&mut cache, "0012"));
    assert!(!cache.has("0012"));
}

#[test]
fn unverify_drops_the_mark() {
    let mut cache = KeyCache::default();
    cache.take(&account("0012", vec![row("0012", 1)]), 1);
    verify(&mut cache, "0012");
    cache.unverify("0012");
    assert!(!cache.get("0012").unwrap().verified());
    cache.unverify("0777"); // an unknown tag is no error
}

#[test]
fn somebody_met_before_they_had_chat_is_met_for_the_first_time_with_it() {
    let mut cache = KeyCache::default();
    cache.take(&account("0012", Vec::new()), 1);
    assert!(!verify(&mut cache, "0012"));
    let diff = cache.take(&account("0012", vec![row("0012", 1)]), 2);
    assert!(diff.first && !diff.changed());
    let keys = cache.get("0012").unwrap();
    assert!(!keys.verified() && !keys.requires_confirmation);
    assert!(cache.lists("0012"));
}

#[test]
fn forgetting_an_account_makes_the_next_fetch_a_first_one() {
    let mut cache = KeyCache::default();
    let acc = account("0012", vec![row("0012", 1)]);
    cache.take(&acc, 1);
    verify(&mut cache, "0012");
    cache.forget("0012");
    assert!(!cache.has("0012"));
    let diff = cache.take(&acc, 2);
    assert!(diff.first);
    assert!(!diff.was_verified);
    assert!(!cache.get("0012").unwrap().verified());
}

#[test]
fn accounts_are_cached_apart_and_listed_by_tag() {
    let mut cache = KeyCache::default();
    cache.take(&account("0013", vec![row("0013", 1)]), 1);
    cache.take(&account("0012", vec![row("0012", 2)]), 1);
    assert_eq!(cache.tags().collect::<Vec<_>>(), ["0012", "0013"]);
    verify(&mut cache, "0012");
    assert!(!cache.get("0013").unwrap().verified());
}

#[test]
fn handle_and_label_are_cleaned_and_the_label_capped() {
    let mut cache = KeyCache::default();
    let mut device = row("0012", 1);
    device.label = format!("Win\u{202E}dows\n{}", "x".repeat(60));
    let mut acc = account("0012", vec![device.clone()]);
    acc.handle = "Bo\u{202E}b\n#0012".to_string();
    cache.take(&acc, 1);
    let keys = cache.get("0012").unwrap();
    assert_eq!(keys.handle, "Bob#0012");
    let label = &keys.device(&device.id).unwrap().label;
    assert_eq!(label.chars().count(), 24);
    assert!(label.starts_with("Windowsxxx"));
}

#[test]
fn iks_are_sorted_whatever_order_the_devices_came_in() {
    let mut cache = KeyCache::default();
    cache.take(
        &account("0012", vec![row("0012", 1), row("0012", 2), row("0012", 3)]),
        1,
    );
    let iks = cache.get("0012").unwrap().iks();
    let mut sorted = iks.clone();
    sorted.sort_unstable();
    assert_eq!(iks, sorted);
    assert_eq!(iks.len(), 3);
}

#[test]
fn a_device_id_is_shown_in_four_groups_of_four() {
    assert_eq!(grouped_id("0123456789abcdef"), "0123 4567 89ab cdef");
    assert_eq!(grouped_id("abcdef"), "abcd ef");
    assert_eq!(grouped_id(""), "");
}
