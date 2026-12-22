use crate::conditions::ConditionKind;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavingThrowThreat {
    pub is_magical: bool,
    pub conditions: Vec<ConditionKind>,
}
