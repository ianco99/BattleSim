use rand::TryRng;
use rand::rngs::SysRng;
use sha2::{Digest, Sha256};

use crate::ApiError;

pub struct SessionToken {
    text: String,
}

impl SessionToken {
    const LENGTH_IN_BYTES: usize = 32;

    pub fn generate() -> Result<SessionToken, ApiError> {
        let mut random_bytes: [u8; SessionToken::LENGTH_IN_BYTES] =
            [0; SessionToken::LENGTH_IN_BYTES];
        SysRng
            .try_fill_bytes(&mut random_bytes)
            .map_err(ApiError::internal)?;

        let mut text: String = String::new();
        for random_byte in random_bytes {
            text.push_str(&format!("{random_byte:02x}"));
        }
        Ok(SessionToken { text })
    }

    pub fn from_text(text: &str) -> SessionToken {
        SessionToken {
            text: text.to_string(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn hash(&self) -> Vec<u8> {
        Sha256::digest(self.text.as_bytes()).to_vec()
    }
}
