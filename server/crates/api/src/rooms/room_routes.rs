use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State, WebSocketUpgrade};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use crate::accounts::{AuthenticatedUser, UserID};
use crate::rooms::{
    JoinRequest, MapImage, MapService, RoomDraft, RoomID, RoomService, RoomSummary, UploadedMap,
};
use crate::tables::{RoomSocket, TableRegistry};
use crate::{ApiError, ApplicationState, JsonBody};

pub struct RoomRoutes;

impl RoomRoutes {
    const MAP_CACHE_CONTROL: &'static str = "private, max-age=31536000, immutable";

    pub fn create() -> Router<ApplicationState> {
        Router::new()
            .route(
                "/rooms",
                get(RoomRoutes::list).post(RoomRoutes::create_room),
            )
            .route("/rooms/join", post(RoomRoutes::join))
            .route("/rooms/{room_id}", delete(RoomRoutes::delete_room))
            .route(
                "/rooms/{room_id}/members/{user_id}",
                delete(RoomRoutes::remove_member),
            )
            .route("/rooms/{room_id}/socket", get(RoomRoutes::open_socket))
            .route("/maps/{image_id}", get(RoomRoutes::show_map))
    }

    pub fn create_uploads() -> Router<ApplicationState> {
        Router::new()
            .route("/rooms/{room_id}/map", post(RoomRoutes::upload_map))
            .layer(DefaultBodyLimit::max(MapImage::MAXIMUM_SIZE_IN_BYTES))
    }

    async fn list(
        State(room_service): State<Arc<RoomService>>,
        user: AuthenticatedUser,
    ) -> Result<Json<Vec<RoomSummary>>, ApiError> {
        Ok(Json(room_service.list(user.account.id).await?))
    }

    async fn create_room(
        State(room_service): State<Arc<RoomService>>,
        user: AuthenticatedUser,
        JsonBody(draft): JsonBody<RoomDraft>,
    ) -> Result<(StatusCode, Json<RoomID>), ApiError> {
        let room_id: RoomID = room_service.create(user.account.id, draft).await?;
        Ok((StatusCode::CREATED, Json(room_id)))
    }

    async fn join(
        State(room_service): State<Arc<RoomService>>,
        State(table_registry): State<Arc<TableRegistry>>,
        user: AuthenticatedUser,
        JsonBody(join_request): JsonBody<JoinRequest>,
    ) -> Result<Json<RoomID>, ApiError> {
        let room_id: RoomID = room_service.join(user.account.id, join_request).await?;
        table_registry.refresh_members(room_id).await;
        Ok(Json(room_id))
    }

    async fn delete_room(
        State(room_service): State<Arc<RoomService>>,
        State(table_registry): State<Arc<TableRegistry>>,
        user: AuthenticatedUser,
        Path(room_id): Path<RoomID>,
    ) -> Result<StatusCode, ApiError> {
        room_service.delete(user.account.id, room_id).await?;
        table_registry.close(room_id).await;
        Ok(StatusCode::NO_CONTENT)
    }

    async fn remove_member(
        State(room_service): State<Arc<RoomService>>,
        State(table_registry): State<Arc<TableRegistry>>,
        user: AuthenticatedUser,
        Path((room_id, user_id)): Path<(RoomID, UserID)>,
    ) -> Result<StatusCode, ApiError> {
        room_service
            .remove_member(user.account.id, room_id, user_id)
            .await?;
        table_registry.refresh_members(room_id).await;
        Ok(StatusCode::NO_CONTENT)
    }

    async fn upload_map(
        State(room_service): State<Arc<RoomService>>,
        State(map_service): State<Arc<MapService>>,
        user: AuthenticatedUser,
        Path(room_id): Path<RoomID>,
        bytes: Bytes,
    ) -> Result<Json<UploadedMap>, ApiError> {
        room_service
            .require_dungeon_master(user.account.id, room_id)
            .await?;
        let map_image: MapImage = MapImage::read(bytes.to_vec())?;
        let image_id: String = map_service.replace(room_id, map_image).await?;
        Ok(Json(UploadedMap { image_id }))
    }

    async fn show_map(
        State(map_service): State<Arc<MapService>>,
        Path(image_id): Path<String>,
    ) -> Result<Response, ApiError> {
        let map_image: MapImage = map_service.find(&image_id).await?;
        Ok((
            [
                (header::CONTENT_TYPE, map_image.content_type),
                (
                    header::CACHE_CONTROL,
                    RoomRoutes::MAP_CACHE_CONTROL.to_string(),
                ),
            ],
            map_image.bytes,
        )
            .into_response())
    }

    async fn open_socket(
        State(state): State<ApplicationState>,
        Path(room_id): Path<RoomID>,
        web_socket_upgrade: WebSocketUpgrade,
    ) -> Response {
        web_socket_upgrade
            .max_message_size(RoomSocket::MAXIMUM_MESSAGE_IN_BYTES)
            .on_upgrade(move |web_socket| async move {
                RoomSocket::new(state, room_id).run(web_socket).await;
            })
    }
}
