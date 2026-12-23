use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderName, header};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use content::monsters::MonsterDefinition;
use rules::rulesets::Edition;

use crate::compendium::Compendium;
use crate::{ApiError, ApplicationState};

pub struct CompendiumRoutes;

impl CompendiumRoutes {
    const HEADERS: [(HeaderName, &'static str); 2] = [
        (header::CONTENT_TYPE, "application/json"),
        (header::CACHE_CONTROL, "public, max-age=300"),
    ];

    pub fn create() -> Router<ApplicationState> {
        Router::new()
            .route("/compendium/{edition_id}", get(CompendiumRoutes::show))
            .route(
                "/compendium/{edition_id}/monsters/{monster_id}",
                get(CompendiumRoutes::show_monster),
            )
    }

    async fn show(
        State(compendium): State<Arc<Compendium>>,
        Path(edition_id): Path<String>,
    ) -> Result<impl IntoResponse, ApiError> {
        let edition: Edition = edition_id.parse::<Edition>().map_err(ApiError::not_found)?;
        Ok((CompendiumRoutes::HEADERS, compendium.write_view(edition)?))
    }

    async fn show_monster(
        State(compendium): State<Arc<Compendium>>,
        Path((edition_id, monster_id)): Path<(String, String)>,
    ) -> Result<Json<MonsterDefinition>, ApiError> {
        let edition: Edition = edition_id.parse::<Edition>().map_err(ApiError::not_found)?;
        let monster: &MonsterDefinition = compendium
            .library(edition)
            .find_monster(&monster_id)
            .ok_or_else(|| ApiError::not_found(format!("There is no monster {monster_id}")))?;
        Ok(Json(monster.clone()))
    }
}
