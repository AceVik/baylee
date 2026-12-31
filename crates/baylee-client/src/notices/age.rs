//! Messages carry service time. Waiting-table events and local notices
//! carry device time. Always compare instants on the clock that dated them.
use baylee_client_core::i18n::{ChatPhrase, Lang};
use baylee_client_core::lobby::strips::ago;
use baylee_client_core::social::Social;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stamp {
    seconds: i64,
    correction_ms: i64,
}

impl Stamp {
    pub(crate) fn local(seconds: i64) -> Self {
        Self {
            seconds,
            correction_ms: 0,
        }
    }

    pub(crate) fn message(machine: &Social, at_ms: u64) -> Self {
        Self {
            seconds: i64::try_from(at_ms / 1000).expect("milliseconds fit in signed seconds"),
            correction_ms: machine.message_clock_offset_ms(),
        }
    }

    fn now(self, device_ms: i64) -> i64 {
        device_ms
            .saturating_add(self.correction_ms)
            .div_euclid(1000)
    }

    pub(crate) fn age(self, device_ms: i64, lang: Lang) -> String {
        let now = self.now(device_ms);
        if now.saturating_sub(self.seconds) < 60 {
            ChatPhrase::NoticeNow.text(lang).into()
        } else {
            ago(now, self.seconds, lang)
        }
    }

    pub(crate) fn today(self, device_ms: i64) -> bool {
        self.same_day(device_ms, |s| {
            crate::wallclock::offset_at(s).unwrap_or_default()
        })
    }

    fn same_day(self, device_ms: i64, offset: impl Fn(i64) -> i32) -> bool {
        let day = |s: i64| s.saturating_add(i64::from(offset(s))).div_euclid(86_400);
        day(self.seconds) >= day(self.now(device_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_device_clock_midnight_and_sleep() {
        for skew in [-8_640_000_000, 0, 8_640_000_000] {
            let stamp = Stamp {
                seconds: 82_790,
                correction_ms: -skew,
            };
            let now = |seconds: i64| seconds * 1000 + skew;
            assert!(stamp.same_day(now(82_799), |_| 3600));
            assert!(!stamp.same_day(now(82_800), |_| 3600));
            assert_eq!(stamp.age(now(82_849), Lang::De), "Jetzt");
            assert_eq!(stamp.age(now(82_850), Lang::De), ago(60, 0, Lang::De));
            assert_eq!(
                stamp.age(now(82_790 + 28_800), Lang::De),
                ago(28_800, 0, Lang::De)
            );
            assert_eq!(stamp.age(now(0), Lang::De), "Jetzt");
        }
    }

    #[test]
    fn each_instant_uses_its_own_zone_offset() {
        assert!(
            Stamp::local(81_000).same_day(83_000_000, |s| if s < 82_000 { 7200 } else { 3600 })
        );
    }
}
