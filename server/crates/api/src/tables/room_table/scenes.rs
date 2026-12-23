use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use rules::areas::AreaID;
use rules::battlefields::Position;
use rules::combat::{DungeonMasterCommand, RuleViolation};
use rules::combatants::{Combatant, CombatantID, CreatureSize};

use crate::tables::{
    Audience, AwayCombatantView, BattlefieldSettings, FreeSpaceFinder, RoomTable, Scene, SceneView,
    TableChange, TableProblem,
};

impl RoomTable {
    const MAXIMUM_SCENES: usize = 20;

    pub(super) fn add_scene(
        &mut self,
        name: &str,
        battlefield: BattlefieldSettings,
    ) -> Result<Vec<TableChange>, TableProblem> {
        battlefield.check()?;
        let name: String = Scene::read_name(name)?;
        if self.scenes.len() + 1 >= RoomTable::MAXIMUM_SCENES {
            return Err(TableProblem::TooManyScenes {
                maximum_count: RoomTable::MAXIMUM_SCENES,
            });
        }
        self.scenes.push(Arc::new(Scene::empty(
            self.settings.next_scene_id,
            name,
            battlefield,
        )));
        self.settings.next_scene_id += 1;
        Ok(vec![
            TableChange::ScenesReplaced,
            TableChange::SettingsChanged,
        ])
    }

    pub(super) fn rename_scene(
        &mut self,
        scene_id: u32,
        name: &str,
    ) -> Result<Vec<TableChange>, TableProblem> {
        let name: String = Scene::read_name(name)?;
        if scene_id == self.settings.scene_id {
            self.settings.scene_name = name;
            return Ok(vec![TableChange::SettingsChanged]);
        }

        let scene_index: usize = self.require_scene(scene_id)?;
        let mut scene: Scene = self.scenes[scene_index].as_ref().clone();
        scene.name = name;
        self.scenes[scene_index] = Arc::new(scene);
        Ok(vec![
            TableChange::ScenesReplaced,
            TableChange::SettingsChanged,
        ])
    }

    pub(super) fn remove_scene(&mut self, scene_id: u32) -> Result<Vec<TableChange>, TableProblem> {
        if scene_id == self.settings.scene_id {
            return Err(TableProblem::SceneOnTheTable);
        }
        let scene_index: usize = self.require_scene(scene_id)?;
        self.scenes.remove(scene_index);
        Ok(vec![
            TableChange::ScenesReplaced,
            TableChange::SettingsChanged,
        ])
    }

    pub(super) fn set_curtain(&mut self, is_drawn: bool) -> Vec<TableChange> {
        if self.settings.is_curtain_drawn == is_drawn {
            return Vec::new();
        }
        self.settings.is_curtain_drawn = is_drawn;
        vec![TableChange::CurtainMoved, TableChange::SettingsChanged]
    }

    pub(super) fn switch_scene(
        &mut self,
        scene_id: u32,
        companion_ids: &[CombatantID],
        is_curtain_drawn: bool,
    ) -> Result<Vec<TableChange>, TableProblem> {
        self.require_nothing_pending()?;
        let scene_index: usize = self.require_scene(scene_id)?;
        for companion_id in companion_ids {
            self.require_combatant(*companion_id)?;
        }

        let mut changes: Vec<TableChange> = self.set_curtain(is_curtain_drawn);
        self.end_fixed_areas()?;
        let waiting_combatant_ids: BTreeSet<CombatantID> =
            self.send_away_all_apart_from(companion_ids)?;
        let next_scene: Scene = self.scenes.remove(scene_index).as_ref().clone();
        self.scenes.push(Arc::new(Scene {
            scene_id: self.settings.scene_id,
            name: self.settings.scene_name.clone(),
            battlefield: self.settings.battlefield,
            map_placement: self.settings.map_placement.take(),
            strokes: std::mem::take(&mut self.strokes),
            waiting_combatant_ids,
        }));

        self.settings.scene_id = next_scene.scene_id;
        self.settings.scene_name = next_scene.name;
        self.settings.battlefield = next_scene.battlefield;
        self.settings.map_placement = next_scene.map_placement;
        self.strokes = next_scene.strokes;
        self.rebuild_battle(self.battle.event_log().len());
        self.bring_back_waiting(&next_scene.waiting_combatant_ids, companion_ids)?;
        self.gather_companions(companion_ids)?;

        if self.battle.event_log().len() > self.battle_log.entries().len() {
            changes.push(self.record_step(false));
        }
        changes.extend([
            TableChange::StrokesReplaced,
            TableChange::ScenesReplaced,
            TableChange::SettingsChanged,
        ]);
        Ok(changes)
    }

    pub(super) fn bring_back(
        &mut self,
        combatant_ids: &[CombatantID],
        position: Option<Position>,
    ) -> Result<Vec<TableChange>, TableProblem> {
        for combatant_id in combatant_ids {
            let away_combatant: &Combatant = self
                .battle
                .away_combatant(*combatant_id)
                .ok_or(TableProblem::UnknownCombatant)?;
            let size: CreatureSize = away_combatant.stat_block().size;
            let free_space_finder: FreeSpaceFinder<'_> =
                FreeSpaceFinder::new(&self.battle, &self.settings);
            let is_from_another_scene: bool = self.waiting_scene_name(*combatant_id).is_some();
            let free_positions: Vec<Position> = if position.is_none() && is_from_another_scene {
                free_space_finder.find_starting_spots(away_combatant.side_id(), &[], &[size])
            } else {
                let wanted_position: Position =
                    position.unwrap_or_else(|| away_combatant.position());
                free_space_finder.find_near(wanted_position, &[], &[size])
            };
            self.bring_back_to(*combatant_id, free_positions.first().copied())?;
        }
        if combatant_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut changes: Vec<TableChange> = vec![self.record_step(false)];
        if self.forget_waiting(combatant_ids) {
            changes.push(TableChange::ScenesReplaced);
        }
        Ok(changes)
    }

    pub(super) fn scene_views(&self) -> Vec<SceneView> {
        let mut scene_views: Vec<SceneView> = vec![SceneView {
            scene_id: self.settings.scene_id,
            name: self.settings.scene_name.clone(),
            is_current: true,
            waiting_combatant_count: 0,
        }];
        for scene in &self.scenes {
            scene_views.push(SceneView {
                scene_id: scene.scene_id,
                name: scene.name.clone(),
                is_current: false,
                waiting_combatant_count: scene.waiting_combatant_ids.len(),
            });
        }
        scene_views.sort_by_key(|scene_view: &SceneView| scene_view.scene_id);
        scene_views
    }

    pub(super) fn away_combatant_views(&self) -> Vec<AwayCombatantView> {
        let mut away_combatant_views: Vec<AwayCombatantView> = Vec::new();
        for combatant in self.battle.away_combatants() {
            away_combatant_views.push(AwayCombatantView {
                id: combatant.id(),
                name: combatant.name().to_string(),
                side_id: combatant.side_id(),
                scene_name: self.waiting_scene_name(combatant.id()).map(str::to_string),
            });
        }
        away_combatant_views
    }

    pub(super) fn forget_waiting(&mut self, combatant_ids: &[CombatantID]) -> bool {
        let mut is_any_forgotten: bool = false;
        for scene in &mut self.scenes {
            for combatant_id in combatant_ids {
                if scene.waiting_combatant_ids.contains(combatant_id) {
                    Arc::make_mut(scene)
                        .waiting_combatant_ids
                        .remove(combatant_id);
                    is_any_forgotten = true;
                }
            }
        }
        is_any_forgotten
    }

    pub(super) fn replace_waiting(
        &mut self,
        waiting_ids_by_previous_id: &BTreeMap<CombatantID, CombatantID>,
    ) {
        for scene in &mut self.scenes {
            let mut waiting_combatant_ids: BTreeSet<CombatantID> = BTreeSet::new();
            for previous_id in &scene.waiting_combatant_ids {
                if let Some(waiting_id) = waiting_ids_by_previous_id.get(previous_id) {
                    waiting_combatant_ids.insert(*waiting_id);
                }
            }
            Arc::make_mut(scene).waiting_combatant_ids = waiting_combatant_ids;
        }
    }

    fn waiting_scene_name(&self, combatant_id: CombatantID) -> Option<&str> {
        for scene in &self.scenes {
            if scene.waiting_combatant_ids.contains(&combatant_id) {
                return Some(&scene.name);
            }
        }
        None
    }

    fn require_scene(&self, scene_id: u32) -> Result<usize, TableProblem> {
        self.scenes
            .iter()
            .position(|scene: &Arc<Scene>| scene.scene_id == scene_id)
            .ok_or(TableProblem::UnknownScene)
    }

    fn end_fixed_areas(&mut self) -> Result<(), TableProblem> {
        let mut fixed_area_ids: Vec<AreaID> = Vec::new();
        for active_area in self.battle.active_areas() {
            if active_area.placement().source_space().is_none() {
                fixed_area_ids.push(active_area.id());
            }
        }
        for area_id in fixed_area_ids {
            self.command(DungeonMasterCommand::EndArea { area_id })?;
        }
        Ok(())
    }

    fn send_away_all_apart_from(
        &mut self,
        companion_ids: &[CombatantID],
    ) -> Result<BTreeSet<CombatantID>, TableProblem> {
        let mut waiting_combatant_ids: BTreeSet<CombatantID> = BTreeSet::new();
        for combatant in self.battle.combatants() {
            if !combatant.has_left() && !companion_ids.contains(&combatant.id()) {
                waiting_combatant_ids.insert(combatant.id());
            }
        }
        for combatant_id in &waiting_combatant_ids {
            self.command(DungeonMasterCommand::SendAway {
                combatant_id: *combatant_id,
            })?;
        }
        Ok(waiting_combatant_ids)
    }

    fn bring_back_waiting(
        &mut self,
        waiting_combatant_ids: &BTreeSet<CombatantID>,
        companion_ids: &[CombatantID],
    ) -> Result<(), TableProblem> {
        for combatant_id in waiting_combatant_ids {
            let (size, last_position): (CreatureSize, Position) =
                match self.battle.away_combatant(*combatant_id) {
                    Some(combatant) => (combatant.stat_block().size, combatant.position()),
                    None => continue,
                };
            let position: Option<Position> = if self
                .battle
                .battlefield()
                .check_space(size.space_at(last_position))
                .is_ok()
            {
                Some(last_position)
            } else {
                FreeSpaceFinder::new(&self.battle, &self.settings)
                    .find_near(last_position, companion_ids, &[size])
                    .first()
                    .copied()
            };
            self.bring_back_to(*combatant_id, position)?;
        }
        Ok(())
    }

    fn gather_companions(&mut self, companion_ids: &[CombatantID]) -> Result<(), TableProblem> {
        for (placed_count, companion_id) in companion_ids.iter().enumerate() {
            let companion: &Combatant = self
                .battle
                .combatant(*companion_id)
                .ok_or(TableProblem::UnknownCombatant)?;
            let position: Position = FreeSpaceFinder::new(&self.battle, &self.settings)
                .find_starting_spots(
                    companion.side_id(),
                    &companion_ids[placed_count..],
                    &[companion.stat_block().size],
                )
                .first()
                .copied()
                .ok_or(TableProblem::NoFreeSpace)?;
            self.command(DungeonMasterCommand::PlaceCombatant {
                combatant_id: *companion_id,
                position,
            })?;
        }
        Ok(())
    }

    fn bring_back_to(
        &mut self,
        combatant_id: CombatantID,
        position: Option<Position>,
    ) -> Result<(), TableProblem> {
        self.command(DungeonMasterCommand::BringBack {
            combatant_id,
            position: position.ok_or(TableProblem::NoFreeSpace)?,
        })
    }

    pub(super) fn command(&mut self, command: DungeonMasterCommand) -> Result<(), TableProblem> {
        self.battle
            .submit_dungeon_master_command(command)
            .map(|_| ())
            .map_err(|violation: RuleViolation| self.explain(&violation, Audience::DungeonMaster))
    }
}
