use rules::battlefields::{
    AreaOfEffect, AreaShape, Battlefield, GridBattlefield, MapPoint, OccupiedSpace, Position,
    PositionError, SketchBattlefield,
};

const FIREBALL: AreaShape = AreaShape::Sphere { radius_in_feet: 20 };
const BURNING_HANDS: AreaShape = AreaShape::Cone { length_in_feet: 15 };
const LIGHTNING_BOLT: AreaShape = AreaShape::Line {
    length_in_feet: 100,
    width_in_feet: 5,
};
const GRID_SIZE: u32 = 30;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

fn covered_cells(area_of_effect: AreaOfEffect) -> Vec<(u32, u32)> {
    let grid: GridBattlefield = GridBattlefield::new(GRID_SIZE, GRID_SIZE);
    let mut covered_cells: Vec<(u32, u32)> = Vec::new();
    for column in 0..GRID_SIZE {
        for row in 0..GRID_SIZE {
            if area_of_effect.covers(grid.middle_of_space(cell(column, row))) {
                covered_cells.push((column, row));
            }
        }
    }
    covered_cells
}

fn aimed(shape: AreaShape, from: Position, toward: Position) -> AreaOfEffect {
    let grid: GridBattlefield = GridBattlefield::new(GRID_SIZE, GRID_SIZE);
    AreaOfEffect::new(
        shape,
        grid.middle_of_space(from),
        grid.middle_of_space(toward),
    )
}

#[test]
fn a_sphere_on_the_grid_is_round_around_the_corner_it_is_centered_on() {
    let center: MapPoint = MapPoint::at(Position::new(50, 50));

    let cells: Vec<(u32, u32)> = covered_cells(AreaOfEffect::new(FIREBALL, center, center));

    assert_eq!(cells.len(), 52);
    for covered_cell in [(6, 9), (6, 10), (13, 9), (13, 10), (9, 6), (7, 7), (12, 12)] {
        assert!(cells.contains(&covered_cell), "{covered_cell:?}");
    }
    for missed_cell in [(6, 6), (13, 13), (6, 7), (5, 9), (14, 10)] {
        assert!(!cells.contains(&missed_cell), "{missed_cell:?}");
    }
}

#[test]
fn a_sphere_on_a_sketch_reaches_exactly_its_radius() {
    let sketch: SketchBattlefield = SketchBattlefield::new(200, 200);
    let center: MapPoint = MapPoint::at(Position::new(100, 100));
    let area_of_effect: AreaOfEffect = AreaOfEffect::new(FIREBALL, center, center);

    assert!(area_of_effect.covers(sketch.middle_of_space(Position::new(120, 100))));
    assert!(area_of_effect.covers(sketch.middle_of_space(Position::new(112, 116))));
    assert!(!area_of_effect.covers(sketch.middle_of_space(Position::new(121, 100))));
    assert!(!area_of_effect.covers(sketch.middle_of_space(Position::new(113, 116))));
}

#[test]
fn a_straight_cone_widens_with_the_distance_and_leaves_out_its_origin() {
    let cells: Vec<(u32, u32)> = covered_cells(aimed(BURNING_HANDS, cell(10, 10), cell(11, 10)));

    assert_eq!(
        cells,
        vec![
            (11, 10),
            (12, 9),
            (12, 10),
            (12, 11),
            (13, 9),
            (13, 10),
            (13, 11)
        ]
    );
}

#[test]
fn a_diagonal_cone_points_to_the_corner() {
    let cells: Vec<(u32, u32)> = covered_cells(aimed(BURNING_HANDS, cell(10, 10), cell(7, 7)));

    assert_eq!(cells, vec![(7, 9), (8, 8), (8, 9), (9, 7), (9, 8), (9, 9)]);
}

#[test]
fn how_far_away_the_aim_is_does_not_change_the_area() {
    assert_eq!(
        covered_cells(aimed(BURNING_HANDS, cell(10, 10), cell(11, 10))),
        covered_cells(aimed(BURNING_HANDS, cell(10, 10), cell(29, 10)))
    );
}

#[test]
fn a_straight_line_covers_one_row_up_to_its_length() {
    let cells: Vec<(u32, u32)> = covered_cells(aimed(LIGHTNING_BOLT, cell(2, 10), cell(3, 10)));

    let mut expected_cells: Vec<(u32, u32)> = Vec::new();
    for column in 3..=22 {
        expected_cells.push((column, 10));
    }
    assert_eq!(cells, expected_cells);
}

#[test]
fn a_diagonal_line_covers_only_the_diagonal() {
    let cells: Vec<(u32, u32)> = covered_cells(aimed(LIGHTNING_BOLT, cell(2, 2), cell(3, 3)));

    assert_eq!(cells.len(), 14);
    for (column, row) in cells {
        assert_eq!(column, row);
    }
}

#[test]
fn a_grid_measures_the_range_to_a_corner_from_the_nearest_side_of_the_space() {
    let grid: GridBattlefield = GridBattlefield::new(GRID_SIZE, GRID_SIZE);
    let caster_space: OccupiedSpace = OccupiedSpace::new(cell(10, 10), 5);

    for (point, expected_distance_in_feet) in [
        (Position::new(50, 50), 0),
        (Position::new(55, 55), 0),
        (Position::new(75, 50), 20),
        (Position::new(30, 50), 20),
        (Position::new(50, 100), 45),
    ] {
        assert_eq!(
            grid.distance_to_point_in_feet(caster_space, point),
            expected_distance_in_feet,
            "{point}"
        );
    }
}

#[test]
fn a_point_may_sit_on_the_far_edge_of_the_grid_but_not_past_it() {
    let grid: GridBattlefield = GridBattlefield::new(10, 10);
    let past_the_edge: Position = Position::new(55, 0);
    let between_corners: Position = Position::new(12, 0);

    assert_eq!(grid.check_point(Position::new(50, 50)), Ok(()));
    assert_eq!(
        grid.check_point(past_the_edge),
        Err(PositionError::OutsideBattlefield {
            position: past_the_edge
        })
    );
    assert_eq!(
        grid.check_point(between_corners),
        Err(PositionError::NotOnGrid {
            position: between_corners
        })
    );
}
