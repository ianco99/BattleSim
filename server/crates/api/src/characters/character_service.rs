use std::sync::Arc;

use content::ContentLibrary;
use content::characters::{
    CharacterAllowances, CharacterBuilder, CharacterChoices, CharacterProblem, CharacterSheet,
};
use rules::rulesets::Edition;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::ApiError;
use crate::accounts::UserID;
use crate::characters::{CharacterDraft, CharacterID, CharacterPreview, CharacterView};
use crate::compendium::Compendium;
use crate::tables::{CombatantFeature, LoadedCreature};

pub struct CharacterService {
    database: PgPool,
    compendium: Arc<Compendium>,
}

#[derive(sqlx::FromRow)]
struct StoredCharacter {
    id: CharacterID,
    edition: String,
    name: String,
    choices: Json<CharacterChoices>,
}

impl CharacterService {
    const MAXIMUM_CHARACTERS_PER_USER: i64 = 100;

    pub fn new(database: PgPool, compendium: Arc<Compendium>) -> CharacterService {
        CharacterService {
            database,
            compendium,
        }
    }

    pub fn preview(&self, draft: &CharacterDraft) -> Result<CharacterPreview, ApiError> {
        let library: &ContentLibrary = self.compendium.library(draft.edition);
        let builder: CharacterBuilder<'_> =
            CharacterBuilder::new(library, &draft.choices).map_err(ApiError::invalid_input)?;
        let allowances: CharacterAllowances =
            builder.allowances().map_err(ApiError::invalid_input)?;
        Ok(CharacterPreview::create(allowances, builder.build()))
    }

    pub fn build(
        &self,
        edition: Edition,
        choices: &CharacterChoices,
    ) -> Result<CharacterSheet, CharacterProblem> {
        CharacterBuilder::new(self.compendium.library(edition), choices)?.build()
    }

    pub async fn load_creature(
        &self,
        owner_id: UserID,
        character_id: CharacterID,
    ) -> Result<LoadedCreature, ApiError> {
        let character: CharacterView = self.find(owner_id, character_id).await?;
        let sheet: CharacterSheet = self
            .build(character.edition, &character.choices)
            .map_err(ApiError::invalid_input)?;
        Ok(LoadedCreature {
            edition: character.edition,
            stat_block: sheet.stat_block,
            features: CombatantFeature::of_character(&sheet.features),
        })
    }

    pub async fn list(&self, owner_id: UserID) -> Result<Vec<CharacterView>, ApiError> {
        let stored_characters: Vec<StoredCharacter> = sqlx::query_as::<_, StoredCharacter>(
            "SELECT id, edition, name, choices FROM characters WHERE owner_id = $1 ORDER BY name",
        )
        .bind(owner_id)
        .fetch_all(&self.database)
        .await?;

        let mut characters: Vec<CharacterView> = Vec::new();
        for stored_character in stored_characters {
            characters.push(CharacterService::read(stored_character)?);
        }
        Ok(characters)
    }

    pub async fn find(
        &self,
        owner_id: UserID,
        character_id: CharacterID,
    ) -> Result<CharacterView, ApiError> {
        let stored_character: StoredCharacter = sqlx::query_as::<_, StoredCharacter>(
            "SELECT id, edition, name, choices FROM characters WHERE id = $1 AND owner_id = $2",
        )
        .bind(character_id)
        .bind(owner_id)
        .fetch_optional(&self.database)
        .await?
        .ok_or_else(|| CharacterService::missing(character_id))?;
        CharacterService::read(stored_character)
    }

    pub async fn create(
        &self,
        owner_id: UserID,
        draft: CharacterDraft,
    ) -> Result<CharacterView, ApiError> {
        self.build(draft.edition, &draft.choices)
            .map_err(ApiError::invalid_input)?;
        let character_count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM characters WHERE owner_id = $1")
                .bind(owner_id)
                .fetch_one(&self.database)
                .await?;
        if character_count >= CharacterService::MAXIMUM_CHARACTERS_PER_USER {
            return Err(ApiError::Conflict {
                message: format!(
                    "An account holds at most {} characters",
                    CharacterService::MAXIMUM_CHARACTERS_PER_USER
                ),
            });
        }

        let stored_character: StoredCharacter = sqlx::query_as::<_, StoredCharacter>(
            "INSERT INTO characters (owner_id, edition, name, choices) VALUES ($1, $2, $3, $4)
             RETURNING id, edition, name, choices",
        )
        .bind(owner_id)
        .bind(draft.edition.id())
        .bind(draft.choices.name.trim())
        .bind(Json(&draft.choices))
        .fetch_one(&self.database)
        .await?;
        CharacterService::read(stored_character)
    }

    pub async fn update(
        &self,
        owner_id: UserID,
        character_id: CharacterID,
        draft: CharacterDraft,
    ) -> Result<CharacterView, ApiError> {
        self.build(draft.edition, &draft.choices)
            .map_err(ApiError::invalid_input)?;
        let stored_character: StoredCharacter = sqlx::query_as::<_, StoredCharacter>(
            "UPDATE characters SET edition = $3, name = $4, choices = $5, updated_at = now()
             WHERE id = $1 AND owner_id = $2
             RETURNING id, edition, name, choices",
        )
        .bind(character_id)
        .bind(owner_id)
        .bind(draft.edition.id())
        .bind(draft.choices.name.trim())
        .bind(Json(&draft.choices))
        .fetch_optional(&self.database)
        .await?
        .ok_or_else(|| CharacterService::missing(character_id))?;
        CharacterService::read(stored_character)
    }

    pub async fn delete(
        &self,
        owner_id: UserID,
        character_id: CharacterID,
    ) -> Result<(), ApiError> {
        let deleted_count: u64 =
            sqlx::query("DELETE FROM characters WHERE id = $1 AND owner_id = $2")
                .bind(character_id)
                .bind(owner_id)
                .execute(&self.database)
                .await?
                .rows_affected();
        if deleted_count == 0 {
            return Err(CharacterService::missing(character_id));
        }
        Ok(())
    }

    fn read(stored_character: StoredCharacter) -> Result<CharacterView, ApiError> {
        Ok(CharacterView {
            id: stored_character.id,
            edition: stored_character
                .edition
                .parse::<Edition>()
                .map_err(ApiError::internal)?,
            name: stored_character.name,
            choices: stored_character.choices.0,
        })
    }

    fn missing(character_id: CharacterID) -> ApiError {
        ApiError::not_found(format!("There is no character {character_id}"))
    }
}
