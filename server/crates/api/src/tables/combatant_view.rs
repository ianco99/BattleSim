use rules::actions::{ActionOption, BasicAction, ReadiedAction};
use rules::battlefields::Position;
use rules::combat::Battle;
use rules::combatants::{Combatant, CombatantID, CreatureSize, HitPoints, LifeState, SideID};
use rules::conditions::{ActiveCondition, Condition, ConditionEnding};
use rules::spells::SpellSlots;
use serde::Serialize;
use ts_rs::TS;

use crate::tables::{
    ActiveEffectView, Audience, CombatantController, CombatantNames, RepeatableSpellView,
    TableSettings,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HealthView {
    Exact {
        current: u32,
        maximum: u32,
        temporary: u32,
    },
    Unharmed,
    Wounded,
    Bloodied,
    NearlyDown,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ConditionView {
    pub condition: Condition,
    pub description: String,
    pub ending: String,
    pub binding_name: Option<String>,
    pub has_escape_check: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RemainingResource {
    pub name: String,
    pub count: u32,
    pub maximum: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PrivateView {
    pub armor_class: u32,
    pub speed_in_feet: u32,
    pub spell_slots: Vec<u32>,
    pub maximum_spell_slots: Vec<u32>,
    pub castable_levels_of_each_spell: Vec<Vec<u32>>,
    pub repeatable_spells: Vec<RepeatableSpellView>,
    pub bonus_action_options: Vec<BasicAction>,
    pub resources: Vec<RemainingResource>,
    pub expended_options: Vec<ActionOption>,
    pub concentration: Option<String>,
    pub readied_action: Option<ReadiedAction>,
    pub exhaustion_level: u32,
    pub has_used_reaction: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CombatantView {
    pub id: CombatantID,
    pub name: String,
    pub side_id: SideID,
    pub size: CreatureSize,
    pub space_side_in_feet: u32,
    pub position: Position,
    pub life_state: LifeState,
    pub health: HealthView,
    pub controller: CombatantController,
    pub is_concealed: bool,
    pub is_hiding: bool,
    pub is_dodging: bool,
    pub conditions: Vec<ConditionView>,
    pub active_effects: Vec<ActiveEffectView>,
    pub initiative_total: Option<i64>,
    pub private: Option<PrivateView>,
}

impl HealthView {
    const QUARTERS: u32 = 4;
    const HALVES: u32 = 2;

    fn create(hit_points: HitPoints, is_exact: bool) -> HealthView {
        let current: u32 = hit_points.current();
        let maximum: u32 = hit_points.maximum();
        if is_exact {
            return HealthView::Exact {
                current,
                maximum,
                temporary: hit_points.temporary(),
            };
        }
        if current == 0 {
            HealthView::Down
        } else if current * HealthView::QUARTERS <= maximum {
            HealthView::NearlyDown
        } else if current * HealthView::HALVES <= maximum {
            HealthView::Bloodied
        } else if current < maximum {
            HealthView::Wounded
        } else {
            HealthView::Unharmed
        }
    }
}

impl ConditionView {
    fn create(
        active_condition: &ActiveCondition,
        combatant: &Combatant,
        combatant_names: &CombatantNames,
    ) -> ConditionView {
        let condition: Condition = active_condition.condition();
        let ending: &ConditionEnding = active_condition.ending();
        ConditionView {
            condition,
            description: combatant_names.fill_in(&condition.to_string()),
            ending: combatant_names.fill_in(&ending.to_string()),
            binding_name: ending.binding().map(|binding| binding.name.clone()),
            has_escape_check: combatant.can_try_to_escape(active_condition),
        }
    }
}

impl PrivateView {
    const HIGHEST_SLOT_LEVEL: u32 = 9;

    fn create(combatant: &Combatant, battle: &Battle) -> PrivateView {
        let all_spell_slots: SpellSlots = combatant.stat_block().all_spell_slots();
        let mut spell_slots: Vec<u32> = Vec::new();
        let mut maximum_spell_slots: Vec<u32> = Vec::new();
        for slot_level in 1..=PrivateView::HIGHEST_SLOT_LEVEL {
            spell_slots.push(combatant.spell_slots().count_at(slot_level));
            maximum_spell_slots.push(all_spell_slots.count_at(slot_level));
        }
        let mut castable_levels_of_each_spell: Vec<Vec<u32>> = Vec::new();
        if let Some(spellcasting) = combatant.spellcasting() {
            for spell in &spellcasting.spells {
                castable_levels_of_each_spell.push(combatant.castable_levels_of(spell));
            }
        }
        let mut resources: Vec<RemainingResource> = Vec::new();
        for resource in &combatant.stat_block().resources {
            resources.push(RemainingResource {
                name: resource.name.clone(),
                count: combatant.resource_count(&resource.name),
                maximum: resource.maximum,
            });
        }
        PrivateView {
            armor_class: combatant.armor_class(),
            speed_in_feet: combatant.speed_in_feet(battle.ruleset()),
            spell_slots,
            maximum_spell_slots,
            castable_levels_of_each_spell,
            repeatable_spells: RepeatableSpellView::all_of(combatant, battle),
            bonus_action_options: combatant.bonus_action_options(),
            resources,
            expended_options: combatant.expended_action_options().to_vec(),
            concentration: combatant
                .concentration()
                .and_then(|concentration| combatant.spell(concentration.spell_index))
                .map(|spell| spell.name.clone()),
            readied_action: combatant.readied_action().cloned(),
            exhaustion_level: combatant.conditions().exhaustion().level(),
            has_used_reaction: combatant.has_used_reaction(),
        }
    }
}

impl CombatantView {
    pub fn create(
        combatant: &Combatant,
        battle: &Battle,
        settings: &TableSettings,
        audience: Audience,
        combatant_names: &CombatantNames,
    ) -> CombatantView {
        let controller: CombatantController = settings.controller_of(combatant.id());
        let is_open_to_audience: bool = CombatantView::is_open_to(combatant, settings, audience);

        let mut conditions: Vec<ConditionView> = Vec::new();
        for active_condition in combatant.conditions().all() {
            conditions.push(ConditionView::create(
                active_condition,
                combatant,
                combatant_names,
            ));
        }
        let mut active_effects: Vec<ActiveEffectView> = Vec::new();
        for active_effect in combatant.active_effects().all() {
            let active_effect_view: ActiveEffectView =
                ActiveEffectView::create(active_effect.source(), battle);
            if !active_effects.contains(&active_effect_view) {
                active_effects.push(active_effect_view);
            }
        }

        CombatantView {
            id: combatant.id(),
            name: combatant.name().to_string(),
            side_id: combatant.side_id(),
            size: combatant.stat_block().size,
            space_side_in_feet: combatant.space().side_in_feet(),
            position: combatant.position(),
            life_state: combatant.life_state(),
            health: HealthView::create(
                combatant.hit_points(),
                is_open_to_audience || settings.are_hit_points_visible,
            ),
            controller,
            is_concealed: settings.is_concealed(combatant.id()),
            is_hiding: combatant.hiding_stealth_total().is_some(),
            is_dodging: combatant.is_dodging(),
            conditions,
            active_effects,
            initiative_total: battle.initiative_total(combatant.id()),
            private: is_open_to_audience.then(|| PrivateView::create(combatant, battle)),
        }
    }

    pub fn is_open_to(combatant: &Combatant, settings: &TableSettings, audience: Audience) -> bool {
        audience == Audience::DungeonMaster
            || combatant.side_id() == TableSettings::party_side_id()
            || settings.controller_of(combatant.id()).is_player()
    }
}
