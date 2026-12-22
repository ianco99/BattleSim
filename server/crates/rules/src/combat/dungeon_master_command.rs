use crate::attacks::{AttackBonus, DamageType};
use crate::battlefields::Position;
use crate::combat::TurnSlot;
use crate::combatants::CombatantID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DungeonMasterCommand {
    SetTurnOrder {
        turn_order: Vec<TurnSlot>,
    },
    PlaceCombatant {
        combatant_id: CombatantID,
        position: Position,
    },
    DealDamage {
        combatant_id: CombatantID,
        amount: u32,
        damage_type: DamageType,
    },
    RestoreHitPoints {
        combatant_id: CombatantID,
        amount: u32,
    },
    SetAttackBonus {
        combatant_id: CombatantID,
        attack_index: usize,
        attack_bonus: AttackBonus,
    },
}
