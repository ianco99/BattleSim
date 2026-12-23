mod battle_requests;
mod claims;
mod drawing;
mod history;
mod lab_requests;
mod previews;
mod scenes;
mod views;

use std::collections::BTreeSet;
use std::sync::Arc;

use rules::combat::{Battle, BattleEvent, BattlePhase, RuleViolation};
use rules::combatants::{Combatant, CombatantID};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;
use tactics::AutomaticPlayer;
use tactics::simulation::BattleSource;

use crate::accounts::UserID;
use crate::compendium::Compendium;
use crate::rooms::{RoomInformation, RoomMember, RoomRole};
use crate::simulations::BattleSnapshot;
use crate::tables::{
    Audience, BattleLog, ClaimRequest, ClaimSubject, CombatantController, CombatantNames,
    CreatureReference, LoadedCreature, LogEntry, Scene, Stroke, TableChange, TableHistory,
    TableMoment, TableProblem, TableRequest, TableSettings,
};

pub struct RoomTable {
    room: RoomInformation,
    compendium: Arc<Compendium>,
    members: Vec<RoomMember>,
    connected_user_ids: BTreeSet<UserID>,
    settings: TableSettings,
    battle: Battle,
    battle_log: BattleLog,
    strokes: Vec<Arc<Stroke>>,
    scenes: Vec<Arc<Scene>>,
    history: TableHistory,
    automatic_player: AutomaticPlayer,
    is_saved_battle_unreadable: bool,
}

impl RoomTable {
    pub fn new(
        room: RoomInformation,
        compendium: Arc<Compendium>,
        members: Vec<RoomMember>,
        settings: TableSettings,
        strokes: Vec<Arc<Stroke>>,
        scenes: Vec<Arc<Scene>>,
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
            scenes,
            history: TableHistory::default(),
            automatic_player: AutomaticPlayer::default(),
            is_saved_battle_unreadable: false,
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

    pub fn strokes(&self) -> &[Arc<Stroke>] {
        &self.strokes
    }

    pub fn strokes_for(&self, audience: Audience) -> Vec<Stroke> {
        let mut shown_strokes: Vec<Stroke> = Vec::new();
        if audience == Audience::Players && self.settings.is_curtain_drawn {
            return shown_strokes;
        }
        for stroke in &self.strokes {
            shown_strokes.push(stroke.as_ref().clone());
        }
        shown_strokes
    }

    pub fn scenes(&self) -> &[Arc<Scene>] {
        &self.scenes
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
        if self.forget_missing_players() {
            return vec![TableChange::SettingsChanged];
        }
        Vec::new()
    }

    fn forget_missing_players(&mut self) -> bool {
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
        self.settings != previous_settings
    }

    fn forget_missing_combatants(&mut self) -> bool {
        let battle: &Battle = &self.battle;
        self.settings
            .records_by_combatant_id
            .retain(|combatant_id: &CombatantID, _| RoomTable::is_in(battle, *combatant_id));
        self.settings
            .claim_requests
            .retain(|claim_request: &ClaimRequest| match claim_request.subject {
                ClaimSubject::Combatant { combatant_id } => battle
                    .combatant(combatant_id)
                    .is_some_and(|combatant: &Combatant| !combatant.has_left()),
                ClaimSubject::Character { .. } => true,
            });

        let mut missing_ids: Vec<CombatantID> = Vec::new();
        for scene in &self.scenes {
            for combatant_id in &scene.waiting_combatant_ids {
                if self.battle.away_combatant(*combatant_id).is_none() {
                    missing_ids.push(*combatant_id);
                }
            }
        }
        self.forget_waiting(&missing_ids)
    }

    fn is_in(battle: &Battle, combatant_id: CombatantID) -> bool {
        battle.combatant(combatant_id).is_some() || battle.away_combatant(combatant_id).is_some()
    }

    fn pause_automatic_combatants(&mut self) {
        for record in self.settings.records_by_combatant_id.values() {
            if record.controller == CombatantController::Automatic {
                self.settings.is_automatic_play_paused = true;
                return;
            }
        }
        self.settings.is_automatic_play_paused = false;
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
            TableRequest::Undo | TableRequest::Redo if !member.is_dungeon_master() => {
                return Err(TableProblem::OnlyDungeonMaster);
            }
            TableRequest::Undo => return self.undo(),
            TableRequest::Redo => return self.redo(),
            _ => {}
        }

        let is_remembered: bool = request.is_remembered();
        let label: Option<&'static str> = request.label();
        let moment: TableMoment = self.take_moment(request.is_replacing_events());
        match self.perform(&member, request, loaded_creature) {
            Ok(changes) => {
                if is_remembered {
                    self.remember_since(moment, label);
                }
                Ok(changes)
            }
            Err(problem) => {
                self.return_to(moment);
                Err(problem)
            }
        }
    }

    fn perform(
        &mut self,
        member: &RoomMember,
        request: TableRequest,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        match request {
            TableRequest::SubmitIntent { intent } => self.submit_intent(member, intent),
            TableRequest::RollDice {
                label,
                dice,
                is_secret,
            } => self.roll_dice(member, &label, dice, is_secret),
            TableRequest::MoveToken {
                combatant_id,
                position,
            } => self.move_token(member, combatant_id, position),
            TableRequest::RequestClaim { subject } => {
                self.request_claim(member, subject, loaded_creature)
            }
            TableRequest::WithdrawClaim { claim_id } => self.withdraw_claim(member, claim_id),
            TableRequest::ReleaseCombatant { combatant_id } => {
                self.release_combatant(member, combatant_id)
            }
            _ if !member.is_dungeon_master() => Err(TableProblem::OnlyDungeonMaster),
            _ => self.perform_for_dungeon_master(request, loaded_creature),
        }
    }

    fn perform_for_dungeon_master(
        &mut self,
        request: TableRequest,
        loaded_creature: Option<LoadedCreature>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        match request {
            TableRequest::CommandBattle { command } => self.command_battle(command),
            TableRequest::StartBattle => self.start_battle(),
            TableRequest::RestartBattle {
                are_combatants_kept,
            } => self.restart_battle(are_combatants_kept),
            TableRequest::GoBackToStep { step_number } => self.go_back_to_step(step_number),
            TableRequest::CommandBattleTogether {
                commands,
                is_secret,
            } => self.command_battle_together(commands, is_secret),
            TableRequest::DuplicateCombatant {
                combatant_id,
                count,
            } => self.duplicate_combatant(combatant_id, count),
            TableRequest::BringBackCombatants {
                combatant_ids,
                position,
            } => self.bring_back(&combatant_ids, position),
            TableRequest::AddScene { name, battlefield } => self.add_scene(&name, battlefield),
            TableRequest::RenameScene { scene_id, name } => self.rename_scene(scene_id, &name),
            TableRequest::RemoveScene { scene_id } => self.remove_scene(scene_id),
            TableRequest::SwitchScene {
                scene_id,
                companion_ids,
                is_curtain_drawn,
            } => self.switch_scene(scene_id, &companion_ids, is_curtain_drawn),
            TableRequest::SetCurtain { is_drawn } => Ok(self.set_curtain(is_drawn)),
            TableRequest::SetPlayersMoveFreely { is_enabled } => {
                self.settings.can_players_move_freely = is_enabled;
                Ok(vec![TableChange::SettingsChanged])
            }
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
                Ok(vec![TableChange::StrokesReplaced])
            }
            TableRequest::SubmitIntent { .. }
            | TableRequest::RollDice { .. }
            | TableRequest::MoveToken { .. }
            | TableRequest::Undo
            | TableRequest::Redo
            | TableRequest::RequestClaim { .. }
            | TableRequest::WithdrawClaim { .. }
            | TableRequest::ReleaseCombatant { .. } => Err(TableProblem::OnlyPlayer),
        }
    }

    pub fn next_automatic_combatant_id(&self) -> Option<CombatantID> {
        if self.settings.is_automatic_play_paused || self.battle.is_one_side_left() {
            return None;
        }
        self.battle
            .awaited_combatant_ids()
            .into_iter()
            .find(|combatant_id: &CombatantID| {
                self.settings.is_playing_automatically(*combatant_id)
                    || self
                        .automatic_player
                        .is_ending_turn_of(&self.battle, *combatant_id)
            })
    }

    pub fn play_automatic_step(&mut self) -> Result<Vec<TableChange>, TableProblem> {
        let combatant_id: CombatantID = match self.next_automatic_combatant_id() {
            Some(combatant_id) => combatant_id,
            None => return Ok(Vec::new()),
        };
        let moment: TableMoment = self.take_moment(false);
        let settings: &TableSettings = &self.settings;
        match self.automatic_player.act(
            &mut self.battle,
            combatant_id,
            &|combatant_id: CombatantID| settings.is_playing_automatically(combatant_id),
        ) {
            Ok(_) => {
                let step_recorded: TableChange = self.record_step(false);
                self.remember_since(moment, None);
                Ok(vec![step_recorded])
            }
            Err(violation) => {
                self.settings.is_automatic_play_paused = true;
                Err(self.explain(&violation, Audience::DungeonMaster))
            }
        }
    }

    fn record_step(&mut self, is_secret: bool) -> TableChange {
        let step_number: u32 = self.battle_log.last_step_number() + 1;
        let first_event_index: usize = self.battle_log.entries().len();
        let combatant_names: CombatantNames = CombatantNames::of(&self.battle);
        for event in &self.battle.event_log()[first_event_index..] {
            let mut is_concealed: bool = is_secret || self.settings.is_curtain_drawn;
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
