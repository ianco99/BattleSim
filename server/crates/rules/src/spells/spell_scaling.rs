use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SpellScaling {
    pub additional_dice: u32,
    pub additional_targets: u32,
}
