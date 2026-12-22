use rules::battlefields::{Battlefield, GridBattlefield, Position, SketchBattlefield};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::tables::TableProblem;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BattlefieldSettings {
    Grid {
        columns: u32,
        rows: u32,
    },
    Sketch {
        width_in_feet: u32,
        height_in_feet: u32,
    },
}

impl BattlefieldSettings {
    pub const DEFAULT: BattlefieldSettings = BattlefieldSettings::Grid {
        columns: 24,
        rows: 16,
    };
    const FEET_PER_CELL: u32 = 5;
    const SHORTEST_SIDE_IN_FEET: u32 = 20;
    const LONGEST_SIDE_IN_FEET: u32 = 600;

    pub fn check(&self) -> Result<(), TableProblem> {
        for side_in_feet in [self.width_in_feet(), self.height_in_feet()] {
            if !(BattlefieldSettings::SHORTEST_SIDE_IN_FEET
                ..=BattlefieldSettings::LONGEST_SIDE_IN_FEET)
                .contains(&side_in_feet)
            {
                return Err(TableProblem::BattlefieldSize {
                    shortest_side_in_feet: BattlefieldSettings::SHORTEST_SIDE_IN_FEET,
                    longest_side_in_feet: BattlefieldSettings::LONGEST_SIDE_IN_FEET,
                });
            }
        }
        Ok(())
    }

    pub fn create_battlefield(&self) -> Box<dyn Battlefield> {
        match *self {
            BattlefieldSettings::Grid { columns, rows } => {
                Box::new(GridBattlefield::new(columns, rows))
            }
            BattlefieldSettings::Sketch {
                width_in_feet,
                height_in_feet,
            } => Box::new(SketchBattlefield::new(width_in_feet, height_in_feet)),
        }
    }

    pub fn width_in_feet(&self) -> u32 {
        match *self {
            BattlefieldSettings::Grid { columns, .. } => {
                columns.saturating_mul(BattlefieldSettings::FEET_PER_CELL)
            }
            BattlefieldSettings::Sketch { width_in_feet, .. } => width_in_feet,
        }
    }

    pub fn height_in_feet(&self) -> u32 {
        match *self {
            BattlefieldSettings::Grid { rows, .. } => {
                rows.saturating_mul(BattlefieldSettings::FEET_PER_CELL)
            }
            BattlefieldSettings::Sketch { height_in_feet, .. } => height_in_feet,
        }
    }

    pub fn standing_spots(&self) -> Vec<Position> {
        let mut standing_spots: Vec<Position> = Vec::new();
        for column in 0..self.width_in_feet() / BattlefieldSettings::FEET_PER_CELL {
            for row in 0..self.height_in_feet() / BattlefieldSettings::FEET_PER_CELL {
                standing_spots.push(Position::new(
                    column * BattlefieldSettings::FEET_PER_CELL,
                    row * BattlefieldSettings::FEET_PER_CELL,
                ));
            }
        }
        standing_spots
    }
}
