use axum::extract::ws::Utf8Bytes;
use tokio::sync::mpsc;

use crate::accounts::UserID;
use crate::tables::Audience;

pub struct Connection {
    pub user_id: UserID,
    pub audience: Audience,
    sender: mpsc::Sender<Utf8Bytes>,
    is_lost: bool,
}

impl Connection {
    pub fn new(user_id: UserID, audience: Audience, sender: mpsc::Sender<Utf8Bytes>) -> Connection {
        Connection {
            user_id,
            audience,
            sender,
            is_lost: false,
        }
    }

    pub fn send(&mut self, text: Utf8Bytes) {
        if self.sender.try_send(text).is_err() {
            self.is_lost = true;
        }
    }

    pub fn is_lost(&self) -> bool {
        self.is_lost || self.sender.is_closed()
    }
}
