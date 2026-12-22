use crate::battlefields::Position;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpellAim {
    Caster,
    Creatures { target_ids: Vec<CombatantID> },
    Point { center: Position },
    Direction { toward: Position },
}
