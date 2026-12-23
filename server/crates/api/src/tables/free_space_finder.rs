use rules::battlefields::{OccupiedSpace, Position};
use rules::combat::Battle;
use rules::combatants::{CombatantID, CreatureSize, SideID};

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

    pub fn find_starting_spots(
        &self,
        side_id: SideID,
        moving_combatant_ids: &[CombatantID],
        sizes: &[CreatureSize],
    ) -> Vec<Position> {
        let tenths: u32 = if side_id == TableSettings::party_side_id() {
            FreeSpaceFinder::PARTY_TENTHS_OF_THE_WIDTH
        } else {
            FreeSpaceFinder::OTHER_TENTHS_OF_THE_WIDTH
        };
        let starting_point: Position = Position::new(
            self.battlefield.width_in_feet() * tenths / FreeSpaceFinder::TENTHS,
            self.battlefield.height_in_feet() / 2,
        );
        self.find_near(starting_point, moving_combatant_ids, sizes)
    }

    pub fn find_near(
        &self,
        starting_point: Position,
        moving_combatant_ids: &[CombatantID],
        sizes: &[CreatureSize],
    ) -> Vec<Position> {
        let mut spots: Vec<Position> = self.battlefield.standing_spots();
        spots.sort_by_key(|spot: &Position| {
            let horizontal_distance: u32 = spot.horizontal_distance_to(starting_point);
            let vertical_distance: u32 = spot.vertical_distance_to(starting_point);
            horizontal_distance * horizontal_distance + vertical_distance * vertical_distance
        });

        let mut chosen_spaces: Vec<OccupiedSpace> = Vec::new();
        for size in sizes {
            for spot in &spots {
                let space: OccupiedSpace = size.space_at(*spot);
                if self.battle.is_space_free(space, moving_combatant_ids)
                    && !self.is_overlapping_any(space, &chosen_spaces)
                {
                    chosen_spaces.push(space);
                    break;
                }
            }
        }

        let mut free_spots: Vec<Position> = Vec::new();
        for chosen_space in chosen_spaces {
            free_spots.push(chosen_space.position());
        }
        free_spots
    }

    fn is_overlapping_any(&self, space: OccupiedSpace, chosen_spaces: &[OccupiedSpace]) -> bool {
        for chosen_space in chosen_spaces {
            if self
                .battle
                .battlefield()
                .is_overlapping(space, *chosen_space)
            {
                return true;
            }
        }
        false
    }
}
