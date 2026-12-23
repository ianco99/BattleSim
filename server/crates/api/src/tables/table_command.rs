use axum::extract::ws::Utf8Bytes;
use tokio::sync::{mpsc, oneshot};

use crate::accounts::UserID;
use crate::simulations::BattleSnapshot;
use crate::tables::{KnownLog, Pointer, PreviewRequest, TableProblem, TableRequest};

pub type SnapshotReply = Result<BattleSnapshot, TableProblem>;

pub struct TableConnection {
    pub connection_id: u64,
}

pub enum TableCommand {
    Connect {
        user_id: UserID,
        known_log: Option<KnownLog>,
        sender: mpsc::Sender<Utf8Bytes>,
        reply: oneshot::Sender<TableConnection>,
    },
    Disconnect {
        connection_id: u64,
    },
    Request {
        connection_id: u64,
        request_id: u32,
        request: TableRequest,
    },
    Preview {
        connection_id: u64,
        request_id: u32,
        preview_request: PreviewRequest,
        is_free: bool,
    },
    Point {
        connection_id: u64,
        pointer: Pointer,
    },
    TakeSnapshot {
        reply: oneshot::Sender<SnapshotReply>,
    },
    RefreshMembers,
    Close,
}
