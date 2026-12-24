//! How often an app may ask. A model makes a few calls a minute, so the limit is met
//! only by an app stuck in a loop, and it keeps that loop from taking a processor.

use std::time::Instant;

/// How many requests are answered at once.
const BURST: f64 = 100.0;

/// How many more every second after that.
const PER_SECOND: f64 = 20.0;

/// The requests an app has left.
#[derive(Debug)]
pub(super) struct Budget {
    left: f64,
    last: Option<Instant>,
}

impl Budget {
    pub(super) const fn new() -> Self {
        Self {
            left: BURST,
            last: None,
        }
    }

    /// Takes one request off the budget, or says there is none left.
    pub(super) fn spend(&mut self, now: Instant) -> bool {
        if let Some(last) = self.last {
            let passed = now.saturating_duration_since(last).as_secs_f64();
            self.left = passed.mul_add(PER_SECOND, self.left).min(BURST);
        }
        self.last = Some(now);
        if self.left < 1.0 {
            return false;
        }
        self.left -= 1.0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_loop_is_slowed_down_and_a_pause_gives_the_requests_back() {
        let start = Instant::now();
        let mut budget = Budget::new();
        let answered = (0..500).filter(|_| budget.spend(start)).count();
        assert_eq!(answered, 100);
        let later = start + Duration::from_secs(1);
        assert_eq!((0..500).filter(|_| budget.spend(later)).count(), 20);
        let much_later = start + Duration::from_secs(3600);
        assert_eq!((0..500).filter(|_| budget.spend(much_later)).count(), 100);
        // A clock that went back gives nothing and takes nothing.
        assert!(!budget.spend(start));
    }
}
