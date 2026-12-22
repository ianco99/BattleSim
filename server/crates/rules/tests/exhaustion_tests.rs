mod fixtures;

use fixtures::StatBlockBuilder;
use rules::battlefields::GridBattlefield;
use rules::combat::{
    Battle, BattleEvent, BattlePhase, DungeonMasterCommand, Intent, RuleViolation,
};
use rules::combatants::{Combatant, CombatantID, LifeState, SideID};
use rules::dice::{AdvantageState, DiceRoller};
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const HIT_POINTS: u32 = 25;

struct Duel {
    battle: Battle,
    hero_id: CombatantID,
    monster_id: CombatantID,
}

impl Duel {
    fn start(edition: Edition, extra_die_results: Vec<u32>) -> Duel {
        let mut die_results: Vec<u32> = vec![20, 1];
        die_results.extend(extra_die_results);
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let hero_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Hero")
                    .hit_points(HIT_POINTS)
                    .set_attack_bonus(5)
                    .build(),
                GridBattlefield::position_of_cell(0, 0),
            )
            .unwrap();
        let monster_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Monster").build(),
                GridBattlefield::position_of_cell(1, 0),
            )
            .unwrap();
        battle.start().unwrap();
        Duel {
            battle,
            hero_id,
            monster_id,
        }
    }

    fn exhaust_hero(&mut self, exhaustion_level: u32) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::SetExhaustionLevel {
                combatant_id: self.hero_id,
                exhaustion_level,
            })
    }

    fn hero(&self) -> &Combatant {
        self.battle.combatant(self.hero_id).unwrap()
    }

    fn hero_attack(&mut self) -> (i64, AdvantageState) {
        let events: Vec<BattleEvent> = self
            .battle
            .submit(Intent::Attack {
                attacker_id: self.hero_id,
                target_id: self.monster_id,
                attack_index: 0,
            })
            .unwrap();
        for event in events {
            if let BattleEvent::AttackRolled {
                attack_roll,
                attack_bonus,
                ..
            } = event
            {
                return (attack_bonus, attack_roll.advantage_state());
            }
        }
        panic!("the attack was not rolled");
    }
}

#[test]
fn speed_drops_with_exhaustion_differently_in_each_edition() {
    for (edition, speed_per_level) in [
        (Edition::Srd51, [30, 30, 15, 15, 15, 0]),
        (Edition::Srd52, [30, 25, 20, 15, 10, 5]),
    ] {
        let mut duel: Duel = Duel::start(edition, vec![]);
        for (exhaustion_level, expected_speed) in (0..).zip(speed_per_level) {
            duel.exhaust_hero(exhaustion_level).unwrap();
            assert_eq!(
                duel.hero().speed_in_feet(duel.battle.ruleset()),
                expected_speed,
                "level {exhaustion_level} under {edition}"
            );
        }
    }
}

#[test]
fn exhaustion_2014_gives_attacks_disadvantage_from_level_three() {
    for (exhaustion_level, expected_state) in [
        (2, AdvantageState::Normal),
        (3, AdvantageState::Disadvantage),
    ] {
        let mut duel: Duel = Duel::start(Edition::Srd51, vec![2, 2]);
        duel.exhaust_hero(exhaustion_level).unwrap();
        assert_eq!(duel.hero_attack(), (5, expected_state));
    }
}

#[test]
fn exhaustion_2024_takes_two_from_attack_rolls_per_level() {
    let mut duel: Duel = Duel::start(Edition::Srd52, vec![2]);
    duel.exhaust_hero(3).unwrap();

    assert_eq!(duel.hero_attack(), (5 - 6, AdvantageState::Normal));
}

#[test]
fn exhaustion_2014_halves_the_maximum_hit_points_from_level_four() {
    let mut duel: Duel = Duel::start(Edition::Srd51, vec![]);

    duel.exhaust_hero(4).unwrap();
    assert_eq!(duel.hero().hit_points().maximum(), 12);
    assert_eq!(duel.hero().hit_points().current(), 12);

    duel.exhaust_hero(3).unwrap();
    assert_eq!(duel.hero().hit_points().maximum(), HIT_POINTS);
    assert_eq!(duel.hero().hit_points().current(), 12);
}

#[test]
fn the_sixth_level_kills_in_both_editions() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let mut duel: Duel = Duel::start(edition, vec![]);
        assert_eq!(
            duel.exhaust_hero(7),
            Err(RuleViolation::ExhaustionLevelTooHigh {
                exhaustion_level: 7
            })
        );

        duel.exhaust_hero(6).unwrap();

        assert_eq!(duel.hero().life_state(), LifeState::Dead);
        assert_eq!(
            duel.battle.phase(),
            BattlePhase::Ended {
                winning_side_id: Some(SideID::new(MONSTERS))
            }
        );
    }
}
