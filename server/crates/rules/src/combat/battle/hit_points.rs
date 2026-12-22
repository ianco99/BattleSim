use crate::attacks::DamageType;
use crate::combat::{Battle, BattleEvent};
use crate::combatants::{Combatant, CombatantID, DeathSavingThrowOutcome, HitPoints, LifeState};
use crate::dice::{AdvantageState, D20Roll, DiceRoll};

impl Battle {
    const HIT_POINTS_REGAINED_ON_NATURAL_TWENTY: u32 = 1;

    pub(super) fn deal_damage(
        &mut self,
        target_id: CombatantID,
        damage_roll: Option<DiceRoll>,
        amount: u32,
        damage_type: DamageType,
        is_critical_hit: bool,
    ) {
        let target: &Combatant = &self.state.roster()[target_id];
        let life_state_before: LifeState = target.life_state();
        let life_state_after: LifeState = target.life_state_after_damage(amount, is_critical_hit);
        let hit_points_after: HitPoints = target.hit_points().after_damage(amount);

        self.record(BattleEvent::DamageDealt {
            target_id,
            damage_roll,
            damage_type,
            amount,
            remaining_hit_points: hit_points_after.current(),
        });

        if life_state_after != life_state_before {
            self.record(BattleEvent::LifeStateChanged {
                combatant_id: target_id,
                life_state: life_state_after,
            });
        }
    }

    pub(super) fn restore_hit_points(&mut self, combatant_id: CombatantID, amount: u32) {
        let combatant: &Combatant = &self.state.roster()[combatant_id];
        let life_state_before: LifeState = combatant.life_state();
        let life_state_after: LifeState = combatant.life_state_after_healing(amount);
        let hit_points_after: HitPoints = combatant.hit_points().after_healing(amount);

        self.record(BattleEvent::HitPointsRestored {
            combatant_id,
            amount,
            remaining_hit_points: hit_points_after.current(),
        });

        if life_state_after != life_state_before {
            self.record(BattleEvent::LifeStateChanged {
                combatant_id,
                life_state: life_state_after,
            });
        }
    }

    pub(super) fn resolve_death_saving_throw(&mut self, combatant_id: CombatantID) {
        let death_saving_throw_roll: D20Roll = self.dice_roller.roll_d20(AdvantageState::Normal);
        let outcome: DeathSavingThrowOutcome =
            DeathSavingThrowOutcome::from_roll(death_saving_throw_roll);
        self.record(BattleEvent::DeathSavingThrowRolled {
            combatant_id,
            death_saving_throw_roll,
            outcome,
        });

        if outcome == DeathSavingThrowOutcome::RegainOneHitPoint {
            self.restore_hit_points(combatant_id, Battle::HIT_POINTS_REGAINED_ON_NATURAL_TWENTY);
            return;
        }

        let life_state_after: LifeState = self.state.roster()[combatant_id]
            .life_state()
            .after_death_saving_throw(outcome);
        self.record(BattleEvent::LifeStateChanged {
            combatant_id,
            life_state: life_state_after,
        });
    }
}
