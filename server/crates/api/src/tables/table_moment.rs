use std::sync::Arc;

use crate::tables::{LoggedEvent, Scene, Stroke, TableSettings};

pub struct TableMoment {
    pub settings: TableSettings,
    pub strokes: Vec<Arc<Stroke>>,
    pub scenes: Vec<Arc<Scene>>,
    pub event_count: usize,
    pub log_version: u32,
    pub logged_events: Option<Vec<LoggedEvent>>,
}
