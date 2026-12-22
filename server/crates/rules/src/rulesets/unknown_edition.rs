use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("There is no edition \"{edition_id}\"")]
pub struct UnknownEdition {
    pub edition_id: String,
}
