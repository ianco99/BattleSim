use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::rooms::{RoomID, RoomMember};
use crate::tables::{
    CombatantSheet, LogLine, Pointer, Preview, PreviewRequest, SharedPointer, Stroke, TableRequest,
    TableView,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct KnownLog {
    pub version: u32,
    pub next_sequence: usize,
}

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ClientMessage {
    SignIn {
        session_token: String,
        known_log: Option<KnownLog>,
    },
    Request {
        request_id: u32,
        request: TableRequest,
    },
    Preview {
        request_id: u32,
        preview: PreviewRequest,
        #[serde(default)]
        is_free: bool,
    },
    Point {
        pointer: Pointer,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RoomView {
    pub id: RoomID,
    pub name: String,
    pub invite_code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LogView {
    pub version: u32,
    pub is_continued: bool,
    pub next_sequence: usize,
    pub lines: Vec<LogLine>,
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ServerMessage {
    Welcome {
        member: RoomMember,
        room: RoomView,
        table: Box<TableView>,
        sheets: Vec<CombatantSheet>,
        log: LogView,
        strokes: Vec<Stroke>,
    },
    TableChanged {
        table: Box<TableView>,
    },
    SheetsChanged {
        sheets: Vec<CombatantSheet>,
    },
    LogChanged {
        log: LogView,
    },
    StrokeDrawn {
        stroke: Stroke,
    },
    StrokesErased {
        stroke_ids: Vec<u32>,
    },
    StrokesReplaced {
        strokes: Vec<Stroke>,
    },
    Pointed {
        shared_pointer: SharedPointer,
    },
    RequestAccepted {
        request_id: u32,
    },
    RequestRejected {
        request_id: u32,
        message: String,
    },
    PreviewReady {
        request_id: u32,
        preview: Preview,
    },
    Refused {
        message: String,
    },
}
