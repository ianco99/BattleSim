use std::collections::BTreeMap;
use std::slice;

use crate::actions::ActionOption;
use crate::battlefields::{AreaOfEffect, AreaShape, MapPoint, Position};
use crate::combat::{
    Battle, BattleEvent, PendingAction, PendingSpell, PlannedSpell, PreparedAttack,
    ReactionSpellOffer, RuleViolation,
};
use crate::combatants::{Combatant, CombatantID, CreatureType, LifeState, SavingThrow};
use crate::effects::{Effect, EffectContext};
use crate::spells::{
    CastingTime, Concentration, ReactionTrigger, Spell, SpellAim, SpellAttackKind,
    SpellCastThisTurn, SpellEndTrigger, SpellResolution, SpellTargeting, Spellcasting,
};

impl Battle {
    pub fn plan_spell(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: &SpellAim,
    ) -> Result<PlannedSpell, RuleViolation> {
        self.require_turn_to_act(caster_id)?;
        let (_, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        self.require_time_to_cast(caster_id, spell_index, spell)?;
        self.require_casting_level(caster_id, spell, casting_level)?;
        self.prepare_spell(caster_id, spell_index, casting_level, aim)
    }

    pub(super) fn prepare_spell(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: &SpellAim,
    ) -> Result<PlannedSpell, RuleViolation> {
        let (spellcasting, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        let caster: &Combatant = &self.state.roster()[caster_id];
        let difficulty_class: u32 = caster.spell_difficulty_class(spellcasting);
        let mut effects: Vec<Effect> = spell.effects_when_cast(
            casting_level,
            spellcasting.caster_level,
            spellcasting.modifier(&caster.stat_block().ability_scores),
        );
        if let Some(lasting_spell) = spell.lasting_part(spell_index, difficulty_class) {
            effects.push(Effect::StartSpell { lasting_spell });
        }

        Ok(PlannedSpell {
            spell: spell.clone(),
            casting_level,
            target_ids: self.find_spell_targets(caster_id, spell_index, casting_level, aim)?,
            effects,
            attack_bonus: caster.spell_attack_bonus(spellcasting)
                - i64::from(caster.d20_penalty(self.state.ruleset())),
            difficulty_class,
        })
    }

    pub(super) fn resolve_cast_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: SpellAim,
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
        aim: SpellAim,
        planned_spell: PlannedSpell,
    ) {
        self.record_casting_time(caster_id, planned_spell.spell.casting_time);
        self.expend_spell_slot(caster_id, &planned_spell);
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
            aim,
            target_ids: planned_spell.target_ids.clone(),
        });
        self.start_concentration(caster_id, spell_index, &planned_spell);

        match planned_spell.spell.resolution {
            SpellResolution::Automatic => {
                self.end_spells_when(caster_id, SpellEndTrigger::TargetCastsSpell);
                self.resolve_automatic_spell(caster_id, spell_index, &planned_spell);
            }
            SpellResolution::AttackRoll { kind } => {
                self.make_spell_attacks(caster_id, spell_index, kind, &planned_spell);
                self.end_spells_when(caster_id, SpellEndTrigger::TargetCastsSpell);
            }
            SpellResolution::SavingThrow {
                ability,
                is_damage_halved_on_success,
                ..
            } => {
                self.end_spells_when(caster_id, SpellEndTrigger::TargetCastsSpell);
                let saving_throw: SavingThrow = SavingThrow {
                    ability,
                    difficulty_class: planned_spell.difficulty_class,
                };
                self.apply_spell_after_saving_throws(
                    caster_id,
                    saving_throw,
                    is_damage_halved_on_success,
                    &planned_spell,
                );
            }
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

    fn record_casting_time(&mut self, combatant_id: CombatantID, casting_time: CastingTime) {
        self.record(match casting_time {
            CastingTime::Action => BattleEvent::ActionUsed { combatant_id },
            CastingTime::BonusAction => BattleEvent::BonusActionUsed { combatant_id },
            CastingTime::Reaction => BattleEvent::ReactionUsed { combatant_id },
        });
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

    fn require_time_to_cast(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        spell: &Spell,
    ) -> Result<(), RuleViolation> {
        match spell.casting_time {
            CastingTime::Action => self.require_action(caster_id)?,
            CastingTime::BonusAction => self.require_unused_bonus_action(caster_id)?,
            CastingTime::Reaction => {
                return Err(RuleViolation::OnlyCastAsReaction {
                    combatant_id: caster_id,
                    spell_index,
                });
            }
        };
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

        let spell_slot_count: u32 = self.state.roster()[caster_id]
            .spell_slots()
            .count_at(casting_level);
        if !spell.is_cantrip() && spell_slot_count == 0 {
            return Err(RuleViolation::NoSpellSlotLeft {
                combatant_id: caster_id,
                slot_level: casting_level,
            });
        }
        Ok(())
    }

    fn find_spell_targets(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
        aim: &SpellAim,
    ) -> Result<Vec<CombatantID>, RuleViolation> {
        let (spellcasting, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        match (spell.targeting, aim) {
            (SpellTargeting::Caster, SpellAim::Caster) => Ok(vec![caster_id]),
            (
                SpellTargeting::Creatures {
                    count,
                    can_repeat_targets,
                    is_sight_required,
                    creature_type,
                },
                SpellAim::Creatures { target_ids },
            ) => {
                let maximum_count: u32 =
                    spell.target_count_when_cast(count, casting_level, spellcasting.caster_level);
                Battle::require_target_count(target_ids, maximum_count, can_repeat_targets)?;
                for target_id in target_ids {
                    self.require_spell_target(caster_id, *target_id, spell, is_sight_required)?;
                    self.require_creature_type(*target_id, creature_type)?;
                }
                Ok(target_ids.clone())
            }
            (SpellTargeting::Area { shape }, SpellAim::Point { center })
                if !shape.has_direction() =>
            {
                self.require_point_within(caster_id, *center, spell.range.in_feet())?;
                let center_point: MapPoint = MapPoint::at(*center);
                Ok(self.combatant_ids_in(AreaOfEffect::new(shape, center_point, center_point)))
            }
            (SpellTargeting::Area { shape }, SpellAim::Direction { toward })
                if shape.has_direction() =>
            {
                Ok(self.combatant_ids_in(self.area_from_caster(caster_id, shape, *toward)?))
            }
            _ => Err(RuleViolation::WrongSpellAim {
                combatant_id: caster_id,
                spell_index,
            }),
        }
    }

    fn require_target_count(
        target_ids: &[CombatantID],
        maximum_count: u32,
        can_repeat_targets: bool,
    ) -> Result<(), RuleViolation> {
        let minimum_count: u32 = if can_repeat_targets { maximum_count } else { 1 };
        let given_count: u32 = u32::try_from(target_ids.len()).unwrap_or(u32::MAX);
        if !(minimum_count..=maximum_count).contains(&given_count) {
            return Err(RuleViolation::WrongTargetCount {
                minimum_count,
                maximum_count,
                given_count,
            });
        }
        if can_repeat_targets {
            return Ok(());
        }

        for (target_position, target_id) in target_ids.iter().enumerate() {
            if target_ids[..target_position].contains(target_id) {
                return Err(RuleViolation::RepeatedTarget {
                    target_id: *target_id,
                });
            }
        }
        Ok(())
    }

    fn require_creature_type(
        &self,
        target_id: CombatantID,
        required_creature_type: Option<CreatureType>,
    ) -> Result<(), RuleViolation> {
        let target: &Combatant = self.state.roster().require(target_id)?;
        match required_creature_type {
            Some(creature_type) if target.stat_block().creature_type != creature_type => {
                Err(RuleViolation::WrongCreatureType {
                    target_id,
                    creature_type,
                })
            }
            _ => Ok(()),
        }
    }

    fn require_spell_target(
        &self,
        caster_id: CombatantID,
        target_id: CombatantID,
        spell: &Spell,
        is_sight_required: bool,
    ) -> Result<(), RuleViolation> {
        if spell.is_harmful() {
            self.require_target_open_to_harm(caster_id, target_id)?;
        } else {
            self.require_target_not_dead(target_id)?;
        }
        self.require_target_within(caster_id, target_id, spell.range.in_feet())?;
        if is_sight_required {
            self.require_target_in_sight(caster_id, target_id)?;
        }
        Ok(())
    }

    fn require_point_within(
        &self,
        caster_id: CombatantID,
        point: Position,
        range_in_feet: u32,
    ) -> Result<(), RuleViolation> {
        self.state.battlefield().check_point(point)?;
        let distance_in_feet: u32 = self
            .state
            .battlefield()
            .distance_to_point_in_feet(self.state.roster()[caster_id].position(), point);
        if distance_in_feet > range_in_feet {
            return Err(RuleViolation::PointBeyondRange {
                point,
                distance_in_feet,
                range_in_feet,
            });
        }
        Ok(())
    }

    fn area_from_caster(
        &self,
        caster_id: CombatantID,
        shape: AreaShape,
        toward: Position,
    ) -> Result<AreaOfEffect, RuleViolation> {
        self.state.battlefield().check_position(toward)?;
        let caster_position: Position = self.state.roster()[caster_id].position();
        if toward == caster_position {
            return Err(RuleViolation::AimedAtOwnSpace {
                combatant_id: caster_id,
            });
        }
        Ok(AreaOfEffect::new(
            shape,
            self.state.battlefield().middle_of_space(caster_position),
            self.state.battlefield().middle_of_space(toward),
        ))
    }

    fn combatant_ids_in(&self, area_of_effect: AreaOfEffect) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.state.roster().combatants() {
            let middle_of_space: MapPoint = self
                .state
                .battlefield()
                .middle_of_space(combatant.position());
            if combatant.life_state() != LifeState::Dead && area_of_effect.covers(middle_of_space) {
                combatant_ids.push(combatant.id());
            }
        }
        combatant_ids
    }

    fn expend_spell_slot(&mut self, caster_id: CombatantID, planned_spell: &PlannedSpell) {
        if planned_spell.spell.is_cantrip() {
            return;
        }
        let spell_slot_count: u32 = self.state.roster()[caster_id]
            .spell_slots()
            .count_at(planned_spell.casting_level);
        self.record(BattleEvent::SpellSlotExpended {
            combatant_id: caster_id,
            slot_level: planned_spell.casting_level,
            remaining_count: spell_slot_count.saturating_sub(1),
        });
    }

    fn resolve_automatic_spell(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        planned_spell: &PlannedSpell,
    ) {
        let offers: Vec<ReactionSpellOffer> = self.reaction_spell_offers(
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
            pending_action: Box::new(PendingAction::Spell(PendingSpell {
                caster_id,
                spell_index,
                planned_spell: planned_spell.clone(),
            })),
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
                .active_spells()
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
                    EffectContext::without_attack_roll(caster_id, *target_id),
                );
            }
        }
        self.test_concentration_after_damage_since(first_new_event_index);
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
        };
        self.make_attacks_in_a_row(caster_id, &prepared_attack, &planned_spell.target_ids);
    }

    fn apply_spell_after_saving_throws(
        &mut self,
        caster_id: CombatantID,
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
                EffectContext::without_attack_roll(caster_id, *target_id),
            );
        }
        self.test_concentration_after_damage_since(first_new_event_index);
    }
}
