pub trait DieSource: Send + Sync {
    fn roll_die(&mut self, die_sides: u32) -> u32;
}
