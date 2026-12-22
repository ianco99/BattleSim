use serde::Deserialize;
use ts_rs::TS;

use crate::ApiError;

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl Credentials {
    const SHORTEST_USERNAME: usize = 3;
    const LONGEST_USERNAME: usize = 24;
    const SHORTEST_PASSWORD: usize = 8;
    const LONGEST_PASSWORD: usize = 128;
    const USERNAME_SYMBOLS: [char; 2] = ['-', '_'];

    pub fn check_for_registration(&self) -> Result<(), ApiError> {
        let username_length: usize = self.username.chars().count();
        if !(Credentials::SHORTEST_USERNAME..=Credentials::LONGEST_USERNAME)
            .contains(&username_length)
        {
            return Err(ApiError::invalid_input(format!(
                "A username has {} to {} characters",
                Credentials::SHORTEST_USERNAME,
                Credentials::LONGEST_USERNAME
            )));
        }
        for character in self.username.chars() {
            if !character.is_ascii_alphanumeric()
                && !Credentials::USERNAME_SYMBOLS.contains(&character)
            {
                return Err(ApiError::invalid_input(
                    "A username only has letters, digits, - and _",
                ));
            }
        }

        let password_length: usize = self.password.chars().count();
        if !(Credentials::SHORTEST_PASSWORD..=Credentials::LONGEST_PASSWORD)
            .contains(&password_length)
        {
            return Err(ApiError::invalid_input(format!(
                "A password has {} to {} characters",
                Credentials::SHORTEST_PASSWORD,
                Credentials::LONGEST_PASSWORD
            )));
        }
        Ok(())
    }

    pub fn is_password_too_long(&self) -> bool {
        self.password.chars().count() > Credentials::LONGEST_PASSWORD
    }
}
