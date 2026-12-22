use crate::attacks::DamagePart;
use crate::combat::{Battle, BattleEvent};
use crate::combatants::{Combatant, CombatantID, DeathSavingThrowOutcome, HitPoints, LifeState};
use crate::conditions::{Condition, ConditionDuration};
use crate::dice::{AdvantageState, D20Roll, DiceRoll};
use crate::rulesets::Ruleset;
use crate::spells::SpellRollModifier;

impl Battle {
    const HIT_POINTS_REGAINED_ON_NATURAL_TWENTY: u32 = 1;

    pub(super) fn deal_damage(
        &mut self,
        target_id: CombatantID,
        damage_parts: Vec<DamagePart>,
        is_critical_hit: bool,
    ) {
        let amount: u32 = DamagePart::total_amount(&damage_parts);
        let has_withstood_the_damage: bool =
            self.withstands_with_undead_fortitude(target_id, &damage_parts, is_critical_hit);
        let target: &Combatant = &self.state.roster()[target_id];
        let (life_state_after, hit_points_after): (LifeState, HitPoints) =
            if has_withstood_the_damage {
                (
                    LifeState::Alive,
                    target
                        .hit_points()
                        .with_current(Battle::HIT_POINTS_AFTER_UNDEAD_FORTITUDE),
                )
            } else {
                (
                    target.life_state_after_damage(amount, is_critical_hit),
                    target.hit_points().after_damage(amount),
                )
            };

        self.record(BattleEvent::DamageDealt {
            target_id,
            damage_parts,
            amount,
            remaining_hit_points: hit_points_after.current(),
        });
        self.change_life_state(target_id, life_state_after);
    }

    pub(super) fn restore_hit_points(
        &mut self,
        combatant_id: CombatantID,
        amount: u32,
        healing_roll: Option<DiceRoll>,
    ) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let life_state_after: LifeState = combatant.life_state_after_healing(amount);
        let hit_points_after: HitPoints = combatant.hit_points().after_healing(amount);

        self.record(BattleEvent::HitPointsRestored {
            combatant_id,
            amount,
            healing_roll,
            remaining_hit_points: hit_points_after.current(),
        });

        self.change_life_state(combatant_id, life_state_after);
    }

    pub(super) fn change_life_state(&mut self, combatant_id: CombatantID, life_state: LifeState) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        if combatant.life_state() == life_state {
            return;
        }
        let is_waking_up: bool = life_state == LifeState::Alive
            && combatant
                .conditions()
                .has_apart_from_spells(Condition::Unconscious);
        let is_passing_out: bool = !combatant.is_down() && life_state != LifeState::Dead;

        self.record(BattleEvent::LifeStateChanged {
            combatant_id,
            life_state,
        });
        if is_waking_up {
            self.end_condition(combatant_id, Condition::Unconscious);
        } else if is_passing_out {
            self.apply_condition(
                combatant_id,
                Condition::Unconscious,
                &ConditionDuration::UntilRemoved,
            );
        }
    }

    pub(super) fn resolve_death_saving_throw(&mut self, combatant_id: CombatantID) {
        let ruleset: &dyn Ruleset = self.state.ruleset();
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let d20_penalty: u32 = combatant.d20_penalty(ruleset);
        let advantage_state: AdvantageState = combatant.death_saving_throw_advantage_state(ruleset);

        let death_saving_throw_roll: D20Roll = self.dice_roller.roll_d20(advantage_state);
        let spell_modifiers: Vec<SpellRollModifier> = self.roll_spell_modifiers_for(combatant_id);
        let death_saving_throw_total: i64 = i64::from(death_saving_throw_roll.kept_die_result())
            - i64::from(d20_penalty)
            + SpellRollModifier::total_of(&spell_modifiers);
        let outcome: DeathSavingThrowOutcome =
            DeathSavingThrowOutcome::from_roll(death_saving_throw_roll, death_saving_throw_total);
        self.record(BattleEvent::DeathSavingThrowRolled {
            combatant_id,
            death_saving_throw_roll,
            spell_modifiers,
            death_saving_throw_total,
            outcome,
        });

        if outcome == DeathSavingThrowOutcome::RegainOneHitPoint {
            self.restore_hit_points(
                combatant_id,
                Battle::HIT_POINTS_REGAINED_ON_NATURAL_TWENTY,
                None,
            );
            return;
        }

        let life_state_after: LifeState = self.state.roster()[combatant_id]
            .life_state()
            .after_death_saving_throw(outcome);
        self.change_life_state(combatant_id, life_state_after);
    }
}
