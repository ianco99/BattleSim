use std::time::{Duration, Instant};

use axum::extract::ws::Utf8Bytes;
use tokio::sync::mpsc;

use crate::accounts::UserID;
use crate::tables::Audience;

pub struct Connection {
    pub user_id: UserID,
    pub audience: Audience,
    sender: mpsc::Sender<Utf8Bytes>,
    is_lost: bool,
    last_pointed_at: Option<Instant>,
}

impl Connection {
    const POINTING_INTERVAL: Duration = Duration::from_millis(50);

    pub fn new(user_id: UserID, audience: Audience, sender: mpsc::Sender<Utf8Bytes>) -> Connection {
        Connection {
            user_id,
            audience,
            sender,
            is_lost: false,
            last_pointed_at: None,
        }
    }

    pub fn send(&mut self, text: Utf8Bytes) {
        if self.sender.try_send(text).is_err() {
            self.is_lost = true;
        }
    }

    pub fn can_point_again(&mut self) -> bool {
        let is_too_soon: bool = self
            .last_pointed_at
            .is_some_and(|last_pointed_at: Instant| {
                last_pointed_at.elapsed() < Connection::POINTING_INTERVAL
            });
        if !is_too_soon {
            self.last_pointed_at = Some(Instant::now());
        }
        !is_too_soon
    }

    pub fn is_lost(&self) -> bool {
        self.is_lost || self.sender.is_closed()
    }
}
