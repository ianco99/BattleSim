use rand::random;
use rules::combat::BattleEvent;

use crate::tables::{
    Difference, HistoryEntry, LoggedEvent, RoomTable, TableChange, TableMoment, TableProblem,
    TableSettings,
};

impl RoomTable {
    const UNNAMED_CHANGE: &'static str = "The last change";
    const START_OF_BATTLE: &'static str = "The battle starts";

    pub(super) fn take_moment(&self, are_events_kept: bool) -> TableMoment {
        TableMoment {
            settings: self.settings.clone(),
            strokes: self.strokes.clone(),
            scenes: self.scenes.clone(),
            event_count: self.battle_log.entries().len(),
            log_version: self.battle_log.version(),
            logged_events: are_events_kept.then(|| self.logged_events_from(0)),
        }
    }

    pub(super) fn remember_since(&mut self, moment: TableMoment, label: Option<&str>) {
        let entry: HistoryEntry = self.entry_since(moment, label);
        if !entry.is_empty() {
            self.history.add(entry);
        }
    }

    pub(super) fn return_to(&mut self, moment: TableMoment) {
        let is_battlefield_changed: bool = self.settings.battlefield != moment.settings.battlefield;
        self.settings = moment.settings;
        self.strokes = moment.strokes;
        self.scenes = moment.scenes;
        if let Some(logged_events) = moment.logged_events {
            self.replace_events(0, logged_events);
            self.battle_log
                .shorten(moment.log_version, moment.event_count);
        } else if is_battlefield_changed
            || self.battle.event_log().len() != moment.event_count
            || self.battle_log.entries().len() != moment.event_count
        {
            self.rebuild_battle(moment.event_count);
            self.battle_log
                .shorten(self.battle_log.version(), moment.event_count);
        }
    }

    pub(super) fn undo(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        if let Some(entry) = self.history.take_last_done() {
            let changes: Vec<TableChange> = self.go_through(entry.reversed());
            self.history.add_undone(entry);
            return Ok(changes);
        }

        let last_step_number: u32 = self.battle_log.last_step_number();
        if last_step_number == 0 {
            return Err(TableProblem::NothingToUndo);
        }
        let label: String = self.label_of_step(last_step_number);
        let moment: TableMoment = self.take_moment(true);
        let changes: Vec<TableChange> = self.go_back_to_step(last_step_number - 1)?;
        let undone_entry: HistoryEntry = self.entry_since(moment, Some(&label)).reversed();
        self.history.add_undone(undone_entry);
        Ok(changes)
    }

    pub(super) fn redo(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        let entry: HistoryEntry = self
            .history
            .take_last_undone()
            .ok_or(TableProblem::NothingToRedo)?;
        let changes: Vec<TableChange> = self.go_through(entry.clone());
        self.history.add_done(entry);
        Ok(changes)
    }

    pub(super) fn go_back_to_step(
        &mut self,
        step_number: u32,
    ) -> Result<Vec<TableChange>, TableProblem> {
        if step_number >= self.battle_log.last_step_number() {
            return Err(TableProblem::NothingToUndo);
        }

        let event_count: usize = self.battle_log.length_after_step(step_number);
        self.replace_events(event_count, Vec::new());
        self.forget_missing_combatants();
        self.pause_automatic_combatants();
        Ok(vec![
            TableChange::EventsReplaced {
                first_event_index: event_count,
            },
            TableChange::SettingsChanged,
        ])
    }

    pub(super) fn undo_label(&self) -> Option<String> {
        if let Some(entry) = self.history.last_done() {
            return Some(entry.label.clone());
        }
        match self.battle_log.last_step_number() {
            0 => None,
            last_step_number => Some(self.label_of_step(last_step_number)),
        }
    }

    pub(super) fn redo_label(&self) -> Option<String> {
        self.history
            .last_undone()
            .map(|entry: &HistoryEntry| entry.label.clone())
    }

    fn entry_since(&self, moment: TableMoment, label: Option<&str>) -> HistoryEntry {
        let (first_event_index, events): (usize, Difference<Vec<LoggedEvent>>) =
            self.event_difference_since(moment.event_count, moment.logged_events);
        let entry_label: String = match label {
            Some(label) => label.to_string(),
            None => self.label_of_events_from(first_event_index),
        };
        HistoryEntry {
            label: entry_label,
            first_event_index,
            events,
            settings: Difference::between(
                moment.settings.with_live_parts_of(&self.settings),
                self.settings.clone(),
            )
            .map(Box::new),
            strokes: Difference::between(moment.strokes, self.strokes.clone()),
            scenes: Difference::between(moment.scenes, self.scenes.clone()),
        }
    }

    fn event_difference_since(
        &self,
        event_count: usize,
        logged_events: Option<Vec<LoggedEvent>>,
    ) -> (usize, Difference<Vec<LoggedEvent>>) {
        let mut events_before: Vec<LoggedEvent> = match logged_events {
            Some(logged_events) => logged_events,
            None => {
                return (
                    event_count,
                    Difference {
                        before: Vec::new(),
                        after: self.logged_events_from(event_count),
                    },
                );
            }
        };

        let mut events_after: Vec<LoggedEvent> = self.logged_events_from(0);
        let mut first_event_index: usize = 0;
        while first_event_index < events_before.len()
            && events_before.get(first_event_index) == events_after.get(first_event_index)
        {
            first_event_index += 1;
        }
        (
            first_event_index,
            Difference {
                before: events_before.split_off(first_event_index),
                after: events_after.split_off(first_event_index),
            },
        )
    }

    fn go_through(&mut self, entry: HistoryEntry) -> Vec<TableChange> {
        let mut changes: Vec<TableChange> = Vec::new();
        let has_events: bool = entry.has_events();
        let previous_settings: TableSettings = self.settings.clone();
        if let Some(settings) = entry.settings {
            self.settings = settings.after.with_live_parts_of(&previous_settings);
        }
        if let Some(strokes) = entry.strokes {
            self.strokes = strokes.after;
            changes.push(TableChange::StrokesReplaced);
        }
        if let Some(scenes) = entry.scenes {
            self.scenes = scenes.after;
            changes.push(TableChange::ScenesReplaced);
        }
        if has_events {
            self.replace_events(entry.first_event_index, entry.events.after);
            changes.push(TableChange::EventsReplaced {
                first_event_index: entry.first_event_index,
            });
            self.pause_automatic_combatants();
        } else if self.settings.battlefield != previous_settings.battlefield {
            self.rebuild_battle(self.battle.event_log().len());
        }
        self.forget_missing_players();
        self.forget_missing_combatants();
        if self.settings.is_curtain_drawn != previous_settings.is_curtain_drawn {
            changes.push(TableChange::CurtainMoved);
        }
        changes.push(TableChange::SettingsChanged);
        changes
    }

    fn replace_events(&mut self, first_event_index: usize, logged_events: Vec<LoggedEvent>) {
        self.rebuild_battle(first_event_index);
        self.battle_log.shorten(random(), first_event_index);
        for logged_event in logged_events {
            self.repeat(
                logged_event.event,
                logged_event.step_number,
                logged_event.is_concealed,
            );
        }
    }

    fn logged_events_from(&self, first_event_index: usize) -> Vec<LoggedEvent> {
        let mut logged_events: Vec<LoggedEvent> = Vec::new();
        for (event, log_entry) in self
            .battle
            .event_log()
            .iter()
            .zip(self.battle_log.entries())
            .skip(first_event_index)
        {
            logged_events.push(LoggedEvent {
                event: event.clone(),
                step_number: log_entry.step_number,
                is_concealed: log_entry.is_concealed,
            });
        }
        logged_events
    }

    fn label_of_step(&self, step_number: u32) -> String {
        self.label_of_events_from(self.battle_log.length_after_step(step_number - 1))
    }

    fn label_of_events_from(&self, first_event_index: usize) -> String {
        let first_event: Option<&BattleEvent> = self.battle.event_log().get(first_event_index);
        if let Some(BattleEvent::InitiativeRolled { .. }) = first_event {
            return RoomTable::START_OF_BATTLE.to_string();
        }
        let mut telling_event_index: usize = first_event_index;
        for (event_index, event) in self
            .battle
            .event_log()
            .iter()
            .enumerate()
            .skip(first_event_index)
        {
            if let BattleEvent::CombatantSentAway { .. } = event {
                telling_event_index = event_index;
                break;
            }
        }
        match self.battle_log.first_line_from(telling_event_index) {
            Some(text) => text.to_string(),
            None => RoomTable::UNNAMED_CHANGE.to_string(),
        }
    }
}
