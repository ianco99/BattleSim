use rules::combat::Battle;
use rules::effects::EffectSource;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ActiveEffectView {
    pub name: String,
    pub source: EffectSource,
}

impl ActiveEffectView {
    pub fn create(source: EffectSource, battle: &Battle) -> ActiveEffectView {
        ActiveEffectView {
            name: battle
                .action_option_name(source.combatant_id, source.action_option)
                .to_string(),
            source,
        }
    }
}
