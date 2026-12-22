use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::accounts::AuthenticatedUser;
use crate::characters::{
    CharacterDraft, CharacterID, CharacterPreview, CharacterService, CharacterView,
};
use crate::{ApiError, ApplicationState, JsonBody};

pub struct CharacterRoutes;

impl CharacterRoutes {
    pub fn create() -> Router<ApplicationState> {
        Router::new()
            .route(
                "/characters",
                get(CharacterRoutes::list).post(CharacterRoutes::create_character),
            )
            .route("/characters/preview", post(CharacterRoutes::preview))
            .route(
                "/characters/{character_id}",
                get(CharacterRoutes::show)
                    .put(CharacterRoutes::update)
                    .delete(CharacterRoutes::delete),
            )
    }

    async fn list(
        State(character_service): State<Arc<CharacterService>>,
        user: AuthenticatedUser,
    ) -> Result<Json<Vec<CharacterView>>, ApiError> {
        Ok(Json(character_service.list(user.account.id).await?))
    }

    async fn show(
        State(character_service): State<Arc<CharacterService>>,
        user: AuthenticatedUser,
        Path(character_id): Path<CharacterID>,
    ) -> Result<Json<CharacterView>, ApiError> {
        Ok(Json(
            character_service
                .find(user.account.id, character_id)
                .await?,
        ))
    }

    async fn preview(
        State(character_service): State<Arc<CharacterService>>,
        _user: AuthenticatedUser,
        JsonBody(draft): JsonBody<CharacterDraft>,
    ) -> Result<Json<CharacterPreview>, ApiError> {
        Ok(Json(character_service.preview(&draft)?))
    }

    async fn create_character(
        State(character_service): State<Arc<CharacterService>>,
        user: AuthenticatedUser,
        JsonBody(draft): JsonBody<CharacterDraft>,
    ) -> Result<(StatusCode, Json<CharacterView>), ApiError> {
        let character: CharacterView = character_service.create(user.account.id, draft).await?;
        Ok((StatusCode::CREATED, Json(character)))
    }

    async fn update(
        State(character_service): State<Arc<CharacterService>>,
        user: AuthenticatedUser,
        Path(character_id): Path<CharacterID>,
        JsonBody(draft): JsonBody<CharacterDraft>,
    ) -> Result<Json<CharacterView>, ApiError> {
        Ok(Json(
            character_service
                .update(user.account.id, character_id, draft)
                .await?,
        ))
    }

    async fn delete(
        State(character_service): State<Arc<CharacterService>>,
        user: AuthenticatedUser,
        Path(character_id): Path<CharacterID>,
    ) -> Result<StatusCode, ApiError> {
        character_service
            .delete(user.account.id, character_id)
            .await?;
        Ok(StatusCode::NO_CONTENT)
    }
}
