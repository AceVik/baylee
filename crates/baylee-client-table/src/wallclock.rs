//! The clock on the player's wall: what time it is, and how far from UTC this
//! device says it stands. One source for every screen and every platform.
//!
//! `time` asks `localtime_r` on the desktops and the phones, the zone
//! information on Windows, and the page's `Date` in a browser
//! (`wasm-bindgen`, `Cargo.toml`), so nothing here differs by platform.

/// Milliseconds of Unix time now.
#[must_use]
pub fn unix_ms() -> i64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

/// Seconds of Unix time now.
#[must_use]
pub fn unix() -> i64 {
    unix_ms().div_euclid(1000)
}

/// Seconds east of UTC at this moment, or `None` where the platform will not
/// say it.
#[must_use]
pub fn offset_at(unix: i64) -> Option<i32> {
    let utc = time::OffsetDateTime::from_unix_timestamp(unix).ok()?;
    let offset = time::UtcOffset::local_offset_at(utc).ok()?;
    Some(offset.whole_seconds())
}

/// Seconds east of UTC now; 0 where the platform will not say it.
#[must_use]
pub fn offset() -> i32 {
    offset_at(unix()).unwrap_or(0)
}
