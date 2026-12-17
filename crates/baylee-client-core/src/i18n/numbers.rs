//! Presentation only. Never use these strings as protocol or editor values.
use super::Lang;

impl Lang {
    pub(crate) const fn decimal_mark(self) -> char {
        match self {
            Self::De | Self::Es | Self::It | Self::PtBr | Self::Fr | Self::Ru => ',',
            Self::En | Self::ZhHans | Self::ZhHant | Self::Ja | Self::Ko => '.',
        }
    }

    /// Format an unsigned count with this language's grouping separator.
    #[must_use]
    pub fn grouped(self, value: u64) -> String {
        let separator = match self {
            Self::Fr | Self::Ru => '\u{a0}',
            Self::De | Self::Es | Self::It | Self::PtBr => '.',
            Self::En | Self::ZhHans | Self::ZhHant | Self::Ja | Self::Ko => ',',
        };
        let digits = value.to_string();
        if digits.len() < 4 {
            return digits;
        }
        let groups = (digits.len() - 1) / 3;
        let mut out = String::with_capacity(digits.len() + groups * separator.len_utf8());
        let first = digits.len() - groups * 3;
        out.push_str(&digits[..first]);
        for at in (first..digits.len()).step_by(3) {
            out.push(separator);
            out.push_str(&digits[at..at + 3]);
        }
        out
    }

    pub(crate) fn with_currency(self, amount: &str, symbol: char) -> String {
        match self {
            Self::De if symbol == '$' => format!("{amount} $"),
            Self::De | Self::Es | Self::It | Self::Fr | Self::Ru => {
                format!("{amount}\u{a0}{symbol}")
            }
            Self::PtBr => format!("{symbol}\u{a0}{amount}"),
            _ => format!("{symbol}{amount}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_preserves_every_digit_and_keeps_decimals_distinct() {
        for lang in Lang::ALL {
            for value in [0, 999, 1_000, 99_999, 123_456, 1_234_567, u64::MAX] {
                let grouped = lang.grouped(value);
                assert!(!grouped.contains(lang.decimal_mark()));
                let digits: String = grouped.chars().filter(char::is_ascii_digit).collect();
                assert_eq!(digits, value.to_string());
            }
        }
        assert_eq!(Lang::Fr.grouped(1_234_567), "1\u{a0}234\u{a0}567");
        assert_eq!(Lang::Ru.grouped(123_456), "123\u{a0}456");
        assert_eq!(Lang::PtBr.grouped(1_200), "1.200");
        assert_eq!(Lang::ZhHant.grouped(1_200), "1,200");
    }
}
