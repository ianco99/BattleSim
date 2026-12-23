use std::sync::Arc;

use crate::tables::{LoggedEvent, Scene, Stroke, TableSettings};

#[derive(Clone, Debug, PartialEq)]
pub struct Difference<Value> {
    pub before: Value,
    pub after: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub label: String,
    pub first_event_index: usize,
    pub events: Difference<Vec<LoggedEvent>>,
    pub settings: Option<Box<Difference<TableSettings>>>,
    pub strokes: Option<Difference<Vec<Arc<Stroke>>>>,
    pub scenes: Option<Difference<Vec<Arc<Scene>>>>,
}

impl<Value: PartialEq> Difference<Value> {
    pub fn between(before: Value, after: Value) -> Option<Difference<Value>> {
        if before == after {
            return None;
        }
        Some(Difference { before, after })
    }
}

impl<Value: Clone> Difference<Value> {
    fn reversed(&self) -> Difference<Value> {
        Difference {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

impl HistoryEntry {
    pub fn is_empty(&self) -> bool {
        !self.has_events()
            && self.settings.is_none()
            && self.strokes.is_none()
            && self.scenes.is_none()
    }

    pub fn has_events(&self) -> bool {
        !self.events.before.is_empty() || !self.events.after.is_empty()
    }

    pub fn reversed(&self) -> HistoryEntry {
        HistoryEntry {
            label: self.label.clone(),
            first_event_index: self.first_event_index,
            events: self.events.reversed(),
            settings: self
                .settings
                .as_deref()
                .map(|settings: &Difference<TableSettings>| Box::new(settings.reversed())),
            strokes: self.strokes.as_ref().map(Difference::reversed),
            scenes: self.scenes.as_ref().map(Difference::reversed),
        }
    }
}
