use rules::actions::{ActionAim, ActionTargeting};
use rules::attacks::AttackOutcome;
use rules::battlefields::AreaShape;
use rules::combat::{Battle, Intent, PendingAction, PlannedSpell};
use rules::combatants::{Combatant, CombatantID, LifeState};
use rules::conditions::ConditionKind;
use rules::effects::{Effect, LastingEffect};
use rules::spells::{Spell, Spellcasting};

use crate::spell_purpose::SpellPurpose;

pub struct SpellAdvisor<'battle> {
    battle: &'battle Battle,
    caster: &'battle Combatant,
}

impl<'battle> SpellAdvisor<'battle> {
    const VALUE_OF_HITTING_AN_ALLY: i64 = -2;
    const VALUE_OF_SAVING_A_FALLEN_ALLY: i64 = 100;
    const VALUE_OF_A_BONUS_DIE: i64 = 10;
    const VALUE_OF_A_PENALTY_DIE: i64 = 8;
    const VALUE_OF_AN_ARMOR_CLASS_POINT: i64 = 2;
    const VALUE_OF_A_HARMFUL_CONDITION: i64 = 35;
    const VALUE_OF_ADVANTAGE: i64 = 4;
    const HIT_POINT_DIVISOR_FOR_BADLY_HURT: u32 = 2;

    pub fn new(battle: &'battle Battle, caster: &'battle Combatant) -> SpellAdvisor<'battle> {
        SpellAdvisor { battle, caster }
    }

    pub fn best_fighting_spell(&self) -> Option<Intent> {
        let mut enemies: Vec<&Combatant> = Vec::new();
        let mut allies: Vec<&Combatant> = Vec::new();
        for combatant in self.battle.combatants() {
            if combatant.is_down() {
                continue;
            }
            if combatant.side_id() == self.caster.side_id() {
                allies.push(combatant);
            } else {
                enemies.push(combatant);
            }
        }

        let harmful_spell: Option<(i64, Intent)> = self.best_spell(SpellPurpose::Harm, &enemies);
        let supporting_spell: Option<(i64, Intent)> =
            self.best_spell(SpellPurpose::Support, &allies);
        match (harmful_spell, supporting_spell) {
            (
                Some((harmful_value, harmful_intent)),
                Some((supporting_value, supporting_intent)),
            ) => {
                if supporting_value > harmful_value {
                    return Some(supporting_intent);
                }
                Some(harmful_intent)
            }
            (Some((_, intent)), None) | (None, Some((_, intent))) => Some(intent),
            (None, None) => None,
        }
    }

    pub fn best_healing_spell(&self) -> Option<Intent> {
        let mut hurt_allies: Vec<&Combatant> = Vec::new();
        for combatant in self.battle.combatants() {
            let is_badly_hurt: bool = combatant.hit_points().current()
                < combatant.hit_points().maximum() / SpellAdvisor::HIT_POINT_DIVISOR_FOR_BADLY_HURT;
            if combatant.side_id() == self.caster.side_id()
                && combatant.life_state() != LifeState::Dead
                && is_badly_hurt
            {
                hurt_allies.push(combatant);
            }
        }
        let (_, intent): (i64, Intent) = self.best_spell(SpellPurpose::Heal, &hurt_allies)?;
        Some(intent)
    }

    pub fn answer_to_offered_spells(&self, spell_indices: &[usize]) -> Intent {
        for spell_index in spell_indices {
            if let Some(spell) = self.caster.spell(*spell_index)
                && self.is_reaction_worth_it(spell)
                && let Some(casting_level) =
                    self.caster.spell_slots().lowest_level_left_for(spell.level)
            {
                return Intent::CastReactionSpell {
                    caster_id: self.caster.id(),
                    spell_index: *spell_index,
                    casting_level,
                };
            }
        }
        Intent::DeclineReaction {
            combatant_id: self.caster.id(),
        }
    }

    fn is_reaction_worth_it(&self, spell: &Spell) -> bool {
        let pending_action: &PendingAction = match self.battle.interrupted_action() {
            Some(interrupted_action) => interrupted_action.pending_action(),
            None => return false,
        };
        match pending_action {
            PendingAction::Spell(_) => true,
            PendingAction::Attack(pending_attack) => {
                let mut armor_class: u32 = self.caster.armor_class();
                for lasting_effect in &spell.lasting_effects {
                    if let LastingEffect::ArmorClassBonus { amount } = lasting_effect {
                        armor_class += amount;
                    }
                }
                AttackOutcome::from_attack_roll(
                    pending_attack.attack_roll,
                    pending_attack.attack_total,
                    armor_class,
                    AttackOutcome::USUAL_LOWEST_CRITICAL_ROLL,
                ) == AttackOutcome::Miss
            }
        }
    }

    fn best_spell(
        &self,
        purpose: SpellPurpose,
        candidates: &[&Combatant],
    ) -> Option<(i64, Intent)> {
        let spellcasting: &Spellcasting = self.caster.spellcasting()?;
        let is_concentrating: bool = self.caster.concentration().is_some();
        let mut best_spell: Option<(i64, Intent)> = None;
        let mut best_value: i64 = 0;
        for (spell_index, spell) in spellcasting.spells.iter().enumerate() {
            if SpellPurpose::of(spell) != purpose
                || (is_concentrating && spell.duration.is_concentration())
            {
                continue;
            }
            for casting_level in spell.level..=Spell::HIGHEST_LEVEL {
                for candidate in candidates {
                    let aim: ActionAim =
                        self.aim_at(candidate, candidates, spell_index, spell, casting_level);
                    let value: i64 = match self.battle.plan_spell(
                        self.caster.id(),
                        spell_index,
                        casting_level,
                        &aim,
                    ) {
                        Ok(planned_spell) => self.value_of(&planned_spell),
                        Err(_) => continue,
                    };
                    if value > best_value {
                        best_value = value;
                        best_spell = Some((
                            value,
                            Intent::CastSpell {
                                caster_id: self.caster.id(),
                                spell_index,
                                casting_level,
                                aim,
                            },
                        ));
                    }
                }
            }
        }
        best_spell
    }

    fn aim_at(
        &self,
        candidate: &Combatant,
        candidates: &[&Combatant],
        spell_index: usize,
        spell: &Spell,
        casting_level: u32,
    ) -> ActionAim {
        let caster_level: u32 = match self.caster.spellcasting() {
            Some(spellcasting) => spellcasting.caster_level,
            None => 0,
        };
        match spell.targeting {
            ActionTargeting::Oneself => ActionAim::Oneself,
            ActionTargeting::Creatures {
                count,
                can_repeat_targets: true,
                ..
            } => {
                let mut target_ids: Vec<CombatantID> = Vec::new();
                for _ in 0..spell.target_count_when_cast(count, casting_level, caster_level) {
                    target_ids.push(candidate.id());
                }
                ActionAim::Creatures { target_ids }
            }
            ActionTargeting::Creatures { .. } => {
                self.aim_at_as_many_as_possible(candidate, candidates, spell_index, casting_level)
            }
            ActionTargeting::Area {
                shape: AreaShape::Sphere { .. },
            } => ActionAim::Point {
                center: candidate.position(),
            },
            ActionTargeting::Area { .. } => ActionAim::Direction {
                toward: candidate.position(),
            },
        }
    }

    fn aim_at_as_many_as_possible(
        &self,
        candidate: &Combatant,
        candidates: &[&Combatant],
        spell_index: usize,
        casting_level: u32,
    ) -> ActionAim {
        let mut target_ids: Vec<CombatantID> = vec![candidate.id()];
        for other_candidate in candidates {
            let mut more_target_ids: Vec<CombatantID> = target_ids.clone();
            more_target_ids.push(other_candidate.id());
            let is_possible: bool = self
                .battle
                .plan_spell(
                    self.caster.id(),
                    spell_index,
                    casting_level,
                    &ActionAim::Creatures {
                        target_ids: more_target_ids.clone(),
                    },
                )
                .is_ok();
            if is_possible {
                target_ids = more_target_ids;
            }
        }
        ActionAim::Creatures { target_ids }
    }

    fn value_of(&self, planned_spell: &PlannedSpell) -> i64 {
        let average_amount: i64 = SpellAdvisor::average_amount_of(&planned_spell.effects);
        let lasting_value: i64 = SpellAdvisor::lasting_value_of(&planned_spell.spell);
        let is_harmful: bool = planned_spell.spell.is_harmful();
        let mut value: i64 = 0;
        for target_id in &planned_spell.target_ids {
            let target: &Combatant = match self.battle.combatant(*target_id) {
                Some(target) => target,
                None => continue,
            };
            let is_ally: bool = target.side_id() == self.caster.side_id();
            if is_harmful && is_ally {
                value += average_amount * SpellAdvisor::VALUE_OF_HITTING_AN_ALLY;
            } else if is_harmful && !target.is_down() {
                value += average_amount;
            } else if !is_harmful {
                let missing_hit_points: u32 =
                    target.hit_points().maximum() - target.hit_points().current();
                value += average_amount.min(i64::from(missing_hit_points));
                if target.is_down() {
                    value += SpellAdvisor::VALUE_OF_SAVING_A_FALLEN_ALLY;
                }
            }
            if !target.active_effects().has_effect(&planned_spell.spell.id) {
                value += lasting_value;
            }
        }
        value
    }

    fn average_amount_of(effects: &[Effect]) -> i64 {
        let mut average_amount: i64 = 0;
        for effect in effects {
            match effect {
                Effect::Damage { dice, .. } | Effect::Heal { dice } => {
                    average_amount += dice.average();
                }
                Effect::OnlyIf { effects, .. } => {
                    average_amount += SpellAdvisor::average_amount_of(effects);
                }
                _ => {}
            }
        }
        average_amount
    }

    fn lasting_value_of(spell: &Spell) -> i64 {
        let mut lasting_value: i64 = 0;
        for lasting_effect in &spell.lasting_effects {
            lasting_value += match lasting_effect {
                LastingEffect::RollBonus { .. } => SpellAdvisor::VALUE_OF_A_BONUS_DIE,
                LastingEffect::RollPenalty { .. } => SpellAdvisor::VALUE_OF_A_PENALTY_DIE,
                LastingEffect::ArmorClassBonus { amount } => {
                    i64::from(*amount) * SpellAdvisor::VALUE_OF_AN_ARMOR_CLASS_POINT
                }
                LastingEffect::ImposeCondition {
                    condition: ConditionKind::Invisible,
                } => 0,
                LastingEffect::ImposeCondition { .. } => SpellAdvisor::VALUE_OF_A_HARMFUL_CONDITION,
                LastingEffect::AttackersHaveAdvantage => SpellAdvisor::VALUE_OF_ADVANTAGE,
                _ => 0,
            };
        }
        lasting_value
    }
}
