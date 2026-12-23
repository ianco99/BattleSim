use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::actions::{ActionAim, ActionOption, ReadiedAction, ReadiedResponse, Recharge};
use crate::areas::{ActiveArea, AreaID, AreaPlacement};
use crate::attacks::{AttackBonus, AttackOutcome, DamagePart, Multiattack};
use crate::battlefields::Position;
use crate::combat::{
    Battle, Maneuver, MoveStep, MovementSource, OpportunityAttackOffer, PendingAction,
    ReactionOffer, TurnSlot, TurnState,
};
use crate::combatants::{
    AbilityCheck, CheckKind, CombatantAdjustment, CombatantID, ContestedCheck, CreatureTrait,
    DeathSavingThrowOutcome, LifeState, SavingThrow, SideID, StatBlock,
};
use crate::conditions::{Condition, ConditionEnding};
use crate::dice::{D20Roll, DiceRoll};
use crate::effects::{ActiveEffect, EffectSource, LastingEffect, RollModifier};
use crate::spells::{Concentration, SpellCastThisTurn};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BattleEvent {
    CombatantJoined {
        combatant_id: CombatantID,
        side_id: SideID,
        stat_block: Box<StatBlock>,
        position: Position,
    },
    CombatantPlaced {
        combatant_id: CombatantID,
        position: Position,
    },
    CombatantLeft {
        combatant_id: CombatantID,
    },
    InitiativeRolled {
        combatant_id: CombatantID,
        initiative_roll: D20Roll,
        initiative_bonus: i64,
        initiative_total: i64,
    },
    TurnOrderSet {
        turn_order: Vec<TurnSlot>,
        current_slot_index: usize,
    },
    RoundStarted {
        round: u32,
    },
    TurnSlotStarted {
        slot_index: usize,
        combatant_ids: Vec<CombatantID>,
    },
    TurnStarted {
        combatant_id: CombatantID,
        movement_in_feet: u32,
    },
    ActionUsed {
        combatant_id: CombatantID,
    },
    BonusActionUsed {
        combatant_id: CombatantID,
    },
    ActionLost {
        combatant_id: CombatantID,
    },
    BonusActionLost {
        combatant_id: CombatantID,
    },
    MultiattackProgressed {
        combatant_id: CombatantID,
        remaining_attacks: Multiattack,
    },
    SpecialActionUsed {
        combatant_id: CombatantID,
        special_action_index: usize,
        aim: ActionAim,
        target_ids: Vec<CombatantID>,
    },
    ResourceSpent {
        combatant_id: CombatantID,
        resource: String,
        remaining_count: u32,
    },
    ResourceRegained {
        combatant_id: CombatantID,
        resource: String,
        remaining_count: u32,
    },
    ActionRegained {
        combatant_id: CombatantID,
    },
    CombatantPushed {
        combatant_id: CombatantID,
        destination: Position,
    },
    CombatantDragged {
        combatant_id: CombatantID,
        destination: Position,
    },
    CombatantTeleported {
        combatant_id: CombatantID,
        destination: Position,
    },
    ManeuverAttempted {
        combatant_id: CombatantID,
        target_id: CombatantID,
        maneuver: Maneuver,
    },
    ContestRolled {
        challenger_check: ContestedCheck,
        defender_check: ContestedCheck,
        is_challenger_successful: bool,
    },
    SpellSlotExpended {
        combatant_id: CombatantID,
        slot_level: u32,
        remaining_count: u32,
    },
    SpellCast {
        caster_id: CombatantID,
        spell_index: usize,
        spell_cast: SpellCastThisTurn,
        casting_level: u32,
        aim: ActionAim,
        target_ids: Vec<CombatantID>,
    },
    SpellRepeated {
        source: EffectSource,
        aim: ActionAim,
        target_ids: Vec<CombatantID>,
    },
    SpellBlocked {
        caster_id: CombatantID,
        spell_index: usize,
        target_id: CombatantID,
    },
    HitPointPoolRolled {
        caster_id: CombatantID,
        spell_index: usize,
        dice_roll: DiceRoll,
        affected_ids: Vec<CombatantID>,
    },
    ActiveEffectStarted {
        target_id: CombatantID,
        active_effect: ActiveEffect,
    },
    ActiveEffectEnded {
        target_id: CombatantID,
        source: EffectSource,
    },
    AreaAppeared {
        active_area: Box<ActiveArea>,
    },
    AreaEnded {
        area_id: AreaID,
        source: EffectSource,
    },
    AreaMoved {
        area_id: AreaID,
        source: EffectSource,
        placement: AreaPlacement,
    },
    AreaCarried {
        area_id: AreaID,
        source: EffectSource,
        placement: AreaPlacement,
    },
    AreaEntered {
        area_id: AreaID,
        source: EffectSource,
        combatant_id: CombatantID,
    },
    AreaLeft {
        area_id: AreaID,
        source: EffectSource,
        combatant_id: CombatantID,
    },
    AreaTookEffect {
        area_id: AreaID,
        source: EffectSource,
        combatant_id: CombatantID,
    },
    ConcentrationStarted {
        combatant_id: CombatantID,
        concentration: Concentration,
    },
    ConcentrationEnded {
        combatant_id: CombatantID,
        spell_index: usize,
    },
    ActionInterrupted {
        pending_action: Box<PendingAction>,
        offers: Vec<ReactionOffer>,
    },
    AttackResumed {
        attacker_id: CombatantID,
        target_id: CombatantID,
        action_option: ActionOption,
        attack_total: i64,
        target_armor_class: u32,
        outcome: AttackOutcome,
    },
    SpellResumed {
        caster_id: CombatantID,
        spell_index: usize,
    },
    ActionOptionExpended {
        combatant_id: CombatantID,
        action_option: ActionOption,
    },
    RechargeRolled {
        combatant_id: CombatantID,
        action_option: ActionOption,
        recharge: Recharge,
        die_result: u32,
        is_regained: bool,
    },
    TraitUsed {
        combatant_id: CombatantID,
        creature_trait: CreatureTrait,
    },
    ReactionUsed {
        combatant_id: CombatantID,
    },
    AttackParried {
        combatant_id: CombatantID,
        armor_class_bonus: u32,
    },
    ReactionDeclined {
        combatant_id: CombatantID,
    },
    ReactionOfferWithdrawn {
        combatant_id: CombatantID,
    },
    ReactionRegained {
        combatant_id: CombatantID,
    },
    CombatantMoved {
        combatant_id: CombatantID,
        path: Vec<Position>,
        destination: Position,
        movement_cost_in_feet: u32,
        remaining_movement_in_feet: u32,
    },
    MoveInterrupted {
        combatant_id: CombatantID,
        movement_source: MovementSource,
        remaining_steps: Vec<MoveStep>,
        offers: Vec<OpportunityAttackOffer>,
    },
    MoveResumed {
        combatant_id: CombatantID,
    },
    MoveStopped {
        combatant_id: CombatantID,
    },
    Disengaged {
        combatant_id: CombatantID,
    },
    Dashed {
        combatant_id: CombatantID,
        extra_movement_in_feet: u32,
        remaining_movement_in_feet: u32,
    },
    DodgeStarted {
        combatant_id: CombatantID,
    },
    DodgeEnded {
        combatant_id: CombatantID,
    },
    HelpGiven {
        combatant_id: CombatantID,
        target_id: CombatantID,
    },
    HelpUsed {
        combatant_id: CombatantID,
    },
    HelpExpired {
        combatant_id: CombatantID,
    },
    HideAttempted {
        combatant_id: CombatantID,
        stealth_roll: D20Roll,
        stealth_bonus: i64,
        stealth_total: i64,
        is_hidden: bool,
    },
    HidingEnded {
        combatant_id: CombatantID,
    },
    FieldOfViewHidingChanged {
        is_enabled: bool,
    },
    ActionReadied {
        combatant_id: CombatantID,
        readied_action: ReadiedAction,
    },
    ReadiedActionTriggered {
        combatant_id: CombatantID,
    },
    ReadiedActionTaken {
        combatant_id: CombatantID,
    },
    ReadiedActionExpired {
        combatant_id: CombatantID,
    },
    ConditionApplied {
        combatant_id: CombatantID,
        condition: Condition,
        ending: ConditionEnding,
    },
    ConditionPrevented {
        combatant_id: CombatantID,
        condition: Condition,
    },
    ConditionRemoved {
        combatant_id: CombatantID,
        condition: Condition,
        is_kept_up_by_an_effect: bool,
    },
    BreakFreeAttempted {
        combatant_id: CombatantID,
        condition: Condition,
        escape_check: AbilityCheck,
        check_roll: D20Roll,
        check_bonus: i64,
        check_total: i64,
        is_successful: bool,
    },
    BindingAttackRolled {
        attacker_id: CombatantID,
        bound_combatant_id: CombatantID,
        binding_name: String,
        attack_index: usize,
        attack_roll: D20Roll,
        attack_bonus: i64,
        roll_modifiers: Vec<RollModifier>,
        attack_total: i64,
        binding_armor_class: u32,
        outcome: AttackOutcome,
    },
    BindingDamaged {
        bound_combatant_id: CombatantID,
        condition: Condition,
        binding_name: String,
        damage_parts: Vec<DamagePart>,
        remaining_hit_points: u32,
    },
    ExhaustionLevelChanged {
        combatant_id: CombatantID,
        exhaustion_level: u32,
    },
    MaximumHitPointsChanged {
        combatant_id: CombatantID,
        maximum_hit_points: u32,
        remaining_hit_points: u32,
    },
    StoodUp {
        combatant_id: CombatantID,
        movement_cost_in_feet: u32,
        remaining_movement_in_feet: u32,
    },
    AttackRolled {
        attacker_id: CombatantID,
        target_id: CombatantID,
        action_option: ActionOption,
        distance_in_feet: u32,
        attack_roll: D20Roll,
        attack_bonus: i64,
        roll_modifiers: Vec<RollModifier>,
        attack_total: i64,
        target_armor_class: u32,
        outcome: AttackOutcome,
    },
    DamageDealt {
        target_id: CombatantID,
        damage_parts: Vec<DamagePart>,
        amount: u32,
        remaining_hit_points: u32,
        remaining_temporary_hit_points: u32,
    },
    TemporaryHitPointsGained {
        combatant_id: CombatantID,
        dice_roll: DiceRoll,
        temporary_hit_points: u32,
    },
    SavingThrowRolled {
        combatant_id: CombatantID,
        saving_throw: SavingThrow,
        saving_throw_roll: D20Roll,
        saving_throw_bonus: i64,
        roll_modifiers: Vec<RollModifier>,
        saving_throw_total: i64,
        is_successful: bool,
    },
    SavingThrowFailedAutomatically {
        combatant_id: CombatantID,
        saving_throw: SavingThrow,
    },
    HitPointsRestored {
        combatant_id: CombatantID,
        amount: u32,
        healing_roll: Option<DiceRoll>,
        remaining_hit_points: u32,
    },
    DeathSavingThrowRolled {
        combatant_id: CombatantID,
        death_saving_throw_roll: D20Roll,
        roll_modifiers: Vec<RollModifier>,
        death_saving_throw_total: i64,
        outcome: DeathSavingThrowOutcome,
    },
    LifeStateChanged {
        combatant_id: CombatantID,
        life_state: LifeState,
    },
    AttackBonusChanged {
        combatant_id: CombatantID,
        attack_index: usize,
        attack_bonus: AttackBonus,
    },
    CombatantAdjusted {
        combatant_id: CombatantID,
        adjustment: CombatantAdjustment,
    },
    CombatantRestored {
        combatant_id: CombatantID,
    },
    CombatantSentAway {
        combatant_id: CombatantID,
    },
    CombatantBroughtBack {
        combatant_id: CombatantID,
        position: Position,
    },
    FreeActionStarted {
        combatant_id: CombatantID,
    },
    FreeActionEnded {
        combatant_id: CombatantID,
    },
    AutomaticEndingChanged {
        is_enabled: bool,
    },
    BattleResumed,
    CheckRolled {
        combatant_id: CombatantID,
        check: CheckKind,
        check_roll: D20Roll,
        check_bonus: i64,
        roll_modifiers: Vec<RollModifier>,
        check_total: i64,
        difficulty_class: Option<u32>,
    },
    DiceRolled {
        label: String,
        dice_roll: DiceRoll,
    },
    EffectImprovised {
        name: String,
        source_id: Option<CombatantID>,
        target_ids: Vec<CombatantID>,
    },
    TurnEnded {
        combatant_id: CombatantID,
    },
    BattleEnded {
        winning_side_id: Option<SideID>,
    },
}

impl BattleEvent {
    const TURN_SLOT_SEPARATOR: &str = " | ";
    const SHARED_TURN_SEPARATOR: &str = " + ";
    const LASTING_EFFECT_SEPARATOR: &str = ", ";
    const REACTION_SEPARATOR: &str = ", ";
    const DAMAGE_PART_SEPARATOR: &str = " and ";
    const SPELL_TARGET_SEPARATOR: &str = ", ";
    const NO_SPELL_TARGETS: &str = "no one";

    pub fn involved_combatant_ids(&self) -> Vec<CombatantID> {
        match self {
            BattleEvent::CombatantJoined { combatant_id, .. }
            | BattleEvent::CombatantPlaced { combatant_id, .. }
            | BattleEvent::CombatantLeft { combatant_id, .. }
            | BattleEvent::InitiativeRolled { combatant_id, .. }
            | BattleEvent::TurnStarted { combatant_id, .. }
            | BattleEvent::ActionUsed { combatant_id, .. }
            | BattleEvent::BonusActionUsed { combatant_id, .. }
            | BattleEvent::ActionLost { combatant_id, .. }
            | BattleEvent::BonusActionLost { combatant_id, .. }
            | BattleEvent::MultiattackProgressed { combatant_id, .. }
            | BattleEvent::ResourceSpent { combatant_id, .. }
            | BattleEvent::ResourceRegained { combatant_id, .. }
            | BattleEvent::ActionRegained { combatant_id, .. }
            | BattleEvent::CombatantPushed { combatant_id, .. }
            | BattleEvent::CombatantDragged { combatant_id, .. }
            | BattleEvent::CombatantTeleported { combatant_id, .. }
            | BattleEvent::SpellSlotExpended { combatant_id, .. }
            | BattleEvent::ConcentrationStarted { combatant_id, .. }
            | BattleEvent::ConcentrationEnded { combatant_id, .. }
            | BattleEvent::ActionOptionExpended { combatant_id, .. }
            | BattleEvent::RechargeRolled { combatant_id, .. }
            | BattleEvent::TraitUsed { combatant_id, .. }
            | BattleEvent::ReactionUsed { combatant_id, .. }
            | BattleEvent::AttackParried { combatant_id, .. }
            | BattleEvent::ReactionDeclined { combatant_id, .. }
            | BattleEvent::ReactionOfferWithdrawn { combatant_id, .. }
            | BattleEvent::ReactionRegained { combatant_id, .. }
            | BattleEvent::CombatantMoved { combatant_id, .. }
            | BattleEvent::MoveResumed { combatant_id, .. }
            | BattleEvent::MoveStopped { combatant_id, .. }
            | BattleEvent::Disengaged { combatant_id, .. }
            | BattleEvent::Dashed { combatant_id, .. }
            | BattleEvent::DodgeStarted { combatant_id, .. }
            | BattleEvent::DodgeEnded { combatant_id, .. }
            | BattleEvent::HelpUsed { combatant_id, .. }
            | BattleEvent::HelpExpired { combatant_id, .. }
            | BattleEvent::HideAttempted { combatant_id, .. }
            | BattleEvent::HidingEnded { combatant_id, .. }
            | BattleEvent::ReadiedActionTriggered { combatant_id, .. }
            | BattleEvent::ReadiedActionTaken { combatant_id, .. }
            | BattleEvent::ReadiedActionExpired { combatant_id, .. }
            | BattleEvent::ExhaustionLevelChanged { combatant_id, .. }
            | BattleEvent::MaximumHitPointsChanged { combatant_id, .. }
            | BattleEvent::StoodUp { combatant_id, .. }
            | BattleEvent::TemporaryHitPointsGained { combatant_id, .. }
            | BattleEvent::SavingThrowFailedAutomatically { combatant_id, .. }
            | BattleEvent::HitPointsRestored { combatant_id, .. }
            | BattleEvent::LifeStateChanged { combatant_id, .. }
            | BattleEvent::AttackBonusChanged { combatant_id, .. }
            | BattleEvent::CombatantAdjusted { combatant_id, .. }
            | BattleEvent::CombatantRestored { combatant_id, .. }
            | BattleEvent::CombatantSentAway { combatant_id, .. }
            | BattleEvent::CombatantBroughtBack { combatant_id, .. }
            | BattleEvent::FreeActionStarted { combatant_id, .. }
            | BattleEvent::FreeActionEnded { combatant_id, .. }
            | BattleEvent::CheckRolled { combatant_id, .. }
            | BattleEvent::TurnEnded { combatant_id, .. } => vec![*combatant_id],
            BattleEvent::EffectImprovised {
                source_id,
                target_ids,
                ..
            } => {
                let mut combatant_ids: Vec<CombatantID> = target_ids.clone();
                combatant_ids.extend(source_id);
                combatant_ids
            }
            BattleEvent::TurnSlotStarted { combatant_ids, .. } => combatant_ids.clone(),
            BattleEvent::SpecialActionUsed {
                combatant_id,
                target_ids,
                ..
            } => BattleEvent::with_targets(*combatant_id, target_ids),
            BattleEvent::SpellCast {
                caster_id,
                target_ids,
                ..
            } => BattleEvent::with_targets(*caster_id, target_ids),
            BattleEvent::SpellRepeated {
                source, target_ids, ..
            } => BattleEvent::with_targets(source.combatant_id, target_ids),
            BattleEvent::SpellBlocked {
                caster_id,
                target_id,
                ..
            } => vec![*caster_id, *target_id],
            BattleEvent::HitPointPoolRolled {
                caster_id,
                affected_ids,
                ..
            } => BattleEvent::with_targets(*caster_id, affected_ids),
            BattleEvent::ManeuverAttempted {
                combatant_id,
                target_id,
                ..
            } => vec![*combatant_id, *target_id],
            BattleEvent::ContestRolled {
                challenger_check,
                defender_check,
                ..
            } => vec![challenger_check.combatant_id, defender_check.combatant_id],
            BattleEvent::ActiveEffectStarted {
                target_id,
                active_effect,
                ..
            } => vec![*target_id, active_effect.source().combatant_id],
            BattleEvent::ActiveEffectEnded {
                target_id, source, ..
            } => vec![*target_id, source.combatant_id],
            BattleEvent::AreaAppeared { active_area } => vec![active_area.source().combatant_id],
            BattleEvent::AreaEnded { source, .. }
            | BattleEvent::AreaMoved { source, .. }
            | BattleEvent::AreaCarried { source, .. } => vec![source.combatant_id],
            BattleEvent::AreaEntered {
                source,
                combatant_id,
                ..
            }
            | BattleEvent::AreaLeft {
                source,
                combatant_id,
                ..
            }
            | BattleEvent::AreaTookEffect {
                source,
                combatant_id,
                ..
            } => vec![*combatant_id, source.combatant_id],
            BattleEvent::ActionInterrupted {
                pending_action,
                offers,
            } => {
                let mut combatant_ids: Vec<CombatantID> = vec![pending_action.actor_id()];
                for offer in offers {
                    combatant_ids.push(offer.reactor_id());
                }
                combatant_ids
            }
            BattleEvent::AttackResumed {
                attacker_id,
                target_id,
                ..
            } => vec![*attacker_id, *target_id],
            BattleEvent::SpellResumed { caster_id, .. } => vec![*caster_id],
            BattleEvent::MoveInterrupted {
                combatant_id,
                offers,
                ..
            } => {
                let mut combatant_ids: Vec<CombatantID> = vec![*combatant_id];
                for offer in offers {
                    combatant_ids.push(offer.reactor_id());
                }
                combatant_ids
            }
            BattleEvent::HelpGiven {
                combatant_id,
                target_id,
                ..
            } => vec![*combatant_id, *target_id],
            BattleEvent::ActionReadied { combatant_id, .. } => vec![*combatant_id],
            BattleEvent::ConditionApplied {
                combatant_id,
                condition,
                ..
            } => BattleEvent::with_cause(*combatant_id, *condition),
            BattleEvent::ConditionPrevented {
                combatant_id,
                condition,
                ..
            } => BattleEvent::with_cause(*combatant_id, *condition),
            BattleEvent::ConditionRemoved {
                combatant_id,
                condition,
                ..
            } => BattleEvent::with_cause(*combatant_id, *condition),
            BattleEvent::BreakFreeAttempted {
                combatant_id,
                condition,
                ..
            } => BattleEvent::with_cause(*combatant_id, *condition),
            BattleEvent::BindingAttackRolled {
                attacker_id,
                bound_combatant_id,
                ..
            } => vec![*attacker_id, *bound_combatant_id],
            BattleEvent::BindingDamaged {
                bound_combatant_id, ..
            } => vec![*bound_combatant_id],
            BattleEvent::AttackRolled {
                attacker_id,
                target_id,
                ..
            } => vec![*attacker_id, *target_id],
            BattleEvent::DamageDealt { target_id, .. } => vec![*target_id],
            BattleEvent::SavingThrowRolled { combatant_id, .. } => vec![*combatant_id],
            BattleEvent::DeathSavingThrowRolled { combatant_id, .. } => vec![*combatant_id],
            BattleEvent::TurnOrderSet { turn_order, .. } => {
                let mut combatant_ids: Vec<CombatantID> = Vec::new();
                for turn_slot in turn_order {
                    combatant_ids.extend_from_slice(turn_slot.combatant_ids());
                }
                combatant_ids
            }
            BattleEvent::RoundStarted { .. }
            | BattleEvent::FieldOfViewHidingChanged { .. }
            | BattleEvent::AutomaticEndingChanged { .. }
            | BattleEvent::BattleResumed
            | BattleEvent::DiceRolled { .. }
            | BattleEvent::BattleEnded { .. } => Vec::new(),
        }
    }

    fn with_cause(combatant_id: CombatantID, condition: Condition) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = vec![combatant_id];
        if let Some(source_id) = condition.caused_by() {
            combatant_ids.push(source_id);
        }
        combatant_ids
    }

    fn with_targets(actor_id: CombatantID, target_ids: &[CombatantID]) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = vec![actor_id];
        combatant_ids.extend_from_slice(target_ids);
        combatant_ids
    }

    pub fn hit_points_owner_id(&self) -> Option<CombatantID> {
        match self {
            BattleEvent::CombatantJoined { combatant_id, .. }
            | BattleEvent::HitPointsRestored { combatant_id, .. }
            | BattleEvent::MaximumHitPointsChanged { combatant_id, .. } => Some(*combatant_id),
            BattleEvent::DamageDealt { target_id, .. } => Some(*target_id),
            BattleEvent::CombatantAdjusted {
                combatant_id,
                adjustment,
            } if adjustment.is_about_hit_points() => Some(*combatant_id),
            _ => None,
        }
    }

    pub fn payer_id(&self) -> Option<CombatantID> {
        match self {
            BattleEvent::ActionUsed { combatant_id }
            | BattleEvent::BonusActionUsed { combatant_id }
            | BattleEvent::ReactionUsed { combatant_id }
            | BattleEvent::MultiattackProgressed { combatant_id, .. }
            | BattleEvent::ResourceSpent { combatant_id, .. }
            | BattleEvent::SpellSlotExpended { combatant_id, .. }
            | BattleEvent::ActionOptionExpended { combatant_id, .. } => Some(*combatant_id),
            _ => None,
        }
    }

    pub fn describe(&self, battle: &Battle) -> String {
        match self {
            BattleEvent::CombatantJoined { stat_block, .. } => format!(
                "{} (AC {}, {} HP, speed {} ft)",
                self.describe_without_hit_points(battle),
                stat_block.armor_class,
                stat_block.maximum_hit_points,
                stat_block.speed_in_feet
            ),
            BattleEvent::DamageDealt {
                remaining_hit_points,
                ..
            } => format!(
                "{}, {remaining_hit_points} HP left",
                self.describe_without_hit_points(battle)
            ),
            BattleEvent::HitPointsRestored {
                remaining_hit_points,
                ..
            } => format!(
                "{}, {remaining_hit_points} HP now",
                self.describe_without_hit_points(battle)
            ),
            BattleEvent::MaximumHitPointsChanged {
                combatant_id,
                maximum_hit_points,
                remaining_hit_points,
            } => format!(
                "{} now has {remaining_hit_points} of at most {maximum_hit_points} HP",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::CombatantAdjusted {
                combatant_id,
                adjustment,
            } if adjustment.is_about_hit_points() => {
                format!("{} {adjustment}", battle.combatant_name(*combatant_id))
            }
            _ => self.describe_without_hit_points(battle),
        }
    }

    pub fn describe_without_hit_points(&self, battle: &Battle) -> String {
        match self {
            BattleEvent::CombatantJoined {
                side_id,
                stat_block,
                position,
                ..
            } => format!("{} joins side {side_id} at {position}", stat_block.name),
            BattleEvent::CombatantLeft { combatant_id } => {
                format!("{} leaves the battle", battle.combatant_name(*combatant_id))
            }
            BattleEvent::CombatantPlaced {
                combatant_id,
                position,
            } => format!(
                "{} is placed at {position}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::InitiativeRolled {
                combatant_id,
                initiative_roll,
                initiative_bonus,
                initiative_total,
            } => format!(
                "{} rolls initiative: {initiative_total} (d20 {initiative_roll} {initiative_bonus:+})",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::TurnOrderSet { turn_order, .. } => {
                let mut description: String = String::from("Turn order: ");
                for (slot_index, turn_slot) in turn_order.iter().enumerate() {
                    if slot_index > 0 {
                        description.push_str(BattleEvent::TURN_SLOT_SEPARATOR);
                    }
                    description.push_str(&BattleEvent::describe_combatant_group(
                        battle,
                        turn_slot.combatant_ids(),
                    ));
                }
                description
            }
            BattleEvent::RoundStarted { round } => format!("Round {round}"),
            BattleEvent::TurnSlotStarted { combatant_ids, .. } => format!(
                "{} act together",
                BattleEvent::describe_combatant_group(battle, combatant_ids)
            ),
            BattleEvent::TurnStarted { combatant_id, .. } => {
                format!("{}'s turn", battle.combatant_name(*combatant_id))
            }
            BattleEvent::ActionUsed { combatant_id } => {
                format!("{} takes an action", battle.combatant_name(*combatant_id))
            }
            BattleEvent::ActionLost { combatant_id } => {
                format!(
                    "{} loses their action",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::BonusActionLost { combatant_id } => format!(
                "{} loses their bonus action",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::BonusActionUsed { combatant_id } => {
                format!(
                    "{} takes a bonus action",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::MultiattackProgressed {
                combatant_id,
                remaining_attacks,
            } => {
                if remaining_attacks.is_empty() {
                    format!(
                        "{} uses the last attack of their Multiattack",
                        battle.combatant_name(*combatant_id)
                    )
                } else {
                    format!(
                        "{} still has {remaining_attacks} left in their Multiattack",
                        battle.combatant_name(*combatant_id)
                    )
                }
            }
            BattleEvent::SpecialActionUsed {
                combatant_id,
                special_action_index,
                aim,
                target_ids,
            } => format!(
                "{} uses {} {}",
                battle.combatant_name(*combatant_id),
                battle.action_option_name(
                    *combatant_id,
                    ActionOption::SpecialAction {
                        special_action_index: *special_action_index
                    }
                ),
                BattleEvent::describe_aim(battle, aim, target_ids)
            ),
            BattleEvent::ResourceSpent {
                combatant_id,
                resource,
                remaining_count,
            } => format!(
                "{} has {remaining_count} left of {resource}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ResourceRegained {
                combatant_id,
                resource,
                remaining_count,
            } => format!(
                "{} regains {resource}: {remaining_count}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ActionRegained { combatant_id } => format!(
                "{} can take another action",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::CombatantPushed {
                combatant_id,
                destination,
            } => format!(
                "{} is pushed to {destination}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::CombatantTeleported {
                combatant_id,
                destination,
            } => format!(
                "{} teleports to {destination}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::CombatantDragged {
                combatant_id,
                destination,
            } => format!(
                "{} is dragged along to {destination}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ManeuverAttempted {
                combatant_id,
                target_id,
                maneuver,
            } => format!(
                "{} tries to {maneuver} {}",
                battle.combatant_name(*combatant_id),
                battle.combatant_name(*target_id)
            ),
            BattleEvent::ContestRolled {
                challenger_check,
                defender_check,
                is_challenger_successful,
            } => {
                let outcome: &str = if *is_challenger_successful {
                    "succeeds"
                } else {
                    "fails"
                };
                format!(
                    "{} rolls {challenger_check} against {}, who rolls {defender_check}, and {outcome}",
                    battle.combatant_name(challenger_check.combatant_id),
                    battle.combatant_name(defender_check.combatant_id)
                )
            }
            BattleEvent::SpellSlotExpended {
                combatant_id,
                slot_level,
                remaining_count,
            } => format!(
                "{} spends a level {slot_level} spell slot, {remaining_count} left",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::SpellCast {
                caster_id,
                spell_index,
                aim,
                target_ids,
                ..
            } => format!(
                "{} casts {} {}",
                battle.combatant_name(*caster_id),
                battle.spell_name(*caster_id, *spell_index),
                BattleEvent::describe_aim(battle, aim, target_ids)
            ),
            BattleEvent::SpellRepeated {
                source,
                aim,
                target_ids,
            } => format!(
                "{} acts again {}",
                BattleEvent::describe_effect_source(battle, *source),
                BattleEvent::describe_aim(battle, aim, target_ids)
            ),
            BattleEvent::HitPointPoolRolled {
                caster_id,
                spell_index,
                dice_roll,
                affected_ids,
            } => format!(
                "{} covers {dice_roll} hit points and affects {}",
                battle.action_option_name(
                    *caster_id,
                    ActionOption::Spell {
                        spell_index: *spell_index
                    }
                ),
                BattleEvent::describe_spell_targets(battle, affected_ids)
            ),
            BattleEvent::SpellBlocked {
                caster_id,
                spell_index,
                target_id,
            } => format!(
                "{} is protected from {}",
                battle.combatant_name(*target_id),
                battle.spell_name(*caster_id, *spell_index)
            ),
            BattleEvent::ActiveEffectStarted {
                target_id,
                active_effect,
            } => format!(
                "{} is under {}: {}",
                battle.combatant_name(*target_id),
                BattleEvent::describe_effect_source(battle, active_effect.source()),
                BattleEvent::describe_lasting_effects(battle, active_effect)
            ),
            BattleEvent::ActiveEffectEnded { target_id, source } => format!(
                "{} ends on {}",
                BattleEvent::describe_effect_source(battle, *source),
                battle.combatant_name(*target_id)
            ),
            BattleEvent::AreaAppeared { active_area } => format!(
                "{} stays there ({})",
                BattleEvent::describe_effect_source(battle, active_area.source()),
                active_area.shape()
            ),
            BattleEvent::AreaEnded { source, .. } => format!(
                "{} disappears",
                BattleEvent::describe_effect_source(battle, *source)
            ),
            BattleEvent::AreaMoved { source, .. } => format!(
                "{} moves",
                BattleEvent::describe_effect_source(battle, *source)
            ),
            BattleEvent::AreaCarried { source, .. } => format!(
                "{} moves along",
                BattleEvent::describe_effect_source(battle, *source)
            ),
            BattleEvent::AreaEntered {
                source,
                combatant_id,
                ..
            } => format!(
                "{} is now in the area of {}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_effect_source(battle, *source)
            ),
            BattleEvent::AreaLeft {
                source,
                combatant_id,
                ..
            } => format!(
                "{} is out of the area of {}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_effect_source(battle, *source)
            ),
            BattleEvent::AreaTookEffect {
                source,
                combatant_id,
                ..
            } => format!(
                "{} acts on {}",
                BattleEvent::describe_effect_source(battle, *source),
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ConcentrationStarted {
                combatant_id,
                concentration,
            } => format!(
                "{} concentrates on {}",
                battle.combatant_name(*combatant_id),
                battle.spell_name(*combatant_id, concentration.spell_index)
            ),
            BattleEvent::ConcentrationEnded {
                combatant_id,
                spell_index,
            } => format!(
                "{} is no longer concentrating on {}",
                battle.combatant_name(*combatant_id),
                battle.spell_name(*combatant_id, *spell_index)
            ),
            BattleEvent::ActionInterrupted { offers, .. } => {
                let mut descriptions: Vec<String> = Vec::new();
                for offer in offers {
                    let reactor_name: &str = battle.combatant_name(offer.reactor_id());
                    if offer.parry_bonus().is_some() {
                        descriptions.push(format!("{reactor_name} can parry"));
                    }
                    for spell_index in offer.spell_indices() {
                        descriptions.push(format!(
                            "{reactor_name} can react with {}",
                            battle.spell_name(offer.reactor_id(), *spell_index)
                        ));
                    }
                }
                descriptions.join(BattleEvent::REACTION_SEPARATOR)
            }
            BattleEvent::AttackResumed {
                attacker_id,
                target_id,
                action_option,
                attack_total,
                target_armor_class,
                outcome,
            } => format!(
                "{}'s {} against {} goes on: {attack_total} vs AC {target_armor_class}, {outcome}",
                battle.combatant_name(*attacker_id),
                battle.action_option_name(*attacker_id, *action_option),
                battle.combatant_name(*target_id)
            ),
            BattleEvent::SpellResumed {
                caster_id,
                spell_index,
            } => format!(
                "{}'s {} goes on",
                battle.combatant_name(*caster_id),
                battle.spell_name(*caster_id, *spell_index)
            ),
            BattleEvent::ActionOptionExpended {
                combatant_id,
                action_option,
            } => format!(
                "{} has to recharge {}",
                battle.combatant_name(*combatant_id),
                battle.action_option_name(*combatant_id, *action_option)
            ),
            BattleEvent::RechargeRolled {
                combatant_id,
                action_option,
                recharge,
                die_result,
                is_regained,
            } => {
                let outcome: &str = if *is_regained {
                    "ready again"
                } else {
                    "not ready yet"
                };
                format!(
                    "{} rolls {die_result} for {} ({recharge}): {outcome}",
                    battle.combatant_name(*combatant_id),
                    battle.action_option_name(*combatant_id, *action_option)
                )
            }
            BattleEvent::TraitUsed {
                combatant_id,
                creature_trait,
            } => format!(
                "{} uses {creature_trait}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::AttackParried {
                combatant_id,
                armor_class_bonus,
            } => format!(
                "{} parries, with +{armor_class_bonus} armor class against the attack",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ReactionUsed { combatant_id } => {
                format!(
                    "{} uses their reaction",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::ReactionDeclined { combatant_id } => {
                format!(
                    "{} lets the chance to react pass",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::ReactionOfferWithdrawn { combatant_id } => {
                format!(
                    "{} can no longer react",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::ReactionRegained { combatant_id } => {
                format!("{} can react again", battle.combatant_name(*combatant_id))
            }
            BattleEvent::CombatantMoved {
                combatant_id,
                destination,
                movement_cost_in_feet,
                remaining_movement_in_feet,
                ..
            } => format!(
                "{} moves to {destination} for {movement_cost_in_feet} ft{}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_movement_left(*remaining_movement_in_feet)
            ),
            BattleEvent::MoveInterrupted {
                combatant_id,
                offers,
                ..
            } => {
                let mut reactor_ids: Vec<CombatantID> = Vec::new();
                for offer in offers {
                    reactor_ids.push(offer.reactor_id());
                }
                format!(
                    "{} is about to leave the reach of {}",
                    battle.combatant_name(*combatant_id),
                    BattleEvent::describe_combatant_group(battle, &reactor_ids)
                )
            }
            BattleEvent::MoveResumed { combatant_id } => {
                format!("{} keeps moving", battle.combatant_name(*combatant_id))
            }
            BattleEvent::MoveStopped { combatant_id } => {
                format!("{} stops moving", battle.combatant_name(*combatant_id))
            }
            BattleEvent::Disengaged { combatant_id } => format!(
                "{} disengages and provokes no opportunity attacks this turn",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::Dashed {
                combatant_id,
                extra_movement_in_feet,
                remaining_movement_in_feet,
            } => format!(
                "{} dashes for {extra_movement_in_feet} ft more{}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_movement_left(*remaining_movement_in_feet)
            ),
            BattleEvent::DodgeStarted { combatant_id } => format!(
                "{} dodges until their next turn",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::DodgeEnded { combatant_id } => {
                format!("{} stops dodging", battle.combatant_name(*combatant_id))
            }
            BattleEvent::HelpGiven {
                combatant_id,
                target_id,
            } => format!(
                "{} distracts {} to help the next ally who attacks",
                battle.combatant_name(*combatant_id),
                battle.combatant_name(*target_id)
            ),
            BattleEvent::HelpUsed { combatant_id } => {
                format!("{}'s help paid off", battle.combatant_name(*combatant_id))
            }
            BattleEvent::HelpExpired { combatant_id } => {
                format!("{}'s help runs out", battle.combatant_name(*combatant_id))
            }
            BattleEvent::HideAttempted {
                combatant_id,
                stealth_roll,
                stealth_bonus,
                stealth_total,
                is_hidden,
            } => {
                let outcome: &str = if *is_hidden {
                    "hidden"
                } else {
                    "still in sight"
                };
                format!(
                    "{} tries to hide: d20 {stealth_roll} {stealth_bonus:+} = {stealth_total}, {outcome}",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::HidingEnded { combatant_id } => {
                format!(
                    "{} is no longer hidden",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::FieldOfViewHidingChanged { is_enabled } => {
                if *is_enabled {
                    String::from("Hiding now depends on what each enemy can see")
                } else {
                    String::from("Hiding is now possible anywhere")
                }
            }
            BattleEvent::ActionReadied {
                combatant_id,
                readied_action,
            } => {
                let response: String = match readied_action.response {
                    ReadiedResponse::Attack { attack_index } => format!(
                        "an attack with {}",
                        battle.attack_name(*combatant_id, attack_index)
                    ),
                    ReadiedResponse::Move => String::from("a move"),
                };
                format!(
                    "{} readies {response} for when {}",
                    battle.combatant_name(*combatant_id),
                    readied_action.trigger
                )
            }
            BattleEvent::ReadiedActionTriggered { combatant_id } => format!(
                "{} sees their readied trigger happen",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ReadiedActionTaken { combatant_id } => format!(
                "{} takes their readied action",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ReadiedActionExpired { combatant_id } => format!(
                "{} gives up their readied action",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::ConditionApplied {
                combatant_id,
                condition,
                ending,
            } => {
                let mut description: String = format!(
                    "{} is now {}",
                    battle.combatant_name(*combatant_id),
                    BattleEvent::describe_condition(battle, *condition)
                );
                if *ending != ConditionEnding::WhenRemoved {
                    description.push_str(&format!(" {ending}"));
                }
                description
            }
            BattleEvent::ConditionPrevented {
                combatant_id,
                condition,
            } => format!(
                "{} cannot be {}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_condition(battle, *condition)
            ),
            BattleEvent::ConditionRemoved {
                combatant_id,
                condition,
                is_kept_up_by_an_effect,
            } => {
                let change: &str = if *is_kept_up_by_an_effect {
                    "would no longer be"
                } else {
                    "is no longer"
                };
                let mut description: String = format!(
                    "{} {change} {}",
                    battle.combatant_name(*combatant_id),
                    BattleEvent::describe_condition(battle, *condition)
                );
                if *is_kept_up_by_an_effect {
                    description.push_str(", but a spell keeps it up");
                }
                description
            }
            BattleEvent::BreakFreeAttempted {
                combatant_id,
                condition,
                escape_check,
                check_roll,
                check_bonus,
                check_total,
                is_successful,
            } => {
                let outcome: &str = if *is_successful {
                    "free"
                } else {
                    "still stuck"
                };
                format!(
                    "{} is {} and makes a {escape_check} to break free: d20 {check_roll} {check_bonus:+} = {check_total}, {outcome}",
                    battle.combatant_name(*combatant_id),
                    BattleEvent::describe_condition(battle, *condition)
                )
            }
            BattleEvent::BindingAttackRolled {
                attacker_id,
                bound_combatant_id,
                binding_name,
                attack_index,
                attack_roll,
                attack_bonus,
                roll_modifiers,
                attack_total,
                binding_armor_class,
                outcome,
            } => format!(
                "{} attacks the {binding_name} on {} with {}: d20 {attack_roll} {attack_bonus:+}{} = {attack_total} vs AC {binding_armor_class}, {outcome}",
                battle.combatant_name(*attacker_id),
                battle.combatant_name(*bound_combatant_id),
                battle.attack_name(*attacker_id, *attack_index),
                BattleEvent::describe_roll_modifiers(battle, roll_modifiers)
            ),
            BattleEvent::BindingDamaged {
                bound_combatant_id,
                binding_name,
                damage_parts,
                remaining_hit_points,
                ..
            } => format!(
                "The {binding_name} on {} takes {}, {remaining_hit_points} HP left",
                battle.combatant_name(*bound_combatant_id),
                BattleEvent::describe_damage(damage_parts)
            ),
            BattleEvent::ExhaustionLevelChanged {
                combatant_id,
                exhaustion_level,
            } => format!(
                "{} is at exhaustion level {exhaustion_level}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::MaximumHitPointsChanged { combatant_id, .. } => format!(
                "The maximum hit points of {} change",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::StoodUp {
                combatant_id,
                movement_cost_in_feet,
                remaining_movement_in_feet,
            } => format!(
                "{} stands up for {movement_cost_in_feet} ft{}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_movement_left(*remaining_movement_in_feet)
            ),
            BattleEvent::AttackRolled {
                attacker_id,
                target_id,
                action_option,
                distance_in_feet,
                attack_roll,
                attack_bonus,
                roll_modifiers,
                attack_total,
                target_armor_class,
                outcome,
            } => format!(
                "{} attacks {} with {} from {distance_in_feet} ft: d20 {attack_roll} {attack_bonus:+}{} = {attack_total} vs AC {target_armor_class}, {outcome}",
                battle.combatant_name(*attacker_id),
                battle.combatant_name(*target_id),
                battle.action_option_name(*attacker_id, *action_option),
                BattleEvent::describe_roll_modifiers(battle, roll_modifiers)
            ),
            BattleEvent::DamageDealt {
                target_id,
                damage_parts,
                ..
            } => format!(
                "{} takes {}",
                battle.combatant_name(*target_id),
                BattleEvent::describe_damage(damage_parts)
            ),
            BattleEvent::TemporaryHitPointsGained {
                combatant_id,
                dice_roll,
                temporary_hit_points,
            } => format!(
                "{} has {temporary_hit_points} temporary HP ({dice_roll})",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::SavingThrowRolled {
                combatant_id,
                saving_throw,
                saving_throw_roll,
                saving_throw_bonus,
                roll_modifiers,
                saving_throw_total,
                is_successful,
            } => {
                let outcome: &str = if *is_successful { "success" } else { "failure" };
                format!(
                    "{} makes a {saving_throw}: d20 {saving_throw_roll} {saving_throw_bonus:+}{} = {saving_throw_total}, {outcome}",
                    battle.combatant_name(*combatant_id),
                    BattleEvent::describe_roll_modifiers(battle, roll_modifiers)
                )
            }
            BattleEvent::SavingThrowFailedAutomatically {
                combatant_id,
                saving_throw,
            } => format!(
                "{} cannot resist and fails a {saving_throw}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::HitPointsRestored {
                combatant_id,
                amount,
                healing_roll,
                ..
            } => {
                let roll_description: String = match healing_roll {
                    Some(healing_roll) => format!(" ({healing_roll})"),
                    None => String::new(),
                };
                format!(
                    "{} regains {amount} HP{roll_description}",
                    battle.combatant_name(*combatant_id)
                )
            }
            BattleEvent::DeathSavingThrowRolled {
                combatant_id,
                death_saving_throw_roll,
                roll_modifiers,
                death_saving_throw_total,
                outcome,
            } => format!(
                "{} makes a death saving throw: d20 {death_saving_throw_roll}{}, total {death_saving_throw_total}, {outcome}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_roll_modifiers(battle, roll_modifiers)
            ),
            BattleEvent::LifeStateChanged {
                combatant_id,
                life_state,
            } => format!("{} is {life_state}", battle.combatant_name(*combatant_id)),
            BattleEvent::AttackBonusChanged {
                combatant_id,
                attack_index,
                attack_bonus,
            } => format!(
                "{}'s {} attack bonus is now {attack_bonus}",
                battle.combatant_name(*combatant_id),
                battle.attack_name(*combatant_id, *attack_index)
            ),
            BattleEvent::CombatantAdjusted {
                combatant_id,
                adjustment,
            } => BattleEvent::describe_adjustment(battle, *combatant_id, adjustment),
            BattleEvent::CombatantRestored { combatant_id } => {
                format!("{} is fully restored", battle.combatant_name(*combatant_id))
            }
            BattleEvent::CombatantSentAway { combatant_id } => {
                format!("{} is away", battle.combatant_name(*combatant_id))
            }
            BattleEvent::CombatantBroughtBack {
                combatant_id,
                position,
            } => format!(
                "{} is back, at {position}",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::FreeActionStarted { combatant_id } => format!(
                "{} acts at the DM's word, at no cost",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::FreeActionEnded { combatant_id } => format!(
                "{} is done acting at the DM's word",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::AutomaticEndingChanged { is_enabled: true } => {
                String::from("The battle ends when one side remains")
            }
            BattleEvent::AutomaticEndingChanged { is_enabled: false } => {
                String::from("The battle goes on until the DM ends it")
            }
            BattleEvent::BattleResumed => String::from("The battle goes on"),
            BattleEvent::CheckRolled {
                combatant_id,
                check,
                check_roll,
                check_bonus,
                roll_modifiers,
                check_total,
                difficulty_class,
            } => format!(
                "{} makes a {check}: d20 {check_roll} {check_bonus:+}{}, total {check_total}{}",
                battle.combatant_name(*combatant_id),
                BattleEvent::describe_roll_modifiers(battle, roll_modifiers),
                BattleEvent::describe_check_outcome(*check_total, *difficulty_class)
            ),
            BattleEvent::DiceRolled { label, dice_roll } => {
                format!("{label} {dice_roll}, total {}", dice_roll.total())
            }
            BattleEvent::EffectImprovised {
                name,
                source_id,
                target_ids,
            } => {
                let targets: String = BattleEvent::describe_spell_targets(battle, target_ids);
                match source_id {
                    Some(source_id) => format!(
                        "{name}, caused by {}, affects {targets}",
                        battle.combatant_name(*source_id)
                    ),
                    None => format!("{name} affects {targets}"),
                }
            }
            BattleEvent::TurnEnded { combatant_id } => {
                format!("{} ends their turn", battle.combatant_name(*combatant_id))
            }
            BattleEvent::BattleEnded { winning_side_id } => match winning_side_id {
                Some(winning_side_id) => {
                    format!("The battle is over, won by side {winning_side_id}")
                }
                None => String::from("The battle is over"),
            },
        }
    }

    fn describe_movement_left(remaining_movement_in_feet: u32) -> String {
        if TurnState::is_movement_limitless(remaining_movement_in_feet) {
            return String::new();
        }
        format!(", {remaining_movement_in_feet} ft of movement left")
    }

    fn describe_adjustment(
        battle: &Battle,
        combatant_id: CombatantID,
        adjustment: &CombatantAdjustment,
    ) -> String {
        let name: &str = battle.combatant_name(combatant_id);
        if adjustment.is_about_hit_points() {
            return format!("{name}'s hit points change");
        }
        match adjustment {
            CombatantAdjustment::Name { name: new_name } => {
                format!("A combatant is now called {new_name}")
            }
            CombatantAdjustment::ActionOption {
                action_option,
                is_ready,
            } => {
                let option_name: &str = battle.action_option_name(combatant_id, *action_option);
                if *is_ready {
                    format!("{name} can use {option_name} again")
                } else {
                    format!("{name} cannot use {option_name} for now")
                }
            }
            _ => format!("{name} {adjustment}"),
        }
    }

    fn describe_check_outcome(check_total: i64, difficulty_class: Option<u32>) -> String {
        match difficulty_class {
            Some(difficulty_class) if check_total >= i64::from(difficulty_class) => {
                format!(" against DC {difficulty_class}, success")
            }
            Some(difficulty_class) => format!(" against DC {difficulty_class}, failure"),
            None => String::new(),
        }
    }

    fn describe_aim(battle: &Battle, aim: &ActionAim, target_ids: &[CombatantID]) -> String {
        let targets: String = BattleEvent::describe_spell_targets(battle, target_ids);
        match aim {
            ActionAim::Oneself => String::from("on themselves"),
            ActionAim::Creatures { .. } => format!("on {targets}"),
            ActionAim::Point { center } => format!("at {center} and catches {targets}"),
            ActionAim::Direction { toward } => format!("toward {toward} and catches {targets}"),
            ActionAim::Wall { start, toward } => {
                format!("from {start} toward {toward} and catches {targets}")
            }
            ActionAim::Space { .. } => String::from("and vanishes"),
        }
    }

    fn describe_effect_source(battle: &Battle, source: EffectSource) -> String {
        format!(
            "{}'s {}",
            battle.combatant_name(source.combatant_id),
            battle.action_option_name(source.combatant_id, source.action_option)
        )
    }

    fn describe_roll_modifiers(battle: &Battle, roll_modifiers: &[RollModifier]) -> String {
        let mut description: String = String::new();
        for roll_modifier in roll_modifiers {
            description.push_str(&format!(
                " {:+} ({})",
                roll_modifier.amount,
                battle.action_option_name(
                    roll_modifier.source.combatant_id,
                    roll_modifier.source.action_option
                )
            ));
        }
        description
    }

    fn describe_lasting_effects(battle: &Battle, active_effect: &ActiveEffect) -> String {
        let mut description: String = String::new();
        for (effect_index, effect) in active_effect.effects().iter().enumerate() {
            if effect_index > 0 {
                description.push_str(BattleEvent::LASTING_EFFECT_SEPARATOR);
            }
            description.push_str(&match effect {
                LastingEffect::ImposeCondition { condition } => BattleEvent::describe_condition(
                    battle,
                    Condition::from_kind(*condition, active_effect.source().combatant_id),
                ),
                _ => effect.to_string(),
            });
        }
        description
    }

    fn describe_condition(battle: &Battle, condition: Condition) -> String {
        match condition {
            Condition::Charmed { charmer_id } => {
                format!("charmed by {}", battle.combatant_name(charmer_id))
            }
            Condition::Frightened { source_id } => {
                format!("frightened of {}", battle.combatant_name(source_id))
            }
            Condition::Grappled { grappler_id } => {
                format!("grappled by {}", battle.combatant_name(grappler_id))
            }
            _ => condition.to_string(),
        }
    }

    fn describe_damage(damage_parts: &[DamagePart]) -> String {
        let mut description: String = String::new();
        for (part_index, damage_part) in damage_parts.iter().enumerate() {
            if part_index > 0 {
                description.push_str(BattleEvent::DAMAGE_PART_SEPARATOR);
            }
            description.push_str(&damage_part.to_string());
        }
        description
    }

    fn describe_spell_targets(battle: &Battle, target_ids: &[CombatantID]) -> String {
        let mut hit_counts_by_target_id: BTreeMap<CombatantID, u32> = BTreeMap::new();
        for target_id in target_ids {
            *hit_counts_by_target_id.entry(*target_id).or_insert(0) += 1;
        }

        let mut description: String = String::new();
        for (target_id, hit_count) in &hit_counts_by_target_id {
            if !description.is_empty() {
                description.push_str(BattleEvent::SPELL_TARGET_SEPARATOR);
            }
            description.push_str(battle.combatant_name(*target_id));
            if *hit_count > 1 {
                description.push_str(&format!(" x{hit_count}"));
            }
        }
        if description.is_empty() {
            description.push_str(BattleEvent::NO_SPELL_TARGETS);
        }
        description
    }

    fn describe_combatant_group(battle: &Battle, combatant_ids: &[CombatantID]) -> String {
        let mut description: String = String::new();
        for (member_index, combatant_id) in combatant_ids.iter().enumerate() {
            if member_index > 0 {
                description.push_str(BattleEvent::SHARED_TURN_SEPARATOR);
            }
            description.push_str(battle.combatant_name(*combatant_id));
        }
        description
    }
}
