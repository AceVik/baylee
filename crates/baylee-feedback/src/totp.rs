//! The second factor every admin signs in with (owner, 10.12.2026): a
//! time-based one-time password as RFC 6238 defines it and every
//! authenticator app makes it, HMAC-SHA-1 over 30-second steps, six digits.
//! Only the standard algorithm on the reviewed `hmac` and `sha1` crates;
//! nothing of our own beyond reading the digits.
//!
//! A code is taken for the current step and one step either side (a clock
//! a little off), and never twice: the step a code was used for is stored,
//! and a code for that step or an earlier one is refused, so a code seen
//! over a shoulder or in a log is worth nothing once used. Guessing is
//! bounded by the sign-in limits (`crate::ui::Limiter`): five tries per
//! name in fifteen minutes against three valid codes in a million.

use hmac::{Hmac, KeyInit as _, Mac as _};
use sha1::Sha1;
use subtle::ConstantTimeEq as _;

/// Seconds per step.
pub const STEP_SECS: i64 = 30;

/// Digits per code.
pub const DIGITS: usize = 6;

/// Bytes of a secret: 160 bits, as RFC 4226 recommends for HMAC-SHA-1.
pub const SECRET_BYTES: usize = 20;

/// Steps either side of now a code is still taken for.
pub const DRIFT_STEPS: i64 = 1;

/// The issuer authenticator apps show beside the name.
pub const ISSUER: &str = "Baylee Gateway";

/// A fresh secret from the operating system's random source.
///
/// # Panics
///
/// Only when the OS random source is unavailable.
#[must_use]
pub fn new_secret() -> [u8; SECRET_BYTES] {
    let mut secret = [0_u8; SECRET_BYTES];
    getrandom::fill(&mut secret).expect("the OS random source works");
    secret
}

/// The code for `step` (RFC 4226 § 5.3, with RFC 6238's step as counter).
///
/// # Panics
///
/// Never: HMAC takes a key of any length.
#[must_use]
pub fn code(secret: &[u8], step: u64) -> u32 {
    let mut mac = Hmac::<Sha1>::new_from_slice(secret).expect("HMAC takes a key of any length");
    mac.update(&step.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = usize::from(digest[digest.len() - 1] & 0x0f);
    let binary = u32::from_be_bytes([
        digest[offset] & 0x7f,
        digest[offset + 1],
        digest[offset + 2],
        digest[offset + 3],
    ]);
    binary % 10_u32.pow(u32::try_from(DIGITS).unwrap_or(6))
}

/// The step a Unix time falls in.
#[must_use]
pub fn step_at(unix_seconds: i64) -> i64 {
    unix_seconds.div_euclid(STEP_SECS)
}

/// The step `given` is the code for, at `now` (Unix seconds), if it is one
/// of the steps taken and later than `last_used`; `None` otherwise. Every
/// candidate is compared in constant time, and all of them are compared.
#[must_use]
pub fn verify(secret: &[u8], given: &str, now: i64, last_used: Option<i64>) -> Option<i64> {
    let given = given.trim();
    if given.len() != DIGITS || !given.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let current = step_at(now);
    let mut found = None;
    for step in current - DRIFT_STEPS..=current + DRIFT_STEPS {
        let Ok(counter) = u64::try_from(step) else {
            continue;
        };
        let expected = format!("{:0width$}", code(secret, counter), width = DIGITS);
        let fresh = last_used.is_none_or(|last| step > last);
        if bool::from(expected.as_bytes().ct_eq(given.as_bytes())) && fresh {
            found = Some(step);
        }
    }
    found
}

/// RFC 4648 base32 without padding, as `otpauth://` URIs carry a secret.
#[must_use]
pub fn base32(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::with_capacity(bytes.len().div_ceil(5) * 8);
    let (mut buffer, mut bits) = (0_u32, 0_u32);
    for byte in bytes {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(char::from(ALPHABET[((buffer >> bits) & 31) as usize]));
        }
    }
    if bits > 0 {
        out.push(char::from(ALPHABET[((buffer << (5 - bits)) & 31) as usize]));
    }
    out
}

/// The `otpauth://` URI an authenticator app reads (as a QR code or
/// pasted) for admin `name`. Holds the secret: shown once, on the
/// server's terminal, never logged.
#[must_use]
pub fn uri(name: &str, secret: &[u8]) -> String {
    let issuer = ISSUER.replace(' ', "%20");
    format!(
        "otpauth://totp/{issuer}:{name}?secret={}&issuer={issuer}&algorithm=SHA1&digits={DIGITS}&period={STEP_SECS}",
        base32(secret)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6238 appendix B, SHA-1, the eight-digit codes cut to six.
    const RFC_SECRET: &[u8] = b"12345678901234567890";

    #[test]
    fn the_codes_of_rfc_6238_appendix_b() {
        for (time, eight) in [
            (59, 94_287_082),
            (1_111_111_109, 7_081_804),
            (1_111_111_111, 14_050_471),
            (1_234_567_890, 89_005_924),
            (2_000_000_000, 69_279_037),
            (20_000_000_000, 65_353_130),
        ] {
            let step = u64::try_from(step_at(time)).expect("a positive step");
            assert_eq!(code(RFC_SECRET, step), eight % 1_000_000, "{time}");
        }
    }

    #[test]
    fn a_code_is_taken_near_its_step_and_never_again() {
        let now = 1_111_111_111;
        let at = |t: i64| {
            format!(
                "{:06}",
                code(RFC_SECRET, u64::try_from(step_at(t)).expect("positive"))
            )
        };
        let current = step_at(now);
        assert_eq!(verify(RFC_SECRET, &at(now), now, None), Some(current));
        assert_eq!(
            verify(RFC_SECRET, &at(now - 30), now, None),
            Some(current - 1)
        );
        assert_eq!(
            verify(RFC_SECRET, &at(now + 30), now, None),
            Some(current + 1)
        );
        assert_eq!(verify(RFC_SECRET, &at(now - 90), now, None), None);
        assert_eq!(verify(RFC_SECRET, &at(now), now, Some(current)), None);
        assert_eq!(
            verify(RFC_SECRET, &at(now - 30), now, Some(current - 1)),
            None
        );
        assert_eq!(
            verify(RFC_SECRET, &at(now + 30), now, Some(current)),
            Some(current + 1)
        );
        for bad in ["", "12345", "1234567", "12345a", "١٢٣٤٥٦"] {
            assert_eq!(verify(RFC_SECRET, bad, now, None), None, "{bad:?}");
        }
    }

    #[test]
    fn base32_and_the_uri_follow_rfc_4648() {
        assert_eq!(base32(b""), "");
        assert_eq!(base32(b"f"), "MY");
        assert_eq!(base32(b"foobar"), "MZXW6YTBOI");
        assert_eq!(base32(RFC_SECRET), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(
            uri("viktor", RFC_SECRET),
            "otpauth://totp/Baylee%20Gateway:viktor?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ\
             &issuer=Baylee%20Gateway&algorithm=SHA1&digits=6&period=30"
        );
        let secret = new_secret();
        assert_ne!(secret, new_secret());
    }
}
