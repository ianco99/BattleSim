use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
pub struct OfferedOption {
    pub id: String,
    pub display_name: String,
    pub summary: String,
}
