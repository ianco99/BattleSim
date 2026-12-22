use rules::combat::BattleEvent;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LogKind {
    Round,
    Turn,
    Attack,
    Damage,
    Healing,
    Detail,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LogLine {
    pub sequence: usize,
    pub step_number: u32,
    pub kind: LogKind,
    pub text: String,
}

impl LogKind {
    pub fn of(event: &BattleEvent) -> LogKind {
        match event {
            BattleEvent::RoundStarted { .. } | BattleEvent::BattleEnded { .. } => LogKind::Round,
            BattleEvent::TurnStarted { .. } => LogKind::Turn,
            BattleEvent::AttackRolled { .. } => LogKind::Attack,
            BattleEvent::DamageDealt { .. } => LogKind::Damage,
            BattleEvent::HitPointsRestored { .. } => LogKind::Healing,
            _ => LogKind::Detail,
        }
    }
}
