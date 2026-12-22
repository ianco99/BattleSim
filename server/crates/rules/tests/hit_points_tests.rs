use rules::combatants::HitPoints;

#[test]
fn starts_at_maximum() {
    let hit_points: HitPoints = HitPoints::new(12);
    assert_eq!(hit_points.current(), 12);
    assert_eq!(hit_points.maximum(), 12);
    assert!(!hit_points.is_at_zero());
}

#[test]
fn damage_reduces_current_hit_points() {
    let hit_points: HitPoints = HitPoints::new(12).after_damage(5);
    assert_eq!(hit_points.current(), 7);
}

#[test]
fn damage_beyond_current_hit_points_stops_at_zero() {
    let hit_points: HitPoints = HitPoints::new(12).after_damage(50);
    assert_eq!(hit_points.current(), 0);
    assert!(hit_points.is_at_zero());
}

#[test]
fn healing_cannot_exceed_maximum() {
    let hit_points: HitPoints = HitPoints::new(12).after_damage(5).after_healing(20);
    assert_eq!(hit_points.current(), 12);
}

#[test]
fn healing_brings_a_creature_back_from_zero() {
    let hit_points: HitPoints = HitPoints::new(12).after_damage(12).after_healing(3);
    assert_eq!(hit_points.current(), 3);
    assert!(!hit_points.is_at_zero());
}

#[test]
fn the_original_value_is_left_untouched() {
    let full_hit_points: HitPoints = HitPoints::new(12);
    let damaged_hit_points: HitPoints = full_hit_points.after_damage(5);
    assert_eq!(full_hit_points.current(), 12);
    assert_eq!(damaged_hit_points.current(), 7);
}

#[test]
fn setting_current_hit_points_is_capped_at_maximum() {
    assert_eq!(HitPoints::new(12).with_current(4).current(), 4);
    assert_eq!(HitPoints::new(12).with_current(40).current(), 12);
}
