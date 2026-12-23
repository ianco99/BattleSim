use std::collections::btree_map::Values;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Index;

use crate::actions::SpecialActionDefinition;
use crate::attacks::AttackDefinition;
use crate::battlefields::Position;
use crate::combat::RuleViolation;
use crate::combatants::{Combatant, CombatantID, SideID};
use crate::effects::EffectSource;
use crate::spells::{Spell, Spellcasting};

pub struct CombatantRoster {
    combatants_by_id: BTreeMap<CombatantID, Combatant>,
    away_combatants_by_id: BTreeMap<CombatantID, Combatant>,
    removed_names_by_id: BTreeMap<CombatantID, String>,
    next_combatant_id: u32,
}

impl CombatantRoster {
    pub fn new() -> CombatantRoster {
        CombatantRoster {
            combatants_by_id: BTreeMap::new(),
            away_combatants_by_id: BTreeMap::new(),
            removed_names_by_id: BTreeMap::new(),
            next_combatant_id: 0,
        }
    }

    pub fn next_combatant_id(&self) -> CombatantID {
        CombatantID::new(self.next_combatant_id)
    }

    pub fn add(&mut self, combatant: Combatant) {
        self.next_combatant_id = combatant.id().value() + 1;
        self.combatants_by_id.insert(combatant.id(), combatant);
    }

    pub fn remove(&mut self, combatant_id: CombatantID) {
        let removed_combatant: Option<Combatant> = self
            .combatants_by_id
            .remove(&combatant_id)
            .or_else(|| self.away_combatants_by_id.remove(&combatant_id));
        if let Some(combatant) = removed_combatant {
            self.removed_names_by_id
                .insert(combatant_id, combatant.name().to_string());
        }
    }

    pub fn send_away(&mut self, combatant_id: CombatantID) {
        if let Some(combatant) = self.combatants_by_id.remove(&combatant_id) {
            self.away_combatants_by_id.insert(combatant_id, combatant);
        }
    }

    pub fn bring_back(&mut self, combatant_id: CombatantID, position: Position) {
        if let Some(mut combatant) = self.away_combatants_by_id.remove(&combatant_id) {
            combatant.set_position(position);
            self.combatants_by_id.insert(combatant_id, combatant);
        }
    }

    pub fn find_away(&self, combatant_id: CombatantID) -> Option<&Combatant> {
        self.away_combatants_by_id.get(&combatant_id)
    }

    pub fn away_combatants(&self) -> Values<'_, CombatantID, Combatant> {
        self.away_combatants_by_id.values()
    }

    pub fn find(&self, combatant_id: CombatantID) -> Option<&Combatant> {
        self.combatants_by_id.get(&combatant_id)
    }

    pub fn find_mut(&mut self, combatant_id: CombatantID) -> Option<&mut Combatant> {
        self.combatants_by_id.get_mut(&combatant_id)
    }

    pub fn forget_traits_used_this_turn(&mut self) {
        for combatant in self.combatants_by_id.values_mut() {
            combatant.forget_traits_used_this_turn();
        }
    }

    pub fn require(&self, combatant_id: CombatantID) -> Result<&Combatant, RuleViolation> {
        match self.find(combatant_id) {
            Some(combatant) => Ok(combatant),
            None => Err(RuleViolation::UnknownCombatant { combatant_id }),
        }
    }

    pub fn require_attack(
        &self,
        combatant_id: CombatantID,
        attack_index: usize,
    ) -> Result<AttackDefinition, RuleViolation> {
        let combatant: &Combatant = self.require(combatant_id)?;
        match combatant.attack(attack_index) {
            Some(attack) => Ok(attack.clone()),
            None => Err(RuleViolation::UnknownAttack {
                combatant_id,
                attack_index,
            }),
        }
    }

    pub fn require_special_action(
        &self,
        combatant_id: CombatantID,
        special_action_index: usize,
    ) -> Result<SpecialActionDefinition, RuleViolation> {
        let combatant: &Combatant = self.require(combatant_id)?;
        match combatant.special_action(special_action_index) {
            Some(special_action) => Ok(special_action.clone()),
            None => Err(RuleViolation::UnknownSpecialAction {
                combatant_id,
                special_action_index,
            }),
        }
    }

    pub fn require_spell(
        &self,
        combatant_id: CombatantID,
        spell_index: usize,
    ) -> Result<(&Spellcasting, &Spell), RuleViolation> {
        let combatant: &Combatant = self.require(combatant_id)?;
        match (combatant.spellcasting(), combatant.spell(spell_index)) {
            (Some(spellcasting), Some(spell)) => Ok((spellcasting, spell)),
            _ => Err(RuleViolation::UnknownSpell {
                combatant_id,
                spell_index,
            }),
        }
    }

    pub fn combatants(&self) -> Values<'_, CombatantID, Combatant> {
        self.combatants_by_id.values()
    }

    pub fn combatants_other_than(&self, combatant_id: CombatantID) -> Vec<&Combatant> {
        let mut other_combatants: Vec<&Combatant> = Vec::new();
        for combatant in self.combatants_by_id.values() {
            if combatant.id() != combatant_id {
                other_combatants.push(combatant);
            }
        }
        other_combatants
    }

    pub fn combatant_ids(&self) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.combatants_by_id.values() {
            if !combatant.has_left() {
                combatant_ids.push(combatant.id());
            }
        }
        combatant_ids
    }

    pub fn combatant_ids_under(&self, effect_source: EffectSource) -> Vec<CombatantID> {
        let mut combatant_ids: Vec<CombatantID> = Vec::new();
        for combatant in self.combatants_by_id.values() {
            if combatant.active_effects().has(effect_source) {
                combatant_ids.push(combatant.id());
            }
        }
        combatant_ids
    }

    pub fn sides_still_standing(&self) -> BTreeSet<SideID> {
        let mut sides_still_standing: BTreeSet<SideID> = BTreeSet::new();
        for combatant in self.combatants_by_id.values() {
            if !combatant.is_down() {
                sides_still_standing.insert(combatant.side_id());
            }
        }
        sides_still_standing
    }

    pub fn sides_still_standing_anywhere(&self) -> BTreeSet<SideID> {
        let mut sides_still_standing: BTreeSet<SideID> = self.sides_still_standing();
        for combatant in self.away_combatants_by_id.values() {
            if !combatant.is_down() {
                sides_still_standing.insert(combatant.side_id());
            }
        }
        sides_still_standing
    }

    pub fn name_of_removed(&self, combatant_id: CombatantID) -> Option<&str> {
        self.removed_names_by_id
            .get(&combatant_id)
            .map(String::as_str)
    }

    pub fn helper_ids_for(
        &self,
        attacker_id: CombatantID,
        target_id: CombatantID,
    ) -> Vec<CombatantID> {
        let attacker: &Combatant = &self[attacker_id];
        let mut helper_ids: Vec<CombatantID> = Vec::new();
        for ally in self.combatants_other_than(attacker_id) {
            if ally.side_id() == attacker.side_id() && ally.help_target_id() == Some(target_id) {
                helper_ids.push(ally.id());
            }
        }
        helper_ids
    }
}

impl Index<CombatantID> for CombatantRoster {
    type Output = Combatant;

    fn index(&self, combatant_id: CombatantID) -> &Combatant {
        &self.combatants_by_id[&combatant_id]
    }
}
