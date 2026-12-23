use rules::combat::{Battle, BattleEvent};
use rules::combatants::{CombatantID, SideID};

use crate::tables::{Audience, CombatantNames, LogKind, LogLine, TableSettings};

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub step_number: u32,
    pub is_concealed: bool,
    is_said_by_other_lines: bool,
    is_interruption: bool,
    kind: LogKind,
    text: String,
    text_without_hit_points: String,
    hit_points_side_id: Option<SideID>,
}

#[derive(Clone, Debug)]
pub struct BattleLog {
    version: u32,
    entries: Vec<LogEntry>,
}

impl LogEntry {
    pub fn create(
        event: &BattleEvent,
        battle: &Battle,
        combatant_names: &CombatantNames,
        step_number: u32,
        is_concealed: bool,
    ) -> LogEntry {
        let hit_points_side_id: Option<SideID> = event
            .hit_points_owner_id()
            .and_then(|combatant_id: CombatantID| {
                battle
                    .combatant(combatant_id)
                    .or_else(|| battle.away_combatant(combatant_id))
            })
            .map(|combatant| combatant.side_id());
        LogEntry {
            step_number,
            is_concealed: is_concealed || LogEntry::gives_away_a_reaction(event, battle),
            is_said_by_other_lines: LogEntry::repeats_other_lines(event),
            is_interruption: matches!(event, BattleEvent::ActionInterrupted { .. }),
            kind: LogKind::of(event),
            text: combatant_names.fill_in(&event.describe(battle)),
            text_without_hit_points: combatant_names
                .fill_in(&event.describe_without_hit_points(battle)),
            hit_points_side_id,
        }
    }

    fn repeats_other_lines(event: &BattleEvent) -> bool {
        match event {
            BattleEvent::TurnSlotStarted { combatant_ids, .. } => combatant_ids.len() == 1,
            BattleEvent::FreeActionStarted { .. } | BattleEvent::FreeActionEnded { .. } => true,
            _ => false,
        }
    }

    fn gives_away_a_reaction(event: &BattleEvent, battle: &Battle) -> bool {
        let mut reactor_ids: Vec<CombatantID> = Vec::new();
        match event {
            BattleEvent::ActionInterrupted { offers, .. } => {
                for offer in offers {
                    reactor_ids.push(offer.reactor_id());
                }
            }
            BattleEvent::ReactionDeclined { combatant_id }
            | BattleEvent::ReactionOfferWithdrawn { combatant_id } => {
                reactor_ids.push(*combatant_id);
            }
            _ => return false,
        }
        for reactor_id in reactor_ids {
            let side_id: Option<SideID> = battle
                .combatant(reactor_id)
                .map(|combatant| combatant.side_id());
            if side_id != Some(TableSettings::party_side_id()) {
                return true;
            }
        }
        false
    }

    fn text_for(&self, audience: Audience, settings: &TableSettings) -> &str {
        let are_hit_points_known: bool = audience == Audience::DungeonMaster
            || settings.are_hit_points_visible
            || self.hit_points_side_id.is_none()
            || self.hit_points_side_id == Some(TableSettings::party_side_id());
        if are_hit_points_known {
            &self.text
        } else {
            &self.text_without_hit_points
        }
    }
}

impl BattleLog {
    pub fn new(version: u32) -> BattleLog {
        BattleLog {
            version,
            entries: Vec::new(),
        }
    }

    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn entries(&self) -> &[LogEntry] {
        &self.entries
    }

    pub fn last_step_number(&self) -> u32 {
        match self.entries.last() {
            Some(entry) => entry.step_number,
            None => 0,
        }
    }

    pub fn add(&mut self, entry: LogEntry) {
        self.entries.push(entry);
    }

    pub fn length_after_step(&self, step_number: u32) -> usize {
        let mut length: usize = 0;
        for entry in &self.entries {
            if entry.step_number <= step_number {
                length += 1;
            }
        }
        length
    }

    pub fn first_line_from(&self, first_sequence: usize) -> Option<&str> {
        self.entries
            .iter()
            .skip(first_sequence)
            .find(|entry: &&LogEntry| !entry.is_said_by_other_lines)
            .map(|entry: &LogEntry| entry.text.as_str())
    }

    pub fn interrupted_line_for(
        &self,
        audience: Audience,
        settings: &TableSettings,
    ) -> Option<String> {
        let interruption_index: usize = self
            .entries
            .iter()
            .rposition(|entry: &LogEntry| entry.is_interruption)?;
        let interrupted_entry: &LogEntry = self.entries.get(interruption_index.checked_sub(1)?)?;
        if interrupted_entry.is_concealed && audience == Audience::Players {
            return None;
        }
        Some(interrupted_entry.text_for(audience, settings).to_string())
    }

    pub fn shorten(&mut self, version: u32, length: usize) {
        self.version = version;
        self.entries.truncate(length);
    }

    pub fn lines_for(
        &self,
        audience: Audience,
        settings: &TableSettings,
        first_sequence: usize,
    ) -> Vec<LogLine> {
        let mut lines: Vec<LogLine> = Vec::new();
        for (sequence, entry) in self.entries.iter().enumerate().skip(first_sequence) {
            let is_kept_secret: bool = entry.is_concealed && audience == Audience::Players;
            if is_kept_secret || entry.is_said_by_other_lines {
                continue;
            }
            lines.push(LogLine {
                sequence,
                step_number: entry.step_number,
                kind: entry.kind,
                text: entry.text_for(audience, settings).to_string(),
            });
        }
        lines
    }
}
