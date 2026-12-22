use std::collections::btree_map::Values;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Index;

use crate::attacks::AttackDefinition;
use crate::combat::RuleViolation;
use crate::combatants::{Combatant, CombatantID, SideID};

pub struct CombatantRoster {
    combatants_by_id: BTreeMap<CombatantID, Combatant>,
    next_combatant_id: u32,
}

impl CombatantRoster {
    pub fn new() -> CombatantRoster {
        CombatantRoster {
            combatants_by_id: BTreeMap::new(),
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

    pub fn find(&self, combatant_id: CombatantID) -> Option<&Combatant> {
        self.combatants_by_id.get(&combatant_id)
    }

    pub fn find_mut(&mut self, combatant_id: CombatantID) -> Option<&mut Combatant> {
        self.combatants_by_id.get_mut(&combatant_id)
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
        for combatant_id in self.combatants_by_id.keys() {
            combatant_ids.push(*combatant_id);
        }
        combatant_ids
    }

    pub fn is_conscious(&self, combatant_id: CombatantID) -> bool {
        match self.find(combatant_id) {
            Some(combatant) => combatant.is_conscious(),
            None => false,
        }
    }

    pub fn sides_with_conscious_combatants(&self) -> BTreeSet<SideID> {
        let mut sides_with_conscious_combatants: BTreeSet<SideID> = BTreeSet::new();
        for combatant in self.combatants_by_id.values() {
            if combatant.is_conscious() {
                sides_with_conscious_combatants.insert(combatant.side_id());
            }
        }
        sides_with_conscious_combatants
    }
}

impl Index<CombatantID> for CombatantRoster {
    type Output = Combatant;

    fn index(&self, combatant_id: CombatantID) -> &Combatant {
        &self.combatants_by_id[&combatant_id]
    }
}
