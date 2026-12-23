use std::sync::Arc;

use rules::combat::BattleEvent;
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};

use crate::ApiError;
use crate::compendium::Compendium;
use crate::rooms::{RoomID, RoomInformation, RoomMember, RoomService};
use crate::tables::{LogEntry, RoomTable, Scene, Stroke, StrokeDraft, TableChange, TableSettings};

pub struct TableStore {
    database: PgPool,
    compendium: Arc<Compendium>,
    room_service: Arc<RoomService>,
}

pub struct LoadedTable {
    pub table: RoomTable,
    pub battle_id: i64,
}

#[derive(sqlx::FromRow)]
struct StoredEvent {
    step_number: i64,
    is_concealed: bool,
    payload: Json<BattleEvent>,
}

#[derive(sqlx::FromRow)]
struct StoredStroke {
    stroke_id: i64,
    payload: Json<StrokeDraft>,
}

impl TableStore {
    pub fn new(
        database: PgPool,
        compendium: Arc<Compendium>,
        room_service: Arc<RoomService>,
    ) -> TableStore {
        TableStore {
            database,
            compendium,
            room_service,
        }
    }

    pub async fn load(&self, room_id: RoomID) -> Result<LoadedTable, ApiError> {
        let room: RoomInformation = self.room_service.find(room_id).await?;
        let members: Vec<RoomMember> = self.room_service.members(room_id).await?;
        let settings: Json<TableSettings> =
            sqlx::query_scalar("SELECT settings FROM rooms WHERE id = $1")
                .bind(room_id)
                .fetch_one(&self.database)
                .await?;
        let battle_id: i64 = sqlx::query_scalar(
            "SELECT id FROM battles WHERE room_id = $1 ORDER BY id DESC LIMIT 1",
        )
        .bind(room_id)
        .fetch_one(&self.database)
        .await?;
        let mut table: RoomTable = RoomTable::new(
            room,
            Arc::clone(&self.compendium),
            members,
            settings.0,
            self.load_strokes(room_id).await?,
            self.load_scenes(room_id).await?,
        );
        match self.load_events(battle_id).await {
            Ok(stored_events) => {
                for stored_event in stored_events {
                    table.repeat(
                        stored_event.payload.0,
                        u32::try_from(stored_event.step_number).map_err(ApiError::internal)?,
                        stored_event.is_concealed,
                    );
                }
                Ok(LoadedTable { table, battle_id })
            }
            Err(sqlx::Error::ColumnDecode { source, .. }) => {
                tracing::error!(battle_id, %source, "a saved battle could not be read");
                let changes: Vec<TableChange> = table
                    .replace_unreadable_battle()
                    .map_err(ApiError::internal)?;
                let new_battle_id: i64 = self.save(room_id, battle_id, &table, &changes).await?;
                Ok(LoadedTable {
                    table,
                    battle_id: new_battle_id,
                })
            }
            Err(error) => Err(ApiError::from(error)),
        }
    }

    pub async fn load_members(&self, room_id: RoomID) -> Result<Vec<RoomMember>, ApiError> {
        self.room_service.members(room_id).await
    }

    pub async fn save(
        &self,
        room_id: RoomID,
        battle_id: i64,
        table: &RoomTable,
        changes: &[TableChange],
    ) -> Result<i64, ApiError> {
        let mut current_battle_id: i64 = battle_id;
        let mut transaction: Transaction<'_, Postgres> = self.database.begin().await?;
        for change in changes {
            match change {
                TableChange::StepRecorded { first_event_index } => {
                    TableStore::save_events(
                        &mut transaction,
                        current_battle_id,
                        table,
                        *first_event_index,
                    )
                    .await?;
                }
                TableChange::EventsReplaced { first_event_index } => {
                    sqlx::query(
                        "DELETE FROM battle_events WHERE battle_id = $1 AND event_index >= $2",
                    )
                    .bind(current_battle_id)
                    .bind(i64::try_from(*first_event_index).map_err(ApiError::internal)?)
                    .execute(&mut *transaction)
                    .await?;
                    TableStore::save_events(
                        &mut transaction,
                        current_battle_id,
                        table,
                        *first_event_index,
                    )
                    .await?;
                }
                TableChange::BattleReplaced => {
                    current_battle_id = sqlx::query_scalar(
                        "INSERT INTO battles (room_id) VALUES ($1) RETURNING id",
                    )
                    .bind(room_id)
                    .fetch_one(&mut *transaction)
                    .await?;
                }
                TableChange::SettingsChanged => {
                    sqlx::query("UPDATE rooms SET settings = $2 WHERE id = $1")
                        .bind(room_id)
                        .bind(Json(table.settings()))
                        .execute(&mut *transaction)
                        .await?;
                }
                TableChange::StrokeDrawn { stroke_id } => {
                    TableStore::save_stroke(&mut transaction, room_id, table, *stroke_id).await?;
                }
                TableChange::StrokesErased { stroke_ids } => {
                    let mut erased_ids: Vec<i64> = Vec::new();
                    for stroke_id in stroke_ids {
                        erased_ids.push(i64::from(*stroke_id));
                    }
                    sqlx::query(
                        "DELETE FROM room_strokes WHERE room_id = $1 AND stroke_id = ANY($2)",
                    )
                    .bind(room_id)
                    .bind(erased_ids)
                    .execute(&mut *transaction)
                    .await?;
                }
                TableChange::StrokesReplaced => {
                    TableStore::save_all_strokes(&mut transaction, room_id, table).await?;
                }
                TableChange::ScenesReplaced => {
                    TableStore::save_all_scenes(&mut transaction, room_id, table).await?;
                }
                TableChange::CurtainMoved => {}
            }
        }
        transaction.commit().await?;
        Ok(current_battle_id)
    }

    async fn load_events(&self, battle_id: i64) -> Result<Vec<StoredEvent>, sqlx::Error> {
        sqlx::query_as::<_, StoredEvent>(
            "SELECT step_number, is_concealed, payload FROM battle_events
             WHERE battle_id = $1 ORDER BY event_index",
        )
        .bind(battle_id)
        .fetch_all(&self.database)
        .await
    }

    async fn load_strokes(&self, room_id: RoomID) -> Result<Vec<Arc<Stroke>>, ApiError> {
        let stored_strokes: Vec<StoredStroke> = sqlx::query_as::<_, StoredStroke>(
            "SELECT stroke_id, payload FROM room_strokes WHERE room_id = $1 ORDER BY stroke_id",
        )
        .bind(room_id)
        .fetch_all(&self.database)
        .await?;

        let mut strokes: Vec<Arc<Stroke>> = Vec::new();
        for stored_stroke in stored_strokes {
            strokes.push(Arc::new(Stroke {
                stroke_id: u32::try_from(stored_stroke.stroke_id).map_err(ApiError::internal)?,
                shape: stored_stroke.payload.0,
            }));
        }
        Ok(strokes)
    }

    async fn load_scenes(&self, room_id: RoomID) -> Result<Vec<Arc<Scene>>, ApiError> {
        let payloads: Vec<Json<Scene>> = sqlx::query_scalar(
            "SELECT payload FROM room_scenes WHERE room_id = $1 ORDER BY scene_id",
        )
        .bind(room_id)
        .fetch_all(&self.database)
        .await?;

        let mut scenes: Vec<Arc<Scene>> = Vec::new();
        for payload in payloads {
            scenes.push(Arc::new(payload.0));
        }
        Ok(scenes)
    }

    async fn save_all_strokes(
        transaction: &mut Transaction<'_, Postgres>,
        room_id: RoomID,
        table: &RoomTable,
    ) -> Result<(), ApiError> {
        let mut stroke_ids: Vec<i64> = Vec::new();
        let mut payloads: Vec<Json<&StrokeDraft>> = Vec::new();
        for stroke in table.strokes() {
            stroke_ids.push(i64::from(stroke.stroke_id));
            payloads.push(Json(&stroke.shape));
        }
        sqlx::query("DELETE FROM room_strokes WHERE room_id = $1")
            .bind(room_id)
            .execute(&mut **transaction)
            .await?;
        sqlx::query(
            "INSERT INTO room_strokes (room_id, stroke_id, payload)
             SELECT $1, stored.* FROM UNNEST($2::BIGINT[], $3::JSONB[])
             AS stored (stroke_id, payload)",
        )
        .bind(room_id)
        .bind(stroke_ids)
        .bind(payloads)
        .execute(&mut **transaction)
        .await?;
        Ok(())
    }

    async fn save_all_scenes(
        transaction: &mut Transaction<'_, Postgres>,
        room_id: RoomID,
        table: &RoomTable,
    ) -> Result<(), ApiError> {
        let mut scene_ids: Vec<i64> = Vec::new();
        let mut payloads: Vec<Json<&Scene>> = Vec::new();
        for scene in table.scenes() {
            scene_ids.push(i64::from(scene.scene_id));
            payloads.push(Json(scene.as_ref()));
        }
        sqlx::query("DELETE FROM room_scenes WHERE room_id = $1")
            .bind(room_id)
            .execute(&mut **transaction)
            .await?;
        sqlx::query(
            "INSERT INTO room_scenes (room_id, scene_id, payload)
             SELECT $1, stored.* FROM UNNEST($2::BIGINT[], $3::JSONB[])
             AS stored (scene_id, payload)",
        )
        .bind(room_id)
        .bind(scene_ids)
        .bind(payloads)
        .execute(&mut **transaction)
        .await?;
        Ok(())
    }

    async fn save_events(
        transaction: &mut Transaction<'_, Postgres>,
        battle_id: i64,
        table: &RoomTable,
        first_event_index: usize,
    ) -> Result<(), ApiError> {
        let mut event_indices: Vec<i64> = Vec::new();
        let mut step_numbers: Vec<i64> = Vec::new();
        let mut concealments: Vec<bool> = Vec::new();
        let mut payloads: Vec<Json<&BattleEvent>> = Vec::new();
        let log_entries: &[LogEntry] = table.battle_log().entries();
        for (event_index, event) in table
            .battle()
            .event_log()
            .iter()
            .enumerate()
            .skip(first_event_index)
        {
            let log_entry: &LogEntry = &log_entries[event_index];
            event_indices.push(i64::try_from(event_index).map_err(ApiError::internal)?);
            step_numbers.push(i64::from(log_entry.step_number));
            concealments.push(log_entry.is_concealed);
            payloads.push(Json(event));
        }

        sqlx::query(
            "INSERT INTO battle_events (battle_id, event_index, step_number, is_concealed, payload)
             SELECT $1, stored.* FROM UNNEST($2::BIGINT[], $3::BIGINT[], $4::BOOLEAN[], $5::JSONB[])
             AS stored (event_index, step_number, is_concealed, payload)",
        )
        .bind(battle_id)
        .bind(event_indices)
        .bind(step_numbers)
        .bind(concealments)
        .bind(payloads)
        .execute(&mut **transaction)
        .await?;
        Ok(())
    }

    async fn save_stroke(
        transaction: &mut Transaction<'_, Postgres>,
        room_id: RoomID,
        table: &RoomTable,
        stroke_id: u32,
    ) -> Result<(), ApiError> {
        for stroke in table.strokes() {
            if stroke.stroke_id == stroke_id {
                sqlx::query(
                    "INSERT INTO room_strokes (room_id, stroke_id, payload) VALUES ($1, $2, $3)",
                )
                .bind(room_id)
                .bind(i64::from(stroke_id))
                .bind(Json(&stroke.shape))
                .execute(&mut **transaction)
                .await?;
            }
        }
        Ok(())
    }
}
