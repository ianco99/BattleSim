use std::collections::VecDeque;

use crate::tables::HistoryEntry;

#[derive(Debug, Default)]
pub struct TableHistory {
    done_entries: VecDeque<HistoryEntry>,
    undone_entries: Vec<HistoryEntry>,
}

impl TableHistory {
    const MAXIMUM_ENTRIES: usize = 200;

    pub fn add(&mut self, entry: HistoryEntry) {
        self.undone_entries.clear();
        self.add_done(entry);
    }

    pub fn add_done(&mut self, entry: HistoryEntry) {
        self.done_entries.push_back(entry);
        if self.done_entries.len() > TableHistory::MAXIMUM_ENTRIES {
            self.done_entries.pop_front();
        }
    }

    pub fn add_undone(&mut self, entry: HistoryEntry) {
        self.undone_entries.push(entry);
    }

    pub fn take_last_done(&mut self) -> Option<HistoryEntry> {
        self.done_entries.pop_back()
    }

    pub fn take_last_undone(&mut self) -> Option<HistoryEntry> {
        self.undone_entries.pop()
    }

    pub fn last_done(&self) -> Option<&HistoryEntry> {
        self.done_entries.back()
    }

    pub fn last_undone(&self) -> Option<&HistoryEntry> {
        self.undone_entries.last()
    }
}
