use serde::{Deserialize, Serialize};

use crate::battlefields::{
    AreaOfEffect, AreaShape, Battlefield, MapPoint, OccupiedSpace, Position,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum AreaPlacement {
    AtPoint {
        center: Position,
    },
    AlongWall {
        start: Position,
        toward: Position,
    },
    AroundSource {
        source_space: OccupiedSpace,
    },
    FromSource {
        source_space: OccupiedSpace,
        toward: Position,
    },
}

impl AreaPlacement {
    pub fn source_space(&self) -> Option<OccupiedSpace> {
        match *self {
            AreaPlacement::AtPoint { .. } | AreaPlacement::AlongWall { .. } => None,
            AreaPlacement::AroundSource { source_space }
            | AreaPlacement::FromSource { source_space, .. } => Some(source_space),
        }
    }

    pub fn following(&self, new_source_space: OccupiedSpace) -> AreaPlacement {
        match *self {
            AreaPlacement::AtPoint { .. } | AreaPlacement::AlongWall { .. } => *self,
            AreaPlacement::AroundSource { .. } => AreaPlacement::AroundSource {
                source_space: new_source_space,
            },
            AreaPlacement::FromSource {
                source_space,
                toward,
            } => AreaPlacement::FromSource {
                source_space: new_source_space,
                toward: toward
                    .moved_along(source_space.position(), new_source_space.position())
                    .unwrap_or(toward),
            },
        }
    }

    pub fn is_covering(
        &self,
        shape: AreaShape,
        space: OccupiedSpace,
        battlefield: &dyn Battlefield,
    ) -> bool {
        let area_of_effect: AreaOfEffect = match *self {
            AreaPlacement::AroundSource { source_space } => {
                return battlefield.distance_between_spaces(source_space, space)
                    <= shape.reach_in_feet();
            }
            AreaPlacement::AtPoint { center } => {
                let center_point: MapPoint = MapPoint::at(center);
                AreaOfEffect::new(shape, center_point, center_point)
            }
            AreaPlacement::AlongWall { start, toward } => AreaOfEffect::new(
                shape,
                battlefield.middle_of_space(start),
                battlefield.middle_of_space(toward),
            ),
            AreaPlacement::FromSource {
                source_space,
                toward,
            } => {
                let aimed_point: MapPoint = battlefield.middle_of_space(toward);
                AreaOfEffect::new(
                    shape,
                    battlefield.point_nearest_to(source_space, aimed_point),
                    aimed_point,
                )
            }
        };
        for point in battlefield.points_in_space(space) {
            if area_of_effect.covers(point) {
                return true;
            }
        }
        false
    }
}
