use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::Utf8Bytes;
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::ApiError;
use crate::accounts::UserID;
use crate::characters::CharacterService;
use crate::homebrew::HomebrewService;
use crate::rooms::{RoomID, RoomMember};
use crate::tables::{
    Audience, CombatantSheet, Connection, CreatureReference, KnownLog, LoadedCreature, LoadedTable,
    LogView, Pointer, Preview, PreviewRequest, RoomTable, ServerMessage, SharedPointer, Stroke,
    TableChange, TableCommand, TableConnection, TableRequest, TableStore,
};

pub struct TableActor {
    room_id: RoomID,
    battle_id: i64,
    table: RoomTable,
    table_store: Arc<TableStore>,
    character_service: Arc<CharacterService>,
    homebrew_service: Arc<HomebrewService>,
    receiver: mpsc::Receiver<TableCommand>,
    connections_by_id: BTreeMap<u64, Connection>,
    next_connection_id: u64,
    sent_sheets_by_audience: BTreeMap<Audience, Vec<CombatantSheet>>,
    automatic_step_at: Option<Instant>,
    empty_since: Instant,
    is_closed: bool,
}

impl TableActor {
    const COMMAND_CAPACITY: usize = 256;
    const AUTOMATIC_STEP_DELAY: Duration = Duration::from_millis(800);
    const EMPTY_LIFETIME: Duration = Duration::from_secs(300);
    const LOST_ROOM_MESSAGE: &'static str = "The room was closed";
    const REMOVED_MESSAGE: &'static str = "You are no longer in this room";

    pub fn spawn(
        room_id: RoomID,
        loaded_table: LoadedTable,
        table_store: Arc<TableStore>,
        character_service: Arc<CharacterService>,
        homebrew_service: Arc<HomebrewService>,
    ) -> mpsc::Sender<TableCommand> {
        let (sender, receiver): (mpsc::Sender<TableCommand>, mpsc::Receiver<TableCommand>) =
            mpsc::channel(TableActor::COMMAND_CAPACITY);
        let table_actor: TableActor = TableActor {
            room_id,
            battle_id: loaded_table.battle_id,
            table: loaded_table.table,
            table_store,
            character_service,
            homebrew_service,
            receiver,
            connections_by_id: BTreeMap::new(),
            next_connection_id: 0,
            sent_sheets_by_audience: BTreeMap::new(),
            automatic_step_at: None,
            empty_since: Instant::now(),
            is_closed: false,
        };
        tokio::spawn(table_actor.run());
        sender
    }

    async fn run(mut self) {
        tracing::info!(room_id = %self.room_id, "a room opened");
        while !self.is_closed {
            self.plan_automatic_step();
            let automatic_step_at: Instant = self.automatic_step_at.unwrap_or_else(Instant::now);
            let empty_until: Instant = self.empty_since + TableActor::EMPTY_LIFETIME;
            tokio::select! {
                command = self.receiver.recv() => match command {
                    Some(command) => self.handle_command(command).await,
                    None => self.is_closed = true,
                },
                () = tokio::time::sleep_until(automatic_step_at),
                    if self.automatic_step_at.is_some() => self.play_automatic_step().await,
                () = tokio::time::sleep_until(empty_until),
                    if self.connections_by_id.is_empty() => self.is_closed = true,
            }
            self.forget_lost_connections();
        }
        tracing::info!(room_id = %self.room_id, "a room closed");
    }

    async fn handle_command(&mut self, command: TableCommand) {
        match command {
            TableCommand::Connect {
                user_id,
                known_log,
                sender,
                reply,
            } => {
                if let Some(connection_id) = self.connect(user_id, known_log, sender) {
                    reply.send(TableConnection { connection_id }).ok();
                }
            }
            TableCommand::Disconnect { connection_id } => {
                self.connections_by_id.remove(&connection_id);
                self.update_presence();
            }
            TableCommand::Request {
                connection_id,
                request_id,
                request,
            } => {
                self.handle_request(connection_id, request_id, request)
                    .await
            }
            TableCommand::Preview {
                connection_id,
                request_id,
                preview_request,
                is_free,
            } => self.answer_preview(connection_id, request_id, &preview_request, is_free),
            TableCommand::Point {
                connection_id,
                pointer,
            } => self.share_pointer(connection_id, pointer),
            TableCommand::TakeSnapshot { reply } => {
                reply.send(self.table.take_snapshot()).ok();
            }
            TableCommand::RefreshMembers => self.refresh_members().await,
            TableCommand::Close => self.close(TableActor::LOST_ROOM_MESSAGE),
        }
    }

    fn connect(
        &mut self,
        user_id: UserID,
        known_log: Option<KnownLog>,
        sender: mpsc::Sender<Utf8Bytes>,
    ) -> Option<u64> {
        let audience: Audience = Audience::of(self.table.member(user_id)?);
        let connection_id: u64 = self.next_connection_id;
        self.next_connection_id += 1;
        self.connections_by_id
            .insert(connection_id, Connection::new(user_id, audience, sender));
        self.update_presence();
        self.welcome(connection_id, known_log);
        Some(connection_id)
    }

    fn welcome(&mut self, connection_id: u64, known_log: Option<KnownLog>) {
        let connection: &Connection = match self.connections_by_id.get(&connection_id) {
            Some(connection) => connection,
            None => return,
        };
        let audience: Audience = connection.audience;
        let member: RoomMember = match self.table.member(connection.user_id) {
            Some(member) => member.clone(),
            None => return,
        };
        let welcome: ServerMessage = ServerMessage::Welcome {
            member,
            room: self.table.room_view(audience),
            table: Box::new(self.table.view_for(audience)),
            sheets: self.table.sheets_for(audience),
            log: self.table.log_for(audience, known_log),
            strokes: self.table.strokes_for(audience),
        };
        self.send_to(connection_id, &welcome);
    }

    async fn handle_request(&mut self, connection_id: u64, request_id: u32, request: TableRequest) {
        let user_id: UserID = match self.connections_by_id.get(&connection_id) {
            Some(connection) => connection.user_id,
            None => return,
        };
        let loaded_creature: Option<LoadedCreature> =
            match self.table.creature_needed_for(user_id, &request) {
                Some(creature_reference) => self.load_creature(creature_reference).await,
                None => None,
            };
        match self.table.handle(user_id, request, loaded_creature) {
            Ok(changes) => {
                if self.save_and_share(changes).await {
                    self.send_to(
                        connection_id,
                        &ServerMessage::RequestAccepted { request_id },
                    );
                }
            }
            Err(problem) => self.send_to(
                connection_id,
                &ServerMessage::RequestRejected {
                    request_id,
                    message: problem.to_string(),
                },
            ),
        }
    }

    fn answer_preview(
        &mut self,
        connection_id: u64,
        request_id: u32,
        preview_request: &PreviewRequest,
        is_free: bool,
    ) {
        let user_id: UserID = match self.connections_by_id.get(&connection_id) {
            Some(connection) => connection.user_id,
            None => return,
        };
        let preview: Preview = match self.table.preview(user_id, preview_request, is_free) {
            Ok(preview) => preview,
            Err(problem) => Preview {
                problem: Some(problem.to_string()),
                ..Preview::default()
            },
        };
        self.send_to(
            connection_id,
            &ServerMessage::PreviewReady {
                request_id,
                preview,
            },
        );
    }

    async fn play_automatic_step(&mut self) {
        self.automatic_step_at = None;
        match self.table.play_automatic_step() {
            Ok(changes) => {
                self.save_and_share(changes).await;
            }
            Err(problem) => {
                tracing::error!(room_id = %self.room_id, %problem, "an automatic step failed");
                self.save_and_share(vec![TableChange::SettingsChanged])
                    .await;
            }
        }
    }

    fn plan_automatic_step(&mut self) {
        let is_step_due: bool = !self.connections_by_id.is_empty()
            && self.table.next_automatic_combatant_id().is_some();
        if !is_step_due {
            self.automatic_step_at = None;
        } else if self.automatic_step_at.is_none() {
            self.automatic_step_at = Some(Instant::now() + TableActor::AUTOMATIC_STEP_DELAY);
        }
    }

    async fn refresh_members(&mut self) {
        let members: Vec<RoomMember> = match self.table_store.load_members(self.room_id).await {
            Ok(members) => members,
            Err(error) => {
                self.fail(&error);
                return;
            }
        };
        let changes: Vec<TableChange> = self.table.set_members(members);
        if !self.save_and_share(changes).await {
            return;
        }

        let connection_ids: Vec<u64> = self.connections_by_id.keys().copied().collect();
        for connection_id in connection_ids {
            let user_id: UserID = self.connections_by_id[&connection_id].user_id;
            let is_member: bool = self.table.member(user_id).is_some();
            if is_member {
                self.welcome(connection_id, None);
            } else {
                self.send_to(
                    connection_id,
                    &ServerMessage::Refused {
                        message: TableActor::REMOVED_MESSAGE.to_string(),
                    },
                );
                self.connections_by_id.remove(&connection_id);
            }
        }
        self.update_presence();
    }

    async fn load_creature(&self, creature_reference: CreatureReference) -> Option<LoadedCreature> {
        let loading: Result<LoadedCreature, ApiError> = match creature_reference {
            CreatureReference::Character {
                owner_id,
                character_id,
            } => {
                self.character_service
                    .load_creature(owner_id, character_id)
                    .await
            }
            CreatureReference::HomebrewMonster {
                owner_id,
                homebrew_monster_id,
            } => {
                self.homebrew_service
                    .load_creature(owner_id, homebrew_monster_id)
                    .await
            }
        };
        match loading {
            Ok(loaded_creature) => Some(loaded_creature),
            Err(error) => {
                tracing::warn!(?creature_reference, %error, "a creature could not be loaded");
                None
            }
        }
    }

    async fn save_and_share(&mut self, changes: Vec<TableChange>) -> bool {
        if !changes.is_empty() {
            match self
                .table_store
                .save(self.room_id, self.battle_id, &self.table, &changes)
                .await
            {
                Ok(battle_id) => self.battle_id = battle_id,
                Err(error) => {
                    self.fail(&error);
                    return false;
                }
            }
        }
        self.share(&changes);
        true
    }

    fn share(&mut self, changes: &[TableChange]) {
        let mut is_table_changed: bool = false;
        for change in changes {
            match change {
                TableChange::StepRecorded { first_event_index } => {
                    self.share_log(Some(*first_event_index));
                    is_table_changed = true;
                }
                TableChange::EventsReplaced { .. } | TableChange::BattleReplaced => {
                    self.share_log(None);
                    is_table_changed = true;
                }
                TableChange::SettingsChanged => is_table_changed = true,
                TableChange::StrokeDrawn { stroke_id } => self.share_stroke(*stroke_id),
                TableChange::StrokesErased { stroke_ids } => {
                    self.send_to_all(&ServerMessage::StrokesErased {
                        stroke_ids: stroke_ids.clone(),
                    });
                }
                TableChange::StrokesReplaced | TableChange::CurtainMoved => {
                    self.share_all_strokes();
                }
                TableChange::ScenesReplaced => is_table_changed = true,
            }
        }
        if is_table_changed {
            self.share_table();
        }
    }

    fn share_table(&mut self) {
        for audience in Audience::ALL {
            let sheets: Vec<CombatantSheet> = self.table.sheets_for(audience);
            if self.sent_sheets_by_audience.get(&audience) != Some(&sheets) {
                self.send_to_audience(
                    audience,
                    &ServerMessage::SheetsChanged {
                        sheets: sheets.clone(),
                    },
                );
                self.sent_sheets_by_audience.insert(audience, sheets);
            }
            let table_changed: ServerMessage = ServerMessage::TableChanged {
                table: Box::new(self.table.view_for(audience)),
            };
            self.send_to_audience(audience, &table_changed);
        }
    }

    fn share_log(&mut self, first_event_index: Option<usize>) {
        for audience in Audience::ALL {
            let known_log: Option<KnownLog> =
                first_event_index.map(|next_sequence: usize| KnownLog {
                    version: self.table.battle_log().version(),
                    next_sequence,
                });
            let log: LogView = self.table.log_for(audience, known_log);
            self.send_to_audience(audience, &ServerMessage::LogChanged { log });
        }
    }

    fn share_stroke(&mut self, stroke_id: u32) {
        for audience in Audience::ALL {
            let drawn_stroke: Option<Stroke> = self
                .table
                .strokes_for(audience)
                .into_iter()
                .find(|stroke: &Stroke| stroke.stroke_id == stroke_id);
            if let Some(stroke) = drawn_stroke {
                self.send_to_audience(audience, &ServerMessage::StrokeDrawn { stroke });
            }
        }
    }

    fn share_all_strokes(&mut self) {
        for audience in Audience::ALL {
            let strokes: Vec<Stroke> = self.table.strokes_for(audience);
            self.send_to_audience(audience, &ServerMessage::StrokesReplaced { strokes });
        }
    }

    fn share_pointer(&mut self, connection_id: u64, pointer: Pointer) {
        let connection: &mut Connection = match self.connections_by_id.get_mut(&connection_id) {
            Some(connection) => connection,
            None => return,
        };
        if !connection.can_point_again() {
            return;
        }
        let user_id: UserID = connection.user_id;
        let shared_pointer: Option<SharedPointer> = self
            .table
            .member(user_id)
            .and_then(|member: &RoomMember| self.table.share_pointer(member, pointer));
        if let Some(shared_pointer) = shared_pointer {
            let is_for_everyone: bool = !self.table.settings().is_curtain_drawn;
            let pointed: ServerMessage = ServerMessage::Pointed { shared_pointer };
            if is_for_everyone {
                self.send_to_all(&pointed);
            } else {
                self.send_to_audience(Audience::DungeonMaster, &pointed);
            }
        }
    }

    fn update_presence(&mut self) {
        if self.connections_by_id.is_empty() {
            self.empty_since = Instant::now();
        }
        let mut connected_user_ids: BTreeSet<UserID> = BTreeSet::new();
        for connection in self.connections_by_id.values() {
            connected_user_ids.insert(connection.user_id);
        }
        self.table.set_connected_users(connected_user_ids);
        self.share_table();
    }

    fn forget_lost_connections(&mut self) {
        let connection_count: usize = self.connections_by_id.len();
        self.connections_by_id
            .retain(|_, connection: &mut Connection| !connection.is_lost());
        if self.connections_by_id.len() < connection_count {
            self.update_presence();
        }
    }

    fn fail(&mut self, error: &ApiError) {
        tracing::error!(room_id = %self.room_id, ?error, "a room could not reach the database");
        self.connections_by_id.clear();
        self.is_closed = true;
    }

    fn close(&mut self, reason: &str) {
        self.send_to_all(&ServerMessage::Refused {
            message: reason.to_string(),
        });
        self.connections_by_id.clear();
        self.is_closed = true;
    }

    fn send_to(&mut self, connection_id: u64, message: &ServerMessage) {
        if let Some(text) = TableActor::write(message)
            && let Some(connection) = self.connections_by_id.get_mut(&connection_id)
        {
            connection.send(text);
        }
    }

    fn send_to_audience(&mut self, audience: Audience, message: &ServerMessage) {
        if let Some(text) = TableActor::write(message) {
            for connection in self.connections_by_id.values_mut() {
                if connection.audience == audience {
                    connection.send(text.clone());
                }
            }
        }
    }

    fn send_to_all(&mut self, message: &ServerMessage) {
        for audience in Audience::ALL {
            self.send_to_audience(audience, message);
        }
    }

    fn write(message: &ServerMessage) -> Option<Utf8Bytes> {
        match serde_json::to_string(message) {
            Ok(text) => Some(Utf8Bytes::from(text)),
            Err(error) => {
                tracing::error!(%error, "a message could not be written");
                None
            }
        }
    }
}
