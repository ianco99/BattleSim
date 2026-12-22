use rules::actions::{
    ActionTargeting, Recharge, ResourceCost, SpecialActionCost, SpecialActionDefinition,
};
use rules::effects::{Effect, EffectDuration, EffectEndTrigger, LastingEffect};

pub struct SpecialActionBuilder {
    special_action: SpecialActionDefinition,
}

impl SpecialActionBuilder {
    pub fn new(name: &str) -> SpecialActionBuilder {
        SpecialActionBuilder {
            special_action: SpecialActionDefinition {
                name: String::from(name),
                cost: SpecialActionCost::Action,
                targeting: ActionTargeting::default(),
                range_in_feet: 5,
                recharge: None,
                resource_cost: None,
                spell_slot_level: None,
                effects: Vec::new(),
                lasting_effects: Vec::new(),
                duration: EffectDuration::Instantaneous,
                end_triggers: Vec::new(),
                manual_effect: None,
            },
        }
    }

    pub fn cost(mut self, cost: SpecialActionCost) -> SpecialActionBuilder {
        self.special_action.cost = cost;
        self
    }

    pub fn targeting(mut self, targeting: ActionTargeting) -> SpecialActionBuilder {
        self.special_action.targeting = targeting;
        self
    }

    pub fn on_oneself(self) -> SpecialActionBuilder {
        self.targeting(ActionTargeting::Oneself)
    }

    pub fn range(mut self, range_in_feet: u32) -> SpecialActionBuilder {
        self.special_action.range_in_feet = range_in_feet;
        self
    }

    pub fn recharge(mut self, lowest_roll: u32) -> SpecialActionBuilder {
        self.special_action.recharge = Some(Recharge { lowest_roll });
        self
    }

    pub fn spends(mut self, resource: &str, amount: u32) -> SpecialActionBuilder {
        self.special_action.resource_cost = Some(ResourceCost {
            resource: String::from(resource),
            amount,
        });
        self
    }

    pub fn spell_slot(mut self, slot_level: u32) -> SpecialActionBuilder {
        self.special_action.spell_slot_level = Some(slot_level);
        self
    }

    pub fn effect(mut self, effect: Effect) -> SpecialActionBuilder {
        self.special_action.effects.push(effect);
        self
    }

    pub fn lasting_effect(mut self, lasting_effect: LastingEffect) -> SpecialActionBuilder {
        self.special_action.lasting_effects.push(lasting_effect);
        self
    }

    pub fn duration(mut self, duration: EffectDuration) -> SpecialActionBuilder {
        self.special_action.duration = duration;
        self
    }

    pub fn end_trigger(mut self, end_trigger: EffectEndTrigger) -> SpecialActionBuilder {
        self.special_action.end_triggers.push(end_trigger);
        self
    }

    pub fn build(self) -> SpecialActionDefinition {
        self.special_action
    }
}
