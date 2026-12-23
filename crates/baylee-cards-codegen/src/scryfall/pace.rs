//! How fast `api.scryfall.com` may be asked, and what a refusal costs.
//!
//! The limits are Scryfall's (`docs/legal.md`, item 3): two requests a second
//! for the four card routes below, ten for every other route. One run asks one
//! request at a time and waits before each, so the pause is the whole pace.

use super::API;
use std::time::{Duration, SystemTime};

/// Before a route Scryfall holds to two requests a second.
const CARD_LOOKUP_PAUSE: Duration = Duration::from_millis(500);
/// Before every other route, held to ten a second.
const PAUSE: Duration = Duration::from_millis(100);
/// The routes with the lower limit. A printing by its id (`/cards/<id>`) is
/// not one of them.
const CARD_LOOKUPS: [&str; 4] = [
    "/cards/named",
    "/cards/search",
    "/cards/random",
    "/cards/collection",
];

/// After a 429 that does not say how long to stay away.
const BACKOFF: Duration = Duration::from_mins(1);
/// The longest wait a run sits out. Asked for more, it stops instead.
const LONGEST_WAIT: Duration = Duration::from_mins(10);

/// How long to wait before asking `url`.
pub(super) fn pause_before(url: &str) -> Duration {
    let route = url.strip_prefix(API).unwrap_or(url);
    let route = route.split(['?', '#']).next().unwrap_or(route);
    if CARD_LOOKUPS.contains(&route.trim_end_matches('/')) {
        CARD_LOOKUP_PAUSE
    } else {
        PAUSE
    }
}

/// How long a 429 keeps this run away: what its `Retry-After` says, in seconds
/// or as a date (RFC 9110), else [`BACKOFF`].
///
/// # Errors
/// The wait itself, if it is longer than a run should sit out. Asking earlier
/// is not the alternative.
pub(super) fn wait_after_refusal(
    retry_after: Option<&str>,
    now: SystemTime,
) -> Result<Duration, Duration> {
    let asked = retry_after.map(str::trim).and_then(|value| {
        value.parse().map(Duration::from_secs).ok().or_else(|| {
            let until = httpdate::parse_http_date(value).ok()?;
            Some(until.duration_since(now).unwrap_or_default())
        })
    });
    let wait = asked.unwrap_or(BACKOFF);
    if wait > LONGEST_WAIT {
        Err(wait)
    } else {
        Ok(wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_card_routes_wait_half_a_second_and_the_rest_a_tenth() {
        for route in [
            "/cards/named?exact=Fire%20%2F%2F%20Ice",
            "/cards/named?fuzzy=aang",
            "/cards/search?q=layout%3Atoken&unique=prints&page=2",
            "/cards/random",
            "/cards/collection",
        ] {
            let pause = pause_before(&format!("{API}{route}"));
            assert!(pause >= Duration::from_millis(500), "{route}: {pause:?}");
        }
        for route in [
            "/cards/019a0000-0000-7000-8000-000000000001",
            "/bulk-data",
            "/catalog/creature-types",
            "/sets",
            // The route decides, not a word somewhere in the address.
            "/sets?next=/cards/named",
        ] {
            let pause = pause_before(&format!("{API}{route}"));
            assert_eq!(pause, Duration::from_millis(100), "{route}");
        }
    }

    #[test]
    fn a_refusal_waits_as_long_as_it_says_and_a_minute_when_it_says_nothing() {
        // Sun, 06 Nov 1994 08:49:37 GMT
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(784_111_777);
        let wait = |value| wait_after_refusal(value, now);
        let minute = Ok(Duration::from_mins(1));
        assert_eq!(wait(None), minute);
        assert_eq!(wait(Some("soon")), minute);
        assert_eq!(wait(Some("")), minute);
        assert_eq!(wait(Some(" 7 ")), Ok(Duration::from_secs(7)));
        assert_eq!(wait(Some("120")), Ok(Duration::from_mins(2)));
        assert_eq!(
            wait(Some("Sun, 06 Nov 1994 08:51:07 GMT")),
            Ok(Duration::from_secs(90))
        );
        assert_eq!(
            wait(Some("Sun, 06 Nov 1994 08:00:00 GMT")),
            Ok(Duration::ZERO)
        );
        // An hour is honoured by stopping, not by asking sooner.
        assert_eq!(wait(Some("3600")), Err(Duration::from_hours(1)));
    }
}
