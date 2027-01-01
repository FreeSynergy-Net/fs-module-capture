//! The clock of a session and the text of an instant.
//!
//! Pattern: Strategy – [`Clock`] says what time it is; [`SystemClock`] asks the system, [`FixedClock`] always says one instant (tests, repeatable
//! file names). The instant itself is [`fs_core_time::Utc`]; [`parse_instant`] reads its canonical text back (the core type only writes it).

use std::time::{SystemTime, UNIX_EPOCH};

use fs_core_time::{Date, Utc};

/// What time it is.
pub trait Clock: Send + Sync {
    /// The instant now.
    fn now(&self) -> Utc;
}

/// The clock of the system.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Utc {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
        Utc::from_millis(millis)
    }
}

/// A clock that always says the same instant.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(Utc);

impl FixedClock {
    /// A clock stopped at `at`.
    #[must_use]
    pub fn at(at: Utc) -> Self {
        FixedClock(at)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Utc {
        self.0
    }
}

/// Reads the canonical text of an instant (`2026-11-23T10:15:00.000Z`) or the whole-second text an older list wrote (`2026-11-23T10:15:00Z`).
/// Anything else, a leap second or a field out of range is `None`.
#[must_use]
pub fn parse_instant(text: &str) -> Option<Utc> {
    let body = text.strip_suffix('Z')?;
    let (date, time) = body.split_once('T')?;
    let (clock, milli) = match time.split_once('.') {
        Some((clock, frac)) if frac.len() == 3 && frac.bytes().all(|b| b.is_ascii_digit()) => {
            (clock, frac.parse::<i64>().ok()?)
        }
        Some(_) => return None,
        None => (time, 0),
    };
    let mut parts = clock.split(':');
    let mut field = |max: i64| -> Option<i64> {
        let p = parts.next()?;
        if p.len() != 2 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let v = p.parse::<i64>().ok()?;
        (v <= max).then_some(v)
    };
    let (hour, minute, second) = (field(23)?, field(59)?, field(59)?);
    if parts.next().is_some() {
        return None;
    }
    let days = Date::parse(date).ok()?.to_days();
    let ms = days * 86_400_000 + hour * 3_600_000 + minute * 60_000 + second * 1000 + milli;
    Some(Utc::from_millis(ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_texts_are_read_and_the_rest_is_refused() {
        let want = Some(1_795_428_900_000);
        assert_eq!(
            parse_instant("2026-11-23T10:15:00Z").map(|u| u.millis()),
            want
        );
        assert_eq!(
            parse_instant("2026-11-23T10:15:00.000Z").map(|u| u.millis()),
            want
        );
        assert_eq!(
            parse_instant("2026-11-23T10:15:00.250Z").map(|u| u.millis()),
            Some(1_795_428_900_250)
        );
        for bad in [
            "",
            "2026-11-23",
            "2026-11-23T10:15Z",
            "2026-11-23T10:15:60Z",
            "2026-11-23T24:00:00Z",
            "2026-13-23T10:15:00Z",
            "2026-11-23T10:15:00.5Z",
            "2026-11-23T10:15:00+01:00",
            "2026-11-23 10:15:00Z",
            "2026-11-23T1:15:00Z",
            "2026-11-23T10:15:00:01Z",
        ] {
            assert!(parse_instant(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn the_text_of_an_instant_reads_back_the_same() {
        for ms in [
            0_i64,
            951_782_400_000,
            1_795_428_900_123,
            253_402_300_799_999,
        ] {
            let text = Utc::from_millis(ms).to_rfc3339().unwrap();
            assert_eq!(parse_instant(&text).map(|u| u.millis()), Some(ms), "{text}");
        }
    }

    #[test]
    fn a_fixed_clock_stands_still() {
        let clock = FixedClock::at(Utc::from_millis(5));
        assert_eq!(clock.now().millis(), 5);
        assert_eq!(clock.now(), clock.now());
    }
}
