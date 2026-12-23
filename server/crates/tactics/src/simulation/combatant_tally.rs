use rules::combatants::{Combatant, LifeState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombatantTally {
    pub standing_count: u32,
    pub death_count: u32,
    pub remaining_hit_points_total: u32,
}

impl CombatantTally {
    pub fn of(combatant: &Combatant) -> CombatantTally {
        CombatantTally {
            standing_count: u32::from(!combatant.is_down()),
            death_count: u32::from(combatant.life_state() == LifeState::Dead),
            remaining_hit_points_total: combatant.hit_points().current(),
        }
    }

    pub fn add(&mut self, other: CombatantTally) {
        self.standing_count += other.standing_count;
        self.death_count += other.death_count;
        self.remaining_hit_points_total += other.remaining_hit_points_total;
    }
}
