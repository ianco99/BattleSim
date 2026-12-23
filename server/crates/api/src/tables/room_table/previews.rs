use rules::combatants::CombatantID;

use crate::accounts::UserID;
use crate::rooms::RoomMember;
use crate::tables::{Audience, Preview, PreviewRequest, RoomTable, TableProblem};

impl RoomTable {
    pub fn preview(
        &self,
        user_id: UserID,
        preview_request: &PreviewRequest,
    ) -> Result<Preview, TableProblem> {
        let member: &RoomMember = self.member(user_id).ok_or(TableProblem::NotAMember)?;
        self.require_control(member, preview_request.combatant_id())?;

        let mut preview: Preview = Preview::default();
        let outcome = match preview_request {
            PreviewRequest::Move {
                combatant_id,
                waypoints,
            } => self
                .battle
                .plan_move(*combatant_id, waypoints)
                .map(|planned_move| {
                    preview.movement_cost_in_feet = Some(planned_move.movement_cost_in_feet());
                }),
            PreviewRequest::SpecialAction {
                combatant_id,
                special_action_index,
                aim,
            } => self
                .battle
                .plan_special_action(*combatant_id, *special_action_index, aim)
                .map(|planned_special_action| {
                    preview.target_ids = planned_special_action.target_ids;
                }),
            PreviewRequest::Spell {
                combatant_id,
                spell_index,
                casting_level,
                aim,
            } => self
                .battle
                .plan_spell(*combatant_id, *spell_index, *casting_level, aim)
                .map(|planned_spell| {
                    preview.target_ids = planned_spell.target_ids;
                }),
            PreviewRequest::MoveArea {
                combatant_id,
                area_id,
                aim,
            } => self
                .battle
                .plan_area_move(*combatant_id, *area_id, aim)
                .map(|planned_area_move| {
                    preview.target_ids = planned_area_move.target_ids;
                }),
        };

        let audience: Audience = Audience::of(member);
        if let Err(violation) = outcome {
            preview.problem = Some(self.explain(&violation, audience).to_string());
        }
        if audience == Audience::Players {
            preview
                .target_ids
                .retain(|target_id: &CombatantID| !self.settings.is_concealed(*target_id));
        }
        Ok(preview)
    }
}
