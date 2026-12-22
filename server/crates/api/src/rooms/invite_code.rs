use rand::TryRng;
use rand::rngs::SysRng;

use crate::ApiError;

pub struct InviteCode {
    text: String,
}

impl InviteCode {
    const LENGTH: usize = 8;
    const LETTERS: &'static [u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    const FIRST_UNEVEN_BYTE: usize = 256 - 256 % InviteCode::LETTERS.len();

    pub fn generate() -> Result<InviteCode, ApiError> {
        let mut text: String = String::new();
        while text.len() < InviteCode::LENGTH {
            let mut random_bytes: [u8; InviteCode::LENGTH] = [0; InviteCode::LENGTH];
            SysRng
                .try_fill_bytes(&mut random_bytes)
                .map_err(ApiError::internal)?;
            for random_byte in random_bytes {
                let letter_number: usize = usize::from(random_byte);
                if letter_number < InviteCode::FIRST_UNEVEN_BYTE && text.len() < InviteCode::LENGTH
                {
                    text.push(char::from(
                        InviteCode::LETTERS[letter_number % InviteCode::LETTERS.len()],
                    ));
                }
            }
        }
        Ok(InviteCode { text })
    }

    pub fn from_text(text: &str) -> InviteCode {
        InviteCode {
            text: text.trim().to_uppercase(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}
