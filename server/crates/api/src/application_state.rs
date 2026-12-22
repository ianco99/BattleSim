use std::sync::Arc;

use axum::extract::FromRef;
use content::ContentError;
use sqlx::PgPool;

use crate::ServerConfiguration;
use crate::accounts::AccountService;
use crate::characters::CharacterService;
use crate::compendium::Compendium;

#[derive(Clone, FromRef)]
pub struct ApplicationState {
    pub configuration: Arc<ServerConfiguration>,
    pub compendium: Arc<Compendium>,
    pub account_service: Arc<AccountService>,
    pub character_service: Arc<CharacterService>,
}

impl ApplicationState {
    pub fn create(
        configuration: ServerConfiguration,
        database: PgPool,
    ) -> Result<ApplicationState, ContentError> {
        let compendium: Arc<Compendium> =
            Arc::new(Compendium::load(&configuration.content_folder)?);
        let account_service: Arc<AccountService> = Arc::new(AccountService::new(database.clone()));
        let character_service: Arc<CharacterService> = Arc::new(CharacterService::new(
            database.clone(),
            Arc::clone(&compendium),
        ));

        Ok(ApplicationState {
            configuration: Arc::new(configuration),
            compendium,
            account_service,
            character_service,
        })
    }
}
