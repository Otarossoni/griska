//! The time of a recording, which stands still while it is paused.

use std::time::{Duration, Instant};

pub struct Clock {
    start: Instant,
    /// In order. The last one has no end while paused.
    pauses: Vec<(Instant, Option<Instant>)>,
}

impl Clock {
    pub fn new(start: Instant) -> Self {
        Self {
            start,
            pauses: Vec::new(),
        }
    }

    pub fn is_paused(&self) -> bool {
        matches!(self.pauses.last(), Some((_, None)))
    }

    /// Does nothing when already paused.
    pub fn pause(&mut self, at: Instant) {
        if !self.is_paused() {
            // The end of the previous one may still be ahead.
            let end = self.pauses.last().and_then(|(_, to)| *to);
            self.pauses.push((end.map_or(at, |end| end.max(at)), None));
        }
    }

    /// Does nothing when not paused.
    pub fn resume(&mut self, at: Instant) {
        if let Some((_, end @ None)) = self.pauses.last_mut() {
            *end = Some(at);
        }
    }

    /// Whether what was heard at this moment belongs to the recording. Every pause is kept, because
    /// audio may wait in the queue until after one.
    pub fn includes(&self, at: Instant) -> bool {
        at > self.start
            && !self
                .pauses
                .iter()
                .any(|(from, to)| at > *from && to.is_none_or(|to| at <= to))
    }

    /// For how long it had been recording without a pause at this moment, which must be included. A
    /// block of audio longer than this began before.
    pub fn stretch(&self, at: Instant) -> Duration {
        let since = self
            .pauses
            .iter()
            .filter_map(|(_, to)| *to)
            .filter(|to| *to < at)
            .next_back()
            .unwrap_or(self.start);
        at.saturating_duration_since(since)
    }

    /// Time recorded until this moment, without the pauses.
    pub fn position(&self, at: Instant) -> Duration {
        let paused: Duration = self
            .pauses
            .iter()
            .map(|(from, to)| {
                to.map_or(at, |to| to.min(at))
                    .saturating_duration_since(*from)
            })
            .sum();
        at.saturating_duration_since(self.start)
            .saturating_sub(paused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(value: u64) -> Duration {
        Duration::from_secs(value)
    }

    #[test]
    fn stands_still_while_paused() {
        let start = Instant::now();
        let at = |value| start + seconds(value);
        let mut clock = Clock::new(start);
        clock.pause(at(10));
        assert!(clock.is_paused());
        assert_eq!(clock.position(at(25)), seconds(10));
        clock.resume(at(30));
        assert!(!clock.is_paused());
        assert_eq!(clock.position(at(35)), seconds(15));

        clock.pause(at(40));
        clock.resume(at(41));
        assert_eq!(clock.position(at(50)), seconds(29));
    }

    #[test]
    fn places_audio_that_waited_in_the_queue() {
        let start = Instant::now();
        let at = |value| start + seconds(value);
        let mut clock = Clock::new(start);
        clock.pause(at(10));
        clock.resume(at(30));

        assert!(!clock.includes(start));
        assert!(clock.includes(at(5)));
        assert_eq!(clock.position(at(5)), seconds(5));
        assert!(clock.includes(at(10)));
        assert!(!clock.includes(at(11)));
        assert!(!clock.includes(at(30)));
        assert!(clock.includes(at(31)));
    }

    #[test]
    fn knows_how_long_it_has_been_recording() {
        let start = Instant::now();
        let at = |value| start + seconds(value);
        let mut clock = Clock::new(start);
        clock.pause(at(10));
        clock.resume(at(30));
        assert_eq!(clock.stretch(at(5)), seconds(5));
        assert_eq!(clock.stretch(at(31)), seconds(1));
    }

    #[test]
    fn a_pause_before_the_end_of_the_last_one_is_not_counted_twice() {
        let start = Instant::now();
        let at = |value| start + seconds(value);
        let mut clock = Clock::new(start);
        clock.pause(at(10));
        clock.resume(at(30));
        clock.pause(at(29));
        assert!(clock.is_paused());
        assert_eq!(clock.position(at(40)), seconds(10));
        clock.resume(at(50));
        assert_eq!(clock.position(at(55)), seconds(15));
    }

    #[test]
    fn repeated_requests_change_nothing() {
        let start = Instant::now();
        let at = |value| start + seconds(value);
        let mut clock = Clock::new(start);
        clock.resume(at(1));
        clock.pause(at(2));
        clock.pause(at(3));
        clock.resume(at(4));
        clock.resume(at(6));
        assert_eq!(clock.position(at(10)), seconds(8));
    }
}
