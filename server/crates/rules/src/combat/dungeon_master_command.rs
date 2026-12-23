use serde::{Deserialize, Serialize};

use crate::areas::AreaID;
use crate::attacks::{AttackBonus, DamageType};
use crate::battlefields::Position;
use crate::combat::TurnSlot;
use crate::combatants::CombatantID;
use crate::conditions::Condition;
use crate::effects::EffectSource;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum DungeonMasterCommand {
    SetTurnOrder {
        turn_order: Vec<TurnSlot>,
    },
    PlaceCombatant {
        combatant_id: CombatantID,
        position: Position,
    },
    RemoveCombatant {
        combatant_id: CombatantID,
    },
    EndBattle,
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
    ApplyCondition {
        combatant_id: CombatantID,
        condition: Condition,
    },
    RemoveCondition {
        combatant_id: CombatantID,
        condition: Condition,
    },
    EndEffect {
        combatant_id: CombatantID,
        source: EffectSource,
    },
    EndArea {
        area_id: AreaID,
    },
    SetExhaustionLevel {
        combatant_id: CombatantID,
        exhaustion_level: u32,
    },
    RevealCombatant {
        combatant_id: CombatantID,
    },
    SetFieldOfViewHiding {
        is_enabled: bool,
    },
    TriggerReadiedAction {
        combatant_id: CombatantID,
    },
}
