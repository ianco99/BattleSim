use rules::actions::{ActionTargeting, Recharge, SpecialActionCost, SpecialActionDefinition};
use rules::combatants::StatBlock;
use rules::effects::Effect;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SpecialActionSheet {
    pub special_action_index: usize,
    pub name: String,
    pub cost: String,
    pub targeting: ActionTargeting,
    pub range_in_feet: u32,
    pub effects: String,
    pub recharge: Option<String>,
    pub resource: Option<String>,
    pub resource_amount: u32,
    pub manual_effect: Option<String>,
}

impl SpecialActionSheet {
    pub fn all_of(stat_block: &StatBlock) -> Vec<SpecialActionSheet> {
        let mut special_action_sheets: Vec<SpecialActionSheet> = Vec::new();
        for (special_action_index, special_action) in stat_block.special_actions.iter().enumerate()
        {
            special_action_sheets.push(SpecialActionSheet::create(
                special_action_index,
                special_action,
            ));
        }
        special_action_sheets
    }

    fn create(
        special_action_index: usize,
        special_action: &SpecialActionDefinition,
    ) -> SpecialActionSheet {
        let (resource, resource_amount): (Option<String>, u32) = match &special_action.resource_cost
        {
            Some(resource_cost) => (Some(resource_cost.resource.clone()), resource_cost.amount),
            None => (None, 0),
        };
        SpecialActionSheet {
            special_action_index,
            name: special_action.name.clone(),
            cost: String::from(match special_action.cost {
                SpecialActionCost::Action => "action",
                SpecialActionCost::BonusAction => "bonus action",
                SpecialActionCost::Free => "free",
                SpecialActionCost::Legendary => "legendary action",
                SpecialActionCost::PartOfMultiattack { .. } => "part of the multiattack",
            }),
            targeting: special_action.targeting,
            range_in_feet: special_action.range_in_feet,
            effects: if special_action.targeting == ActionTargeting::Space {
                String::from("teleports to a free space")
            } else {
                Effect::describe_all(&special_action.all_effects())
            },
            recharge: special_action
                .recharge
                .map(|recharge: Recharge| recharge.to_string()),
            resource,
            resource_amount,
            manual_effect: special_action.manual_effect.clone(),
        }
    }
}
