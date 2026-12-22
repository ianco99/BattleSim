use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::ApiError;

pub struct AttemptLimiter {
    maximum_attempts: usize,
    window: Duration,
    attempts_by_key: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl AttemptLimiter {
    const KEYS_BEFORE_CLEANING: usize = 10_000;

    pub fn new(maximum_attempts: usize, window: Duration) -> AttemptLimiter {
        AttemptLimiter {
            maximum_attempts,
            window,
            attempts_by_key: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, key: &str, now: Instant) -> Result<(), ApiError> {
        let mut attempts_by_key: MutexGuard<'_, HashMap<String, VecDeque<Instant>>> = self.lock();
        let attempts: &mut VecDeque<Instant> = match attempts_by_key.get_mut(key) {
            Some(attempts) => attempts,
            None => return Ok(()),
        };
        AttemptLimiter::forget_old_attempts(attempts, self.window, now);
        if attempts.len() < self.maximum_attempts {
            return Ok(());
        }

        let waited: Duration = match attempts.front() {
            Some(oldest_attempt) => now.duration_since(*oldest_attempt),
            None => self.window,
        };
        Err(ApiError::TooManyAttempts {
            retry_after_seconds: self.window.saturating_sub(waited).as_secs() + 1,
        })
    }

    pub fn record(&self, key: &str, now: Instant) {
        let mut attempts_by_key: MutexGuard<'_, HashMap<String, VecDeque<Instant>>> = self.lock();
        if attempts_by_key.len() >= AttemptLimiter::KEYS_BEFORE_CLEANING {
            attempts_by_key.retain(|_, attempts: &mut VecDeque<Instant>| {
                AttemptLimiter::forget_old_attempts(attempts, self.window, now);
                !attempts.is_empty()
            });
        }
        attempts_by_key
            .entry(key.to_string())
            .or_default()
            .push_back(now);
    }

    pub fn forget(&self, key: &str) {
        self.lock().remove(key);
    }

    fn forget_old_attempts(attempts: &mut VecDeque<Instant>, window: Duration, now: Instant) {
        while let Some(oldest_attempt) = attempts.front() {
            if now.duration_since(*oldest_attempt) < window {
                return;
            }
            attempts.pop_front();
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, VecDeque<Instant>>> {
        self.attempts_by_key
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Duration = Duration::from_secs(60);

    #[test]
    fn attempts_are_refused_after_the_maximum_until_the_oldest_leaves_the_window() {
        let limiter: AttemptLimiter = AttemptLimiter::new(2, WINDOW);
        let start: Instant = Instant::now();
        limiter.record("key", start);
        assert!(limiter.check("key", start).is_ok());
        limiter.record("key", start + Duration::from_secs(10));
        assert!(matches!(
            limiter.check("key", start + Duration::from_secs(20)),
            Err(ApiError::TooManyAttempts {
                retry_after_seconds: 41
            })
        ));
        assert!(
            limiter
                .check("another key", start + Duration::from_secs(20))
                .is_ok()
        );
        assert!(limiter.check("key", start + WINDOW).is_ok());
    }

    #[test]
    fn a_success_forgets_the_earlier_attempts() {
        let limiter: AttemptLimiter = AttemptLimiter::new(1, WINDOW);
        let now: Instant = Instant::now();
        limiter.record("key", now);
        assert!(limiter.check("key", now).is_err());
        limiter.forget("key");
        assert!(limiter.check("key", now).is_ok());
    }
}
