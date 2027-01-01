//! The saved gateway list and the one entry in it nobody can remove.
//!
//! The live gateway, "Baylee Sanctuary", is where a player who has never
//! typed an address plays. It is always in the list, and forgetting it is
//! refused here rather than only hidden in the interface: a button taken
//! away is one path, a rule in the list is every path.

use crate::deployment::{self, Deployment};

/// The live gateway's address, spelled as a saved address is: scheme and
/// host, no trailing slash. The gateway serves at `https://gateway.baylee.app`
/// too since 30.10.2026; the client follows once Baylee Central takes tickets
/// for that origin (#402: this becomes the new address, [`FORMER`] the old).
pub const PINNED: &str = "https://baylee.acevik.de";

/// The live gateway's former addresses, which [`moved`] reads as [`PINNED`].
/// None yet: the client has not followed the gateway to its new address
/// (#402), so every function here leaves the live gateway's address as it is.
pub const FORMER: &[&str] = &[];

/// What the live gateway calls itself (its `BAYLEE_GATEWAY_NAME`).
pub const PINNED_NAME: &str = "Baylee Sanctuary";

const LIVE_ALIAS: &str = "https://gateway.baylee.app";

/// The official gateway of one deployment, as this client knows it.
#[derive(Debug, PartialEq, Eq)]
pub struct Official {
    /// Its address in the list ([`PINNED`] for live's).
    pub pinned: &'static str,
    /// What it calls itself.
    pub name: &'static str,
    former: &'static [&'static str],
    keyed: &'static str,
    alias: Option<&'static str>,
}

const LIVE: Official = Official {
    pinned: PINNED,
    name: PINNED_NAME,
    former: FORMER,
    keyed: KEYED,
    alias: Some(LIVE_ALIAS),
};

/// Staging's never moved and has one name.
const STAGING: Official = Official {
    pinned: Deployment::Staging.gateway(),
    name: "Baylee Staging",
    former: &[],
    keyed: Deployment::Staging.gateway(),
    alias: None,
};

impl Official {
    /// The official gateway of `deployment`.
    #[must_use]
    pub const fn of(deployment: Deployment) -> &'static Self {
        match deployment {
            Deployment::Live => &LIVE,
            Deployment::Staging => &STAGING,
        }
    }

    /// The one of this client's own deployment. The other's is a stranger here.
    #[must_use]
    pub fn here() -> &'static Self {
        Self::of(deployment::current())
    }

    fn is(&self, url: &str) -> bool {
        let url = url.trim_end_matches('/');
        url == self.keyed || Some(url) == self.alias
    }

    fn moved<'a>(&self, url: &'a str) -> &'a str {
        if self.former.contains(&url.trim_end_matches('/')) {
            self.pinned
        } else {
            url
        }
    }

    fn keyed<'a>(&self, url: &'a str) -> &'a str {
        if self.moved(url) == self.pinned {
            self.keyed
        } else {
            url
        }
    }

    fn chat_origins<'a>(&self, url: &'a str) -> (&'a str, Option<&'static str>) {
        if self.is(url) {
            (self.keyed, self.alias)
        } else {
            (self.keyed(url.trim_end_matches('/')), None)
        }
    }
}

/// Exact public origins of Baylee Sanctuary, including its second TLS name, or of
/// staging's gateway in a staging client.
/// A gateway's display name or a configured direct reporting URL cannot qualify.
#[must_use]
pub fn is_official(url: &str) -> bool {
    Official::here().is(url)
}

/// The official gateway's address in this client's list.
#[must_use]
pub fn pinned() -> &'static str {
    Official::here().pinned
}

/// Whether an address is the pinned one.
#[must_use]
pub fn is_pinned(url: &str) -> bool {
    url == pinned()
}

/// An address as it is spelled today: one of the live gateway's
/// [`FORMER`] addresses, with or without a trailing slash, is [`PINNED`];
/// every other address is itself.
#[must_use]
pub fn moved(url: &str) -> &str {
    Official::here().moved(url)
}

/// Whether two addresses name one gateway: the same address, a trailing
/// slash aside, or the live gateway by its new and a [`FORMER`] address.
/// The one comparison of gateway addresses; nothing compares them itself.
#[must_use]
pub fn same(a: &str, b: &str) -> bool {
    moved(a.trim_end_matches('/')) == moved(b.trim_end_matches('/'))
}

/// The address a gateway's keys are bound to: for the live gateway its
/// first address, [`KEYED`]; for every other gateway its own address.
#[must_use]
pub fn keyed(url: &str) -> &str {
    Official::here().keyed(url)
}

/// Both official addresses have already been used for Central chat even
/// before the pinned address flips. Keep the original archive authoritative.
/// This affects neither gateway tickets nor standalone password vaults.
#[must_use]
pub fn chat_origins(url: &str) -> (&str, Option<&'static str>) {
    Official::here().chat_origins(url)
}

/// What an account's list keeps here: everything but the other deployment's names.
#[must_use]
pub fn ours(list: Vec<String>) -> Vec<String> {
    list.into_iter()
        .filter(|url| !deployment::is_foreign(url))
        .collect()
}

/// The address a client starts on, given what its environment names and where it
/// starts when that names nothing. A staging client starts at staging's gateway,
/// whatever the environment says, and a live one never at a name of staging's.
#[must_use]
pub fn first(here: Deployment, named: Option<String>, otherwise: &str) -> String {
    match here {
        Deployment::Staging => Official::of(here).pinned.to_owned(),
        Deployment::Live => named
            .filter(|url| !deployment::is_foreign_to(here, url))
            .unwrap_or_else(|| otherwise.to_owned()),
    }
}

#[cfg(test)]
#[test]
fn central_chat_is_shared_only_by_the_two_exact_live_origins() {
    let alias = "https://gateway.baylee.app";
    assert!(is_official(KEYED));
    assert!(is_official(&format!("{alias}/")));
    assert_eq!(chat_origins(KEYED), (KEYED, Some(alias)));
    assert_eq!(chat_origins(&format!("{alias}/")), chat_origins(KEYED));
    for url in [
        "http://gateway.baylee.app",
        "https://gateway.baylee.app/other",
        "https://gateway.baylee.app.example",
        "https://baylee.acevik.de:123",
        "https://gateway.baylee.app@elsewhere.invalid",
    ] {
        assert!(!is_official(url));
        assert_eq!(chat_origins(url), (url, None));
    }
}

/// The address the live gateway's keys are bound to, before and after its
/// move: the vault's scope (its folder name and its associated data), the
/// chat folder, the keychain slot and the account's chat records name the
/// live gateway by it ([`keyed`]), so a key made on either side of the move
/// is found on the other, and an installed client on another device finds
/// the chat records a new one writes. It never changes, whatever [`FORMER`]
/// becomes.
pub const KEYED: &str = "https://baylee.acevik.de";

/// A saved list with every former address of the live gateway read as
/// [`PINNED`] ([`moved`]) and each address once, where it first stood (a
/// repeated address of any gateway is dropped). Running it again changes
/// nothing.
#[must_use]
pub fn renamed(list: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(list.len());
    for url in list {
        let url = if is_pinned(moved(&url)) {
            pinned().to_string()
        } else {
            url
        };
        if !out.contains(&url) {
            out.push(url);
        }
    }
    out
}

/// The list as the account's synced document keeps it: the live gateway
/// under [`KEYED`], the address every client installed before the move pins,
/// so that client finds its own pinned row there and no second one it does
/// not know. A client reads it back with [`renamed`]. Running it again
/// changes nothing.
#[must_use]
pub fn filed(list: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(list.len());
    for url in list {
        let url = keyed(url).to_string();
        if !out.contains(&url) {
            out.push(url);
        }
    }
    out
}

/// A map by address with an entry under a former address of the live
/// gateway moved to [`PINNED`]. Where [`PINNED`] has an entry already, that
/// one stays and so does the former one: nothing kept under either address
/// is overwritten or lost. Running it again changes nothing.
pub fn rekeyed<V>(map: &mut std::collections::BTreeMap<String, V>) {
    let pinned = pinned();
    let former: Vec<String> = map
        .keys()
        .filter(|key| key.as_str() != pinned && moved(key) == pinned)
        .cloned()
        .collect();
    for key in former {
        if !map.contains_key(pinned)
            && let Some(value) = map.remove(&key)
        {
            map.insert(pinned.to_string(), value);
        }
    }
}

/// Normalizes a saved gateway list: keeps its order and reads a former
/// address of the live gateway as [`PINNED`] ([`renamed`]). Does not add
/// any gateway that was not already saved.
#[must_use]
pub fn with_pinned(list: Vec<String>) -> Vec<String> {
    renamed(list)
}

/// Removes an address from the list. Answers whether anything was removed.
pub fn forget(list: &mut Vec<String>, url: &str) -> bool {
    let before = list.len();
    list.retain(|saved| saved != url);
    list.len() != before
}

/// Whether the keyboard may stand on a gateway the player has not walked to,
/// so that one Enter goes in. Everywhere but on the live gateway in a debug
/// build, whose developer means their own.
#[must_use]
pub fn may_wait(url: &str, release: bool) -> bool {
    release || !is_official(url)
}

/// The gateway that served the page, in a browser (#327).
///
/// `page_origin` is `window.location.origin` (`None` natively, where there is
/// no page), and `configured` the address the client was started with. A
/// browser client told no other address (`?gateway=…`, or one a visit
/// remembered) is configured with its page's origin, and that is what serving
/// the build under the gateway's own origin (`/play/`) means: the gateway that
/// served the page is the one to play on. So the answer is the origin exactly
/// when the two agree, and only for an `http(s)` origin: an opaque one
/// (`null`, a `file:` page) names no host.
#[must_use]
pub fn page_gateway(page_origin: Option<&str>, configured: &str) -> Option<String> {
    let origin = page_origin?.trim().trim_end_matches('/');
    let served = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
        .is_some_and(|host| !host.is_empty() && !host.contains('/'));
    (served && origin == configured.trim().trim_end_matches('/')).then(|| origin.to_string())
}

/// The list a page served by a gateway opens with: that gateway and no other,
/// because the page's policy lets it reach no other (`play.caddy`'s
/// `connect-src`). Without a page gateway the list is unchanged.
#[must_use]
pub fn with_page(list: Vec<String>, page: Option<&str>) -> Vec<String> {
    page.map_or(list, |page| vec![page.to_string()])
}

/// The name a gateway row shows as its primary title.
#[must_use]
pub fn display_name<'a>(url: &'a str, probe: Option<&'a super::gateway_info::Probe>) -> &'a str {
    if let Some(super::gateway_info::Probe::Known(info)) = probe
        && let Some(name) = info.name.as_deref()
    {
        return name;
    }
    if is_pinned(url) {
        return Official::here().name;
    }
    super::gateway_info::address_host(url).unwrap_or(url)
}

/// Whether a gateway matches the search box query.
///
/// Every whitespace-separated token in `query` must appear (ASCII
/// case-insensitively) in the gateway's name, URL, or version string.
#[must_use]
pub fn matches_query(url: &str, probe: Option<&super::gateway_info::Probe>, query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    let name = display_name(url, probe).to_ascii_lowercase();
    let addr = url.to_ascii_lowercase();
    let version = match probe {
        Some(super::gateway_info::Probe::Known(info)) => info.version.to_ascii_lowercase(),
        _ => String::new(),
    };
    trimmed.split_whitespace().all(|raw| {
        let needle = raw.to_ascii_lowercase();
        name.contains(&needle) || addr.contains(&needle) || version.contains(&needle)
    })
}

/// The fewest saved gateways that are worth a search field.
pub const SEARCH_FROM: usize = 6;

/// One saved gateway, as far as its place among the others goes.
#[derive(Clone, Copy, Debug)]
pub struct Entry<'a> {
    /// Its address.
    pub url: &'a str,
    /// What it said of itself.
    pub probe: Option<&'a super::gateway_info::Probe>,
    /// How long its last answer took ([`super::gateway_info::strength`]).
    pub millis: Option<u32>,
}

/// The order the cards stand in, as places in `entries`: the one the player
/// made the default, the one used last, the official one, and then whoever
/// has the most players and the best connection. One whose games do not open
/// here comes after those whose do, unless it is one of the first three; one
/// that does not answer comes last, whatever else it is, because nobody can
/// go in there now.
///
/// The name and the address settle what is left, so the order is total.
#[must_use]
pub fn arrange(
    entries: &[Entry<'_>],
    default: Option<&str>,
    last: Option<&str>,
    (protocol, view): (u32, u32),
) -> Vec<usize> {
    use super::gateway_info::{Probe, Warning, strength};
    let rank = |at: &usize| {
        let entry = &entries[*at];
        let warning = entry.probe.and_then(|p| p.warning(protocol, view));
        let tier = if warning == Some(Warning::Silent) {
            5
        } else if default == Some(entry.url) {
            0
        } else if last == Some(entry.url) {
            1
        } else if is_official(entry.url) {
            2
        } else if warning.is_some() {
            4
        } else {
            3
        };
        let players = match entry.probe {
            Some(Probe::Known(info)) => info.players_online.unwrap_or(0),
            _ => 0,
        };
        (
            tier,
            std::cmp::Reverse(players),
            std::cmp::Reverse(entry.millis.map_or(0, strength)),
            display_name(entry.url, entry.probe).to_lowercase(),
            entry.url,
        )
    };
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_cached_key(rank);
    order
}

/// Whether an address leads to this computer or to one in the same network:
/// `localhost`, a `.local` name, or a private, link-local or loopback number.
/// Read off the address alone; nothing is looked up or asked.
#[must_use]
pub fn is_local(url: &str) -> bool {
    let Some(host) = super::gateway_info::address_host(url) else {
        return false;
    };
    // The port goes, and an IPv6 address's brackets with it.
    let name = if let Some(v6) = host.strip_prefix('[') {
        v6.split(']').next().unwrap_or_default()
    } else {
        host.split(':').next().unwrap_or_default()
    };
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    match name.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Ok(std::net::IpAddr::V6(ip)) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
        Err(_) => matches!(name.rsplit('.').next(), Some("local" | "localhost")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live's is at the same addresses as ever, and staging's is another gateway: it
    /// has its own keys, its own chat and no second name.
    #[test]
    fn each_deployment_has_an_official_gateway_of_its_own() {
        let (live, staging) = (
            Official::of(Deployment::Live),
            Official::of(Deployment::Staging),
        );
        assert_eq!(live.pinned, "https://baylee.acevik.de");
        assert_eq!(live.chat_origins(KEYED), (KEYED, Some(LIVE_ALIAS)));
        let own = Deployment::Staging.gateway();
        assert_eq!(staging.pinned, own);
        assert_eq!(staging.keyed(own), own);
        assert_eq!(staging.chat_origins(&format!("{own}/")), (own, None));
        assert!(staging.is(own) && !live.is(own));
        for name in [PINNED, LIVE_ALIAS] {
            assert!(live.is(name) && !staging.is(name), "{name}");
        }
        assert_ne!(live.name, staging.name);
    }

    #[test]
    fn a_staging_client_starts_at_stagings_gateway_and_a_live_one_never() {
        let own = Deployment::Staging.gateway();
        let home = "http://127.0.0.1:28766";
        for named in [None, Some(home), Some(PINNED), Some(own)] {
            let named = named.map(str::to_owned);
            assert_eq!(first(Deployment::Staging, named, home), own);
        }
        let live = |named: &str| first(Deployment::Live, Some(named.to_owned()), PINNED);
        assert_eq!(live(home), home);
        assert_eq!(live(PINNED), PINNED);
        assert_eq!(live(own), PINNED);
        assert_eq!(first(Deployment::Live, None, PINNED), PINNED);
        let list = vec![PINNED.to_owned(), own.to_owned(), home.to_owned()];
        assert_eq!(ours(list), [PINNED, home], "an account's list on live");
    }

    #[test]
    fn a_page_served_by_its_gateway_names_that_gateway() {
        // The live deployment: https://gateway.baylee.app/play/ with no
        // `?gateway=`, so the client was configured with its own origin.
        assert_eq!(page_gateway(Some(PINNED), PINNED).as_deref(), Some(PINNED));
        // Another gateway serving the same build names itself, trailing
        // slash or not.
        assert_eq!(
            page_gateway(Some("https://play.example"), "https://play.example/").as_deref(),
            Some("https://play.example")
        );
        assert_eq!(
            page_gateway(Some("http://127.0.0.1:28766"), "http://127.0.0.1:28766").as_deref(),
            Some("http://127.0.0.1:28766")
        );
    }

    #[test]
    fn a_page_told_another_gateway_or_no_page_names_none() {
        // Native: there is no page.
        assert_eq!(page_gateway(None, PINNED), None);
        // `trunk serve` on :8080 with `?gateway=` (or a remembered one): the
        // page's origin is not the gateway, and is not offered as one.
        assert_eq!(
            page_gateway(Some("http://127.0.0.1:8080"), "http://127.0.0.1:28766"),
            None
        );
        // An opaque origin names no host, even when it is all there is.
        assert_eq!(page_gateway(Some("null"), "null"), None);
        assert_eq!(page_gateway(Some("file://"), "file://"), None);
        assert_eq!(page_gateway(Some("https://"), "https://"), None);
        assert_eq!(page_gateway(Some(""), ""), None);
    }

    #[test]
    fn a_page_knows_its_own_gateway_and_no_other() {
        let page = "https://play.example";
        let only = vec![page.to_string()];
        assert_eq!(with_page(with_pinned(Vec::new()), Some(page)), only);
        // One it could never reach does not stand in the list as unreachable.
        let saved = with_pinned(vec!["http://10.0.0.2:28766".to_string(), page.to_string()]);
        assert_eq!(with_page(saved, Some(page)), only);
        let pinned = with_pinned(vec![PINNED.to_string()]);
        assert_eq!(with_page(pinned.clone(), Some(PINNED)), pinned);
        // No page, no change.
        assert_eq!(with_page(pinned.clone(), None), pinned);
    }

    /// The whole browser path as `LobbyState::new` runs it: page origin and
    /// configured address in, list out.
    #[test]
    fn a_fresh_browser_on_a_self_hosted_gateway_plays_there() {
        let origin = "https://table.example";
        let page = page_gateway(Some(origin), origin);
        let list = with_page(with_pinned(Vec::new()), page.as_deref());
        assert_eq!(list, [origin]);
        // The same page told `?gateway=` elsewhere has no page gateway and starts empty.
        let page = page_gateway(Some(origin), "http://127.0.0.1:28766");
        let list = with_page(with_pinned(Vec::new()), page.as_deref());
        assert!(list.is_empty());
    }

    #[test]
    fn an_empty_list_stays_empty() {
        assert_eq!(with_pinned(Vec::new()), Vec::<String>::new());
    }

    #[test]
    fn a_saved_list_keeps_its_order_and_is_not_doubled() {
        let saved = vec!["http://127.0.0.1:28766".to_string(), PINNED.to_string()];
        assert_eq!(with_pinned(saved.clone()), saved);
        let without = vec!["http://127.0.0.1:28766".to_string()];
        assert_eq!(
            with_pinned(without),
            vec!["http://127.0.0.1:28766".to_string()]
        );
    }

    /// A list saved before the move of 30.10.2026 names the live gateway by
    /// its former address: it comes back under the pinned one, where the old
    /// row stood, once, and a second pass changes nothing.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn a_former_address_of_the_live_gateway_is_read_as_the_pinned_one() {
        let old = KEYED;
        assert_eq!(moved(old), PINNED);
        assert_eq!(moved(&format!("{old}/")), PINNED);
        assert_eq!(moved("http://127.0.0.1:28766"), "http://127.0.0.1:28766");
        // A lookalike is someone else's gateway.
        assert_eq!(
            moved("https://baylee.acevik.de.example"),
            "https://baylee.acevik.de.example"
        );
        let saved = vec!["http://10.0.0.2:28766".to_string(), old.to_string()];
        let read = with_pinned(saved);
        assert_eq!(
            read,
            vec!["http://10.0.0.2:28766".to_string(), PINNED.to_string()]
        );
        assert_eq!(with_pinned(read.clone()), read);
        // Both spellings saved (a list synced from a new and an old device):
        // the pinned address once, where the first of them stood.
        let both = vec![
            old.to_string(),
            "http://10.0.0.2:28766".to_string(),
            PINNED.to_string(),
        ];
        assert_eq!(
            renamed(both),
            vec![PINNED.to_string(), "http://10.0.0.2:28766".to_string()]
        );
    }

    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn the_live_gateway_is_the_same_by_either_address() {
        assert!(same(KEYED, PINNED));
        assert!(same(&format!("{PINNED}/"), KEYED));
        assert!(same("http://127.0.0.1:28766/", "http://127.0.0.1:28766"));
        assert!(!same(PINNED, "http://127.0.0.1:28766"));
        assert!(!same("https://baylee.acevik.de.example", PINNED));
    }

    /// Keys stay bound to the live gateway's first address: its new and its
    /// old spelling find the same vault and chat records; other gateways keep
    /// their own.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn the_live_gateway_s_keys_stay_bound_to_its_first_address() {
        assert_eq!(keyed(PINNED), KEYED);
        assert_eq!(keyed(KEYED), KEYED);
        assert_eq!(keyed(&format!("{KEYED}/")), KEYED);
        assert_eq!(keyed("http://127.0.0.1:28766"), "http://127.0.0.1:28766");
    }

    /// The account's document keeps the live gateway under the address an
    /// installed client pins; reading it back gives the list as it was.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn the_synced_list_keeps_the_live_gateway_under_its_first_address() {
        let list = vec![PINNED.to_string(), "http://10.0.0.2:28766".to_string()];
        let document = filed(&list);
        assert_eq!(
            document,
            vec![KEYED.to_string(), "http://10.0.0.2:28766".to_string()]
        );
        assert_eq!(filed(&document), document);
        assert_eq!(renamed(document), list);
    }

    /// `/play/` still served at the former address (the lobby's path, as
    /// `LobbyState::new` runs it): one card for the live gateway, the pinned
    /// one, where a guest kept on this browser is.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn a_page_served_at_the_former_address_plays_at_the_pinned_row() {
        let old = KEYED;
        let page = page_gateway(Some(old), old).map(|page| moved(&page).to_string());
        assert_eq!(page.as_deref(), Some(PINNED));
        let list = with_page(with_pinned(vec![old.to_string()]), page.as_deref());
        assert_eq!(list, vec![PINNED.to_string()]);
    }

    /// An entry kept under the former address comes over; one kept under
    /// the pinned address already is never overwritten.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn a_map_by_address_moves_a_former_entry_and_overwrites_nothing() {
        let mut map = std::collections::BTreeMap::from([
            (KEYED.to_string(), 1),
            ("http://10.0.0.2:28766".to_string(), 2),
        ]);
        rekeyed(&mut map);
        assert_eq!(
            map,
            std::collections::BTreeMap::from([
                (PINNED.to_string(), 1),
                ("http://10.0.0.2:28766".to_string(), 2),
            ])
        );
        let again = map.clone();
        rekeyed(&mut map);
        assert_eq!(map, again);
        let mut both =
            std::collections::BTreeMap::from([(KEYED.to_string(), 1), (PINNED.to_string(), 3)]);
        rekeyed(&mut both);
        assert_eq!(both.get(PINNED), Some(&3));
        assert_eq!(both.get(KEYED), Some(&1));
    }

    #[test]
    fn any_gateway_including_pinned_can_be_forgotten() {
        let mut list = with_pinned(vec![
            PINNED.to_string(),
            "http://10.0.0.2:28766".to_string(),
        ]);
        assert!(forget(&mut list, "http://10.0.0.2:28766"));
        assert_eq!(list, vec![PINNED.to_string()]);
        assert!(forget(&mut list, PINNED));
        assert!(list.is_empty());
        assert!(!forget(&mut list, PINNED));
    }

    #[test]
    fn a_debug_build_is_not_sent_to_the_live_gateway_by_a_key() {
        assert!(may_wait(PINNED, true));
        assert!(!may_wait(PINNED, false));
        assert!(may_wait("http://127.0.0.1:28766", false));
    }

    fn known(name: &str, players: u32, view: u32) -> super::super::gateway_info::Probe {
        super::super::gateway_info::Probe::Known(super::super::gateway_info::GatewayInfo {
            name: Some(name.to_string()),
            version: "0.3.0".to_string(),
            protocol_version: 3,
            view_version: view,
            players_online: Some(players),
            ..Default::default()
        })
    }

    #[test]
    fn a_search_reads_the_name_the_address_and_the_version() {
        let citadel = known("Citadel", 0, 40);
        let url = "https://zeta.example";
        assert!(matches_query(url, Some(&citadel), "citadel 0.3"));
        assert!(matches_query(url, Some(&citadel), " ZETA "));
        assert!(!matches_query(url, Some(&citadel), "bastion"));
        assert!(matches_query(PINNED, None, "sanctuary"));
    }

    /// The default, the last one used, the official one, then by players and
    /// connection, then the ones that do not fit, and the silent ones last.
    #[test]
    fn the_cards_stand_in_the_order_a_player_looks_for_them() {
        use super::super::gateway_info::Probe;
        let probes = [
            ("https://down.example", Some(Probe::Silent), None),
            ("https://old.example", Some(known("Old", 90, 39)), Some(20)),
            ("https://few.example", Some(known("Few", 2, 40)), Some(20)),
            (
                "https://slow.example",
                Some(known("Slow", 9, 40)),
                Some(900),
            ),
            ("https://fast.example", Some(known("Fast", 9, 40)), Some(20)),
            ("https://asked.example", Some(Probe::Asking), None),
            (PINNED, Some(known("Baylee Sanctuary", 1, 40)), Some(20)),
            (
                "https://last.example",
                Some(known("Last", 0, 40)),
                Some(900),
            ),
            ("https://mine.example", Some(known("Mine", 0, 40)), None),
        ];
        let entries: Vec<Entry<'_>> = probes
            .iter()
            .map(|(url, probe, millis)| Entry {
                url,
                probe: probe.as_ref(),
                millis: *millis,
            })
            .collect();
        let named = |default: Option<&str>, last: Option<&str>| -> Vec<&str> {
            arrange(&entries, default, last, (3, 40))
                .into_iter()
                .map(|at| entries[at].url)
                .collect()
        };
        assert_eq!(
            named(Some("https://mine.example"), Some("https://last.example")),
            [
                "https://mine.example",
                "https://last.example",
                PINNED,
                "https://fast.example",
                "https://slow.example",
                "https://few.example",
                "https://asked.example",
                "https://old.example",
                "https://down.example",
            ]
        );
        // Neither having been used last nor being the default brings a
        // gateway up that nobody can go into.
        let down = Some("https://down.example");
        assert_eq!(named(down, down).last().copied(), down);
        assert_eq!(named(down, down)[0], PINNED);
    }

    #[test]
    fn an_address_says_whether_it_is_in_this_network() {
        for near in [
            "http://127.0.0.1:28766",
            "http://localhost:28766",
            "http://192.168.1.20:28799/base",
            "http://10.0.0.7",
            "http://172.20.1.1",
            "http://169.254.3.4",
            "http://[::1]:28766",
            "http://[fd12::7]",
            "http://games.local:80",
        ] {
            assert!(is_local(near), "{near}");
        }
        for far in [
            PINNED,
            "https://local.example",
            "https://172.32.0.1",
            "https://192.168.1.20.example",
            "https://[2001:db8::1]",
            "ftp://127.0.0.1",
        ] {
            assert!(!is_local(far), "{far}");
        }
    }
}
