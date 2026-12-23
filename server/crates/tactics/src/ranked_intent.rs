use rules::combat::Intent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RankedIntent {
    pub value: i64,
    pub intent: Intent,
}

impl RankedIntent {
    pub fn worthwhile_by_preference(mut ranked_intents: Vec<RankedIntent>) -> Vec<Intent> {
        ranked_intents.sort_by_key(|ranked_intent: &RankedIntent| -ranked_intent.value);
        let mut intents: Vec<Intent> = Vec::new();
        for ranked_intent in ranked_intents {
            if ranked_intent.value > 0 {
                intents.push(ranked_intent.intent);
            }
        }
        intents
    }
}
