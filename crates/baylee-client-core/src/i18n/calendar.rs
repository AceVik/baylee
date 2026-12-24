//! Short dates share the translated calendar. Callers choose the time zone.
use super::{Lang, Phrase};
use time::{Date, Month};

impl Lang {
    /// The month in words.
    #[must_use]
    pub fn month_name(self, month: Month) -> &'static str {
        const MONTHS: [Phrase; 12] = [
            Phrase::CalendarJanuary,
            Phrase::CalendarFebruary,
            Phrase::CalendarMarch,
            Phrase::CalendarApril,
            Phrase::CalendarMay,
            Phrase::CalendarJune,
            Phrase::CalendarJuly,
            Phrase::CalendarAugust,
            Phrase::CalendarSeptember,
            Phrase::CalendarOctober,
            Phrase::CalendarNovember,
            Phrase::CalendarDecember,
        ];
        MONTHS[usize::from(u8::from(month) - 1)].text(self)
    }

    /// A short calendar heading without a year or time.
    #[must_use]
    pub fn month_day(self, date: Date) -> String {
        let day = date.day();
        let month = self.month_name(date.month());
        match self {
            Self::De => format!("{day}. {month}"),
            Self::Ja | Self::ZhHans => format!("{month}{day}日"),
            Self::ZhHant => format!("{month} {day} 日"),
            Self::Ko => format!("{month} {day}일"),
            _ => format!("{day} {month}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_headings_keep_calendar_words_and_local_day_order() {
        let date = Date::from_calendar_date(2026, Month::December, 3).unwrap();
        for (lang, words) in [
            (Lang::En, "3 Dec"),
            (Lang::De, "3. Dez."),
            (Lang::Fr, "3 Déc"),
            (Lang::Ru, "3 Дек"),
            (Lang::Ko, "12월 3일"),
            (Lang::Ja, "12月3日"),
            (Lang::ZhHans, "12月3日"),
            (Lang::ZhHant, "12 月 3 日"),
        ] {
            assert_eq!(lang.month_day(date), words);
        }
    }
}
