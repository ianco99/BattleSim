mod fixtures;

use fixtures::StatBlockBuilder;
use rules::actions::{ActionCost, BasicAction};
use rules::battlefields::GridBattlefield;
use rules::combat::{Battle, BattleEvent, Intent, RuleViolation};
use rules::combatants::{CombatantID, SideID, StatBlock};
use rules::dice::DiceRoller;
use rules::rulesets::Edition;

const GRID_COLUMNS: u32 = 20;
const GRID_ROWS: u32 = 20;
const HEROES: u32 = 0;
const MONSTERS: u32 = 1;

struct Duel {
    battle: Battle,
    rogue_id: CombatantID,
    brute_id: CombatantID,
}

impl Duel {
    fn start(rogue: StatBlock, extra_die_results: Vec<u32>) -> Duel {
        let mut die_results: Vec<u32> = vec![20, 1];
        die_results.extend(extra_die_results);

        let mut battle: Battle = Battle::new(
            Edition::Srd51.create_ruleset(),
            Box::new(GridBattlefield::new(GRID_COLUMNS, GRID_ROWS)),
            DiceRoller::preset(die_results),
        );
        let rogue_id: CombatantID = battle
            .add_combatant(
                SideID::new(HEROES),
                rogue,
                GridBattlefield::position_of_cell(0, 0),
            )
            .unwrap();
        let brute_id: CombatantID = battle
            .add_combatant(
                SideID::new(MONSTERS),
                StatBlockBuilder::new("Brute").hit_points(50).build(),
                GridBattlefield::position_of_cell(1, 0),
            )
            .unwrap();
        battle.start().unwrap();

        Duel {
            battle,
            rogue_id,
            brute_id,
        }
    }

    fn dash(&mut self, action_cost: ActionCost) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Dash {
            combatant_id: self.rogue_id,
            action_cost,
        })
    }

    fn disengage(&mut self, action_cost: ActionCost) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::Disengage {
            combatant_id: self.rogue_id,
            action_cost,
        })
    }
}

fn nimble_rogue() -> StatBlock {
    StatBlockBuilder::new("Rogue")
        .bonus_action_option(BasicAction::Dash)
        .bonus_action_option(BasicAction::Disengage)
        .build()
}

#[test]
fn a_bonus_action_leaves_the_action_free_to_attack() {
    let mut duel: Duel = Duel::start(nimble_rogue(), vec![15, 4]);

    duel.disengage(ActionCost::BonusAction).unwrap();
    duel.battle
        .submit(Intent::Attack {
            attacker_id: duel.rogue_id,
            target_id: duel.brute_id,
            attack_index: 0,
        })
        .unwrap();
    duel.battle
        .submit(Intent::Move {
            combatant_id: duel.rogue_id,
            waypoints: vec![GridBattlefield::position_of_cell(0, 6)],
        })
        .unwrap();

    assert!(duel.battle.interrupted_move().is_none());
    assert_eq!(
        duel.battle.combatant(duel.rogue_id).unwrap().position(),
        GridBattlefield::position_of_cell(0, 6)
    );
}

#[test]
fn only_a_creature_with_the_option_can_use_its_bonus_action() {
    let mut duel: Duel = Duel::start(
        StatBlockBuilder::new("Goblin")
            .bonus_action_option(BasicAction::Disengage)
            .build(),
        vec![],
    );

    assert_eq!(
        duel.dash(ActionCost::BonusAction),
        Err(RuleViolation::NotABonusAction {
            combatant_id: duel.rogue_id,
            basic_action: BasicAction::Dash
        })
    );
    assert!(duel.disengage(ActionCost::BonusAction).is_ok());
}

#[test]
fn a_turn_has_only_one_bonus_action() {
    let mut duel: Duel = Duel::start(nimble_rogue(), vec![]);
    duel.disengage(ActionCost::BonusAction).unwrap();

    assert_eq!(
        duel.dash(ActionCost::BonusAction),
        Err(RuleViolation::BonusActionAlreadyUsed {
            combatant_id: duel.rogue_id
        })
    );
}

#[test]
fn dashing_with_both_the_action_and_the_bonus_action_triples_the_movement() {
    let mut duel: Duel = Duel::start(nimble_rogue(), vec![]);

    duel.dash(ActionCost::Action).unwrap();
    duel.dash(ActionCost::BonusAction).unwrap();

    assert_eq!(
        duel.battle.active_turns()[0].remaining_movement_in_feet(),
        90
    );
}

#[test]
fn the_bonus_action_and_disengaging_only_last_for_the_turn() {
    let mut duel: Duel = Duel::start(nimble_rogue(), vec![]);
    duel.disengage(ActionCost::BonusAction).unwrap();
    assert!(duel.battle.active_turns()[0].has_disengaged());

    for combatant_id in [duel.rogue_id, duel.brute_id] {
        duel.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap();
    }

    assert!(!duel.battle.active_turns()[0].has_disengaged());
    assert!(!duel.battle.active_turns()[0].has_used_bonus_action());
}
