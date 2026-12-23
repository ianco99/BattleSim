use std::collections::BTreeMap;
use std::sync::Arc;

use tokio::sync::{Mutex, mpsc, oneshot};

use crate::ApiError;
use crate::characters::CharacterService;
use crate::homebrew::HomebrewService;
use crate::rooms::RoomID;
use crate::simulations::BattleSnapshot;
use crate::tables::{LoadedTable, SnapshotReply, TableActor, TableCommand, TableStore};

pub struct TableRegistry {
    table_store: Arc<TableStore>,
    character_service: Arc<CharacterService>,
    homebrew_service: Arc<HomebrewService>,
    senders_by_room_id: Mutex<BTreeMap<RoomID, mpsc::Sender<TableCommand>>>,
}

impl TableRegistry {
    pub fn new(
        table_store: Arc<TableStore>,
        character_service: Arc<CharacterService>,
        homebrew_service: Arc<HomebrewService>,
    ) -> TableRegistry {
        TableRegistry {
            table_store,
            character_service,
            homebrew_service,
            senders_by_room_id: Mutex::new(BTreeMap::new()),
        }
    }

    pub async fn open(&self, room_id: RoomID) -> Result<mpsc::Sender<TableCommand>, ApiError> {
        let mut senders_by_room_id = self.senders_by_room_id.lock().await;
        senders_by_room_id.retain(|_, sender: &mut mpsc::Sender<TableCommand>| !sender.is_closed());
        if let Some(sender) = senders_by_room_id.get(&room_id) {
            return Ok(sender.clone());
        }

        let loaded_table: LoadedTable = self.table_store.load(room_id).await?;
        let sender: mpsc::Sender<TableCommand> = TableActor::spawn(
            room_id,
            loaded_table,
            Arc::clone(&self.table_store),
            Arc::clone(&self.character_service),
            Arc::clone(&self.homebrew_service),
        );
        senders_by_room_id.insert(room_id, sender.clone());
        Ok(sender)
    }

    pub async fn take_snapshot(&self, room_id: RoomID) -> Result<BattleSnapshot, ApiError> {
        let sender: mpsc::Sender<TableCommand> = self.open(room_id).await?;
        let (reply, snapshot): (
            oneshot::Sender<SnapshotReply>,
            oneshot::Receiver<SnapshotReply>,
        ) = oneshot::channel();
        sender
            .send(TableCommand::TakeSnapshot { reply })
            .await
            .map_err(ApiError::internal)?;
        snapshot
            .await
            .map_err(ApiError::internal)?
            .map_err(ApiError::invalid_input)
    }

    pub async fn refresh_members(&self, room_id: RoomID) {
        self.send_if_open(room_id, TableCommand::RefreshMembers)
            .await;
    }

    pub async fn close(&self, room_id: RoomID) {
        self.send_if_open(room_id, TableCommand::Close).await;
    }

    async fn send_if_open(&self, room_id: RoomID, command: TableCommand) {
        let sender: Option<mpsc::Sender<TableCommand>> =
            self.senders_by_room_id.lock().await.get(&room_id).cloned();
        if let Some(sender) = sender {
            sender.send(command).await.ok();
        }
    }
}
