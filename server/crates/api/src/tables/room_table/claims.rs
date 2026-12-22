use rules::combatants::{Combatant, CombatantID};

use crate::accounts::UserID;
use crate::rooms::{RoomMember, RoomRole};
use crate::tables::{
    ClaimRequest, ClaimSubject, CombatantController, CreatureReference, LoadedCreature, RoomTable,
    TableChange, TableProblem, TableSettings,
};

impl RoomTable {
    const MAXIMUM_CLAIMS_PER_USER: usize = 5;

    pub(super) fn creature_of_claim(
        user_id: UserID,
        subject: ClaimSubject,
    ) -> Option<CreatureReference> {
        match subject {
            ClaimSubject::Combatant { .. } => None,
            ClaimSubject::Character { character_id } => Some(CreatureReference::Character {
                owner_id: user_id,
                character_id,
            }),
        }
    }

    pub(super) fn find_claim(&self, claim_id: u32) -> Option<&ClaimRequest> {
        self.settings
            .claim_requests
            .iter()
            .find(|claim_request: &&ClaimRequest| claim_request.claim_id == claim_id)
    }

    pub(super) fn request_claim(
        &mut self,
        member: &RoomMember,
        subject: ClaimSubject,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        if member.role != RoomRole::Player {
            return Err(TableProblem::OnlyPlayer);
        }
        if !self.settings.is_claiming_enabled {
            return Err(TableProblem::ClaimingDisabled);
        }

        let subject_name: String = match subject {
            ClaimSubject::Combatant { combatant_id } => self.require_claimable(combatant_id)?,
            ClaimSubject::Character { .. } => self.require_loaded(loaded_creature)?.stat_block.name,
        };
        let mut claim_count: usize = 0;
        for claim_request in &self.settings.claim_requests {
            if claim_request.user_id == member.user_id {
                claim_count += 1;
                if claim_request.subject == subject {
                    return Err(TableProblem::AlreadyClaimed { name: subject_name });
                }
            }
        }
        if claim_count >= RoomTable::MAXIMUM_CLAIMS_PER_USER {
            return Err(TableProblem::TooManyClaims);
        }

        self.settings.claim_requests.push(ClaimRequest {
            claim_id: self.settings.next_claim_id,
            user_id: member.user_id,
            subject,
            subject_name,
        });
        self.settings.next_claim_id += 1;
        Ok(vec![TableChange::SettingsChanged])
    }

    pub(super) fn withdraw_claim(
        &mut self,
        member: &RoomMember,
        claim_id: u32,
    ) -> Result<Vec<TableChange>, TableProblem> {
        match self.find_claim(claim_id) {
            Some(claim_request) if claim_request.user_id == member.user_id => {
                self.forget_claim(claim_id);
                Ok(vec![TableChange::SettingsChanged])
            }
            _ => Err(TableProblem::UnknownClaim),
        }
    }

    pub(super) fn answer_claim(
        &mut self,
        claim_id: u32,
        is_approved: bool,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        let claim_request: ClaimRequest = self
            .find_claim(claim_id)
            .cloned()
            .ok_or(TableProblem::UnknownClaim)?;
        if !is_approved {
            self.forget_claim(claim_id);
            return Ok(vec![TableChange::SettingsChanged]);
        }

        let controller: CombatantController = CombatantController::Player {
            user_id: claim_request.user_id,
        };
        let changes: Vec<TableChange> = match claim_request.subject {
            ClaimSubject::Combatant { combatant_id } => {
                self.require_claimable(combatant_id)?;
                let changes: Vec<TableChange> = self.set_controller(combatant_id, controller)?;
                self.settings
                    .claim_requests
                    .retain(|other_request: &ClaimRequest| {
                        other_request.subject != claim_request.subject
                    });
                changes
            }
            ClaimSubject::Character { .. } => self.add_creature(
                loaded_creature,
                TableSettings::party_side_id(),
                None,
                controller,
            )?,
        };
        self.forget_claim(claim_id);
        Ok(changes)
    }

    pub(super) fn release_combatant(
        &mut self,
        member: &RoomMember,
        combatant_id: CombatantID,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_control(member, combatant_id)?;
        self.set_controller(combatant_id, CombatantController::DungeonMaster)
    }

    fn require_claimable(&self, combatant_id: CombatantID) -> Result<String, TableProblem> {
        self.require_combatant(combatant_id)?;
        let combatant: &Combatant = self
            .battle
            .combatant(combatant_id)
            .ok_or(TableProblem::UnknownCombatant)?;
        if self.settings.is_concealed(combatant_id) {
            return Err(TableProblem::UnknownCombatant);
        }
        if self.settings.controller_of(combatant_id).is_player() {
            return Err(TableProblem::AlreadyControlled {
                name: combatant.name().to_string(),
            });
        }
        Ok(combatant.name().to_string())
    }

    fn forget_claim(&mut self, claim_id: u32) {
        self.settings
            .claim_requests
            .retain(|claim_request: &ClaimRequest| claim_request.claim_id != claim_id);
    }
}
