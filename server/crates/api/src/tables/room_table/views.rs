use rules::combat::TurnState;
use rules::combatants::{Combatant, CombatantID};

use crate::rooms::RoomMember;
use crate::sheets::StatBlockSheet;
use crate::tables::{
    AreaView, Audience, CombatantFeature, CombatantNames, CombatantSheet, CombatantView,
    DecisionView, KnownLog, LogView, MemberView, PhaseView, RoomTable, RoomView, TableView,
    TurnSlotView, TurnView,
};

impl RoomTable {
    pub fn room_view(&self, audience: Audience) -> RoomView {
        RoomView {
            id: self.room.id,
            name: self.room.name.clone(),
            invite_code: (audience == Audience::DungeonMaster)
                .then(|| self.room.invite_code.clone()),
        }
    }

    pub fn view_for(&self, audience: Audience) -> TableView {
        let combatant_names: CombatantNames =
            CombatantNames::known_to(&self.battle, &self.settings, audience);
        let mut combatants: Vec<CombatantView> = Vec::new();
        for combatant in self.battle.combatants() {
            if self.is_shown_to(combatant, audience) {
                combatants.push(CombatantView::create(
                    combatant,
                    &self.battle,
                    &self.settings,
                    audience,
                    &combatant_names,
                ));
            }
        }

        let is_for_dungeon_master: bool = audience == Audience::DungeonMaster;
        let is_behind_curtain: bool = !is_for_dungeon_master && self.settings.is_curtain_drawn;
        TableView {
            edition: self.room.edition,
            phase: PhaseView::create(self.battle.phase()),
            round: self.battle.round(),
            step_number: self.battle_log.last_step_number(),
            turn_order: self.turn_order_for(audience),
            active_turns: self.active_turns_for(audience),
            decision: if is_behind_curtain {
                None
            } else {
                DecisionView::create(&self.battle, &self.settings, &self.battle_log, audience)
            },
            combatants,
            areas: if is_behind_curtain {
                Vec::new()
            } else {
                AreaView::all_in(&self.battle, &self.settings, audience)
            },
            battlefield: self.settings.battlefield,
            map_placement: self
                .settings
                .map_placement
                .clone()
                .filter(|_| !is_behind_curtain),
            members: self.member_views(),
            claim_requests: self.settings.claim_requests.clone(),
            is_claiming_enabled: self.settings.is_claiming_enabled,
            are_hit_points_visible: self.settings.are_hit_points_visible,
            is_automatic_play_paused: self.settings.is_automatic_play_paused,
            is_field_of_view_hiding_enabled: self.battle.is_field_of_view_hiding_enabled(),
            is_ending_automatic: self.battle.is_ending_automatic(),
            is_curtain_drawn: self.settings.is_curtain_drawn,
            can_players_move_freely: self.settings.can_players_move_freely,
            is_saved_battle_unreadable: self.is_saved_battle_unreadable
                && is_for_dungeon_master
                && self.battle.event_log().is_empty(),
            away_combatants: if is_for_dungeon_master {
                self.away_combatant_views()
            } else {
                Vec::new()
            },
            scenes: if is_for_dungeon_master {
                self.scene_views()
            } else {
                Vec::new()
            },
            undo_label: self.undo_label().filter(|_| is_for_dungeon_master),
            redo_label: self.redo_label().filter(|_| is_for_dungeon_master),
        }
    }

    pub fn sheets_for(&self, audience: Audience) -> Vec<CombatantSheet> {
        let mut sheets: Vec<CombatantSheet> = Vec::new();
        for combatant in self.battle.combatants() {
            if !self.is_shown_to(combatant, audience)
                || !CombatantView::is_open_to(combatant, &self.settings, audience)
            {
                continue;
            }
            let features: Vec<CombatantFeature> =
                match self.settings.records_by_combatant_id.get(&combatant.id()) {
                    Some(record) => record.features.clone(),
                    None => Vec::new(),
                };
            sheets.push(CombatantSheet {
                combatant_id: combatant.id(),
                stat_block: StatBlockSheet::create(combatant.stat_block()),
                features,
            });
        }
        sheets
    }

    pub fn log_for(&self, audience: Audience, known_log: Option<KnownLog>) -> LogView {
        let first_sequence: usize = match known_log {
            Some(known_log)
                if known_log.version == self.battle_log.version()
                    && known_log.next_sequence <= self.battle_log.entries().len() =>
            {
                known_log.next_sequence
            }
            _ => 0,
        };
        LogView {
            version: self.battle_log.version(),
            is_continued: first_sequence > 0,
            next_sequence: self.battle_log.entries().len(),
            lines: self
                .battle_log
                .lines_for(audience, &self.settings, first_sequence),
        }
    }

    fn is_shown_to(&self, combatant: &Combatant, audience: Audience) -> bool {
        if combatant.has_left() {
            return false;
        }
        if audience == Audience::DungeonMaster {
            return true;
        }
        let is_behind_curtain: bool = self.settings.is_curtain_drawn
            && !CombatantView::is_open_to(combatant, &self.settings, audience);
        !self.settings.is_concealed(combatant.id()) && !is_behind_curtain
    }

    fn turn_order_for(&self, audience: Audience) -> Vec<TurnSlotView> {
        let mut turn_order: Vec<TurnSlotView> = Vec::new();
        for (slot_index, turn_slot) in self.battle.turn_order().iter().enumerate() {
            let mut combatant_ids: Vec<CombatantID> = Vec::new();
            for combatant_id in turn_slot.combatant_ids() {
                if let Some(combatant) = self.battle.combatant(*combatant_id)
                    && self.is_shown_to(combatant, audience)
                {
                    combatant_ids.push(*combatant_id);
                }
            }
            if !combatant_ids.is_empty() {
                turn_order.push(TurnSlotView {
                    combatant_ids,
                    is_current: slot_index == self.battle.current_slot_index(),
                });
            }
        }
        turn_order
    }

    fn active_turns_for(&self, audience: Audience) -> Vec<TurnView> {
        let mut active_turns: Vec<TurnView> = Vec::new();
        for turn in self.battle.active_turns() {
            let turn: &TurnState = turn;
            let is_shown: bool = self
                .battle
                .combatant(turn.combatant_id())
                .is_some_and(|combatant: &Combatant| self.is_shown_to(combatant, audience));
            if is_shown {
                active_turns.push(TurnView {
                    combatant_id: turn.combatant_id(),
                    has_used_action: turn.has_used_action(),
                    has_used_bonus_action: turn.has_used_bonus_action(),
                    has_attacked: turn.has_attacked(),
                    has_disengaged: turn.has_disengaged(),
                    remaining_movement_in_feet: turn.remaining_movement_in_feet(),
                    remaining_attacks: turn.remaining_attacks().to_string(),
                });
            }
        }
        active_turns
    }

    fn member_views(&self) -> Vec<MemberView> {
        let mut member_views: Vec<MemberView> = Vec::new();
        for member in &self.members {
            let member: &RoomMember = member;
            member_views.push(MemberView {
                user_id: member.user_id,
                username: member.username.clone(),
                role: member.role,
                is_connected: self.connected_user_ids.contains(&member.user_id),
            });
        }
        member_views
    }
}
