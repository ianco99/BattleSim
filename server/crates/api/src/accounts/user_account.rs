use serde::Serialize;
use ts_rs::TS;

use crate::accounts::UserID;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow, TS)]
#[ts(export)]
pub struct UserAccount {
    pub id: UserID,
    pub username: String,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct SignedInAccount {
    pub session_token: String,
    pub user: UserAccount,
}
