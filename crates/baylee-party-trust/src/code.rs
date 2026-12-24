//! The six digits on the host's screen.

use crate::TrustError;
use std::fmt;
use zeroize::Zeroizing;

/// How many digits a code has.
const DIGITS: usize = 6;

/// The code a guest types to join: six digits, drawn evenly.
///
/// Wiped when dropped. `Debug` does not show it; [`Self::shown`] is for the
/// host's own screen.
pub struct JoinCode(Zeroizing<[u8; DIGITS]>);

impl JoinCode {
    /// A fresh code from the operating system's randomness.
    ///
    /// # Errors
    /// [`TrustError::NoKey`] when there is none.
    pub fn generate() -> Result<Self, TrustError> {
        loop {
            let mut bytes = Zeroizing::new([0; 4]);
            getrandom::fill(&mut *bytes).map_err(|_| TrustError::NoKey)?;
            if let Some(code) = Self::from_draw(u32::from_le_bytes(*bytes)) {
                return Ok(code);
            }
        }
    }

    /// The code a draw stands for; `None` for the last few draws, which would
    /// make the low codes likelier than the high ones.
    fn from_draw(draw: u32) -> Option<Self> {
        const CODES: u32 = 1_000_000;
        const EVEN: u32 = u32::MAX - u32::MAX % CODES;
        if draw >= EVEN {
            return None;
        }
        let mut left = draw % CODES;
        let mut digits = Zeroizing::new([b'0'; DIGITS]);
        for digit in digits.iter_mut().rev() {
            *digit = b'0' + u8::try_from(left % 10).unwrap_or(0);
            left /= 10;
        }
        Some(Self(digits))
    }

    /// The code somebody typed. Spaces and dashes are how people read six
    /// digits aloud, so they are let through; anything else is not a code.
    #[must_use]
    pub fn typed(text: &str) -> Option<Self> {
        let mut digits = Zeroizing::new([0; DIGITS]);
        let mut at = 0;
        for c in text.chars().filter(|c| !matches!(c, ' ' | '-' | '\u{a0}')) {
            if !c.is_ascii_digit() || at == DIGITS {
                return None;
            }
            digits[at] = c as u8;
            at += 1;
        }
        (at == DIGITS).then_some(Self(digits))
    }

    /// The code as the host's screen shows it: `482 913`.
    #[must_use]
    pub fn shown(&self) -> Zeroizing<String> {
        let digits = self.digits();
        Zeroizing::new(format!("{} {}", &digits[..3], &digits[3..]))
    }

    /// The bare digits, the password of the exchange.
    pub(crate) fn digits(&self) -> Zeroizing<String> {
        Zeroizing::new(self.0.iter().map(|&digit| char::from(digit)).collect())
    }
}

impl fmt::Debug for JoinCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JoinCode(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_as_likely_as_every_other() {
        // 4294 draws for each code, and the rest is drawn again.
        assert_eq!(*JoinCode::from_draw(0).unwrap().digits(), "000000");
        assert_eq!(*JoinCode::from_draw(7).unwrap().digits(), "000007");
        assert_eq!(*JoinCode::from_draw(1_482_913).unwrap().digits(), "482913");
        assert_eq!(
            *JoinCode::from_draw(4_293_999_999).unwrap().digits(),
            "999999"
        );
        assert!(JoinCode::from_draw(4_294_000_000).is_none());
        assert!(JoinCode::from_draw(u32::MAX).is_none());
    }

    #[test]
    fn a_typed_code_reads_as_people_write_it() {
        for text in ["482913", "482 913", "482-913", " 48 29 13 ", "482\u{a0}913"] {
            assert_eq!(*JoinCode::typed(text).unwrap().digits(), "482913", "{text}");
        }
        for text in ["", "48291", "4829133", "48291a", "４８２９１３", "482.913"] {
            assert!(JoinCode::typed(text).is_none(), "{text}");
        }
    }

    #[test]
    fn a_code_is_shown_only_where_it_is_asked_for() {
        let code = JoinCode::typed("482913").unwrap();
        assert_eq!(*code.shown(), "482 913");
        assert_eq!(format!("{code:?}"), "JoinCode(..)");
    }
}
