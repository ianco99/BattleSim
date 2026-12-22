#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadiedResponse {
    Attack { attack_index: usize },
    Move,
}
