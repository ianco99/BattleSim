use rules::battlefields::Position;
use rules::combat::Battle;
use rules::combatants::{CombatantID, SideID};

use crate::tables::{BattlefieldSettings, TableSettings};

pub struct FreeSpaceFinder<'table> {
    battle: &'table Battle,
    battlefield: BattlefieldSettings,
}

impl<'table> FreeSpaceFinder<'table> {
    const PARTY_TENTHS_OF_THE_WIDTH: u32 = 2;
    const OTHER_TENTHS_OF_THE_WIDTH: u32 = 8;
    const TENTHS: u32 = 10;

    pub fn new(battle: &'table Battle, settings: &TableSettings) -> FreeSpaceFinder<'table> {
        FreeSpaceFinder {
            battle,
            battlefield: settings.battlefield,
        }
    }

    pub fn find_starting_spots(&self, side_id: SideID, count: usize) -> Vec<Position> {
        let tenths: u32 = if side_id == TableSettings::party_side_id() {
            FreeSpaceFinder::PARTY_TENTHS_OF_THE_WIDTH
        } else {
            FreeSpaceFinder::OTHER_TENTHS_OF_THE_WIDTH
        };
        let starting_point: Position = Position::new(
            self.battlefield.width_in_feet() * tenths / FreeSpaceFinder::TENTHS,
            self.battlefield.height_in_feet() / 2,
        );
        self.find_near(starting_point, None, count)
    }

    pub fn find_near(
        &self,
        starting_point: Position,
        moving_combatant_id: Option<CombatantID>,
        count: usize,
    ) -> Vec<Position> {
        let mut spots: Vec<Position> = self.battlefield.standing_spots();
        spots.sort_by_key(|spot: &Position| {
            let horizontal_distance: u32 = spot.horizontal_distance_to(starting_point);
            let vertical_distance: u32 = spot.vertical_distance_to(starting_point);
            horizontal_distance * horizontal_distance + vertical_distance * vertical_distance
        });

        let mut free_spots: Vec<Position> = Vec::new();
        for spot in spots {
            if free_spots.len() >= count {
                break;
            }
            if self.battle.is_space_free(spot, moving_combatant_id) {
                free_spots.push(spot);
            }
        }
        free_spots
    }
}
