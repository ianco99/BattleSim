use std::collections::BTreeMap;
use std::slice;

use crate::actions::{ActionAim, ActionOption, ActionTargeting, CastingTime, ReactionTrigger};
use crate::combat::{
    Battle, BattleEvent, PendingAction, PendingSpell, PlannedSpell, PreparedAttack, ReactionOffer,
    RuleViolation, TargetSearch,
};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow};
use crate::conditions::ConditionKind;
use crate::dice::{DiceExpression, DiceRoll};
use crate::effects::{Effect, EffectContext, EffectEndTrigger};
use crate::spells::{
    Concentration, InnateCasting, Spell, SpellAttackKind, SpellCastThisTurn, SpellResolution,
    Spellcasting,
};

impl Battle {
    pub fn plan_spell(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: &ActionAim,
    ) -> Result<PlannedSpell, RuleViolation> {
        if !self.is_reaction_judged_by_hand(caster_id, spell_index) {
            self.require_turn_to_act(caster_id)?;
        }
        let (_, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        if !self.is_acting_freely(caster_id) {
            self.require_time_to_cast(caster_id, spell_index, spell)?;
        }
        self.require_casting_level(caster_id, spell, casting_level)?;
        if let Some(repeat) = spell.repeat
            && repeat.is_cast_idle_with(aim)
        {
            return self.prepare_idle_spell(caster_id, spell_index, casting_level, aim);
        }
        self.prepare_spell(caster_id, spell_index, casting_level, aim)
    }

    pub(super) fn prepare_spell(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: &ActionAim,
    ) -> Result<PlannedSpell, RuleViolation> {
        let (spellcasting, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        let caster: &Combatant = &self.state.roster()[caster_id];
        let difficulty_class: u32 = caster.spell_difficulty_class(spellcasting);
        let spellcasting_modifier: i64 = spellcasting.modifier(&caster.stat_block().ability_scores);
        let mut effects: Vec<Effect> = spell.effects_when_cast(
            casting_level,
            spellcasting.caster_level,
            spellcasting_modifier,
        );
        if let Some(lasting_effect_group) = spell.lasting_part_when_cast(
            casting_level,
            spellcasting.caster_level,
            spellcasting_modifier,
            difficulty_class,
        ) {
            effects.push(spell.start_of_lasting_part(lasting_effect_group));
        }

        let maximum_count: u32 = match spell.targeting {
            ActionTargeting::Creatures { count, .. } => {
                spell.target_count_when_cast(count, casting_level, spellcasting.caster_level)
            }
            _ => 1,
        };
        let target_search: TargetSearch = TargetSearch {
            combatant_id: caster_id,
            action_option: ActionOption::Spell { spell_index },
            targeting: spell.targeting,
            maximum_count,
            range_in_feet: spell.range.in_feet(),
            is_harmful: spell.is_harmful(),
        };
        let mut planned_spell: PlannedSpell =
            self.spell_without_targets(caster_id, spellcasting, spell, casting_level);
        planned_spell.effects = effects;
        planned_spell.target_ids = self.find_targets(target_search, aim)?;
        planned_spell.active_area = self.plan_area(&planned_spell, target_search, aim)?;
        Ok(planned_spell)
    }

    pub(super) fn spell_without_targets(
        &self,
        caster_id: CombatantID,
        spellcasting: &Spellcasting,
        spell: &Spell,
        casting_level: u32,
    ) -> PlannedSpell {
        let caster: &Combatant = &self.state.roster()[caster_id];
        PlannedSpell {
            spell: spell.clone(),
            casting_level,
            target_ids: Vec::new(),
            effects: Vec::new(),
            attack_bonus: caster.spell_attack_bonus(spellcasting)
                - i64::from(caster.d20_penalty(self.state.ruleset())),
            difficulty_class: caster.spell_difficulty_class(spellcasting),
            active_area: None,
        }
    }

    pub(super) fn resolve_cast_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: ActionAim,
    ) -> Result<(), RuleViolation> {
        let planned_spell: PlannedSpell =
            self.plan_spell(caster_id, spell_index, casting_level, &aim)?;

        self.perform_spell(caster_id, spell_index, aim, planned_spell);
        self.settle_consequences();
        Ok(())
    }

    pub(super) fn perform_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        aim: ActionAim,
        planned_spell: PlannedSpell,
    ) {
        self.record_casting_time(caster_id, &planned_spell.spell);
        self.pay_for_spell(caster_id, &planned_spell);
        if planned_spell.spell.duration.is_concentration() {
            self.end_concentration(caster_id);
        }
        self.record(BattleEvent::SpellCast {
            caster_id,
            spell_index,
            spell_cast: SpellCastThisTurn {
                spell_level: planned_spell.spell.level,
                casting_time: planned_spell.spell.casting_time,
            },
            casting_level: planned_spell.casting_level,
            aim: aim.clone(),
            target_ids: planned_spell.target_ids.clone(),
        });
        self.start_concentration(caster_id, spell_index, &planned_spell);
        if let Some(active_area) = &planned_spell.active_area {
            self.start_area(active_area);
        }

        self.allow_repeats(caster_id, spell_index, &planned_spell);

        let is_attack: bool = matches!(
            planned_spell.spell.resolution,
            SpellResolution::AttackRoll { .. }
        );
        if !is_attack {
            self.end_effects_when(caster_id, EffectEndTrigger::TargetCastsSpell);
        }
        if planned_spell.acts_at_once() {
            self.resolve_spell(caster_id, spell_index, &planned_spell);
        }
        if let ActionAim::Space { position } = aim {
            self.teleport(caster_id, position);
        }
        if is_attack {
            self.end_effects_when(caster_id, EffectEndTrigger::TargetCastsSpell);
        }

        let is_still_hiding: bool = self.state.roster()[caster_id]
            .hiding_stealth_total()
            .is_some();
        if planned_spell.spell.is_verbal && is_still_hiding {
            self.record(BattleEvent::HidingEnded {
                combatant_id: caster_id,
            });
        }
    }

    pub(super) fn resolve_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) {
        match planned_spell.spell.resolution {
            SpellResolution::Automatic => {
                self.resolve_automatic_spell(caster_id, spell_index, planned_spell);
            }
            SpellResolution::AttackRoll { kind } => {
                self.make_spell_attacks(caster_id, spell_index, kind, planned_spell);
            }
            SpellResolution::HitPointPool { dice } => {
                self.spread_hit_point_pool(caster_id, spell_index, dice, planned_spell);
            }
            SpellResolution::SavingThrow {
                ability,
                is_damage_halved_on_success,
                ..
            } => {
                let saving_throw: SavingThrow = SavingThrow {
                    ability,
                    difficulty_class: planned_spell.difficulty_class,
                };
                self.apply_spell_after_saving_throws(
                    caster_id,
                    spell_index,
                    saving_throw,
                    is_damage_halved_on_success,
                    planned_spell,
                );
            }
        }
    }

    fn pay_for_spell(&mut self, caster_id: CombatantID, planned_spell: &PlannedSpell) {
        if planned_spell.spell.is_cantrip() {
            return;
        }
        match self.innate_casting_of(caster_id, &planned_spell.spell, planned_spell.casting_level) {
            Some(innate_casting) => {
                if let Some(resource_cost) = innate_casting.resource_cost {
                    self.spend_resource(caster_id, &resource_cost.resource, resource_cost.amount);
                }
            }
            None => self.expend_spell_slot(caster_id, planned_spell.casting_level),
        }
    }

    fn innate_casting_of(
        &self,
        caster_id: CombatantID,
        spell: &Spell,
        casting_level: u32,
    ) -> Option<InnateCasting> {
        self.state.roster()[caster_id]
            .spellcasting()?
            .innate_casting_of(&spell.id)
            .filter(|innate_casting: &&InnateCasting| innate_casting.casting_level == casting_level)
            .cloned()
    }

    fn record_casting_time(&mut self, combatant_id: CombatantID, spell: &Spell) {
        match spell.casting_time {
            CastingTime::Action => self.record_action_with(combatant_id, &spell.name),
            CastingTime::BonusAction => self.record(BattleEvent::BonusActionUsed { combatant_id }),
            CastingTime::Reaction => self.record(BattleEvent::ReactionUsed { combatant_id }),
            CastingTime::LongerThanATurn => {}
        }
    }

    fn start_concentration(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) {
        let round_of_next_turn: u32 = self.state.turn_tracker().round_of_next_turn(caster_id);
        if let Some(last_round) = planned_spell
            .spell
            .duration
            .last_round_of_concentration(round_of_next_turn)
        {
            self.record(BattleEvent::ConcentrationStarted {
                combatant_id: caster_id,
                concentration: Concentration {
                    spell_index,
                    last_round,
                },
            });
        }
    }

    fn is_reaction_judged_by_hand(&self, caster_id: CombatantID, spell_index: usize) -> bool {
        match self.state.roster().require_spell(caster_id, spell_index) {
            Ok((_, spell)) => spell.is_reaction_judged_by_hand(),
            Err(_) => false,
        }
    }

    fn require_time_to_cast(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        spell: &Spell,
    ) -> Result<(), RuleViolation> {
        match spell.casting_time {
            CastingTime::Action => {
                self.require_action_for(caster_id, &spell.name)?;
            }
            CastingTime::BonusAction => {
                self.require_unused_bonus_action(caster_id)?;
            }
            CastingTime::LongerThanATurn => {
                return Err(RuleViolation::TakesTooLongToCast {
                    combatant_id: caster_id,
                    spell_index,
                });
            }
            CastingTime::Reaction if spell.is_reaction_judged_by_hand() => {
                if !self.state.roster()[caster_id].can_take_reaction() {
                    return Err(RuleViolation::NoReactionLeft {
                        combatant_id: caster_id,
                    });
                }
            }
            CastingTime::Reaction => {
                return Err(RuleViolation::OnlyCastAsReaction {
                    combatant_id: caster_id,
                    spell_index,
                });
            }
        }
        if spell.is_verbal && !self.state.roster()[caster_id].can_speak_spells() {
            return Err(RuleViolation::CannotSpeakSpell {
                combatant_id: caster_id,
                spell_index,
            });
        }
        if !self.can_cast_after_earlier_spells(caster_id, spell) {
            return Err(RuleViolation::SpellNotAllowedThisTurn {
                combatant_id: caster_id,
                spell_index,
            });
        }
        Ok(())
    }

    pub(super) fn can_cast_after_earlier_spells(
        &self,
        caster_id: CombatantID,
        spell: &Spell,
    ) -> bool {
        let earlier_spells: &[SpellCastThisTurn] =
            match self.state.turn_tracker().find_active_turn(caster_id) {
                Some(active_turn) => active_turn.spells_cast(),
                None => return true,
            };
        let next_spell: SpellCastThisTurn = SpellCastThisTurn {
            spell_level: spell.level,
            casting_time: spell.casting_time,
        };
        for earlier_spell in earlier_spells {
            if !self
                .state
                .ruleset()
                .can_cast_in_same_turn(*earlier_spell, next_spell)
            {
                return false;
            }
        }
        true
    }

    pub(super) fn require_casting_level(
        &self,
        caster_id: CombatantID,
        spell: &Spell,
        casting_level: u32,
    ) -> Result<(), RuleViolation> {
        if !spell.can_be_cast_at(casting_level) {
            return Err(RuleViolation::WrongCastingLevel {
                spell_level: spell.level,
                casting_level,
            });
        }

        if spell.is_cantrip() || self.is_acting_freely(caster_id) {
            return Ok(());
        }
        match self.innate_casting_of(caster_id, spell, casting_level) {
            Some(innate_casting) => {
                self.require_resource(caster_id, innate_casting.resource_cost.as_ref())
            }
            None => self.require_spell_slot(caster_id, casting_level),
        }
    }

    pub(super) fn require_spell_slot(
        &self,
        combatant_id: CombatantID,
        slot_level: u32,
    ) -> Result<(), RuleViolation> {
        if self.state.roster()[combatant_id]
            .spell_slots()
            .count_at(slot_level)
            == 0
        {
            return Err(RuleViolation::NoSpellSlotLeft {
                combatant_id,
                slot_level,
            });
        }
        Ok(())
    }

    pub(super) fn expend_spell_slot(&mut self, combatant_id: CombatantID, slot_level: u32) {
        let spell_slot_count: u32 = self.state.roster()[combatant_id]
            .spell_slots()
            .count_at(slot_level);
        self.record(BattleEvent::SpellSlotExpended {
            combatant_id,
            slot_level,
            remaining_count: spell_slot_count.saturating_sub(1),
        });
    }

    fn resolve_automatic_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) {
        let offers: Vec<ReactionOffer> = self.reaction_spell_offers(
            &planned_spell.target_ids,
            &ReactionTrigger::TargetedBySpell {
                spell_id: planned_spell.spell.id.clone(),
            },
        );
        if offers.is_empty() {
            self.apply_spell_automatically(caster_id, spell_index, planned_spell);
            return;
        }

        self.record(BattleEvent::ActionInterrupted {
            pending_action: Box::new(PendingAction::Spell(Box::new(PendingSpell {
                caster_id,
                spell_index,
                planned_spell: planned_spell.clone(),
            }))),
            offers,
        });
    }

    pub(super) fn apply_spell_automatically(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) {
        let effects: Vec<Effect> = if self.state.ruleset().is_simultaneous_damage_rolled_once() {
            Effect::with_damage_rolled(&planned_spell.effects, &mut self.dice_roller)
        } else {
            planned_spell.effects.clone()
        };

        let mut effects_by_target_id: BTreeMap<CombatantID, Vec<Effect>> = BTreeMap::new();
        for target_id in &planned_spell.target_ids {
            effects_by_target_id
                .entry(*target_id)
                .or_default()
                .extend_from_slice(&effects);
        }
        let first_new_event_index: usize = self.event_log.len();
        for (target_id, target_effects) in &effects_by_target_id {
            let target: &Combatant = &self.state.roster()[*target_id];
            if target
                .active_effects()
                .is_immune_to_spell(&planned_spell.spell.id)
            {
                self.record(BattleEvent::SpellBlocked {
                    caster_id,
                    spell_index,
                    target_id: *target_id,
                });
            } else if target.life_state() != LifeState::Dead {
                self.apply_effects(
                    target_effects,
                    EffectContext::without_attack_roll(
                        caster_id,
                        ActionOption::Spell { spell_index },
                        *target_id,
                    ),
                );
            }
        }
        self.test_concentration_after_damage_since(first_new_event_index);
    }

    fn spread_hit_point_pool(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        dice: DiceExpression,
        planned_spell: &PlannedSpell,
    ) {
        let caster_level: u32 = match self.state.roster()[caster_id].spellcasting() {
            Some(spellcasting) => spellcasting.caster_level,
            None => return,
        };
        let dice_roll: DiceRoll = self.dice_roller.roll(planned_spell.spell.pool_when_cast(
            dice,
            planned_spell.casting_level,
            caster_level,
        ));
        let mut remaining_hit_points: u32 = dice_roll.total_at_least_zero();
        let mut affected_ids: Vec<CombatantID> = Vec::new();
        for target_id in self.weakest_first(caster_id, spell_index, planned_spell) {
            let hit_points: u32 = self.state.roster()[target_id].hit_points().current();
            if hit_points > remaining_hit_points {
                break;
            }
            remaining_hit_points -= hit_points;
            affected_ids.push(target_id);
        }
        self.record(BattleEvent::HitPointPoolRolled {
            caster_id,
            spell_index,
            dice_roll,
            affected_ids: affected_ids.clone(),
        });
        self.apply_spell_automatically(
            caster_id,
            spell_index,
            &PlannedSpell {
                target_ids: affected_ids,
                ..planned_spell.clone()
            },
        );
    }

    fn weakest_first(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) -> Vec<CombatantID> {
        let caster: &Combatant = &self.state.roster()[caster_id];
        let mut candidate_ids: Vec<CombatantID> = Vec::new();
        for target_id in &planned_spell.target_ids {
            let target: &Combatant = &self.state.roster()[*target_id];
            let context: EffectContext = EffectContext::without_attack_roll(
                caster_id,
                ActionOption::Spell { spell_index },
                *target_id,
            );
            let is_susceptible: bool =
                !Effect::applicable_among(&planned_spell.effects, target, caster, context)
                    .is_empty();
            if is_susceptible && !target.conditions().has_kind(ConditionKind::Unconscious) {
                candidate_ids.push(*target_id);
            }
        }
        candidate_ids.sort_by_key(|candidate_id: &CombatantID| {
            self.state.roster()[*candidate_id].hit_points().current()
        });
        candidate_ids
    }

    fn make_spell_attacks(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        kind: SpellAttackKind,
        planned_spell: &PlannedSpell,
    ) {
        let prepared_attack: PreparedAttack = PreparedAttack {
            action_option: ActionOption::Spell { spell_index },
            range: kind.attack_range(planned_spell.spell.range.in_feet()),
            attack_bonus: planned_spell.attack_bonus,
            hit_effects: planned_spell.effects.clone(),
            miss_effects: Vec::new(),
        };
        self.make_attacks_in_a_row(caster_id, &prepared_attack, &planned_spell.target_ids);
    }

    fn apply_spell_after_saving_throws(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        saving_throw: SavingThrow,
        is_damage_halved_on_success: bool,
        planned_spell: &PlannedSpell,
    ) {
        let effect: Effect = Effect::RequireSavingThrow {
            saving_throw,
            failure_effects: Effect::with_damage_rolled(
                &planned_spell.effects,
                &mut self.dice_roller,
            ),
            is_damage_halved_on_success,
        };
        let first_new_event_index: usize = self.event_log.len();
        for target_id in &planned_spell.target_ids {
            self.apply_effects(
                slice::from_ref(&effect),
                EffectContext::without_attack_roll(
                    caster_id,
                    ActionOption::Spell { spell_index },
                    *target_id,
                ),
            );
        }
        self.test_concentration_after_damage_since(first_new_event_index);
    }
}
