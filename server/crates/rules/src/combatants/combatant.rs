use std::collections::BTreeMap;

use crate::actions::{
    ActionOption, BasicAction, ReadiedAction, Recharge, ResourceCost, SpecialActionDefinition,
};
use crate::attacks::{
    AttackBonus, AttackCost, AttackDefinition, AttackOutcome, DamageAdjustment, DamagePart,
    DamageType,
};
use crate::battlefields::{Battlefield, OccupiedSpace, Position};
use crate::combatants::{
    Ability, AbilityCheck, CombatantAdjustment, CombatantID, CreatureSize, CreatureTrait,
    HitPoints, LifeState, SavingThrowThreat, SideID, Skill, StatBlock,
};
use crate::conditions::{
    ActiveCondition, ActiveConditions, Condition, ConditionEnding, Exhaustion,
};
use crate::dice::AdvantageState;
use crate::effects::{ActiveEffect, ActiveEffects, EffectSource, LastingEffect};
use crate::rulesets::Ruleset;
use crate::spells::{Concentration, InnateCasting, Spell, SpellSlots, Spellcasting};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Combatant {
    id: CombatantID,
    side_id: SideID,
    stat_block: StatBlock,
    hit_points: HitPoints,
    life_state: LifeState,
    has_left: bool,
    position: Position,
    conditions: ActiveConditions,
    resource_counts_by_name: BTreeMap<String, u32>,
    traits_used_this_turn: Vec<CreatureTrait>,
    is_regeneration_stopped: bool,
    has_used_reaction: bool,
    is_dodging: bool,
    hiding_stealth_total: Option<i64>,
    help_target_id: Option<CombatantID>,
    readied_action: Option<ReadiedAction>,
    expended_action_options: Vec<ActionOption>,
    spell_slots: SpellSlots,
    concentration: Option<Concentration>,
    active_effects: ActiveEffects,
}

impl Combatant {
    const SIZE_STEPS_TO_MOVE_THROUGH: u32 = 2;
    const PASSIVE_CHECK_BASE: i64 = 10;
    const PASSIVE_CHECK_DISADVANTAGE_PENALTY: i64 = 5;

    pub(crate) fn new(
        id: CombatantID,
        side_id: SideID,
        stat_block: StatBlock,
        position: Position,
    ) -> Combatant {
        let hit_points: HitPoints = HitPoints::new(stat_block.maximum_hit_points);
        let spell_slots: SpellSlots = stat_block.all_spell_slots();
        let resource_counts_by_name: BTreeMap<String, u32> = stat_block.all_resource_counts();
        Combatant {
            id,
            side_id,
            stat_block,
            hit_points,
            life_state: LifeState::Alive,
            has_left: false,
            position,
            conditions: ActiveConditions::none(),
            resource_counts_by_name,
            traits_used_this_turn: Vec::new(),
            is_regeneration_stopped: false,
            has_used_reaction: false,
            is_dodging: false,
            hiding_stealth_total: None,
            help_target_id: None,
            readied_action: None,
            expended_action_options: Vec::new(),
            spell_slots,
            concentration: None,
            active_effects: ActiveEffects::default(),
        }
    }

    pub fn id(&self) -> CombatantID {
        self.id
    }

    pub fn side_id(&self) -> SideID {
        self.side_id
    }

    pub fn name(&self) -> &str {
        &self.stat_block.name
    }

    pub fn stat_block(&self) -> &StatBlock {
        &self.stat_block
    }

    pub fn hit_points(&self) -> HitPoints {
        self.hit_points
    }

    pub fn life_state(&self) -> LifeState {
        self.life_state
    }

    pub fn has_left(&self) -> bool {
        self.has_left
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn space(&self) -> OccupiedSpace {
        self.space_at(self.position)
    }

    pub fn space_at(&self, position: Position) -> OccupiedSpace {
        self.stat_block.size.space_at(position)
    }

    pub fn armor_class(&self) -> u32 {
        let mut armor_class: u32 = self.stat_block.armor_class;
        if !self.stat_block.is_wearing_armor
            && let Some(base_armor_class) = self.active_effects.base_armor_class_without_armor()
        {
            let dexterity_modifier: i64 =
                self.stat_block.ability_scores.modifier(Ability::Dexterity);
            armor_class = armor_class.max(
                u32::try_from(i64::from(base_armor_class) + dexterity_modifier)
                    .unwrap_or(armor_class),
            );
        }
        (armor_class + self.active_effects.armor_class_bonus())
            .max(self.active_effects.minimum_armor_class())
    }

    pub fn conditions(&self) -> &ActiveConditions {
        &self.conditions
    }

    pub fn speed_in_feet(&self, ruleset: &dyn Ruleset) -> u32 {
        if self.conditions.is_unable_to_move(ruleset) {
            return 0;
        }
        self.movement_per_turn_in_feet(ruleset)
    }

    pub fn movement_per_turn_in_feet(&self, ruleset: &dyn Ruleset) -> u32 {
        ruleset.speed_after_exhaustion_in_feet(
            self.active_effects
                .changed_speed_in_feet(self.stat_block.usual_speed_in_feet()),
            self.conditions.exhaustion(),
        )
    }

    pub fn d20_penalty(&self, ruleset: &dyn Ruleset) -> u32 {
        ruleset.exhaustion_d20_penalty(self.conditions.exhaustion())
    }

    pub fn ability_check_advantage_state(&self, ruleset: &dyn Ruleset) -> AdvantageState {
        AdvantageState::from_circumstances(
            false,
            self.conditions.is_hindered_in_ability_checks(ruleset),
        )
    }

    pub fn saving_throw_advantage_state(
        &self,
        ability: Ability,
        threat: &SavingThrowThreat,
        ruleset: &dyn Ruleset,
    ) -> AdvantageState {
        AdvantageState::from_circumstances(
            (self.is_dodging && ability == Ability::Dexterity)
                || self.has_saving_throw_advantage_from_traits(ability, threat)
                || self.active_effects.has_saving_throw_advantage_with(ability),
            self.conditions
                .is_hindered_in_saving_throws_with(ability, ruleset)
                || self
                    .active_effects
                    .has_saving_throw_disadvantage_with(ability),
        )
    }

    fn has_saving_throw_advantage_from_traits(
        &self,
        ability: Ability,
        threat: &SavingThrowThreat,
    ) -> bool {
        for creature_trait in &self.stat_block.traits {
            let is_helping: bool = match creature_trait {
                CreatureTrait::MagicResistance => threat.is_magical,
                CreatureTrait::SavingThrowAdvantage {
                    ability: trait_ability,
                    is_only_against_magic,
                } => *trait_ability == ability && (threat.is_magical || !is_only_against_magic),
                CreatureTrait::SavingThrowAdvantageAgainst { condition } => {
                    threat.conditions.contains(condition)
                }
                _ => false,
            };
            if is_helping {
                return true;
            }
        }
        false
    }

    pub fn death_saving_throw_advantage_state(&self, ruleset: &dyn Ruleset) -> AdvantageState {
        AdvantageState::from_circumstances(
            false,
            ruleset.has_exhaustion_disadvantage_on_attacks_and_saving_throws(
                self.conditions.exhaustion(),
            ),
        )
    }

    pub fn initiative_advantage_state(&self, ruleset: &dyn Ruleset) -> AdvantageState {
        AdvantageState::from_circumstances(
            ruleset.has_initiative_advantage(self)
                || self.has_trait(CreatureTrait::InitiativeAdvantage),
            ruleset.has_initiative_disadvantage(self)
                || self.conditions.is_hindered_in_ability_checks(ruleset),
        )
    }

    pub fn skill_bonus(&self, skill: Skill) -> i64 {
        let ability_modifier: i64 = self.stat_block.ability_scores.modifier(skill.ability());
        for skill_proficiency in &self.stat_block.skill_proficiencies {
            if skill_proficiency.skill == skill {
                return ability_modifier
                    + i64::from(skill_proficiency.bonus(self.stat_block.proficiency_bonus));
            }
        }
        ability_modifier
    }

    pub fn ability_check_bonus(&self, ability_check: AbilityCheck) -> i64 {
        match ability_check.skill {
            Some(skill) => self.skill_bonus(skill),
            None => self
                .stat_block
                .ability_scores
                .modifier(ability_check.ability),
        }
    }

    pub fn saving_throw_bonus(&self, ability: Ability) -> i64 {
        let ability_modifier: i64 = self.stat_block.ability_scores.modifier(ability);
        if self
            .stat_block
            .saving_throw_proficiencies
            .contains(&ability)
        {
            return ability_modifier + i64::from(self.stat_block.proficiency_bonus);
        }
        ability_modifier
    }

    pub fn is_immune_to(&self, condition: Condition) -> bool {
        self.conditions.is_immune_to(condition)
            || self.active_effects.is_immune_to_condition(condition.kind())
            || self
                .stat_block
                .condition_immunities
                .contains(&condition.kind())
    }

    pub fn makes_magical_attacks(&self) -> bool {
        self.has_trait(CreatureTrait::MagicWeapons)
    }

    pub fn longest_reach_in_feet(&self) -> u32 {
        let mut longest_reach_in_feet: u32 = OccupiedSpace::SMALLEST_SIDE_IN_FEET;
        for attack in &self.stat_block.attacks {
            if !attack.range.is_ranged() {
                longest_reach_in_feet =
                    longest_reach_in_feet.max(attack.range.longest_distance_in_feet());
            }
        }
        longest_reach_in_feet
    }

    pub fn best_ability_to_resist_grapples(&self) -> Ability {
        if self.saving_throw_bonus(Ability::Dexterity) > self.saving_throw_bonus(Ability::Strength)
        {
            Ability::Dexterity
        } else {
            Ability::Strength
        }
    }

    pub fn best_skill_against_maneuvers(&self) -> Skill {
        if self.skill_bonus(Skill::Acrobatics) > self.skill_bonus(Skill::Athletics) {
            Skill::Acrobatics
        } else {
            Skill::Athletics
        }
    }

    pub fn damage_adjustment_for(
        &self,
        damage_type: DamageType,
        is_from_nonmagical_attack: bool,
    ) -> DamageAdjustment {
        if self.active_effects.is_immune_to_damage(damage_type) {
            return DamageAdjustment::Ignored;
        }
        self.stat_block.damage_affinities.adjustment_for(
            damage_type,
            is_from_nonmagical_attack,
            self.conditions.has_damage_resistance()
                || self.active_effects.is_resistant_to(damage_type),
        )
    }

    pub fn passive_perception(&self, ruleset: &dyn Ruleset) -> i64 {
        let passive_perception: i64 =
            Combatant::PASSIVE_CHECK_BASE + self.skill_bonus(Skill::Perception);
        if self.conditions.is_hindered_in_ability_checks(ruleset) {
            return passive_perception - Combatant::PASSIVE_CHECK_DISADVANTAGE_PENALTY;
        }
        passive_perception
    }

    pub fn initiative_bonus(&self) -> i64 {
        match self.stat_block.initiative_bonus {
            Some(initiative_bonus) => initiative_bonus,
            None => self.stat_block.ability_scores.modifier(Ability::Dexterity),
        }
    }

    pub fn attack(&self, attack_index: usize) -> Option<&AttackDefinition> {
        self.stat_block.attacks.get(attack_index)
    }

    pub fn attack_bonus_for(&self, attack: &AttackDefinition) -> i64 {
        attack.attack_bonus.value(
            &self.stat_block.ability_scores,
            self.stat_block.proficiency_bonus,
        )
    }

    pub fn attack_roll_bonus(&self, attack: &AttackDefinition, ruleset: &dyn Ruleset) -> i64 {
        self.attack_bonus_for(attack) - i64::from(self.d20_penalty(ruleset))
    }

    pub fn special_action(&self, special_action_index: usize) -> Option<&SpecialActionDefinition> {
        self.stat_block.special_actions.get(special_action_index)
    }

    pub fn recharge_of(&self, action_option: ActionOption) -> Option<Recharge> {
        match action_option {
            ActionOption::Attack { attack_index } => self.attack(attack_index)?.recharge,
            ActionOption::SpecialAction {
                special_action_index,
            } => self.special_action(special_action_index)?.recharge,
            ActionOption::Spell { .. } | ActionOption::Trait { .. } | ActionOption::Improvised => {
                None
            }
        }
    }

    pub fn spellcasting(&self) -> Option<&Spellcasting> {
        self.stat_block.spellcasting.as_ref()
    }

    pub fn spell(&self, spell_index: usize) -> Option<&Spell> {
        self.spellcasting()?.spells.get(spell_index)
    }

    pub fn lowest_casting_level_of(&self, spell: &Spell) -> Option<u32> {
        self.castable_levels_of(spell).first().copied()
    }

    pub fn castable_levels_of(&self, spell: &Spell) -> Vec<u32> {
        if spell.is_cantrip() {
            return vec![spell.level];
        }

        let mut castable_levels: Vec<u32> = Vec::new();
        if let Some(innate_casting) = self.innate_casting_of(spell)
            && self.can_pay(innate_casting.resource_cost.as_ref())
        {
            castable_levels.push(innate_casting.casting_level);
        }
        for casting_level in spell.level..=Spell::HIGHEST_LEVEL {
            if self.spell_slots.count_at(casting_level) > 0
                && !castable_levels.contains(&casting_level)
            {
                castable_levels.push(casting_level);
            }
        }
        castable_levels
    }

    fn innate_casting_of(&self, spell: &Spell) -> Option<&InnateCasting> {
        self.spellcasting()?.innate_casting_of(&spell.id)
    }

    fn can_pay(&self, resource_cost: Option<&ResourceCost>) -> bool {
        match resource_cost {
            Some(resource_cost) => {
                self.resource_count(&resource_cost.resource) >= resource_cost.amount
            }
            None => true,
        }
    }

    pub fn spell_slots(&self) -> &SpellSlots {
        &self.spell_slots
    }

    pub fn concentration(&self) -> Option<Concentration> {
        self.concentration
    }

    pub fn active_effects(&self) -> &ActiveEffects {
        &self.active_effects
    }

    pub fn spell_attack_bonus(&self, spellcasting: &Spellcasting) -> i64 {
        spellcasting.attack_bonus(
            &self.stat_block.ability_scores,
            self.stat_block.proficiency_bonus,
        )
    }

    pub fn spell_difficulty_class(&self, spellcasting: &Spellcasting) -> u32 {
        spellcasting.difficulty_class(
            &self.stat_block.ability_scores,
            self.stat_block.proficiency_bonus,
        )
    }

    pub fn expended_action_options(&self) -> &[ActionOption] {
        &self.expended_action_options
    }

    pub fn has_expended(&self, action_option: ActionOption) -> bool {
        self.expended_action_options.contains(&action_option)
    }

    pub fn has_trait(&self, creature_trait: CreatureTrait) -> bool {
        self.stat_block.traits.contains(&creature_trait)
    }

    pub fn has_used_trait_this_turn(&self, creature_trait: &CreatureTrait) -> bool {
        self.traits_used_this_turn.contains(creature_trait)
    }

    pub fn resource_count(&self, resource: &str) -> u32 {
        match self.resource_counts_by_name.get(resource) {
            Some(count) => *count,
            None => 0,
        }
    }

    pub fn resource_counts_by_name(&self) -> &BTreeMap<String, u32> {
        &self.resource_counts_by_name
    }

    pub fn is_regeneration_stopped(&self) -> bool {
        self.is_regeneration_stopped
    }

    pub fn lowest_critical_roll_with(&self, action_option: ActionOption) -> u32 {
        if let ActionOption::Attack { .. } = action_option {
            for creature_trait in &self.stat_block.traits {
                if let CreatureTrait::ImprovedCritical { lowest_roll } = creature_trait {
                    return *lowest_roll;
                }
            }
        }
        AttackOutcome::USUAL_LOWEST_CRITICAL_ROLL
    }

    pub fn is_down(&self) -> bool {
        self.life_state.is_down()
    }

    pub fn can_act(&self) -> bool {
        !self.is_down() && !self.conditions.is_incapacitated()
    }

    pub fn can_move(&self, ruleset: &dyn Ruleset) -> bool {
        !self.is_down() && self.speed_in_feet(ruleset) > 0
    }

    pub fn can_see(&self, other_combatant: &Combatant, ruleset: &dyn Ruleset) -> bool {
        self.has_in_view(other_combatant) && !other_combatant.is_hidden_from(self, ruleset)
    }

    pub fn has_in_view(&self, other_combatant: &Combatant) -> bool {
        self.has_sight()
            && !other_combatant.conditions.has(Condition::Invisible)
            && !other_combatant.is_heavily_obscured()
    }

    pub fn escape_from_effect(&self, condition: Condition) -> Option<(EffectSource, AbilityCheck)> {
        for active_effect in self.active_effects.all() {
            if let Some(escape_check) = active_effect.escape_check()
                && active_effect.imposed_conditions().contains(&condition)
            {
                return Some((active_effect.source(), escape_check));
            }
        }
        None
    }

    pub fn can_try_to_escape(&self, active_condition: &ActiveCondition) -> bool {
        active_condition.ending().has_escape_check()
            || self
                .escape_from_effect(active_condition.condition())
                .is_some()
    }

    pub fn has_sight(&self) -> bool {
        !self.conditions.has(Condition::Blinded) && !self.is_heavily_obscured()
    }

    pub fn is_heavily_obscured(&self) -> bool {
        self.active_effects
            .has_any(|effect: &LastingEffect| *effect == LastingEffect::HeavilyObscured)
    }

    pub fn can_speak_spells(&self) -> bool {
        !self
            .active_effects
            .has_any(|effect: &LastingEffect| *effect == LastingEffect::NoVerbalSpells)
    }

    pub fn is_hidden_from(&self, observer: &Combatant, ruleset: &dyn Ruleset) -> bool {
        match self.hiding_stealth_total {
            Some(stealth_total) => ruleset.is_fooled_by_stealth(observer, stealth_total),
            None => false,
        }
    }

    pub fn hiding_stealth_total(&self) -> Option<i64> {
        self.hiding_stealth_total
    }

    pub fn is_dodging(&self) -> bool {
        self.is_dodging
    }

    pub fn help_target_id(&self) -> Option<CombatantID> {
        self.help_target_id
    }

    pub fn readied_action(&self) -> Option<&ReadiedAction> {
        self.readied_action.as_ref()
    }

    pub fn has_used_reaction(&self) -> bool {
        self.has_used_reaction
    }

    pub fn can_take_reaction(&self) -> bool {
        self.can_act()
            && !self.has_used_reaction
            && !self
                .active_effects
                .has_any(|effect: &LastingEffect| *effect == LastingEffect::NoReactions)
    }

    pub fn bonus_action_options(&self) -> Vec<BasicAction> {
        let mut bonus_action_options: Vec<BasicAction> = Vec::new();
        for basic_action in BasicAction::ALL {
            if self.can_take_as_bonus_action(basic_action) {
                bonus_action_options.push(basic_action);
            }
        }
        bonus_action_options
    }

    pub fn can_take_as_bonus_action(&self, basic_action: BasicAction) -> bool {
        self.stat_block.bonus_action_options.contains(&basic_action)
            || self.active_effects.has_bonus_action_option(basic_action)
    }

    pub fn melee_attacks_losing_reach(
        &self,
        distance_before_in_feet: u32,
        distance_after_in_feet: u32,
    ) -> Vec<usize> {
        let mut attack_indices: Vec<usize> = Vec::new();
        for (attack_index, attack) in self.stat_block.attacks.iter().enumerate() {
            if !self.has_expended(ActionOption::Attack { attack_index })
                && attack.cost == AttackCost::Action
                && attack
                    .range
                    .is_leaving_melee_reach(distance_before_in_feet, distance_after_in_feet)
            {
                attack_indices.push(attack_index);
            }
        }
        attack_indices
    }

    pub fn occupies_part_of(&self, space: OccupiedSpace, battlefield: &dyn Battlefield) -> bool {
        self.life_state != LifeState::Dead && battlefield.is_overlapping(self.space(), space)
    }

    pub fn can_move_through_space_of(&self, occupant: &Combatant, ruleset: &dyn Ruleset) -> bool {
        let size: CreatureSize = self.stat_block.size;
        let occupant_size: CreatureSize = occupant.stat_block.size;
        occupant.side_id == self.side_id
            || size.steps_apart(occupant_size) >= Combatant::SIZE_STEPS_TO_MOVE_THROUGH
            || !occupant.is_hindering_movement(ruleset)
            || (ruleset.can_move_through_incapacitated_enemies() && !occupant.can_act())
    }

    pub fn is_slowed_by_space_of(&self, occupant: &Combatant, ruleset: &dyn Ruleset) -> bool {
        occupant.is_hindering_movement(ruleset)
            && (occupant.side_id != self.side_id || ruleset.is_ally_space_difficult_terrain())
    }

    fn is_hindering_movement(&self, ruleset: &dyn Ruleset) -> bool {
        self.stat_block.size != CreatureSize::Tiny
            || ruleset.is_movement_hindered_by_tiny_creatures()
    }

    pub fn life_state_after_damage(&self, amount: u32, is_critical_hit: bool) -> LifeState {
        if amount == 0 {
            return self.life_state;
        }

        match self.life_state {
            LifeState::Dead => LifeState::Dead,
            LifeState::Alive => {
                let lasting_damage: u32 = self.hit_points.damage_beyond_temporary(amount);
                if lasting_damage < self.hit_points.current() {
                    return LifeState::Alive;
                }

                let damage_beyond_zero: u32 = lasting_damage - self.hit_points.current();
                if damage_beyond_zero >= self.hit_points.maximum()
                    || !self.stat_block.can_make_death_saving_throws
                {
                    return LifeState::Dead;
                }

                LifeState::BARELY_DYING
            }
            LifeState::Dying { .. } | LifeState::Stable => {
                if amount >= self.hit_points.maximum() {
                    return LifeState::Dead;
                }

                self.life_state
                    .after_damage_at_zero_hit_points(is_critical_hit)
            }
        }
    }

    pub fn life_state_at_zero_hit_points(&self) -> LifeState {
        if self.stat_block.can_make_death_saving_throws {
            return LifeState::BARELY_DYING;
        }
        LifeState::Dead
    }

    pub fn life_state_after_healing(&self, amount: u32) -> LifeState {
        if amount == 0 || self.life_state == LifeState::Dead {
            return self.life_state;
        }

        LifeState::Alive
    }

    pub(crate) fn adjust(&mut self, adjustment: &CombatantAdjustment) {
        match adjustment {
            CombatantAdjustment::HitPoints { current } => self.set_current_hit_points(*current),
            CombatantAdjustment::MaximumHitPoints { maximum } => {
                self.stat_block.maximum_hit_points = *maximum;
                self.set_maximum_hit_points(*maximum);
            }
            CombatantAdjustment::TemporaryHitPoints { amount } => {
                self.set_temporary_hit_points(*amount);
            }
            CombatantAdjustment::SpellSlots { slot_level, count } => {
                self.set_spell_slot_count(*slot_level, *count);
            }
            CombatantAdjustment::Resource { resource, count } => {
                self.set_resource_count(resource, *count);
            }
            CombatantAdjustment::ActionOption {
                action_option,
                is_ready: true,
            } => self.regain(*action_option),
            CombatantAdjustment::ActionOption {
                action_option,
                is_ready: false,
            } => self.expend(*action_option),
            CombatantAdjustment::Reaction { is_available } => {
                self.has_used_reaction = !is_available;
            }
            CombatantAdjustment::Name { name } => self.stat_block.name = name.trim().to_string(),
            CombatantAdjustment::Side { side_id } => self.side_id = *side_id,
            CombatantAdjustment::ArmorClass { armor_class } => {
                self.stat_block.armor_class = *armor_class;
            }
            CombatantAdjustment::Speed { in_feet } => self.stat_block.set_usual_speed(*in_feet),
            CombatantAdjustment::Size { size } => self.stat_block.size = *size,
            CombatantAdjustment::Action { .. }
            | CombatantAdjustment::BonusAction { .. }
            | CombatantAdjustment::Movement { .. } => {}
        }
    }

    pub(crate) fn restore(&mut self) {
        self.hit_points = HitPoints::new(self.stat_block.maximum_hit_points);
        self.life_state = LifeState::Alive;
        self.spell_slots = self.stat_block.all_spell_slots();
        self.resource_counts_by_name = self.stat_block.all_resource_counts();
        self.expended_action_options.clear();
        self.has_used_reaction = false;
        self.is_regeneration_stopped = false;
        self.conditions.set_exhaustion(Exhaustion::default());
    }

    pub(crate) fn set_current_hit_points(&mut self, current_hit_points: u32) {
        self.hit_points = self.hit_points.with_current(current_hit_points);
    }

    pub(crate) fn set_temporary_hit_points(&mut self, temporary_hit_points: u32) {
        self.hit_points = self.hit_points.with_temporary(temporary_hit_points);
    }

    pub(crate) fn set_resource_count(&mut self, resource: &str, count: u32) {
        self.resource_counts_by_name
            .insert(resource.to_string(), count);
    }

    pub(crate) fn mark_trait_used(&mut self, creature_trait: CreatureTrait) {
        self.traits_used_this_turn.push(creature_trait);
    }

    pub(crate) fn forget_traits_used_this_turn(&mut self) {
        self.traits_used_this_turn.clear();
    }

    pub(crate) fn stop_regeneration_after(&mut self, damage_parts: &[DamagePart]) {
        for creature_trait in &self.stat_block.traits {
            if let CreatureTrait::Regeneration { stopped_by, .. } = creature_trait {
                for damage_type in stopped_by {
                    if DamagePart::includes_any(damage_parts, *damage_type) {
                        self.is_regeneration_stopped = true;
                    }
                }
            }
        }
    }

    pub(crate) fn allow_regeneration(&mut self) {
        self.is_regeneration_stopped = false;
    }

    pub(crate) fn set_maximum_hit_points(&mut self, maximum_hit_points: u32) {
        self.hit_points = self.hit_points.with_maximum(maximum_hit_points);
    }

    pub(crate) fn add_condition(&mut self, active_condition: ActiveCondition) {
        self.conditions.add(active_condition);
    }

    pub(crate) fn remove_condition(&mut self, condition: Condition) {
        self.conditions.remove_apart_from_effects(condition);
    }

    pub(crate) fn remember_spell_targets(
        &mut self,
        source: EffectSource,
        target_ids: &[CombatantID],
    ) {
        self.active_effects.remember_targets(source, target_ids);
    }

    pub(crate) fn start_effect(&mut self, active_effect: ActiveEffect) {
        for condition in active_effect.imposed_conditions() {
            self.conditions.add(ActiveCondition::new(
                condition,
                ConditionEnding::WithEffect {
                    source: active_effect.source(),
                },
            ));
        }
        self.active_effects.add(active_effect);
    }

    pub(crate) fn end_effect(&mut self, source: EffectSource) {
        self.conditions.remove_imposed_by(source);
        self.active_effects.remove(source);
    }

    pub(crate) fn set_concentration(&mut self, concentration: Option<Concentration>) {
        self.concentration = concentration;
    }

    pub(crate) fn set_binding_hit_points(&mut self, condition: Condition, hit_points: u32) {
        self.conditions
            .set_binding_hit_points(condition, hit_points);
    }

    pub(crate) fn expend(&mut self, action_option: ActionOption) {
        if !self.has_expended(action_option) {
            self.expended_action_options.push(action_option);
        }
    }

    pub(crate) fn regain(&mut self, action_option: ActionOption) {
        self.expended_action_options
            .retain(|expended_option: &ActionOption| *expended_option != action_option);
    }

    pub(crate) fn set_spell_slot_count(&mut self, slot_level: u32, count: u32) {
        self.spell_slots.set_count_at(slot_level, count);
    }

    pub(crate) fn set_exhaustion(&mut self, exhaustion: Exhaustion) {
        self.conditions.set_exhaustion(exhaustion);
    }

    pub(crate) fn set_is_dodging(&mut self, is_dodging: bool) {
        self.is_dodging = is_dodging;
    }

    pub(crate) fn set_hiding_stealth_total(&mut self, hiding_stealth_total: Option<i64>) {
        self.hiding_stealth_total = hiding_stealth_total;
    }

    pub(crate) fn set_help_target_id(&mut self, help_target_id: Option<CombatantID>) {
        self.help_target_id = help_target_id;
    }

    pub(crate) fn set_readied_action(&mut self, readied_action: Option<ReadiedAction>) {
        self.readied_action = readied_action;
    }

    pub(crate) fn set_life_state(&mut self, life_state: LifeState) {
        self.life_state = life_state;
        if life_state == LifeState::Dead {
            self.hit_points = self.hit_points.with_current(0);
        }
    }

    pub(crate) fn leave(&mut self) {
        self.life_state = LifeState::Dead;
        self.has_left = true;
    }

    pub(crate) fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    pub(crate) fn set_has_used_reaction(&mut self, has_used_reaction: bool) {
        self.has_used_reaction = has_used_reaction;
    }

    pub(crate) fn set_attack_bonus(&mut self, attack_index: usize, attack_bonus: AttackBonus) {
        if let Some(attack) = self.stat_block.attacks.get_mut(attack_index) {
            attack.attack_bonus = attack_bonus;
        }
    }
}
