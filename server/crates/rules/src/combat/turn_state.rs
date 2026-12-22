use serde::{Deserialize, Serialize};

use crate::attacks::Multiattack;
use crate::battlefields::Position;
use crate::combatants::CombatantID;
use crate::spells::SpellCastThisTurn;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnState {
    combatant_id: CombatantID,
    has_used_action: bool,
    has_used_bonus_action: bool,
    has_disengaged: bool,
    has_attacked: bool,
    remaining_movement_in_feet: u32,
    remaining_attacks: Multiattack,
    spells_cast: Vec<SpellCastThisTurn>,
    walked_positions: Vec<Position>,
}

impl TurnState {
    pub(crate) fn new(combatant_id: CombatantID, movement_in_feet: u32) -> TurnState {
        TurnState {
            combatant_id,
            has_used_action: false,
            has_used_bonus_action: false,
            has_disengaged: false,
            has_attacked: false,
            remaining_movement_in_feet: movement_in_feet,
            remaining_attacks: Multiattack::default(),
            spells_cast: Vec::new(),
            walked_positions: Vec::new(),
        }
    }

    pub fn combatant_id(&self) -> CombatantID {
        self.combatant_id
    }

    pub fn has_used_action(&self) -> bool {
        self.has_used_action
    }

    pub fn has_used_bonus_action(&self) -> bool {
        self.has_used_bonus_action
    }

    pub fn has_disengaged(&self) -> bool {
        self.has_disengaged
    }

    pub fn has_attacked(&self) -> bool {
        self.has_attacked
    }

    pub fn remaining_movement_in_feet(&self) -> u32 {
        self.remaining_movement_in_feet
    }

    pub fn remaining_attacks(&self) -> &Multiattack {
        &self.remaining_attacks
    }

    pub fn spells_cast(&self) -> &[SpellCastThisTurn] {
        &self.spells_cast
    }

    pub fn walked_positions(&self) -> &[Position] {
        &self.walked_positions
    }

    pub(crate) fn add_walked_path(&mut self, start: Position, path: &[Position]) {
        if self.walked_positions.last() != Some(&start) {
            self.walked_positions.clear();
            self.walked_positions.push(start);
        }
        self.walked_positions.extend_from_slice(path);
    }

    pub(crate) fn mark_action_used(&mut self) {
        self.has_used_action = true;
    }

    pub(crate) fn regain_action(&mut self) {
        self.has_used_action = false;
    }

    pub(crate) fn mark_attacked(&mut self) {
        self.has_attacked = true;
    }

    pub(crate) fn mark_bonus_action_used(&mut self) {
        self.has_used_bonus_action = true;
    }

    pub(crate) fn mark_disengaged(&mut self) {
        self.has_disengaged = true;
    }

    pub(crate) fn set_remaining_movement(&mut self, remaining_movement_in_feet: u32) {
        self.remaining_movement_in_feet = remaining_movement_in_feet;
    }

    pub(crate) fn set_remaining_attacks(&mut self, remaining_attacks: Multiattack) {
        self.remaining_attacks = remaining_attacks;
    }

    pub(crate) fn add_spell_cast(&mut self, spell_cast: SpellCastThisTurn) {
        self.spells_cast.push(spell_cast);
    }
}
