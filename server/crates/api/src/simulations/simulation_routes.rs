use std::sync::Arc;

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};

use crate::accounts::AuthenticatedUser;
use crate::rooms::{RoomID, RoomService};
use crate::simulations::{BattleSnapshot, SimulationDraft, SimulationService, SimulationView};
use crate::tables::TableRegistry;
use crate::{ApiError, ApplicationState, JsonBody};

pub struct SimulationRoutes;

impl SimulationRoutes {
    pub fn create() -> Router<ApplicationState> {
        Router::new().route(
            "/rooms/{room_id}/simulations",
            post(SimulationRoutes::simulate),
        )
    }

    async fn simulate(
        State(room_service): State<Arc<RoomService>>,
        State(table_registry): State<Arc<TableRegistry>>,
        State(simulation_service): State<Arc<SimulationService>>,
        user: AuthenticatedUser,
        Path(room_id): Path<RoomID>,
        JsonBody(draft): JsonBody<SimulationDraft>,
    ) -> Result<Json<SimulationView>, ApiError> {
        SimulationService::check(draft)?;
        room_service
            .require_dungeon_master(user.account.id, room_id)
            .await?;
        let snapshot: BattleSnapshot = table_registry.take_snapshot(room_id).await?;
        Ok(Json(simulation_service.run(snapshot, draft).await?))
    }
}
