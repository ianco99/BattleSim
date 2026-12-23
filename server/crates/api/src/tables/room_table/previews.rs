use rules::combat::{Battle, RuleViolation};
use rules::combatants::CombatantID;

use crate::accounts::UserID;
use crate::rooms::RoomMember;
use crate::tables::{Audience, Preview, PreviewRequest, RoomTable, TableProblem};

impl RoomTable {
    pub fn preview(
        &mut self,
        user_id: UserID,
        preview_request: &PreviewRequest,
        is_free: bool,
    ) -> Result<Preview, TableProblem> {
        let member: RoomMember = self
            .member(user_id)
            .cloned()
            .ok_or(TableProblem::NotAMember)?;
        let audience: Audience = Audience::of(&member);
        if audience == Audience::Players {
            self.require_open_curtain()?;
        }
        let combatant_id: Option<CombatantID> = preview_request.combatant_id();
        if let Some(combatant_id) = combatant_id {
            self.require_control(&member, combatant_id)?;
        }

        let outcome: Result<Preview, RuleViolation> = match combatant_id {
            Some(combatant_id) if is_free && member.is_dungeon_master() => {
                self.battle.plan_freely(combatant_id, |battle: &Battle| {
                    RoomTable::plan(battle, preview_request)
                })
            }
            _ => RoomTable::plan(&self.battle, preview_request),
        };
        let mut preview: Preview = match outcome {
            Ok(preview) => preview,
            Err(violation) => Preview {
                problem: Some(self.explain(&violation, audience).to_string()),
                ..Preview::default()
            },
        };
        if audience == Audience::Players {
            preview
                .target_ids
                .retain(|target_id: &CombatantID| !self.settings.is_concealed(*target_id));
        }
        Ok(preview)
    }

    fn plan(battle: &Battle, preview_request: &PreviewRequest) -> Result<Preview, RuleViolation> {
        let mut preview: Preview = Preview::default();
        match preview_request {
            PreviewRequest::Move {
                combatant_id,
                waypoints,
            } => {
                preview.movement_cost_in_feet = Some(
                    battle
                        .plan_move(*combatant_id, waypoints)?
                        .movement_cost_in_feet(),
                );
            }
            PreviewRequest::SpecialAction {
                combatant_id,
                special_action_index,
                aim,
            } => {
                preview.target_ids = battle
                    .plan_special_action(*combatant_id, *special_action_index, aim)?
                    .target_ids;
            }
            PreviewRequest::Spell {
                combatant_id,
                spell_index,
                casting_level,
                aim,
            } => {
                preview.target_ids = battle
                    .plan_spell(*combatant_id, *spell_index, *casting_level, aim)?
                    .target_ids;
            }
            PreviewRequest::SpellRepeat {
                combatant_id,
                spell_index,
                aim,
            } => {
                preview.target_ids = battle
                    .plan_spell_repeat(*combatant_id, *spell_index, aim)?
                    .target_ids;
            }
            PreviewRequest::MoveArea {
                combatant_id,
                area_id,
                aim,
            } => {
                preview.target_ids = battle
                    .plan_area_move(*combatant_id, *area_id, aim)?
                    .target_ids;
            }
            PreviewRequest::Template { shape, placement } => {
                preview.target_ids = battle.combatant_ids_covered_by(*shape, *placement);
            }
        }
        Ok(preview)
    }
}
