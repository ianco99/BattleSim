use rules::battlefields::AreaShape;
use rules::combat::{Battle, Intent, PlannedSpell};
use rules::combatants::{Combatant, CombatantID, LifeState};
use rules::effects::Effect;
use rules::spells::{Spell, SpellAim, SpellTargeting, Spellcasting};

pub struct SpellAdvisor<'battle> {
    battle: &'battle Battle,
    caster: &'battle Combatant,
}

impl<'battle> SpellAdvisor<'battle> {
    const VALUE_OF_HITTING_AN_ALLY: i64 = -2;
    const VALUE_OF_SAVING_A_FALLEN_ALLY: i64 = 100;
    const HIT_POINT_DIVISOR_FOR_BADLY_HURT: u32 = 2;

    pub fn new(battle: &'battle Battle, caster: &'battle Combatant) -> SpellAdvisor<'battle> {
        SpellAdvisor { battle, caster }
    }

    pub fn best_harmful_spell(&self) -> Option<Intent> {
        let mut enemies: Vec<&Combatant> = Vec::new();
        for combatant in self.battle.combatants() {
            if combatant.side_id() != self.caster.side_id() && !combatant.is_down() {
                enemies.push(combatant);
            }
        }
        self.best_spell(true, &enemies)
    }

    pub fn best_healing_spell(&self) -> Option<Intent> {
        let mut hurt_allies: Vec<&Combatant> = Vec::new();
        for combatant in self.battle.combatants() {
            let is_badly_hurt: bool = combatant.hit_points().current()
                < combatant.hit_points().maximum() / SpellAdvisor::HIT_POINT_DIVISOR_FOR_BADLY_HURT;
            if combatant.side_id() == self.caster.side_id()
                && combatant.life_state() != LifeState::Dead
                && is_badly_hurt
            {
                hurt_allies.push(combatant);
            }
        }
        self.best_spell(false, &hurt_allies)
    }

    fn best_spell(&self, is_harmful: bool, candidates: &[&Combatant]) -> Option<Intent> {
        let spellcasting: &Spellcasting = self.caster.spellcasting()?;
        let mut best_intent: Option<Intent> = None;
        let mut best_value: i64 = 0;
        for (spell_index, spell) in spellcasting.spells.iter().enumerate() {
            if spell.is_harmful() != is_harmful {
                continue;
            }
            for casting_level in spell.level..=Spell::HIGHEST_LEVEL {
                for candidate in candidates {
                    let aim: SpellAim =
                        SpellAdvisor::aim_at(candidate, spell, casting_level, spellcasting);
                    let value: i64 = match self.battle.plan_spell(
                        self.caster.id(),
                        spell_index,
                        casting_level,
                        &aim,
                    ) {
                        Ok(planned_spell) => self.value_of(&planned_spell),
                        Err(_) => continue,
                    };
                    if value > best_value {
                        best_value = value;
                        best_intent = Some(Intent::CastSpell {
                            caster_id: self.caster.id(),
                            spell_index,
                            casting_level,
                            aim,
                        });
                    }
                }
            }
        }
        best_intent
    }

    fn aim_at(
        candidate: &Combatant,
        spell: &Spell,
        casting_level: u32,
        spellcasting: &Spellcasting,
    ) -> SpellAim {
        match spell.targeting {
            SpellTargeting::Creatures { count, .. } => {
                let mut target_ids: Vec<CombatantID> = Vec::new();
                for _ in
                    0..spell.target_count_when_cast(count, casting_level, spellcasting.caster_level)
                {
                    target_ids.push(candidate.id());
                }
                SpellAim::Creatures { target_ids }
            }
            SpellTargeting::Area {
                shape: AreaShape::Sphere { .. },
            } => SpellAim::Point {
                center: candidate.position(),
            },
            SpellTargeting::Area { .. } => SpellAim::Direction {
                toward: candidate.position(),
            },
        }
    }

    fn value_of(&self, planned_spell: &PlannedSpell) -> i64 {
        let average_amount: i64 = SpellAdvisor::average_amount_of(&planned_spell.effects);
        let is_harmful: bool = planned_spell.spell.is_harmful();
        let mut value: i64 = 0;
        for target_id in &planned_spell.target_ids {
            let target: &Combatant = match self.battle.combatant(*target_id) {
                Some(target) => target,
                None => continue,
            };
            let is_ally: bool = target.side_id() == self.caster.side_id();
            if is_harmful && is_ally {
                value += average_amount * SpellAdvisor::VALUE_OF_HITTING_AN_ALLY;
            } else if is_harmful && !target.is_down() {
                value += average_amount;
            } else if !is_harmful {
                let missing_hit_points: u32 =
                    target.hit_points().maximum() - target.hit_points().current();
                value += average_amount.min(i64::from(missing_hit_points));
                if target.is_down() {
                    value += SpellAdvisor::VALUE_OF_SAVING_A_FALLEN_ALLY;
                }
            }
        }
        value
    }

    fn average_amount_of(effects: &[Effect]) -> i64 {
        let mut average_amount: i64 = 0;
        for effect in effects {
            match effect {
                Effect::Damage { dice, .. } | Effect::Heal { dice } => {
                    average_amount += dice.average();
                }
                Effect::OnlyIf { effects, .. } => {
                    average_amount += SpellAdvisor::average_amount_of(effects);
                }
                _ => {}
            }
        }
        average_amount
    }
}
