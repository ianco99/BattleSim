use std::error::Error;
use std::sync::Arc;

use axum::extract::FromRef;
use content::stat_block_text::StatBlockReader;
use sqlx::PgPool;

use crate::ServerConfiguration;
use crate::accounts::AccountService;
use crate::characters::CharacterService;
use crate::compendium::Compendium;
use crate::homebrew::HomebrewService;
use crate::rooms::{MapService, RoomService};
use crate::simulations::SimulationService;
use crate::tables::{TableRegistry, TableStore};

#[derive(Clone, FromRef)]
pub struct ApplicationState {
    pub configuration: Arc<ServerConfiguration>,
    pub compendium: Arc<Compendium>,
    pub account_service: Arc<AccountService>,
    pub character_service: Arc<CharacterService>,
    pub homebrew_service: Arc<HomebrewService>,
    pub room_service: Arc<RoomService>,
    pub simulation_service: Arc<SimulationService>,
    pub map_service: Arc<MapService>,
    pub table_registry: Arc<TableRegistry>,
}

impl ApplicationState {
    pub fn create(
        configuration: ServerConfiguration,
        database: PgPool,
    ) -> Result<ApplicationState, Box<dyn Error>> {
        let compendium: Arc<Compendium> =
            Arc::new(Compendium::load(&configuration.content_folder)?);
        let account_service: Arc<AccountService> = Arc::new(AccountService::new(database.clone()));
        let character_service: Arc<CharacterService> = Arc::new(CharacterService::new(
            database.clone(),
            Arc::clone(&compendium),
        ));
        let homebrew_service: Arc<HomebrewService> = Arc::new(HomebrewService::new(
            database.clone(),
            Arc::clone(&compendium),
            StatBlockReader::create()?,
        ));
        let room_service: Arc<RoomService> = Arc::new(RoomService::new(database.clone()));
        let map_service: Arc<MapService> = Arc::new(MapService::new(database.clone()));
        let table_store: Arc<TableStore> = Arc::new(TableStore::new(
            database,
            Arc::clone(&compendium),
            Arc::clone(&room_service),
        ));
        let table_registry: Arc<TableRegistry> = Arc::new(TableRegistry::new(
            table_store,
            Arc::clone(&character_service),
            Arc::clone(&homebrew_service),
        ));

        Ok(ApplicationState {
            configuration: Arc::new(configuration),
            compendium,
            account_service,
            character_service,
            homebrew_service,
            room_service,
            simulation_service: Arc::new(SimulationService::create()?),
            map_service,
            table_registry,
        })
    }
}
