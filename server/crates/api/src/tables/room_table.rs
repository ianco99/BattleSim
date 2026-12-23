mod battle_requests;
mod claims;
mod drawing;
mod previews;
mod views;

use std::collections::BTreeSet;
use std::sync::Arc;

use rules::combat::{Battle, BattleEvent, BattlePhase, RuleViolation};
use rules::combatants::CombatantID;
use rules::dice::DiceRoller;
use rules::rulesets::Edition;
use tactics::AutomaticPlayer;
use tactics::simulation::BattleSource;

use crate::accounts::UserID;
use crate::compendium::Compendium;
use crate::rooms::{RoomInformation, RoomMember, RoomRole};
use crate::simulations::BattleSnapshot;
use crate::tables::{
    Audience, BattleLog, CombatantController, CombatantNames, CreatureReference, LoadedCreature,
    LogEntry, Stroke, TableChange, TableProblem, TableRequest, TableSettings,
};

pub struct RoomTable {
    room: RoomInformation,
    compendium: Arc<Compendium>,
    members: Vec<RoomMember>,
    connected_user_ids: BTreeSet<UserID>,
    settings: TableSettings,
    battle: Battle,
    battle_log: BattleLog,
    strokes: Vec<Stroke>,
    automatic_player: AutomaticPlayer,
}

impl RoomTable {
    pub fn new(
        room: RoomInformation,
        compendium: Arc<Compendium>,
        members: Vec<RoomMember>,
        settings: TableSettings,
        strokes: Vec<Stroke>,
    ) -> RoomTable {
        let battle: Battle = RoomTable::create_battle(room.edition, &settings);
        RoomTable {
            room,
            compendium,
            members,
            connected_user_ids: BTreeSet::new(),
            settings,
            battle,
            battle_log: BattleLog::new(rand::random()),
            strokes,
            automatic_player: AutomaticPlayer::default(),
        }
    }

    pub fn repeat(&mut self, event: BattleEvent, step_number: u32, is_concealed: bool) {
        self.battle.repeat(event.clone());
        let combatant_names: CombatantNames = CombatantNames::of(&self.battle);
        self.battle_log.add(LogEntry::create(
            &event,
            &self.battle,
            &combatant_names,
            step_number,
            is_concealed,
        ));
    }

    pub fn battle(&self) -> &Battle {
        &self.battle
    }

    pub fn battle_log(&self) -> &BattleLog {
        &self.battle_log
    }

    pub fn settings(&self) -> &TableSettings {
        &self.settings
    }

    pub fn take_snapshot(&self) -> Result<BattleSnapshot, TableProblem> {
        let snapshot: BattleSnapshot = BattleSnapshot {
            edition: self.room.edition,
            battlefield: self.settings.battlefield,
            events: self.battle.event_log().to_vec(),
        };
        match self.battle.phase() {
            BattlePhase::Setup => {
                let mut first_battle: Battle =
                    snapshot.create_battle(DiceRoller::seeded(rand::random()));
                if let Err(violation) = first_battle.start() {
                    return Err(self.explain(&violation, Audience::DungeonMaster));
                }
                Ok(snapshot)
            }
            BattlePhase::InProgress => Ok(snapshot),
            BattlePhase::Ended { .. } => Err(TableProblem::BattleOver),
        }
    }

    pub fn strokes(&self) -> &[Stroke] {
        &self.strokes
    }

    pub fn member(&self, user_id: UserID) -> Option<&RoomMember> {
        self.members
            .iter()
            .find(|member: &&RoomMember| member.user_id == user_id)
    }

    pub fn set_connected_users(&mut self, connected_user_ids: BTreeSet<UserID>) {
        self.connected_user_ids = connected_user_ids;
    }

    pub fn set_members(&mut self, members: Vec<RoomMember>) -> Vec<TableChange> {
        self.members = members;
        let mut player_ids: BTreeSet<UserID> = BTreeSet::new();
        for member in &self.members {
            if member.role == RoomRole::Player {
                player_ids.insert(member.user_id);
            }
        }

        let previous_settings: TableSettings = self.settings.clone();
        for record in self.settings.records_by_combatant_id.values_mut() {
            if let CombatantController::Player { user_id } = record.controller
                && !player_ids.contains(&user_id)
            {
                record.controller = CombatantController::DungeonMaster;
            }
        }
        self.settings
            .claim_requests
            .retain(|claim_request| player_ids.contains(&claim_request.user_id));
        if self.settings == previous_settings {
            return Vec::new();
        }
        vec![TableChange::SettingsChanged]
    }

    pub fn creature_needed_for(
        &self,
        user_id: UserID,
        request: &TableRequest,
    ) -> Option<CreatureReference> {
        match request {
            TableRequest::AddCharacter { character_id, .. } => Some(CreatureReference::Character {
                owner_id: user_id,
                character_id: *character_id,
            }),
            TableRequest::AddHomebrewMonsters {
                homebrew_monster_id,
                ..
            } => Some(CreatureReference::HomebrewMonster {
                owner_id: user_id,
                homebrew_monster_id: *homebrew_monster_id,
            }),
            TableRequest::RequestClaim { subject } => {
                RoomTable::creature_of_claim(user_id, *subject)
            }
            TableRequest::AnswerClaim {
                claim_id,
                is_approved: true,
            } => {
                let claim_request = self.find_claim(*claim_id)?;
                RoomTable::creature_of_claim(claim_request.user_id, claim_request.subject)
            }
            _ => None,
        }
    }

    pub fn handle(
        &mut self,
        user_id: UserID,
        request: TableRequest,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        let member: RoomMember = self
            .member(user_id)
            .cloned()
            .ok_or(TableProblem::NotAMember)?;
        match request {
            TableRequest::SubmitIntent { intent } => self.submit_intent(&member, intent),
            TableRequest::RequestClaim { subject } => {
                self.request_claim(&member, subject, loaded_creature)
            }
            TableRequest::WithdrawClaim { claim_id } => self.withdraw_claim(&member, claim_id),
            TableRequest::ReleaseCombatant { combatant_id } => {
                self.release_combatant(&member, combatant_id)
            }
            _ if !member.is_dungeon_master() => Err(TableProblem::OnlyDungeonMaster),
            _ => self.handle_dungeon_master_request(&member, request, loaded_creature),
        }
    }

    fn handle_dungeon_master_request(
        &mut self,
        member: &RoomMember,
        request: TableRequest,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        match request {
            TableRequest::CommandBattle { command } => self.command_battle(command),
            TableRequest::StartBattle => self.start_battle(),
            TableRequest::RestartBattle {
                are_combatants_kept,
            } => self.restart_battle(are_combatants_kept),
            TableRequest::RewindSteps { step_count } => self.rewind(step_count),
            TableRequest::AddMonsters {
                monster_id,
                count,
                side_id,
                position,
                is_automatic,
                is_concealed,
            } => {
                let monster: LoadedCreature = self.find_monster(&monster_id)?;
                let controller: CombatantController = CombatantController::of_monster(is_automatic);
                self.add_copies(monster, count, side_id, position, controller, is_concealed)
            }
            TableRequest::AddHomebrewMonsters {
                count,
                side_id,
                position,
                is_automatic,
                is_concealed,
                ..
            } => {
                let monster: LoadedCreature = self.require_loaded(loaded_creature)?;
                let controller: CombatantController = CombatantController::of_monster(is_automatic);
                self.add_copies(monster, count, side_id, position, controller, is_concealed)
            }
            TableRequest::AddCharacter {
                side_id, position, ..
            } => self.add_creature(
                loaded_creature,
                side_id,
                position,
                CombatantController::DungeonMaster,
            ),
            TableRequest::SetController {
                combatant_id,
                controller,
            } => self.set_controller(combatant_id, controller),
            TableRequest::SetConcealed {
                combatant_id,
                is_concealed,
            } => {
                self.require_combatant(combatant_id)?;
                self.settings.record_mut(combatant_id).is_concealed = is_concealed;
                Ok(vec![TableChange::SettingsChanged])
            }
            TableRequest::SetClaiming { is_enabled } => {
                self.settings.is_claiming_enabled = is_enabled;
                Ok(vec![TableChange::SettingsChanged])
            }
            TableRequest::AnswerClaim {
                claim_id,
                is_approved,
            } => self.answer_claim(claim_id, is_approved, loaded_creature),
            TableRequest::SetHitPointsVisible { is_visible } => {
                self.settings.are_hit_points_visible = is_visible;
                Ok(vec![TableChange::SettingsChanged])
            }
            TableRequest::SetAutomaticPlayPaused { is_paused } => {
                self.settings.is_automatic_play_paused = is_paused;
                Ok(vec![TableChange::SettingsChanged])
            }
            TableRequest::SetBattlefield { battlefield } => self.set_battlefield(battlefield),
            TableRequest::PlaceMap { map_placement } => {
                map_placement.check()?;
                self.settings.map_placement = Some(map_placement);
                Ok(vec![TableChange::SettingsChanged])
            }
            TableRequest::RemoveMap => {
                self.settings.map_placement = None;
                Ok(vec![TableChange::SettingsChanged])
            }
            TableRequest::DrawStroke { shape } => self.draw_stroke(shape),
            TableRequest::EraseStrokes { stroke_ids } => self.erase_strokes(stroke_ids),
            TableRequest::ClearStrokes => {
                self.strokes.clear();
                Ok(vec![TableChange::StrokesCleared])
            }
            TableRequest::SubmitIntent { .. }
            | TableRequest::RequestClaim { .. }
            | TableRequest::WithdrawClaim { .. }
            | TableRequest::ReleaseCombatant { .. } => self.handle(member.user_id, request, None),
        }
    }

    pub fn next_automatic_combatant_id(&self) -> Option<CombatantID> {
        if self.settings.is_automatic_play_paused {
            return None;
        }
        self.battle
            .awaited_combatant_ids()
            .into_iter()
            .find(|combatant_id: &CombatantID| {
                self.settings.controller_of(*combatant_id) == CombatantController::Automatic
            })
    }

    pub fn play_automatic_step(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        let combatant_id: CombatantID = match self.next_automatic_combatant_id() {
            Some(combatant_id) => combatant_id,
            None => return Ok(Vec::new()),
        };
        match self.automatic_player.act(&mut self.battle, combatant_id) {
            Ok(_) => Ok(vec![self.record_step()]),
            Err(violation) => {
                self.settings.is_automatic_play_paused = true;
                Err(self.explain(&violation, Audience::DungeonMaster))
            }
        }
    }

    fn record_step(&mut self) -> TableChange {
        let step_number: u32 = self.battle_log.last_step_number() + 1;
        let first_event_index: usize = self.battle_log.entries().len();
        let combatant_names: CombatantNames = CombatantNames::of(&self.battle);
        for event in &self.battle.event_log()[first_event_index..] {
            let mut is_concealed: bool = false;
            for combatant_id in event.involved_combatant_ids() {
                is_concealed = is_concealed || self.settings.is_concealed(combatant_id);
            }
            self.battle_log.add(LogEntry::create(
                event,
                &self.battle,
                &combatant_names,
                step_number,
                is_concealed,
            ));
        }
        TableChange::StepRecorded { first_event_index }
    }

    fn require_control(
        &self,
        member: &RoomMember,
        combatant_id: CombatantID,
    ) -> Result<(), TableProblem> {
        let is_controlled_by_member: bool = self.settings.controller_of(combatant_id)
            == CombatantController::Player {
                user_id: member.user_id,
            };
        if member.is_dungeon_master() || is_controlled_by_member {
            return Ok(());
        }
        let combatant_names: CombatantNames =
            CombatantNames::known_to(&self.battle, &self.settings, Audience::of(member));
        Err(TableProblem::NotInControl {
            combatant_name: combatant_names.fill_in(&format!("combatant {combatant_id}")),
        })
    }

    fn require_combatant(&self, combatant_id: CombatantID) -> Result<(), TableProblem> {
        match self.battle.combatant(combatant_id) {
            Some(combatant) if !combatant.has_left() => Ok(()),
            _ => Err(TableProblem::UnknownCombatant),
        }
    }

    fn explain(&self, violation: &RuleViolation, audience: Audience) -> TableProblem {
        let combatant_names: CombatantNames =
            CombatantNames::known_to(&self.battle, &self.settings, audience);
        TableProblem::RuleBroken {
            message: combatant_names.fill_in(&violation.to_string()),
        }
    }

    fn create_battle(edition: Edition, settings: &TableSettings) -> Battle {
        Battle::new(
            edition.create_ruleset(),
            settings.battlefield.create_battlefield(),
            DiceRoller::seeded(rand::random()),
        )
    }

    fn rebuild_battle(&mut self, event_count: usize) {
        self.battle = Battle::replay(
            self.room.edition.create_ruleset(),
            self.settings.battlefield.create_battlefield(),
            DiceRoller::seeded(rand::random()),
            &self.battle.event_log()[..event_count],
        );
        self.automatic_player = AutomaticPlayer::default();
    }
}
