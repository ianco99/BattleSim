use crate::ruleset::Ruleset;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exhaustion {
    level: u32,
}

impl Exhaustion {
    pub const DEADLY_LEVEL: u32 = 6;
    const SRD_51_ABILITY_CHECKS_LEVEL: u32 = 1;
    const SRD_51_HALF_SPEED_LEVEL: u32 = 2;
    const SRD_51_ATTACKS_AND_SAVING_THROWS_LEVEL: u32 = 3;
    const SRD_51_HALF_HIT_POINTS_LEVEL: u32 = 4;
    const SRD_51_NO_SPEED_LEVEL: u32 = 5;
    const SRD_52_D20_PENALTY_PER_LEVEL: u32 = 2;
    const SRD_52_SPEED_PENALTY_PER_LEVEL_IN_FEET: u32 = 5;

    pub fn new(level: u32) -> Exhaustion {
        Exhaustion { level }
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn is_deadly(&self) -> bool {
        self.level >= Exhaustion::DEADLY_LEVEL
    }

    pub fn d20_penalty(&self, ruleset: Ruleset) -> u32 {
        match ruleset {
            Ruleset::Srd51 => 0,
            Ruleset::Srd52 => self.level * Exhaustion::SRD_52_D20_PENALTY_PER_LEVEL,
        }
    }

    pub fn hinders_ability_checks(&self, ruleset: Ruleset) -> bool {
        ruleset == Ruleset::Srd51 && self.level >= Exhaustion::SRD_51_ABILITY_CHECKS_LEVEL
    }

    pub fn hinders_attacks_and_saving_throws(&self, ruleset: Ruleset) -> bool {
        ruleset == Ruleset::Srd51
            && self.level >= Exhaustion::SRD_51_ATTACKS_AND_SAVING_THROWS_LEVEL
    }

    pub fn reduced_speed_in_feet(&self, speed_in_feet: u32, ruleset: Ruleset) -> u32 {
        match ruleset {
            Ruleset::Srd51 => {
                if self.level >= Exhaustion::SRD_51_NO_SPEED_LEVEL {
                    return 0;
                }
                if self.level >= Exhaustion::SRD_51_HALF_SPEED_LEVEL {
                    return speed_in_feet / 2;
                }
                speed_in_feet
            }
            Ruleset::Srd52 => speed_in_feet
                .saturating_sub(self.level * Exhaustion::SRD_52_SPEED_PENALTY_PER_LEVEL_IN_FEET),
        }
    }

    pub fn reduced_maximum_hit_points(&self, maximum_hit_points: u32, ruleset: Ruleset) -> u32 {
        if ruleset == Ruleset::Srd51 && self.level >= Exhaustion::SRD_51_HALF_HIT_POINTS_LEVEL {
            return maximum_hit_points / 2;
        }
        maximum_hit_points
    }
}
