use rules::actions::{ActionAim, ActionTargeting, SpecialActionCost, SpecialActionDefinition};
use rules::combat::Intent;
use rules::combatants::{Combatant, CombatantID};

use crate::attack_advisor::AttackAdvisor;
use crate::effect_appraiser::EffectAppraiser;
use crate::hit_chance::HitChance;
use crate::ranked_intent::RankedIntent;
use crate::surroundings::Surroundings;

pub(crate) struct SpecialActionAdvisor<'battle> {
    surroundings: Surroundings<'battle>,
    attack_advisor: &'battle AttackAdvisor<'battle>,
}

impl<'battle> SpecialActionAdvisor<'battle> {
    pub fn new(
        surroundings: Surroundings<'battle>,
        attack_advisor: &'battle AttackAdvisor<'battle>,
    ) -> SpecialActionAdvisor<'battle> {
        SpecialActionAdvisor {
            surroundings,
            attack_advisor,
        }
    }

    pub fn ranked_special_actions(&self) -> Vec<RankedIntent> {
        let combatant: &Combatant = self.surroundings.combatant;
        let mut ranked_special_actions: Vec<RankedIntent> = Vec::new();
        for (special_action_index, special_action) in
            combatant.stat_block().special_actions.iter().enumerate()
        {
            if special_action.cost == SpecialActionCost::Legendary {
                continue;
            }
            for aim in self.possible_aims(special_action) {
                let value: i64 = match self.surroundings.battle.plan_special_action(
                    combatant.id(),
                    special_action_index,
                    &aim,
                ) {
                    Ok(planned_special_action) => {
                        self.value_of(special_action, &planned_special_action.target_ids)
                    }
                    Err(_) => continue,
                };
                ranked_special_actions.push(RankedIntent {
                    value,
                    intent: Intent::UseSpecialAction {
                        combatant_id: combatant.id(),
                        special_action_index,
                        aim,
                    },
                });
            }
        }
        ranked_special_actions
    }

    fn value_of(
        &self,
        special_action: &SpecialActionDefinition,
        target_ids: &[CombatantID],
    ) -> i64 {
        let appraiser: EffectAppraiser<'_> = EffectAppraiser::new(self.surroundings);
        let mut value: i64 = 0;
        for target_id in target_ids {
            if let Some(target) = self.surroundings.battle.combatant(*target_id) {
                value +=
                    appraiser.value_of(&special_action.all_effects(), target, HitChance::CERTAIN);
            }
        }
        if value > 0 {
            value += self
                .attack_advisor
                .value_of_attacks_after(&special_action.name);
        }
        value
    }

    fn possible_aims(&self, special_action: &SpecialActionDefinition) -> Vec<ActionAim> {
        let candidates: Vec<&Combatant> = if special_action.is_harmful() {
            self.surroundings.standing_enemies()
        } else {
            self.surroundings.allies()
        };
        match special_action.targeting {
            ActionTargeting::Oneself => vec![ActionAim::Oneself],
            ActionTargeting::Space => Vec::new(),
            ActionTargeting::Creatures {
                count,
                can_repeat_targets,
                ..
            } => self.creature_aims(&candidates, count, can_repeat_targets),
            ActionTargeting::Area { shape, .. } => {
                if shape.starts_at_its_user() && !shape.has_direction() {
                    return vec![ActionAim::Oneself];
                }
                let mut aims: Vec<ActionAim> = Vec::new();
                for candidate in candidates {
                    aims.push(if shape.has_direction() {
                        ActionAim::Direction {
                            toward: candidate.position(),
                        }
                    } else {
                        ActionAim::Point {
                            center: candidate.position(),
                        }
                    });
                }
                aims
            }
        }
    }

    fn creature_aims(
        &self,
        candidates: &[&Combatant],
        count: u32,
        can_repeat_targets: bool,
    ) -> Vec<ActionAim> {
        let mut aims: Vec<ActionAim> = Vec::new();
        for candidate in candidates {
            let mut target_ids: Vec<CombatantID> = vec![candidate.id()];
            if can_repeat_targets {
                for _ in 1..count {
                    target_ids.push(candidate.id());
                }
            }
            aims.push(ActionAim::Creatures { target_ids });
        }
        aims
    }
}
