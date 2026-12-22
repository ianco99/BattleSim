use std::collections::BTreeMap;
use std::slice;

use crate::actions::{ActionCost, ActionOption};
use crate::battlefields::{AreaOfEffect, AreaShape, MapPoint, Position};
use crate::combat::{Battle, BattleEvent, PlannedSpell, PreparedAttack, RuleViolation, TurnState};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow};
use crate::effects::{Effect, EffectContext};
use crate::spells::{
    Spell, SpellAim, SpellAttackKind, SpellCastThisTurn, SpellResolution, SpellTargeting,
    Spellcasting,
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
        let (spellcasting, spell): (&Spellcasting, &Spell) =
            self.state.roster().require_spell(caster_id, spell_index)?;
        self.require_time_to_cast(caster_id, spell_index, spell)?;
        self.require_casting_level(caster_id, spell, casting_level)?;

        let caster: &Combatant = &self.state.roster()[caster_id];
        Ok(PlannedSpell {
            spell: spell.clone(),
            casting_level,
            target_ids: self.find_spell_targets(caster_id, spell_index, casting_level, aim)?,
            effects: spell.effects_when_cast(
                casting_level,
                spellcasting.caster_level,
                spellcasting.modifier(&caster.stat_block().ability_scores),
            ),
            attack_bonus: caster.spell_attack_bonus(spellcasting)
                - i64::from(caster.d20_penalty(self.state.ruleset())),
            difficulty_class: caster.spell_difficulty_class(spellcasting),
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

        self.record_action_cost(caster_id, planned_spell.spell.casting_time);
        self.expend_spell_slot(caster_id, &planned_spell);
        self.record(BattleEvent::SpellCast {
            caster_id,
            spell_index,
            spell_cast: SpellCastThisTurn {
                spell_level: planned_spell.spell.level,
                casting_time: planned_spell.spell.casting_time,
            },
            casting_level,
            aim,
            target_ids: planned_spell.target_ids.clone(),
        });

        match planned_spell.spell.resolution {
            SpellResolution::Automatic => self.apply_spell_automatically(caster_id, &planned_spell),
            SpellResolution::AttackRoll { kind } => {
                self.make_spell_attacks(caster_id, spell_index, kind, &planned_spell);
            }
            SpellResolution::SavingThrow {
                ability,
                is_damage_halved_on_success,
            } => {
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
        self.settle_consequences();
        Ok(())
    }

    fn require_time_to_cast(
        &self,
        caster_id: CombatantID,
        spell_index: usize,
        spell: &Spell,
    ) -> Result<(), RuleViolation> {
        let active_turn: &TurnState = match spell.casting_time {
            ActionCost::Action => self.require_action(caster_id)?,
            ActionCost::BonusAction => self.require_unused_bonus_action(caster_id)?,
        };

        let next_spell: SpellCastThisTurn = SpellCastThisTurn {
            spell_level: spell.level,
            casting_time: spell.casting_time,
        };
        for earlier_spell in active_turn.spells_cast() {
            if !self
                .state
                .ruleset()
                .can_cast_in_same_turn(*earlier_spell, next_spell)
            {
                return Err(RuleViolation::SpellNotAllowedThisTurn {
                    combatant_id: caster_id,
                    spell_index,
                });
            }
        }
        Ok(())
    }

    fn require_casting_level(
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
            (
                SpellTargeting::Creatures {
                    count,
                    is_sight_required,
                },
                SpellAim::Creatures { target_ids },
            ) => {
                let expected_count: u32 =
                    spell.target_count_when_cast(count, casting_level, spellcasting.caster_level);
                Battle::require_target_count(target_ids, expected_count)?;
                for target_id in target_ids {
                    self.require_spell_target(caster_id, *target_id, spell, is_sight_required)?;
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
        expected_count: u32,
    ) -> Result<(), RuleViolation> {
        let given_count: u32 = u32::try_from(target_ids.len()).unwrap_or(u32::MAX);
        if given_count != expected_count {
            return Err(RuleViolation::WrongTargetCount {
                expected_count,
                given_count,
            });
        }
        Ok(())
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

    fn apply_spell_automatically(&mut self, caster_id: CombatantID, planned_spell: &PlannedSpell) {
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
        for (target_id, target_effects) in &effects_by_target_id {
            self.apply_effects(
                target_effects,
                EffectContext::without_attack_roll(caster_id, *target_id),
            );
        }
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
        for target_id in &planned_spell.target_ids {
            if self.state.roster()[*target_id].life_state() != LifeState::Dead {
                self.roll_attack(caster_id, *target_id, &prepared_attack);
            }
        }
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
        for target_id in &planned_spell.target_ids {
            self.apply_effects(
                slice::from_ref(&effect),
                EffectContext::without_attack_roll(caster_id, *target_id),
            );
        }
    }
}
