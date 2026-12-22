use crate::combatants::Ability;

//TODO: Remaining skills
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Skill {
    Perception,
    Stealth,
}

impl Skill {
    pub fn ability(&self) -> Ability {
        match self {
            Skill::Perception => Ability::Wisdom,
            Skill::Stealth => Ability::Dexterity,
        }
    }
}
