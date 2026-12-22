use serde::de::DeserializeOwned;

use crate::ContentProblem;

pub trait ContentEntry: DeserializeOwned {
    const FOLDER_NAME: &'static str;

    fn id(&self) -> &str;

    fn check(&self) -> Result<(), ContentProblem>;
}
