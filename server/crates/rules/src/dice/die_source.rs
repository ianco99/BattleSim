pub trait DieSource: Send {
    fn roll_die(&mut self, die_sides: u32) -> u32;
}
