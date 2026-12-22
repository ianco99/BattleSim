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
    pub fn new(database: PgPool) -> MapService {
        MapService { database }
    }

    pub async fn replace(&self, room_id: RoomID, map_image: MapImage) -> Result<String, ApiError> {
        let image_id: String = SessionToken::generate()?.text().to_string();
        sqlx::query(
            "INSERT INTO room_maps (room_id, image_id, content_type, bytes)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (room_id) DO UPDATE
             SET image_id = EXCLUDED.image_id,
                 content_type = EXCLUDED.content_type,
                 bytes = EXCLUDED.bytes",
        )
        .bind(room_id)
        .bind(&image_id)
        .bind(&map_image.content_type)
        .bind(&map_image.bytes)
        .execute(&self.database)
        .await?;
        Ok(image_id)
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
