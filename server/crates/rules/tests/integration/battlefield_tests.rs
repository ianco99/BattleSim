use rules::battlefields::{
    Battlefield, GridBattlefield, Position, PositionError, SketchBattlefield,
};

#[test]
fn grid_distance_counts_every_diagonal_square_as_five_feet() {
    let grid: GridBattlefield = GridBattlefield::new(10, 10);

    assert_eq!(
        grid.distance_in_feet(Position::new(0, 0), Position::new(15, 10)),
        15
    );
    assert_eq!(
        grid.distance_in_feet(Position::new(20, 5), Position::new(5, 5)),
        15
    );
    assert_eq!(
        grid.distance_in_feet(Position::new(5, 5), Position::new(5, 5)),
        0
    );
}

#[test]
fn grid_steps_go_one_cell_at_a_time_and_end_at_the_destination() {
    let grid: GridBattlefield = GridBattlefield::new(10, 10);

    assert_eq!(
        grid.steps_between(Position::new(0, 0), Position::new(15, 5)),
        vec![
            Position::new(5, 0),
            Position::new(10, 5),
            Position::new(15, 5)
        ]
    );

    let destination: Position = Position::new(35, 15);
    let steps: Vec<Position> = grid.steps_between(Position::new(0, 0), destination);
    let mut previous_step: Position = Position::new(0, 0);
    for step in &steps {
        assert_eq!(grid.distance_in_feet(previous_step, *step), 5);
        assert_eq!(grid.check_position(*step), Ok(()));
        previous_step = *step;
    }
    assert_eq!(steps.len(), 7);
    assert_eq!(steps.last(), Some(&destination));
}

#[test]
fn grid_positions_must_sit_on_a_cell() {
    let grid: GridBattlefield = GridBattlefield::new(10, 10);

    assert_eq!(grid.check_position(Position::new(15, 40)), Ok(()));
    assert_eq!(
        grid.check_position(Position::new(3, 0)),
        Err(PositionError::NotOnGrid {
            position: Position::new(3, 0)
        })
    );
}

#[test]
fn grid_positions_must_be_inside_the_grid() {
    let grid: GridBattlefield = GridBattlefield::new(4, 3);

    assert_eq!(grid.width_in_feet(), 20);
    assert_eq!(grid.height_in_feet(), 15);
    assert_eq!(grid.check_position(Position::new(15, 10)), Ok(()));
    assert_eq!(
        grid.check_position(Position::new(20, 0)),
        Err(PositionError::OutsideBattlefield {
            position: Position::new(20, 0)
        })
    );
    assert_eq!(
        grid.check_position(Position::new(0, 15)),
        Err(PositionError::OutsideBattlefield {
            position: Position::new(0, 15)
        })
    );
}

#[test]
fn a_cell_position_is_its_column_and_row_times_five_feet() {
    assert_eq!(
        GridBattlefield::position_of_cell(3, 7),
        Position::new(15, 35)
    );
}

#[test]
fn sketch_distance_is_the_straight_line_rounded_to_the_nearest_foot() {
    let sketch: SketchBattlefield = SketchBattlefield::new(100, 100);
    let origin: Position = Position::new(0, 0);

    assert_eq!(sketch.distance_in_feet(origin, Position::new(30, 40)), 50);
    assert_eq!(sketch.distance_in_feet(origin, Position::new(5, 5)), 7);
    assert_eq!(sketch.distance_in_feet(origin, Position::new(2, 2)), 3);
    assert_eq!(sketch.distance_in_feet(origin, Position::new(1, 1)), 1);
}

#[test]
fn sketch_steps_are_spaced_evenly_and_end_at_the_destination() {
    let sketch: SketchBattlefield = SketchBattlefield::new(100, 100);

    assert_eq!(
        sketch.steps_between(Position::new(0, 0), Position::new(0, 12)),
        vec![
            Position::new(0, 4),
            Position::new(0, 8),
            Position::new(0, 12)
        ]
    );

    let destination: Position = Position::new(30, 30);
    let steps: Vec<Position> = sketch.steps_between(Position::new(0, 0), destination);
    assert_eq!(steps.len(), 9);
    assert_eq!(steps.last(), Some(&destination));
}

#[test]
fn sketch_positions_can_be_anywhere_inside_its_edges() {
    let sketch: SketchBattlefield = SketchBattlefield::new(60, 40);

    assert_eq!(sketch.check_position(Position::new(37, 13)), Ok(()));
    assert_eq!(sketch.check_position(Position::new(60, 40)), Ok(()));
    assert_eq!(
        sketch.check_position(Position::new(61, 0)),
        Err(PositionError::OutsideBattlefield {
            position: Position::new(61, 0)
        })
    );
}

#[test]
fn standing_still_takes_no_steps() {
    let position: Position = Position::new(10, 10);

    assert!(
        GridBattlefield::new(10, 10)
            .steps_between(position, position)
            .is_empty()
    );
    assert!(
        SketchBattlefield::new(100, 100)
            .steps_between(position, position)
            .is_empty()
    );
}
