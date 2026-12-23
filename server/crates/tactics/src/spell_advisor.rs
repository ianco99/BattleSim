use rules::actions::{ActionAim, ActionTargeting};
use rules::battlefields::{AreaShape, Position};
use rules::combat::{Intent, PendingAction, PlannedSpell};
use rules::combatants::{Combatant, CombatantID};
use rules::effects::{Effect, EffectSource, LastingEffect};
use rules::spells::{RepeatTargets, Spell, SpellResolution, Spellcasting};

use crate::effect_appraiser::EffectAppraiser;
use crate::hit_chance::HitChance;
use crate::ranked_intent::RankedIntent;
use crate::surroundings::Surroundings;

pub(crate) struct SpellAdvisor<'battle> {
    surroundings: Surroundings<'battle>,
}

impl<'battle> SpellAdvisor<'battle> {
    const PRICE_OF_A_SLOT_LEVEL: i64 = 3;
    const TIMES_A_LASTING_SPELL_IS_EXPECTED_TO_ACT: i64 = 2;

    pub fn new(surroundings: Surroundings<'battle>) -> SpellAdvisor<'battle> {
        SpellAdvisor { surroundings }
    }

    pub fn ranked_spells(&self) -> Vec<RankedIntent> {
        let caster: &Combatant = self.surroundings.combatant;
        let spellcasting: &Spellcasting = match caster.spellcasting() {
            Some(spellcasting) => spellcasting,
            None => return Vec::new(),
        };

        let mut ranked_spells: Vec<RankedIntent> = Vec::new();
        for (spell_index, spell) in spellcasting.spells.iter().enumerate() {
            let is_blocked_by_concentration: bool =
                caster.concentration().is_some() && spell.duration.is_concentration();
            let does_nothing: bool = spell.effects.is_empty() && spell.lasting_effects.is_empty();
            let can_repeat_it: bool = caster
                .active_effects()
                .repeatable_spell_from(EffectSource::of_spell(caster.id(), spell_index))
                .is_some();
            if can_repeat_it {
                ranked_spells.extend(self.ranked_repeats(spell_index, spell, spellcasting));
                continue;
            }
            if is_blocked_by_concentration || does_nothing {
                continue;
            }
            for casting_level in caster.castable_levels_of(spell) {
                ranked_spells.extend(self.ranked_castings(
                    spell_index,
                    spell,
                    spellcasting,
                    casting_level,
                ));
            }
        }
        ranked_spells
    }

    pub fn answer_to_offered_spells(&self, spell_indices: &[usize]) -> Intent {
        let caster: &Combatant = self.surroundings.combatant;
        for spell_index in spell_indices {
            if let Some(spell) = caster.spell(*spell_index)
                && self.is_reaction_worth_it(spell)
                && let Some(casting_level) = caster.lowest_casting_level_of(spell)
            {
                return Intent::CastReactionSpell {
                    caster_id: caster.id(),
                    spell_index: *spell_index,
                    casting_level,
                };
            }
        }
        Intent::DeclineReaction {
            combatant_id: caster.id(),
        }
    }

    fn is_reaction_worth_it(&self, spell: &Spell) -> bool {
        let pending_action: &PendingAction = match self.surroundings.battle.interrupted_action() {
            Some(interrupted_action) => interrupted_action.pending_action(),
            None => return false,
        };
        match pending_action {
            PendingAction::Spell(_) => true,
            PendingAction::Attack(pending_attack) => {
                let mut armor_class: u32 = self.surroundings.combatant.armor_class();
                for lasting_effect in &spell.lasting_effects {
                    if let LastingEffect::ArmorClassBonus { amount } = lasting_effect {
                        armor_class += amount;
                    }
                }
                pending_attack.would_miss_against(armor_class)
            }
        }
    }

    fn ranked_castings(
        &self,
        spell_index: usize,
        spell: &Spell,
        spellcasting: &Spellcasting,
        casting_level: u32,
    ) -> Vec<RankedIntent> {
        let caster_id: CombatantID = self.surroundings.combatant.id();
        let candidates: Vec<&Combatant> = self.candidates_for(spell);
        let mut ranked_castings: Vec<RankedIntent> = Vec::new();
        for candidate in &candidates {
            let aim: ActionAim = self.aim_at(
                candidate,
                &candidates,
                spell_index,
                spell,
                spellcasting,
                casting_level,
            );
            if let Ok(planned_spell) =
                self.surroundings
                    .battle
                    .plan_spell(caster_id, spell_index, casting_level, &aim)
            {
                ranked_castings.push(RankedIntent {
                    value: self.value_of(&planned_spell, spellcasting)
                        * SpellAdvisor::times_expected_to_act(spell)
                        - HitChance::CERTAIN.applied_to(
                            i64::from(casting_level) * SpellAdvisor::PRICE_OF_A_SLOT_LEVEL,
                        ),
                    intent: Intent::CastSpell {
                        caster_id,
                        spell_index,
                        casting_level,
                        aim,
                    },
                });
            }
        }
        ranked_castings
    }

    fn ranked_repeats(
        &self,
        spell_index: usize,
        spell: &Spell,
        spellcasting: &Spellcasting,
    ) -> Vec<RankedIntent> {
        let caster_id: CombatantID = self.surroundings.combatant.id();
        let candidates: Vec<&Combatant> = self.candidates_for(spell);
        let mut ranked_repeats: Vec<RankedIntent> = Vec::new();
        for candidate in &candidates {
            let aim: ActionAim = match spell.targeting {
                ActionTargeting::Creatures { .. } => ActionAim::Creatures {
                    target_ids: vec![candidate.id()],
                },
                _ => self.aim_at(
                    candidate,
                    &candidates,
                    spell_index,
                    spell,
                    spellcasting,
                    spell.level,
                ),
            };
            if let Ok(planned_spell) =
                self.surroundings
                    .battle
                    .plan_spell_repeat(caster_id, spell_index, &aim)
            {
                ranked_repeats.push(RankedIntent {
                    value: self.value_of(&planned_spell, spellcasting),
                    intent: Intent::RepeatSpell {
                        caster_id,
                        spell_index,
                        aim,
                    },
                });
            }
        }
        ranked_repeats
    }

    fn candidates_for(&self, spell: &Spell) -> Vec<&'battle Combatant> {
        if spell.is_harmful() {
            self.surroundings.standing_enemies()
        } else {
            self.surroundings.allies()
        }
    }

    fn aim_at(
        &self,
        candidate: &Combatant,
        candidates: &[&Combatant],
        spell_index: usize,
        spell: &Spell,
        spellcasting: &Spellcasting,
        casting_level: u32,
    ) -> ActionAim {
        match spell.targeting {
            ActionTargeting::Oneself => ActionAim::Oneself,
            ActionTargeting::Space => ActionAim::Space {
                position: candidate.position(),
            },
            ActionTargeting::Creatures {
                count,
                can_repeat_targets: true,
                ..
            } => {
                let mut target_ids: Vec<CombatantID> = Vec::new();
                for _ in
                    0..spell.target_count_when_cast(count, casting_level, spellcasting.caster_level)
                {
                    target_ids.push(candidate.id());
                }
                ActionAim::Creatures { target_ids }
            }
            ActionTargeting::Creatures { .. } => {
                self.aim_at_as_many_as_possible(candidate, candidates, spell_index, casting_level)
            }
            ActionTargeting::Area {
                shape: AreaShape::Wall { .. },
                ..
            } => self.wall_aim_from(candidate, candidates),
            ActionTargeting::Area { shape, .. } if shape.has_direction() => ActionAim::Direction {
                toward: candidate.position(),
            },
            ActionTargeting::Area { shape, .. } if shape.starts_at_its_user() => ActionAim::Oneself,
            ActionTargeting::Area { .. } => ActionAim::Point {
                center: candidate.position(),
            },
        }
    }

    fn wall_aim_from(&self, candidate: &Combatant, candidates: &[&Combatant]) -> ActionAim {
        let start: Position = candidate.position();
        let mut nearest_other_position: Option<Position> = None;
        let mut shortest_distance_in_feet: u32 = u32::MAX;
        for other_candidate in candidates {
            let distance_in_feet: u32 = self
                .surroundings
                .battle
                .battlefield()
                .distance_in_feet(start, other_candidate.position());
            if other_candidate.position() != start && distance_in_feet < shortest_distance_in_feet {
                nearest_other_position = Some(other_candidate.position());
                shortest_distance_in_feet = distance_in_feet;
            }
        }
        let toward: Position = nearest_other_position
            .or_else(|| start.moved_along(self.surroundings.combatant.position(), start))
            .unwrap_or(start);
        ActionAim::Wall { start, toward }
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
            if target_ids.contains(&other_candidate.id()) {
                continue;
            }
            let mut more_target_ids: Vec<CombatantID> = target_ids.clone();
            more_target_ids.push(other_candidate.id());
            let is_possible: bool = self
                .surroundings
                .battle
                .plan_spell(
                    self.surroundings.combatant.id(),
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

    fn value_of(&self, planned_spell: &PlannedSpell, spellcasting: &Spellcasting) -> i64 {
        let spell: &Spell = &planned_spell.spell;
        let appraiser: EffectAppraiser<'_> = EffectAppraiser::new(self.surroundings);
        let mut lasting_effects: Vec<Effect> = Vec::new();
        if let Some(lasting_effect_group) = spell.lasting_part_when_cast(
            planned_spell.casting_level,
            spellcasting.caster_level,
            spellcasting.modifier(&self.surroundings.combatant.stat_block().ability_scores),
            planned_spell.difficulty_class,
        ) {
            lasting_effects.push(spell.start_of_lasting_part(lasting_effect_group));
        }

        let mut value: i64 = 0;
        for target_id in &planned_spell.target_ids {
            let target: &Combatant = match self.surroundings.battle.combatant(*target_id) {
                Some(target) => target,
                None => continue,
            };
            if !SpellAdvisor::is_within_usual_pool(target, planned_spell) {
                continue;
            }
            let (chance, chance_of_damage): (HitChance, HitChance) =
                SpellAdvisor::chances_against(target, planned_spell);
            value += appraiser.value_of(&planned_spell.effects, target, chance_of_damage);
            value += appraiser.value_of(&lasting_effects, target, chance);
        }
        if planned_spell.active_area.is_some() {
            value *= SpellAdvisor::TIMES_A_LASTING_SPELL_IS_EXPECTED_TO_ACT;
        }
        value
    }

    fn times_expected_to_act(spell: &Spell) -> i64 {
        match spell.repeat {
            Some(repeat) if repeat.targets != RepeatTargets::NewOnceFallen => {
                SpellAdvisor::TIMES_A_LASTING_SPELL_IS_EXPECTED_TO_ACT
            }
            _ => 1,
        }
    }

    fn is_within_usual_pool(target: &Combatant, planned_spell: &PlannedSpell) -> bool {
        match planned_spell.spell.resolution {
            SpellResolution::HitPointPool { dice } => {
                i64::from(target.hit_points().current()) <= dice.average()
            }
            _ => true,
        }
    }

    fn chances_against(target: &Combatant, planned_spell: &PlannedSpell) -> (HitChance, HitChance) {
        match planned_spell.spell.resolution {
            SpellResolution::Automatic | SpellResolution::HitPointPool { .. } => {
                (HitChance::CERTAIN, HitChance::CERTAIN)
            }
            SpellResolution::AttackRoll { .. } => {
                let hit_chance: HitChance =
                    HitChance::of_attack(planned_spell.attack_bonus, target.armor_class());
                (hit_chance, hit_chance)
            }
            SpellResolution::SavingThrow {
                ability,
                is_damage_halved_on_success,
                ..
            } => {
                let failure_chance: HitChance =
                    HitChance::of_failed_save(target, ability, planned_spell.difficulty_class);
                if is_damage_halved_on_success {
                    return (failure_chance, failure_chance.counting_half_on_a_miss());
                }
                (failure_chance, failure_chance)
            }
        }
    }
}
