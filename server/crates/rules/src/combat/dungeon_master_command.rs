use serde::{Deserialize, Serialize};

use crate::areas::AreaID;
use crate::attacks::{AttackBonus, DamageType};
use crate::battlefields::Position;
use crate::combat::{Intent, TurnSlot};
use crate::combatants::{CheckKind, CombatantAdjustment, CombatantID, LifeState};
use crate::conditions::Condition;
use crate::dice::DiceExpression;
use crate::effects::{Effect, EffectSource};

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
    ActFreely {
        intent: Intent,
    },
    AdjustCombatant {
        combatant_id: CombatantID,
        adjustment: CombatantAdjustment,
    },
    SetLifeState {
        combatant_id: CombatantID,
        life_state: LifeState,
    },
    RestoreCombatant {
        combatant_id: CombatantID,
    },
    SendAway {
        combatant_id: CombatantID,
    },
    BringBack {
        combatant_id: CombatantID,
        position: Position,
    },
    StartTurnOf {
        combatant_id: CombatantID,
    },
    ResumeBattle,
    SetAutomaticEnding {
        is_enabled: bool,
    },
    ImproviseEffect {
        name: String,
        source_id: Option<CombatantID>,
        target_ids: Vec<CombatantID>,
        effects: Vec<Effect>,
    },
    RollChecks {
        combatant_ids: Vec<CombatantID>,
        check: CheckKind,
        difficulty_class: Option<u32>,
    },
    RollDice {
        label: String,
        dice: DiceExpression,
    },
}
