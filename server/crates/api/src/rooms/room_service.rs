use rules::rulesets::Edition;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::ApiError;
use crate::accounts::UserID;
use crate::rooms::{
    InviteCode, JoinRequest, RoomDraft, RoomID, RoomInformation, RoomMember, RoomRole, RoomSummary,
};
use crate::tables::TableSettings;

pub struct RoomService {
    database: PgPool,
}

#[derive(sqlx::FromRow)]
struct StoredSummary {
    id: RoomID,
    name: String,
    edition: String,
    role: String,
    dungeon_master_name: String,
    member_count: i64,
}

#[derive(sqlx::FromRow)]
struct StoredMember {
    user_id: UserID,
    username: String,
    role: String,
}

#[derive(sqlx::FromRow)]
struct StoredRoom {
    id: RoomID,
    name: String,
    edition: String,
    invite_code: String,
}

impl RoomService {
    const LONGEST_NAME: usize = 60;
    const MAXIMUM_ROOMS_PER_USER: i64 = 30;
    const MAXIMUM_MEMBERS: i64 = 40;

    pub fn new(database: PgPool) -> RoomService {
        RoomService { database }
    }

    pub async fn list(&self, user_id: UserID) -> Result<Vec<RoomSummary>, ApiError> {
        let stored_summaries: Vec<StoredSummary> = sqlx::query_as::<_, StoredSummary>(
            "SELECT rooms.id, rooms.name, rooms.edition, room_members.role,
                    owners.username AS dungeon_master_name,
                    (SELECT count(*) FROM room_members AS everyone
                     WHERE everyone.room_id = rooms.id) AS member_count
             FROM room_members
             JOIN rooms ON rooms.id = room_members.room_id
             JOIN users AS owners ON owners.id = rooms.owner_id
             WHERE room_members.user_id = $1
             ORDER BY rooms.created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.database)
        .await?;

        let mut summaries: Vec<RoomSummary> = Vec::new();
        for stored_summary in stored_summaries {
            summaries.push(RoomSummary {
                id: stored_summary.id,
                name: stored_summary.name,
                edition: RoomService::read_edition(&stored_summary.edition)?,
                role: RoomService::read_role(&stored_summary.role)?,
                dungeon_master_name: stored_summary.dungeon_master_name,
                member_count: stored_summary.member_count,
            });
        }
        Ok(summaries)
    }

    pub async fn create(&self, owner_id: UserID, draft: RoomDraft) -> Result<RoomID, ApiError> {
        let name: &str = draft.name.trim();
        if name.is_empty() || name.chars().count() > RoomService::LONGEST_NAME {
            return Err(ApiError::invalid_input(format!(
                "A room name has 1 to {} characters",
                RoomService::LONGEST_NAME
            )));
        }
        let room_count: i64 = sqlx::query_scalar("SELECT count(*) FROM rooms WHERE owner_id = $1")
            .bind(owner_id)
            .fetch_one(&self.database)
            .await?;
        if room_count >= RoomService::MAXIMUM_ROOMS_PER_USER {
            return Err(ApiError::Conflict {
                message: format!(
                    "An account runs at most {} rooms",
                    RoomService::MAXIMUM_ROOMS_PER_USER
                ),
            });
        }

        let invite_code: InviteCode = InviteCode::generate()?;
        let mut transaction = self.database.begin().await?;
        let room_id: RoomID = sqlx::query_scalar(
            "INSERT INTO rooms (owner_id, name, edition, invite_code, settings)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(owner_id)
        .bind(name)
        .bind(draft.edition.id())
        .bind(invite_code.text())
        .bind(Json(TableSettings::default()))
        .fetch_one(&mut *transaction)
        .await?;
        sqlx::query("INSERT INTO room_members (room_id, user_id, role) VALUES ($1, $2, $3)")
            .bind(room_id)
            .bind(owner_id)
            .bind(RoomRole::DungeonMaster.id())
            .execute(&mut *transaction)
            .await?;
        sqlx::query("INSERT INTO battles (room_id) VALUES ($1)")
            .bind(room_id)
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        Ok(room_id)
    }

    pub async fn join(
        &self,
        user_id: UserID,
        join_request: JoinRequest,
    ) -> Result<RoomID, ApiError> {
        let invite_code: InviteCode = InviteCode::from_text(&join_request.invite_code);
        let room_id: RoomID = sqlx::query_scalar("SELECT id FROM rooms WHERE invite_code = $1")
            .bind(invite_code.text())
            .fetch_optional(&self.database)
            .await?
            .ok_or_else(|| ApiError::not_found("No room has that invite code"))?;
        let member_count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM room_members WHERE room_id = $1")
                .bind(room_id)
                .fetch_one(&self.database)
                .await?;
        if member_count >= RoomService::MAXIMUM_MEMBERS {
            return Err(ApiError::Conflict {
                message: format!(
                    "A room holds at most {} members",
                    RoomService::MAXIMUM_MEMBERS
                ),
            });
        }

        let role: RoomRole = if join_request.is_spectator {
            RoomRole::Spectator
        } else {
            RoomRole::Player
        };
        sqlx::query(
            "INSERT INTO room_members (room_id, user_id, role) VALUES ($1, $2, $3)
             ON CONFLICT (room_id, user_id) DO UPDATE SET role = EXCLUDED.role
             WHERE room_members.role <> $4",
        )
        .bind(room_id)
        .bind(user_id)
        .bind(role.id())
        .bind(RoomRole::DungeonMaster.id())
        .execute(&self.database)
        .await?;
        Ok(room_id)
    }

    pub async fn delete(&self, requester_id: UserID, room_id: RoomID) -> Result<(), ApiError> {
        self.require_dungeon_master(requester_id, room_id).await?;
        sqlx::query("DELETE FROM rooms WHERE id = $1")
            .bind(room_id)
            .execute(&self.database)
            .await?;
        Ok(())
    }

    pub async fn remove_member(
        &self,
        requester_id: UserID,
        room_id: RoomID,
        user_id: UserID,
    ) -> Result<(), ApiError> {
        if requester_id != user_id {
            self.require_dungeon_master(requester_id, room_id).await?;
        }
        let removed_count: u64 = sqlx::query(
            "DELETE FROM room_members WHERE room_id = $1 AND user_id = $2 AND role <> $3",
        )
        .bind(room_id)
        .bind(user_id)
        .bind(RoomRole::DungeonMaster.id())
        .execute(&self.database)
        .await?
        .rows_affected();
        if removed_count == 0 {
            return Err(ApiError::Conflict {
                message: String::from("Only a player or a spectator can leave the room"),
            });
        }
        Ok(())
    }

    pub async fn require_member(
        &self,
        user_id: UserID,
        room_id: RoomID,
    ) -> Result<RoomMember, ApiError> {
        for member in self.members(room_id).await? {
            if member.user_id == user_id {
                return Ok(member);
            }
        }
        Err(ApiError::not_found(format!("There is no room {room_id}")))
    }

    pub async fn require_dungeon_master(
        &self,
        user_id: UserID,
        room_id: RoomID,
    ) -> Result<RoomMember, ApiError> {
        let member: RoomMember = self.require_member(user_id, room_id).await?;
        if !member.is_dungeon_master() {
            return Err(ApiError::Forbidden {
                message: String::from("Only the DM can do that"),
            });
        }
        Ok(member)
    }

    pub async fn members(&self, room_id: RoomID) -> Result<Vec<RoomMember>, ApiError> {
        let stored_members: Vec<StoredMember> = sqlx::query_as::<_, StoredMember>(
            "SELECT users.id AS user_id, users.username, room_members.role
             FROM room_members JOIN users ON users.id = room_members.user_id
             WHERE room_members.room_id = $1
             ORDER BY room_members.joined_at, users.id",
        )
        .bind(room_id)
        .fetch_all(&self.database)
        .await?;

        let mut members: Vec<RoomMember> = Vec::new();
        for stored_member in stored_members {
            members.push(RoomMember {
                user_id: stored_member.user_id,
                username: stored_member.username,
                role: RoomService::read_role(&stored_member.role)?,
            });
        }
        Ok(members)
    }

    pub async fn find(&self, room_id: RoomID) -> Result<RoomInformation, ApiError> {
        let stored_room: StoredRoom = sqlx::query_as::<_, StoredRoom>(
            "SELECT id, name, edition, invite_code FROM rooms WHERE id = $1",
        )
        .bind(room_id)
        .fetch_optional(&self.database)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("There is no room {room_id}")))?;
        Ok(RoomInformation {
            id: stored_room.id,
            name: stored_room.name,
            edition: RoomService::read_edition(&stored_room.edition)?,
            invite_code: stored_room.invite_code,
        })
    }

    fn read_edition(text: &str) -> Result<Edition, ApiError> {
        text.parse::<Edition>().map_err(ApiError::internal)
    }

    fn read_role(text: &str) -> Result<RoomRole, ApiError> {
        text.parse::<RoomRole>().map_err(ApiError::internal)
    }
}
