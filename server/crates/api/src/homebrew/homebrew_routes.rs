use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use content::monsters::MonsterDefinition;

use crate::accounts::AuthenticatedUser;
use crate::homebrew::{
    HomebrewMonsterDraft, HomebrewMonsterID, HomebrewMonsterPreview, HomebrewMonsterSummary,
    HomebrewMonsterView, HomebrewService, StatBlockTextDraft, StatBlockTextView,
};
use crate::{ApiError, ApplicationState, JsonBody};

pub struct HomebrewRoutes;

impl HomebrewRoutes {
    pub fn create() -> Router<ApplicationState> {
        Router::new()
            .route(
                "/homebrew/monsters",
                get(HomebrewRoutes::list).post(HomebrewRoutes::create_monster),
            )
            .route("/homebrew/monsters/preview", post(HomebrewRoutes::preview))
            .route(
                "/homebrew/monsters/read-text",
                post(HomebrewRoutes::read_text),
            )
            .route(
                "/homebrew/monsters/read-json",
                post(HomebrewRoutes::read_json),
            )
            .route(
                "/homebrew/monsters/{homebrew_monster_id}",
                get(HomebrewRoutes::show)
                    .put(HomebrewRoutes::update)
                    .delete(HomebrewRoutes::delete),
            )
    }

    async fn list(
        State(homebrew_service): State<Arc<HomebrewService>>,
        user: AuthenticatedUser,
    ) -> Result<Json<Vec<HomebrewMonsterSummary>>, ApiError> {
        Ok(Json(homebrew_service.list(user.account.id).await?))
    }

    async fn show(
        State(homebrew_service): State<Arc<HomebrewService>>,
        user: AuthenticatedUser,
        Path(homebrew_monster_id): Path<HomebrewMonsterID>,
    ) -> Result<Json<HomebrewMonsterView>, ApiError> {
        Ok(Json(
            homebrew_service
                .find(user.account.id, homebrew_monster_id)
                .await?,
        ))
    }

    async fn preview(
        State(homebrew_service): State<Arc<HomebrewService>>,
        _user: AuthenticatedUser,
        JsonBody(draft): JsonBody<HomebrewMonsterDraft>,
    ) -> Json<HomebrewMonsterPreview> {
        Json(homebrew_service.preview(draft))
    }

    async fn read_text(
        State(homebrew_service): State<Arc<HomebrewService>>,
        _user: AuthenticatedUser,
        JsonBody(draft): JsonBody<StatBlockTextDraft>,
    ) -> Result<Json<StatBlockTextView>, ApiError> {
        Ok(Json(homebrew_service.read_text(&draft)?))
    }

    async fn read_json(
        _user: AuthenticatedUser,
        JsonBody(draft): JsonBody<HomebrewMonsterDraft>,
    ) -> Json<MonsterDefinition> {
        Json(draft.definition)
    }

    async fn create_monster(
        State(homebrew_service): State<Arc<HomebrewService>>,
        user: AuthenticatedUser,
        JsonBody(draft): JsonBody<HomebrewMonsterDraft>,
    ) -> Result<(StatusCode, Json<HomebrewMonsterView>), ApiError> {
        let monster: HomebrewMonsterView = homebrew_service.create(user.account.id, draft).await?;
        Ok((StatusCode::CREATED, Json(monster)))
    }

    async fn update(
        State(homebrew_service): State<Arc<HomebrewService>>,
        user: AuthenticatedUser,
        Path(homebrew_monster_id): Path<HomebrewMonsterID>,
        JsonBody(draft): JsonBody<HomebrewMonsterDraft>,
    ) -> Result<Json<HomebrewMonsterView>, ApiError> {
        Ok(Json(
            homebrew_service
                .update(user.account.id, homebrew_monster_id, draft)
                .await?,
        ))
    }

    async fn delete(
        State(homebrew_service): State<Arc<HomebrewService>>,
        user: AuthenticatedUser,
        Path(homebrew_monster_id): Path<HomebrewMonsterID>,
    ) -> Result<StatusCode, ApiError> {
        homebrew_service
            .delete(user.account.id, homebrew_monster_id)
            .await?;
        Ok(StatusCode::NO_CONTENT)
    }
}
