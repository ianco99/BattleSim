use std::path::Path;

use axum::body::Bytes;
use content::{ContentError, ContentLibrary};
use rules::rulesets::Edition;

use crate::ApiError;
use crate::compendium::CompendiumView;

pub struct Compendium {
    library_for_srd_51: ContentLibrary,
    library_for_srd_52: ContentLibrary,
}

impl Compendium {
    pub fn load(content_folder: &Path) -> Result<Compendium, ContentError> {
        Ok(Compendium {
            library_for_srd_51: ContentLibrary::load(Edition::Srd51, content_folder)?,
            library_for_srd_52: ContentLibrary::load(Edition::Srd52, content_folder)?,
        })
    }

    pub fn library(&self, edition: Edition) -> &ContentLibrary {
        match edition {
            Edition::Srd51 => &self.library_for_srd_51,
            Edition::Srd52 => &self.library_for_srd_52,
        }
    }

    pub fn write_view(&self, edition: Edition) -> Result<Bytes, ApiError> {
        let view: CompendiumView = CompendiumView::create(self.library(edition));
        let text: Vec<u8> = serde_json::to_vec(&view).map_err(ApiError::internal)?;
        Ok(Bytes::from(text))
    }
}
