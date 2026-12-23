mod active_effects;
mod attacks;
mod basic_actions;
mod bindings;
mod concentration;
mod conditions;
mod creature_traits;
mod creature_traits_with_effects;
mod dungeon_master_commands;
mod effects;
mod hit_points;
mod lasting_areas;
mod maneuvers;
mod movement;
mod multiattacks;
mod reaction_spells;
mod reactions;
mod readied_actions;
mod roster_changes;
mod special_actions;
mod spells;
mod targeting;
mod turns;

use std::collections::btree_map::Values;

use crate::actions::ActionOption;
use crate::areas::ActiveArea;
use crate::battlefields::{Battlefield, OccupiedSpace};
use crate::combat::{
    BattleEvent, BattlePhase, BattleState, DungeonMasterCommand, InitiativeEntry, Intent,
    InterruptedAction, InterruptedMove, RuleViolation, TurnSlot, TurnState, TurnTracker,
};
use crate::combatants::{Combatant, CombatantID};
use crate::dice::DiceRoller;
use crate::rulesets::Ruleset;

pub struct Battle {
    state: BattleState,
    dice_roller: DiceRoller,
    event_log: Vec<BattleEvent>,
}

impl Battle {
    const MINIMUM_SIDES: usize = 2;
    const UNKNOWN_COMBATANT_NAME: &str = "an unknown combatant";
    const UNKNOWN_ATTACK_NAME: &str = "an unknown attack";
    const UNKNOWN_TRAIT_NAME: &str = "an unknown trait";
    const UNKNOWN_SPECIAL_ACTION_NAME: &str = "an unknown special action";
    const UNKNOWN_SPELL_NAME: &str = "an unknown spell";

    pub fn new(
        ruleset: Box<dyn Ruleset>,
        battlefield: Box<dyn Battlefield>,
        dice_roller: DiceRoller,
    ) -> Battle {
        Battle {
            state: BattleState::new(ruleset, battlefield),
            dice_roller,
            event_log: Vec::new(),
        }
    }

    pub fn replay(
        ruleset: Box<dyn Ruleset>,
        battlefield: Box<dyn Battlefield>,
        dice_roller: DiceRoller,
        events: &[BattleEvent],
    ) -> Battle {
        let mut battle: Battle = Battle::new(ruleset, battlefield, dice_roller);
        for event in events {
            battle.repeat(event.clone());
        }
        battle
    }

    pub fn repeat(&mut self, event: BattleEvent) {
        self.record(event);
    }

    pub fn ruleset(&self) -> &dyn Ruleset {
        self.state.ruleset()
    }

    pub fn battlefield(&self) -> &dyn Battlefield {
        self.state.battlefield()
    }

    pub fn phase(&self) -> BattlePhase {
        self.state.phase()
    }

    pub fn round(&self) -> u32 {
        self.state.turn_tracker().round()
    }

    pub fn active_turns(&self) -> &[TurnState] {
        self.state.turn_tracker().active_turns()
    }

    pub fn awaited_combatant_ids(&self) -> Vec<CombatantID> {
        if !self.state.is_in_progress() {
            return Vec::new();
        }
        if let Some(reactor_id) = self.state.awaited_reactor_id() {
            return vec![reactor_id];
        }

        let mut awaited_combatant_ids: Vec<CombatantID> = Vec::new();
        for active_turn in self.active_turns() {
            awaited_combatant_ids.push(active_turn.combatant_id());
        }
        awaited_combatant_ids
    }

    pub fn interrupted_action(&self) -> Option<&InterruptedAction> {
        self.state.interrupted_action()
    }

    pub fn interrupted_move(&self) -> Option<&InterruptedMove> {
        self.state.interrupted_move()
    }

    pub fn triggered_combatant_id(&self) -> Option<CombatantID> {
        self.state.triggered_combatant_id()
    }

    pub fn active_areas(&self) -> &[ActiveArea] {
        self.state.active_areas().all()
    }

    pub fn is_field_of_view_hiding_enabled(&self) -> bool {
        self.state.is_field_of_view_hiding_enabled()
    }

    pub fn turn_order(&self) -> &[TurnSlot] {
        self.state.turn_tracker().turn_order()
    }

    pub fn current_slot_index(&self) -> usize {
        self.state.turn_tracker().current_slot_index()
    }

    pub fn initiative_total(&self, combatant_id: CombatantID) -> Option<i64> {
        self.state.turn_tracker().initiative_total(combatant_id)
    }

    pub fn event_log(&self) -> &[BattleEvent] {
        &self.event_log
    }

    pub fn combatant(&self, combatant_id: CombatantID) -> Option<&Combatant> {
        self.state.roster().find(combatant_id)
    }

    pub fn combatants(&self) -> Values<'_, CombatantID, Combatant> {
        self.state.roster().combatants()
    }

    pub fn combatant_name(&self, combatant_id: CombatantID) -> &str {
        match self.state.roster().find(combatant_id) {
            Some(combatant) => combatant.name(),
            None => Battle::UNKNOWN_COMBATANT_NAME,
        }
    }

    pub fn is_space_free(
        &self,
        space: OccupiedSpace,
        moving_combatant_id: Option<CombatantID>,
    ) -> bool {
        self.state
            .check_space_is_free(space, moving_combatant_id)
            .is_ok()
    }

    pub fn attack_name(&self, combatant_id: CombatantID, attack_index: usize) -> &str {
        let combatant: &Combatant = match self.state.roster().find(combatant_id) {
            Some(combatant) => combatant,
            None => return Battle::UNKNOWN_ATTACK_NAME,
        };

        match combatant.attack(attack_index) {
            Some(attack) => &attack.name,
            None => Battle::UNKNOWN_ATTACK_NAME,
        }
    }

    pub fn spell_name(&self, combatant_id: CombatantID, spell_index: usize) -> &str {
        match self.state.roster().require_spell(combatant_id, spell_index) {
            Ok((_, spell)) => &spell.name,
            Err(_) => Battle::UNKNOWN_SPELL_NAME,
        }
    }

    pub fn trait_name(&self, combatant_id: CombatantID, trait_index: usize) -> &str {
        let combatant: &Combatant = match self.state.roster().find(combatant_id) {
            Some(combatant) => combatant,
            None => return Battle::UNKNOWN_TRAIT_NAME,
        };

        match combatant.stat_block().traits.get(trait_index) {
            Some(creature_trait) => creature_trait.name(),
            None => Battle::UNKNOWN_TRAIT_NAME,
        }
    }

    pub fn action_option_name(
        &self,
        combatant_id: CombatantID,
        action_option: ActionOption,
    ) -> &str {
        let special_action_index: usize = match action_option {
            ActionOption::Attack { attack_index } => {
                return self.attack_name(combatant_id, attack_index);
            }
            ActionOption::SpecialAction {
                special_action_index,
            } => special_action_index,
            ActionOption::Spell { spell_index } => {
                return self.spell_name(combatant_id, spell_index);
            }
            ActionOption::Trait { trait_index } => {
                return self.trait_name(combatant_id, trait_index);
            }
        };
        let combatant: &Combatant = match self.state.roster().find(combatant_id) {
            Some(combatant) => combatant,
            None => return Battle::UNKNOWN_SPECIAL_ACTION_NAME,
        };

        match combatant.special_action(special_action_index) {
            Some(special_action) => &special_action.name,
            None => Battle::UNKNOWN_SPECIAL_ACTION_NAME,
        }
    }

    pub fn start(&mut self) -> Result<Vec<BattleEvent>, RuleViolation> {
        if self.state.phase() != BattlePhase::Setup {
            return Err(RuleViolation::BattleAlreadyStarted);
        }

        if self.state.roster().sides_still_standing().len() < Battle::MINIMUM_SIDES {
            return Err(RuleViolation::NotEnoughSides);
        }

        let first_new_event_index: usize = self.event_log.len();

        let mut initiative_entries: Vec<InitiativeEntry> = Vec::new();
        for combatant_id in self.state.roster().combatant_ids() {
            initiative_entries.push(self.roll_initiative_for(combatant_id));
        }

        initiative_entries.sort_by(InitiativeEntry::compare_turn_order);
        let mut turn_order: Vec<TurnSlot> = Vec::new();
        for initiative_entry in &initiative_entries {
            turn_order.push(TurnSlot::single(initiative_entry.combatant_id));
        }

        self.record(BattleEvent::TurnOrderSet {
            turn_order,
            current_slot_index: TurnTracker::FIRST_SLOT_INDEX,
        });
        self.record(BattleEvent::RoundStarted {
            round: TurnTracker::FIRST_ROUND,
        });
        self.begin_turn_slot(TurnTracker::FIRST_SLOT_INDEX);

        Ok(self.events_since(first_new_event_index))
    }

    pub fn submit(&mut self, intent: Intent) -> Result<Vec<BattleEvent>, RuleViolation> {
        let first_new_event_index: usize = self.event_log.len();

        match intent {
            Intent::Move {
                combatant_id,
                waypoints,
            } => self.resolve_move(combatant_id, &waypoints)?,
            Intent::MoveAggressively {
                combatant_id,
                target_id,
                waypoints,
            } => self.resolve_move_aggressively(combatant_id, target_id, &waypoints)?,
            Intent::Dash {
                combatant_id,
                action_cost,
            } => self.resolve_dash(combatant_id, action_cost)?,
            Intent::Disengage {
                combatant_id,
                action_cost,
            } => self.resolve_disengage(combatant_id, action_cost)?,
            Intent::Dodge {
                combatant_id,
                action_cost,
            } => self.resolve_dodge(combatant_id, action_cost)?,
            Intent::Help {
                combatant_id,
                target_id,
                action_cost,
            } => self.resolve_help(combatant_id, target_id, action_cost)?,
            Intent::Hide {
                combatant_id,
                action_cost,
            } => self.resolve_hide(combatant_id, action_cost)?,
            Intent::Ready {
                combatant_id,
                readied_action,
            } => self.resolve_ready(combatant_id, readied_action)?,
            Intent::DropProne { combatant_id } => self.resolve_drop_prone(combatant_id)?,
            Intent::StandUp { combatant_id } => self.resolve_stand_up(combatant_id)?,
            Intent::Attack {
                attacker_id,
                target_id,
                attack_index,
            } => self.resolve_attack(attacker_id, target_id, attack_index)?,
            Intent::Parry { combatant_id } => self.resolve_parry(combatant_id)?,
            Intent::PerformManeuver {
                combatant_id,
                target_id,
                maneuver,
            } => self.resolve_maneuver(combatant_id, target_id, maneuver)?,
            Intent::ReleaseGrapple {
                combatant_id,
                target_id,
            } => self.resolve_release_grapple(combatant_id, target_id)?,
            Intent::UseSpecialAction {
                combatant_id,
                special_action_index,
                aim,
            } => self.resolve_use_special_action(combatant_id, special_action_index, aim)?,
            Intent::CastSpell {
                caster_id,
                spell_index,
                casting_level,
                aim,
            } => self.resolve_cast_spell(caster_id, spell_index, casting_level, aim)?,
            Intent::CastReactionSpell {
                caster_id,
                spell_index,
                casting_level,
            } => self.resolve_cast_reaction_spell(caster_id, spell_index, casting_level)?,
            Intent::MoveArea {
                combatant_id,
                area_id,
                aim,
            } => self.resolve_move_area(combatant_id, area_id, &aim)?,
            Intent::EndConcentration { combatant_id } => {
                self.resolve_end_concentration(combatant_id)?
            }
            Intent::BreakFree {
                combatant_id,
                condition,
            } => self.resolve_break_free(combatant_id, condition)?,
            Intent::AttackBinding {
                attacker_id,
                bound_combatant_id,
                condition,
                attack_index,
            } => self.resolve_attack_binding(
                attacker_id,
                bound_combatant_id,
                condition,
                attack_index,
            )?,
            Intent::TakeOpportunityAttack {
                combatant_id,
                attack_index,
            } => self.resolve_opportunity_attack(combatant_id, attack_index)?,
            Intent::TakeReadiedAttack {
                combatant_id,
                target_id,
            } => self.resolve_take_readied_attack(combatant_id, target_id)?,
            Intent::TakeReadiedMove {
                combatant_id,
                waypoints,
            } => self.resolve_take_readied_move(combatant_id, &waypoints)?,
            Intent::DeclineReaction { combatant_id } => {
                self.resolve_decline_reaction(combatant_id)?
            }
            Intent::EndTurn { combatant_id } => self.resolve_end_turn(combatant_id)?,
        }

        Ok(self.events_since(first_new_event_index))
    }

    pub fn submit_dungeon_master_command(
        &mut self,
        command: DungeonMasterCommand,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        if let BattlePhase::Ended { .. } = self.state.phase() {
            return Err(RuleViolation::BattleIsOver);
        }

        let first_new_event_index: usize = self.event_log.len();

        match command {
            DungeonMasterCommand::SetTurnOrder { turn_order } => {
                self.resolve_set_turn_order(turn_order)?
            }
            DungeonMasterCommand::PlaceCombatant {
                combatant_id,
                position,
            } => self.resolve_place_combatant(combatant_id, position)?,
            DungeonMasterCommand::RemoveCombatant { combatant_id } => {
                self.resolve_remove_combatant(combatant_id)?
            }
            DungeonMasterCommand::EndBattle => self.resolve_end_battle()?,
            DungeonMasterCommand::DealDamage {
                combatant_id,
                amount,
                damage_type,
            } => self.resolve_dungeon_master_damage(combatant_id, amount, damage_type)?,
            DungeonMasterCommand::RestoreHitPoints {
                combatant_id,
                amount,
            } => self.resolve_restore_hit_points(combatant_id, amount)?,
            DungeonMasterCommand::SetAttackBonus {
                combatant_id,
                attack_index,
                attack_bonus,
            } => self.resolve_set_attack_bonus(combatant_id, attack_index, attack_bonus)?,
            DungeonMasterCommand::ApplyCondition {
                combatant_id,
                condition,
            } => self.resolve_apply_condition(combatant_id, condition)?,
            DungeonMasterCommand::RemoveCondition {
                combatant_id,
                condition,
            } => self.resolve_remove_condition(combatant_id, condition)?,
            DungeonMasterCommand::EndEffect {
                combatant_id,
                source,
            } => self.resolve_end_effect(combatant_id, source)?,
            DungeonMasterCommand::EndArea { area_id } => self.resolve_end_area(area_id)?,
            DungeonMasterCommand::SetExhaustionLevel {
                combatant_id,
                exhaustion_level,
            } => self.resolve_set_exhaustion_level(combatant_id, exhaustion_level)?,
            DungeonMasterCommand::RevealCombatant { combatant_id } => {
                self.resolve_reveal_combatant(combatant_id)?
            }
            DungeonMasterCommand::SetFieldOfViewHiding { is_enabled } => {
                self.resolve_set_field_of_view_hiding(is_enabled)
            }
            DungeonMasterCommand::TriggerReadiedAction { combatant_id } => {
                self.resolve_trigger_readied_action(combatant_id)?
            }
        }

        Ok(self.events_since(first_new_event_index))
    }

    fn events_since(&self, first_event_index: usize) -> Vec<BattleEvent> {
        self.event_log[first_event_index..].to_vec()
    }

    fn record(&mut self, event: BattleEvent) {
        self.state.apply(&event);
        self.event_log.push(event);
    }
}
