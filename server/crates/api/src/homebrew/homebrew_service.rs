use std::sync::Arc;

use content::ContentLibrary;
use content::monsters::MonsterDefinition;
use content::stat_block_text::{StatBlockReader, StatBlockReading};
use rules::rulesets::Edition;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::ApiError;
use crate::accounts::UserID;
use crate::compendium::{Compendium, MonsterSummary};
use crate::homebrew::{
    HomebrewLimits, HomebrewMonsterDraft, HomebrewMonsterID, HomebrewMonsterPreview,
    HomebrewMonsterSummary, HomebrewMonsterView, HomebrewProblem, StatBlockTextDraft,
    StatBlockTextView,
};
use crate::sheets::StatBlockSheet;
use crate::tables::{CombatantFeature, LoadedCreature};

pub struct HomebrewService {
    database: PgPool,
    compendium: Arc<Compendium>,
    stat_block_reader: StatBlockReader,
}

#[derive(sqlx::FromRow)]
struct StoredHomebrewMonster {
    id: HomebrewMonsterID,
    edition: String,
    definition: Json<MonsterDefinition>,
}

impl HomebrewService {
    const MAXIMUM_MONSTERS_PER_USER: i64 = 100;
    const LONGEST_NAME: usize = 60;
    const LONGEST_TEXT: usize = 20_000;
    const DEFINITION_ID: &str = "homebrew";

    pub fn new(
        database: PgPool,
        compendium: Arc<Compendium>,
        stat_block_reader: StatBlockReader,
    ) -> HomebrewService {
        HomebrewService {
            database,
            compendium,
            stat_block_reader,
        }
    }

    pub fn preview(&self, mut draft: HomebrewMonsterDraft) -> HomebrewMonsterPreview {
        if let Err(problem) = self.prepare(&mut draft) {
            return HomebrewMonsterPreview {
                problem: Some(problem.to_string()),
                ..HomebrewMonsterPreview::default()
            };
        }
        let library: &ContentLibrary = self.compendium.library(draft.edition);
        HomebrewMonsterPreview {
            sheet: Some(StatBlockSheet::create(
                &draft.definition.create_stat_block(library),
            )),
            manual_features: draft.definition.manual_features,
            problem: None,
        }
    }

    pub fn read_text(&self, draft: &StatBlockTextDraft) -> Result<StatBlockTextView, ApiError> {
        if draft.text.len() > HomebrewService::LONGEST_TEXT {
            return Err(ApiError::invalid_input(format!(
                "A stat block holds at most {} characters",
                HomebrewService::LONGEST_TEXT
            )));
        }
        let library: &ContentLibrary = self.compendium.library(draft.edition);
        let reading: StatBlockReading = self.stat_block_reader.read(&draft.text, library);
        Ok(StatBlockTextView {
            definition: reading.monster,
            missing_parts: reading.missing_parts,
        })
    }

    pub async fn load_creature(
        &self,
        owner_id: UserID,
        homebrew_monster_id: HomebrewMonsterID,
    ) -> Result<LoadedCreature, ApiError> {
        let monster: HomebrewMonsterView = self.find(owner_id, homebrew_monster_id).await?;
        let library: &ContentLibrary = self.compendium.library(monster.edition);
        HomebrewService::check(library, &monster.definition).map_err(ApiError::invalid_input)?;
        Ok(LoadedCreature {
            edition: monster.edition,
            stat_block: monster.definition.create_stat_block(library),
            features: CombatantFeature::of_monster(&monster.definition),
        })
    }

    pub async fn list(&self, owner_id: UserID) -> Result<Vec<HomebrewMonsterSummary>, ApiError> {
        let stored_monsters: Vec<StoredHomebrewMonster> =
            sqlx::query_as::<_, StoredHomebrewMonster>(
                "SELECT id, edition, definition FROM homebrew_monsters
                 WHERE owner_id = $1 ORDER BY name",
            )
            .bind(owner_id)
            .fetch_all(&self.database)
            .await?;

        let mut summaries: Vec<HomebrewMonsterSummary> = Vec::new();
        for stored_monster in stored_monsters {
            let monster: HomebrewMonsterView = HomebrewService::read(stored_monster)?;
            summaries.push(HomebrewMonsterSummary {
                id: monster.id,
                edition: monster.edition,
                monster: MonsterSummary::create(&monster.definition),
            });
        }
        Ok(summaries)
    }

    pub async fn find(
        &self,
        owner_id: UserID,
        homebrew_monster_id: HomebrewMonsterID,
    ) -> Result<HomebrewMonsterView, ApiError> {
        let stored_monster: StoredHomebrewMonster = sqlx::query_as::<_, StoredHomebrewMonster>(
            "SELECT id, edition, definition FROM homebrew_monsters WHERE id = $1 AND owner_id = $2",
        )
        .bind(homebrew_monster_id)
        .bind(owner_id)
        .fetch_optional(&self.database)
        .await?
        .ok_or_else(|| HomebrewService::missing(homebrew_monster_id))?;
        HomebrewService::read(stored_monster)
    }

    pub async fn create(
        &self,
        owner_id: UserID,
        mut draft: HomebrewMonsterDraft,
    ) -> Result<HomebrewMonsterView, ApiError> {
        self.prepare(&mut draft).map_err(ApiError::invalid_input)?;
        let monster_count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM homebrew_monsters WHERE owner_id = $1")
                .bind(owner_id)
                .fetch_one(&self.database)
                .await?;
        if monster_count >= HomebrewService::MAXIMUM_MONSTERS_PER_USER {
            return Err(ApiError::Conflict {
                message: format!(
                    "An account holds at most {} homebrew monsters",
                    HomebrewService::MAXIMUM_MONSTERS_PER_USER
                ),
            });
        }

        let stored_monster: StoredHomebrewMonster = sqlx::query_as::<_, StoredHomebrewMonster>(
            "INSERT INTO homebrew_monsters (owner_id, edition, name, definition)
             VALUES ($1, $2, $3, $4)
             RETURNING id, edition, definition",
        )
        .bind(owner_id)
        .bind(draft.edition.id())
        .bind(&draft.definition.display_name)
        .bind(Json(&draft.definition))
        .fetch_one(&self.database)
        .await?;
        HomebrewService::read(stored_monster)
    }

    pub async fn update(
        &self,
        owner_id: UserID,
        homebrew_monster_id: HomebrewMonsterID,
        mut draft: HomebrewMonsterDraft,
    ) -> Result<HomebrewMonsterView, ApiError> {
        self.prepare(&mut draft).map_err(ApiError::invalid_input)?;
        let stored_monster: StoredHomebrewMonster = sqlx::query_as::<_, StoredHomebrewMonster>(
            "UPDATE homebrew_monsters
             SET edition = $3, name = $4, definition = $5, updated_at = now()
             WHERE id = $1 AND owner_id = $2
             RETURNING id, edition, definition",
        )
        .bind(homebrew_monster_id)
        .bind(owner_id)
        .bind(draft.edition.id())
        .bind(&draft.definition.display_name)
        .bind(Json(&draft.definition))
        .fetch_optional(&self.database)
        .await?
        .ok_or_else(|| HomebrewService::missing(homebrew_monster_id))?;
        HomebrewService::read(stored_monster)
    }

    pub async fn delete(
        &self,
        owner_id: UserID,
        homebrew_monster_id: HomebrewMonsterID,
    ) -> Result<(), ApiError> {
        let deleted_count: u64 =
            sqlx::query("DELETE FROM homebrew_monsters WHERE id = $1 AND owner_id = $2")
                .bind(homebrew_monster_id)
                .bind(owner_id)
                .execute(&self.database)
                .await?
                .rows_affected();
        if deleted_count == 0 {
            return Err(HomebrewService::missing(homebrew_monster_id));
        }
        Ok(())
    }

    fn prepare(&self, draft: &mut HomebrewMonsterDraft) -> Result<(), HomebrewProblem> {
        draft.definition.id = HomebrewService::DEFINITION_ID.to_string();
        draft.definition.display_name = draft.definition.display_name.trim().to_string();
        HomebrewService::check(self.compendium.library(draft.edition), &draft.definition)
    }

    fn check(
        library: &ContentLibrary,
        definition: &MonsterDefinition,
    ) -> Result<(), HomebrewProblem> {
        if definition.display_name.chars().count() > HomebrewService::LONGEST_NAME {
            return Err(HomebrewProblem::NameTooLong {
                maximum_length: HomebrewService::LONGEST_NAME,
            });
        }
        HomebrewLimits::check(definition)?;
        library.check_monster(definition)?;
        Ok(())
    }

    fn read(stored_monster: StoredHomebrewMonster) -> Result<HomebrewMonsterView, ApiError> {
        Ok(HomebrewMonsterView {
            id: stored_monster.id,
            edition: stored_monster
                .edition
                .parse::<Edition>()
                .map_err(ApiError::internal)?,
            definition: stored_monster.definition.0,
        })
    }

    fn missing(homebrew_monster_id: HomebrewMonsterID) -> ApiError {
        ApiError::not_found(format!(
            "There is no homebrew monster {homebrew_monster_id}"
        ))
    }
}
