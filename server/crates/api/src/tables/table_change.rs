#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableChange {
    StepRecorded { first_event_index: usize },
    BattleRewound { event_count: usize },
    BattleReplaced,
    SettingsChanged,
    StrokeDrawn { stroke_id: u32 },
    StrokesErased { stroke_ids: Vec<u32> },
    StrokesCleared,
}
