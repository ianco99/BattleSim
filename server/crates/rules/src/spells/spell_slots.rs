use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellSlots {
    counts_by_level: BTreeMap<u32, u32>,
}

impl SpellSlots {
    pub const LOWEST_LEVEL: u32 = 1;

    pub fn from_first_level(counts: &[u32]) -> SpellSlots {
        let mut spell_slots: SpellSlots = SpellSlots::default();
        for (slot_level, count) in (SpellSlots::LOWEST_LEVEL..).zip(counts) {
            spell_slots.set_count_at(slot_level, *count);
        }
        spell_slots
    }

    pub fn count_at(&self, slot_level: u32) -> u32 {
        match self.counts_by_level.get(&slot_level) {
            Some(count) => *count,
            None => 0,
        }
    }

    pub fn lowest_level_left_for(&self, spell_level: u32) -> Option<u32> {
        for (slot_level, count) in &self.counts_by_level {
            if *slot_level >= spell_level && *count > 0 {
                return Some(*slot_level);
            }
        }
        None
    }

    pub(crate) fn set_count_at(&mut self, slot_level: u32, count: u32) {
        self.counts_by_level.insert(slot_level, count);
    }
}
