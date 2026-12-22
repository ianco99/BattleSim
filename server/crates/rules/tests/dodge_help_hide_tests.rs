mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::ActionCost;
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Combatant, CombatantID, SideID, Skill};
use rules::conditions::Condition;
use rules::dice::{AdvantageState, DiceRoller};
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;
const HIT_POINTS: u32 = 50;
const MISSING_ROLL: u32 = 2;

fn cell(column: u32, row: u32) -> Position {
    GridBattlefield::position_of_cell(column, row)
}

struct Brawl {
    battle: Battle,
    scout_id: CombatantID,
    fighter_id: CombatantID,
    ogre_id: CombatantID,
    owl_id: CombatantID,
}

impl Brawl {
    fn start(edition: Edition, extra_die_results: Vec<u32>) -> Brawl {
        let mut die_results: Vec<u32> = vec![20, 15, 10, 5];
        die_results.extend(extra_die_results);
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let scout_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Scout")
                    .hit_points(HIT_POINTS)
                    .skill_proficiency(Skill::Stealth)
                    .build(),
                cell(5, 5),
            )
            .unwrap();
        let fighter_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                StatBlockBuilder::new("Fighter")
                    .hit_points(HIT_POINTS)
                    .build(),
                cell(7, 5),
            )
            .unwrap();
        let ogre_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Ogre").hit_points(HIT_POINTS).build(),
                cell(6, 5),
            )
            .unwrap();
        let owl_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Owl")
                    .hit_points(HIT_POINTS)
                    .wisdom(16)
                    .skill_proficiency(Skill::Perception)
                    .build(),
                cell(5, 6),
            )
            .unwrap();
        battle.start().unwrap();
        Brawl {
            battle,
            scout_id,
            fighter_id,
            ogre_id,
            owl_id,
        }
    }

    fn end_turn(&mut self, combatant_id: CombatantID) {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    fn scout_dodges(&mut self) {
        self.battle
            .submit(Intent::Dodge {
                combatant_id: self.scout_id,
                action_cost: ActionCost::Action,
            })
            .unwrap();
    }

    fn scout_hides(&mut self) -> bool {
        self.battle
            .submit(Intent::Hide {
                combatant_id: self.scout_id,
                action_cost: ActionCost::Action,
            })
            .unwrap();
        self.scout().hiding_stealth_total().is_some()
    }

    fn scout_helps_against(
        &mut self,
        target_id: CombatantID,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Help {
            combatant_id: self.scout_id,
            target_id,
            action_cost: ActionCost::Action,
        })
    }

    fn attack(&mut self, attacker_id: CombatantID, target_id: CombatantID) -> AdvantageState {
        let events: Vec<BattleEvent> = self
            .battle
            .submit(Intent::Attack {
                attacker_id,
                target_id,
                attack_index: 0,
            })
            .unwrap();
        for event in events {
            if let BattleEvent::AttackRolled { attack_roll, .. } = event {
                return attack_roll.advantage_state();
            }
        }
        panic!("the attack was not rolled");
    }

    fn apply_to_scout(&mut self, condition: Condition) {
        self.battle
            .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
                combatant_id: self.scout_id,
                condition,
            })
            .unwrap();
    }

    fn scout(&self) -> &Combatant {
        self.battle.combatant(self.scout_id).unwrap()
    }
}

#[test]
fn attacks_on_a_dodging_creature_have_disadvantage_until_its_next_turn() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![MISSING_ROLL; 2]);
    brawl.scout_dodges();
    brawl.end_turn(brawl.scout_id);
    brawl.end_turn(brawl.fighter_id);

    assert_eq!(
        brawl.attack(brawl.ogre_id, brawl.scout_id),
        AdvantageState::Disadvantage
    );

    brawl.end_turn(brawl.ogre_id);
    brawl.end_turn(brawl.owl_id);
    assert!(!brawl.scout().is_dodging());
}

#[test]
fn dodging_does_not_help_against_an_unseen_attacker() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![MISSING_ROLL; 2]);
    brawl.scout_dodges();
    brawl.apply_to_scout(Condition::Blinded);
    brawl.end_turn(brawl.scout_id);
    brawl.end_turn(brawl.fighter_id);

    assert_eq!(
        brawl.attack(brawl.ogre_id, brawl.scout_id),
        AdvantageState::Advantage
    );
}

#[test]
fn dodging_ends_when_the_creature_is_incapacitated_or_cannot_move() {
    for condition in [Condition::Incapacitated, Condition::Restrained] {
        let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![]);
        brawl.scout_dodges();

        brawl.apply_to_scout(condition);

        assert!(!brawl.scout().is_dodging(), "{condition} while dodging");
    }
}

#[test]
fn help_gives_advantage_to_the_next_attack_of_one_ally() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![MISSING_ROLL; 2]);
    brawl.scout_helps_against(brawl.ogre_id).unwrap();
    brawl.end_turn(brawl.scout_id);

    assert_eq!(
        brawl.attack(brawl.fighter_id, brawl.ogre_id),
        AdvantageState::Advantage
    );
    assert_eq!(brawl.scout().help_target_id(), None);
}

#[test]
fn help_that_nobody_uses_runs_out_at_the_helpers_next_turn() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![]);
    brawl.scout_helps_against(brawl.ogre_id).unwrap();

    for combatant_id in [
        brawl.scout_id,
        brawl.fighter_id,
        brawl.ogre_id,
        brawl.owl_id,
    ] {
        assert_eq!(brawl.scout().help_target_id(), Some(brawl.ogre_id));
        brawl.end_turn(combatant_id);
    }

    assert_eq!(brawl.scout().help_target_id(), None);
}

#[test]
fn help_needs_an_enemy_within_five_feet() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![]);
    assert_eq!(
        brawl.scout_helps_against(brawl.fighter_id),
        Err(RuleViolation::TargetIsNotAnEnemy {
            combatant_id: brawl.scout_id,
            target_id: brawl.fighter_id
        })
    );

    brawl
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::PlaceCombatant {
            combatant_id: brawl.ogre_id,
            position: cell(9, 5),
        })
        .unwrap();
    assert_eq!(
        brawl.scout_helps_against(brawl.ogre_id),
        Err(RuleViolation::TargetTooFarToHelpAgainst {
            target_id: brawl.ogre_id,
            distance_in_feet: 20
        })
    );
}

#[test]
fn hiding_in_2024_needs_a_total_of_fifteen() {
    for (die_result, is_hidden) in [(12, false), (13, true)] {
        let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![die_result]);
        assert_eq!(brawl.scout_hides(), is_hidden, "rolled {die_result} + 2");
    }
}

#[test]
fn hiding_in_2014_depends_on_the_passive_perception_of_each_enemy() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd51, vec![12]);
    assert!(brawl.scout_hides());

    let ogre: &Combatant = brawl.battle.combatant(brawl.ogre_id).unwrap();
    let owl: &Combatant = brawl.battle.combatant(brawl.owl_id).unwrap();
    assert_eq!(ogre.passive_perception(brawl.battle.ruleset()), 10);
    assert_eq!(owl.passive_perception(brawl.battle.ruleset()), 15);
    assert!(brawl.scout().is_hidden_from(ogre, brawl.battle.ruleset()));
    assert!(!brawl.scout().is_hidden_from(owl, brawl.battle.ruleset()));

    let mut brawl: Brawl = Brawl::start(Edition::Srd51, vec![8]);
    assert!(!brawl.scout_hides());
}

#[test]
fn attacks_on_a_hidden_creature_have_disadvantage() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![18, MISSING_ROLL, MISSING_ROLL]);
    brawl.scout_hides();
    brawl.end_turn(brawl.scout_id);
    brawl.end_turn(brawl.fighter_id);

    assert_eq!(
        brawl.attack(brawl.ogre_id, brawl.scout_id),
        AdvantageState::Disadvantage
    );
    assert!(brawl.scout().hiding_stealth_total().is_some());
}

#[test]
fn a_hidden_attacker_has_advantage_once_and_is_then_revealed() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![18, MISSING_ROLL, MISSING_ROLL]);
    brawl.scout_hides();
    for combatant_id in [
        brawl.scout_id,
        brawl.fighter_id,
        brawl.ogre_id,
        brawl.owl_id,
    ] {
        brawl.end_turn(combatant_id);
    }

    assert_eq!(
        brawl.attack(brawl.scout_id, brawl.ogre_id),
        AdvantageState::Advantage
    );
    assert_eq!(brawl.scout().hiding_stealth_total(), None);
}

#[test]
fn the_dungeon_master_can_reveal_a_hidden_creature() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![18]);
    let reveal: DungeonMasterCommand = DungeonMasterCommand::RevealCombatant {
        combatant_id: brawl.scout_id,
    };
    brawl.scout_hides();

    brawl
        .battle
        .submit_dungeon_master_command(reveal.clone())
        .unwrap();

    assert_eq!(brawl.scout().hiding_stealth_total(), None);
    assert_eq!(
        brawl.battle.submit_dungeon_master_command(reveal),
        Err(RuleViolation::NotHiding {
            combatant_id: brawl.scout_id
        })
    );
}

fn apply_to_every_monster(brawl: &mut Brawl, condition: Condition) {
    for combatant_id in [brawl.ogre_id, brawl.owl_id] {
        brawl
            .battle
            .submit_dungeon_master_command(DungeonMasterCommand::ApplyCondition {
                combatant_id,
                condition,
            })
            .unwrap();
    }
}

fn set_field_of_view_hiding(brawl: &mut Brawl, is_enabled: bool) {
    brawl
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::SetFieldOfViewHiding { is_enabled })
        .unwrap();
}

#[test]
fn field_of_view_hiding_is_off_until_the_dungeon_master_turns_it_on() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![18]);
    assert!(!brawl.battle.is_field_of_view_hiding_enabled());
    let hide: Intent = Intent::Hide {
        combatant_id: brawl.scout_id,
        action_cost: ActionCost::Action,
    };

    set_field_of_view_hiding(&mut brawl, true);
    assert_eq!(
        brawl.battle.submit(hide.clone()),
        Err(RuleViolation::InPlainSight {
            combatant_id: brawl.scout_id,
            observer_id: brawl.ogre_id
        })
    );

    set_field_of_view_hiding(&mut brawl, false);
    assert!(brawl.battle.submit(hide).is_ok());
}

#[test]
fn with_field_of_view_hiding_a_creature_hides_from_enemies_that_cannot_see_it() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![18]);
    set_field_of_view_hiding(&mut brawl, true);
    apply_to_every_monster(&mut brawl, Condition::Blinded);
    assert!(brawl.scout_hides());

    brawl
        .battle
        .submit_dungeon_master_command(DungeonMasterCommand::RemoveCondition {
            combatant_id: brawl.owl_id,
            condition: Condition::Blinded,
        })
        .unwrap();

    assert_eq!(brawl.scout().hiding_stealth_total(), None);
}

#[test]
fn turning_field_of_view_hiding_on_reveals_whoever_is_in_view() {
    let mut brawl: Brawl = Brawl::start(Edition::Srd52, vec![18]);
    assert!(brawl.scout_hides());

    set_field_of_view_hiding(&mut brawl, true);

    assert_eq!(brawl.scout().hiding_stealth_total(), None);
}
