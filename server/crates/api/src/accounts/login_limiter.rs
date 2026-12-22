use std::net::IpAddr;
use std::time::{Duration, Instant};

use crate::ApiError;
use crate::accounts::AttemptLimiter;

pub struct LoginLimiter {
    failures_by_account_and_address: AttemptLimiter,
    failures_by_address: AttemptLimiter,
    failures_by_account: AttemptLimiter,
    registrations_by_address: AttemptLimiter,
}

impl LoginLimiter {
    const LOGIN_WINDOW: Duration = Duration::from_secs(15 * 60);
    const REGISTRATION_WINDOW: Duration = Duration::from_secs(60 * 60);

    pub fn new() -> LoginLimiter {
        LoginLimiter {
            failures_by_account_and_address: AttemptLimiter::new(5, LoginLimiter::LOGIN_WINDOW),
            failures_by_address: AttemptLimiter::new(30, LoginLimiter::LOGIN_WINDOW),
            failures_by_account: AttemptLimiter::new(100, LoginLimiter::LOGIN_WINDOW),
            registrations_by_address: AttemptLimiter::new(20, LoginLimiter::REGISTRATION_WINDOW),
        }
    }

    pub fn check_login(&self, username: &str, address: IpAddr) -> Result<(), ApiError> {
        let now: Instant = Instant::now();
        let account: String = username.to_lowercase();
        self.failures_by_account_and_address
            .check(&LoginLimiter::shared_key(&account, address), now)?;
        self.failures_by_address.check(&address.to_string(), now)?;
        self.failures_by_account.check(&account, now)
    }

    pub fn record_failure(&self, username: &str, address: IpAddr) {
        let now: Instant = Instant::now();
        let account: String = username.to_lowercase();
        self.failures_by_account_and_address
            .record(&LoginLimiter::shared_key(&account, address), now);
        self.failures_by_address.record(&address.to_string(), now);
        self.failures_by_account.record(&account, now);
    }

    pub fn record_success(&self, username: &str, address: IpAddr) {
        self.failures_by_account_and_address
            .forget(&LoginLimiter::shared_key(&username.to_lowercase(), address));
    }

    pub fn check_registration(&self, address: IpAddr) -> Result<(), ApiError> {
        let key: String = address.to_string();
        let now: Instant = Instant::now();
        self.registrations_by_address.check(&key, now)?;
        self.registrations_by_address.record(&key, now);
        Ok(())
    }

    fn shared_key(account: &str, address: IpAddr) -> String {
        format!("{account} {address}")
    }
}

impl Default for LoginLimiter {
    fn default() -> LoginLimiter {
        LoginLimiter::new()
    }
}
