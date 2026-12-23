use sqlx::PgPool;

use crate::ApiError;
use crate::accounts::SessionToken;
use crate::rooms::{MapImage, RoomID};

pub struct MapService {
    database: PgPool,
}

#[derive(sqlx::FromRow)]
struct StoredMap {
    content_type: String,
    bytes: Vec<u8>,
}

impl MapService {
    const MAXIMUM_MAPS: i64 = 12;
    const UNUSED_MAPS_KEPT: i64 = 3;

    pub fn new(database: PgPool) -> MapService {
        MapService { database }
    }

    pub async fn add(&self, room_id: RoomID, map_image: MapImage) -> Result<String, ApiError> {
        self.remove_unused_maps(room_id).await?;
        let map_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM room_maps WHERE room_id = $1")
                .bind(room_id)
                .fetch_one(&self.database)
                .await?;
        if map_count >= MapService::MAXIMUM_MAPS {
            return Err(ApiError::invalid_input(format!(
                "A room holds at most {} maps. Remove one from a scene first",
                MapService::MAXIMUM_MAPS
            )));
        }

        let image_id: String = SessionToken::generate()?.text().to_string();
        sqlx::query(
            "INSERT INTO room_maps (room_id, image_id, content_type, bytes)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(room_id)
        .bind(&image_id)
        .bind(&map_image.content_type)
        .bind(&map_image.bytes)
        .execute(&self.database)
        .await?;
        Ok(image_id)
    }

    async fn remove_unused_maps(&self, room_id: RoomID) -> Result<(), ApiError> {
        sqlx::query(
            "WITH used_maps AS (
                 SELECT settings -> 'map_placement' ->> 'image_id' AS image_id
                 FROM rooms WHERE id = $1
                 UNION
                 SELECT payload -> 'map_placement' ->> 'image_id'
                 FROM room_scenes WHERE room_id = $1
             ),
             unused_maps AS (
                 SELECT image_id FROM room_maps
                 WHERE room_id = $1 AND image_id NOT IN (
                     SELECT image_id FROM used_maps WHERE image_id IS NOT NULL
                 )
                 ORDER BY created_at DESC
                 OFFSET $2
             )
             DELETE FROM room_maps WHERE image_id IN (SELECT image_id FROM unused_maps)",
        )
        .bind(room_id)
        .bind(MapService::UNUSED_MAPS_KEPT)
        .execute(&self.database)
        .await?;
        Ok(())
    }

    pub async fn find(&self, image_id: &str) -> Result<MapImage, ApiError> {
        let stored_map: StoredMap = sqlx::query_as::<_, StoredMap>(
            "SELECT content_type, bytes FROM room_maps WHERE image_id = $1",
        )
        .bind(image_id)
        .fetch_optional(&self.database)
        .await?
        .ok_or_else(|| ApiError::not_found("There is no such map"))?;
        Ok(MapImage {
            content_type: stored_map.content_type,
            bytes: stored_map.bytes,
        })
    }
}
