use rules::actions::{ActionAim, ActionCost};
use rules::attacks::{AttackOutcome, DamageType};
use rules::battlefields::{GridBattlefield, Position};
use rules::combat::{Battle, BattleEvent, DungeonMasterCommand, Intent, RuleViolation};
use rules::combatants::{Ability, Combatant, CombatantID, SideID, StatBlock};
use rules::conditions::Condition;
use rules::dice::{D20Roll, DiceRoller};
use rules::rulesets::Edition;
use rules::spells::{Spell, SpellSlots, Spellcasting};

use crate::fixtures::StatBlockBuilder;

pub struct Showdown {
    pub battle: Battle,
    pub caster_id: CombatantID,
    pub other_ids: Vec<CombatantID>,
}

impl Showdown {
    pub const CASTER_SIDE: u32 = 0;
    pub const ENEMY_SIDE: u32 = 1;
    pub const FIRST_SPELL: usize = 0;
    pub const SECOND_SPELL: usize = 1;

    pub fn cell(column: u32, row: u32) -> Position {
        GridBattlefield::position_of_cell(column, row)
    }

    pub fn sturdy(name: &str) -> StatBlock {
        StatBlockBuilder::new(name).hit_points(60).build()
    }

    pub fn caster_with(spells: Vec<Spell>, caster_level: u32) -> StatBlockBuilder {
        StatBlockBuilder::new("Caster")
            .hit_points(40)
            .wisdom(16)
            .spellcasting(Spellcasting {
                ability: Ability::Wisdom,
                caster_level,
                spell_slots: SpellSlots::from_first_level(&[4, 3, 2]),
                spells,
                innate_castings: Vec::new(),
            })
    }

    pub fn empty_battle(dice: &[u32]) -> Battle {
        Battle::new(
            Edition::Srd52.create_ruleset(),
            Box::new(GridBattlefield::new(40, 40)),
            DiceRoller::preset(dice.to_vec()),
        )
    }

    pub fn damage_amounts_in(events: &[BattleEvent]) -> Vec<(CombatantID, u32)> {
        let mut damage_amounts: Vec<(CombatantID, u32)> = Vec::new();
        for event in events {
            if let BattleEvent::DamageDealt {
                target_id, amount, ..
            } = event
            {
                damage_amounts.push((*target_id, *amount));
            }
        }
        damage_amounts
    }

    pub fn start(
        edition: Edition,
        caster: StatBlockBuilder,
        others: Vec<(u32, StatBlock, Position)>,
        dice: &[u32],
    ) -> Showdown {
        let mut die_results: Vec<u32> = vec![20];
        die_results.extend(vec![1; others.len()]);
        die_results.extend_from_slice(dice);
        let mut battle: Battle = Battle::new(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(40, 40)),
            DiceRoller::preset(die_results),
        );
        let caster_id: CombatantID = battle
            .add_combatant(
                SideID::new(Showdown::CASTER_SIDE),
                caster.build(),
                Showdown::cell(10, 10),
            )
            .unwrap();
        let mut other_ids: Vec<CombatantID> = Vec::new();
        for (side, stat_block, position) in others {
            other_ids.push(
                battle
                    .add_combatant(SideID::new(side), stat_block, position)
                    .unwrap(),
            );
        }
        battle.start().unwrap();
        Showdown {
            battle,
            caster_id,
            other_ids,
        }
    }

    pub fn against_one(spell: Spell, distance_in_cells: u32, dice: &[u32]) -> Showdown {
        Showdown::start(
            Edition::Srd52,
            Showdown::caster_with(vec![spell], 1),
            vec![(
                Showdown::ENEMY_SIDE,
                Showdown::sturdy("Enemy"),
                Showdown::cell(10 + distance_in_cells, 10),
            )],
            dice,
        )
    }

    pub fn cast(
        &mut self,
        spell_index: usize,
        casting_level: u32,
        aim: ActionAim,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::CastSpell {
            caster_id: self.caster_id,
            spell_index,
            casting_level,
            aim,
        })
    }

    pub fn cast_on(
        &mut self,
        spell_index: usize,
        casting_level: u32,
        target_ids: &[CombatantID],
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.cast(
            spell_index,
            casting_level,
            ActionAim::Creatures {
                target_ids: target_ids.to_vec(),
            },
        )
    }

    pub fn repeat_on(
        &mut self,
        spell_index: usize,
        target_ids: &[CombatantID],
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::RepeatSpell {
            caster_id: self.caster_id,
            spell_index,
            aim: ActionAim::Creatures {
                target_ids: target_ids.to_vec(),
            },
        })
    }

    pub fn combatant(&self, combatant_id: CombatantID) -> &Combatant {
        self.battle.combatant(combatant_id).unwrap()
    }

    pub fn caster(&self) -> &Combatant {
        self.combatant(self.caster_id)
    }

    pub fn damage_taken_by(&self, combatant_id: CombatantID) -> u32 {
        let combatant: &Combatant = self.combatant(combatant_id);
        combatant.hit_points().maximum() - combatant.hit_points().current()
    }

    pub fn command(&mut self, command: DungeonMasterCommand) {
        self.battle.submit_dungeon_master_command(command).unwrap();
    }

    pub fn apply_condition(&mut self, combatant_id: CombatantID, condition: Condition) {
        self.command(DungeonMasterCommand::ApplyCondition {
            combatant_id,
            condition,
        });
    }

    pub fn deal_damage(&mut self, combatant_id: CombatantID, amount: u32) {
        self.command(DungeonMasterCommand::DealDamage {
            combatant_id,
            amount,
            damage_type: DamageType::Force,
        });
    }

    pub fn hide_caster(&mut self) {
        self.battle
            .submit(Intent::Hide {
                combatant_id: self.caster_id,
                action_cost: ActionCost::BonusAction,
            })
            .unwrap();
        assert!(self.caster().hiding_stealth_total().is_some());
    }

    pub fn end_turn_of(&mut self, combatant_id: CombatantID) -> Vec<BattleEvent> {
        self.battle
            .submit(Intent::EndTurn { combatant_id })
            .unwrap()
    }

    pub fn end_turns_until_the_caster_acts_again(&mut self) {
        self.end_turn_of(self.caster_id);
        while self.battle.active_turns()[0].combatant_id() != self.caster_id {
            self.end_turn_of(self.battle.active_turns()[0].combatant_id());
        }
    }

    pub fn attack_with(
        &mut self,
        attacker_id: CombatantID,
        target_id: CombatantID,
    ) -> Vec<BattleEvent> {
        self.battle
            .submit(Intent::Attack {
                attacker_id,
                target_id,
                attack_index: 0,
            })
            .unwrap()
    }

    pub fn use_special_action(
        &mut self,
        combatant_id: CombatantID,
        special_action_index: usize,
        aim: ActionAim,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::UseSpecialAction {
            combatant_id,
            special_action_index,
            aim,
        })
    }

    pub fn use_on(
        &mut self,
        special_action_index: usize,
        target_ids: &[CombatantID],
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.use_special_action(
            self.caster_id,
            special_action_index,
            ActionAim::Creatures {
                target_ids: target_ids.to_vec(),
            },
        )
    }

    pub fn use_on_oneself(
        &mut self,
        special_action_index: usize,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.use_special_action(self.caster_id, special_action_index, ActionAim::Oneself)
    }

    pub fn react_with(
        &mut self,
        caster_id: CombatantID,
        spell_index: usize,
        casting_level: u32,
    ) -> Result<Vec<BattleEvent>, RuleViolation> {
        self.battle.submit(Intent::CastReactionSpell {
            caster_id,
            spell_index,
            casting_level,
        })
    }

    pub fn attack_rolls_in(events: &[BattleEvent]) -> Vec<(D20Roll, i64, AttackOutcome)> {
        let mut attack_rolls: Vec<(D20Roll, i64, AttackOutcome)> = Vec::new();
        for event in events {
            if let BattleEvent::AttackRolled {
                attack_roll,
                attack_total,
                outcome,
                ..
            } = event
            {
                attack_rolls.push((*attack_roll, *attack_total, *outcome));
            }
        }
        attack_rolls
    }

    pub fn is_concentrating(&self, combatant_id: CombatantID) -> bool {
        self.combatant(combatant_id).concentration().is_some()
    }

    pub fn has_condition(&self, combatant_id: CombatantID, condition: Condition) -> bool {
        self.combatant(combatant_id).conditions().has(condition)
    }

    pub fn is_under(&self, combatant_id: CombatantID, spell_id: &str) -> bool {
        self.combatant(combatant_id)
            .active_effects()
            .has_effect(spell_id)
    }

    pub fn assert_replay_matches(&self, edition: Edition) {
        let replayed_battle: Battle = Battle::replay(
            edition.create_ruleset(),
            Box::new(GridBattlefield::new(40, 40)),
            DiceRoller::preset(Vec::new()),
            self.battle.event_log(),
        );
        for combatant in self.battle.combatants() {
            assert_eq!(replayed_battle.combatant(combatant.id()), Some(combatant));
        }
        assert_eq!(replayed_battle.active_turns(), self.battle.active_turns());
        assert_eq!(replayed_battle.active_areas(), self.battle.active_areas());
        assert_eq!(
            replayed_battle.interrupted_action(),
            self.battle.interrupted_action()
        );
        assert_eq!(
            replayed_battle.interrupted_move(),
            self.battle.interrupted_move()
        );
    }
}
