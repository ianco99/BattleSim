use crate::attacks::{AttackBonus, AttackOutcome, DamageType};
use crate::battlefields::Position;
use crate::combat::{Battle, MoveStep, OpportunityAttackOffer, TurnSlot};
use crate::combatants::{CombatantID, DeathSavingThrowOutcome, LifeState, SideID, StatBlock};
use crate::dice::{D20Roll, DiceRoll};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BattleEvent {
    CombatantJoined {
        combatant_id: CombatantID,
        side_id: SideID,
        stat_block: StatBlock,
        position: Position,
    },
    CombatantPlaced {
        combatant_id: CombatantID,
        position: Position,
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
    ReactionUsed {
        combatant_id: CombatantID,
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
    AttackRolled {
        attacker_id: CombatantID,
        target_id: CombatantID,
        attack_index: usize,
        distance_in_feet: u32,
        attack_roll: D20Roll,
        attack_bonus: i64,
        attack_total: i64,
        target_armor_class: u32,
        outcome: AttackOutcome,
    },
    DamageDealt {
        target_id: CombatantID,
        damage_roll: Option<DiceRoll>,
        damage_type: DamageType,
        amount: u32,
        remaining_hit_points: u32,
    },
    HitPointsRestored {
        combatant_id: CombatantID,
        amount: u32,
        remaining_hit_points: u32,
    },
    DeathSavingThrowRolled {
        combatant_id: CombatantID,
        death_saving_throw_roll: D20Roll,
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

    pub fn describe(&self, battle: &Battle) -> String {
        match self {
            BattleEvent::CombatantJoined {
                side_id,
                stat_block,
                position,
                ..
            } => format!(
                "{} joins side {side_id} at {position} (AC {}, {} HP, speed {} ft)",
                stat_block.name,
                stat_block.armor_class,
                stat_block.maximum_hit_points,
                stat_block.speed_in_feet
            ),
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
            BattleEvent::BonusActionUsed { combatant_id } => {
                format!(
                    "{} takes a bonus action",
                    battle.combatant_name(*combatant_id)
                )
            }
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
                "{} moves to {destination} for {movement_cost_in_feet} ft, {remaining_movement_in_feet} ft of movement left",
                battle.combatant_name(*combatant_id)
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
                "{} dashes for {extra_movement_in_feet} ft more, {remaining_movement_in_feet} ft of movement left",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::AttackRolled {
                attacker_id,
                target_id,
                attack_index,
                distance_in_feet,
                attack_roll,
                attack_bonus,
                attack_total,
                target_armor_class,
                outcome,
            } => format!(
                "{} attacks {} with {} from {distance_in_feet} ft: d20 {attack_roll} {attack_bonus:+} = {attack_total} vs AC {target_armor_class}, {outcome}",
                battle.combatant_name(*attacker_id),
                battle.combatant_name(*target_id),
                battle.attack_name(*attacker_id, *attack_index)
            ),
            BattleEvent::DamageDealt {
                target_id,
                damage_roll,
                damage_type,
                amount,
                remaining_hit_points,
            } => match damage_roll {
                Some(damage_roll) => format!(
                    "{} takes {amount} {damage_type} damage ({damage_roll}), {remaining_hit_points} HP left",
                    battle.combatant_name(*target_id)
                ),
                None => format!(
                    "{} takes {amount} {damage_type} damage, {remaining_hit_points} HP left",
                    battle.combatant_name(*target_id)
                ),
            },
            BattleEvent::HitPointsRestored {
                combatant_id,
                amount,
                remaining_hit_points,
            } => format!(
                "{} regains {amount} HP, {remaining_hit_points} HP now",
                battle.combatant_name(*combatant_id)
            ),
            BattleEvent::DeathSavingThrowRolled {
                combatant_id,
                death_saving_throw_roll,
                outcome,
            } => format!(
                "{} makes a death saving throw: d20 {death_saving_throw_roll}, {outcome}",
                battle.combatant_name(*combatant_id)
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
            BattleEvent::TurnEnded { combatant_id } => {
                format!("{} ends their turn", battle.combatant_name(*combatant_id))
            }
            BattleEvent::BattleEnded { winning_side_id } => match winning_side_id {
                Some(winning_side_id) => {
                    format!("The battle is over: side {winning_side_id} wins")
                }
                None => String::from("The battle is over: no one is left standing"),
            },
        }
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
