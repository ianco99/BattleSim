use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellComponents {
    pub is_verbal: bool,
    pub is_somatic: bool,
    #[serde(default)]
    pub material: Option<String>,
}
