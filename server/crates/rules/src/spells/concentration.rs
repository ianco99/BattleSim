#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Concentration {
    pub spell_index: usize,
    pub last_round: u32,
}
